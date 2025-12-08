//! AI/LLM integration module (P5-001, P5-002, P5-004, P5-006, P5-009, P5-010, P5-023, P5-035)
//!
//! This module provides:
//! - LLMProvider trait for different LLM backends
//! - Gemini API client (default provider)
//! - Rate limiting & retry logic for LLM APIs
//! - Redis caching for enrichment (90% hit target)
//! - EnrichmentService for code analysis with feature assignment
//! - Batched LLM requests for cost optimization
//! - LLM-assisted prompt generation
//! - Embedding input builder with custom enrichment support (P5-035)

pub mod llm_provider;
pub mod gemini_client;
pub mod rate_limiter;
pub mod enrichment_cache;
pub mod enrichment_service;
pub mod enrichment_models;
pub mod prompt_generator;
pub mod embedding_input;

pub use llm_provider::*;
pub use gemini_client::*;
pub use rate_limiter::*;
pub use enrichment_cache::*;
pub use enrichment_service::*;
pub use enrichment_models::*;
pub use prompt_generator::*;
pub use embedding_input::*;
