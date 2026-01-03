//! AI/LLM integration module (P5-001, P5-002, P5-004, P5-006, P5-009, P5-010, P5-023, P5-035, P5-061-071, P9-026, P9-027, P9-031)
//!
//! This module provides:
//! - LLMProvider trait for different LLM backends
//! - Gemini API client (default provider)
//! - OpenRouter embedding client for feature embeddings
//! - Rate limiting & retry logic for LLM APIs
//! - Redis caching for enrichment (90% hit target)
//! - EnrichmentService for code analysis with feature assignment
//! - Batched LLM requests for cost optimization
//! - LLM-assisted prompt generation
//! - Embedding input builder with custom enrichment support (P5-035)
//! - DynamicNodeProcessor for non-indexed file extraction (P9-026, P9-027)
//! - EnrichmentOrderService for leaf-first ordering (P9-031)
//! - Node Discovery Tools for LLM (P5-061-071)
//! - SummaryChunkService for structured summary storage (Phase 3)
//! - ChunkSplitter for recursive text chunking with tiktoken
//! - AstCodeChunker for AST-aware code chunking

pub mod llm_provider;
pub mod gemini_client;
pub mod openrouter_chat_client;
pub mod openrouter_embedding_client;
pub mod voyage_client;
pub mod rate_limiter;
pub mod enrichment_cache;
pub mod enrichment_service;
pub mod enrichment_models;
pub mod prompt_generator;
pub mod embedding_input;
pub mod dynamic_node_processor;
pub mod enrichment_order;
pub mod feature_tools;
pub mod feature_tool_executor;
pub mod node_discovery_models;
pub mod node_discovery_tools;
pub mod node_discovery_tool_executor;
pub mod summary_chunk_service;
pub mod embedding_text_builder;
pub mod chunk_splitter;
pub mod ast_code_chunker;
pub mod code_chunk_service;
pub mod context_provider;

pub use llm_provider::*;
pub use gemini_client::*;
pub use openrouter_chat_client::*;
pub use openrouter_embedding_client::*;
pub use voyage_client::*;
pub use rate_limiter::*;
pub use enrichment_cache::*;
pub use enrichment_service::*;
pub use enrichment_models::*;
pub use prompt_generator::*;
pub use embedding_input::*;
pub use dynamic_node_processor::*;
pub use enrichment_order::*;
pub use feature_tools::*;
pub use feature_tool_executor::*;
pub use node_discovery_models::*;
pub use node_discovery_tools::*;
pub use node_discovery_tool_executor::*;
pub use summary_chunk_service::*;
pub use embedding_text_builder::*;
pub use chunk_splitter::*;
pub use ast_code_chunker::*;
pub use code_chunk_service::*;
pub use context_provider::*;
