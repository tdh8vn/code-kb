mod api;
mod models;
mod services;
mod parsers;
mod indexing;
mod ai;
mod db;
mod utils;
mod config;
mod error;

use std::sync::Arc;

use actix_web::{web, App, HttpServer, middleware};
use actix_cors::Cors;
use dotenv::dotenv;

use crate::api::middleware::JwtAuth;
use crate::config::Config;
use crate::db::{mysql, redis, falkordb};
use crate::services::{
    AuthService, ProjectService, StorageService,
    IndexingJobService, IndexingPubSubService, IndexingWorker,
    EnrichmentTemplateService, CustomEnrichmentService,
    FeatureService, AgentConfigService, EnrichmentRuleService,
    DynamicNodeTypeService,
};
use crate::ai::{GeminiClient, LLMProvider};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Load environment variables
    dotenv().ok();

    // Initialize logger
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    // Load configuration
    let config = Config::from_env()
        .expect("Failed to load configuration from environment");

    log::info!("Starting Code Graph RAG server at {}:{}", config.server.host, config.server.port);

    // Initialize MySQL connection pool
    let database_url = format!(
        "mysql://{}:{}@{}:{}/{}",
        config.database.user,
        config.database.password,
        config.database.host,
        config.database.port,
        config.database.database
    );

    log::info!("Connecting to MySQL at {}:{}...", config.database.host, config.database.port);
    let mysql_pool = mysql::create_pool(&database_url)
        .await
        .expect("Failed to create MySQL connection pool");

    log::info!("Running database migrations...");
    mysql::run_migrations(&mysql_pool)
        .await
        .expect("Failed to run database migrations");

    // Initialize Redis connection
    log::info!("Connecting to Redis at {}:{}...", config.redis.host, config.redis.port);
    let redis_url = format!("redis://{}:{}", config.redis.host, config.redis.port);
    let redis_client = redis::create_client(&redis_url)
        .expect("Failed to create Redis client");

    // Initialize FalkorDB connection
    log::info!("Connecting to FalkorDB at {}:{}...", config.falkordb.host, config.falkordb.port);
    let falkordb_url = format!("redis://{}:{}", config.falkordb.host, config.falkordb.port);
    let falkordb_client = falkordb::FalkorDBClient::new(&falkordb_url)
        .expect("Failed to create FalkorDB client");

    // Create AuthService
    let jwt_expiration_hours = config.jwt.expiration / 3600; // Convert seconds to hours
    let auth_service = AuthService::new(
        mysql_pool.clone(),
        config.jwt.secret.clone(),
        jwt_expiration_hours,
    );

    // Create ProjectService
    let project_service = ProjectService::new(mysql_pool.clone());

    // Create StorageService
    let storage_service = StorageService::new(
        &config.storage.path,
        config.storage.max_upload_size,
    );

    // Create IndexingJobService
    let indexing_job_service = IndexingJobService::new(redis_client.clone());

    // Create IndexingPubSubService
    let indexing_pubsub_service = IndexingPubSubService::new(redis_client.clone());

    // Create EnrichmentTemplateService
    let enrichment_template_service = EnrichmentTemplateService::new(mysql_pool.clone());

    // Create FeatureService
    let feature_service = FeatureService::new(falkordb_client.clone());

    // Create AgentConfigService
    let agent_config_service = AgentConfigService::new(mysql_pool.clone());

    // Create EnrichmentRuleService
    let enrichment_rule_service = EnrichmentRuleService::new(mysql_pool.clone());

    // Create DynamicNodeTypeService
    let dynamic_node_type_service = DynamicNodeTypeService::new(mysql_pool.clone());

    // Create LLMProvider (GeminiClient) if API key is configured
    let llm_provider: Option<Arc<dyn LLMProvider>> = if !config.llm.orchestrator_api_key.is_empty() {
        log::info!("🤖 Initializing LLM provider (Gemini)...");
        Some(Arc::new(GeminiClient::with_config(
            config.llm.orchestrator_api_key.clone(),
            config.llm.orchestrator_model.clone(),
        )))
    } else {
        log::warn!("⚠️ ORCHESTRATOR_API_KEY not set, LLM enrichment will be disabled");
        None
    };

    // Create CustomEnrichmentService (if LLM is available)
    let custom_enrichment_service = llm_provider.clone().map(|llm| {
        CustomEnrichmentService::new(
            mysql_pool.clone(),
            falkordb_client.clone(),
            llm,
        )
    });

    log::info!("✅ All services initialized successfully");

    // Create and start IndexingWorker as a background task
    // Pass the CustomEnrichmentService if LLM is available
    let worker = IndexingWorker::with_enrichment_service(
        indexing_job_service.clone(),
        indexing_pubsub_service.clone(),
        storage_service.clone(),
        project_service.clone(),
        falkordb_client.clone(),
        custom_enrichment_service,
    );

    log::info!("🔧 Starting indexing worker...");
    tokio::spawn(async move {
        if let Err(e) = worker.start().await {
            log::error!("Indexing worker error: {}", e);
        }
    });

    log::info!("🚀 Server starting at http://{}:{}", config.server.host, config.server.port);

    // Clone config for use in closure
    let server_host = config.server.host.clone();
    let server_port = config.server.port;

    // Start HTTP server
    HttpServer::new(move || {
        // Configure CORS - must be outermost middleware to handle errors properly
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .supports_credentials()
            .max_age(3600);

        App::new()
            // Logger is inner middleware (logs after CORS processes)
            .wrap(middleware::Logger::default())
            // CORS must be the LAST wrap to be outermost middleware
            // This ensures ALL responses (including 401, 500 errors) get CORS headers
            .wrap(cors)
            .app_data(web::Data::new(config.clone()))
            .app_data(web::Data::new(auth_service.clone()))
            .app_data(web::Data::new(project_service.clone()))
            .app_data(web::Data::new(storage_service.clone()))
            .app_data(web::Data::new(indexing_job_service.clone()))
            .app_data(web::Data::new(indexing_pubsub_service.clone()))
            .app_data(web::Data::new(falkordb_client.clone()))
            .app_data(web::Data::new(enrichment_template_service.clone()))
            .app_data(web::Data::new(feature_service.clone()))
            .app_data(web::Data::new(agent_config_service.clone()))
            .app_data(web::Data::new(enrichment_rule_service.clone()))
            .app_data(web::Data::new(dynamic_node_type_service.clone()))
            .route("/", web::get().to(|| async { "Code Graph RAG API v0.1.0" }))
            .route("/health", web::get().to(|| async { "OK" }))
            // API routes
            .service(
                web::scope("/api")
                    // Public auth routes (no JWT required)
                    .configure(api::auth::configure_auth_public)
                    // Protected routes with JWT auth
                    .service(
                        web::scope("")
                            .wrap(JwtAuth::new(config.jwt.secret.clone()))
                            // Protected auth routes (me, logout)
                            .configure(api::auth::configure_auth_protected)
                            // Project routes (includes feature routes)
                            .configure(api::projects::configure_projects)
                            // Agent config routes
                            .configure(api::agent_config::configure)
                            // Enrichment template routes
                            .configure(api::enrichment_templates::configure_enrichment_templates)
                    )
            )
            // WebSocket routes (outside /api scope)
            .configure(api::websocket::configure_websocket)
    })
    .bind((server_host, server_port))?
    .run()
    .await
}
