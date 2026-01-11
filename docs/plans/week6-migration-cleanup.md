# Week 6: Migration & Cleanup

## Tổng Quan

Hoàn thiện migration, cập nhật frontend, feature flag, và cleanup code cũ.

---

## Task 6.1: Feature Flag Implementation

### Mô tả
Thêm feature flag để chuyển đổi giữa parser cũ và mới.

### Files cần modify

**backend/src/config.rs**:
```rust
#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    // ... existing fields

    /// Use new gitlab-parser based pipeline
    #[serde(default = "default_use_v2_parser")]
    pub use_v2_parser: bool,

    /// Languages to enable for V2 parser
    #[serde(default = "default_v2_languages")]
    pub v2_languages: Vec<String>,
}

fn default_use_v2_parser() -> bool {
    true // Default to new parser
}

fn default_v2_languages() -> Vec<String> {
    vec![
        "python".to_string(),
        "java".to_string(),
        "kotlin".to_string(),
        "typescript".to_string(),
        "javascript".to_string(),
        "ruby".to_string(),
        "csharp".to_string(),
        "rust".to_string(),
    ]
}
```

**backend/src/services/indexing_service.rs**:
```rust
use crate::indexing::GraphUpdater;         // V1
use crate::indexing_v2::IndexingPipelineV2; // V2

pub struct IndexingService {
    config: AppConfig,
    v1_pipeline: Arc<GraphUpdater>,
    v2_pipeline: Arc<IndexingPipelineV2>,
}

impl IndexingService {
    pub async fn index_project(
        &self,
        project_id: &str,
        source_path: &Path,
        options: IndexingOptions,
    ) -> Result<IndexingResult> {
        // Check feature flag
        let use_v2 = options.use_v2_parser.unwrap_or(self.config.use_v2_parser);

        if use_v2 {
            // Check if all languages in project are supported by V2
            let languages = self.detect_languages(source_path).await?;
            let unsupported: Vec<_> = languages.iter()
                .filter(|l| !self.config.v2_languages.contains(l))
                .collect();

            if !unsupported.is_empty() {
                log::warn!(
                    "Project contains unsupported languages for V2: {:?}. Falling back to V1.",
                    unsupported
                );
                return self.v1_pipeline.process(project_id, source_path).await;
            }

            self.v2_pipeline.run(project_id, source_path).await
        } else {
            self.v1_pipeline.process(project_id, source_path).await
        }
    }
}
```

**.env.example**:
```env
# Parser Configuration
USE_V2_PARSER=true
V2_LANGUAGES=python,java,kotlin,typescript,javascript,ruby,csharp,rust
```

---

## Task 6.2: Update Frontend for Schema V2

### Mô tả
Cập nhật frontend để hoạt động với schema mới (filter by definition_type).

### Files cần modify

**frontend/src/services/api/graph.ts**:
```typescript
export interface DefinitionNode {
  fqn: string;
  name: string;
  definition_type: string;  // "Class", "Method", "Function", etc.
  file_path: string;
  start_line: number;
  end_line: number;
  parent_fqn?: string;
  docstring?: string;
  source_code?: string;

  // Enrichment fields
  enriched?: boolean;
  description?: string;
  business_purpose?: string;
  complexity_level?: string;
  design_patterns?: string[];
}

export async function getNodes(
  projectId: string,
  definitionType?: string,
  limit: number = 100
): Promise<DefinitionNode[]> {
  const params = new URLSearchParams();
  if (definitionType) {
    params.append('definition_type', definitionType);
  }
  params.append('limit', limit.toString());

  const response = await api.get(
    `/projects/${projectId}/graph/nodes?${params}`
  );
  return response.data;
}

export async function getDefinitionTypes(
  projectId: string
): Promise<{ type: string; count: number }[]> {
  const response = await api.get(
    `/projects/${projectId}/graph/definition-types`
  );
  return response.data;
}
```

**frontend/src/components/graph/GraphLegend.tsx**:
```tsx
import { useQuery } from '@tanstack/react-query';
import { getDefinitionTypes } from '@/services/api/graph';

interface Props {
  projectId: string;
  selectedTypes: string[];
  onTypeToggle: (type: string) => void;
}

// Dynamic legend based on definition_type values
export function GraphLegend({ projectId, selectedTypes, onTypeToggle }: Props) {
  const { data: types } = useQuery({
    queryKey: ['definition-types', projectId],
    queryFn: () => getDefinitionTypes(projectId),
  });

  const typeColors: Record<string, string> = {
    Class: '#4A90D9',
    Interface: '#9B59B6',
    Method: '#2ECC71',
    Function: '#3498DB',
    Module: '#E74C3C',
    Constructor: '#F39C12',
    Property: '#1ABC9C',
    Field: '#1ABC9C',
    Enum: '#9B59B6',
    Trait: '#E67E22',
    // Default for unknown types
    default: '#95A5A6',
  };

  return (
    <div className="graph-legend">
      <h4>Node Types</h4>
      {types?.map(({ type, count }) => (
        <div
          key={type}
          className={`legend-item ${selectedTypes.includes(type) ? 'selected' : ''}`}
          onClick={() => onTypeToggle(type)}
        >
          <span
            className="color-dot"
            style={{ backgroundColor: typeColors[type] || typeColors.default }}
          />
          <span className="type-name">{type}</span>
          <span className="count">({count})</span>
        </div>
      ))}
    </div>
  );
}
```

**frontend/src/components/graph/GraphVisualization.tsx**:
```tsx
import { ForceGraph2D } from 'react-force-graph';
import { useQuery } from '@tanstack/react-query';
import { getNodes, getRelationships } from '@/services/api/graph';

interface Props {
  projectId: string;
  selectedTypes: string[];
}

export function GraphVisualization({ projectId, selectedTypes }: Props) {
  const { data: nodes } = useQuery({
    queryKey: ['graph-nodes', projectId, selectedTypes],
    queryFn: async () => {
      // Fetch nodes for each selected type
      const allNodes = await Promise.all(
        selectedTypes.map(type => getNodes(projectId, type))
      );
      return allNodes.flat();
    },
  });

  const nodeColor = (node: any) => {
    const colors: Record<string, string> = {
      Class: '#4A90D9',
      Interface: '#9B59B6',
      Method: '#2ECC71',
      Function: '#3498DB',
      Module: '#E74C3C',
      // ...
    };
    return colors[node.definition_type] || '#95A5A6';
  };

  return (
    <ForceGraph2D
      graphData={{ nodes: nodes || [], links: [] }}
      nodeColor={nodeColor}
      nodeLabel={node => `${node.definition_type}: ${node.name}`}
      // ...
    />
  );
}
```

**frontend/src/types/graph.ts**:
```typescript
// OLD types (deprecated)
// export type NodeType = 'Class' | 'Method' | 'Function' | ...

// NEW: Single node type with definition_type field
export interface DefinitionNode {
  fqn: string;
  name: string;
  definition_type: DefinitionType;
  file_path: string;
  start_line: number;
  end_line: number;
  parent_fqn?: string;
  // ... all enrichment fields
}

// DefinitionType replaces NodeType
export type DefinitionType =
  | 'Class'
  | 'Interface'
  | 'Enum'
  | 'Trait'
  | 'Struct'
  | 'Method'
  | 'Function'
  | 'Constructor'
  | 'Property'
  | 'Field'
  | 'Module'
  | 'Lambda'
  | 'Constant'
  | string; // Allow for custom/dynamic types
```

---

## Task 6.3: Update Enrichment Template Queries

### Mô tả
Cập nhật enrichment templates để query by definition_type.

### Files cần modify

**backend/src/models/enrichment_template.rs**:
```rust
impl EnrichmentTemplate {
    /// Generate Cypher query for this template using V2 schema
    pub fn generate_query_v2(&self, project_id: &str) -> String {
        // Match by definition_type instead of node label
        let entity_type = &self.entity_type; // "Class", "Method", etc.

        format!(
            r#"
            MATCH (n:DefinitionNode)
            WHERE n.project_id = $project_id
            AND n.definition_type = '{entity_type}'
            AND (n.enriched IS NULL OR n.enriched = false)
            {}
            RETURN n
            LIMIT $batch_size
            "#,
            self.build_filter_clause()
        )
    }

    fn build_filter_clause(&self) -> String {
        let mut clauses = Vec::new();

        if let Some(ref filter) = self.filter {
            if let Some(ref name_pattern) = filter.name_pattern {
                clauses.push(format!("AND n.name =~ '{}'", name_pattern));
            }
            if let Some(ref file_pattern) = filter.file_pattern {
                clauses.push(format!("AND n.file_path =~ '{}'", file_pattern));
            }
            // ... more filters
        }

        clauses.join("\n")
    }
}
```

**frontend/src/components/enrichment-templates/TemplateEditor.tsx**:
```tsx
// Update entity type selector to use definition_type values
const ENTITY_TYPES = [
  { value: 'Class', label: 'Class' },
  { value: 'Interface', label: 'Interface' },
  { value: 'Method', label: 'Method' },
  { value: 'Function', label: 'Function' },
  { value: 'Module', label: 'Module' },
  { value: 'Constructor', label: 'Constructor' },
  { value: 'Enum', label: 'Enum' },
  { value: 'Property', label: 'Property' },
];

export function TemplateEditor({ template, onSave }: Props) {
  // ... existing code

  return (
    <form onSubmit={handleSubmit}>
      <Select
        name="entity_type"
        label="Entity Type"
        options={ENTITY_TYPES}
        value={template.entity_type}
        onChange={handleChange}
        helperText="The type of code entities this template applies to"
      />
      {/* ... rest of form */}
    </form>
  );
}
```

---

## Task 6.4: Data Migration for Existing Projects

### Mô tả
Script để migrate dữ liệu từ schema cũ sang schema mới cho các projects đã tồn tại.

### Migration script

**backend/src/bin/migrate_to_v2.rs**:
```rust
use code_kb::db::falkordb::FalkorDBClient;
use code_kb::db::mysql::MySQLPool;
use code_kb::migrations::V2SchemaMigration;

#[tokio::main]
async fn main() -> Result<()> {
    // Parse args
    let args: Vec<String> = std::env::args().collect();
    let project_id = args.get(1);
    let dry_run = args.contains(&"--dry-run".to_string());

    // Connect to databases
    let falkordb = FalkorDBClient::connect().await?;
    let mysql = MySQLPool::connect().await?;

    // Get projects to migrate
    let projects = if let Some(id) = project_id {
        vec![id.clone()]
    } else {
        // Get all projects
        mysql.query_all_project_ids().await?
    };

    println!("Migrating {} projects...", projects.len());

    let migration = V2SchemaMigration::new(falkordb);

    for project_id in &projects {
        println!("\n=== Migrating project: {} ===", project_id);

        if dry_run {
            // Count nodes to migrate
            let counts = migration.count_nodes_to_migrate(project_id).await?;
            println!("Nodes to migrate:");
            for (node_type, count) in &counts {
                println!("  {}: {}", node_type, count);
            }
        } else {
            // Actually migrate
            let report = migration.run(project_id).await?;
            println!("Migration complete:");
            for (node_type, count) in &report.migrated_counts {
                println!("  {}: {} nodes migrated", node_type, count);
            }

            // Verify migration
            let verification = migration.verify(project_id).await?;
            if verification.success {
                println!("✓ Verification passed");
            } else {
                println!("✗ Verification failed: {:?}", verification.errors);
            }
        }
    }

    println!("\nMigration complete!");
    Ok(())
}
```

### Usage:
```bash
# Dry run - see what would be migrated
cargo run --bin migrate_to_v2 -- --dry-run

# Migrate specific project
cargo run --bin migrate_to_v2 -- project_123

# Migrate all projects
cargo run --bin migrate_to_v2
```

---

## Task 6.5: Cleanup Old Parser Code

### Mô tả
Sau khi migration thành công, cleanup code cũ.

### Files có thể xóa (sau khi verify)

```
# Chỉ xóa sau khi:
# 1. Tất cả projects đã migrate thành công
# 2. V2 pipeline đã stable trong production
# 3. Có backup của code cũ (git history)

# Old definition extractors (replaced by gitlab-parser)
backend/src/parsers/definition_extractors/
├── python.rs         # -> gitlab-parser handles this
├── java.rs           # -> gitlab-parser handles this
├── javascript.rs     # -> gitlab-parser handles this
├── rust_lang.rs      # -> gitlab-parser handles this
└── common.rs         # -> type_mapping.rs

# Old call extractors (replaced by CallResolver)
backend/src/parsers/call_extractors/
├── python.rs         # -> analysis/call_resolver.rs
├── java.rs           # -> analysis/call_resolver.rs
└── ...

# Parser pool (gitlab-parser handles pooling)
backend/src/parsers/parser_pool.rs  # -> GitLabParserAdapter

# AST cache (gitlab-parser has its own caching)
backend/src/parsers/ast_cache.rs    # -> internal to gitlab-parser
```

### Deprecation approach

**backend/src/parsers/definition_extractors/mod.rs**:
```rust
//! DEPRECATED: This module is replaced by parser_adapter module.
//! Will be removed in version X.Y.Z
//!
//! Use `crate::parser_adapter::GitLabParserAdapter` instead.

#[deprecated(
    since = "2.0.0",
    note = "Use crate::parser_adapter::GitLabParserAdapter instead"
)]
pub mod python;

#[deprecated(
    since = "2.0.0",
    note = "Use crate::parser_adapter::GitLabParserAdapter instead"
)]
pub mod java;

// ... etc
```

### Cleanup checklist

```markdown
## Pre-cleanup verification

- [ ] All tests passing with V2 pipeline
- [ ] Production running V2 for > 2 weeks
- [ ] No rollbacks needed
- [ ] All projects migrated
- [ ] Performance metrics stable
- [ ] Monitoring shows no issues

## Cleanup steps

1. [ ] Remove deprecated attributes from new code
2. [ ] Delete old definition_extractors/
3. [ ] Delete old call_extractors/
4. [ ] Delete parser_pool.rs
5. [ ] Delete ast_cache.rs
6. [ ] Update Cargo.toml (remove unused tree-sitter grammars)
7. [ ] Run full test suite
8. [ ] Update documentation
```

---

## Task 6.6: Documentation Update

### Mô tả
Cập nhật documentation cho schema mới.

### Files cần update

**docs/specifications/DATABASE_SCHEMA_SPEC.md**:
```markdown
# Graph Schema V2

## Node Types (4)

### DirectoryNode
```properties
path: String (unique)
name: String
project_id: String
```

### FileNode
```properties
path: String (unique)
name: String
language: String
project_id: String
line_count: Integer
```

### DefinitionNode
All code definitions use this single node type, differentiated by `definition_type`.

```properties
# Identity
fqn: String (unique, indexed)
name: String
definition_type: String (indexed) - "Class", "Method", "Function", etc.

# Location
file_path: String (indexed)
start_line: Integer
end_line: Integer

# Structure
parent_fqn: String (nullable)
modifiers: String[] - ["public", "static", "async", ...]
docstring: String (nullable)
source_code: String (nullable)

# Type info (for callables)
return_type: String (nullable)
parameters_json: String (JSON array)

# Inheritance (for classes/interfaces)
super_types: String[] (nullable)

# Enrichment fields
enriched: Boolean (default: false)
description: String (nullable)
business_purpose: String (nullable)
complexity_level: String (nullable)
design_patterns: String[] (nullable)
code_smells: String[] (nullable)
# ... more enrichment fields

# Embedding
embedding: Float[] (768-dim vector, indexed)

project_id: String (indexed)
```

### ImportedSymbolNode
```properties
import_path: String
name: String
alias: String (nullable)
import_type: String - "direct", "from", "wildcard"
file_path: String
resolved_fqn: String (nullable)
is_resolved: Boolean
project_id: String
```

## Relationship Types (40+)

### Structural
- DIR_CONTAINS_DIR
- DIR_CONTAINS_FILE
- FILE_DEFINES
- FILE_IMPORTS

### Containment
- MODULE_TO_CLASS
- MODULE_TO_FUNCTION
- MODULE_TO_METHOD
- CLASS_TO_METHOD
- CLASS_TO_CLASS
- CLASS_TO_PROPERTY
- CLASS_TO_CONSTRUCTOR
- FUNCTION_TO_FUNCTION
- FUNCTION_TO_LAMBDA
- METHOD_TO_LAMBDA
- ...

### Call Graph
- CALLS (resolved)
- AMBIGUOUSLY_CALLS (multiple candidates)

### Import Resolution
- IMPORTED_SYMBOL_TO_DEFINITION
- IMPORTED_SYMBOL_TO_FILE

### Inheritance
- INHERITS
- IMPLEMENTS
```

**CLAUDE.md** - Add section:
```markdown
## Schema V2 Notes

The codebase uses a 4 node type schema:
- DirectoryNode, FileNode, DefinitionNode, ImportedSymbolNode

Code entities (Class, Method, Function, etc.) are stored as DefinitionNode
with a `definition_type` field to differentiate them.

When querying:
```cypher
# Find all classes
MATCH (n:DefinitionNode {definition_type: 'Class'}) RETURN n

# Find all callables
MATCH (n:DefinitionNode)
WHERE n.definition_type IN ['Method', 'Function', 'Constructor']
RETURN n
```
```

---

## Task 6.7: Final Testing & Verification

### Mô tả
Test toàn diện trước khi release.

### Test plan

**1. Unit Tests**
```bash
# Run all unit tests
cargo test --lib

# Run with coverage
cargo tarpaulin --out Html
```

**2. Integration Tests**
```bash
# Run integration tests
cargo test --test '*'

# Specific test suites
cargo test --test test_v2_indexing_pipeline
cargo test --test test_enrichment_v2
cargo test --test test_embedding_v2
```

**3. E2E Tests**
```bash
# Start test environment
docker-compose -f docker-compose.test.yml up -d

# Run E2E tests
cd frontend && npm run test:e2e

# Verify full flow
./scripts/e2e_test_full_flow.sh
```

**4. Performance Tests**
```bash
# Run benchmarks
cargo bench

# Profile memory usage
cargo run --release -- profile-indexing --project large_test_project
```

**5. Migration Tests**
```bash
# Test migration on copy of production data
./scripts/test_migration.sh --backup-first
```

### Verification checklist

```markdown
## Pre-release verification

### Functionality
- [ ] Python parsing works correctly
- [ ] Java parsing works correctly
- [ ] TypeScript parsing works correctly
- [ ] Kotlin parsing works correctly
- [ ] Ruby parsing works correctly
- [ ] C# parsing works correctly
- [ ] Rust parsing works correctly

### Call Resolution
- [ ] Direct calls resolved
- [ ] Method calls resolved
- [ ] Constructor calls resolved
- [ ] Ambiguous calls flagged correctly
- [ ] Cross-file calls resolved
- [ ] Import-based resolution works

### Enrichment
- [ ] Class enrichment works
- [ ] Method enrichment works
- [ ] Module enrichment works
- [ ] Enrichment queries use definition_type

### Embedding
- [ ] Embedding generation works
- [ ] Vector search returns results
- [ ] Hybrid search works

### API
- [ ] GET /nodes returns correct data
- [ ] GET /definition-types works
- [ ] Indexing API works with V2

### Frontend
- [ ] Graph visualization shows nodes
- [ ] Legend shows definition types
- [ ] Filtering by type works
- [ ] Enrichment templates work

### Performance
- [ ] 10K files < 60s
- [ ] Memory < 2GB for 10K files
- [ ] API response time < 100ms

### Migration
- [ ] Existing data migrates correctly
- [ ] No data loss
- [ ] Enrichment preserved
- [ ] Embeddings preserved
```

---

## Checklist Week 6

- [ ] Task 6.1: Feature Flag Implementation
- [ ] Task 6.2: Update Frontend for Schema V2
- [ ] Task 6.3: Update Enrichment Template Queries
- [ ] Task 6.4: Data Migration for Existing Projects
- [ ] Task 6.5: Cleanup Old Parser Code (documentation only, actual cleanup after stable release)
- [ ] Task 6.6: Documentation Update
- [ ] Task 6.7: Final Testing & Verification
- [ ] All tests passing
- [ ] Documentation complete
- [ ] Ready for production release

---

## Post-Release Tasks

```markdown
## After 2 weeks in production

- [ ] Monitor error rates
- [ ] Monitor performance metrics
- [ ] Gather user feedback
- [ ] Fix any reported issues

## After 4 weeks (if stable)

- [ ] Remove feature flag (default to V2 only)
- [ ] Execute cleanup of old code
- [ ] Archive old parser code in separate branch
- [ ] Update all documentation
```
