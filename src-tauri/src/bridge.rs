// Bridge server: 127.0.0.1 only, random port, per-session token, message allowlist.
// No arbitrary Luau from network. One sync path: structured operations only.
use axum::{extract::State, http::StatusCode, routing::post, Json, Router};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeInfo { pub port: u16, pub token: String }

#[derive(Debug, Deserialize)]
struct BridgeMsg { token: String, kind: String, payload: serde_json::Value }

#[derive(Debug, Serialize)]
struct BridgeResp { ok: bool, message: String }

pub struct BridgeState {
    pub token: String,
    pub queue: Arc<Mutex<Vec<serde_json::Value>>>,
    pub inspection: Arc<Mutex<Option<serde_json::Value>>>,
}

const ALLOWED: &[&str] = &["ping", "push_ops", "pull_ops", "report_inspection", "report_status", "ack"];

async fn handle(State(s): State<Arc<BridgeState>>, Json(m): Json<BridgeMsg>) -> (StatusCode, Json<BridgeResp>) {
    if m.token != s.token { return (StatusCode::UNAUTHORIZED, Json(BridgeResp { ok: false, message: "Invalid token".into() })); }
    if !ALLOWED.contains(&m.kind.as_str()) { return (StatusCode::BAD_REQUEST, Json(BridgeResp { ok: false, message: format!("Message kind '{}' not allowlisted", m.kind) })); }
    match m.kind.as_str() {
        "ping" => (StatusCode::OK, Json(BridgeResp { ok: true, message: "pong".into() })),
        "push_ops" => {
            let mut q = s.queue.lock().unwrap();
            if let Some(ops) = m.payload.get("operations").and_then(|o| o.as_array()) {
                for op in ops { q.push(op.clone()); }
            }
            (StatusCode::OK, Json(BridgeResp { ok: true, message: format!("queued {}", q.len()) }))
        }
        "pull_ops" => {
            let mut q = s.queue.lock().unwrap();
            let taken: Vec<_> = q.drain(..).collect();
            (StatusCode::OK, Json(BridgeResp { ok: true, message: serde_json::to_string(&taken).unwrap_or_default() }))
        }
        "report_inspection" => {
            *s.inspection.lock().unwrap() = Some(m.payload.clone());
            (StatusCode::OK, Json(BridgeResp { ok: true, message: "inspection stored".into() }))
        }
        "report_status" | "ack" => (StatusCode::OK, Json(BridgeResp { ok: true, message: "ok".into() })),
        _ => (StatusCode::BAD_REQUEST, Json(BridgeResp { ok: false, message: "unknown".into() })),
    }
}

pub async fn start_bridge(token: String) -> Result<(BridgeInfo, Arc<BridgeState>), String> {
    let state = Arc::new(BridgeState { token: token.clone(), queue: Arc::new(Mutex::new(vec![])), inspection: Arc::new(Mutex::new(None)) });
    let app = Router::new().route("/bridge", post(handle)).with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    tokio::spawn(async move { let _ = axum::serve(listener, app).await; });
    Ok((BridgeInfo { port, token }, state))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allowlist_blocks_arbitrary() { assert!(!ALLOWED.contains(&"execute_luau")); assert!(ALLOWED.contains(&"push_ops")); }
}
