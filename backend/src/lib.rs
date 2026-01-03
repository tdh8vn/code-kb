//! Graph-Code backend library.
//!
//! This library provides code analysis, parsing, and graph indexing
//! functionality for the Graph-Code project.

pub mod ai;
pub mod api;
pub mod config;
pub mod db;
pub mod error;
pub mod graph_schema_v2;
pub mod indexing;
pub mod mcp;
pub mod models;
pub mod parser_adapter;
pub mod parsers;
pub mod services;
pub mod utils;

// Re-export commonly used types
pub use config::Config;
pub use error::{AppError, AppResult};
