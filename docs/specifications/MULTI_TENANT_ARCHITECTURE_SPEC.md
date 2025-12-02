# Multi-Tenant Architecture Specification

**Version**: 1.0
**Date**: 2025-12-02
**Status**: Design
**Authors**: System Architecture Team

---

## 1. EXECUTIVE SUMMARY

### 1.1 Overview

Graph-Code multi-tenant architecture enables **multiple projects** to be analyzed independently while sharing the same infrastructure. Each tenant (project) has:

- **Isolated FalkorDB graph** - Complete data separation
- **Dedicated namespace** - No cross-tenant data leakage
- **Independent configuration** - Per-project settings
- **Isolated resource limits** - Memory, CPU, storage quotas

### 1.2 Key Requirements

| Requirement | Description | Priority |
|-------------|-------------|----------|
| **Data Isolation** | Complete separation between tenants | P0 |
| **Performance Isolation** | One tenant cannot impact others | P0 |
| **Resource Management** | Fair resource allocation | P1 |
| **Scalability** | Support 1000+ tenants | P1 |
| **Security** | Authentication & authorization | P0 |
| **Monitoring** | Per-tenant metrics | P1 |

---

## 2. ARCHITECTURE OVERVIEW

### 2.1 Tenant Isolation Strategy

```
┌─────────────────────────────────────────────────────────────────┐
│                        API Gateway (Axum)                       │
│                   Tenant Context Middleware                     │
└────────────────────────────┬────────────────────────────────────┘
                             │
                ┌────────────┴────────────┐
                │                         │
                ▼                         ▼
        ┌───────────────┐         ┌───────────────┐
        │  Tenant A     │         │  Tenant B     │
        │  (Project X)  │         │  (Project Y)  │
        └───────┬───────┘         └───────┬───────┘
                │                         │
                ▼                         ▼
        ┌───────────────┐         ┌───────────────┐
        │  FalkorDB     │         │  FalkorDB     │
        │  graph_uuid_a │         │  graph_uuid_b │
        └───────────────┘         └───────────────┘
```

### 2.2 Layered Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│ Layer 1: API & Authentication                                  │
│  - REST API (public)                                           │
│  - MCP Server (Claude Code)                                    │
│  - Tenant authentication via API key or JWT                    │
└────────────────────────────┬────────────────────────────────────┘
                             │
┌────────────────────────────┴────────────────────────────────────┐
│ Layer 2: Tenant Management                                     │
│  - TenantManager (create, delete, configure)                   │
│  - TenantContext (request-scoped tenant info)                  │
│  - Resource quota enforcement                                  │
└────────────────────────────┬────────────────────────────────────┘
                             │
┌────────────────────────────┴────────────────────────────────────┐
│ Layer 3: Graph Operations (Tenant-Aware)                       │
│  - GraphUpdater (with tenant_id)                               │
│  - BatchedIngestor (scoped to tenant graph)                    │
│  - Query execution (tenant-scoped)                             │
└────────────────────────────┬────────────────────────────────────┘
                             │
┌────────────────────────────┴────────────────────────────────────┐
│ Layer 4: Database (FalkorDB)                                   │
│  - Multiple graphs (one per tenant)                            │
│  - Tenant metadata in Redis                                    │
│  - Connection pooling                                          │
└─────────────────────────────────────────────────────────────────┘
```

---

## 3. TENANT MODEL

### 3.1 Tenant Entity

```rust
use uuid::Uuid;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tenant {
    /// Unique tenant identifier (UUID v4)
    pub id: Uuid,

    /// Human-readable name
    pub name: String,

    /// FalkorDB graph name (derived from UUID)
    pub graph_name: String,

    /// Absolute path to project codebase
    pub project_path: String,

    /// Creation timestamp (Unix epoch)
    pub created_at: i64,

    /// Last updated timestamp
    pub updated_at: i64,

    /// Tenant settings
    pub settings: TenantSettings,

    /// Resource quotas
    pub quotas: TenantQuotas,

    /// Status
    pub status: TenantStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantSettings {
    /// Enabled programming languages
    pub languages: Vec<String>,

    /// Batch size for graph operations
    pub batch_size: usize,

    /// Maximum file size to parse (MB)
    pub max_file_size_mb: usize,

    /// Enable real-time file watching
    pub enable_realtime: bool,

    /// Custom indexing rules
    pub index_patterns: Vec<String>,

    /// Exclude patterns
    pub exclude_patterns: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantQuotas {
    /// Maximum nodes in graph
    pub max_nodes: usize,

    /// Maximum relationships
    pub max_relationships: usize,

    /// Maximum graph size (MB)
    pub max_graph_size_mb: usize,

    /// API rate limit (requests/minute)
    pub api_rate_limit: u32,

    /// Concurrent parsing workers
    pub max_workers: usize,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum TenantStatus {
    Active,
    Suspended,
    Archived,
    Indexing,
    Error,
}

impl Default for TenantSettings {
    fn default() -> Self {
        Self {
            languages: vec!["java", "python", "javascript"].map(String::from).collect(),
            batch_size: 1000,
            max_file_size_mb: 10,
            enable_realtime: true,
            index_patterns: vec!["**/*.java", "**/*.py", "**/*.js"].map(String::from).collect(),
            exclude_patterns: vec!["**/node_modules/**", "**/target/**"].map(String::from).collect(),
        }
    }
}

impl Default for TenantQuotas {
    fn default() -> Self {
        Self {
            max_nodes: 1_000_000,
            max_relationships: 5_000_000,
            max_graph_size_mb: 1024,  // 1GB
            api_rate_limit: 1000,
            max_workers: 8,
        }
    }
}
```

### 3.2 Tenant Metadata Storage

Tenant metadata is stored in **Redis** (not in the graph):

```
Key: tenant:{uuid}
Value: {JSON-serialized Tenant object}
TTL: None (persistent)
```

Example:
```json
{
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "name": "MyProject",
    "graph_name": "graph_550e8400e29b41d4a716446655440000",
    "project_path": "/home/user/projects/myproject",
    "created_at": 1701432000,
    "updated_at": 1701432000,
    "settings": {
        "languages": ["java", "python"],
        "batch_size": 1000,
        "max_file_size_mb": 10,
        "enable_realtime": true,
        "index_patterns": ["**/*.java", "**/*.py"],
        "exclude_patterns": ["**/target/**"]
    },
    "quotas": {
        "max_nodes": 1000000,
        "max_relationships": 5000000,
        "max_graph_size_mb": 1024,
        "api_rate_limit": 1000,
        "max_workers": 8
    },
    "status": "Active"
}
```

---

## 4. TENANT MANAGER

### 4.1 TenantManager Implementation

```rust
use dashmap::DashMap;
use std::sync::Arc;
use redis::AsyncCommands;

pub struct TenantManager {
    /// Redis client for metadata storage
    redis_client: redis::Client,

    /// FalkorDB client for graph operations
    falkor_client: Arc<FalkorClient>,

    /// In-memory cache of active tenants
    cache: Arc<DashMap<Uuid, Tenant>>,

    /// Metrics collector
    metrics: Arc<MetricsCollector>,
}

impl TenantManager {
    pub fn new(
        redis_url: &str,
        falkor_client: Arc<FalkorClient>,
    ) -> Result<Self> {
        let redis_client = redis::Client::open(redis_url)?;

        Ok(Self {
            redis_client,
            falkor_client,
            cache: Arc::new(DashMap::new()),
            metrics: Arc::new(MetricsCollector::new()),
        })
    }

    /// Create new tenant
    pub async fn create_tenant(
        &self,
        name: String,
        project_path: String,
        settings: Option<TenantSettings>,
        quotas: Option<TenantQuotas>,
    ) -> Result<Tenant> {
        // Generate UUID
        let tenant_id = Uuid::new_v4();

        // Generate graph name
        let graph_name = format!("graph_{}", tenant_id.simple());

        // Create tenant object
        let tenant = Tenant {
            id: tenant_id,
            name: name.clone(),
            graph_name: graph_name.clone(),
            project_path,
            created_at: chrono::Utc::now().timestamp(),
            updated_at: chrono::Utc::now().timestamp(),
            settings: settings.unwrap_or_default(),
            quotas: quotas.unwrap_or_default(),
            status: TenantStatus::Active,
        };

        // Store in Redis
        self.save_tenant(&tenant).await?;

        // Create FalkorDB graph with indexes
        self.create_tenant_graph(&graph_name).await?;

        // Cache tenant
        self.cache.insert(tenant_id, tenant.clone());

        // Record metrics
        self.metrics.tenant_created(&tenant_id);

        tracing::info!(
            tenant_id = %tenant_id,
            name = %name,
            graph_name = %graph_name,
            "Created new tenant"
        );

        Ok(tenant)
    }

    /// Get tenant by ID (cached)
    pub async fn get_tenant(&self, tenant_id: Uuid) -> Result<Tenant> {
        // Check cache first
        if let Some(tenant) = self.cache.get(&tenant_id) {
            return Ok(tenant.clone());
        }

        // Load from Redis
        let tenant = self.load_tenant(tenant_id).await?;

        // Update cache
        self.cache.insert(tenant_id, tenant.clone());

        Ok(tenant)
    }

    /// Update tenant settings
    pub async fn update_settings(
        &self,
        tenant_id: Uuid,
        settings: TenantSettings,
    ) -> Result<()> {
        let mut tenant = self.get_tenant(tenant_id).await?;
        tenant.settings = settings;
        tenant.updated_at = chrono::Utc::now().timestamp();

        self.save_tenant(&tenant).await?;
        self.cache.insert(tenant_id, tenant);

        Ok(())
    }

    /// Delete tenant (archives data)
    pub async fn delete_tenant(&self, tenant_id: Uuid) -> Result<()> {
        let tenant = self.get_tenant(tenant_id).await?;

        // Archive graph data (optional: export before delete)
        self.falkor_client.delete_graph(&tenant.graph_name).await?;

        // Remove from Redis
        let mut conn = self.redis_client.get_async_connection().await?;
        conn.del(format!("tenant:{}", tenant_id)).await?;

        // Remove from cache
        self.cache.remove(&tenant_id);

        // Record metrics
        self.metrics.tenant_deleted(&tenant_id);

        tracing::info!(
            tenant_id = %tenant_id,
            "Deleted tenant"
        );

        Ok(())
    }

    /// List all tenants
    pub async fn list_tenants(&self) -> Result<Vec<Tenant>> {
        let mut conn = self.redis_client.get_async_connection().await?;

        // Scan for all tenant keys
        let keys: Vec<String> = conn.keys("tenant:*").await?;

        let mut tenants = Vec::new();
        for key in keys {
            let tenant_json: String = conn.get(&key).await?;
            let tenant: Tenant = serde_json::from_str(&tenant_json)?;
            tenants.push(tenant);
        }

        Ok(tenants)
    }

    /// Get tenant statistics
    pub async fn get_tenant_stats(&self, tenant_id: Uuid) -> Result<TenantStats> {
        let tenant = self.get_tenant(tenant_id).await?;

        // Query graph for statistics
        let node_count = self.falkor_client
            .query(&tenant.graph_name, "MATCH (n) RETURN count(n) as count")
            .await?;

        let rel_count = self.falkor_client
            .query(&tenant.graph_name, "MATCH ()-[r]->() RETURN count(r) as count")
            .await?;

        Ok(TenantStats {
            tenant_id,
            node_count: node_count[0]["count"].as_u64().unwrap_or(0) as usize,
            relationship_count: rel_count[0]["count"].as_u64().unwrap_or(0) as usize,
            graph_size_mb: 0,  // TODO: Calculate from FalkorDB
            last_indexed: tenant.updated_at,
        })
    }

    // Private helper methods

    async fn save_tenant(&self, tenant: &Tenant) -> Result<()> {
        let mut conn = self.redis_client.get_async_connection().await?;
        let key = format!("tenant:{}", tenant.id);
        let value = serde_json::to_string(tenant)?;

        conn.set(&key, &value).await?;

        Ok(())
    }

    async fn load_tenant(&self, tenant_id: Uuid) -> Result<Tenant> {
        let mut conn = self.redis_client.get_async_connection().await?;
        let key = format!("tenant:{}", tenant_id);

        let tenant_json: String = conn.get(&key).await
            .map_err(|_| Error::TenantNotFound(tenant_id))?;

        let tenant: Tenant = serde_json::from_str(&tenant_json)?;

        Ok(tenant)
    }

    async fn create_tenant_graph(&self, graph_name: &str) -> Result<()> {
        // Create indexes for performance
        let indexes = vec![
            "CREATE INDEX FOR (n:Class) ON (n.qualified_name)",
            "CREATE INDEX FOR (n:Function) ON (n.qualified_name)",
            "CREATE INDEX FOR (n:Method) ON (n.qualified_name)",
            "CREATE INDEX FOR (n:Module) ON (n.qualified_name)",
            "CREATE INDEX FOR (n:Class) ON (n.language)",
            "CREATE INDEX FOR (n:Function) ON (n.language)",
        ];

        for index_query in indexes {
            self.falkor_client
                .execute_raw(graph_name, index_query)
                .await?;
        }

        tracing::info!(
            graph_name = %graph_name,
            indexes = indexes.len(),
            "Created tenant graph with indexes"
        );

        Ok(())
    }
}

#[derive(Debug, Serialize)]
pub struct TenantStats {
    pub tenant_id: Uuid,
    pub node_count: usize,
    pub relationship_count: usize,
    pub graph_size_mb: usize,
    pub last_indexed: i64,
}
```

---

## 5. TENANT CONTEXT MIDDLEWARE

### 5.1 Request Context

```rust
use axum::{
    extract::{Request, FromRequestParts},
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use std::sync::Arc;

/// Tenant context extracted from request
#[derive(Clone)]
pub struct TenantContext {
    pub tenant: Arc<Tenant>,
}

/// Middleware to extract and validate tenant
pub async fn tenant_context_middleware(
    State(tenant_manager): State<Arc<TenantManager>>,
    mut req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Extract tenant ID from header
    let tenant_id = req
        .headers()
        .get("X-Tenant-ID")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| Uuid::parse_str(s).ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    // Load tenant
    let tenant = tenant_manager
        .get_tenant(tenant_id)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;

    // Check if tenant is active
    if tenant.status != TenantStatus::Active {
        return Err(StatusCode::FORBIDDEN);
    }

    // Inject tenant context
    req.extensions_mut().insert(TenantContext {
        tenant: Arc::new(tenant),
    });

    Ok(next.run(req).await)
}

/// Extract tenant from request extensions
#[async_trait]
impl<S> FromRequestParts<S> for TenantContext
where
    S: Send + Sync,
{
    type Rejection = StatusCode;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        _state: &S,
    ) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<TenantContext>()
            .cloned()
            .ok_or(StatusCode::INTERNAL_SERVER_ERROR)
    }
}
```

### 5.2 Usage in Handlers

```rust
use axum::{Json, extract::State};

/// Index repository endpoint
async fn index_repository(
    tenant: TenantContext,  // Automatically extracted
    State(graph_updater): State<Arc<GraphUpdater>>,
    Json(payload): Json<IndexRequest>,
) -> Result<Json<IndexResponse>, StatusCode> {
    // tenant.tenant contains validated Tenant

    let result = graph_updater
        .index_project(&tenant.tenant.id, &tenant.tenant.project_path)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(IndexResponse {
        nodes_created: result.nodes,
        relationships_created: result.relationships,
    }))
}
```

---

## 6. RESOURCE MANAGEMENT

### 6.1 Quota Enforcement

```rust
pub struct QuotaEnforcer {
    tenant_manager: Arc<TenantManager>,
}

impl QuotaEnforcer {
    /// Check if operation is within quotas
    pub async fn check_quota(
        &self,
        tenant_id: Uuid,
        operation: QuotaOperation,
    ) -> Result<(), QuotaError> {
        let tenant = self.tenant_manager.get_tenant(tenant_id).await?;
        let stats = self.tenant_manager.get_tenant_stats(tenant_id).await?;

        match operation {
            QuotaOperation::AddNodes(count) => {
                if stats.node_count + count > tenant.quotas.max_nodes {
                    return Err(QuotaError::NodeLimitExceeded {
                        current: stats.node_count,
                        requested: count,
                        limit: tenant.quotas.max_nodes,
                    });
                }
            }

            QuotaOperation::AddRelationships(count) => {
                if stats.relationship_count + count > tenant.quotas.max_relationships {
                    return Err(QuotaError::RelationshipLimitExceeded {
                        current: stats.relationship_count,
                        requested: count,
                        limit: tenant.quotas.max_relationships,
                    });
                }
            }

            QuotaOperation::ApiRequest => {
                // Check rate limit (implement with sliding window)
                if self.is_rate_limited(tenant_id).await? {
                    return Err(QuotaError::RateLimitExceeded {
                        limit: tenant.quotas.api_rate_limit,
                    });
                }
            }
        }

        Ok(())
    }

    async fn is_rate_limited(&self, tenant_id: Uuid) -> Result<bool> {
        // Implement sliding window rate limiting
        // Use Redis for distributed rate limiting
        todo!("Implement rate limiting")
    }
}

pub enum QuotaOperation {
    AddNodes(usize),
    AddRelationships(usize),
    ApiRequest,
}

#[derive(Debug, thiserror::Error)]
pub enum QuotaError {
    #[error("Node limit exceeded: {current} + {requested} > {limit}")]
    NodeLimitExceeded {
        current: usize,
        requested: usize,
        limit: usize,
    },

    #[error("Relationship limit exceeded: {current} + {requested} > {limit}")]
    RelationshipLimitExceeded {
        current: usize,
        requested: usize,
        limit: usize,
    },

    #[error("Rate limit exceeded: {limit} requests/minute")]
    RateLimitExceeded { limit: u32 },
}
```

### 6.2 Resource Monitoring

```rust
pub struct ResourceMonitor {
    metrics: Arc<MetricsCollector>,
}

impl ResourceMonitor {
    /// Monitor tenant resource usage
    pub async fn monitor_tenant(&self, tenant_id: Uuid) {
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(60));

            loop {
                interval.tick().await;

                // Collect metrics
                let stats = self.collect_stats(tenant_id).await;

                // Record in metrics
                self.metrics.record_tenant_stats(tenant_id, &stats);

                // Check for quota violations
                if stats.node_count > stats.quota_nodes * 90 / 100 {
                    tracing::warn!(
                        tenant_id = %tenant_id,
                        usage = stats.node_count,
                        limit = stats.quota_nodes,
                        "Tenant approaching node quota (90%)"
                    );
                }
            }
        });
    }
}
```

---

## 7. SECURITY

### 7.1 Authentication Methods

#### API Key Authentication

```rust
pub async fn api_key_auth(
    TypedHeader(auth): TypedHeader<Authorization<Bearer>>,
    State(auth_service): State<Arc<AuthService>>,
    mut req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let api_key = auth.token();

    // Validate API key and get tenant_id
    let tenant_id = auth_service
        .validate_api_key(api_key)
        .await
        .ok_or(StatusCode::UNAUTHORIZED)?;

    // Inject tenant_id for tenant_context_middleware
    req.headers_mut().insert(
        "X-Tenant-ID",
        tenant_id.to_string().parse().unwrap(),
    );

    Ok(next.run(req).await)
}
```

#### JWT Authentication

```rust
pub async fn jwt_auth(
    TypedHeader(auth): TypedHeader<Authorization<Bearer>>,
    State(jwt_secret): State<String>,
    mut req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let token = auth.token();

    // Decode and validate JWT
    let claims = decode_jwt(token, &jwt_secret)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    // Extract tenant_id from claims
    let tenant_id = claims.tenant_id;

    req.headers_mut().insert(
        "X-Tenant-ID",
        tenant_id.to_string().parse().unwrap(),
    );

    Ok(next.run(req).await)
}
```

### 7.2 Authorization

```rust
pub async fn check_permission(
    tenant: TenantContext,
    required_permission: Permission,
) -> Result<(), StatusCode> {
    // Check if tenant has required permission
    // (Could be role-based or capability-based)

    if !tenant.tenant.has_permission(&required_permission) {
        return Err(StatusCode::FORBIDDEN);
    }

    Ok(())
}

pub enum Permission {
    ReadGraph,
    WriteGraph,
    ModifyTenant,
    DeleteTenant,
}
```

---

## 8. MONITORING & OBSERVABILITY

### 8.1 Tenant Metrics

```rust
pub struct TenantMetrics {
    /// Number of nodes per tenant
    pub node_count: IntGaugeVec,

    /// Number of relationships per tenant
    pub relationship_count: IntGaugeVec,

    /// API request count per tenant
    pub api_requests: IntCounterVec,

    /// Parsing duration per tenant
    pub parse_duration: HistogramVec,

    /// Query duration per tenant
    pub query_duration: HistogramVec,
}

impl TenantMetrics {
    pub fn new() -> Self {
        Self {
            node_count: register_int_gauge_vec!(
                "tenant_node_count",
                "Number of nodes in tenant graph",
                &["tenant_id"]
            ).unwrap(),

            relationship_count: register_int_gauge_vec!(
                "tenant_relationship_count",
                "Number of relationships in tenant graph",
                &["tenant_id"]
            ).unwrap(),

            api_requests: register_int_counter_vec!(
                "tenant_api_requests_total",
                "Total API requests per tenant",
                &["tenant_id", "endpoint", "status"]
            ).unwrap(),

            parse_duration: register_histogram_vec!(
                "tenant_parse_duration_seconds",
                "Time to parse files",
                &["tenant_id", "language"]
            ).unwrap(),

            query_duration: register_histogram_vec!(
                "tenant_query_duration_seconds",
                "Time to execute queries",
                &["tenant_id", "query_type"]
            ).unwrap(),
        }
    }
}
```

### 8.2 Health Checks

```rust
async fn tenant_health_check(
    tenant: TenantContext,
    State(falkor_client): State<Arc<FalkorClient>>,
) -> Result<Json<HealthStatus>, StatusCode> {
    // Check graph connectivity
    let graph_ok = falkor_client
        .ping(&tenant.tenant.graph_name)
        .await
        .is_ok();

    // Get stats
    let stats = falkor_client
        .get_graph_stats(&tenant.tenant.graph_name)
        .await
        .ok();

    Ok(Json(HealthStatus {
        tenant_id: tenant.tenant.id,
        status: if graph_ok { "healthy" } else { "unhealthy" },
        graph_accessible: graph_ok,
        node_count: stats.as_ref().map(|s| s.nodes),
        relationship_count: stats.as_ref().map(|s| s.relationships),
    }))
}
```

---

## 9. BEST PRACTICES

### 9.1 Tenant Creation

**DO**:
- ✅ Validate project path exists and is accessible
- ✅ Set reasonable default quotas
- ✅ Create indexes immediately after graph creation
- ✅ Log tenant creation events

**DON'T**:
- ❌ Create tenants without validating paths
- ❌ Use same graph for multiple tenants
- ❌ Skip quota configuration

### 9.2 Query Execution

**DO**:
- ✅ Always include `tenant_id` in queries
- ✅ Use parameterized queries
- ✅ Enforce query timeouts
- ✅ Log slow queries

**DON'T**:
- ❌ Query across tenant boundaries
- ❌ Trust client-provided tenant IDs without validation
- ❌ Allow unbounded queries

### 9.3 Resource Management

**DO**:
- ✅ Monitor tenant resource usage
- ✅ Implement soft limits with warnings
- ✅ Archive inactive tenants
- ✅ Provide clear error messages on quota exceeded

**DON'T**:
- ❌ Allow unlimited resource consumption
- ❌ Delete tenant data without confirmation
- ❌ Ignore quota violations

---

## 10. MIGRATION FROM SINGLE-TENANT

### 10.1 Migration Steps

1. **Backup existing data**
2. **Create default tenant** for existing project
3. **Add `tenant_id` to all nodes**:
   ```cypher
   MATCH (n)
   SET n.tenant_id = $default_tenant_id
   ```
4. **Update application code** to use TenantContext
5. **Test with multiple tenants**
6. **Deploy**

### 10.2 Compatibility

The multi-tenant architecture is **backward compatible**:
- Single-tenant mode can be simulated with one tenant
- Existing APIs work with `X-Tenant-ID` header
- Queries unchanged, just add tenant filtering

---

## 11. FUTURE ENHANCEMENTS

### 11.1 Planned Features (Phase 2)

- **Tenant collaboration**: Share read access between tenants
- **Cross-tenant search**: Federated search across multiple projects
- **Tenant templates**: Pre-configured settings for common project types
- **Automated archival**: Archive inactive tenants after N days
- **Cost tracking**: Track resource usage for billing

### 11.2 Scalability Improvements

- **Horizontal scaling**: Multiple FalkorDB instances with tenant sharding
- **Read replicas**: Per-tenant read replicas for heavy query load
- **Graph partitioning**: Split large tenant graphs across multiple instances

---

## 12. REFERENCES

- [DATABASE_SCHEMA_SPEC.md](./DATABASE_SCHEMA_SPEC.md) - Schema design
- [RUST_MIGRATION_SPEC.md](./RUST_MIGRATION_SPEC.md) - Implementation details
- [FalkorDB Multi-Database](https://docs.falkordb.com/)
- [Redis Cluster](https://redis.io/docs/management/scaling/)
