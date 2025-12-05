//! WebSocket API endpoints (P3-013)
//!
//! This module provides WebSocket endpoints for real-time indexing progress.
//!
//! # Endpoints
//!
//! - `WS /ws/projects/{id}/indexing` - Real-time indexing progress
//!
//! # Event Types
//!
//! The WebSocket sends JSON messages with the following event types:
//! - `started` - Job has started
//! - `progress` - Progress update within a stage
//! - `stage_changed` - Stage transition
//! - `cost_estimate` - Cost estimate available
//! - `enrichment_progress` - Enrichment stage progress
//! - `embedding_progress` - Embedding stage progress
//! - `completed` - Job completed successfully
//! - `failed` - Job failed
//! - `heartbeat` - Keep-alive ping

use actix_web::{web, HttpRequest, HttpResponse, Error};
use actix_ws::Message;
use futures_util::StreamExt;
use std::time::{Duration, Instant};
use tokio::time::interval;

use crate::services::{
    IndexingPubSubService, IndexingEvent, IndexingJobService,
};
use crate::utils::validate_token;
use crate::config::Config;

/// Heartbeat interval (30 seconds)
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(30);
/// Client timeout (60 seconds)
const CLIENT_TIMEOUT: Duration = Duration::from_secs(60);

/// WebSocket handler for indexing progress
///
/// WS /ws/projects/{id}/indexing
///
/// Query parameters:
/// - `token` - JWT authentication token (required)
///
/// Example: `/ws/projects/123/indexing?token=eyJ...`
pub async fn indexing_websocket(
    req: HttpRequest,
    path: web::Path<String>,
    query: web::Query<WebSocketQuery>,
    stream: web::Payload,
    config: web::Data<Config>,
    job_service: web::Data<IndexingJobService>,
    pubsub_service: web::Data<IndexingPubSubService>,
) -> Result<HttpResponse, Error> {
    let project_id = path.into_inner();
    let token = &query.token;

    // Validate JWT token
    let claims = validate_token(token, &config.jwt.secret)
        .map_err(|_| actix_web::error::ErrorUnauthorized("Invalid token"))?;

    let user_id = claims.sub;

    log::info!(
        "WebSocket connection for project {} by user {}",
        project_id,
        user_id
    );

    // Upgrade to WebSocket
    let (response, session, msg_stream) = actix_ws::handle(&req, stream)?;

    // Spawn the WebSocket handler
    actix_web::rt::spawn(handle_websocket(
        session,
        msg_stream,
        project_id,
        user_id,
        job_service.get_ref().clone(),
        pubsub_service.get_ref().clone(),
    ));

    Ok(response)
}

/// Query parameters for WebSocket connection
#[derive(Debug, serde::Deserialize)]
pub struct WebSocketQuery {
    /// JWT authentication token
    pub token: String,
}

/// Handle WebSocket connection
async fn handle_websocket(
    mut session: actix_ws::Session,
    mut msg_stream: actix_ws::MessageStream,
    project_id: String,
    user_id: String,
    job_service: IndexingJobService,
    pubsub_service: IndexingPubSubService,
) {
    log::debug!("WebSocket handler started for project {}", project_id);

    // Subscribe to project events
    let mut event_receiver = match pubsub_service.subscribe(&project_id).await {
        Ok(rx) => rx,
        Err(e) => {
            log::error!("Failed to subscribe to events: {}", e);
            let _ = session.close(None).await;
            return;
        }
    };

    // Send current job status if active
    if let Ok(Some(job)) = job_service.get_project_job_status(&project_id).await {
        let status_msg = serde_json::json!({
            "type": "current_status",
            "job_id": job.id,
            "stage": job.stage,
            "progress": job.progress,
            "stats": job.stats,
        });
        if let Ok(json) = serde_json::to_string(&status_msg) {
            let _ = session.text(json).await;
        }
    }

    let mut last_heartbeat = Instant::now();
    let mut heartbeat_interval = interval(HEARTBEAT_INTERVAL);

    loop {
        tokio::select! {
            // Handle incoming WebSocket messages
            Some(msg) = msg_stream.next() => {
                match msg {
                    Ok(Message::Ping(bytes)) => {
                        last_heartbeat = Instant::now();
                        if session.pong(&bytes).await.is_err() {
                            break;
                        }
                    }
                    Ok(Message::Pong(_)) => {
                        last_heartbeat = Instant::now();
                    }
                    Ok(Message::Text(text)) => {
                        // Handle client commands (e.g., cancel job)
                        if let Ok(cmd) = serde_json::from_str::<ClientCommand>(&text) {
                            handle_client_command(&cmd, &job_service, &project_id, &user_id).await;
                        }
                        last_heartbeat = Instant::now();
                    }
                    Ok(Message::Close(reason)) => {
                        log::debug!("WebSocket closed by client: {:?}", reason);
                        break;
                    }
                    Err(e) => {
                        log::error!("WebSocket error: {}", e);
                        break;
                    }
                    _ => {}
                }
            }

            // Handle server events
            Ok(event) = event_receiver.recv() => {
                // Send event to client
                if let Ok(json) = serde_json::to_string(&event) {
                    if session.text(json).await.is_err() {
                        break;
                    }
                }

                // Check if job is complete, but keep connection alive
                // Client can choose to disconnect
            }

            // Send heartbeat
            _ = heartbeat_interval.tick() => {
                // Check for client timeout
                if Instant::now().duration_since(last_heartbeat) > CLIENT_TIMEOUT {
                    log::info!("WebSocket client timeout for project {}", project_id);
                    break;
                }

                // Send heartbeat event
                let heartbeat = IndexingEvent::Heartbeat {
                    timestamp: chrono::Utc::now().timestamp(),
                };
                if let Ok(json) = serde_json::to_string(&heartbeat) {
                    if session.text(json).await.is_err() {
                        break;
                    }
                }

                // Also send ping
                if session.ping(b"").await.is_err() {
                    break;
                }
            }
        }
    }

    // Cleanup
    log::debug!("WebSocket handler finished for project {}", project_id);
    let _ = session.close(None).await;
    pubsub_service.cleanup_channel(&project_id).await;
}

/// Client command structure
#[derive(Debug, serde::Deserialize)]
#[serde(tag = "command", rename_all = "snake_case")]
enum ClientCommand {
    /// Cancel the current job
    Cancel { job_id: String },
    /// Request current status
    Status,
    /// Ping (keep-alive)
    Ping,
}

/// Handle client commands
async fn handle_client_command(
    cmd: &ClientCommand,
    job_service: &IndexingJobService,
    project_id: &str,
    _user_id: &str,
) {
    match cmd {
        ClientCommand::Cancel { job_id } => {
            log::info!("Received cancel request for job {}", job_id);
            if let Err(e) = job_service.cancel_job(job_id).await {
                log::error!("Failed to cancel job: {}", e);
            }
        }
        ClientCommand::Status => {
            if let Ok(Some(job)) = job_service.get_project_job_status(project_id).await {
                log::debug!("Status request: job {} at stage {}", job.id, job.stage);
            }
        }
        ClientCommand::Ping => {
            // Just a keep-alive, no action needed
        }
    }
}

/// Configure WebSocket routes
pub fn configure_websocket(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/ws")
            .route("/projects/{id}/indexing", web::get().to(indexing_websocket)),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_command_deserialization() {
        let cancel_json = r#"{"command": "cancel", "job_id": "job-123"}"#;
        let cmd: ClientCommand = serde_json::from_str(cancel_json).unwrap();
        match cmd {
            ClientCommand::Cancel { job_id } => assert_eq!(job_id, "job-123"),
            _ => panic!("Wrong command type"),
        }

        let status_json = r#"{"command": "status"}"#;
        let cmd: ClientCommand = serde_json::from_str(status_json).unwrap();
        assert!(matches!(cmd, ClientCommand::Status));

        let ping_json = r#"{"command": "ping"}"#;
        let cmd: ClientCommand = serde_json::from_str(ping_json).unwrap();
        assert!(matches!(cmd, ClientCommand::Ping));
    }

    #[test]
    fn test_websocket_query_deserialization() {
        let query: WebSocketQuery = serde_json::from_str(r#"{"token": "abc123"}"#).unwrap();
        assert_eq!(query.token, "abc123");
    }
}
