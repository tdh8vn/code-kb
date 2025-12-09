//! Indexing Pub/Sub Service (P3-014)
//!
//! This module provides Redis pub/sub functionality for real-time job events.
//!
//! # Features
//!
//! - Publish job events to Redis channels
//! - Subscribe to job events for WebSocket broadcasting
//! - Event types: started, progress, stage_changed, completed, failed
//!
//! # Channel Pattern
//!
//! Events are published to: `indexing:{project_id}`
//!
//! # Example
//!
//! ```rust,ignore
//! use code_graph_rag::services::IndexingPubSubService;
//!
//! let service = IndexingPubSubService::new(redis_client);
//!
//! // Publish a progress event
//! service.publish_progress("project-123", "job-456", 50.0).await?;
//!
//! // Subscribe to project events
//! let mut receiver = service.subscribe("project-123").await?;
//! while let Some(event) = receiver.recv().await {
//!     println!("Event: {:?}", event);
//! }
//! ```

use redis::{AsyncCommands, Client as RedisClient};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;
use std::sync::Arc;
use std::collections::HashMap;
use tokio::sync::RwLock;

use crate::error::AppError;
use super::indexing_job_service::{IndexingStage, StageProgress, IndexingStats, CostEstimate};

/// Channel prefix for indexing events
const CHANNEL_PREFIX: &str = "indexing:";

/// Event types for indexing jobs
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum IndexingEvent {
    /// Job has started
    Started {
        job_id: String,
        project_id: String,
        estimated_time_seconds: u64,
    },

    /// Progress update within a stage
    Progress {
        job_id: String,
        project_id: String,
        stage: IndexingStage,
        current: usize,
        total: usize,
        percentage: f64,
        message: Option<String>,
    },

    /// Stage has changed
    StageChanged {
        job_id: String,
        project_id: String,
        previous_stage: IndexingStage,
        current_stage: IndexingStage,
    },

    /// Cost estimate available
    CostEstimate {
        job_id: String,
        project_id: String,
        estimated_entities: usize,
        estimated_cost: f64,
        estimated_time_seconds: u64,
    },

    /// Enrichment progress (during enriching stage)
    EnrichmentProgress {
        job_id: String,
        project_id: String,
        entities_enriched: usize,
        total_entities: usize,
        cost_spent: f64,
    },

    /// Embedding progress (during embedding stage)
    EmbeddingProgress {
        job_id: String,
        project_id: String,
        embeddings_generated: usize,
        total_embeddings: usize,
    },

    /// Entity-level progress (P9-034) - shows current entity being processed
    EntityProgress {
        job_id: String,
        project_id: String,
        stage: IndexingStage,
        entity_name: String,
        entity_type: String,
        entity_index: usize,
        total_entities: usize,
    },

    /// Dynamic node progress (P9-033)
    DynamicNodeProgress {
        job_id: String,
        project_id: String,
        files_processed: usize,
        total_files: usize,
        current_file: Option<String>,
    },

    /// Job completed successfully
    Completed {
        job_id: String,
        project_id: String,
        stats: IndexingStats,
        duration_seconds: u64,
    },

    /// Job failed
    Failed {
        job_id: String,
        project_id: String,
        error: String,
        stage: IndexingStage,
    },

    /// Heartbeat (keep-alive for WebSocket)
    Heartbeat {
        timestamp: i64,
    },
}

impl IndexingEvent {
    /// Get the project ID for this event
    pub fn project_id(&self) -> Option<&str> {
        match self {
            IndexingEvent::Started { project_id, .. } => Some(project_id),
            IndexingEvent::Progress { project_id, .. } => Some(project_id),
            IndexingEvent::StageChanged { project_id, .. } => Some(project_id),
            IndexingEvent::CostEstimate { project_id, .. } => Some(project_id),
            IndexingEvent::EnrichmentProgress { project_id, .. } => Some(project_id),
            IndexingEvent::EmbeddingProgress { project_id, .. } => Some(project_id),
            IndexingEvent::EntityProgress { project_id, .. } => Some(project_id),
            IndexingEvent::DynamicNodeProgress { project_id, .. } => Some(project_id),
            IndexingEvent::Completed { project_id, .. } => Some(project_id),
            IndexingEvent::Failed { project_id, .. } => Some(project_id),
            IndexingEvent::Heartbeat { .. } => None,
        }
    }

    /// Get the job ID for this event
    pub fn job_id(&self) -> Option<&str> {
        match self {
            IndexingEvent::Started { job_id, .. } => Some(job_id),
            IndexingEvent::Progress { job_id, .. } => Some(job_id),
            IndexingEvent::StageChanged { job_id, .. } => Some(job_id),
            IndexingEvent::CostEstimate { job_id, .. } => Some(job_id),
            IndexingEvent::EnrichmentProgress { job_id, .. } => Some(job_id),
            IndexingEvent::EmbeddingProgress { job_id, .. } => Some(job_id),
            IndexingEvent::EntityProgress { job_id, .. } => Some(job_id),
            IndexingEvent::DynamicNodeProgress { job_id, .. } => Some(job_id),
            IndexingEvent::Completed { job_id, .. } => Some(job_id),
            IndexingEvent::Failed { job_id, .. } => Some(job_id),
            IndexingEvent::Heartbeat { .. } => None,
        }
    }
}

/// Subscriber for indexing events
pub type EventReceiver = broadcast::Receiver<IndexingEvent>;

/// Indexing Pub/Sub Service
#[derive(Clone)]
pub struct IndexingPubSubService {
    redis_client: RedisClient,
    /// Local broadcast channels for WebSocket clients (per project)
    local_channels: Arc<RwLock<HashMap<String, broadcast::Sender<IndexingEvent>>>>,
    /// Channel capacity for broadcast
    channel_capacity: usize,
}

impl IndexingPubSubService {
    /// Create a new IndexingPubSubService
    pub fn new(redis_client: RedisClient) -> Self {
        Self {
            redis_client,
            local_channels: Arc::new(RwLock::new(HashMap::new())),
            channel_capacity: 100,
        }
    }

    /// Create with custom channel capacity
    pub fn with_capacity(redis_client: RedisClient, capacity: usize) -> Self {
        Self {
            redis_client,
            local_channels: Arc::new(RwLock::new(HashMap::new())),
            channel_capacity: capacity,
        }
    }

    // =========================================================================
    // Publishing Methods
    // =========================================================================

    /// Publish a job started event
    pub async fn publish_started(
        &self,
        project_id: &str,
        job_id: &str,
        estimated_time_seconds: u64,
    ) -> Result<(), AppError> {
        let event = IndexingEvent::Started {
            job_id: job_id.to_string(),
            project_id: project_id.to_string(),
            estimated_time_seconds,
        };
        self.publish_event(project_id, event).await
    }

    /// Publish a progress update event
    pub async fn publish_progress(
        &self,
        project_id: &str,
        job_id: &str,
        stage: IndexingStage,
        progress: &StageProgress,
    ) -> Result<(), AppError> {
        let event = IndexingEvent::Progress {
            job_id: job_id.to_string(),
            project_id: project_id.to_string(),
            stage,
            current: progress.current,
            total: progress.total,
            percentage: progress.percentage,
            message: progress.message.clone(),
        };
        self.publish_event(project_id, event).await
    }

    /// Publish a stage changed event
    pub async fn publish_stage_changed(
        &self,
        project_id: &str,
        job_id: &str,
        previous_stage: IndexingStage,
        current_stage: IndexingStage,
    ) -> Result<(), AppError> {
        let event = IndexingEvent::StageChanged {
            job_id: job_id.to_string(),
            project_id: project_id.to_string(),
            previous_stage,
            current_stage,
        };
        self.publish_event(project_id, event).await
    }

    /// Publish a cost estimate event
    pub async fn publish_cost_estimate(
        &self,
        project_id: &str,
        job_id: &str,
        estimate: &CostEstimate,
    ) -> Result<(), AppError> {
        let event = IndexingEvent::CostEstimate {
            job_id: job_id.to_string(),
            project_id: project_id.to_string(),
            estimated_entities: estimate.estimated_entities,
            estimated_cost: estimate.estimated_cost,
            estimated_time_seconds: estimate.estimated_time_seconds,
        };
        self.publish_event(project_id, event).await
    }

    /// Publish an enrichment progress event
    pub async fn publish_enrichment_progress(
        &self,
        project_id: &str,
        job_id: &str,
        entities_enriched: usize,
        total_entities: usize,
        cost_spent: f64,
    ) -> Result<(), AppError> {
        let event = IndexingEvent::EnrichmentProgress {
            job_id: job_id.to_string(),
            project_id: project_id.to_string(),
            entities_enriched,
            total_entities,
            cost_spent,
        };
        self.publish_event(project_id, event).await
    }

    /// Publish an embedding progress event
    pub async fn publish_embedding_progress(
        &self,
        project_id: &str,
        job_id: &str,
        embeddings_generated: usize,
        total_embeddings: usize,
    ) -> Result<(), AppError> {
        let event = IndexingEvent::EmbeddingProgress {
            job_id: job_id.to_string(),
            project_id: project_id.to_string(),
            embeddings_generated,
            total_embeddings,
        };
        self.publish_event(project_id, event).await
    }

    /// Publish an entity progress event (P9-034)
    pub async fn publish_entity_progress(
        &self,
        project_id: &str,
        job_id: &str,
        stage: IndexingStage,
        entity_name: &str,
        entity_type: &str,
        entity_index: usize,
        total_entities: usize,
    ) -> Result<(), AppError> {
        let event = IndexingEvent::EntityProgress {
            job_id: job_id.to_string(),
            project_id: project_id.to_string(),
            stage,
            entity_name: entity_name.to_string(),
            entity_type: entity_type.to_string(),
            entity_index,
            total_entities,
        };
        self.publish_event(project_id, event).await
    }

    /// Publish a dynamic node progress event (P9-033)
    pub async fn publish_dynamic_node_progress(
        &self,
        project_id: &str,
        job_id: &str,
        files_processed: usize,
        total_files: usize,
        current_file: Option<&str>,
    ) -> Result<(), AppError> {
        let event = IndexingEvent::DynamicNodeProgress {
            job_id: job_id.to_string(),
            project_id: project_id.to_string(),
            files_processed,
            total_files,
            current_file: current_file.map(|s| s.to_string()),
        };
        self.publish_event(project_id, event).await
    }

    /// Publish a job completed event
    pub async fn publish_completed(
        &self,
        project_id: &str,
        job_id: &str,
        stats: &IndexingStats,
        duration_seconds: u64,
    ) -> Result<(), AppError> {
        let event = IndexingEvent::Completed {
            job_id: job_id.to_string(),
            project_id: project_id.to_string(),
            stats: stats.clone(),
            duration_seconds,
        };
        self.publish_event(project_id, event).await
    }

    /// Publish a job failed event
    pub async fn publish_failed(
        &self,
        project_id: &str,
        job_id: &str,
        error: &str,
        stage: IndexingStage,
    ) -> Result<(), AppError> {
        let event = IndexingEvent::Failed {
            job_id: job_id.to_string(),
            project_id: project_id.to_string(),
            error: error.to_string(),
            stage,
        };
        self.publish_event(project_id, event).await
    }

    // =========================================================================
    // Subscription Methods
    // =========================================================================

    /// Subscribe to events for a specific project
    pub async fn subscribe(&self, project_id: &str) -> Result<EventReceiver, AppError> {
        let mut channels = self.local_channels.write().await;

        let receiver = if let Some(sender) = channels.get(project_id) {
            sender.subscribe()
        } else {
            let (sender, receiver) = broadcast::channel(self.channel_capacity);
            channels.insert(project_id.to_string(), sender);
            receiver
        };

        Ok(receiver)
    }

    /// Get subscriber count for a project
    pub async fn subscriber_count(&self, project_id: &str) -> usize {
        let channels = self.local_channels.read().await;
        channels.get(project_id)
            .map(|s| s.receiver_count())
            .unwrap_or(0)
    }

    /// Check if a project has any subscribers
    pub async fn has_subscribers(&self, project_id: &str) -> bool {
        self.subscriber_count(project_id).await > 0
    }

    // =========================================================================
    // Private Methods
    // =========================================================================

    /// Publish an event to both Redis and local subscribers
    async fn publish_event(&self, project_id: &str, event: IndexingEvent) -> Result<(), AppError> {
        // Publish to local subscribers first (for WebSocket)
        self.publish_local(project_id, &event).await;

        // Publish to Redis for distributed subscribers
        self.publish_redis(project_id, &event).await?;

        Ok(())
    }

    /// Publish to local broadcast channel
    async fn publish_local(&self, project_id: &str, event: &IndexingEvent) {
        let channels = self.local_channels.read().await;
        if let Some(sender) = channels.get(project_id) {
            // Ignore send errors (no subscribers)
            let _ = sender.send(event.clone());
        }
    }

    /// Publish to Redis channel
    async fn publish_redis(&self, project_id: &str, event: &IndexingEvent) -> Result<(), AppError> {
        let mut conn = self.redis_client.get_multiplexed_async_connection().await
            .map_err(|e| AppError::Database(format!("Redis connection failed: {}", e)))?;

        let channel = format!("{}{}", CHANNEL_PREFIX, project_id);
        let message = serde_json::to_string(event)
            .map_err(|e| AppError::Internal(format!("Failed to serialize event: {}", e)))?;

        conn.publish(&channel, &message).await
            .map_err(|e| AppError::Database(format!("Redis PUBLISH failed: {}", e)))?;

        Ok(())
    }

    /// Remove a channel when no subscribers remain
    pub async fn cleanup_channel(&self, project_id: &str) {
        let mut channels = self.local_channels.write().await;
        if let Some(sender) = channels.get(project_id) {
            if sender.receiver_count() == 0 {
                channels.remove(project_id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_serialization() {
        let event = IndexingEvent::Started {
            job_id: "job-123".to_string(),
            project_id: "project-456".to_string(),
            estimated_time_seconds: 120,
        };

        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("\"type\":\"started\""));
        assert!(json.contains("\"job_id\":\"job-123\""));

        let parsed: IndexingEvent = serde_json::from_str(&json).unwrap();
        match parsed {
            IndexingEvent::Started { job_id, project_id, .. } => {
                assert_eq!(job_id, "job-123");
                assert_eq!(project_id, "project-456");
            }
            _ => panic!("Wrong event type"),
        }
    }

    #[test]
    fn test_progress_event() {
        let event = IndexingEvent::Progress {
            job_id: "job-123".to_string(),
            project_id: "project-456".to_string(),
            stage: IndexingStage::Parsing,
            current: 50,
            total: 100,
            percentage: 50.0,
            message: Some("Parsing file.rs".to_string()),
        };

        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("\"type\":\"progress\""));
        assert!(json.contains("\"stage\":\"parsing\""));
    }

    #[test]
    fn test_stage_changed_event() {
        let event = IndexingEvent::StageChanged {
            job_id: "job-123".to_string(),
            project_id: "project-456".to_string(),
            previous_stage: IndexingStage::Parsing,
            current_stage: IndexingStage::Enriching,
        };

        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("\"type\":\"stage_changed\""));
        assert!(json.contains("\"previous_stage\":\"parsing\""));
        assert!(json.contains("\"current_stage\":\"enriching\""));
    }

    #[test]
    fn test_completed_event() {
        let stats = IndexingStats {
            files_scanned: 100,
            classes_found: 20,
            functions_found: 50,
            methods_found: 80,
            relationships_created: 200,
            entities_enriched: 100,
            embeddings_generated: 100,
            enrichment_cost_spent: 0.15,
        };

        let event = IndexingEvent::Completed {
            job_id: "job-123".to_string(),
            project_id: "project-456".to_string(),
            stats,
            duration_seconds: 60,
        };

        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("\"type\":\"completed\""));
        assert!(json.contains("\"files_scanned\":100"));
    }

    #[test]
    fn test_failed_event() {
        let event = IndexingEvent::Failed {
            job_id: "job-123".to_string(),
            project_id: "project-456".to_string(),
            error: "Out of memory".to_string(),
            stage: IndexingStage::Parsing,
        };

        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("\"type\":\"failed\""));
        assert!(json.contains("\"error\":\"Out of memory\""));
    }

    #[test]
    fn test_event_project_id() {
        let event = IndexingEvent::Started {
            job_id: "job-123".to_string(),
            project_id: "project-456".to_string(),
            estimated_time_seconds: 120,
        };

        assert_eq!(event.project_id(), Some("project-456"));
        assert_eq!(event.job_id(), Some("job-123"));

        let heartbeat = IndexingEvent::Heartbeat { timestamp: 0 };
        assert_eq!(heartbeat.project_id(), None);
        assert_eq!(heartbeat.job_id(), None);
    }
}
