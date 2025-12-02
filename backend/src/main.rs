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

use actix_web::{web, App, HttpServer, middleware};
use actix_cors::Cors;
use dotenv::dotenv;
use std::env;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Load environment variables
    dotenv().ok();
    
    // Initialize logger
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));
    
    // Get configuration from environment
    let host = env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = env::var("SERVER_PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse::<u16>()
        .expect("SERVER_PORT must be a valid port number");
    
    log::info!("Starting Code Graph RAG server at {}:{}", host, port);
    
    // Start HTTP server
    HttpServer::new(|| {
        let cors = Cors::permissive(); // TODO: Configure CORS properly for production
        
        App::new()
            .wrap(middleware::Logger::default())
            .wrap(cors)
            .route("/", web::get().to(|| async { "Code Graph RAG API v0.1.0" }))
            .route("/health", web::get().to(|| async { "OK" }))
    })
    .bind((host, port))?
    .run()
    .await
}
