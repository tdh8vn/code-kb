# Week 3-4: Additional Languages & Analysis Pipeline

## Week 3: Add Remaining Languages

### Task 3.1: Java/Kotlin Adapter

**File:** `backend/src/parser_adapter/gitlab_parser.rs` - Add methods

```rust
fn parse_java(&self, file_path: &Path, source: &str) -> Result<UnifiedParseResult, String> {
    let parser = GenericParser::default_for_language(SupportedLanguage::Java);
    let parse_result = parser.parse(source, file_path.to_str())
        .map_err(|e| format!("Parse error: {:?}", e))?;

    let analyzer = JavaAnalyzer::new();
    let analysis = analyzer.analyze(&parse_result)
        .map_err(|e| format!("Analysis error: {:?}", e))?;

    let file_path_str = file_path.to_string_lossy().to_string();

    let definitions: Vec<DefinitionNodeProps> = analysis.definitions.iter()
        .map(|def| {
            let fqn_str = convert_java_fqn(&def.fqn);
            let def_type = map_java_definition_type(&def.definition_type);
            let parent_fqn = get_parent_fqn(&fqn_str);

            // Extract metadata for Java-specific features
            let super_types = def.metadata.as_ref()
                .and_then(|m| m.super_types.clone());
            let return_type = def.metadata.as_ref()
                .and_then(|m| m.return_type.clone());

            DefinitionNodeProps {
                fqn: fqn_str,
                name: def.name.clone(),
                definition_type: def_type.as_str().to_string(),
                language: "java".to_string(),
                file_path: file_path_str.clone(),
                start_line: def.range.start.line as i32,
                end_line: def.range.end.line as i32,
                start_byte: def.range.byte_offset.0 as i64,
                end_byte: def.range.byte_offset.1 as i64,
                parent_fqn,
                return_type,
                parameters_json: None,
                super_types,
                modifiers: None,
                decorators: None,
                docstring: None,
                signature: None,
                project_id: String::new(),
                indexed_at: 0,
                // Enrichment fields...
                summary: None,
                business_purpose: None,
                keywords: None,
                feature_code: None,
                node_classification: None,
                enrichment_status: None,
                enriched_at: None,
                embedding: None,
            }
        })
        .collect();

    let imports: Vec<ImportedSymbolNodeProps> = analysis.imports.iter()
        .map(|imp| {
            ImportedSymbolNodeProps {
                import_type: map_java_import_type(&imp.import_type),
                import_path: imp.import_path.clone(),
                name: imp.identifier.as_ref()
                    .map(|id| id.name.clone())
                    .unwrap_or_default(),
                alias: None, // Java doesn't have import aliases
                file_path: file_path_str.clone(),
                start_line: imp.range.start.line as i32,
                end_line: imp.range.end.line as i32,
                start_byte: imp.range.byte_offset.0 as i64,
                end_byte: imp.range.byte_offset.1 as i64,
                resolved_fqn: None,
                is_resolved: false,
                is_external: false,
                project_id: String::new(),
                indexed_at: 0,
            }
        })
        .collect();

    Ok(UnifiedParseResult {
        file_path: file_path_str,
        language: "java".to_string(),
        definitions,
        imports,
        references: vec![], // Java analyzer doesn't provide references
    })
}

fn parse_kotlin(&self, file_path: &Path, source: &str) -> Result<UnifiedParseResult, String> {
    // Similar to Java with Kotlin-specific mappings
    let parser = GenericParser::default_for_language(SupportedLanguage::Kotlin);
    // ... implementation similar to Java
    todo!()
}
```

### Task 3.2: TypeScript Adapter

```rust
fn parse_typescript(&self, file_path: &Path, source: &str) -> Result<UnifiedParseResult, String> {
    let parser = GenericParser::default_for_language(SupportedLanguage::TypeScript);
    let parse_result = parser.parse(source, file_path.to_str())
        .map_err(|e| format!("Parse error: {:?}", e))?;

    let analyzer = TypeScriptAnalyzer::new();
    let analysis = analyzer.analyze(&parse_result)
        .map_err(|e| format!("Analysis error: {:?}", e))?;

    // Convert TypeScript-specific types...
    // Handle ES modules, interfaces, type aliases, etc.
    todo!()
}
```

### Task 3.3: Ruby/C#/Rust Adapters

Similar patterns for remaining languages.

### Task 3.4: Language Detection Enhancement

**File:** `backend/src/parser_adapter/language_detector.rs`

```rust
use parser_core::parser::SupportedLanguage;
use std::path::Path;

/// Map file extensions to supported languages
pub fn detect_language(file_path: &Path) -> Option<SupportedLanguage> {
    let ext = file_path.extension()?.to_str()?;

    match ext.to_lowercase().as_str() {
        "py" | "pyw" => Some(SupportedLanguage::Python),
        "java" => Some(SupportedLanguage::Java),
        "kt" | "kts" => Some(SupportedLanguage::Kotlin),
        "rb" | "rake" | "gemspec" => Some(SupportedLanguage::Ruby),
        "ts" | "tsx" => Some(SupportedLanguage::TypeScript),
        "js" | "jsx" | "mjs" | "cjs" => Some(SupportedLanguage::JavaScript),
        "cs" => Some(SupportedLanguage::CSharp),
        "rs" => Some(SupportedLanguage::Rust),
        _ => None,
    }
}

/// Check if file should be parsed
pub fn is_parseable(file_path: &Path) -> bool {
    // Skip minified files
    if file_path.to_string_lossy().contains(".min.") {
        return false;
    }

    // Skip node_modules, vendor, etc.
    let path_str = file_path.to_string_lossy();
    if path_str.contains("node_modules") ||
       path_str.contains("vendor") ||
       path_str.contains("__pycache__") ||
       path_str.contains(".git") {
        return false;
    }

    detect_language(file_path).is_some()
}
```

---

## Week 4: Analysis Pipeline

### Task 4.1: Phase 1 Parsing Implementation

**File:** `backend/src/indexing_v2/phase1_parsing.rs`

```rust
use std::path::{Path, PathBuf};
use std::sync::Arc;
use rayon::prelude::*;

use crate::parser_adapter::{GitLabParserAdapter, UnifiedParseResult};
use crate::analysis::DefinitionIndex;
use crate::graph_schema_v2::*;

pub struct Phase1Parsing {
    parser: Arc<GitLabParserAdapter>,
    definition_index: Arc<DefinitionIndex>,
    project_id: String,
}

impl Phase1Parsing {
    pub fn new(
        parser: Arc<GitLabParserAdapter>,
        definition_index: Arc<DefinitionIndex>,
        project_id: String,
    ) -> Self {
        Self {
            parser,
            definition_index,
            project_id,
        }
    }

    /// Parse all files and populate definition index
    pub fn run(&self, source_files: &[PathBuf]) -> Vec<UnifiedParseResult> {
        // Parse files in parallel
        let results: Vec<UnifiedParseResult> = source_files
            .par_iter()
            .filter_map(|file_path| {
                let source = std::fs::read(file_path).ok()?;
                match self.parser.parse_file(file_path, &source) {
                    Ok(mut result) => {
                        // Set project_id for all definitions
                        for def in &mut result.definitions {
                            def.project_id = self.project_id.clone();
                            def.indexed_at = chrono::Utc::now().timestamp();
                        }
                        for imp in &mut result.imports {
                            imp.project_id = self.project_id.clone();
                            imp.indexed_at = chrono::Utc::now().timestamp();
                        }
                        Some(result)
                    }
                    Err(e) => {
                        log::warn!("Failed to parse {:?}: {}", file_path, e);
                        None
                    }
                }
            })
            .collect();

        // Populate definition index (sequential for thread safety)
        for result in &results {
            for def in &result.definitions {
                self.definition_index.insert(def.into());
            }
        }

        log::info!(
            "Phase 1 complete: parsed {} files, {} definitions indexed",
            results.len(),
            self.definition_index.len()
        );

        results
    }
}
```

### Task 4.2: Phase 2 Analysis - Containment

**File:** `backend/src/analysis/containment_analyzer.rs`

```rust
use crate::analysis::DefinitionIndex;
use crate::graph_schema_v2::RelationshipTypeV2;

pub struct ContainmentRelationship {
    pub parent_fqn: String,
    pub child_fqn: String,
    pub relationship_type: RelationshipTypeV2,
}

pub struct ContainmentAnalyzer<'a> {
    definition_index: &'a DefinitionIndex,
}

impl<'a> ContainmentAnalyzer<'a> {
    pub fn new(definition_index: &'a DefinitionIndex) -> Self {
        Self { definition_index }
    }

    /// Build containment relationships using parent_fqn
    pub fn analyze(&self) -> Vec<ContainmentRelationship> {
        let mut relationships = Vec::new();

        // Get all definitions with parent_fqn
        // Note: This is a simplified approach - iterate all definitions
        for def in self.get_all_definitions() {
            if let Some(parent_fqn) = &def.parent_fqn {
                if let Some(parent_def) = self.definition_index.get_by_fqn(parent_fqn) {
                    if let Some(rel_type) = RelationshipTypeV2::containment_from_types(
                        &parent_def.definition_type,
                        &def.definition_type,
                    ) {
                        relationships.push(ContainmentRelationship {
                            parent_fqn: parent_fqn.clone(),
                            child_fqn: def.fqn.clone(),
                            relationship_type: rel_type,
                        });
                    }
                }
            }
        }

        log::info!("Containment analysis: {} relationships", relationships.len());
        relationships
    }

    fn get_all_definitions(&self) -> Vec<crate::analysis::definition_index::IndexedDefinition> {
        // This would need to be implemented in DefinitionIndex
        // For now, return empty - actual implementation would iterate by_fqn
        vec![]
    }
}
```

### Task 4.3: Phase 2 Analysis - Import Resolution

**File:** `backend/src/analysis/import_resolver.rs`

```rust
use std::collections::HashMap;
use std::path::Path;

use crate::analysis::DefinitionIndex;
use crate::parser_adapter::UnifiedParseResult;
use crate::graph_schema_v2::*;

pub struct ImportResolution {
    pub import_fqn: String,  // Source import FQN
    pub target_fqn: String,  // Resolved target FQN
    pub is_external: bool,
}

pub struct OptimizedFileTree {
    /// Normalized file path -> original file path
    normalized_files: HashMap<String, String>,
    /// Directory -> files in directory
    dir_files: HashMap<String, Vec<String>>,
}

impl OptimizedFileTree {
    pub fn new<'a>(file_paths: impl Iterator<Item = &'a str>) -> Self {
        let mut normalized_files = HashMap::new();
        let mut dir_files: HashMap<String, Vec<String>> = HashMap::new();

        for path in file_paths {
            let normalized = path.to_lowercase().replace('\\', "/");
            normalized_files.insert(normalized.clone(), path.to_string());

            if let Some(parent) = Path::new(path).parent() {
                let parent_str = parent.to_string_lossy().to_string();
                dir_files.entry(parent_str)
                    .or_default()
                    .push(path.to_string());
            }
        }

        Self { normalized_files, dir_files }
    }

    /// Find file matching import path
    pub fn find_file(&self, import_path: &str) -> Option<String> {
        // Try direct match
        let normalized = import_path.to_lowercase().replace('\\', "/");
        if let Some(file) = self.normalized_files.get(&normalized) {
            return Some(file.clone());
        }

        // Try with extensions
        for ext in [".py", ".js", ".ts", ".java", ".kt", ".rb", ".rs", ".cs"] {
            let with_ext = format!("{}{}", normalized, ext);
            if let Some(file) = self.normalized_files.get(&with_ext) {
                return Some(file.clone());
            }
        }

        None
    }
}

pub struct ImportResolver<'a> {
    definition_index: &'a DefinitionIndex,
    file_tree: OptimizedFileTree,
}

impl<'a> ImportResolver<'a> {
    pub fn new(
        definition_index: &'a DefinitionIndex,
        parse_results: &[UnifiedParseResult],
    ) -> Self {
        let file_tree = OptimizedFileTree::new(
            parse_results.iter().map(|r| r.file_path.as_str())
        );

        Self { definition_index, file_tree }
    }

    /// Resolve imports to definitions
    pub fn resolve(&self, parse_results: &[UnifiedParseResult]) -> Vec<ImportResolution> {
        let mut resolutions = Vec::new();

        for result in parse_results {
            for import in &result.imports {
                if let Some(resolution) = self.resolve_import(import, &result.file_path) {
                    resolutions.push(resolution);
                }
            }
        }

        log::info!("Import resolution: {} resolved", resolutions.len());
        resolutions
    }

    fn resolve_import(
        &self,
        import: &ImportedSymbolNodeProps,
        current_file: &str,
    ) -> Option<ImportResolution> {
        let import_fqn = format!("{}:{}", import.file_path, import.name);

        // Try to find target file
        if let Some(target_file) = self.resolve_import_path(&import.import_path, current_file) {
            // Look for definition in target file
            let defs = self.definition_index.get_by_file(&target_file);

            // Find matching definition by name
            for def in defs {
                if def.simple_name == import.name {
                    return Some(ImportResolution {
                        import_fqn,
                        target_fqn: def.fqn,
                        is_external: false,
                    });
                }
            }
        }

        // Mark as external if not found locally
        Some(ImportResolution {
            import_fqn,
            target_fqn: import.import_path.clone(),
            is_external: true,
        })
    }

    fn resolve_import_path(&self, import_path: &str, current_file: &str) -> Option<String> {
        // Handle relative imports
        if import_path.starts_with('.') {
            let current_dir = Path::new(current_file).parent()?;
            let resolved = current_dir.join(import_path.trim_start_matches('.'));
            return self.file_tree.find_file(&resolved.to_string_lossy());
        }

        // Handle absolute imports
        self.file_tree.find_file(import_path)
    }
}
```

### Task 4.4: Phase 2 Analysis - Call Resolution

**File:** `backend/src/analysis/call_resolver.rs`

```rust
use crate::analysis::DefinitionIndex;
use crate::parser_adapter::{UnifiedParseResult, UnresolvedReference, ReferenceType};
use crate::graph_schema_v2::RelationshipTypeV2;

pub struct CallRelationship {
    pub from_fqn: String,
    pub to_fqn: String,
    pub relationship_type: RelationshipTypeV2,
    pub confidence: f32,
    pub line: i32,
}

pub struct CallResolver<'a> {
    definition_index: &'a DefinitionIndex,
}

impl<'a> CallResolver<'a> {
    pub fn new(definition_index: &'a DefinitionIndex) -> Self {
        Self { definition_index }
    }

    /// Resolve call references
    pub fn resolve(&self, parse_results: &[UnifiedParseResult]) -> Vec<CallRelationship> {
        let mut relationships = Vec::new();

        for result in parse_results {
            for reference in &result.references {
                if reference.reference_type == ReferenceType::Call {
                    let resolved = self.resolve_call(reference);
                    relationships.extend(resolved);
                }
            }
        }

        log::info!("Call resolution: {} relationships", relationships.len());
        relationships
    }

    fn resolve_call(&self, reference: &UnresolvedReference) -> Vec<CallRelationship> {
        let mut results = Vec::new();

        // Find callable candidates by name
        let candidates = self.definition_index.find_callable_by_name(&reference.target_name);

        match candidates.len() {
            0 => {
                // Unresolved - could log or track for external resolution
            }
            1 => {
                // Single candidate - resolved
                results.push(CallRelationship {
                    from_fqn: reference.from_fqn.clone(),
                    to_fqn: candidates[0].clone(),
                    relationship_type: RelationshipTypeV2::Calls,
                    confidence: 1.0,
                    line: reference.line,
                });
            }
            _ => {
                // Multiple candidates - ambiguous
                // Try to narrow down by scope
                if let Some(best) = self.narrow_by_scope(&candidates, &reference.scope_fqn) {
                    results.push(CallRelationship {
                        from_fqn: reference.from_fqn.clone(),
                        to_fqn: best,
                        relationship_type: RelationshipTypeV2::Calls,
                        confidence: 0.8,
                        line: reference.line,
                    });
                } else {
                    // Still ambiguous
                    for candidate in candidates {
                        results.push(CallRelationship {
                            from_fqn: reference.from_fqn.clone(),
                            to_fqn: candidate,
                            relationship_type: RelationshipTypeV2::AmbiguouslyCalls,
                            confidence: 0.5,
                            line: reference.line,
                        });
                    }
                }
            }
        }

        results
    }

    fn narrow_by_scope(&self, candidates: &[String], scope_fqn: &Option<String>) -> Option<String> {
        let scope = scope_fqn.as_ref()?;

        // Prefer candidates in same file/module
        for candidate in candidates {
            if candidate.starts_with(scope.split('.').next().unwrap_or("")) {
                return Some(candidate.clone());
            }
        }

        // Prefer local scope
        for candidate in candidates {
            // Check if candidate is in parent scope
            let mut current_scope = scope.clone();
            while !current_scope.is_empty() {
                if candidate.starts_with(&current_scope) {
                    return Some(candidate.clone());
                }
                // Move up one level
                if let Some(pos) = current_scope.rfind('.') {
                    current_scope = current_scope[..pos].to_string();
                } else {
                    break;
                }
            }
        }

        None
    }
}
```

### Task 4.5: Pipeline Orchestrator

**File:** `backend/src/indexing_v2/pipeline.rs`

```rust
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use crate::parser_adapter::GitLabParserAdapter;
use crate::analysis::{
    DefinitionIndex,
    containment_analyzer::ContainmentAnalyzer,
    import_resolver::ImportResolver,
    call_resolver::CallResolver,
};
use crate::graph_schema_v2::*;
use crate::db::FalkorDBIngestor;

pub struct IndexingPipelineV2 {
    parser: Arc<GitLabParserAdapter>,
    definition_index: Arc<DefinitionIndex>,
    ingestor: Arc<FalkorDBIngestor>,
    project_id: String,
}

#[derive(Debug)]
pub struct IndexingStats {
    pub files_parsed: usize,
    pub definitions_count: usize,
    pub imports_count: usize,
    pub containment_rels: usize,
    pub import_rels: usize,
    pub call_rels: usize,
    pub phase1_duration_ms: u64,
    pub phase2_duration_ms: u64,
    pub total_duration_ms: u64,
}

impl IndexingPipelineV2 {
    pub fn new(
        ingestor: Arc<FalkorDBIngestor>,
        project_id: String,
    ) -> Self {
        Self {
            parser: Arc::new(GitLabParserAdapter::new()),
            definition_index: Arc::new(DefinitionIndex::new()),
            ingestor,
            project_id,
        }
    }

    pub async fn run(&self, repo_path: &Path) -> Result<IndexingStats, String> {
        let start = Instant::now();

        // Collect source files
        let source_files = self.collect_source_files(repo_path)?;
        log::info!("Found {} source files", source_files.len());

        // === PHASE 1: PARSING ===
        let phase1_start = Instant::now();
        let parse_results = self.phase1_parsing(&source_files);
        let phase1_duration = phase1_start.elapsed();

        // Create nodes
        self.create_nodes(&parse_results)?;

        // === PHASE 2: ANALYSIS ===
        let phase2_start = Instant::now();

        // 2.1 Containment relationships
        let containment_rels = self.phase2_containment();

        // 2.2 Import resolution
        let import_rels = self.phase2_imports(&parse_results);

        // 2.3 Call resolution
        let call_rels = self.phase2_calls(&parse_results);

        let phase2_duration = phase2_start.elapsed();

        // Create relationships
        self.create_relationships(&containment_rels, &import_rels, &call_rels)?;

        // Flush to database
        self.ingestor.flush_all().await?;

        let stats = IndexingStats {
            files_parsed: parse_results.len(),
            definitions_count: self.definition_index.len(),
            imports_count: parse_results.iter().map(|r| r.imports.len()).sum(),
            containment_rels: containment_rels.len(),
            import_rels: import_rels.len(),
            call_rels: call_rels.len(),
            phase1_duration_ms: phase1_duration.as_millis() as u64,
            phase2_duration_ms: phase2_duration.as_millis() as u64,
            total_duration_ms: start.elapsed().as_millis() as u64,
        };

        log::info!("Indexing complete: {:?}", stats);
        Ok(stats)
    }

    fn collect_source_files(&self, repo_path: &Path) -> Result<Vec<PathBuf>, String> {
        use walkdir::WalkDir;
        use crate::parser_adapter::language_detector::is_parseable;

        let files: Vec<PathBuf> = WalkDir::new(repo_path)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
            .filter(|e| is_parseable(e.path()))
            .map(|e| e.path().to_path_buf())
            .collect();

        Ok(files)
    }

    fn phase1_parsing(&self, source_files: &[PathBuf]) -> Vec<crate::parser_adapter::UnifiedParseResult> {
        use crate::indexing_v2::phase1_parsing::Phase1Parsing;

        let phase1 = Phase1Parsing::new(
            self.parser.clone(),
            self.definition_index.clone(),
            self.project_id.clone(),
        );

        phase1.run(source_files)
    }

    fn phase2_containment(&self) -> Vec<crate::analysis::containment_analyzer::ContainmentRelationship> {
        let analyzer = ContainmentAnalyzer::new(&self.definition_index);
        analyzer.analyze()
    }

    fn phase2_imports(&self, parse_results: &[crate::parser_adapter::UnifiedParseResult])
        -> Vec<crate::analysis::import_resolver::ImportResolution>
    {
        let resolver = ImportResolver::new(&self.definition_index, parse_results);
        resolver.resolve(parse_results)
    }

    fn phase2_calls(&self, parse_results: &[crate::parser_adapter::UnifiedParseResult])
        -> Vec<crate::analysis::call_resolver::CallRelationship>
    {
        let resolver = CallResolver::new(&self.definition_index);
        resolver.resolve(parse_results)
    }

    fn create_nodes(&self, parse_results: &[crate::parser_adapter::UnifiedParseResult]) -> Result<(), String> {
        for result in parse_results {
            // Create FileNode
            self.ingestor.add_node(NodeTypeV2::FileNode, &FileNodeProps {
                path: result.file_path.clone(),
                name: Path::new(&result.file_path)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default(),
                language: result.language.clone(),
                project_id: self.project_id.clone(),
                indexed_at: chrono::Utc::now().timestamp(),
                line_count: None,
                file_hash: None,
            })?;

            // Create DefinitionNodes
            for def in &result.definitions {
                self.ingestor.add_node(NodeTypeV2::DefinitionNode, def)?;
            }

            // Create ImportedSymbolNodes
            for imp in &result.imports {
                self.ingestor.add_node(NodeTypeV2::ImportedSymbolNode, imp)?;
            }
        }

        Ok(())
    }

    fn create_relationships(
        &self,
        containment_rels: &[crate::analysis::containment_analyzer::ContainmentRelationship],
        import_rels: &[crate::analysis::import_resolver::ImportResolution],
        call_rels: &[crate::analysis::call_resolver::CallRelationship],
    ) -> Result<(), String> {
        // Containment relationships
        for rel in containment_rels {
            self.ingestor.add_relationship(
                &rel.parent_fqn,
                &rel.child_fqn,
                rel.relationship_type,
                None,
            )?;
        }

        // Import relationships
        for rel in import_rels {
            let rel_type = if rel.is_external {
                RelationshipTypeV2::ImportedSymbolToExternal
            } else {
                RelationshipTypeV2::ImportedSymbolToDefinition
            };
            self.ingestor.add_relationship(
                &rel.import_fqn,
                &rel.target_fqn,
                rel_type,
                None,
            )?;
        }

        // Call relationships
        for rel in call_rels {
            self.ingestor.add_relationship(
                &rel.from_fqn,
                &rel.to_fqn,
                rel.relationship_type,
                Some(serde_json::json!({
                    "confidence": rel.confidence,
                    "line": rel.line,
                })),
            )?;
        }

        Ok(())
    }
}
```

---

## Verification Checklist

### Week 3
- [ ] Java adapter parses classes, methods, interfaces
- [ ] Kotlin adapter handles data classes, companions
- [ ] TypeScript adapter handles interfaces, types
- [ ] Ruby adapter handles modules, singleton methods
- [ ] C# adapter handles namespaces, properties
- [ ] Rust adapter handles traits, impls
- [ ] All adapters produce correct definition_type values

### Week 4
- [ ] Phase 1 parsing runs in parallel
- [ ] DefinitionIndex populated correctly
- [ ] Containment relationships built from parent_fqn
- [ ] Import resolution uses OptimizedFileTree
- [ ] Call resolution handles ambiguous cases
- [ ] Pipeline produces correct IndexingStats
- [ ] All relationships created in FalkorDB

---

## Compatibility Notes

### Enrichment Compatibility ✅
- DefinitionNode.definition_type = "Class", "Method", etc.
- Enrichment queries: `MATCH (n:DefinitionNode {definition_type: 'Class'})`
- Enrichment templates reference definition_type

### Call Graph Compatibility ✅
- CallResolver produces CALLS and AMBIGUOUSLY_CALLS
- is_callable check uses definition_type
- Call graph API can filter by callable types

### Dynamic Node Compatibility ✅
- DynamicNode stored as DefinitionNode with definition_type="DynamicNode"
- Edge rules can reference DefinitionNodes by definition_type
