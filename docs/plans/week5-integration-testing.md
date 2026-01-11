# Week 5: Integration & Testing

## Tổng Quan

Tích hợp pipeline mới với FalkorDB và API layer, đảm bảo backward compatibility với các tính năng hiện có.

---

## Task 5.1: Update FalkorDB Ingestor

### Mô tả
Cập nhật FalkorDBIngestor để hỗ trợ 4 node types mới, đồng thời giữ backward compatibility với enrichment/embedding.

### Files cần modify

**backend/src/indexing/ingestor.rs**:
```rust
use crate::graph_schema_v2::{NodeTypeV2, DefinitionType, RelationshipTypeV2};
use crate::analysis::DefinitionIndex;

impl FalkorDBIngestor {
    /// Ingest nodes sử dụng schema V2
    pub async fn ingest_definition_nodes_v2(
        &self,
        definitions: &[IndexedDefinition],
    ) -> Result<()> {
        let mut batch = Vec::with_capacity(self.batch_size);

        for def in definitions {
            let cypher = format!(
                r#"
                MERGE (n:DefinitionNode {{fqn: $fqn}})
                SET n.name = $name,
                    n.definition_type = $definition_type,
                    n.file_path = $file_path,
                    n.start_line = $start_line,
                    n.end_line = $end_line,
                    n.parent_fqn = $parent_fqn,
                    n.modifiers = $modifiers,
                    n.docstring = $docstring,
                    n.return_type = $return_type,
                    n.parameters_json = $parameters_json,
                    n.super_types = $super_types,
                    n.source_code = $source_code,
                    n.project_id = $project_id
                "#
            );

            batch.push((cypher, def.to_params()));

            if batch.len() >= self.batch_size {
                self.execute_batch(&batch).await?;
                batch.clear();
            }
        }

        if !batch.is_empty() {
            self.execute_batch(&batch).await?;
        }

        Ok(())
    }

    /// Ingest relationships với relationship type mới
    pub async fn ingest_relationships_v2(
        &self,
        relationships: &[ConsolidatedRelationship],
    ) -> Result<()> {
        for rel in relationships {
            let rel_type = rel.relationship_type.as_str();

            let cypher = format!(
                r#"
                MATCH (source:DefinitionNode {{fqn: $source_fqn}})
                MATCH (target:DefinitionNode {{fqn: $target_fqn}})
                MERGE (source)-[r:{rel_type}]->(target)
                SET r.file_path = $file_path,
                    r.line_number = $line_number,
                    r.column = $column,
                    r.reference_type = $reference_type
                "#
            );

            self.execute_query(&cypher, rel.to_params()).await?;
        }

        Ok(())
    }

    /// Backward compatible: Query by definition_type thay vì node label
    pub async fn query_by_type(&self, definition_type: &str) -> Result<Vec<Node>> {
        let cypher = r#"
            MATCH (n:DefinitionNode {definition_type: $type})
            RETURN n
        "#;

        self.execute_query(cypher, &[("type", definition_type)]).await
    }
}
```

### Đảm bảo Backward Compatibility

**Enrichment queries adaptation**:
```rust
// OLD (sẽ không hoạt động với schema mới)
// MATCH (n:Class) WHERE n.project_id = $project_id RETURN n

// NEW (compatible với schema V2)
// MATCH (n:DefinitionNode {definition_type: 'Class'}) WHERE n.project_id = $project_id RETURN n

impl EnrichmentService {
    fn build_query_for_type(&self, definition_type: &str) -> String {
        format!(
            r#"
            MATCH (n:DefinitionNode {{definition_type: '{}'}})
            WHERE n.project_id = $project_id
            AND n.enriched = false
            RETURN n
            LIMIT $batch_size
            "#,
            definition_type
        )
    }
}
```

### Tests
```rust
#[tokio::test]
async fn test_ingest_definition_nodes_v2() {
    let ingestor = create_test_ingestor().await;

    let definitions = vec![
        IndexedDefinition {
            fqn: "my_module.MyClass".to_string(),
            name: "MyClass".to_string(),
            definition_type: DefinitionType::Class,
            file_path: "src/my_module.py".to_string(),
            start_line: 10,
            end_line: 50,
            ..Default::default()
        },
    ];

    ingestor.ingest_definition_nodes_v2(&definitions).await.unwrap();

    // Verify node exists with correct properties
    let nodes = ingestor.query_by_type("Class").await.unwrap();
    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0].get("name"), Some("MyClass"));
}

#[tokio::test]
async fn test_enrichment_queries_work_with_v2_schema() {
    let ingestor = create_test_ingestor().await;
    let enrichment_service = EnrichmentService::new(ingestor.clone());

    // Insert test data
    // ...

    // Verify enrichment can find classes
    let classes = enrichment_service.find_unenriched_entities("Class", 10).await.unwrap();
    assert!(!classes.is_empty());
}
```

---

## Task 5.2: Database Migration Script

### Mô tả
Tạo migration script để chuyển từ schema cũ (10+ node types) sang schema mới (4 node types).

### Migration file

**backend/migrations/050_migrate_to_v2_schema.sql**:
```sql
-- Migration: Convert old node types to DefinitionNode with definition_type field
-- This is a FalkorDB migration, executed via Cypher

-- Step 1: Add definition_type to existing nodes (for projects using old schema)
-- Note: This preserves all existing properties including enrichment data

-- Migrate Class nodes
MATCH (n:Class)
SET n:DefinitionNode, n.definition_type = 'Class'
REMOVE n:Class;

-- Migrate Method nodes
MATCH (n:Method)
SET n:DefinitionNode, n.definition_type = 'Method'
REMOVE n:Method;

-- Migrate Function nodes
MATCH (n:Function)
SET n:DefinitionNode, n.definition_type = 'Function'
REMOVE n:Function;

-- Migrate Constructor nodes
MATCH (n:Constructor)
SET n:DefinitionNode, n.definition_type = 'Constructor'
REMOVE n:Constructor;

-- Migrate Module nodes
MATCH (n:Module)
SET n:DefinitionNode, n.definition_type = 'Module'
REMOVE n:Module;

-- Migrate Interface nodes
MATCH (n:Interface)
SET n:DefinitionNode, n.definition_type = 'Interface'
REMOVE n:Interface;

-- Migrate Enum nodes
MATCH (n:Enum)
SET n:DefinitionNode, n.definition_type = 'Enum'
REMOVE n:Enum;

-- Migrate Property/Field nodes
MATCH (n:Property)
SET n:DefinitionNode, n.definition_type = 'Property'
REMOVE n:Property;

MATCH (n:Field)
SET n:DefinitionNode, n.definition_type = 'Field'
REMOVE n:Field;

-- Migrate Trait nodes (Rust)
MATCH (n:Trait)
SET n:DefinitionNode, n.definition_type = 'Trait'
REMOVE n:Trait;

-- Create indexes for efficient querying
CREATE INDEX definition_fqn IF NOT EXISTS FOR (n:DefinitionNode) ON (n.fqn);
CREATE INDEX definition_type IF NOT EXISTS FOR (n:DefinitionNode) ON (n.definition_type);
CREATE INDEX definition_file IF NOT EXISTS FOR (n:DefinitionNode) ON (n.file_path);
CREATE INDEX definition_project IF NOT EXISTS FOR (n:DefinitionNode) ON (n.project_id);
```

### Rust migration executor

**backend/src/db/migrations/v2_schema_migration.rs**:
```rust
use crate::db::falkordb::FalkorDBClient;

pub struct V2SchemaMigration {
    client: FalkorDBClient,
}

impl V2SchemaMigration {
    pub async fn run(&self, project_id: &str) -> Result<MigrationReport> {
        let graph_name = format!("project_{}", project_id);

        let mut report = MigrationReport::default();

        // Migrate each old node type
        let old_types = [
            "Class", "Method", "Function", "Constructor",
            "Module", "Interface", "Enum", "Property", "Field", "Trait"
        ];

        for old_type in &old_types {
            let count = self.migrate_node_type(&graph_name, old_type).await?;
            report.add(old_type, count);
        }

        // Create indexes
        self.create_indexes(&graph_name).await?;

        Ok(report)
    }

    async fn migrate_node_type(&self, graph: &str, node_type: &str) -> Result<usize> {
        let cypher = format!(
            r#"
            MATCH (n:{node_type})
            SET n:DefinitionNode, n.definition_type = '{node_type}'
            REMOVE n:{node_type}
            RETURN count(n) as count
            "#
        );

        let result = self.client.execute(graph, &cypher).await?;
        Ok(result.get_count())
    }

    async fn create_indexes(&self, graph: &str) -> Result<()> {
        let indexes = [
            "CREATE INDEX IF NOT EXISTS FOR (n:DefinitionNode) ON (n.fqn)",
            "CREATE INDEX IF NOT EXISTS FOR (n:DefinitionNode) ON (n.definition_type)",
            "CREATE INDEX IF NOT EXISTS FOR (n:DefinitionNode) ON (n.file_path)",
            "CREATE INDEX IF NOT EXISTS FOR (n:DefinitionNode) ON (n.project_id)",
        ];

        for index_query in &indexes {
            self.client.execute(graph, index_query).await?;
        }

        Ok(())
    }
}

#[derive(Default)]
pub struct MigrationReport {
    pub migrated_counts: HashMap<String, usize>,
    pub total: usize,
}
```

---

## Task 5.3: Update Enrichment Service

### Mô tả
Cập nhật EnrichmentService để hoạt động với schema V2, giữ nguyên logic enrichment.

### Files cần modify

**backend/src/services/enrichment_service.rs**:
```rust
impl EnrichmentService {
    /// Query entities by definition_type thay vì node label
    pub async fn find_entities_for_enrichment(
        &self,
        project_id: &str,
        definition_type: &str,
        limit: usize,
    ) -> Result<Vec<EnrichableEntity>> {
        // Schema V2: Query by definition_type field
        let cypher = format!(
            r#"
            MATCH (n:DefinitionNode)
            WHERE n.project_id = $project_id
            AND n.definition_type = $definition_type
            AND (n.enriched IS NULL OR n.enriched = false)
            RETURN n
            ORDER BY n.fqn
            LIMIT $limit
            "#
        );

        let params = json!({
            "project_id": project_id,
            "definition_type": definition_type,
            "limit": limit,
        });

        self.db.query(&cypher, params).await
    }

    /// Enrich entities based on definition_type
    pub async fn enrich_batch(
        &self,
        entities: &[EnrichableEntity],
    ) -> Result<EnrichmentResult> {
        let mut results = Vec::new();

        for entity in entities {
            let enrichment = match entity.definition_type.as_str() {
                "Class" | "Interface" | "Enum" | "Trait" => {
                    self.enrich_class_like(&entity).await?
                },
                "Method" | "Function" | "Constructor" => {
                    self.enrich_callable(&entity).await?
                },
                "Module" => {
                    self.enrich_module(&entity).await?
                },
                "Property" | "Field" => {
                    self.enrich_field(&entity).await?
                },
                _ => {
                    // Generic enrichment for unknown types
                    self.enrich_generic(&entity).await?
                }
            };

            results.push(enrichment);
        }

        // Update nodes with enrichment data
        self.update_enriched_nodes(&results).await?;

        Ok(EnrichmentResult { enriched: results })
    }

    /// Update enriched data trong FalkorDB
    async fn update_enriched_nodes(&self, results: &[EnrichedEntity]) -> Result<()> {
        for entity in results {
            let cypher = r#"
                MATCH (n:DefinitionNode {fqn: $fqn})
                SET n.enriched = true,
                    n.description = $description,
                    n.business_purpose = $business_purpose,
                    n.complexity_level = $complexity_level,
                    n.design_patterns = $design_patterns,
                    n.enrichment_timestamp = datetime()
            "#;

            self.db.execute(cypher, entity.to_params()).await?;
        }

        Ok(())
    }
}
```

### Test enrichment với schema V2
```rust
#[tokio::test]
async fn test_enrichment_with_v2_schema() {
    let service = create_test_enrichment_service().await;

    // Insert V2 schema nodes
    insert_test_definition_node("my.Class", "Class").await;
    insert_test_definition_node("my.Class.method", "Method").await;

    // Find entities for enrichment
    let classes = service.find_entities_for_enrichment("test_project", "Class", 10).await.unwrap();
    assert_eq!(classes.len(), 1);

    let methods = service.find_entities_for_enrichment("test_project", "Method", 10).await.unwrap();
    assert_eq!(methods.len(), 1);

    // Enrich
    let result = service.enrich_batch(&classes).await.unwrap();
    assert_eq!(result.enriched.len(), 1);

    // Verify enrichment saved
    let node = query_node_by_fqn("my.Class").await;
    assert_eq!(node.get("enriched"), Some(true));
}
```

---

## Task 5.4: Update Embedding Service

### Mô tả
Cập nhật EmbeddingService để hoạt động với DefinitionNode.

### Files cần modify

**backend/src/ai/embedding_service.rs**:
```rust
impl EmbeddingService {
    /// Generate embeddings cho DefinitionNodes
    pub async fn embed_definitions(
        &self,
        project_id: &str,
        batch_size: usize,
    ) -> Result<EmbeddingResult> {
        // Query all definitions without embeddings
        let cypher = r#"
            MATCH (n:DefinitionNode)
            WHERE n.project_id = $project_id
            AND n.embedding IS NULL
            AND n.definition_type IN ['Class', 'Method', 'Function', 'Module', 'Interface']
            RETURN n.fqn, n.name, n.definition_type, n.docstring, n.source_code
            LIMIT $batch_size
        "#;

        let nodes = self.db.query(cypher, json!({
            "project_id": project_id,
            "batch_size": batch_size,
        })).await?;

        let mut embedded_count = 0;

        for node in nodes {
            let text = self.build_embedding_text(&node);
            let embedding = self.model.encode(&text)?;

            // Store embedding
            let update_cypher = r#"
                MATCH (n:DefinitionNode {fqn: $fqn})
                SET n.embedding = $embedding
            "#;

            self.db.execute(update_cypher, json!({
                "fqn": node.fqn,
                "embedding": embedding,
            })).await?;

            embedded_count += 1;
        }

        Ok(EmbeddingResult { embedded_count })
    }

    /// Vector search trên DefinitionNodes
    pub async fn search(
        &self,
        project_id: &str,
        query: &str,
        definition_types: &[&str],
        limit: usize,
    ) -> Result<Vec<SearchResult>> {
        let query_embedding = self.model.encode(query)?;

        // Build type filter
        let type_filter = if definition_types.is_empty() {
            String::new()
        } else {
            format!(
                "AND n.definition_type IN [{}]",
                definition_types.iter()
                    .map(|t| format!("'{}'", t))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };

        let cypher = format!(
            r#"
            MATCH (n:DefinitionNode)
            WHERE n.project_id = $project_id
            AND n.embedding IS NOT NULL
            {type_filter}
            WITH n, vector.similarity.cosine(n.embedding, $query_embedding) AS score
            WHERE score > 0.7
            RETURN n.fqn, n.name, n.definition_type, n.description, score
            ORDER BY score DESC
            LIMIT $limit
            "#
        );

        self.db.query(&cypher, json!({
            "project_id": project_id,
            "query_embedding": query_embedding,
            "limit": limit,
        })).await
    }
}
```

---

## Task 5.5: Update API Layer

### Mô tả
Cập nhật API endpoints để sử dụng pipeline mới.

### Files cần modify

**backend/src/api/indexing.rs**:
```rust
use crate::indexing_v2::IndexingPipelineV2;

/// POST /api/projects/{id}/index
pub async fn start_indexing_v2(
    project_id: web::Path<String>,
    config: web::Json<IndexingConfig>,
    pipeline: web::Data<IndexingPipelineV2>,
) -> Result<HttpResponse> {
    let job_id = pipeline.start(
        &project_id,
        &config.source_path,
        config.use_new_parser.unwrap_or(true),
    ).await?;

    Ok(HttpResponse::Accepted().json(json!({
        "job_id": job_id,
        "status": "started",
    })))
}

/// GET /api/projects/{id}/graph/nodes
pub async fn get_nodes(
    project_id: web::Path<String>,
    query: web::Query<NodeQuery>,
    db: web::Data<FalkorDBClient>,
) -> Result<HttpResponse> {
    let cypher = if let Some(definition_type) = &query.definition_type {
        format!(
            r#"
            MATCH (n:DefinitionNode)
            WHERE n.project_id = $project_id
            AND n.definition_type = $definition_type
            RETURN n
            LIMIT $limit
            "#
        )
    } else {
        r#"
            MATCH (n:DefinitionNode)
            WHERE n.project_id = $project_id
            RETURN n
            LIMIT $limit
        "#.to_string()
    };

    let nodes = db.query(&cypher, json!({
        "project_id": project_id.as_str(),
        "definition_type": query.definition_type,
        "limit": query.limit.unwrap_or(100),
    })).await?;

    Ok(HttpResponse::Ok().json(nodes))
}

#[derive(Deserialize)]
pub struct NodeQuery {
    pub definition_type: Option<String>,
    pub limit: Option<usize>,
}
```

**backend/src/api/graph.rs**:
```rust
/// GET /api/projects/{id}/graph/definition-types
/// Return available definition types trong project
pub async fn get_definition_types(
    project_id: web::Path<String>,
    db: web::Data<FalkorDBClient>,
) -> Result<HttpResponse> {
    let cypher = r#"
        MATCH (n:DefinitionNode)
        WHERE n.project_id = $project_id
        RETURN DISTINCT n.definition_type as type, count(*) as count
        ORDER BY count DESC
    "#;

    let types = db.query(cypher, json!({
        "project_id": project_id.as_str(),
    })).await?;

    Ok(HttpResponse::Ok().json(types))
}
```

---

## Task 5.6: Integration Tests

### Mô tả
Viết integration tests cho toàn bộ pipeline.

### Test file

**backend/tests/integration/test_v2_indexing_pipeline.rs**:
```rust
use code_kb::indexing_v2::IndexingPipelineV2;
use code_kb::analysis::DefinitionIndex;

#[tokio::test]
async fn test_full_indexing_pipeline() {
    let pipeline = setup_test_pipeline().await;

    // Create test project with Python files
    let project_path = create_test_project(&[
        ("src/main.py", r#"
from utils import helper

class MyClass:
    def __init__(self):
        self.value = 0

    def process(self):
        return helper.transform(self.value)
"#),
        ("src/utils/helper.py", r#"
def transform(x):
    return x * 2
"#),
    ]).await;

    // Run indexing
    let result = pipeline.run("test_project", &project_path).await.unwrap();

    // Verify nodes created
    assert!(result.nodes_created > 0);
    assert!(result.relationships_created > 0);

    // Query and verify
    let db = get_test_db();

    // Verify DefinitionNodes with correct definition_type
    let classes = db.query(
        "MATCH (n:DefinitionNode {definition_type: 'Class'}) RETURN n"
    ).await.unwrap();
    assert_eq!(classes.len(), 1);
    assert_eq!(classes[0].get("name"), Some("MyClass"));

    let methods = db.query(
        "MATCH (n:DefinitionNode {definition_type: 'Method'}) RETURN n"
    ).await.unwrap();
    assert_eq!(methods.len(), 2); // __init__ and process

    let functions = db.query(
        "MATCH (n:DefinitionNode {definition_type: 'Function'}) RETURN n"
    ).await.unwrap();
    assert_eq!(functions.len(), 1);
    assert_eq!(functions[0].get("name"), Some("transform"));

    // Verify relationships
    let calls = db.query(
        "MATCH (a)-[r:CALLS]->(b) RETURN a.name, b.name"
    ).await.unwrap();
    assert!(calls.iter().any(|r|
        r.get("a.name") == Some("process") &&
        r.get("b.name") == Some("transform")
    ));

    // Verify containment
    let containment = db.query(
        "MATCH (a)-[r:CLASS_TO_METHOD]->(b) RETURN a.name, b.name"
    ).await.unwrap();
    assert_eq!(containment.len(), 2);
}

#[tokio::test]
async fn test_enrichment_with_v2_schema() {
    let pipeline = setup_test_pipeline().await;
    let enrichment_service = setup_enrichment_service().await;

    // Index project
    pipeline.run("test_project", &test_project_path()).await.unwrap();

    // Find entities for enrichment using definition_type
    let classes = enrichment_service
        .find_entities_for_enrichment("test_project", "Class", 10)
        .await
        .unwrap();

    assert!(!classes.is_empty());

    // Enrich
    let result = enrichment_service.enrich_batch(&classes).await.unwrap();

    // Verify enrichment saved correctly
    let db = get_test_db();
    for entity in &result.enriched {
        let node = db.query_one(
            "MATCH (n:DefinitionNode {fqn: $fqn}) RETURN n.enriched, n.description",
            json!({"fqn": entity.fqn}),
        ).await.unwrap();

        assert_eq!(node.get("n.enriched"), Some(true));
        assert!(node.get("n.description").is_some());
    }
}

#[tokio::test]
async fn test_embedding_with_v2_schema() {
    let pipeline = setup_test_pipeline().await;
    let embedding_service = setup_embedding_service().await;

    // Index project
    pipeline.run("test_project", &test_project_path()).await.unwrap();

    // Generate embeddings
    let result = embedding_service.embed_definitions("test_project", 100).await.unwrap();
    assert!(result.embedded_count > 0);

    // Test vector search
    let search_results = embedding_service
        .search("test_project", "process data", &["Method", "Function"], 10)
        .await
        .unwrap();

    assert!(!search_results.is_empty());
}

#[tokio::test]
async fn test_migration_from_old_schema() {
    let db = get_test_db();

    // Insert nodes with old schema (separate labels)
    db.execute("CREATE (n:Class {fqn: 'test.MyClass', name: 'MyClass', project_id: 'test'})").await.unwrap();
    db.execute("CREATE (n:Method {fqn: 'test.MyClass.method', name: 'method', project_id: 'test'})").await.unwrap();

    // Run migration
    let migration = V2SchemaMigration::new(db.clone());
    let report = migration.run("test").await.unwrap();

    assert_eq!(report.migrated_counts.get("Class"), Some(&1));
    assert_eq!(report.migrated_counts.get("Method"), Some(&1));

    // Verify nodes migrated correctly
    let nodes = db.query(
        "MATCH (n:DefinitionNode) RETURN n.fqn, n.definition_type"
    ).await.unwrap();

    assert_eq!(nodes.len(), 2);
    assert!(nodes.iter().any(|n|
        n.get("n.fqn") == Some("test.MyClass") &&
        n.get("n.definition_type") == Some("Class")
    ));
}
```

---

## Task 5.7: Performance Benchmarks

### Mô tả
Đo performance của pipeline mới so với pipeline cũ.

### Benchmark file

**backend/benches/indexing_benchmark.rs**:
```rust
use criterion::{criterion_group, criterion_main, Criterion, BenchmarkId};
use code_kb::indexing_v2::IndexingPipelineV2;
use code_kb::indexing::GraphUpdater; // Old pipeline

fn benchmark_parsing(c: &mut Criterion) {
    let rt = tokio::runtime::Runtime::new().unwrap();

    let test_projects = [
        ("small", 100),   // 100 files
        ("medium", 1000), // 1K files
        ("large", 10000), // 10K files
    ];

    let mut group = c.benchmark_group("Indexing");

    for (name, file_count) in &test_projects {
        let project_path = generate_test_project(*file_count);

        // Benchmark new pipeline
        group.bench_with_input(
            BenchmarkId::new("v2_pipeline", name),
            &project_path,
            |b, path| {
                b.to_async(&rt).iter(|| async {
                    let pipeline = IndexingPipelineV2::new();
                    pipeline.run("benchmark", path).await.unwrap()
                });
            },
        );

        // Benchmark old pipeline (if still available)
        group.bench_with_input(
            BenchmarkId::new("v1_pipeline", name),
            &project_path,
            |b, path| {
                b.to_async(&rt).iter(|| async {
                    let updater = GraphUpdater::new();
                    updater.process_directory(path).await.unwrap()
                });
            },
        );
    }

    group.finish();
}

fn benchmark_call_resolution(c: &mut Criterion) {
    let rt = tokio::runtime::Runtime::new().unwrap();

    c.bench_function("call_resolution_1k_definitions", |b| {
        b.to_async(&rt).iter(|| async {
            let index = create_test_index_with_n_definitions(1000);
            let resolver = CallResolver::new(index);

            let references = generate_test_references(500);
            resolver.resolve_all(&references).await.unwrap()
        });
    });
}

criterion_group!(benches, benchmark_parsing, benchmark_call_resolution);
criterion_main!(benches);
```

### Performance targets

| Metric | Target | Measurement |
|--------|--------|-------------|
| Parse 10K files | <60s | `cargo bench -- indexing/v2_pipeline/large` |
| Call resolution 1K refs | <1s | `cargo bench -- call_resolution` |
| Memory usage | <2GB for 10K files | Monitor via htop/valgrind |
| Definition lookup | O(1) | DefinitionIndex benchmark |

---

## Checklist Week 5

- [ ] Task 5.1: Update FalkorDB Ingestor
- [ ] Task 5.2: Database Migration Script
- [ ] Task 5.3: Update Enrichment Service
- [ ] Task 5.4: Update Embedding Service
- [ ] Task 5.5: Update API Layer
- [ ] Task 5.6: Integration Tests
- [ ] Task 5.7: Performance Benchmarks
- [ ] All tests passing
- [ ] Benchmarks meet targets
- [ ] Migration tested on sample data
