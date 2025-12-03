# 🤖 AGENT 3: Graph Indexing

## 📋 Overview

**Agent Name**: Graph Indexing Agent  
**Tasks**: P2-014 → P2-019 (6 tasks)  
**Priority**: 🔴 CRITICAL  
**Estimated Time**: 3-4 days  
**Depends On**: Agent 1 (Tree-sitter), Agent 2 (Processors)

---

## 🎯 Mission

Implement the graph indexing system that stores parsed code data in FalkorDB, manages the AST cache, enables parallel parsing, and provides efficient query capabilities. This is the persistence and query layer.

---

## 📁 Files to Create/Modify

### New Files
```
backend/src/indexing/
├── mod.rs                        # Module exports
├── graph_ingestor.rs             # GraphIngestor - FalkorDB writer
├── function_registry.rs          # FunctionRegistryTrie
├── ast_cache.rs                  # LRU AST cache
├── parallel_parser.rs            # Parallel file processing
├── schema/
│   ├── mod.rs
│   ├── nodes.rs                  # Node type definitions
│   └── edges.rs                  # Edge type definitions
└── queries/
    ├── mod.rs
    ├── definition_queries.rs     # Definition lookup queries
    ├── call_graph_queries.rs     # Call graph traversal
    └── search_queries.rs         # Semantic search queries
```

### Modify Files
```
backend/Cargo.toml                # Add falkordb, dashmap dependencies
backend/src/main.rs               # Register indexing module
backend/src/db/mod.rs             # FalkorDB connection pool
```

---

## 📚 Reference Documents

### Primary Specifications
1. **[AST_CACHE_DESIGN.md](../specifications/AST_CACHE_DESIGN.md)** ⭐ PRIMARY
   - Complete cache implementation design
   - DashMap for concurrent access
   - LRU eviction with BTreeMap
   - Memory tracking with AtomicUsize

2. **[ASYNC_SYNC_INTEGRATION.md](../specifications/ASYNC_SYNC_INTEGRATION.md)**
   - Pattern 2: Batch File Parsing with Rayon
   - Parallel processing patterns

3. **[DATABASE_SCHEMA_SPEC.md](../specifications/DATABASE_SCHEMA_SPEC.md)**
   - FalkorDB graph schema
   - Node and edge types
   - Cypher queries

4. **[DATA_ENRICHMENT_SPEC.md](../specifications/DATA_ENRICHMENT_SPEC.md)**
   - Vector embeddings generation
   - Semantic search integration

### Python Reference Implementation
```
refer_python_source/codebase_rag/
├── graph_updater.py              # Graph update logic
├── graph_loader.py               # Graph loading
├── vector_store.py               # Vector storage
└── embedder.py                   # Embedding generation
```

---

## 📝 Task Details

### P2-014: FunctionRegistryTrie

**Description**: Implement trie-based function registry for O(1) lookup

**Reference**: `STATIC_ANALYSIS_SPECIFICATION.md` - "FunctionRegistryTrie" section

**Design**:
```rust
use dashmap::DashMap;

/// Trie node for function name lookup
#[derive(Debug, Default)]
pub struct TrieNode {
    /// Children nodes (package component → child)
    children: DashMap<String, TrieNode>,
    
    /// Full qualified names that end at this node
    entries: Vec<RegistryEntry>,
}

#[derive(Debug, Clone)]
pub struct RegistryEntry {
    pub qualified_name: String,
    pub kind: DefinitionKind,
    pub file_path: PathBuf,
    pub location: SourceLocation,
}

pub struct FunctionRegistryTrie {
    root: TrieNode,
    
    /// Reverse index: file → definitions in file
    file_index: DashMap<PathBuf, Vec<String>>,
    
    /// Statistics
    total_entries: AtomicUsize,
}

impl FunctionRegistryTrie {
    /// Insert a definition
    pub fn insert(&self, entry: RegistryEntry) {
        let components = self.parse_qualified_name(&entry.qualified_name);
        let mut current = &self.root;
        
        for component in &components {
            current = current.children
                .entry(component.clone())
                .or_default();
        }
        
        current.entries.push(entry.clone());
        self.file_index
            .entry(entry.file_path.clone())
            .or_default()
            .push(entry.qualified_name);
        
        self.total_entries.fetch_add(1, Ordering::Relaxed);
    }
    
    /// Lookup by qualified name
    pub fn lookup(&self, qualified_name: &str) -> Option<RegistryEntry> {
        let components = self.parse_qualified_name(qualified_name);
        let mut current = &self.root;
        
        for component in &components {
            current = current.children.get(component)?;
        }
        
        current.entries.first().cloned()
    }
    
    /// Prefix search for autocomplete
    pub fn search_prefix(&self, prefix: &str) -> Vec<RegistryEntry>;
    
    /// Remove all entries for a file
    pub fn remove_file(&self, path: &Path);
}
```

**Acceptance Criteria**:
- [ ] O(k) insert/lookup where k = name depth
- [ ] Thread-safe concurrent access
- [ ] Prefix search for autocomplete
- [ ] File-based removal for updates

---

### P2-015: Parallel File Parsing

**Description**: Implement parallel processing of multiple files

**Reference**: `ASYNC_SYNC_INTEGRATION.md` - Pattern 2

**Design**:
```rust
use rayon::prelude::*;
use tokio::sync::mpsc;

pub struct ParallelParser {
    parser_pool: Arc<ParserPool>,
    processor_factory: Arc<ProcessorFactory>,
    cache: Arc<ASTCache>,
    
    /// Number of worker threads
    parallelism: usize,
}

impl ParallelParser {
    /// Parse multiple files in parallel
    pub async fn parse_batch(
        &self,
        files: Vec<PathBuf>,
        progress: Option<mpsc::Sender<ProgressUpdate>>,
    ) -> Result<Vec<ProcessingResult>, IndexingError> {
        // Use spawn_blocking to run Rayon in tokio context
        let parser = self.clone();
        let results = tokio::task::spawn_blocking(move || {
            files.par_iter()
                .map(|path| parser.parse_single_file(path))
                .collect::<Vec<_>>()
        }).await?;
        
        // Filter errors and collect successes
        let mut successes = Vec::new();
        for result in results {
            match result {
                Ok(r) => successes.push(r),
                Err(e) => tracing::warn!("Parse error: {}", e),
            }
        }
        
        Ok(successes)
    }
    
    /// Parse single file with caching
    fn parse_single_file(&self, path: &Path) -> Result<ProcessingResult, ParserError> {
        // Check cache first
        if let Some(cached) = self.cache.get(path) {
            return Ok(cached);
        }
        
        // Parse and process
        let source = std::fs::read(path)?;
        let tree = self.parser_pool.parse(path, &source)?;
        let result = self.processor_factory.process_file(path, &tree, &source)?;
        
        // Cache the result
        self.cache.insert(path.to_path_buf(), result.clone());
        
        Ok(result)
    }
}
```

**Progress Reporting**:
```rust
#[derive(Debug, Clone)]
pub struct ProgressUpdate {
    pub files_completed: usize,
    pub files_total: usize,
    pub current_file: Option<PathBuf>,
    pub errors: usize,
}
```

**Acceptance Criteria**:
- [ ] Parallel processing with Rayon
- [ ] Progress reporting via channel
- [ ] Error collection without stopping
- [ ] Cache integration

---

### P2-016: AST Cache Implementation

**Description**: Implement LRU cache for parsed ASTs

**Reference**: `AST_CACHE_DESIGN.md` - ENTIRE DOCUMENT

**Design** (from spec):
```rust
use dashmap::DashMap;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

pub struct ASTCache {
    /// Main storage: path → cached entry
    cache: DashMap<PathBuf, CacheEntry>,
    
    /// LRU tracking: access_time → path
    lru_index: parking_lot::RwLock<BTreeMap<u64, PathBuf>>,
    
    /// Global access counter for LRU
    access_counter: AtomicU64,
    
    /// Current memory usage
    current_memory: AtomicUsize,
    
    /// Maximum memory limit
    max_memory: usize,
}

#[derive(Debug)]
struct CacheEntry {
    /// The cached processing result
    result: ProcessingResult,
    
    /// File hash for invalidation
    file_hash: u64,
    
    /// Last access time (for LRU)
    last_access: AtomicU64,
    
    /// Estimated memory size
    memory_size: usize,
}

impl ASTCache {
    pub fn new(max_memory_mb: usize) -> Self {
        Self {
            cache: DashMap::new(),
            lru_index: parking_lot::RwLock::new(BTreeMap::new()),
            access_counter: AtomicU64::new(0),
            current_memory: AtomicUsize::new(0),
            max_memory: max_memory_mb * 1024 * 1024,
        }
    }
    
    /// Get cached result, returns None if not cached or stale
    pub fn get(&self, path: &Path) -> Option<ProcessingResult> {
        let entry = self.cache.get(path)?;
        
        // Check if file changed
        let current_hash = self.compute_file_hash(path).ok()?;
        if entry.file_hash != current_hash {
            drop(entry);
            self.cache.remove(path);
            return None;
        }
        
        // Update access time
        let access_time = self.access_counter.fetch_add(1, Ordering::Relaxed);
        entry.last_access.store(access_time, Ordering::Relaxed);
        
        Some(entry.result.clone())
    }
    
    /// Insert into cache, evicting if necessary
    pub fn insert(&self, path: PathBuf, result: ProcessingResult) {
        let file_hash = self.compute_file_hash(&path).unwrap_or(0);
        let memory_size = self.estimate_size(&result);
        
        // Evict if over memory limit
        while self.current_memory.load(Ordering::Relaxed) + memory_size > self.max_memory {
            if !self.evict_one() {
                break;
            }
        }
        
        let access_time = self.access_counter.fetch_add(1, Ordering::Relaxed);
        
        let entry = CacheEntry {
            result,
            file_hash,
            last_access: AtomicU64::new(access_time),
            memory_size,
        };
        
        // Track memory
        self.current_memory.fetch_add(memory_size, Ordering::Relaxed);
        
        // Update LRU index
        {
            let mut lru = self.lru_index.write();
            lru.insert(access_time, path.clone());
        }
        
        self.cache.insert(path, entry);
    }
    
    /// Evict least recently used entry
    fn evict_one(&self) -> bool {
        let mut lru = self.lru_index.write();
        if let Some((_, path)) = lru.pop_first() {
            if let Some((_, entry)) = self.cache.remove(&path) {
                self.current_memory.fetch_sub(entry.memory_size, Ordering::Relaxed);
                return true;
            }
        }
        false
    }
    
    /// Invalidate cache for a file
    pub fn invalidate(&self, path: &Path) {
        if let Some((_, entry)) = self.cache.remove(path) {
            self.current_memory.fetch_sub(entry.memory_size, Ordering::Relaxed);
        }
    }
}
```

**Acceptance Criteria**:
- [ ] LRU eviction when memory limit reached
- [ ] File hash invalidation
- [ ] Thread-safe concurrent access
- [ ] Memory tracking

---

### P2-017: GraphIngestor - Node Creation

**Description**: Create graph nodes in FalkorDB

**Reference**: `DATABASE_SCHEMA_SPEC.md` - Graph schema

**Node Types**:
```rust
pub enum NodeType {
    Function,
    Class,
    Method,
    Module,
    File,
    Parameter,
    Variable,
}

pub struct NodeCreator {
    graph_client: Arc<FalkorDBClient>,
}

impl NodeCreator {
    /// Create or update a function node
    pub async fn upsert_function(&self, def: &Definition) -> Result<NodeId, IndexingError> {
        let query = r#"
            MERGE (f:Function {qualified_name: $qn})
            SET f.name = $name,
                f.file_path = $file,
                f.start_line = $start_line,
                f.end_line = $end_line,
                f.parameters = $params,
                f.return_type = $return_type,
                f.visibility = $visibility,
                f.docstring = $docstring,
                f.embedding = $embedding
            RETURN id(f) as node_id
        "#;
        
        let params = hashmap! {
            "qn" => def.qualified_name.clone(),
            "name" => def.name.clone(),
            "file" => def.location.file.to_string_lossy(),
            "start_line" => def.location.start_line,
            "end_line" => def.location.end_line,
            "params" => serde_json::to_string(&def.parameters)?,
            "return_type" => def.return_type.clone().unwrap_or_default(),
            "visibility" => def.visibility.to_string(),
            "docstring" => def.docstring.clone().unwrap_or_default(),
            "embedding" => def.embedding.as_ref().map(|e| e.to_vec()),
        };
        
        self.graph_client.execute(query, params).await
    }
    
    /// Create class node with methods
    pub async fn upsert_class(&self, class: &ClassInfo) -> Result<NodeId, IndexingError>;
    
    /// Create module node
    pub async fn upsert_module(&self, module: &ModuleInfo) -> Result<NodeId, IndexingError>;
}
```

**Acceptance Criteria**:
- [ ] Create all node types
- [ ] Upsert logic (update if exists)
- [ ] Batch insertion for performance
- [ ] Error handling with retry

---

### P2-018: GraphIngestor - Edge Creation

**Description**: Create relationship edges in FalkorDB

**Edge Types**:
```rust
pub enum EdgeType {
    Calls,           // Function CALLS Function
    Contains,        // Class CONTAINS Method
    Inherits,        // Class INHERITS Class
    Implements,      // Class IMPLEMENTS Interface
    Imports,         // Module IMPORTS Module
    Returns,         // Function RETURNS Type
    HasParameter,    // Function HAS_PARAMETER Parameter
}

pub struct EdgeCreator {
    graph_client: Arc<FalkorDBClient>,
}

impl EdgeCreator {
    /// Create CALLS edge from call site
    pub async fn create_calls_edge(&self, call: &CallSite) -> Result<(), IndexingError> {
        let query = r#"
            MATCH (caller {qualified_name: $caller})
            MATCH (callee {qualified_name: $callee})
            MERGE (caller)-[r:CALLS]->(callee)
            SET r.line = $line,
                r.call_type = $call_type,
                r.confidence = $confidence
        "#;
        
        let params = hashmap! {
            "caller" => call.caller.clone(),
            "callee" => call.callee.clone(),
            "line" => call.location.start_line,
            "call_type" => call.call_type.to_string(),
            "confidence" => call.confidence,
        };
        
        self.graph_client.execute(query, params).await
    }
    
    /// Create INHERITS edge
    pub async fn create_inherits_edge(
        &self, 
        child: &str, 
        parent: &str
    ) -> Result<(), IndexingError>;
    
    /// Create IMPORTS edge
    pub async fn create_imports_edge(
        &self,
        importer: &str,
        imported: &str,
        alias: Option<&str>,
    ) -> Result<(), IndexingError>;
}
```

**Acceptance Criteria**:
- [ ] Create all edge types
- [ ] Handle missing nodes gracefully
- [ ] Batch edge creation
- [ ] Update edge properties on re-index

---

### P2-019: Query Layer

**Description**: Implement efficient graph queries

**Reference**: `DATABASE_SCHEMA_SPEC.md` - Query patterns

**Queries**:
```rust
pub struct QueryService {
    graph_client: Arc<FalkorDBClient>,
}

impl QueryService {
    /// Find all callers of a function
    pub async fn get_callers(&self, qualified_name: &str) -> Result<Vec<CallInfo>, QueryError> {
        let query = r#"
            MATCH (caller)-[r:CALLS]->(callee {qualified_name: $qn})
            RETURN caller.qualified_name as caller_qn,
                   caller.file_path as file,
                   r.line as line,
                   r.call_type as call_type
            ORDER BY caller.qualified_name
        "#;
        
        self.graph_client.query(query, hashmap!{"qn" => qualified_name}).await
    }
    
    /// Find all callees of a function
    pub async fn get_callees(&self, qualified_name: &str) -> Result<Vec<CallInfo>, QueryError>;
    
    /// Get full call chain (transitive callers/callees)
    pub async fn get_call_chain(
        &self,
        qualified_name: &str,
        direction: Direction,
        max_depth: usize,
    ) -> Result<CallGraph, QueryError>;
    
    /// Find class hierarchy
    pub async fn get_class_hierarchy(&self, class_name: &str) -> Result<ClassTree, QueryError>;
    
    /// Semantic search by embedding
    pub async fn semantic_search(
        &self,
        query_embedding: &[f32],
        limit: usize,
    ) -> Result<Vec<SearchResult>, QueryError>;
}
```

**Acceptance Criteria**:
- [ ] All query types implemented
- [ ] Pagination support
- [ ] Response caching
- [ ] Query performance monitoring

---

## ✅ Definition of Done

1. **All 6 tasks completed** with passing tests
2. **Unit tests** for each component (≥85% coverage)
3. **Integration test**: Full indexing pipeline
4. **Performance**: Index 10K file project in <5 min
5. **Memory**: Cache stays under configured limit
6. **Documentation**: API docs + architecture diagram

---

## 🧪 Test Files Location

```
backend/tests/
├── unit/
│   └── indexing/
│       ├── function_registry_test.rs
│       ├── ast_cache_test.rs
│       ├── parallel_parser_test.rs
│       ├── node_creator_test.rs
│       └── edge_creator_test.rs
└── integration/
    └── full_indexing_test.rs
```

---

## 🚀 Getting Started

```bash
# 1. Read the cache design spec
cat docs/specifications/AST_CACHE_DESIGN.md

# 2. Review the database schema
cat docs/specifications/DATABASE_SCHEMA_SPEC.md

# 3. Check Python reference
cat refer_python_source/codebase_rag/graph_updater.py

# 4. Create indexing module
mkdir -p backend/src/indexing/schema
mkdir -p backend/src/indexing/queries

# 5. Start with P2-014 (Registry), then P2-016 (Cache)
# Then P2-015 (Parallel), P2-017/18 (Graph), P2-019 (Queries)
```

---

## 📞 Dependencies & Handoffs

### From Agent 2
Required inputs:
- `ProcessingResult` - Contains definitions, calls, imports
- `Definition`, `CallSite`, `Import` structs

### To Agent 4
Outputs for Real-time Updates:
- `FunctionRegistryTrie` - For incremental updates
- `ASTCache` - For invalidation
- `GraphIngestor` - For delta writes

---

## ⚠️ FalkorDB Setup

Ensure FalkorDB is running:
```bash
# Check docker-compose.yml for FalkorDB config
docker-compose up -d falkordb

# Default connection:
# Host: localhost
# Port: 6379 (Redis protocol)
# Graph name: codebase
```

**Rust Client**:
```toml
[dependencies]
redis = { version = "0.24", features = ["tokio-comp"] }
```

FalkorDB uses Redis protocol with graph commands:
```rust
// Example query execution
let mut cmd = redis::cmd("GRAPH.QUERY");
cmd.arg("codebase").arg(cypher_query);
let result: Vec<Vec<redis::Value>> = cmd.query_async(&mut conn).await?;
```
