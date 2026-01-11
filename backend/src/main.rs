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
mod graph_schema_v2;
mod parser_adapter;
mod mcp;

use std::sync::Arc;

use actix_web::{web, App, HttpServer, middleware};
use actix_cors::Cors;
use dotenv::dotenv;

use crate::api::middleware::{JwtAuth, DeprecationHeaders, ProjectTokenAuth};
use crate::api::classification_templates;
use crate::api::mcp::configure_mcp_routes;
use crate::config::Config;
use crate::db::{mysql, redis, falkordb};
use crate::services::{
    AuthService, ProjectService, StorageService,
    IndexingJobService, IndexingPubSubService, IndexingWorker,
    EnrichmentTemplateService, CustomEnrichmentService,
    FeatureService, AgentConfigService, EnrichmentRuleService,
    DynamicNodeTypeService, EnrichmentPlanService, ClassificationService,
    ExportService, SelectiveEnrichmentService, SummaryEmbeddingService,
    CodeEmbeddingService, DescriptionSynthesisService, ProjectTokenService,
    ProjectRuleService,
};
use crate::ai::{GeminiClient, OpenRouterChatClient, LLMProvider, VoyageClient};
use crate::mcp::{SearchService as McpSearchService, RelatedNodesService};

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

    // Create ProjectTokenService (for MCP API authentication)
    let project_token_service = ProjectTokenService::new(mysql_pool.clone());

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

    // Create EnrichmentPlanService
    let enrichment_plan_service = EnrichmentPlanService::new(mysql_pool.clone());

    // Create FeatureService
    let feature_service = FeatureService::new(falkordb_client.clone());

    // Create AgentConfigService
    let agent_config_service = AgentConfigService::new(mysql_pool.clone());

    // Create EnrichmentRuleService
    let enrichment_rule_service = EnrichmentRuleService::new(mysql_pool.clone());

    // Create ProjectRuleService (for YAML parsing rules management)
    let project_rule_service = ProjectRuleService::new(mysql_pool.clone());

    // Create DynamicNodeTypeService
    let dynamic_node_type_service = DynamicNodeTypeService::new(mysql_pool.clone());

    // Create ClassificationService
    let classification_service = ClassificationService::new(mysql_pool.clone());

    // Create ExportService for analysis export
    let export_dir = std::path::PathBuf::from(&config.storage.path).join("exports");
    let export_service = ExportService::new(
        falkordb_client.clone(),
        project_service.clone(),
        export_dir,
    );

    // Create SelectiveEnrichmentService (basic version without LLM initially)
    let selective_enrichment_service = SelectiveEnrichmentService::new(
        mysql_pool.clone(),
        falkordb_client.clone(),
    );

    // Create LLMProvider based on configured provider
    // Supports: openrouter, google (gemini), openai, anthropic, ollama
    let llm_provider: Option<Arc<dyn LLMProvider>> = if !config.llm.orchestrator_api_key.is_empty() {
        let provider_name = config.llm.orchestrator_provider.to_lowercase();
        log::info!("🤖 Initializing LLM provider ({})...", provider_name);

        match provider_name.as_str() {
            "openrouter" => {
                log::info!("   Using OpenRouter with model: {}", config.llm.orchestrator_model);
                Some(Arc::new(OpenRouterChatClient::with_api_key(
                    config.llm.orchestrator_api_key.clone(),
                    config.llm.orchestrator_model.clone(),
                )) as Arc<dyn LLMProvider>)
            }
            "google" | "gemini" => {
                log::info!("   Using Google Gemini with model: {}", config.llm.orchestrator_model);
                Some(Arc::new(GeminiClient::with_config(
                    config.llm.orchestrator_api_key.clone(),
                    config.llm.orchestrator_model.clone(),
                )) as Arc<dyn LLMProvider>)
            }
            _ => {
                // Default to OpenRouter for unknown providers (most flexible)
                log::warn!("   Unknown provider '{}', defaulting to OpenRouter", provider_name);
                Some(Arc::new(OpenRouterChatClient::with_api_key(
                    config.llm.orchestrator_api_key.clone(),
                    config.llm.orchestrator_model.clone(),
                )) as Arc<dyn LLMProvider>)
            }
        }
    } else {
        log::warn!("⚠️ No LLM API key found. Set one of: OPENROUTER_API_KEY, GOOGLE_API_KEY, OPENAI_API_KEY, ANTHROPIC_API_KEY");
        log::warn!("   LLM enrichment will be disabled");
        None
    };

    // Create CustomEnrichmentService (if LLM is available)
    // Pass task_models config for per-task model selection
    let custom_enrichment_service = llm_provider.clone().map(|llm| {
        CustomEnrichmentService::with_task_models(
            mysql_pool.clone(),
            falkordb_client.clone(),
            llm,
            config.task_models.clone(),
        )
    });

    // Create DescriptionSynthesisService (if LLM is available)
    // Used after enrichment to synthesize optimized descriptions for semantic search
    let description_synthesis_service = llm_provider.clone().map(|llm| {
        DescriptionSynthesisService::with_task_models(
            mysql_pool.clone(),
            falkordb_client.clone(),
            llm,
            config.task_models.clone(),
        )
    });

    // Upgrade SelectiveEnrichmentService with LLM if available
    let selective_enrichment_service = if let Some(ref llm) = llm_provider {
        SelectiveEnrichmentService::with_llm(
            mysql_pool.clone(),
            falkordb_client.clone(),
            llm.clone(),
            Some(config.task_models.clone()),
        )
    } else {
        selective_enrichment_service
    };

    // Create VoyageClient and SummaryEmbeddingService (if VOYAGE_API_KEY is set)
    let (summary_embedding_service, code_embedding_service) = if let Ok(voyage_api_key) = std::env::var("VOYAGE_API_KEY") {
        if !voyage_api_key.is_empty() {
            log::info!("🚢 Initializing Voyage AI client for summary embedding (voyage-3.5)...");
            let voyage_text_client = Arc::new(VoyageClient::new_for_text(voyage_api_key.clone()));
            let summary_service = Some(SummaryEmbeddingService::new(
                voyage_text_client,
                Arc::new(falkordb_client.clone()),
            ));

            log::info!("🚢 Initializing Voyage AI client for code embedding (voyage-code-3)...");
            let voyage_code_client = Arc::new(VoyageClient::new_for_code(voyage_api_key));
            let code_service = Some(CodeEmbeddingService::new(
                voyage_code_client,
                Arc::new(falkordb_client.clone()),
                Arc::new(storage_service.clone()),
            ));

            (summary_service, code_service)
        } else {
            log::warn!("⚠️ VOYAGE_API_KEY is empty. Embedding services will be disabled.");
            (None, None)
        }
    } else {
        log::warn!("⚠️ VOYAGE_API_KEY not set. Embedding services will be disabled.");
        (None, None)
    };

    // Create MCP services (if LLM and Voyage are available)
    let (mcp_search_service, mcp_related_service) = if let (Some(ref llm), Ok(voyage_key)) = (
        llm_provider.clone(),
        std::env::var("VOYAGE_API_KEY"),
    ) {
        if !voyage_key.is_empty() {
            log::info!("🔍 Initializing MCP search services...");
            let search_service = McpSearchService::new(
                falkordb_client.clone(),
                llm.clone(),
                voyage_key,
            ).with_storage(Arc::new(storage_service.clone()));

            let related_service = RelatedNodesService::new(falkordb_client.clone());

            (Some(Arc::new(search_service)), Some(Arc::new(related_service)))
        } else {
            log::warn!("⚠️ VOYAGE_API_KEY is empty. MCP search services will be disabled.");
            (None, None)
        }
    } else {
        log::warn!("⚠️ LLM or VOYAGE_API_KEY not available. MCP search services will be disabled.");
        (None, None)
    };

    log::info!("✅ All services initialized successfully");

    // Clone custom_enrichment_service for use in processing endpoints
    let custom_enrichment_service_clone = custom_enrichment_service.clone();

    // Create and start IndexingWorker as a background task
    // Pass all required services for full functionality (including dynamic node processing)
    let worker = IndexingWorker::with_all_services(
        indexing_job_service.clone(),
        indexing_pubsub_service.clone(),
        storage_service.clone(),
        project_service.clone(),
        falkordb_client.clone(),
        custom_enrichment_service,
        description_synthesis_service,
        Some(dynamic_node_type_service.clone()),
        llm_provider.clone(),
        Some(enrichment_rule_service.clone()),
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
            .app_data(web::Data::new(enrichment_plan_service.clone()))
            .app_data(web::Data::new(feature_service.clone()))
            .app_data(web::Data::new(agent_config_service.clone()))
            .app_data(web::Data::new(enrichment_rule_service.clone()))
            .app_data(web::Data::new(project_rule_service.clone()))
            .app_data(web::Data::new(dynamic_node_type_service.clone()))
            .app_data(web::Data::new(classification_service.clone()))
            .app_data(web::Data::new(export_service.clone()))
            .app_data(web::Data::new(selective_enrichment_service.clone()))
            .app_data(web::Data::new(custom_enrichment_service_clone.clone()))
            .app_data(web::Data::new(summary_embedding_service.clone()))
            .app_data(web::Data::new(code_embedding_service.clone()))
            .app_data(web::Data::new(llm_provider.clone()))
            .app_data(web::Data::new(project_token_service.clone()))
            .app_data(web::Data::new(mcp_search_service.clone()))
            .app_data(web::Data::new(mcp_related_service.clone()))
            .route("/", web::get().to(|| async { "Code Graph RAG API v0.1.0" }))
            .route("/health", web::get().to(|| async { "OK" }))
            // API routes
            .service(
                web::scope("/api")
                    // Public auth routes (no JWT required)
                    .configure(api::auth::configure_auth_public)
                    // Public enrichment template defaults (no JWT required)
                    .configure(api::enrichment_templates::configure_enrichment_templates)
                    // MCP routes (Project Token auth, not JWT)
                    // IMPORTANT: Must be registered BEFORE JWT scope to avoid being caught by it
                    // These endpoints are for AI agents like Claude Code
                    .service(
                        web::scope("/mcp")
                            .wrap(ProjectTokenAuth::new(project_token_service.clone()))
                            .configure(configure_mcp_routes)
                    )
                    // Protected routes with JWT auth
                    .service(
                        web::scope("")
                            .wrap(JwtAuth::new(config.jwt.secret.clone()))
                            // Schema V2 deprecation headers for node_type → definition_type migration
                            .wrap(DeprecationHeaders)
                            // Protected auth routes (me, logout)
                            .configure(api::auth::configure_auth_protected)
                            // Project routes (includes all /projects/{id}/* routes)
                            // NOTE: All project-related routes MUST be in configure_projects
                            // to avoid Actix-web scope conflict. Do NOT add separate scopes like:
                            // - /projects/{id}/agent-config (already in configure_projects)
                            // - /projects/{id}/dynamic-node-types (already in configure_projects)
                            // - /projects/{id}/enrichment/* (already in configure_projects)
                            .configure(api::projects::configure_projects)
                    )
            )
            // WebSocket routes (outside /api scope)
            .configure(api::websocket::configure_websocket)
    })
    .bind((server_host, server_port))?
    .run()
    .await
}
