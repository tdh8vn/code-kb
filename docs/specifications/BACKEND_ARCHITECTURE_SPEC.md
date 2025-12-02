# Backend Architecture Specification

**Version**: 1.0
**Date**: 2025-12-02
**Status**: Design
**Authors**: System Architecture Team

---

## TABLE OF CONTENTS

1. [Executive Summary](#1-executive-summary)
2. [Technology Stack](#2-technology-stack)
3. [Project Structure](#3-project-structure)
4. [Layer Architecture](#4-layer-architecture)
5. [API Layer](#5-api-layer)
6. [Service Layer](#6-service-layer)
7. [Data Access Layer](#7-data-access-layer)
8. [Background Jobs](#8-background-jobs)
9. [Caching Strategy](#9-caching-strategy)
10. [Security](#10-security)

---

## 1. EXECUTIVE SUMMARY

### 1.1 Overview

The Graph-Code backend is a **high-performance Rust service** built with Actix-web that provides:
- RESTful API for project management and code querying
- WebSocket server for real-time indexing progress
- Background job processing for code parsing and enrichment
- Multi-tenant data isolation
- Integration with FalkorDB, MySQL, and Redis

### 1.2 Key Design Principles

1. **Performance**: Rust for speed, async/await for concurrency
2. **Safety**: Strong typing, ownership system prevents data races
3. **Scalability**: Horizontal scaling, stateless design
4. **Modularity**: Clear separation of concerns
5. **Testability**: Dependency injection, trait-based abstractions

---

## 2. TECHNOLOGY STACK

| Technology | Version | Purpose |
|------------|---------|---------|
| **Rust** | 1.75+ | Primary language |
| **Actix-web** | 4.4+ | HTTP server & routing |
| **Tokio** | 1.35+ | Async runtime |
| **Diesel** | 2.1+ | MySQL ORM |
| **Redis** | 7.2+ | Caching & job queue |
| **FalkorDB Client** | Custom | Graph database client |
| **Serde** | 1.0+ | Serialization/deserialization |
| **jsonwebtoken** | 9.2+ | JWT authentication |
| **argon2** | 0.5+ | Password hashing |
| **onnxruntime** | 1.17+ | Embedding model inference |
| **tree-sitter** | 0.20+ | Code parsing |

---

## 3. PROJECT STRUCTURE

```
backend/
├── src/
│   ├── main.rs                 # Application entry point
│   ├── lib.rs                  # Library root
│   │
│   ├── api/                    # HTTP API layer
│   │   ├── mod.rs
│   │   ├── routes.rs           # Route definitions
│   │   ├── middleware/         # Custom middleware
│   │   │   ├── auth.rs         # JWT authentication
│   │   │   ├── cors.rs         # CORS configuration
│   │   │   ├── logging.rs      # Request logging
│   │   │   └── rate_limit.rs   # Rate limiting
│   │   │
│   │   ├── handlers/           # Request handlers
│   │   │   ├── auth.rs         # Auth endpoints
│   │   │   ├── projects.rs     # Project CRUD
│   │   │   ├── upload.rs       # File upload
│   │   │   ├── indexing.rs     # Indexing control
│   │   │   ├── query.rs        # Code search
│   │   │   └── websocket.rs    # WebSocket handler
│   │   │
│   │   ├── requests/           # Request DTOs
│   │   │   ├── auth.rs
│   │   │   ├── project.rs
│   │   │   └── query.rs
│   │   │
│   │   └── responses/          # Response DTOs
│   │       ├── auth.rs
│   │       ├── project.rs
│   │       ├── query.rs
│   │       └── error.rs
│   │
│   ├── services/               # Business logic layer
│   │   ├── mod.rs
│   │   ├── auth_service.rs     # Authentication logic
│   │   ├── project_service.rs  # Project management
│   │   ├── upload_service.rs   # File upload handling
│   │   ├── indexing_service.rs # Indexing orchestration
│   │   ├── query_service.rs    # Query processing
│   │   ├── storage_service.rs  # File storage
│   │   └── llm_service.rs      # LLM API integration
│   │
│   ├── parsers/                # Code parsing
│   │   ├── mod.rs
│   │   ├── factory.rs          # ProcessorFactory
│   │   ├── definition_processor.rs
│   │   ├── call_processor.rs
│   │   ├── import_processor.rs
│   │   ├── structure_processor.rs
│   │   ├── type_inference.rs
│   │   │
│   │   └── languages/          # Language-specific
│   │       ├── java.rs
│   │       ├── python.rs
│   │       ├── javascript.rs
│   │       └── rust_lang.rs
│   │
│   ├── indexing/               # Graph indexing
│   │   ├── mod.rs
│   │   ├── graph_updater.rs    # Main orchestrator
│   │   ├── falkordb_ingestor.rs # Batched writes
│   │   ├── function_registry.rs # Trie data structure
│   │   ├── ast_cache.rs        # AST caching
│   │   └── enrichment.rs       # LLM enrichment
│   │
│   ├── ai/                     # AI/LLM integration
│   │   ├── mod.rs
│   │   ├── cypher_generator.rs # NL → Cypher
│   │   ├── rag_orchestrator.rs # RAG agent
│   │   ├── embedding_service.rs # Vector generation
│   │   ├── llm_provider.rs     # LLM abstraction
│   │   └── prompts.rs          # Prompt templates
│   │
│   ├── db/                     # Database layer
│   │   ├── mod.rs
│   │   ├── mysql.rs            # MySQL connection pool
│   │   ├── falkordb.rs         # FalkorDB client
│   │   ├── redis.rs            # Redis client
│   │   │
│   │   ├── models/             # Database models
│   │   │   ├── user.rs
│   │   │   ├── project.rs
│   │   │   ├── indexing_job.rs
│   │   │   └── tenant.rs
│   │   │
│   │   └── repositories/       # Data access
│   │       ├── user_repo.rs
│   │       ├── project_repo.rs
│   │       └── job_repo.rs
│   │
│   ├── jobs/                   # Background jobs
│   │   ├── mod.rs
│   │   ├── worker.rs           # Job worker
│   │   ├── queue.rs            # Job queue
│   │   ├── tasks/              # Job tasks
│   │   │   ├── indexing.rs
│   │   │   ├── enrichment.rs
│   │   │   └── embedding.rs
│   │   │
│   │   └── scheduler.rs        # Job scheduler
│   │
│   ├── utils/                  # Utilities
│   │   ├── mod.rs
│   │   ├── config.rs           # Configuration
│   │   ├── errors.rs           # Error types
│   │   ├── validation.rs       # Input validation
│   │   ├── crypto.rs           # Cryptography
│   │   └── telemetry.rs        # Logging & metrics
│   │
│   └── types/                  # Shared types
│       ├── mod.rs
│       ├── project.rs
│       ├── indexing.rs
│       ├── query.rs
│       └── enrichment.rs
│
├── migrations/                 # Diesel migrations
│   ├── 00000000000000_create_users/
│   ├── 00000000000001_create_projects/
│   └── 00000000000002_create_indexing_jobs/
│
├── tests/                      # Integration tests
│   ├── api/
│   ├── services/
│   └── parsers/
│
├── benches/                    # Benchmarks
│   └── parser_bench.rs
│
├── Cargo.toml
├── .env.example
└── diesel.toml
```

---

## 4. LAYER ARCHITECTURE

```
┌──────────────────────────────────────────────────────────┐
│                    API Layer                             │
│  HTTP Handlers, WebSocket, Middleware, Request/Response │
└────────────────────────┬─────────────────────────────────┘
                         │
┌────────────────────────┴─────────────────────────────────┐
│                  Service Layer                           │
│  Business Logic, Orchestration, Validation               │
└────────────────────────┬─────────────────────────────────┘
                         │
       ┌─────────────────┼─────────────────┐
       │                 │                 │
       ▼                 ▼                 ▼
┌──────────────┐  ┌──────────────┐  ┌──────────────┐
│  Parsing &   │  │  Database    │  │  External    │
│  Indexing    │  │  Layer       │  │  APIs        │
│              │  │              │  │              │
│ - Parsers    │  │ - MySQL      │  │ - LLM APIs   │
│ - GraphUpd.  │  │ - FalkorDB   │  │ - Git        │
│ - Enrichment │  │ - Redis      │  │              │
└──────────────┘  └──────────────┘  └──────────────┘
```

---

## 5. API LAYER

### 5.1 Main Server Setup

```rust
// main.rs
use actix_web::{web, App, HttpServer, middleware};
use actix_cors::Cors;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize telemetry
    telemetry::init();

    // Load configuration
    let config = Config::from_env();

    // Initialize database pools
    let mysql_pool = create_mysql_pool(&config).await?;
    let falkordb_client = create_falkordb_client(&config).await?;
    let redis_client = create_redis_client(&config).await?;

    // Initialize services
    let auth_service = Arc::new(AuthService::new(mysql_pool.clone()));
    let project_service = Arc::new(ProjectService::new(
        mysql_pool.clone(),
        falkordb_client.clone(),
        redis_client.clone()
    ));

    // Start background job workers
    let job_worker = JobWorker::start(4); // 4 worker threads

    log::info!("Starting server on {}:{}", config.host, config.port);

    HttpServer::new(move || {
        App::new()
            // App data (shared state)
            .app_data(web::Data::new(mysql_pool.clone()))
            .app_data(web::Data::new(falkordb_client.clone()))
            .app_data(web::Data::new(redis_client.clone()))
            .app_data(web::Data::new(auth_service.clone()))
            .app_data(web::Data::new(project_service.clone()))

            // Middleware
            .wrap(middleware::Logger::default())
            .wrap(middleware::Compress::default())
            .wrap(cors_config())
            .wrap(RateLimiter::new())

            // Routes
            .configure(api::routes::configure)
    })
    .bind((config.host, config.port))?
    .run()
    .await
}
```

### 5.2 Route Configuration

```rust
// api/routes.rs
use actix_web::web;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg
        // Public routes
        .service(
            web::scope("/api/auth")
                .route("/register", web::post().to(handlers::auth::register))
                .route("/login", web::post().to(handlers::auth::login))
                .route("/refresh", web::post().to(handlers::auth::refresh_token))
                .route("/logout", web::post().to(handlers::auth::logout))
        )

        // Protected routes
        .service(
            web::scope("/api/projects")
                .wrap(middleware::auth::JwtAuth)
                .route("", web::get().to(handlers::projects::list))
                .route("", web::post().to(handlers::projects::create))
                .route("/{id}", web::get().to(handlers::projects::get))
                .route("/{id}", web::put().to(handlers::projects::update))
                .route("/{id}", web::delete().to(handlers::projects::delete))
                .route("/{id}/config", web::get().to(handlers::projects::get_config))
                .route("/{id}/config", web::put().to(handlers::projects::update_config))
                .route("/{id}/upload", web::post().to(handlers::upload::upload_zip))
                .route("/{id}/upload/git", web::post().to(handlers::upload::clone_git))
                .route("/{id}/index", web::post().to(handlers::indexing::start))
                .route("/{id}/indexing/status", web::get().to(handlers::indexing::get_status))
                .route("/{id}/indexing/cancel", web::post().to(handlers::indexing::cancel))
                .route("/{id}/query", web::post().to(handlers::query::query))
                .route("/{id}/search", web::post().to(handlers::query::search))
        )

        // WebSocket
        .route("/ws/projects/{id}/indexing", web::get().to(handlers::websocket::indexing_ws));
}
```

### 5.3 Authentication Middleware

```rust
// api/middleware/auth.rs
use actix_web::{
    dev::{Service, ServiceRequest, ServiceResponse, Transform},
    Error, HttpMessage,
};
use futures_util::future::{ok, Ready};
use jsonwebtoken::{decode, DecodingKey, Validation};

pub struct JwtAuth;

impl<S, B> Transform<S, ServiceRequest> for JwtAuth
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Transform = JwtAuthMiddleware<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ok(JwtAuthMiddleware { service })
    }
}

pub struct JwtAuthMiddleware<S> {
    service: S,
}

impl<S, B> Service<ServiceRequest> for JwtAuthMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>>>>;

    fn poll_ready(&self, ctx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.service.poll_ready(ctx)
    }

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let auth_header = req.headers().get("Authorization");

        if let Some(auth_value) = auth_header {
            if let Ok(auth_str) = auth_value.to_str() {
                if let Some(token) = auth_str.strip_prefix("Bearer ") {
                    // Validate JWT token
                    let secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");
                    let key = DecodingKey::from_secret(secret.as_bytes());
                    let validation = Validation::default();

                    match decode::<Claims>(token, &key, &validation) {
                        Ok(token_data) => {
                            // Insert user_id into request extensions
                            req.extensions_mut().insert(UserId(token_data.claims.sub));

                            let fut = self.service.call(req);
                            return Box::pin(async move {
                                let res = fut.await?;
                                Ok(res)
                            });
                        }
                        Err(e) => {
                            return Box::pin(async move {
                                Err(ErrorUnauthorized(format!("Invalid token: {}", e)))
                            });
                        }
                    }
                }
            }
        }

        Box::pin(async move {
            Err(ErrorUnauthorized("Missing or invalid Authorization header"))
        })
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,      // user_id
    pub email: String,
    pub exp: usize,       // Expiration time
    pub iat: usize,       // Issued at
}
```

### 5.4 Request Handler Example

```rust
// api/handlers/projects.rs
use actix_web::{web, HttpResponse, Result};
use crate::{
    api::{requests, responses},
    services::ProjectService,
    utils::errors::ApiError,
};

pub async fn create(
    req: web::Json<requests::CreateProjectRequest>,
    project_service: web::Data<Arc<ProjectService>>,
    user_id: UserId,  // Extracted by auth middleware
) -> Result<HttpResponse, ApiError> {
    // Validate request
    req.validate()?;

    // Call service
    let project = project_service
        .create_project(&user_id.0, req.into_inner())
        .await?;

    // Return response
    Ok(HttpResponse::Created().json(responses::ProjectResponse {
        success: true,
        project,
    }))
}

pub async fn list(
    query: web::Query<requests::ListProjectsQuery>,
    project_service: web::Data<Arc<ProjectService>>,
    user_id: UserId,
) -> Result<HttpResponse, ApiError> {
    let projects = project_service
        .list_projects(&user_id.0, query.into_inner())
        .await?;

    Ok(HttpResponse::Ok().json(responses::ProjectListResponse {
        success: true,
        projects,
        pagination: None, // TODO: implement pagination
    }))
}
```

### 5.5 WebSocket Handler

```rust
// api/handlers/websocket.rs
use actix_web::{web, HttpRequest, HttpResponse, Error};
use actix_ws::Message;
use futures_util::StreamExt;

pub async fn indexing_ws(
    req: HttpRequest,
    stream: web::Payload,
    project_id: web::Path<String>,
) -> Result<HttpResponse, Error> {
    let (response, mut session, mut msg_stream) = actix_ws::handle(&req, stream)?;

    // Validate JWT token from query params
    let token = req.query_string().split('=').nth(1).ok_or(ErrorUnauthorized("No token"))?;
    let user_id = validate_jwt(token)?;

    // Verify project ownership
    verify_project_ownership(&project_id, &user_id).await?;

    // Subscribe to Redis pub/sub for indexing events
    let mut pubsub = redis_client.get_async_pubsub().await?;
    pubsub.subscribe(&format!("indexing:{}", project_id)).await?;

    // Spawn task to forward Redis messages to WebSocket
    actix_rt::spawn(async move {
        let mut pubsub_stream = pubsub.on_message();

        loop {
            tokio::select! {
                // Handle incoming WebSocket messages
                Some(Ok(msg)) = msg_stream.next() => {
                    match msg {
                        Message::Text(text) => {
                            // Handle client messages (e.g., subscribe/unsubscribe)
                            handle_client_message(text, &mut session).await;
                        }
                        Message::Ping(bytes) => {
                            session.pong(&bytes).await.ok();
                        }
                        Message::Close(_) => break,
                        _ => {}
                    }
                }

                // Forward Redis pub/sub messages to WebSocket
                Some(msg) = pubsub_stream.next() => {
                    let payload: String = msg.get_payload().unwrap();
                    session.text(payload).await.ok();
                }
            }
        }
    });

    Ok(response)
}
```

---

## 6. SERVICE LAYER

### 6.1 Service Trait Pattern

```rust
// services/mod.rs
use async_trait::async_trait;

#[async_trait]
pub trait Service: Send + Sync {
    type Error;

    async fn health_check(&self) -> Result<(), Self::Error>;
}
```

### 6.2 Project Service

```rust
// services/project_service.rs
use crate::{
    db::{models::Project, repositories::ProjectRepository},
    types::{ProjectId, UserId},
    utils::errors::ServiceError,
};

pub struct ProjectService {
    project_repo: Arc<ProjectRepository>,
    falkordb_client: Arc<FalkorDBClient>,
    redis_client: Arc<RedisClient>,
}

impl ProjectService {
    pub fn new(
        project_repo: Arc<ProjectRepository>,
        falkordb_client: Arc<FalkorDBClient>,
        redis_client: Arc<RedisClient>,
    ) -> Self {
        Self {
            project_repo,
            falkordb_client,
            redis_client,
        }
    }

    pub async fn create_project(
        &self,
        user_id: &UserId,
        req: CreateProjectRequest,
    ) -> Result<Project, ServiceError> {
        // Validate input
        self.validate_project_name(&req.name)?;

        // Check quota
        let count = self.project_repo.count_by_user(user_id).await?;
        if count >= MAX_PROJECTS_PER_USER {
            return Err(ServiceError::QuotaExceeded);
        }

        // Generate project_id
        let project_id = ProjectId::new();

        // Create project in MySQL
        let project = self.project_repo.create(user_id, &project_id, req).await?;

        // Create FalkorDB graph
        let graph_name = format!("graph_{}", project_id.simple());
        self.falkordb_client.create_graph(&graph_name).await?;

        // Store tenant metadata in Redis
        let tenant_meta = TenantMetadata {
            id: project_id,
            user_id: user_id.clone(),
            name: project.name.clone(),
            graph_name,
            status: "created".to_string(),
            created_at: Utc::now().timestamp(),
            settings: TenantSettings::default(),
        };
        self.redis_client
            .set(
                &format!("tenant:{}", project_id),
                &serde_json::to_string(&tenant_meta)?,
                Some(Duration::days(365)),
            )
            .await?;

        Ok(project)
    }

    pub async fn list_projects(
        &self,
        user_id: &UserId,
        query: ListProjectsQuery,
    ) -> Result<Vec<Project>, ServiceError> {
        self.project_repo.list_by_user(user_id, query).await
    }

    pub async fn get_project(
        &self,
        project_id: &ProjectId,
        user_id: &UserId,
    ) -> Result<Project, ServiceError> {
        let project = self.project_repo.get_by_id(project_id).await?;

        // Verify ownership
        if project.user_id != *user_id {
            return Err(ServiceError::AccessDenied);
        }

        Ok(project)
    }

    pub async fn delete_project(
        &self,
        project_id: &ProjectId,
        user_id: &UserId,
    ) -> Result<(), ServiceError> {
        // Verify ownership
        let project = self.get_project(project_id, user_id).await?;

        // Check if indexing is in progress
        if project.status == "indexing" {
            return Err(ServiceError::ProjectInUse);
        }

        // Delete FalkorDB graph
        let graph_name = format!("graph_{}", project_id.simple());
        self.falkordb_client.drop_graph(&graph_name).await?;

        // Delete from MySQL
        self.project_repo.delete(project_id).await?;

        // Delete Redis metadata
        self.redis_client.del(&format!("tenant:{}", project_id)).await?;

        // Delete storage files
        let storage_path = format!("/var/graphcode/storage/{}", project_id);
        tokio::fs::remove_dir_all(storage_path).await?;

        Ok(())
    }

    fn validate_project_name(&self, name: &str) -> Result<(), ServiceError> {
        if name.len() < 3 || name.len() > 100 {
            return Err(ServiceError::ValidationError(
                "Project name must be between 3 and 100 characters".to_string(),
            ));
        }
        Ok(())
    }
}
```

### 6.3 Indexing Service

```rust
// services/indexing_service.rs
pub struct IndexingService {
    job_repo: Arc<JobRepository>,
    project_repo: Arc<ProjectRepository>,
    job_queue: Arc<JobQueue>,
}

impl IndexingService {
    pub async fn start_indexing(
        &self,
        project_id: &ProjectId,
        config: IndexingConfig,
    ) -> Result<IndexingJob, ServiceError> {
        // Validate project status
        let project = self.project_repo.get_by_id(project_id).await?;
        if project.status != "uploaded" {
            return Err(ServiceError::ProjectNotUploaded);
        }

        // Check for existing jobs
        if let Some(existing) = self.job_repo.get_active_job(project_id).await? {
            return Err(ServiceError::IndexingInProgress(existing.id));
        }

        // Estimate cost
        let cost_estimate = self.estimate_enrichment_cost(project_id, &config).await?;
        if cost_estimate.total_cost_usd > config.max_cost_usd {
            return Err(ServiceError::CostLimitExceeded(cost_estimate));
        }

        // Create job
        let job_id = JobId::new();
        let job = self.job_repo.create(
            &job_id,
            project_id,
            "queued",
            &config,
            cost_estimate.total_cost_usd,
        ).await?;

        // Update project status
        self.project_repo.update_status(project_id, "indexing").await?;

        // Enqueue background job
        self.job_queue.enqueue(IndexingTask {
            job_id,
            project_id: project_id.clone(),
            config,
        }).await?;

        Ok(job)
    }

    async fn estimate_enrichment_cost(
        &self,
        project_id: &ProjectId,
        config: &IndexingConfig,
    ) -> Result<CostEstimate, ServiceError> {
        // Count entities to be enriched
        let entity_count = count_entities(project_id).await?;

        // Estimate tokens per entity
        let tokens_per_entity = 1000;
        let total_tokens = entity_count * tokens_per_entity;

        // Calculate cost (OpenAI GPT-4o pricing)
        let cost_per_1m_tokens = 2.50; // $2.50 per 1M tokens
        let total_cost = (total_tokens as f64 / 1_000_000.0) * cost_per_1m_tokens;

        Ok(CostEstimate {
            total_cost_usd: total_cost,
            entities_to_process: entity_count,
            cached_entities: 0, // TODO: check cache
        })
    }
}
```

---

## 7. DATA ACCESS LAYER

### 7.1 Repository Pattern

```rust
// db/repositories/project_repo.rs
use crate::db::models::Project;
use diesel::prelude::*;
use diesel::r2d2::{ConnectionManager, Pool};

pub struct ProjectRepository {
    pool: Pool<ConnectionManager<MysqlConnection>>,
}

impl ProjectRepository {
    pub fn new(pool: Pool<ConnectionManager<MysqlConnection>>) -> Self {
        Self { pool }
    }

    pub async fn create(
        &self,
        user_id: &UserId,
        project_id: &ProjectId,
        req: CreateProjectRequest,
    ) -> Result<Project, RepositoryError> {
        use crate::schema::projects::dsl::*;

        let new_project = NewProject {
            id: project_id.to_string(),
            user_id: user_id.to_string(),
            name: req.name,
            description: req.description,
            status: "created".to_string(),
            created_at: Utc::now().naive_utc(),
        };

        let conn = &mut self.pool.get()?;

        diesel::insert_into(projects)
            .values(&new_project)
            .execute(conn)?;

        self.get_by_id(project_id).await
    }

    pub async fn get_by_id(&self, project_id: &ProjectId) -> Result<Project, RepositoryError> {
        use crate::schema::projects::dsl::*;

        let conn = &mut self.pool.get()?;

        projects
            .filter(id.eq(project_id.to_string()))
            .first::<Project>(conn)
            .map_err(|e| match e {
                diesel::NotFound => RepositoryError::NotFound,
                _ => RepositoryError::Database(e),
            })
    }

    pub async fn list_by_user(
        &self,
        user_id: &UserId,
        query: ListProjectsQuery,
    ) -> Result<Vec<Project>, RepositoryError> {
        use crate::schema::projects::dsl::*;

        let conn = &mut self.pool.get()?;

        let mut query_builder = projects
            .filter(user_id.eq(user_id.to_string()))
            .into_boxed();

        // Apply filters
        if let Some(status_filter) = query.status {
            query_builder = query_builder.filter(status.eq(status_filter));
        }

        // Apply sorting
        query_builder = match query.sort_by.as_deref() {
            Some("name") => query_builder.order(name.asc()),
            Some("created_at") => query_builder.order(created_at.desc()),
            _ => query_builder.order(modified_at.desc()),
        };

        // Apply pagination
        let offset = (query.page - 1) * query.per_page;
        query_builder = query_builder
            .limit(query.per_page as i64)
            .offset(offset as i64);

        query_builder.load::<Project>(conn).map_err(Into::into)
    }
}
```

### 7.2 FalkorDB Client

```rust
// db/falkordb.rs
use redis::aio::Connection;
use redis::{AsyncCommands, RedisResult};

pub struct FalkorDBClient {
    connection: Arc<Mutex<Connection>>,
}

impl FalkorDBClient {
    pub async fn new(url: &str) -> Result<Self, RedisError> {
        let client = redis::Client::open(url)?;
        let connection = client.get_async_connection().await?;

        Ok(Self {
            connection: Arc::new(Mutex::new(connection)),
        })
    }

    pub async fn create_graph(&self, graph_name: &str) -> Result<(), FalkorDBError> {
        let mut conn = self.connection.lock().await;

        // Create empty graph by creating a dummy node and deleting it
        let query = format!(
            "GRAPH.QUERY {} \"CREATE (n:Init) DELETE n\"",
            graph_name
        );

        conn.query_async::<_, ()>(query).await?;

        Ok(())
    }

    pub async fn execute(
        &self,
        graph_name: &str,
        cypher: &str,
        params: Option<serde_json::Value>,
    ) -> Result<Vec<serde_json::Value>, FalkorDBError> {
        let mut conn = self.connection.lock().await;

        let query = if let Some(p) = params {
            format!(
                "GRAPH.QUERY {} \"{}\" PARAMS {}",
                graph_name,
                cypher,
                p.to_string()
            )
        } else {
            format!("GRAPH.QUERY {} \"{}\"", graph_name, cypher)
        };

        let results: Vec<redis::Value> = conn.query_async(query).await?;

        // Parse results
        Ok(parse_falkordb_results(results))
    }

    pub async fn batch_write(
        &self,
        graph_name: &str,
        nodes: Vec<Node>,
        relationships: Vec<Relationship>,
    ) -> Result<(), FalkorDBError> {
        // Build UNWIND query for batch insert
        let nodes_json = serde_json::to_string(&nodes)?;
        let rels_json = serde_json::to_string(&relationships)?;

        let cypher = format!(
            r#"
            UNWIND $nodes AS node
            MERGE (n {{qualified_name: node.qualified_name, tenant_id: $tenant_id}})
            SET n += node

            WITH collect(n) AS created_nodes
            UNWIND $relationships AS rel
            MATCH (from {{qualified_name: rel.from_qn, tenant_id: $tenant_id}})
            MATCH (to {{qualified_name: rel.to_qn, tenant_id: $tenant_id}})
            CREATE (from)-[r:{{type: rel.type}}]->(to)
            SET r += rel.properties
            "#
        );

        self.execute(
            graph_name,
            &cypher,
            Some(serde_json::json!({
                "nodes": nodes_json,
                "relationships": rels_json,
                "tenant_id": extract_tenant_id(graph_name)
            }))
        ).await?;

        Ok(())
    }
}
```

---

## 8. BACKGROUND JOBS

### 8.1 Job Queue (Redis-backed)

```rust
// jobs/queue.rs
use redis::AsyncCommands;

pub struct JobQueue {
    redis_client: Arc<RedisClient>,
}

impl JobQueue {
    pub async fn enqueue<T: Serialize>(&self, task: T) -> Result<(), JobError> {
        let task_json = serde_json::to_string(&task)?;

        let mut conn = self.redis_client.get_connection().await?;
        conn.rpush("job_queue", task_json).await?;

        // Publish notification for workers
        conn.publish("job_queue:new", "1").await?;

        Ok(())
    }

    pub async fn dequeue(&self) -> Result<Option<String>, JobError> {
        let mut conn = self.redis_client.get_connection().await?;

        let result: Option<String> = conn.blpop("job_queue", 5.0).await?;

        Ok(result)
    }
}
```

### 8.2 Job Worker

```rust
// jobs/worker.rs
pub struct JobWorker {
    queue: Arc<JobQueue>,
    handlers: HashMap<String, Box<dyn JobHandler>>,
}

impl JobWorker {
    pub fn start(num_workers: usize) -> Arc<Self> {
        let worker = Arc::new(Self {
            queue: Arc::new(JobQueue::new()),
            handlers: Self::register_handlers(),
        });

        for i in 0..num_workers {
            let worker_clone = worker.clone();
            tokio::spawn(async move {
                log::info!("Worker {} started", i);
                worker_clone.run().await;
            });
        }

        worker
    }

    async fn run(&self) {
        loop {
            match self.queue.dequeue().await {
                Ok(Some(task_json)) => {
                    let task: Task = serde_json::from_str(&task_json).unwrap();

                    if let Some(handler) = self.handlers.get(&task.task_type) {
                        match handler.handle(task).await {
                            Ok(_) => log::info!("Task completed successfully"),
                            Err(e) => log::error!("Task failed: {}", e),
                        }
                    }
                }
                Ok(None) => {
                    // No tasks, wait a bit
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
                Err(e) => {
                    log::error!("Error dequeuing task: {}", e);
                }
            }
        }
    }

    fn register_handlers() -> HashMap<String, Box<dyn JobHandler>> {
        let mut handlers: HashMap<String, Box<dyn JobHandler>> = HashMap::new();

        handlers.insert(
            "indexing".to_string(),
            Box::new(IndexingTaskHandler::new())
        );

        handlers.insert(
            "enrichment".to_string(),
            Box::new(EnrichmentTaskHandler::new())
        );

        handlers
    }
}
```

### 8.3 Indexing Task Handler

```rust
// jobs/tasks/indexing.rs
#[async_trait]
impl JobHandler for IndexingTaskHandler {
    async fn handle(&self, task: Task) -> Result<(), JobError> {
        let indexing_task: IndexingTask = serde_json::from_value(task.payload)?;

        // Update job status
        self.update_job_status(&indexing_task.job_id, "running", 0).await?;

        // STAGE 1: AST Parsing
        self.emit_progress(&indexing_task, "parsing", 10, "Starting AST parsing").await?;

        let graph_updater = GraphUpdater::new(
            indexing_task.project_id.clone(),
            indexing_task.config.clone(),
        );

        graph_updater.parse_and_index().await?;

        self.emit_progress(&indexing_task, "parsing", 40, "AST parsing complete").await?;

        // STAGE 2: Enrichment (if enabled)
        if indexing_task.config.enable_enrichment {
            self.emit_progress(&indexing_task, "enriching", 40, "Starting enrichment").await?;

            let enrichment_pipeline = EnrichmentPipeline::new(
                indexing_task.project_id.clone(),
                indexing_task.config.enrichment_config.clone(),
            );

            enrichment_pipeline.enrich_all().await?;

            self.emit_progress(&indexing_task, "enriching", 70, "Enrichment complete").await?;
        }

        // STAGE 3: Embedding (if enabled)
        if indexing_task.config.enable_embedding {
            self.emit_progress(&indexing_task, "embedding", 70, "Generating embeddings").await?;

            let embedding_service = EmbeddingService::new();
            embedding_service.embed_all(&indexing_task.project_id).await?;

            self.emit_progress(&indexing_task, "embedding", 95, "Embeddings complete").await?;
        }

        // Finalize
        self.finalize_indexing(&indexing_task).await?;

        self.emit_completed(&indexing_task).await?;

        Ok(())
    }
}
```

---

## 9. CACHING STRATEGY

### 9.1 Cache Layers

```
┌──────────────────────────────────────────────────────────┐
│  L1: Application Cache (HashMap, LRU)                    │
│  - AST cache (in-memory)                                 │
│  - Function registry (in-memory)                         │
└──────────────────────────────────────────────────────────┘
                         │
┌──────────────────────────────────────────────────────────┐
│  L2: Redis Cache                                         │
│  - Enrichment results (1 week TTL)                       │
│  - Query results (5 min TTL)                             │
│  - Session data (24 hours TTL)                           │
└──────────────────────────────────────────────────────────┘
                         │
┌──────────────────────────────────────────────────────────┐
│  L3: Database (MySQL, FalkorDB)                          │
│  - Persistent storage                                    │
└──────────────────────────────────────────────────────────┘
```

### 9.2 Cache Implementation

```rust
// utils/cache.rs
use lru::LruCache;
use std::num::NonZeroUsize;

pub struct CacheManager {
    // L1: In-memory cache
    ast_cache: Arc<Mutex<LruCache<PathBuf, CachedAST>>>,

    // L2: Redis cache
    redis_client: Arc<RedisClient>,
}

impl CacheManager {
    pub fn new(redis_client: Arc<RedisClient>) -> Self {
        Self {
            ast_cache: Arc::new(Mutex::new(
                LruCache::new(NonZeroUsize::new(5000).unwrap())
            )),
            redis_client,
        }
    }

    pub async fn get_enrichment(
        &self,
        entity_hash: &str,
    ) -> Result<Option<EnrichmentData>, CacheError> {
        let key = format!("enrichment:{}", entity_hash);

        let mut conn = self.redis_client.get_connection().await?;
        let result: Option<String> = conn.get(&key).await?;

        Ok(result.and_then(|s| serde_json::from_str(&s).ok()))
    }

    pub async fn set_enrichment(
        &self,
        entity_hash: &str,
        data: &EnrichmentData,
        ttl: Duration,
    ) -> Result<(), CacheError> {
        let key = format!("enrichment:{}", entity_hash);
        let value = serde_json::to_string(data)?;

        let mut conn = self.redis_client.get_connection().await?;
        conn.set_ex(&key, value, ttl.as_secs() as usize).await?;

        Ok(())
    }
}
```

---

## 10. SECURITY

### 10.1 Password Hashing

```rust
// utils/crypto.rs
use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};

pub fn hash_password(password: &str) -> Result<String, CryptoError> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();

    let password_hash = argon2
        .hash_password(password.as_bytes(), &salt)?
        .to_string();

    Ok(password_hash)
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, CryptoError> {
    let parsed_hash = PasswordHash::new(hash)?;
    let argon2 = Argon2::default();

    Ok(argon2.verify_password(password.as_bytes(), &parsed_hash).is_ok())
}
```

### 10.2 Input Validation

```rust
// utils/validation.rs
use validator::Validate;

#[derive(Debug, Validate, Deserialize)]
pub struct CreateProjectRequest {
    #[validate(length(min = 3, max = 100))]
    pub name: String,

    #[validate(length(max = 500))]
    pub description: Option<String>,
}

pub fn validate_request<T: Validate>(req: &T) -> Result<(), ValidationError> {
    req.validate()?;
    Ok(())
}
```

---

**END OF SPECIFICATION**
