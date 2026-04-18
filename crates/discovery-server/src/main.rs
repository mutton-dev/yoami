//! Yoami discovery server — A2A Agent Card directory + future relay support.
//!
//! HTTP API:
//!   POST   /a2a/register      Register an AgentCard
//!   GET    /a2a/directory     List all registered agents
//!   GET    /a2a/lookup?name=  Lookup agent by name
//!   DELETE /a2a/unregister?agent_id=  Remove registration

use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::Json,
    routing::{delete, get, post},
    Router,
};
use p2p_protocol::a2a::AgentCard;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

type Directory = Arc<Mutex<HashMap<String, AgentCard>>>;

#[derive(Clone)]
struct AppState {
    directory: Directory,
}

#[derive(Deserialize)]
struct LookupQuery {
    name: String,
}

#[derive(Deserialize)]
struct UnregisterQuery {
    agent_id: String,
}

#[derive(Serialize)]
#[allow(dead_code)]
struct ApiError {
    error: String,
}

async fn register(
    State(state): State<AppState>,
    Json(card): Json<AgentCard>,
) -> (StatusCode, Json<serde_json::Value>) {
    let agent_id = card.agent_id.clone();
    state
        .directory
        .lock()
        .unwrap()
        .insert(agent_id.clone(), card);
    tracing::info!(agent_id = %agent_id, "agent registered");
    (
        StatusCode::OK,
        Json(serde_json::json!({"agent_id": agent_id, "ok": true})),
    )
}

async fn list_directory(State(state): State<AppState>) -> Json<serde_json::Value> {
    let dir = state.directory.lock().unwrap();
    let agents: Vec<AgentCard> = dir.values().cloned().collect();
    let count = agents.len();
    Json(serde_json::json!({"agents": agents, "count": count}))
}

async fn lookup(
    State(state): State<AppState>,
    Query(q): Query<LookupQuery>,
) -> (StatusCode, Json<serde_json::Value>) {
    let dir = state.directory.lock().unwrap();
    let found: Vec<&AgentCard> = dir.values().filter(|a| a.name == q.name).collect();
    if found.is_empty() {
        (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error": "agent not found"})),
        )
    } else {
        (StatusCode::OK, Json(serde_json::json!({"agents": found})))
    }
}

async fn unregister(
    State(state): State<AppState>,
    Query(q): Query<UnregisterQuery>,
) -> (StatusCode, Json<serde_json::Value>) {
    let removed = state
        .directory
        .lock()
        .unwrap()
        .remove(&q.agent_id)
        .is_some();
    if removed {
        (StatusCode::OK, Json(serde_json::json!({"ok": true})))
    } else {
        (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error": "agent_id not found"})),
        )
    }
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({"status": "ok", "service": "yoami-discovery"}))
}

pub fn build_router(directory: Directory) -> Router {
    let state = AppState { directory };
    Router::new()
        .route("/health", get(health))
        .route("/a2a/register", post(register))
        .route("/a2a/directory", get(list_directory))
        .route("/a2a/lookup", get(lookup))
        .route("/a2a/unregister", delete(unregister))
        .with_state(state)
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let directory: Directory = Arc::new(Mutex::new(HashMap::new()));
    let app = build_router(directory);

    let addr = "0.0.0.0:8080";
    tracing::info!("discovery-server listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Method, Request};
    use tower::ServiceExt;

    fn make_state() -> Directory {
        Arc::new(Mutex::new(HashMap::new()))
    }

    #[tokio::test]
    async fn test_health_endpoint() {
        let app = build_router(make_state());
        let req = Request::builder()
            .method(Method::GET)
            .uri("/health")
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_register_and_directory() {
        let app = build_router(make_state());
        let card = AgentCard::new(
            "test-agent",
            "12D3KooWTest",
            "0.2.0",
            vec!["p2p_send".into()],
        );
        let body = serde_json::to_string(&card).unwrap();

        let req = Request::builder()
            .method(Method::POST)
            .uri("/a2a/register")
            .header("content-type", "application/json")
            .body(Body::from(body))
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);

        let req2 = Request::builder()
            .method(Method::GET)
            .uri("/a2a/directory")
            .body(Body::empty())
            .unwrap();
        let resp2 = app.oneshot(req2).await.unwrap();
        assert_eq!(resp2.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(resp2.into_body(), usize::MAX)
            .await
            .unwrap();
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(json["count"], 1);
    }

    #[tokio::test]
    async fn test_lookup_not_found() {
        let app = build_router(make_state());
        let req = Request::builder()
            .method(Method::GET)
            .uri("/a2a/lookup?name=nonexistent")
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_unregister() {
        let directory = make_state();
        let card = AgentCard::new("agent-x", "peer-x", "0.2.0", vec![]);
        let agent_id = card.agent_id.clone();
        directory.lock().unwrap().insert(agent_id.clone(), card);

        let app = build_router(directory);
        let req = Request::builder()
            .method(Method::DELETE)
            .uri(format!("/a2a/unregister?agent_id={}", agent_id))
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }
}
