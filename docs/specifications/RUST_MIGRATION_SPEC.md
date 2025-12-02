# Rust Migration Specification

**Version**: 1.0
**Date**: 2025-12-02
**Status**: Planning
**Authors**: System Architecture Team

---

## 1. EXECUTIVE SUMMARY

### 1.1 Migration Objectives

Migrate Graph-Code backend from Python to Rust to achieve:

- **3-5x performance improvement** in AST parsing
- **2-3x memory reduction** through zero-copy operations
- **4-6x faster concurrent processing** via Tokio async runtime
- **Type safety** at compile time
- **Production-grade reliability** with Rust's memory safety guarantees

### 1.2 Scope

**In Scope**:
- Core parsing engine (Tree-sitter integration)
- Graph database operations (FalkorDB client)
- Multi-tenant architecture
- REST API and MCP server
- Migration tooling

**Out of Scope (Phase 2)**:
- AI/RAG components (keep Python for now, expose via gRPC)
- CLI tools (gradual migration)
- Existing test suite (will be rewritten)

### 1.3 Technology Stack

| Component | Technology | Rationale |
|-----------|-----------|-----------|
| **Language** | Rust 2021 Edition | Performance, safety, concurrency |
| **Async Runtime** | Tokio 1.35+ | Industry standard, battle-tested |
| **Web Framework** | Axum 0.7+ | Type-safe, Tower ecosystem |
| **Database** | FalkorDB | Multi-tenancy, Redis-compatible |
| **Parsing** | Tree-sitter 0.20+ | Same as current, mature bindings |
| **Serialization** | Serde + serde_json | Zero-copy deserialization |
| **Concurrency** | Rayon + DashMap | Parallel processing + concurrent maps |

---

## 2. ARCHITECTURE OVERVIEW

### 2.1 High-Level Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                         API LAYER (Axum)                        │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐         │
│  │ REST API     │  │ MCP Server   │  │ gRPC         │         │
│  │ (Public)     │  │ (Claude)     │  │ (Internal)   │         │
│  └──────┬───────┘  └──────┬───────┘  └──────┬───────┘         │
└─────────┼──────────────────┼──────────────────┼─────────────────┘
          │                  │                  │
          └──────────────────┴──────────────────┘
                             │
┌─────────────────────────────┴───────────────────────────────────┐
│                      CORE BUSINESS LOGIC                        │
│                                                                 │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │              Parser System (Multi-threaded)             │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐             │   │
│  │  │ Tree-    │  │ AST      │  │ Type     │             │   │
│  │  │ sitter   │→ │ Cache    │→ │ Inference│             │   │
│  │  └──────────┘  └──────────┘  └──────────┘             │   │
│  └─────────────────────────────────────────────────────────┘   │
│                                                                 │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │              Graph System (Async)                       │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐             │   │
│  │  │ Graph    │  │ Batched  │  │ Realtime │             │   │
│  │  │ Updater  │→ │ Ingestor │→ │ Watcher  │             │   │
│  │  └──────────┘  └──────────┘  └──────────┘             │   │
│  └─────────────────────────────────────────────────────────┘   │
│                                                                 │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │           Registry & Resolution                         │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────┐             │   │
│  │  │ Function │  │ Import   │  │ Call     │             │   │
│  │  │ Trie     │  │ Mapping  │  │ Resolver │             │   │
│  │  └──────────┘  └──────────┘  └──────────┘             │   │
│  └─────────────────────────────────────────────────────────┘   │
└─────────────────────────────┬───────────────────────────────────┘
                              │
┌─────────────────────────────┴───────────────────────────────────┐
│                      DATABASE LAYER                             │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐         │
│  │ FalkorDB     │  │ Tenant       │  │ Connection   │         │
│  │ Client       │  │ Manager      │  │ Pool         │         │
│  └──────────────┘  └──────────────┘  └──────────────┘         │
└─────────────────────────────────────────────────────────────────┘
```

### 2.2 Project Structure

```
code-graph-rag-rust/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── docs/
│   ├── api/                    # API documentation
│   ├── architecture/           # Architecture diagrams
│   └── migration/              # Migration guides
│
├── src/
│   ├── main.rs                 # Binary entry point
│   ├── lib.rs                  # Library exports
│   │
│   ├── api/                    # API layer
│   │   ├── mod.rs
│   │   ├── rest.rs             # REST API (Axum)
│   │   ├── mcp.rs              # MCP server
│   │   ├── grpc.rs             # gRPC server (internal)
│   │   ├── middleware/
│   │   │   ├── mod.rs
│   │   │   ├── tenant.rs       # Tenant context
│   │   │   ├── auth.rs         # Authentication
│   │   │   └── metrics.rs      # Metrics collection
│   │   └── handlers/
│   │       ├── mod.rs
│   │       ├── index.rs        # Index repository
│   │       ├── query.rs        # Query graph
│   │       └── health.rs       # Health checks
│   │
│   ├── core/                   # Core business logic
│   │   ├── mod.rs
│   │   │
│   │   ├── parser/             # AST parsing
│   │   │   ├── mod.rs
│   │   │   ├── factory.rs      # ProcessorFactory
│   │   │   ├── tree_sitter.rs  # Tree-sitter wrapper
│   │   │   ├── definition.rs   # DefinitionProcessor
│   │   │   ├── call.rs         # CallProcessor
│   │   │   ├── import.rs       # ImportProcessor
│   │   │   ├── structure.rs    # StructureProcessor
│   │   │   └── type_inference.rs
│   │   │
│   │   ├── graph/              # Graph operations
│   │   │   ├── mod.rs
│   │   │   ├── updater.rs      # GraphUpdater
│   │   │   ├── ingestor.rs     # BatchedIngestor
│   │   │   └── realtime.rs     # File watcher
│   │   │
│   │   ├── registry/           # Symbol registry
│   │   │   ├── mod.rs
│   │   │   ├── function_trie.rs
│   │   │   └── import_mapping.rs
│   │   │
│   │   └── resolution/         # Call resolution
│   │       ├── mod.rs
│   │       ├── multi_phase.rs  # Multi-phase resolver
│   │       ├── confidence.rs   # Confidence scoring
│   │       └── patterns/       # Special patterns
│   │           ├── mod.rs
│   │           ├── chaining.rs
│   │           ├── generics.rs
│   │           └── callbacks.rs
│   │
│   ├── db/                     # Database layer
│   │   ├── mod.rs
│   │   ├── client.rs           # FalkorDB client
│   │   ├── tenant.rs           # TenantManager
│   │   ├── schema.rs           # Schema definitions
│   │   ├── query_builder.rs   # Cypher builder
│   │   └── connection_pool.rs
│   │
│   ├── languages/              # Language support
│   │   ├── mod.rs
│   │   ├── config.rs           # Language configs
│   │   ├── java/
│   │   │   ├── mod.rs
│   │   │   ├── parser.rs
│   │   │   ├── type_inference.rs
│   │   │   └── utils.rs
│   │   ├── python/
│   │   ├── javascript/
│   │   ├── cpp/
│   │   └── rust/
│   │
│   ├── utils/                  # Utilities
│   │   ├── mod.rs
│   │   ├── cache.rs            # AST cache
│   │   ├── encoding.rs         # Safe encoding
│   │   ├── metrics.rs          # Performance metrics
│   │   └── error.rs            # Error types
│   │
│   └── migration/              # Migration tools
│       ├── mod.rs
│       ├── from_python.rs      # Migrate from Python
│       └── validator.rs        # Validation
│
├── tests/
│   ├── integration/            # Integration tests
│   │   ├── mod.rs
│   │   ├── test_java.rs
│   │   ├── test_python.rs
│   │   └── test_multi_tenant.rs
│   ├── fixtures/               # Test data
│   └── common/                 # Test utilities
│
├── benches/                    # Benchmarks
│   ├── parsing.rs
│   ├── graph_operations.rs
│   └── concurrent_ingestion.rs
│
└── examples/                   # Usage examples
    ├── basic_parsing.rs
    ├── batch_ingestion.rs
    └── multi_tenant_setup.rs
```

---

## 3. CORE COMPONENTS SPECIFICATION

### 3.1 Parser System

**File**: `src/core/parser/tree_sitter.rs`

```rust
use tree_sitter::{Language, Parser, Tree};
use std::sync::Arc;
use parking_lot::Mutex;

/// Thread-safe parser pool
pub struct ParserPool {
    parsers: Arc<DashMap<std::thread::ThreadId, Parser>>,
    languages: Arc<HashMap<String, Language>>,
}

impl ParserPool {
    /// Get or create parser for current thread
    pub fn get_parser(&self, language: &str) -> Result<Parser> {
        let thread_id = std::thread::current().id();

        if let Some(parser) = self.parsers.get(&thread_id) {
            return Ok(parser.clone());
        }

        let lang = self.languages
            .get(language)
            .ok_or_else(|| Error::UnsupportedLanguage(language.to_string()))?;

        let mut parser = Parser::new();
        parser.set_language(lang)?;

        self.parsers.insert(thread_id, parser.clone());
        Ok(parser)
    }

    /// Parse with timeout
    pub async fn parse_with_timeout(
        &self,
        language: &str,
        source: &[u8],
        timeout: Duration,
    ) -> Result<Tree> {
        let parser = self.get_parser(language)?;

        tokio::time::timeout(timeout, async move {
            tokio::task::spawn_blocking(move || {
                parser.parse(source, None)
                    .ok_or(Error::ParseFailed)
            }).await?
        }).await??
    }
}
```

**Performance Requirements**:
- Parse 1000 files in < 1 second (parallel)
- Thread-safe parser reuse
- Timeout protection (5s default)

### 3.2 Graph Ingestor

**File**: `src/core/graph/ingestor.rs`

```rust
use tokio::sync::Mutex;
use std::sync::Arc;

pub struct BatchedIngestor {
    client: Arc<FalkorClient>,
    tenant_id: String,

    // Buffers
    node_buffer: Arc<Mutex<Vec<GraphNode>>>,
    rel_buffer: Arc<Mutex<Vec<GraphRelationship>>>,

    // Configuration
    batch_size: usize,
    auto_flush: bool,
}

impl BatchedIngestor {
    /// Add node to buffer, auto-flush if batch size reached
    pub async fn add_node(&self, node: GraphNode) -> Result<()> {
        let mut buffer = self.node_buffer.lock().await;
        buffer.push(node);

        if buffer.len() >= self.batch_size {
            let batch = buffer.drain(..).collect();
            drop(buffer); // Release lock

            self.flush_nodes(batch).await?;
        }

        Ok(())
    }

    /// Flush all pending operations
    pub async fn flush_all(&self) -> Result<()> {
        // Flush nodes first
        let nodes = {
            let mut buffer = self.node_buffer.lock().await;
            buffer.drain(..).collect::<Vec<_>>()
        };

        if !nodes.is_empty() {
            self.flush_nodes(nodes).await?;
        }

        // Then flush relationships
        let rels = {
            let mut buffer = self.rel_buffer.lock().await;
            buffer.drain(..).collect::<Vec<_>>()
        };

        if !rels.is_empty() {
            self.flush_relationships(rels).await?;
        }

        Ok(())
    }

    async fn flush_nodes(&self, nodes: Vec<GraphNode>) -> Result<()> {
        // Group by label for efficiency
        let mut grouped: HashMap<NodeLabel, Vec<GraphNode>> = HashMap::new();
        for node in nodes {
            grouped.entry(node.label).or_default().push(node);
        }

        // Batch insert by label
        for (label, batch) in grouped {
            self.client.batch_insert_nodes(
                &self.tenant_id,
                label,
                batch,
            ).await?;
        }

        Ok(())
    }
}
```

**Performance Requirements**:
- Batch size: 1000 nodes/relationships
- Flush latency: < 100ms for 1000 items
- Concurrent safety: Multiple threads can add

### 3.3 Multi-Tenant Manager

**File**: `src/db/tenant.rs`

```rust
use uuid::Uuid;
use dashmap::DashMap;

pub struct TenantManager {
    redis_client: redis::Client,
    cache: Arc<DashMap<Uuid, Tenant>>,
}

impl TenantManager {
    /// Create new tenant with isolated graph
    pub async fn create_tenant(
        &self,
        name: String,
        project_path: String,
    ) -> Result<Tenant> {
        let tenant_id = Uuid::new_v4();
        let graph_name = format!("graph_{}", tenant_id.simple());

        let tenant = Tenant {
            id: tenant_id,
            name,
            graph_name: graph_name.clone(),
            project_path,
            created_at: chrono::Utc::now().timestamp(),
            settings: TenantSettings::default(),
        };

        // Store in Redis
        let mut conn = self.redis_client.get_async_connection().await?;
        redis::cmd("SET")
            .arg(format!("tenant:{}", tenant_id))
            .arg(serde_json::to_string(&tenant)?)
            .query_async(&mut conn)
            .await?;

        // Create graph with indexes
        self.create_graph(&graph_name).await?;

        // Cache
        self.cache.insert(tenant_id, tenant.clone());

        Ok(tenant)
    }

    async fn create_graph(&self, graph_name: &str) -> Result<()> {
        let mut conn = self.redis_client.get_async_connection().await?;

        // Create indexes
        let indexes = vec![
            "CREATE INDEX FOR (n:Class) ON (n.qualified_name)",
            "CREATE INDEX FOR (n:Function) ON (n.qualified_name)",
            "CREATE INDEX FOR (n:Method) ON (n.qualified_name)",
            "CREATE INDEX FOR (n:Module) ON (n.qualified_name)",
        ];

        for index in indexes {
            redis::cmd("GRAPH.QUERY")
                .arg(graph_name)
                .arg(index)
                .query_async(&mut conn)
                .await?;
        }

        Ok(())
    }
}
```

---

## 4. MIGRATION STRATEGY

### 4.1 Phase 1: Foundation (Week 1-2)

**Goals**:
- ✅ Project setup
- ✅ FalkorDB client working
- ✅ Basic parsing for 1 language (Java)

**Tasks**:
1. Create Rust project structure
2. Implement FalkorDB client with connection pooling
3. Implement basic Tree-sitter parser for Java
4. Port graph schema definitions
5. Write integration tests

**Success Criteria**:
- Can parse simple Java files
- Can insert nodes/relationships into FalkorDB
- All tests passing

### 4.2 Phase 2: Core Parsing (Week 3-4)

**Goals**:
- ✅ Multi-language support (Java, Python, JS)
- ✅ Definition processing
- ✅ Import resolution

**Tasks**:
1. Implement DefinitionProcessor
2. Implement ImportProcessor
3. Implement StructureProcessor
4. Port language configs
5. Implement AST caching

**Success Criteria**:
- Can parse all 3 languages
- Definitions extracted correctly
- Imports resolved with 90%+ accuracy

### 4.3 Phase 3: Call Resolution (Week 5-6)

**Goals**:
- ✅ Multi-phase call resolution
- ✅ Type inference
- ✅ Special patterns (chaining, generics)

**Tasks**:
1. Implement CallProcessor
2. Port type inference engines (Java, Python, JS)
3. Implement function registry trie
4. Handle special patterns
5. Confidence scoring

**Success Criteria**:
- Call resolution accuracy ≥ 85%
- All special patterns working
- Performance: 3x faster than Python

### 4.4 Phase 4: Multi-tenancy & API (Week 7-8)

**Goals**:
- ✅ Multi-tenant support
- ✅ REST API
- ✅ MCP server

**Tasks**:
1. Implement TenantManager
2. Add tenant middleware
3. Build REST API with Axum
4. Port MCP server
5. Add authentication

**Success Criteria**:
- Multiple tenants isolated
- API functional
- MCP server compatible with Claude Code

### 4.5 Phase 5: Migration & Production (Week 9-10)

**Goals**:
- ✅ Data migration from Python
- ✅ Performance benchmarking
- ✅ Production deployment

**Tasks**:
1. Build migration tool (Python → Rust)
2. Migrate existing databases
3. Run benchmarks
4. Performance tuning
5. Deploy to production

**Success Criteria**:
- All data migrated successfully
- Performance targets met (3-5x improvement)
- Production stable

---

## 5. PERFORMANCE BENCHMARKS

### 5.1 Target Metrics

| Operation | Python (Baseline) | Rust (Target) | Improvement |
|-----------|------------------|---------------|-------------|
| Parse 1000 files | 2500ms | 500-800ms | 3-5x |
| Build registry | 1500ms | 300-500ms | 3-5x |
| Resolve calls | 3000ms | 600-1000ms | 3-5x |
| Graph insert (1000 nodes) | 800ms | 200-300ms | 2.5-4x |
| Memory usage | 500MB | 150-200MB | 2.5-3x |

### 5.2 Benchmark Suite

**File**: `benches/parsing.rs`

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn benchmark_java_parsing(c: &mut Criterion) {
    let runtime = tokio::runtime::Runtime::new().unwrap();

    c.bench_function("parse_1000_java_files", |b| {
        b.to_async(&runtime).iter(|| async {
            let parser = ParserPool::new();
            let files = load_test_files(1000);

            let results = parse_files_parallel(
                black_box(&parser),
                black_box(&files),
            ).await;

            assert_eq!(results.len(), 1000);
        });
    });
}

criterion_group!(benches, benchmark_java_parsing);
criterion_main!(benches);
```

---

## 6. TESTING STRATEGY

### 6.1 Unit Tests

**Coverage Target**: 80%+

- Each module has `#[cfg(test)] mod tests`
- Test edge cases and error conditions
- Use property-based testing (proptest) for parsers

### 6.2 Integration Tests

**File**: `tests/integration/test_java.rs`

```rust
#[tokio::test]
async fn test_java_class_parsing() {
    let tenant = setup_test_tenant().await;
    let updater = GraphUpdater::new(tenant.id);

    let java_code = r#"
        package com.example;

        public class User {
            private String name;

            public String getName() {
                return this.name;
            }
        }
    "#;

    let result = updater.parse_and_index(java_code, "User.java").await;
    assert!(result.is_ok());

    // Verify nodes created
    let nodes = tenant.query("MATCH (c:Class) RETURN c").await;
    assert_eq!(nodes.len(), 1);

    let methods = tenant.query("MATCH (m:Method) RETURN m").await;
    assert_eq!(methods.len(), 1);
}
```

### 6.3 Performance Tests

Run benchmarks on every PR:

```bash
cargo bench --bench parsing
cargo bench --bench graph_operations
```

---

## 7. DEPLOYMENT

### 7.1 Docker Configuration

**File**: `Dockerfile`

```dockerfile
# Build stage
FROM rust:1.75-slim as builder

WORKDIR /app
COPY Cargo.* ./
COPY src ./src

RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/code-graph-rag /usr/local/bin/

EXPOSE 8080
CMD ["code-graph-rag"]
```

### 7.2 Docker Compose

**File**: `docker-compose.yml`

```yaml
version: '3.8'

services:
  falkordb:
    image: falkordb/falkordb:latest
    ports:
      - "6379:6379"
    volumes:
      - falkor_data:/data
    command: ["falkordb-server", "--loadmodule", "/usr/lib/redis/modules/libgraphblas.so"]

  code-graph-rag:
    build: .
    ports:
      - "8080:8080"
    environment:
      - FALKORDB_HOST=falkordb
      - FALKORDB_PORT=6379
      - RUST_LOG=info
    depends_on:
      - falkordb

volumes:
  falkor_data:
```

---

## 8. RISKS & MITIGATION

| Risk | Impact | Probability | Mitigation |
|------|--------|-------------|------------|
| FalkorDB compatibility issues | High | Medium | Early prototype, fallback to Memgraph |
| Tree-sitter Rust bindings bugs | Medium | Low | Use stable versions, contribute fixes |
| Performance not meeting targets | High | Low | Continuous benchmarking, profiling |
| Migration data loss | Critical | Low | Extensive testing, backup strategy |
| Team Rust learning curve | Medium | Medium | Training, code reviews, pair programming |

---

## 9. SUCCESS CRITERIA

### 9.1 Must Have (P0)

- ✅ All current features working
- ✅ 3x performance improvement minimum
- ✅ Multi-tenancy functional
- ✅ Zero data loss in migration
- ✅ API backward compatible

### 9.2 Should Have (P1)

- ✅ 5x performance improvement
- ✅ Memory usage < 200MB
- ✅ MCP server feature parity
- ✅ 90%+ test coverage

### 9.3 Nice to Have (P2)

- ✅ gRPC API for Python components
- ✅ Real-time collaboration features
- ✅ Advanced caching strategies

---

## 10. REFERENCES

- [DATABASE_SCHEMA_SPEC.md](./DATABASE_SCHEMA_SPEC.md) - Complete schema specification
- [MULTI_TENANT_ARCHITECTURE_SPEC.md](./MULTI_TENANT_ARCHITECTURE_SPEC.md) - Multi-tenancy design
- [Rust Async Book](https://rust-lang.github.io/async-book/)
- [Tokio Documentation](https://tokio.rs/)
- [FalkorDB Documentation](https://docs.falkordb.com/)
