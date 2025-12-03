# AST Parsing and Semantic Embedding Specification

## Overview

This document specifies the **three-step process** for code analysis in the Graph-Code system:
- **Step 1**: AST Parsing - Extract code structure using Tree-sitter
- **Step 2**: Data Enrichment - Extract business/architectural context using LLM APIs (NEW)
- **Step 3**: Semantic Embedding - Generate vector embeddings using source code + enrichment data

**Status**: This specification documents current weaknesses as implementation requirements for the Rust migration.

**NEW: Step 2 (Data Enrichment)** - See [DATA_ENRICHMENT_SPEC.md](DATA_ENRICHMENT_SPEC.md) for full specification.
- Uses LLM APIs (OpenAI/Claude/Gemini) to extract 30+ metadata fields per entity
- Enriches Classes with: feature mapping, layer, architectural role, design patterns, business purpose, complexity analysis, code smells, security concerns, etc.
- Enriches Methods with: business purpose, logic step breakdown, error scenarios, performance characteristics, test scenarios, etc.
- Enriches Modules with: module role, cohesion level, business capabilities, etc.
- Benefits: 3-5x better semantic search quality, automatic documentation generation, architectural insights

## Architecture Decision: FalkorDB Vector Index vs Qdrant

### Decision: Use FalkorDB Vector Index (Native Integration)

After analyzing both options, we will use **FalkorDB's native vector index** instead of separate Qdrant:

**Rationale**:

1. **Unified Storage** ✅
   - Single database for graph + vectors (FalkorDB supports HNSW vector index since v4.0)
   - Eliminates dual-database complexity
   - Atomic transactions across graph and vectors
   - Simpler backup/restore (one system)

2. **Performance** ✅
   - No network hop between graph query and vector search
   - Can combine Cypher graph traversal with vector similarity in single query
   - True hybrid search: `MATCH (n:Function) CALL db.idx.vector.queryNodes('Function', 'embedding', 10, $query_vector)`
   - Reduced latency (1 DB vs 2 DBs)

3. **Multi-Tenancy** ✅
   - Graph-per-tenant model works for vectors too
   - Vector index per tenant graph (no separate collection management)
   - Consistent isolation model

4. **Operational Simplicity** ✅
   - One database to monitor, scale, backup
   - Fewer dependencies in deployment
   - Lower infrastructure cost

**FalkorDB Vector Capabilities** ([source](https://docs.falkordb.com/cypher/indexing/vector-index)):
- **HNSW index**: Supports 768-dim embeddings with cosine/euclidean similarity
- **Hybrid search**: Combine vector similarity + property filters + graph traversal
- **Memory efficiency**: ~3GB for 1M vectors @ 768 dims (same as Qdrant)
- **Multi-entity**: Index both nodes AND relationships (Qdrant can't do graph relationships)

**Migration Path**:
- Phase 1-2: Keep Qdrant alongside FalkorDB
- Phase 3: Migrate embeddings to FalkorDB vector index
- Phase 4: Deprecate Qdrant dependency

**Comparison: Qdrant vs FalkorDB Vector**

| Feature | Qdrant (Separate) | FalkorDB Vector (Native) | Winner |
|---------|-------------------|--------------------------|--------|
| **Storage** | Separate database | Unified graph database | **FalkorDB** ✅ |
| **Vector Algorithm** | HNSW | HNSW (same) | Tie |
| **Memory (1M @ 768-dim)** | ~3GB | ~3GB (same) | Tie |
| **Hybrid Search** | 2 queries (Qdrant + Memgraph) | 1 Cypher query | **FalkorDB** ✅ |
| **Hybrid Latency** | 40-150ms | 20-50ms | **FalkorDB** ✅ |
| **Graph Traversal** | Not possible | Native (e.g., find callers) | **FalkorDB** ✅ |
| **Multi-Tenancy** | Collection per tenant | Graph per tenant | **FalkorDB** ✅ |
| **Transaction Safety** | No atomicity across DBs | Atomic graph+vector ops | **FalkorDB** ✅ |
| **Backup/Restore** | 2 systems | 1 system | **FalkorDB** ✅ |
| **Operational Cost** | 2 DBs to manage | 1 DB | **FalkorDB** ✅ |
| **Maturity** | Very mature (2019) | Newer (v4.0 in 2024) | Qdrant |
| **Ecosystem** | Large (LangChain, etc.) | Growing | Qdrant |
| **Pure Vector Perf** | Excellent | Good (slightly slower) | Qdrant |

**Decision: FalkorDB Vector wins** (9 vs 2)

The only areas where Qdrant has an edge are maturity and pure vector performance. However, these are outweighed by:
1. **Unified architecture** eliminates dual-database complexity
2. **Hybrid queries** are 2-3x faster with single query execution
3. **Graph-aware search** is impossible with Qdrant alone
4. **Operational simplicity** reduces infrastructure cost and failure modes

**References**:
- [FalkorDB 4.0 Vector Search Release](https://www.falkordb.com/blog/released-falkordb-4-0-a1-vector-search-index-bolt-protocol/)
- [Vector Index Documentation](https://docs.falkordb.com/cypher/indexing/vector-index)
- [FalkorDB vs Neo4j for AI](https://www.falkordb.com/blog/falkordb-vs-neo4j-for-ai-applications/)

## Current Implementation Analysis

### Step 1: AST Parsing Architecture

#### 1.1 Current Design

**Core Components**:
- **Parser Pool**: Tree-sitter parsers managed per language
- **ProcessorFactory**: Dependency injection container for all processors
- **Multi-Pass Processing Pipeline**:
  - **Pass 1**: Structure identification (packages, folders)
  - **Pass 2**: File processing and definition extraction
  - **Pass 3**: Function call resolution
  - **Pass 4**: Semantic embedding generation (optional)

**File**: [graph_updater.py](codebase_rag/graph_updater.py)

```python
class GraphUpdater:
    def run(self) -> None:
        # Pass 1: Structure
        self.factory.structure_processor.identify_structure()

        # Pass 2: Definitions (with AST caching)
        self._process_files()

        # Pass 3: Call relationships
        self._process_function_calls()

        # Pass 4: Embeddings (if semantic deps available)
        self._generate_semantic_embeddings()
```

#### 1.2 AST Caching Strategy

**Implementation**: [graph_updater.py:166-255](codebase_rag/graph_updater.py#L166-L255)

```python
class BoundedASTCache:
    """LRU cache with size and memory limits."""

    def __init__(self, max_entries: int = 1000, max_memory_mb: int = 500):
        self.cache = OrderedDict()  # LRU eviction
        self.max_entries = max_entries
        self.max_memory_bytes = max_memory_mb * 1024 * 1024
```

**Benefits**:
- Avoids re-parsing files during call resolution (Pass 3)
- Memory-bounded to prevent OOM on large codebases
- LRU eviction policy prioritizes recently used ASTs

**Limitations**:
- Memory estimation is rough (uses `sys.getsizeof`)
- No persistence across restarts
- Single-threaded access only

#### 1.3 Parser Management

**Current Approach**: Global parser dictionary per language

**File**: [parser_loader.py](codebase_rag/parser_loader.py)

```python
def load_parsers() -> tuple[dict[str, Parser], dict[str, Any]]:
    """Load all Tree-sitter parsers and queries."""
    parsers = {}
    for lang_config in get_all_language_configs():
        parser = Parser()
        parser.set_language(Language(lang_config.library_path))
        parsers[lang_config.name] = parser
    return parsers, queries
```

**Issues**:
- Tree-sitter parsers are **not thread-safe**
- Single parser instance per language limits parallelism
- No parser pooling for concurrent processing

### Step 2: Semantic Embedding Architecture

#### 2.1 Current Design

**Embedding Model**: Microsoft UniXcoder
- **Architecture**: RoBERTa-based encoder (125M parameters)
- **Embedding Dimension**: 768
- **Max Token Length**: 512 tokens
- **Model Loading**: Singleton pattern with `@lru_cache(maxsize=1)`

**File**: [embedder.py](codebase_rag/embedder.py)

```python
@functools.lru_cache(maxsize=1)
def get_model() -> UniXcoder:
    model = UniXcoder("microsoft/unixcoder-base")
    model.eval()
    if torch.cuda.is_available():
        model = model.cuda()
    return model

def embed_code(code: str, max_length: int = 512) -> list[float]:
    """Generate 768-dim embedding."""
    model = get_model()
    tokens = model.tokenize([code], max_length=max_length)
    with torch.no_grad():
        _, sentence_embeddings = model(tokens_tensor)
    return sentence_embeddings[0].tolist()
```

#### 2.2 Vector Storage

**Vector Database**: Qdrant (disk-based)
- **Storage Path**: `./.qdrant_code_embeddings`
- **Collection**: `code_embeddings`
- **Distance Metric**: Cosine similarity
- **Dimension**: 768

**File**: [vector_store.py](codebase_rag/vector_store.py)

```python
def store_embedding(node_id: int, embedding: list[float], qualified_name: str) -> None:
    client = get_qdrant_client()
    client.upsert(
        collection_name="code_embeddings",
        points=[PointStruct(
            id=node_id,
            vector=embedding,
            payload={"node_id": node_id, "qualified_name": qualified_name}
        )]
    )
```

#### 2.3 Embedding Generation Workflow

**Trigger**: After Pass 3 (call resolution) completes

**File**: [graph_updater.py:445-509](codebase_rag/graph_updater.py#L445-L509)

```python
def _generate_semantic_embeddings(self) -> None:
    # Query all Function and Method nodes
    query = """
    MATCH (m:Module)-[:DEFINES]->(n)
    WHERE n:Function OR n:Method
    RETURN id(n) AS node_id, n.qualified_name,
           n.start_line, n.end_line, m.path
    """

    for result in results:
        source_code = self._extract_source_code(...)
        if source_code:
            embedding = embed_code(source_code)
            store_embedding(node_id, embedding, qualified_name)
```

**Scope**: Only Function and Method nodes are embedded
- Classes, interfaces, types are **not** embedded
- Module-level code is **not** embedded

#### 2.4 Semantic Search

**File**: [tools/semantic_search.py](codebase_rag/tools/semantic_search.py)

**Workflow**:
1. Embed user query using same UniXcoder model
2. Search Qdrant for top-k similar vectors
3. Retrieve node metadata from Memgraph using node IDs
4. Return results with similarity scores

```python
def semantic_code_search(query: str, top_k: int = 5) -> list[dict]:
    query_embedding = embed_code(query)
    search_results = search_embeddings(query_embedding, top_k)  # Qdrant

    # Fetch from Memgraph
    cypher_query = """
    MATCH (n) WHERE id(n) IN [...]
    RETURN id(n), n.qualified_name, labels(n), n.name
    """
    return formatted_results  # [{node_id, qualified_name, type, score}]
```

## Implementation Requirements (Derived from Weaknesses)

**This section converts all identified weaknesses into concrete implementation requirements for the Rust refactor.**

### REQ-1: Parallel AST Parsing [CRITICAL]

**Current Issue**: Single-threaded processing with non-thread-safe parsers

**Requirements**:
- ✅ **REQ-1.1**: Implement thread-safe parser pool (one parser per thread)
- ✅ **REQ-1.2**: Use Rayon for parallel file processing across CPU cores
- ✅ **REQ-1.3**: Implement DashMap for concurrent AST cache
- ✅ **REQ-1.4**: Target 5-10x speedup for large codebases (10K+ files)
- ✅ **REQ-1.5**: Ensure zero data races with Rust's ownership system

**Success Criteria**: Parse 10,000 files in <60 seconds (vs 5-10 minutes currently)

### REQ-2: Incremental Parsing [CRITICAL]

**Current Issue**: Full file re-parse on every edit, Tree-sitter incremental parsing unused

**Requirements**:
- ✅ **REQ-2.1**: Use Tree-sitter's `tree.edit()` API for incremental parsing
- ✅ **REQ-2.2**: Track file versions and maintain previous parse trees
- ✅ **REQ-2.3**: Compute minimal InputEdit from text diffs
- ✅ **REQ-2.4**: Reuse unchanged subtrees to avoid redundant parsing
- ✅ **REQ-2.5**: Target 30-100x speedup for small edits

**Success Criteria**: Update single function in <100ms (vs 5-15s currently)

### REQ-3: Memory-Efficient AST Caching [HIGH]

**Current Issue**: Rough memory estimation, no disk backing, 500MB+ memory usage

**Requirements**:
- ✅ **REQ-3.1**: Implement disk-backed cache with memory tier
- ✅ **REQ-3.2**: Use accurate memory tracking (not sys.getsizeof)
- ✅ **REQ-3.3**: Serialize AST to disk for persistence across restarts
- ✅ **REQ-3.4**: Implement configurable memory budget (default 512MB)
- ✅ **REQ-3.5**: Use LRU eviction with disk fallback

**Success Criteria**: 50-90% faster startup on subsequent runs, max 512MB memory

### REQ-4: Smart Real-Time Updates [CRITICAL]

**Current Issue**: Deletes ALL CALLS edges on every file change (O(N) cost)

**Requirements**:
- ✅ **REQ-4.1**: Implement `AffectedScopeAnalyzer` to detect change scope
- ✅ **REQ-4.2**: For local changes: Only update affected function's edges (O(1))
- ✅ **REQ-4.3**: For file changes: Only update edges involving that file (O(F))
- ✅ **REQ-4.4**: For API changes: Full recalculation (O(N)) only when necessary
- ✅ **REQ-4.5**: Track function signatures to detect API-breaking changes

**Success Criteria**: Local edits update in <500ms (vs 5-15s currently)

### REQ-5: Batched Embedding Generation [CRITICAL]

**Current Issue**: Sequential embedding (one at a time), 10-100x slower than optimal

**Requirements**:
- ✅ **REQ-5.1**: Implement batched inference (batch size 16-32)
- ✅ **REQ-5.2**: Use ONNX Runtime for 2-5x speedup over PyTorch
- ✅ **REQ-5.3**: Support GPU acceleration with automatic fallback to CPU
- ✅ **REQ-5.4**: Parallel batch processing with async streams (4 concurrent batches)
- ✅ **REQ-5.5**: Auto-tune batch size based on available GPU memory

**Success Criteria**: Embed 1000 functions in <2s on GPU (vs 30-60s currently)

### REQ-6: Expanded Embedding Scope [HIGH]

**Current Issue**: Only functions/methods embedded, missing classes/interfaces/modules

**Requirements**:
- ✅ **REQ-6.1**: Embed Function nodes (existing)
- ✅ **REQ-6.2**: Embed Method nodes (existing)
- ✅ **REQ-6.3**: Embed Class nodes with signatures + docstrings
- ✅ **REQ-6.4**: Embed Interface nodes with method signatures
- ✅ **REQ-6.5**: Embed Module nodes with exports + docstrings
- ✅ **REQ-6.6**: Include docstrings/comments in embedding input
- ✅ **REQ-6.7**: Configurable scope (enable/disable per entity type)

**Success Criteria**: 3-5x more entities embedded, improved search coverage

### REQ-7: Real-Time Embedding Updates [CRITICAL]

**Current Issue**: Embeddings not updated in real-time, search results become stale

**Requirements**:
- ✅ **REQ-7.1**: Implement background worker queue for embedding updates
- ✅ **REQ-7.2**: On file change: Enqueue affected entities for re-embedding
- ✅ **REQ-7.3**: On entity delete: Remove embedding from vector store
- ✅ **REQ-7.4**: Eventually consistent: <1s latency from code change to embedding update
- ✅ **REQ-7.5**: Non-blocking: Don't delay graph updates waiting for embeddings

**Success Criteria**: Embeddings updated within 1s of file change

### REQ-8: Multi-Tenant Vector Storage [CRITICAL]

**Current Issue**: Single global collection, no tenant isolation

**Requirements**:
- ✅ **REQ-8.1**: Use FalkorDB native vector index (HNSW)
- ✅ **REQ-8.2**: Vector index per tenant graph (automatic isolation)
- ✅ **REQ-8.3**: Store embeddings as node properties: `n.embedding = [...]`
- ✅ **REQ-8.4**: Create vector index on tenant graph creation
- ✅ **REQ-8.5**: Clean up vector index on tenant deletion

**Success Criteria**: Complete tenant isolation, no cross-tenant embedding leaks

### REQ-9: Hybrid Search [HIGH]

**Current Issue**: Pure vector search, ignores qualified names and exact matches

**Requirements**:
- ✅ **REQ-9.1**: Implement keyword search on qualified_name (fuzzy match)
- ✅ **REQ-9.2**: Implement vector similarity search via FalkorDB vector index
- ✅ **REQ-9.3**: Merge results with weighted scoring (70% vector, 30% keyword)
- ✅ **REQ-9.4**: Support filters: entity type, file path, language
- ✅ **REQ-9.5**: Single Cypher query combining graph + vector + keyword

**Success Criteria**: Better precision than pure vector, handles typos + abbreviations

### REQ-10: Chunking for Long Functions [MEDIUM]

**Current Issue**: 512 token limit truncates long functions, loses context

**Requirements**:
- ✅ **REQ-10.1**: Detect functions >512 tokens
- ✅ **REQ-10.2**: Split into overlapping chunks (256 tokens, 64 overlap)
- ✅ **REQ-10.3**: Store multiple embeddings per function with byte ranges
- ✅ **REQ-10.4**: Search uses max-pooling across chunks
- ✅ **REQ-10.5**: Configurable chunk size and overlap

**Success Criteria**: No information loss for functions up to 2048 tokens

### REQ-11: Model Optimization [MEDIUM]

**Current Issue**: 125M parameter model slow on CPU, 500MB RAM

**Requirements**:
- ✅ **REQ-11.1**: Export UniXcoder to ONNX format
- ✅ **REQ-11.2**: Support ONNX Runtime (primary) and Candle (fallback)
- ✅ **REQ-11.3**: Quantize model to INT8 for CPU inference (2-4x faster)
- ✅ **REQ-11.4**: Optional: Distilled model (66M params, 384-dim) for CPU-only deployments
- ✅ **REQ-11.5**: Benchmark and document CPU vs GPU performance

**Success Criteria**: 2-5x faster inference, <300MB RAM on CPU

### REQ-12: FalkorDB Vector Integration [CRITICAL]

**Current Issue**: Using separate Qdrant, dual-database complexity

**Requirements**:
- ✅ **REQ-12.1**: Create vector index on entity nodes: `CREATE VECTOR INDEX FOR (n:Function) ON (n.embedding) OPTIONS {dimension:768, similarityFunction:'cosine'}`
- ✅ **REQ-12.2**: Store embeddings as Float32Array properties
- ✅ **REQ-12.3**: Query via `db.idx.vector.queryNodes()` procedure
- ✅ **REQ-12.4**: Combine with Cypher for hybrid queries
- ✅ **REQ-12.5**: Migrate existing Qdrant embeddings to FalkorDB

**Success Criteria**: Single database, atomic graph+vector operations, <50ms hybrid search

### REQ-13: LLM-Based Data Enrichment [HIGH]

**Current Issue**: Embeddings only use raw source code, missing business/architectural context

**Requirements**:
- ✅ **REQ-13.1**: System Overview extraction using LLM (architecture, tech stack, domains)
- ✅ **REQ-13.2**: Class enrichment with 30+ metadata fields (feature, layer, role, patterns, complexity, etc.)
- ✅ **REQ-13.3**: Method enrichment with logic steps, error scenarios, performance profile, test scenarios
- ✅ **REQ-13.4**: Module enrichment with business capabilities, cohesion level, module role
- ✅ **REQ-13.5**: Redis caching to reduce LLM API costs (1-week TTL)
- ✅ **REQ-13.6**: Batched LLM requests (5 entities per call) for cost efficiency
- ✅ **REQ-13.7**: Cost estimation tool before enrichment (transparent pricing)
- ✅ **REQ-13.8**: Store enrichment as FalkorDB node properties for queryability
- ✅ **REQ-13.9**: Use enriched data in embedding input (code + metadata + descriptions)

**Success Criteria**: 3-5x better semantic search quality, <$100 per 100K LOC project, 90% cache hit rate

**Enrichment Viewpoints**:

Classes (30+ fields):
- Business: feature_code, business_purpose, business_responsibilities
- Architecture: layer, architectural_role, design_patterns
- Technical: category, dependencies, complexity_level, code_smells
- Domain: domain_concepts, domain_events, business_rules
- Quality: test_coverage_status, improvement_suggestions, security_concerns

Methods (35+ fields):
- Business: business_purpose, business_value, business_rules
- Functional: input_purpose, output_purpose, side_effects, logic_steps (step-by-step)
- Technical: method_type, dependencies, db_operations, external_calls
- Error: error_scenarios, exceptions_thrown, error_handling_quality
- Performance: time_complexity, space_complexity, bottlenecks
- Testing: test_scenarios, edge_cases, test_coverage
- Security: input_validation, sanitization_needed

See [DATA_ENRICHMENT_SPEC.md](DATA_ENRICHMENT_SPEC.md) for complete specification.

### REQ-14: Generic Type Tracking [CRITICAL]

**Current Issue**: Generic types not tracked - Java `List<User>`, C++ templates, TypeScript generics all treated as untyped

**Impact**: High - Affects 40%+ of modern Java/TypeScript codebases using generic collections

**Requirements**:
- ✅ **REQ-14.1**: Track type parameters in variable declarations (`List<User> users`)
- ✅ **REQ-14.2**: Resolve generic method return types (`list.get(0)` → `User`)
- ✅ **REQ-14.3**: Support nested generics (`Map<String, List<User>>`)
- ✅ **REQ-14.4**: Handle type parameter substitution in method calls
- ✅ **REQ-14.5**: Support wildcard/bounded types (`? extends Number`, `? super String`)

**Success Criteria**: 90%+ accuracy for generic method call resolution

**Rust Implementation**:

```rust
pub struct GenericTypeTracker {
    /// Variable name → Type with parameters
    /// "users" → GenericType { base: "List", params: ["User"] }
    var_types: HashMap<String, GenericType>,
}

#[derive(Debug, Clone)]
pub struct GenericType {
    pub base_type: String,           // "List", "Map", "Optional"
    pub type_params: Vec<String>,    // ["User"], ["String", "List<User>"]
}

impl GenericTypeTracker {
    pub fn track_declaration(&mut self, var_name: &str, type_expr: &Node, source: &[u8]) {
        // Parse: List<User> users = ...
        let generic_type = self.parse_generic_type(type_expr, source);
        self.var_types.insert(var_name.to_string(), generic_type);
    }

    pub fn resolve_method_return_type(
        &self,
        object_type: &GenericType,
        method_name: &str,
    ) -> Option<String> {
        // List<User>.get(0) → User
        // Map<String,User>.get("key") → User
        // Optional<User>.orElse(null) → User

        match (object_type.base_type.as_str(), method_name) {
            ("List" | "ArrayList" | "LinkedList", "get") => {
                Some(object_type.type_params.get(0)?.clone())
            }
            ("Map" | "HashMap" | "TreeMap", "get") => {
                Some(object_type.type_params.get(1)?.clone())
            }
            ("Optional", "orElse" | "orElseGet" | "get") => {
                Some(object_type.type_params.get(0)?.clone())
            }
            ("Stream", "findFirst" | "findAny") => {
                // Returns Optional<T>
                Some(format!("Optional<{}>", object_type.type_params.get(0)?))
            }
            _ => None,
        }
    }

    fn parse_generic_type(&self, type_node: &Node, source: &[u8]) -> GenericType {
        // Parse AST node like:
        // generic_type
        //   name: "List"
        //   type_arguments: ["User"]

        let base_type = type_node
            .child_by_field_name("name")
            .and_then(|n| n.utf8_text(source).ok())
            .unwrap_or("Unknown")
            .to_string();

        let type_params = type_node
            .child_by_field_name("type_arguments")
            .map(|args| {
                args.children(&mut args.walk())
                    .filter(|c| c.kind() == "type_identifier" || c.kind() == "generic_type")
                    .filter_map(|c| c.utf8_text(source).ok())
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_default();

        GenericType {
            base_type,
            type_params,
        }
    }
}
```

**Test Cases**:

```java
// Test 1: Simple generic
List<User> users = new ArrayList<>();
User user = users.get(0);
// Should resolve: users.get(0) → User

// Test 2: Nested generic
Map<String, List<User>> userGroups = new HashMap<>();
List<User> admins = userGroups.get("admin");
User admin = admins.get(0);
// Should resolve:
//   userGroups.get("admin") → List<User>
//   admins.get(0) → User

// Test 3: Method chaining with generics
Optional<User> result = userRepository.findAll()  // List<User>
    .stream()                                     // Stream<User>
    .filter(u -> u.isActive())                    // Stream<User>
    .findFirst();                                 // Optional<User>
User user = result.orElse(null);                  // User
```

**Coverage Matrix**:

| Language | Support | Example | Priority |
|----------|---------|---------|----------|
| Java | ✅ Full | `List<User>`, `Map<K,V>` | CRITICAL |
| TypeScript | ✅ Full | `Array<User>`, `Map<K,V>` | CRITICAL |
| C++ | ⚠️ Partial | `vector<User>` | HIGH |
| Go | ❌ N/A | No generics (until Go 1.18) | LOW |
| Rust | ⚠️ Partial | `Vec<User>`, `Option<T>` | MEDIUM |

### REQ-15: Method Reference Support [HIGH]

**Current Issue**: Java 8+ method references (::) not tracked as function calls

**Impact**: Medium - Affects 15-20% of modern Java codebases using functional programming

**Requirements**:
- ✅ **REQ-15.1**: Detect method reference syntax (::)
- ✅ **REQ-15.2**: Resolve static method references (`Class::staticMethod`)
- ✅ **REQ-15.3**: Resolve instance method references (`instance::method`)
- ✅ **REQ-15.4**: Resolve constructor references (`User::new`)
- ✅ **REQ-15.5**: Create CALLS relationships for all method references

**Success Criteria**: 95%+ method references resolved to correct qualified names

**Rust Implementation**:

```rust
impl CallProcessor {
    pub fn process_method_reference(
        &self,
        ref_node: &Node,
        caller_qn: &str,
        source: &[u8],
    ) -> Result<CallRelationship, IndexingError> {
        // Tree-sitter AST for Java method reference:
        // method_reference
        //   object: identifier "System.out"
        //   operator: "::"
        //   name: identifier "println"

        let object = ref_node.child_by_field_name("object")
            .ok_or_else(|| IndexingError::MethodReferenceError {
                reference: "Missing object".into(),
                reason: "No object in method reference".into(),
            })?;

        let method = ref_node.child_by_field_name("name")
            .ok_or_else(|| IndexingError::MethodReferenceError {
                reference: "Missing method".into(),
                reason: "No method name in reference".into(),
            })?;

        let object_text = object.utf8_text(source)?;
        let method_text = method.utf8_text(source)?;

        // Resolve object to qualified name
        let object_qn = if self.is_type_name(object_text) {
            // Static reference: Class::method
            self.resolve_type_name(object_text, caller_qn)?
        } else {
            // Instance reference: variable::method
            self.type_inference.infer_variable_type(object_text, caller_qn)?
        };

        // Build method qualified name
        let method_qn = if method_text == "new" {
            // Constructor reference: User::new
            format!("{}.<init>", object_qn)
        } else {
            // Regular method: Class::method
            format!("{}.{}", object_qn, method_text)
        };

        Ok(CallRelationship {
            caller: caller_qn.to_string(),
            callee: method_qn,
            call_type: CallType::MethodReference,
            line: ref_node.start_position().row + 1,
            confidence: 0.95,
        })
    }

    fn is_type_name(&self, text: &str) -> bool {
        // Type names start with uppercase
        text.chars().next().map_or(false, |c| c.is_uppercase())
    }
}
```

**Test Cases**:

```java
// Test 1: Static method reference
List<String> names = Arrays.asList("Alice", "Bob");
names.forEach(System.out::println);
// Should create: CALLS from current_method → System.out.println

// Test 2: Instance method reference
List<User> users = getUsers();
List<String> names = users.stream()
    .map(User::getName)
    .collect(Collectors.toList());
// Should create: CALLS from current_method → User.getName

// Test 3: Constructor reference
List<Integer> ids = Arrays.asList(1, 2, 3);
List<User> users = ids.stream()
    .map(User::new)
    .collect(Collectors.toList());
// Should create: CALLS from current_method → User.<init>

// Test 4: Bound method reference
Logger logger = Logger.getLogger("App");
Runnable task = logger::info;
// Should create: CALLS from current_method → Logger.info
```

**Tree-sitter AST Pattern (Java)**:

```
method_reference
├── object: identifier "User"
├── operator: "::"
└── name: identifier "getName"
```

### REQ-16: Callback Body Call Tracking [CRITICAL]

**Current Issue**: Calls inside lambda/callback bodies not tracked - major gap in JavaScript/TypeScript/Java call graphs

**Impact**: Very High - Affects 50%+ of JavaScript/TypeScript code using callbacks, promises, async/await

**Requirements**:
- ✅ **REQ-16.1**: Detect lambda expressions (Java, JS arrow functions, Python lambdas)
- ✅ **REQ-16.2**: Extract call expressions from callback bodies
- ✅ **REQ-16.3**: Resolve calls with proper context (capture variables)
- ✅ **REQ-16.4**: Handle nested callbacks (callback hell)
- ✅ **REQ-16.5**: Track async callbacks and promises
- ✅ **REQ-16.6**: Create CALLS relationships with `called_from_callback` flag

**Success Criteria**: 85%+ of callback body calls tracked

**Rust Implementation**:

```rust
impl CallProcessor {
    pub fn process_callback_calls(
        &self,
        callback_node: &Node,
        enclosing_function_qn: &str,
        source: &[u8],
    ) -> Vec<CallRelationship> {
        let mut relationships = Vec::new();

        // Find callback body (different node kinds per language)
        let body = self.find_callback_body(callback_node);

        if let Some(body_node) = body {
            // Recursively find all call expressions in body
            let calls = self.find_call_expressions_recursive(&body_node);

            for call in calls {
                match self.resolve_call(&call, enclosing_function_qn, source) {
                    Ok(mut rel) => {
                        // Mark as callback call for graph queries
                        rel.call_type = CallType::FromCallback;
                        relationships.push(rel);
                    }
                    Err(e) => {
                        log::warn!(
                            "Failed to resolve callback call in {}: {}",
                            enclosing_function_qn,
                            e
                        );
                    }
                }
            }
        }

        relationships
    }

    fn find_callback_body(&self, callback_node: &Node) -> Option<Node> {
        // Different patterns per language:
        // Java: lambda_expression → block
        // JavaScript: arrow_function → statement_block
        // Python: lambda → expression

        match callback_node.kind() {
            "lambda_expression" => callback_node.child_by_field_name("body"),
            "arrow_function" => callback_node.child_by_field_name("body"),
            "function_expression" => callback_node.child_by_field_name("body"),
            "lambda" => {
                // Python lambda: single expression, no block
                callback_node.named_child(0)
            }
            _ => None,
        }
    }

    fn find_call_expressions_recursive(&self, node: &Node) -> Vec<Node> {
        let mut calls = Vec::new();
        let mut cursor = node.walk();

        for child in node.children(&mut cursor) {
            if child.kind() == "call_expression"
                || child.kind() == "method_invocation"
                || child.kind() == "function_call" {
                calls.push(child);
            }

            // Recurse into nested structures
            calls.extend(self.find_call_expressions_recursive(&child));
        }

        calls
    }
}
```

**Test Cases**:

```javascript
// Test 1: Simple arrow function callback
button.addEventListener('click', (event) => {
    analytics.trackClick(event);      // ← Should track this call
    service.logEvent(event);          // ← And this
});
// Should create:
//   CALLS from addEventListener → analytics.trackClick
//   CALLS from addEventListener → service.logEvent

// Test 2: Nested callbacks (callback hell)
fetchUser((user) => {
    processUser(user, (result) => {
        saveResult(result);           // ← Track nested callback call
    });
});
// Should create:
//   CALLS from fetchUser → processUser
//   CALLS from processUser → saveResult

// Test 3: Promise chains
fetch('/api/users')
    .then(response => response.json())    // ← Track response.json()
    .then(data => saveData(data))         // ← Track saveData()
    .catch(error => logError(error));     // ← Track logError()

// Test 4: Java lambda with multiple calls
users.stream()
    .filter(u -> {
        return u.getAge() > 18           // ← Track u.getAge()
            && u.isActive();             // ← Track u.isActive()
    })
    .map(u -> u.getName())               // ← Track u.getName()
    .forEach(name -> logger.log(name));   // ← Track logger.log()
```

**Tree-sitter AST Pattern (JavaScript)**:

```
arrow_function
├── parameters: formal_parameters
│   └── identifier "event"
└── body: statement_block
    ├── expression_statement
    │   └── call_expression
    │       └── member_expression
    │           ├── object: "analytics"
    │           └── property: "trackClick"
    └── expression_statement
        └── call_expression
            └── member_expression
                ├── object: "service"
                └── property: "logEvent"
```

**Coverage Matrix**:

| Language | Arrow Functions | Function Expressions | Lambdas | Async Callbacks |
|----------|----------------|---------------------|---------|----------------|
| JavaScript | ✅ Full | ✅ Full | N/A | ✅ Full |
| TypeScript | ✅ Full | ✅ Full | N/A | ✅ Full |
| Java | ✅ Full (Java 8+) | N/A | ✅ Full | ⚠️ Partial |
| Python | N/A | ✅ Full (def) | ⚠️ Partial | ⚠️ Partial |
| Go | N/A | ✅ Full | N/A | ✅ Full |

**Performance Impact**:

- Adds ~10-15% parsing time (recursive traversal of callbacks)
- Increases graph edges by 20-30% (more CALLS relationships)
- Critical for accurate call graph in modern codebases

**Integration with Existing System**:

```rust
// In DefinitionProcessor, after processing function body:
pub fn process_function_definition(&self, func_node: &Node) -> Result<FunctionInfo> {
    // ... existing definition processing ...

    // NEW: Process callbacks in function body
    let callback_nodes = self.find_callbacks_in_function(func_node);
    for callback in callback_nodes {
        let callback_calls = self.call_processor.process_callback_calls(
            &callback,
            &function_qn,
            source,
        );

        // Add to relationship list
        all_calls.extend(callback_calls);
    }

    Ok(function_info)
}
```

## Strengths and Weaknesses

### Step 1: AST Parsing

#### Strengths ✅

1. **Multi-Pass Design**: Clean separation of concerns
   - Structure → Definitions → Relationships
   - Each pass builds on previous results
   - Easy to debug and extend

2. **AST Caching**: Avoids redundant parsing
   - Critical for call resolution performance
   - Memory-bounded prevents OOM

3. **Language-Agnostic**: Unified graph schema
   - Tree-sitter handles syntax diversity
   - Language-specific logic isolated in `*_utils.py`

4. **Comprehensive Coverage**: 10+ languages supported
   - Java, Python, JavaScript, TypeScript, C++, Rust, Go, Scala, Lua, etc.

#### Weaknesses ❌

1. **Single-Threaded Processing**: Major bottleneck
   - Parser instances are not thread-safe
   - No parallelism for file processing
   - Large codebases take minutes to hours

2. **No Incremental Parsing**: Full file re-parse on changes
   - Tree-sitter supports incremental parsing, but not used
   - Wastes CPU on small edits

3. **Memory Pressure**: AST cache can consume 500MB+
   - Rough memory estimation
   - No disk-backed cache
   - High memory footprint for large monorepos

4. **No Parser Pooling**: One parser per language globally
   - Prevents concurrent processing
   - Missed opportunity for parallelism

5. **Fragile Real-Time Updates**: Recalculates ALL calls on file change
   - [realtime_updater.py:75](realtime_updater.py#L75) deletes all CALLS edges
   - O(N) cost for single file change
   - Not scalable for large codebases

### Step 2: Semantic Embedding

#### Strengths ✅

1. **Proven Model**: UniXcoder designed for code understanding
   - Trained on 7M code snippets
   - Supports 6+ programming languages
   - Good zero-shot performance

2. **Efficient Storage**: Qdrant disk-based
   - Low memory footprint
   - Persistent across restarts
   - Fast HNSW indexing

3. **Clean Integration**: Optional dependency
   - Works without `--extra semantic`
   - Degrades gracefully if missing

4. **Dual Storage**: Graph + Vector DB
   - Memgraph for structured queries
   - Qdrant for semantic search
   - Best of both worlds

#### Weaknesses ❌

1. **Limited Scope**: Only functions/methods embedded
   - **Missing**: Classes, interfaces, types, modules
   - **Missing**: Inline comments and docstrings
   - **Missing**: Variable declarations
   - Reduces semantic search coverage

2. **No Batching**: Sequential embedding generation
   - [graph_updater.py:478-502](codebase_rag/graph_updater.py#L478-L502) processes one at a time
   - Could batch 16-32 for GPU efficiency
   - 10-100x slower than optimal

3. **Stale Embeddings**: Not updated in real-time
   - [realtime_updater.py](realtime_updater.py) has **no** embedding logic
   - File changes don't trigger re-embedding
   - Search results can be outdated

4. **No Multi-Tenancy**: Single global collection
   - All embeddings in `code_embeddings` collection
   - No tenant isolation
   - Cannot support multiple projects

5. **Model Size**: 125M parameters
   - Requires ~500MB RAM
   - GPU recommended but not required
   - Slow on CPU (0.5-2s per embedding)

6. **Fixed Context Window**: 512 tokens
   - Long functions get truncated
   - Loses context from end of function
   - No chunking strategy

7. **No Hybrid Search**: Pure vector search
   - Ignores qualified names and types
   - Could combine with keyword matching
   - Misses exact name matches

## Proposed Rust Implementation

### Step 1: AST Parsing - Rust Design

#### 1.1 Parallel Processing Architecture

```rust
pub struct ParallelParser {
    // Thread-safe parser pool (one parser per thread)
    parser_pool: Arc<DashMap<std::thread::ThreadId, Parser>>,
    languages: Arc<HashMap<String, Language>>,

    // Concurrent AST cache
    ast_cache: Arc<DashMap<PathBuf, CachedAST>>,

    // Thread pool for CPU-bound work
    thread_pool: rayon::ThreadPool,
}

#[derive(Clone)]
struct CachedAST {
    tree: Tree,
    source: String,
    last_accessed: std::time::Instant,
    size_bytes: usize,
}

impl ParallelParser {
    pub fn parse_files_parallel(&self, files: Vec<PathBuf>) -> Vec<ParseResult> {
        files
            .par_iter()  // Rayon parallel iterator
            .map(|file| self.parse_file_with_pooled_parser(file))
            .collect()
    }

    fn get_or_create_parser(&self, language: &str) -> Parser {
        let thread_id = std::thread::current().id();
        self.parser_pool.entry(thread_id)
            .or_insert_with(|| self.create_parser(language))
            .clone()
    }
}
```

**Key Improvements**:
- **Parser per thread**: Thread-safe concurrent parsing
- **Rayon parallelism**: Automatic work-stealing
- **DashMap**: Lock-free concurrent HashMap
- **Expected speedup**: 4-8x on 8-core CPU

#### 1.2 Incremental Parsing

```rust
pub struct IncrementalParser {
    cache: Arc<DashMap<PathBuf, VersionedTree>>,
}

struct VersionedTree {
    tree: Tree,
    source: String,
    version: u64,
}

impl IncrementalParser {
    pub fn update_file(
        &self,
        path: &Path,
        old_source: &str,
        new_source: &str,
        edit: InputEdit
    ) -> Tree {
        if let Some(mut cached) = self.cache.get_mut(path) {
            // Use Tree-sitter incremental parsing
            cached.tree.edit(&edit);
            let parser = self.get_parser(path);
            let new_tree = parser.parse(new_source, Some(&cached.tree)).unwrap();

            cached.tree = new_tree.clone();
            cached.source = new_source.to_string();
            cached.version += 1;

            new_tree
        } else {
            // First parse
            self.parse_fresh(path, new_source)
        }
    }
}
```

**Benefits**:
- **10-100x faster** for small edits
- Reuses unchanged subtrees
- Critical for real-time responsiveness

#### 1.3 Memory-Mapped AST Cache

```rust
pub struct DiskBackedASTCache {
    memory_cache: Arc<DashMap<PathBuf, CachedAST>>,
    disk_cache_dir: PathBuf,
    max_memory_mb: usize,
    current_memory_usage: Arc<AtomicUsize>,
}

impl DiskBackedASTCache {
    pub async fn get_or_parse(&self, path: &Path) -> Result<Tree> {
        // Check memory cache
        if let Some(cached) = self.memory_cache.get(path) {
            return Ok(cached.tree.clone());
        }

        // Check disk cache
        if let Some(tree) = self.load_from_disk(path).await? {
            self.promote_to_memory(path, tree.clone());
            return Ok(tree);
        }

        // Parse fresh and cache
        let tree = self.parse_file(path).await?;
        self.save_to_disk(path, &tree).await?;
        self.promote_to_memory(path, tree.clone());

        Ok(tree)
    }

    async fn save_to_disk(&self, path: &Path, tree: &Tree) -> Result<()> {
        let cache_key = Self::hash_path(path);
        let cache_path = self.disk_cache_dir.join(format!("{}.ast", cache_key));

        // Serialize tree to binary format
        let serialized = bincode::serialize(&tree)?;
        tokio::fs::write(cache_path, serialized).await?;

        Ok(())
    }
}
```

**Benefits**:
- Persistent across restarts
- Reduces initial parse time by 50-90%
- Configurable memory budget

#### 1.4 Smart Incremental Updates

```rust
pub struct SmartGraphUpdater {
    affected_analyzer: AffectedScopeAnalyzer,
}

impl SmartGraphUpdater {
    pub async fn handle_file_change(&self, path: &Path, edit: &FileEdit) -> Result<()> {
        // Analyze what changed
        let affected = self.affected_analyzer.analyze(path, edit)?;

        match affected.scope {
            AffectedScope::SingleFunction(fqn) => {
                // Only re-process this function
                self.update_function(&fqn).await?;
                self.update_calls_from_function(&fqn).await?;
                self.update_calls_to_function(&fqn).await?;
            }
            AffectedScope::WholeFile => {
                // Re-process entire file
                self.update_file(path).await?;
                // Only recalculate calls involving this file
                self.update_calls_related_to_file(path).await?;
            }
            AffectedScope::Global => {
                // Signature change, reprocess all calls
                self.update_all_calls().await?;
            }
        }

        Ok(())
    }
}

enum AffectedScope {
    SingleFunction(String),  // Local change
    WholeFile,               // File-level change
    Global,                  // API change affects everyone
}
```

**Benefits**:
- **O(1) updates** for local changes (vs O(N) currently)
- **10-1000x faster** real-time updates
- Scalable to million-line codebases

### Step 2: Semantic Embedding - Rust Design

#### 2.1 Batched Embedding Pipeline

```rust
pub struct BatchedEmbedder {
    model: Arc<CodeBertModel>,  // Or ONNX runtime
    batch_size: usize,
    device: Device,  // CPU or GPU
}

impl BatchedEmbedder {
    pub async fn embed_batch(&self, codes: Vec<String>) -> Result<Vec<Embedding>> {
        // Tokenize all at once
        let tokens = self.model.tokenize_batch(&codes)?;

        // Run inference in batches of 32
        let mut embeddings = Vec::new();
        for batch in tokens.chunks(self.batch_size) {
            let batch_tensor = Tensor::from_slice(batch)?;
            let outputs = self.model.encode(&batch_tensor, self.device)?;
            embeddings.extend(outputs);
        }

        Ok(embeddings)
    }

    pub async fn embed_functions_parallel(
        &self,
        functions: Vec<FunctionNode>
    ) -> Result<Vec<(NodeId, Embedding)>> {
        // Group into batches
        let batches: Vec<_> = functions.chunks(32).collect();

        // Process batches in parallel (multiple GPU streams or CPU threads)
        let results = stream::iter(batches)
            .map(|batch| self.embed_batch(batch.to_vec()))
            .buffer_unordered(4)  // 4 concurrent batches
            .try_collect()
            .await?;

        Ok(results)
    }
}
```

**Performance Gains**:
- **32x faster** on GPU (batch size 32 vs 1)
- **4-8x faster** on CPU (SIMD vectorization)
- **Overall**: 50-100x faster than current Python

#### 2.2 FalkorDB Vector Storage (Native Integration)

**Using FalkorDB's native HNSW vector index instead of separate Qdrant.**

```rust
pub struct FalkorDBVectorStore {
    falkor_client: Arc<FalkorClient>,
}

impl FalkorDBVectorStore {
    /// Create vector index on tenant graph initialization
    pub async fn create_vector_index(
        &self,
        tenant_id: &TenantId,
        entity_types: Vec<&str>,  // ["Function", "Method", "Class", etc.]
    ) -> Result<()> {
        let graph_name = format!("graph_{}", tenant_id.simple());

        for entity_type in entity_types {
            // Create vector index for each entity type
            let cypher = format!(
                "CREATE VECTOR INDEX FOR (n:{}) ON (n.embedding) \
                 OPTIONS {{dimension:768, similarityFunction:'cosine', M:32, efConstruction:200}}",
                entity_type
            );

            self.falkor_client
                .execute(&graph_name, &cypher, None)
                .await?;
        }

        Ok(())
    }

    /// Store embeddings as node properties
    pub async fn store_embeddings(
        &self,
        tenant_id: &TenantId,
        embeddings: Vec<(NodeId, Embedding, EntityType)>
    ) -> Result<()> {
        let graph_name = format!("graph_{}", tenant_id.simple());

        // Batch update node properties with embeddings
        let mut batch = Vec::new();
        for (node_id, embedding, entity_type) in embeddings {
            let cypher = format!(
                "MATCH (n:{}) WHERE id(n) = $node_id \
                 SET n.embedding = $embedding",
                entity_type
            );

            batch.push((cypher, json!({
                "node_id": node_id,
                "embedding": embedding.to_vec(),
            })));

            // Flush in batches of 100
            if batch.len() >= 100 {
                self.execute_batch(&graph_name, &batch).await?;
                batch.clear();
            }
        }

        // Flush remaining
        if !batch.is_empty() {
            self.execute_batch(&graph_name, &batch).await?;
        }

        Ok(())
    }

    /// Hybrid search: vector similarity + property filters + graph traversal
    pub async fn hybrid_search(
        &self,
        tenant_id: &TenantId,
        query_embedding: &Embedding,
        filters: SearchFilters,
        top_k: usize,
    ) -> Result<Vec<SearchResult>> {
        let graph_name = format!("graph_{}", tenant_id.simple());

        // Single Cypher query combining vector + keyword + filters
        let cypher = format!(
            "CALL db.idx.vector.queryNodes($entity_type, 'embedding', $top_k, $query_vector) \
             YIELD node, score \
             WHERE node.qualified_name =~ $keyword_pattern \
             {} \
             RETURN id(node) AS node_id, node.qualified_name AS qname, \
                    labels(node) AS type, score \
             ORDER BY score DESC",
            if filters.file_path.is_some() {
                "AND node.file_path = $file_path"
            } else { "" }
        );

        let params = json!({
            "entity_type": filters.entity_type.unwrap_or("Function"),
            "top_k": top_k * 2,  // Get 2x for re-ranking
            "query_vector": query_embedding.to_vec(),
            "keyword_pattern": format!("(?i).*{}.*", filters.keyword.unwrap_or("")),
            "file_path": filters.file_path,
        });

        let results = self.falkor_client
            .execute(&graph_name, &cypher, Some(params))
            .await?;

        // Parse and return
        Ok(self.parse_search_results(results))
    }

    /// Delete embeddings when entity is removed
    pub async fn delete_embedding(
        &self,
        tenant_id: &TenantId,
        node_id: NodeId,
    ) -> Result<()> {
        let graph_name = format!("graph_{}", tenant_id.simple());

        let cypher = "MATCH (n) WHERE id(n) = $node_id SET n.embedding = null";
        self.falkor_client
            .execute(&graph_name, cypher, Some(json!({"node_id": node_id})))
            .await?;

        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct SearchFilters {
    pub entity_type: Option<String>,   // "Function", "Class", etc.
    pub file_path: Option<String>,
    pub keyword: Option<String>,       // For hybrid search
}
```

**Key Features**:
- ✅ **Single Database**: No separate vector store, embeddings stored as node properties
- ✅ **Automatic Isolation**: Graph-per-tenant ensures vector index isolation
- ✅ **HNSW Performance**: Same algorithm as Qdrant, ~3GB for 1M vectors @ 768-dim
- ✅ **Hybrid Queries**: Single Cypher query combines vector + keyword + graph traversal
- ✅ **Atomic Operations**: Graph updates and embedding updates in same transaction
- ✅ **Index per Entity**: Separate indexes for Function, Method, Class, etc.

**Performance Characteristics**:
- Vector search latency: 10-50ms for 100K nodes (similar to Qdrant)
- Hybrid query: 20-80ms (vs 40-150ms with Qdrant + Memgraph)
- Memory: ~3GB per 1M 768-dim embeddings
- Index build: 200-500 embeddings/sec (efConstruction=200)

**Migration from Qdrant**:
```rust
pub async fn migrate_from_qdrant(
    &self,
    tenant_id: &TenantId,
    qdrant_collection: &str,
) -> Result<()> {
    // 1. Read all embeddings from Qdrant
    let qdrant_points = self.qdrant_client
        .scroll(qdrant_collection, None, None)
        .await?;

    // 2. Map to FalkorDB node updates
    let embeddings: Vec<_> = qdrant_points.iter()
        .map(|point| {
            let node_id = point.payload["node_id"].as_u64().unwrap();
            let embedding = Embedding::from(point.vector.clone());
            let entity_type = point.payload["entity_type"].as_str().unwrap();
            (node_id, embedding, entity_type.to_string())
        })
        .collect();

    // 3. Store in FalkorDB
    self.store_embeddings(tenant_id, embeddings).await?;

    Ok(())
}
```

#### 2.3 Expanded Embedding Scope

```rust
#[derive(Debug, Clone)]
pub enum EmbeddableEntity {
    Function { qname: String, source: String, docstring: Option<String> },
    Method { qname: String, source: String, docstring: Option<String> },
    Class { qname: String, signature: String, docstring: Option<String> },
    Interface { qname: String, methods: Vec<String> },
    Module { qname: String, exports: Vec<String>, docstring: Option<String> },
}

impl BatchedEmbedder {
    pub fn prepare_embedding_input(&self, entity: &EmbeddableEntity) -> String {
        match entity {
            EmbeddableEntity::Function { qname, source, docstring } => {
                format!(
                    "// Function: {}\n{}\n{}",
                    qname,
                    docstring.as_deref().unwrap_or(""),
                    source
                )
            }
            EmbeddableEntity::Class { qname, signature, docstring } => {
                format!(
                    "// Class: {}\n{}\n{}",
                    qname,
                    docstring.as_deref().unwrap_or(""),
                    signature
                )
            }
            // ... other variants
        }
    }
}
```

**Benefits**:
- Embed classes, interfaces, modules (not just functions)
- Include docstrings for better semantic understanding
- Richer search results

#### 2.4 Real-Time Embedding Updates

```rust
pub struct RealtimeEmbeddingUpdater {
    embedder: Arc<BatchedEmbedder>,
    vector_store: Arc<MultiTenantVectorStore>,
    update_queue: Arc<SegQueue<EmbeddingTask>>,
    worker_pool: Vec<JoinHandle<()>>,
}

#[derive(Debug)]
struct EmbeddingTask {
    tenant_id: TenantId,
    operation: EmbeddingOperation,
}

enum EmbeddingOperation {
    Update { node_id: NodeId, entity: EmbeddableEntity },
    Delete { node_id: NodeId },
    Reindex { file_path: PathBuf },
}

impl RealtimeEmbeddingUpdater {
    pub fn new(embedder: Arc<BatchedEmbedder>, vector_store: Arc<MultiTenantVectorStore>) -> Self {
        let update_queue = Arc::new(SegQueue::new());

        // Spawn background workers
        let worker_pool = (0..2).map(|_| {
            let queue = update_queue.clone();
            let embedder = embedder.clone();
            let store = vector_store.clone();

            tokio::spawn(async move {
                loop {
                    if let Some(task) = queue.pop() {
                        Self::process_task(task, &embedder, &store).await.ok();
                    } else {
                        tokio::time::sleep(Duration::from_millis(100)).await;
                    }
                }
            })
        }).collect();

        Self { embedder, vector_store, update_queue, worker_pool }
    }

    pub fn enqueue_update(&self, tenant_id: TenantId, node_id: NodeId, entity: EmbeddableEntity) {
        self.update_queue.push(EmbeddingTask {
            tenant_id,
            operation: EmbeddingOperation::Update { node_id, entity },
        });
    }

    async fn process_task(
        task: EmbeddingTask,
        embedder: &BatchedEmbedder,
        store: &MultiTenantVectorStore
    ) -> Result<()> {
        match task.operation {
            EmbeddingOperation::Update { node_id, entity } => {
                let input = embedder.prepare_embedding_input(&entity);
                let embedding = embedder.embed_single(&input).await?;
                store.store_embedding(&task.tenant_id, node_id, embedding).await?;
            }
            EmbeddingOperation::Delete { node_id } => {
                store.delete_embedding(&task.tenant_id, node_id).await?;
            }
            EmbeddingOperation::Reindex { file_path } => {
                // Batch re-embed all entities in file
                // ...
            }
        }
        Ok(())
    }
}
```

**Benefits**:
- **Non-blocking**: Background workers
- **Eventually consistent**: Embeddings update within seconds
- **Scalable**: Queue-based batching

#### 2.5 Hybrid Search (FalkorDB Native)

**Using FalkorDB's native capabilities for true single-query hybrid search.**

```rust
pub struct HybridSearchEngine {
    vector_store: Arc<FalkorDBVectorStore>,
    embedder: Arc<BatchedEmbedder>,
}

impl HybridSearchEngine {
    /// Single-query hybrid search combining vector + keyword + graph
    pub async fn search(
        &self,
        tenant_id: &TenantId,
        query: &str,
        filters: SearchFilters,
        top_k: usize
    ) -> Result<Vec<SearchResult>> {
        let graph_name = format!("graph_{}", tenant_id.simple());

        // 1. Generate query embedding
        let query_embedding = self.embedder.embed_single(query).await?;

        // 2. Single Cypher query combining:
        //    - Vector similarity search
        //    - Keyword matching (regex on qualified_name)
        //    - Property filters (entity type, file path)
        //    - Graph traversal (e.g., find callers/callees)
        let cypher = format!(
            r#"
            // Vector search for semantic similarity
            CALL db.idx.vector.queryNodes($entity_type, 'embedding', $vector_top_k, $query_vector)
            YIELD node AS vec_node, score AS vec_score

            // Keyword search for exact/fuzzy name matching
            OPTIONAL MATCH (kw_node:{entity_type})
            WHERE kw_node.qualified_name =~ $keyword_pattern
               OR kw_node.name =~ $name_pattern
            WITH vec_node, vec_score, collect(DISTINCT kw_node) AS kw_nodes

            // Merge results with weighted scoring
            UNWIND [vec_node] + kw_nodes AS node
            WITH DISTINCT node,
                 CASE
                   WHEN node = vec_node THEN vec_score * $vec_weight
                   ELSE $keyword_weight
                 END AS score

            // Apply filters
            WHERE ({file_filter})
              AND ({type_filter})

            // Optional: Enrich with graph context (e.g., find what calls this)
            OPTIONAL MATCH (node)<-[:CALLS]-(caller)
            WITH node, score, count(caller) AS caller_count

            // Return top-k with metadata
            RETURN id(node) AS node_id,
                   node.qualified_name AS qname,
                   node.name AS name,
                   labels(node) AS type,
                   node.file_path AS file_path,
                   score,
                   caller_count
            ORDER BY score DESC
            LIMIT $top_k
            "#,
            entity_type = filters.entity_type.as_deref().unwrap_or("Function"),
            file_filter = if filters.file_path.is_some() {
                "node.file_path = $file_path"
            } else {
                "true"
            },
            type_filter = if filters.language.is_some() {
                "node.language = $language"
            } else {
                "true"
            }
        );

        let params = json!({
            "entity_type": filters.entity_type.as_deref().unwrap_or("Function"),
            "vector_top_k": top_k * 3,  // Get more candidates for re-ranking
            "query_vector": query_embedding.to_vec(),
            "keyword_pattern": format!("(?i).*{}.*", regex::escape(query)),
            "name_pattern": format!("(?i).*{}.*", regex::escape(query)),
            "vec_weight": 0.7,     // 70% weight to vector similarity
            "keyword_weight": 0.3, // 30% weight to keyword match
            "top_k": top_k,
            "file_path": filters.file_path,
            "language": filters.language,
        });

        let results = self.vector_store.falkor_client
            .execute(&graph_name, &cypher, Some(params))
            .await?;

        // Parse results
        Ok(self.parse_search_results(results))
    }

    /// Advanced: Graph-aware search (e.g., "find functions called by X")
    pub async fn graph_aware_search(
        &self,
        tenant_id: &TenantId,
        query: &str,
        graph_pattern: GraphPattern,
        top_k: usize,
    ) -> Result<Vec<SearchResult>> {
        let graph_name = format!("graph_{}", tenant_id.simple());
        let query_embedding = self.embedder.embed_single(query).await?;

        // Example: Find functions semantically similar to query that are called by class X
        let cypher = match graph_pattern {
            GraphPattern::CalledBy(caller_qname) => {
                r#"
                // Find the caller
                MATCH (caller) WHERE caller.qualified_name = $caller_qname

                // Find what it calls
                MATCH (caller)-[:CALLS]->(callee)

                // Vector search among callees only
                WITH collect(callee) AS candidates
                UNWIND candidates AS node
                WHERE node.embedding IS NOT NULL
                WITH node, vector.similarity.cosine(node.embedding, $query_vector) AS score
                WHERE score > 0.5
                RETURN id(node) AS node_id, node.qualified_name AS qname, score
                ORDER BY score DESC
                LIMIT $top_k
                "#
            }
            GraphPattern::Callers => {
                r#"
                // Vector search first
                CALL db.idx.vector.queryNodes('Function', 'embedding', $top_k, $query_vector)
                YIELD node, score

                // Find what calls these results
                MATCH (caller)-[:CALLS]->(node)
                RETURN DISTINCT id(caller) AS node_id,
                       caller.qualified_name AS qname,
                       score
                ORDER BY score DESC
                LIMIT $top_k
                "#
            }
            GraphPattern::SameModule => {
                r#"
                // Vector search
                CALL db.idx.vector.queryNodes('Function', 'embedding', $top_k, $query_vector)
                YIELD node, score

                // Filter to same module
                MATCH (m:Module)-[:DEFINES]->(node)
                MATCH (m)-[:DEFINES]->(sibling)
                WHERE sibling <> node
                RETURN DISTINCT id(sibling) AS node_id,
                       sibling.qualified_name AS qname,
                       score
                ORDER BY score DESC
                LIMIT $top_k
                "#
            }
        };

        // Execute and parse
        let results = self.vector_store.falkor_client
            .execute(&graph_name, cypher, Some(json!({
                "query_vector": query_embedding.to_vec(),
                "caller_qname": graph_pattern.get_param(),
                "top_k": top_k,
            })))
            .await?;

        Ok(self.parse_search_results(results))
    }
}

#[derive(Debug, Clone)]
pub enum GraphPattern {
    CalledBy(String),  // Functions called by this entity
    Callers,           // Functions that call the results
    SameModule,        // Functions in same module as results
}

#[derive(Debug, Clone)]
pub struct SearchFilters {
    pub entity_type: Option<String>,  // "Function", "Class", etc.
    pub file_path: Option<String>,
    pub language: Option<String>,     // "rust", "python", etc.
}
```

**Benefits**:
- ✅ **Single query execution**: No multiple DB calls, 50% latency reduction
- ✅ **Atomic consistency**: Results always in sync
- ✅ **Graph-aware**: Can filter by relationships (calls, inherits, etc.)
- ✅ **Weighted scoring**: Configurable balance between vector/keyword
- ✅ **Rich context**: Include caller counts, file paths, etc. in results
- ✅ **Flexible filters**: Entity type, file path, language all in one query

**Performance**:
- Hybrid search: 20-50ms (vs 40-150ms with separate DBs)
- Graph-aware search: 30-80ms (impossible with Qdrant alone)
- Single network round trip
- FalkorDB query optimizer handles both vector and graph efficiently

#### 2.6 Model Optimization

**Option 1: ONNX Runtime** (Recommended)
```rust
use onnxruntime::{GraphOptimizationLevel, SessionBuilder};

pub struct ONNXCodeEmbedder {
    session: Arc<Session>,
    tokenizer: Arc<Tokenizer>,
}

impl ONNXCodeEmbedder {
    pub fn new(model_path: &Path) -> Result<Self> {
        let session = SessionBuilder::new()?
            .with_optimization_level(GraphOptimizationLevel::Level3)?
            .with_intra_threads(4)?
            .with_model_from_file(model_path)?;

        let tokenizer = Tokenizer::from_pretrained("microsoft/unixcoder-base")?;

        Ok(Self { session: Arc::new(session), tokenizer: Arc::new(tokenizer) })
    }

    pub fn embed(&self, code: &str) -> Result<Vec<f32>> {
        let tokens = self.tokenizer.encode(code, true)?;
        let input_tensor = self.tokens_to_tensor(&tokens)?;

        let outputs = self.session.run(vec![input_tensor])?;
        let embedding = outputs[0].extract_tensor::<f32>()?;

        Ok(embedding.to_vec())
    }
}
```

**Performance**: 2-5x faster than PyTorch, no Python dependency

**Option 2: Candle** (Pure Rust)
```rust
use candle::{Device, Tensor};
use candle_transformers::models::bert::BertModel;

pub struct CandleCodeEmbedder {
    model: BertModel,
    device: Device,
}
```

**Performance**: Similar to ONNX, 100% Rust stack

**Option 3: Distilled Model**
- Use smaller model (e.g., DistilRoBERTa 66M params)
- 2x faster, 384-dim embeddings
- 90-95% of quality

#### 2.7 Chunking Strategy for Long Functions

```rust
pub struct ChunkedEmbedder {
    embedder: Arc<BatchedEmbedder>,
    chunk_size: usize,     // 256 tokens
    overlap: usize,        // 64 tokens
}

impl ChunkedEmbedder {
    pub async fn embed_long_function(&self, source: &str) -> Result<Vec<Embedding>> {
        let tokens = self.tokenizer.tokenize(source)?;

        if tokens.len() <= 512 {
            // Single embedding
            return Ok(vec![self.embedder.embed_single(source).await?]);
        }

        // Split into overlapping chunks
        let chunks = self.create_chunks(&tokens);

        // Embed each chunk
        let embeddings = self.embedder.embed_batch(chunks).await?;

        Ok(embeddings)
    }

    fn create_chunks(&self, tokens: &[Token]) -> Vec<String> {
        let mut chunks = Vec::new();
        let mut start = 0;

        while start < tokens.len() {
            let end = (start + self.chunk_size).min(tokens.len());
            let chunk = self.detokenize(&tokens[start..end]);
            chunks.push(chunk);
            start += self.chunk_size - self.overlap;
        }

        chunks
    }
}
```

**Storage**:
```rust
// Store multiple embeddings per function
struct FunctionEmbedding {
    node_id: NodeId,
    chunks: Vec<ChunkEmbedding>,
}

struct ChunkEmbedding {
    chunk_index: usize,
    embedding: Vec<f32>,
    byte_range: (usize, usize),  // Position in source
}
```

**Search**: Max pooling across chunks
```rust
pub async fn search_chunked(&self, query: &str, top_k: usize) -> Result<Vec<SearchResult>> {
    let query_emb = self.embedder.embed_single(query).await?;

    // Search returns all chunks
    let chunk_results = self.vector_store.search(&query_emb, top_k * 10).await?;

    // Group by node_id and take max similarity
    let mut node_scores: HashMap<NodeId, f32> = HashMap::new();
    for result in chunk_results {
        let score = node_scores.entry(result.node_id).or_insert(0.0);
        *score = score.max(result.score);
    }

    // Sort and return top-k nodes
    let mut results: Vec<_> = node_scores.into_iter().collect();
    results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    results.truncate(top_k);

    Ok(results)
}
```

## Performance Targets

### Step 1: AST Parsing

| Metric | Current (Python) | Target (Rust) | Improvement |
|--------|------------------|---------------|-------------|
| Parse 1000 files | 30-60s | 4-8s | **5-10x** |
| Parse 10K files | 5-10 min | 30-60s | **6-10x** |
| Incremental update | 5-15s | 0.1-0.5s | **30-100x** |
| Memory (10K files) | 1-2 GB | 200-500 MB | **3-5x** |
| Real-time latency | 5-15s | <500ms | **20-30x** |

### Step 2: Semantic Embedding

| Metric | Current (Python) | Target (Rust) | Improvement |
|--------|------------------|---------------|-------------|
| Embed 1000 functions (GPU) | 30-60s | 0.5-2s | **30-60x** |
| Embed 1000 functions (CPU) | 5-10 min | 10-30s | **15-30x** |
| Search latency | 20-50ms | 5-15ms | **3-5x** |
| Incremental embed | N/A (manual) | <1s | **∞** |
| Memory footprint | 500MB-1GB | 200-300MB | **2-3x** |

## Implementation Roadmap

### Phase 1: AST Parsing Core (Weeks 1-3)

**Week 1: Parser Infrastructure**
- [ ] Implement `ParserPool` with thread-local storage
- [ ] Create `DashMap`-based concurrent AST cache
- [ ] Set up Rayon thread pool for parallel processing
- [ ] Benchmark: Parse 1000 files in <10s

**Week 2: Incremental Parsing**
- [ ] Implement `IncrementalParser` with Tree-sitter edits
- [ ] Add version tracking for cached trees
- [ ] Create diff-based update detection
- [ ] Benchmark: <100ms incremental updates

**Week 3: Smart Updates**
- [ ] Implement `AffectedScopeAnalyzer`
- [ ] Add selective call relationship updates
- [ ] Create disk-backed AST cache
- [ ] Integration test with large codebase

### Phase 2: Embedding Pipeline (Weeks 4-6)

**Week 4: ONNX Integration**
- [ ] Export UniXcoder to ONNX format
- [ ] Implement `ONNXCodeEmbedder` in Rust
- [ ] Add batching with configurable batch size
- [ ] Benchmark: 1000 embeddings in <2s (GPU)

**Week 5: Multi-Tenant Storage**
- [ ] Implement `MultiTenantVectorStore`
- [ ] Create per-tenant Qdrant collections
- [ ] Add tenant isolation tests
- [ ] Benchmark: Concurrent multi-tenant search

**Week 6: Real-Time Embedding**
- [ ] Implement `RealtimeEmbeddingUpdater` with queue
- [ ] Add background worker pool
- [ ] Create incremental embedding logic
- [ ] Integration test: File change → embedding update <1s

### Phase 3: Advanced Features (Weeks 7-9)

**Week 7: Expanded Scope**
- [ ] Embed classes, interfaces, modules
- [ ] Extract and include docstrings
- [ ] Implement chunking for long functions
- [ ] Benchmark: Search quality improvement

**Week 8: Hybrid Search**
- [ ] Implement keyword search in FalkorDB
- [ ] Create result merging and re-ranking
- [ ] Add filter support (type, path, etc.)
- [ ] A/B test vs pure vector search

**Week 9: Optimization**
- [ ] Tune batch sizes for CPU/GPU
- [ ] Implement connection pooling
- [ ] Add metrics and monitoring
- [ ] Final benchmarks and documentation

### Phase 4: Migration (Week 10)

- [ ] Parallel run Python + Rust implementations
- [ ] Migrate embeddings from Qdrant to new collections
- [ ] Deprecate Python embedding code
- [ ] Update documentation and guides

## Configuration

### Rust Configuration File

```toml
# config.toml

[parsing]
# Parallelism
num_parser_threads = 8
enable_incremental = true

# AST Cache
ast_cache_max_entries = 5000
ast_cache_max_memory_mb = 1024
ast_cache_disk_path = "./.ast_cache"

# Performance
batch_size = 100
use_rayon = true

[embedding]
# Model
model_type = "onnx"  # or "candle", "pytorch"
model_path = "./models/unixcoder.onnx"
device = "gpu"  # or "cpu"

# Batching
batch_size = 32
num_worker_threads = 2

# Chunking
enable_chunking = true
chunk_size = 256
chunk_overlap = 64

# Scope
embed_functions = true
embed_methods = true
embed_classes = true
embed_interfaces = false
embed_modules = false

[vector_store]
# Qdrant
qdrant_url = "http://localhost:6333"
collection_prefix = "embeddings"
dimension = 768
distance_metric = "cosine"

# Multi-tenancy
enable_multi_tenant = true
tenant_isolation_level = "collection"  # or "namespace"

[search]
# Hybrid search
enable_hybrid = true
vector_weight = 0.7
keyword_weight = 0.3
default_top_k = 10

# Filters
enable_type_filter = true
enable_path_filter = true
```

## Testing Strategy

### AST Parsing Tests

```rust
#[tokio::test]
async fn test_parallel_parsing() {
    let parser = ParallelParser::new(8);
    let files = vec![/* 1000 test files */];

    let start = Instant::now();
    let results = parser.parse_files_parallel(files).await.unwrap();
    let duration = start.elapsed();

    assert_eq!(results.len(), 1000);
    assert!(duration.as_secs() < 10, "Should parse 1000 files in <10s");
}

#[tokio::test]
async fn test_incremental_parsing() {
    let parser = IncrementalParser::new();

    // Initial parse
    let path = Path::new("test.rs");
    let old_source = "fn foo() { 1 }";
    let tree1 = parser.parse(path, old_source).await.unwrap();

    // Small edit
    let new_source = "fn foo() { 2 }";
    let edit = compute_edit(old_source, new_source);

    let start = Instant::now();
    let tree2 = parser.update(path, new_source, edit).await.unwrap();
    let duration = start.elapsed();

    assert!(duration.as_millis() < 10, "Incremental parse should be <10ms");
    assert_ne!(tree1.root_node(), tree2.root_node());
}
```

### Embedding Tests

```rust
#[tokio::test]
async fn test_batched_embedding() {
    let embedder = ONNXCodeEmbedder::new("models/unixcoder.onnx").unwrap();
    let codes = vec![/* 100 code snippets */];

    let start = Instant::now();
    let embeddings = embedder.embed_batch(codes).await.unwrap();
    let duration = start.elapsed();

    assert_eq!(embeddings.len(), 100);
    assert!(duration.as_secs() < 5, "Should embed 100 items in <5s");
}

#[tokio::test]
async fn test_multi_tenant_isolation() {
    let store = MultiTenantVectorStore::new("http://localhost:6333");

    let tenant1 = TenantId::new_v4();
    let tenant2 = TenantId::new_v4();

    // Store embeddings for tenant1
    store.store_embedding(&tenant1, 1, vec![0.1; 768]).await.unwrap();

    // Search from tenant2 should not find tenant1's embeddings
    let results = store.search(&tenant2, &vec![0.1; 768], 10).await.unwrap();
    assert_eq!(results.len(), 0, "Tenant isolation violated");
}
```

## Migration Path

### 1. Dual-Mode Operation

Run Python and Rust implementations in parallel:
```rust
pub enum EmbedderBackend {
    Python,  // Calls Python via PyO3
    Rust,    // Native Rust implementation
}

impl GraphUpdater {
    pub async fn generate_embeddings(&self, backend: EmbedderBackend) {
        match backend {
            EmbedderBackend::Python => self.python_embedder.generate().await,
            EmbedderBackend::Rust => self.rust_embedder.generate().await,
        }
    }
}
```

### 2. Gradual Rollout

- **Week 1-2**: Rust parsing only (embeddings still Python)
- **Week 3-4**: Rust parsing + embedding (shadow mode)
- **Week 5-6**: A/B test Rust vs Python
- **Week 7-8**: 100% Rust, deprecate Python
- **Week 9-10**: Remove Python code

### 3. Data Migration

```bash
# Export embeddings from Python Qdrant
python scripts/export_embeddings.py --output embeddings.jsonl

# Import to Rust Qdrant with tenant ID
cargo run --bin import_embeddings -- \
  --input embeddings.jsonl \
  --tenant-id <uuid> \
  --collection embeddings_<uuid>
```

## Conclusion

The proposed Rust implementation addresses all major weaknesses of the current Python system:

**AST Parsing**:
- ✅ **Parallel processing**: 5-10x faster
- ✅ **Incremental parsing**: 30-100x faster updates
- ✅ **Memory efficiency**: 3-5x less RAM
- ✅ **Real-time responsiveness**: <500ms updates

**Semantic Embedding**:
- ✅ **Batched inference**: 30-60x faster
- ✅ **Multi-tenancy**: Collection per tenant
- ✅ **Expanded scope**: Classes, modules, docstrings
- ✅ **Real-time updates**: <1s embedding latency
- ✅ **Hybrid search**: Vector + keyword
- ✅ **Chunking**: Handle long functions

**Overall System**:
- ✅ **3-5x end-to-end speedup** minimum
- ✅ **10-100x real-time update speedup**
- ✅ **2-5x memory reduction**
- ✅ **100% safe Rust** (no Python GIL, no segfaults)
- ✅ **Production-ready**: Observability, testing, monitoring

This specification provides a complete roadmap for migrating the AST parsing and semantic embedding pipeline to Rust while maintaining backward compatibility and enabling gradual rollout.
