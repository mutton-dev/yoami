//! Yoami discovery server — A2A Agent Card directory with multi-tenant support.
//!
//! HTTP API:
//!   POST   /a2a/register      Register an AgentCard (tenant-scoped)
//!   GET    /a2a/directory     List agents in tenant namespace
//!   GET    /a2a/lookup?name=  Lookup agent by name in tenant namespace
//!   DELETE /a2a/unregister?agent_id=  Remove registration
//!   GET    /health            Health check
//!
//! Auth: X-Api-Key header. Missing key → "public" namespace (self-host compat).
//! Rate limits: individual=10k/day, team=100k/day, enterprise=unlimited.
//! API keys loaded from YOAMI_API_KEYS env: "raw:tenant:plan,raw2:tenant2:plan2"

use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::Json,
    routing::{delete, get, post},
    Router,
};
use p2p_protocol::a2a::AgentCard;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, RwLock},
    time::{SystemTime, UNIX_EPOCH},
};

// ── Auth ─────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
struct TenantInfo {
    tenant_id: String,
    plan: String,
    daily_limit: u32, // 0 = unlimited
}

#[derive(Clone, Default)]
struct AuthLayer {
    /// SHA-256(raw_api_key) → TenantInfo
    keys: Arc<RwLock<HashMap<String, TenantInfo>>>,
}

impl AuthLayer {
    fn from_env() -> Self {
        let layer = AuthLayer::default();
        if let Ok(val) = std::env::var("YOAMI_API_KEYS") {
            let mut keys = layer.keys.write().unwrap();
            for entry in val.split(',') {
                let parts: Vec<&str> = entry.split(':').collect();
                if parts.len() == 3 {
                    let daily_limit = match parts[2] {
                        "individual" => 10_000,
                        "team" => 100_000,
                        _ => 0,
                    };
                    keys.insert(
                        sha256_hex(parts[0]),
                        TenantInfo {
                            tenant_id: parts[1].to_string(),
                            plan: parts[2].to_string(),
                            daily_limit,
                        },
                    );
                }
            }
        }
        layer
    }

    fn resolve(&self, raw_key: &str) -> Option<TenantInfo> {
        self.keys.read().unwrap().get(&sha256_hex(raw_key)).cloned()
    }

    #[cfg(test)]
    fn insert(&self, raw_key: &str, tenant_id: &str, plan: &str, daily_limit: u32) {
        self.keys.write().unwrap().insert(
            sha256_hex(raw_key),
            TenantInfo {
                tenant_id: tenant_id.to_string(),
                plan: plan.to_string(),
                daily_limit,
            },
        );
    }
}

fn sha256_hex(s: &str) -> String {
    hex::encode(Sha256::digest(s.as_bytes()))
}

// ── Rate limiting ─────────────────────────────────────────────────────────────

/// In-memory counter: (tenant_id, day_since_epoch) → count
type RateCounter = Arc<Mutex<HashMap<(String, u64), u32>>>;

fn today_day() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        / 86400
}

fn check_and_increment(counter: &RateCounter, tenant_id: &str, limit: u32) -> bool {
    if limit == 0 {
        return true;
    }
    let mut map = counter.lock().unwrap();
    let count = map.entry((tenant_id.to_string(), today_day())).or_insert(0);
    if *count >= limit {
        return false;
    }
    *count += 1;
    true
}

// ── State ─────────────────────────────────────────────────────────────────────

/// tenant_id → (agent_id → AgentCard)
type Directory = Arc<RwLock<HashMap<String, HashMap<String, AgentCard>>>>;

#[derive(Clone)]
struct AppState {
    directory: Directory,
    auth: AuthLayer,
    rate_counter: RateCounter,
    /// Optional yoami-cloud-api URL for dynamic key validation
    cloud_url: Option<String>,
    http_client: reqwest::Client,
}

impl AppState {
    fn new(auth: AuthLayer) -> Self {
        Self {
            directory: Arc::new(RwLock::new(HashMap::new())),
            auth,
            rate_counter: Arc::new(Mutex::new(HashMap::new())),
            cloud_url: std::env::var("YOAMI_CLOUD_URL").ok(),
            http_client: reqwest::Client::new(),
        }
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

async fn resolve_tenant(
    headers: &HeaderMap,
    state: &AppState,
) -> Result<TenantInfo, (StatusCode, Json<serde_json::Value>)> {
    let raw = match headers.get("X-Api-Key").and_then(|v| v.to_str().ok()) {
        None => {
            return Ok(TenantInfo {
                tenant_id: "public".to_string(),
                plan: "free".to_string(),
                daily_limit: 0,
            })
        }
        Some(k) => k.to_string(),
    };

    // Check local cache first
    if let Some(info) = state.auth.resolve(&raw) {
        return Ok(info);
    }

    // Fallback: validate against yoami-cloud-api
    if let Some(ref cloud_url) = state.cloud_url {
        let resp = state
            .http_client
            .get(format!("{}/api-keys/validate", cloud_url))
            .header("x-api-key", &raw)
            .send()
            .await;

        if let Ok(r) = resp {
            if r.status().is_success() {
                if let Ok(body) = r.json::<serde_json::Value>().await {
                    if body["valid"].as_bool().unwrap_or(false) {
                        let plan = body["plan"].as_str().unwrap_or("free");
                        let daily_limit = match plan {
                            "individual" => 10_000,
                            "team" => 100_000,
                            "enterprise" => 0,
                            _ => 1_000,
                        };
                        let key_hash = sha256_hex(&raw);
                        let info = TenantInfo {
                            tenant_id: key_hash.clone(),
                            plan: plan.to_string(),
                            daily_limit,
                        };
                        state.auth.keys.write().unwrap().insert(key_hash, info.clone());
                        return Ok(info);
                    }
                }
            }
        }
    }

    Err((
        StatusCode::UNAUTHORIZED,
        Json(serde_json::json!({"error": "invalid api key"})),
    ))
}

fn check_rate(
    state: &AppState,
    tenant: &TenantInfo,
) -> Result<(), (StatusCode, Json<serde_json::Value>)> {
    if !check_and_increment(&state.rate_counter, &tenant.tenant_id, tenant.daily_limit) {
        Err((
            StatusCode::TOO_MANY_REQUESTS,
            Json(serde_json::json!({"error": "rate limit exceeded", "plan": tenant.plan})),
        ))
    } else {
        Ok(())
    }
}

// ── Query params ──────────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct LookupQuery {
    name: String,
}

#[derive(Deserialize)]
struct UnregisterQuery {
    agent_id: String,
}

// ── Handlers ──────────────────────────────────────────────────────────────────

async fn register(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(card): Json<AgentCard>,
) -> (StatusCode, Json<serde_json::Value>) {
    let tenant = match resolve_tenant(&headers, &state).await {
        Ok(t) => t,
        Err(e) => return e,
    };
    if let Err(e) = check_rate(&state, &tenant) {
        return e;
    }
    let agent_id = card.agent_id.clone();
    state
        .directory
        .write()
        .unwrap()
        .entry(tenant.tenant_id.clone())
        .or_default()
        .insert(agent_id.clone(), card);
    tracing::info!(tenant = %tenant.tenant_id, agent_id = %agent_id, "agent registered");
    (
        StatusCode::OK,
        Json(serde_json::json!({"agent_id": agent_id, "ok": true})),
    )
}

async fn list_directory(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> (StatusCode, Json<serde_json::Value>) {
    let tenant = match resolve_tenant(&headers, &state).await {
        Ok(t) => t,
        Err(e) => return e,
    };
    if let Err(e) = check_rate(&state, &tenant) {
        return e;
    }
    let dir = state.directory.read().unwrap();
    let agents: Vec<AgentCard> = dir
        .get(&tenant.tenant_id)
        .map(|m| m.values().cloned().collect())
        .unwrap_or_default();
    let count = agents.len();
    (
        StatusCode::OK,
        Json(serde_json::json!({"agents": agents, "count": count})),
    )
}

async fn lookup(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<LookupQuery>,
) -> (StatusCode, Json<serde_json::Value>) {
    let tenant = match resolve_tenant(&headers, &state).await {
        Ok(t) => t,
        Err(e) => return e,
    };
    if let Err(e) = check_rate(&state, &tenant) {
        return e;
    }
    let dir = state.directory.read().unwrap();
    let found: Vec<AgentCard> = dir
        .get(&tenant.tenant_id)
        .map(|m| m.values().filter(|a| a.name == q.name).cloned().collect())
        .unwrap_or_default();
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
    headers: HeaderMap,
    Query(q): Query<UnregisterQuery>,
) -> (StatusCode, Json<serde_json::Value>) {
    let tenant = match resolve_tenant(&headers, &state).await {
        Ok(t) => t,
        Err(e) => return e,
    };
    let removed = state
        .directory
        .write()
        .unwrap()
        .get_mut(&tenant.tenant_id)
        .and_then(|m| m.remove(&q.agent_id))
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

pub(crate) fn build_router(state: AppState) -> Router {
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
    let auth = AuthLayer::from_env();
    let state = AppState::new(auth);
    let app = build_router(state);
    let addr =
        std::env::var("YOAMI_DISCOVERY_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_string());
    tracing::info!("discovery-server listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Method, Request},
    };
    use tower::ServiceExt;

    fn make_state() -> AppState {
        let mut s = AppState::new(AuthLayer::default());
        s.cloud_url = None; // no cloud API in tests
        s
    }

    fn make_card(name: &str) -> AgentCard {
        AgentCard::new(name, "12D3KooWTest", "0.3.0", vec!["p2p_send".into()])
    }

    async fn do_register(app: Router, card: &AgentCard, api_key: Option<&str>) -> axum::response::Response {
        let mut builder = Request::builder()
            .method(Method::POST)
            .uri("/a2a/register")
            .header("content-type", "application/json");
        if let Some(key) = api_key {
            builder = builder.header("X-Api-Key", key);
        }
        let req = builder
            .body(Body::from(serde_json::to_string(card).unwrap()))
            .unwrap();
        app.oneshot(req).await.unwrap()
    }

    // ── Existing tests (maintained) ───────────────────────────────────────────

    #[tokio::test]
    async fn test_health_endpoint() {
        let app = build_router(make_state());
        let req = Request::builder()
            .uri("/health")
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_register_and_directory() {
        let state = make_state();
        let app = build_router(state);
        let card = make_card("test-agent");
        let resp = do_register(app.clone(), &card, None).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let req = Request::builder()
            .uri("/a2a/directory")
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(json["count"], 1);
    }

    #[tokio::test]
    async fn test_lookup_not_found() {
        let app = build_router(make_state());
        let req = Request::builder()
            .uri("/a2a/lookup?name=nonexistent")
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_unregister() {
        let state = make_state();
        let card = make_card("agent-x");
        let agent_id = card.agent_id.clone();
        state
            .directory
            .write()
            .unwrap()
            .entry("public".to_string())
            .or_default()
            .insert(agent_id.clone(), card);

        let app = build_router(state);
        let req = Request::builder()
            .method(Method::DELETE)
            .uri(format!("/a2a/unregister?agent_id={}", agent_id))
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }

    // ── Multi-tenant tests (new) ──────────────────────────────────────────────

    #[tokio::test]
    async fn test_public_tenant_no_api_key() {
        let state = make_state();
        let app = build_router(state);
        let card = make_card("public-agent");
        let resp = do_register(app.clone(), &card, None).await;
        assert_eq!(resp.status(), StatusCode::OK);

        let req = Request::builder()
            .uri("/a2a/directory")
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(json["count"], 1);
    }

    #[tokio::test]
    async fn test_tenant_isolation() {
        let state = make_state();
        state.auth.insert("key-a", "tenant-a", "individual", 10_000);
        state.auth.insert("key-b", "tenant-b", "individual", 10_000);
        let app = build_router(state);

        // tenant-a registers one agent
        let card_a = make_card("agent-for-a");
        let resp = do_register(app.clone(), &card_a, Some("key-a")).await;
        assert_eq!(resp.status(), StatusCode::OK);

        // tenant-b sees zero agents
        let req = Request::builder()
            .uri("/a2a/directory")
            .header("X-Api-Key", "key-b")
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(json["count"], 0, "tenant-b must not see tenant-a's agents");
    }

    #[tokio::test]
    async fn test_invalid_api_key_401() {
        let app = build_router(make_state());
        let card = make_card("any");
        let resp = do_register(app, &card, Some("bad-key")).await;
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_rate_limit_exceeded_429() {
        let state = make_state();
        // Set daily_limit = 1 for this tenant
        state.auth.insert("limited-key", "tenant-limited", "individual", 1);
        let app = build_router(state);

        let card = make_card("agent-x");
        // First request: ok
        let resp = do_register(app.clone(), &card, Some("limited-key")).await;
        assert_eq!(resp.status(), StatusCode::OK);

        // Second request: rate limited
        let card2 = make_card("agent-y");
        let resp2 = do_register(app, &card2, Some("limited-key")).await;
        assert_eq!(resp2.status(), StatusCode::TOO_MANY_REQUESTS);
    }

    #[tokio::test]
    async fn test_cross_tenant_cannot_unregister() {
        let state = make_state();
        state.auth.insert("key-owner", "tenant-owner", "individual", 10_000);
        state.auth.insert("key-other", "tenant-other", "individual", 10_000);

        let card = make_card("owned-agent");
        let agent_id = card.agent_id.clone();
        // Pre-populate tenant-owner's namespace
        state
            .directory
            .write()
            .unwrap()
            .entry("tenant-owner".to_string())
            .or_default()
            .insert(agent_id.clone(), card);

        let app = build_router(state);
        // tenant-other tries to unregister tenant-owner's agent → 404 (not in their namespace)
        let req = Request::builder()
            .method(Method::DELETE)
            .uri(format!("/a2a/unregister?agent_id={}", agent_id))
            .header("X-Api-Key", "key-other")
            .body(Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }
}
