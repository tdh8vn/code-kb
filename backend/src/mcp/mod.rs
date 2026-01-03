//! MCP (Model Context Protocol) Module
//!
//! This module provides MCP server capabilities for code-kb, enabling
//! AI agents like Claude Code to search and explore the codebase.
//!
//! ## Transport
//!
//! Uses "Streamable HTTP" transport (MCP spec 2025-03-26):
//! - Single endpoint: POST /api/mcp
//! - JSON-RPC 2.0 messages
//! - Response: application/json or text/event-stream
//!
//! ## Available Tools
//!
//! - `search` - Hybrid search (keyword + semantic + LLM rerank)
//! - `get_related_nodes` - Graph traversal for relationships
//!
//! ## Authentication
//!
//! All MCP endpoints require a project token:
//! ```
//! Authorization: Bearer pkt_xxx...
//! ```

pub mod schemas;
pub mod protocol;
pub mod server;
pub mod query_translator;
pub mod keyword_searcher;
pub mod semantic_searcher;
pub mod reranker;
pub mod search_service;
pub mod related_nodes_service;

pub use schemas::*;
pub use protocol::*;
pub use server::*;
pub use query_translator::*;
pub use keyword_searcher::*;
pub use semantic_searcher::*;
pub use reranker::*;
pub use search_service::*;
pub use related_nodes_service::*;
