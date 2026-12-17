use crate::agents::*;
use crate::db::Db;
use crate::gonka::*;
use crate::models::*;
use crate::orchestrator::*;
use crate::router::*;
use std::sync::{Arc, Mutex};
use tauri::State;

#[derive(Clone)]
pub struct BridgeSession {
    pub info: crate::bridge::BridgeInfo,
    pub queue: Arc<Mutex<Vec<serde_json::Value>>>,
}

pub struct AppState {
    pub gateway: Arc<tokio::sync::Mutex<GonkaGateway>>,
    pub router: Arc<Mutex<AutoModelRouter>>,
    pub db: Arc<Db>,
    pub bridge: Arc<Mutex<Option<BridgeSession>>>,
    pub pending_ops: Arc<Mutex<Vec<crate::ops::Operation>>>,
}

fn now() -> String { chrono::Utc::now().to_rfc3339() }

#[tauri::command]
pub async fn set_api_key(key: String, state: State<'_, AppState>) -> Result<(), String> {
    crate::secrets::save_key(&key)?;
    state.gateway.lock().await.set_key(Some(key));
    state.db.set_setting("has_key", "1")?;
    state.db.log_history("settings", "API key saved", "Key stored in Credential Manager")?;
    Ok(())
}

#[tauri::command]
pub async fn clear_api_key(state: State<'_, AppState>) -> Result<(), String> {
    crate::secrets::delete_key()?;
    state.gateway.lock().await.set_key(None);
    state.db.set_setting("has_key", "0")?;
    Ok(())
}

#[tauri::command]
pub async fn has_api_key(state: State<'_, AppState>) -> Result<bool, String> {
    Ok(crate::secrets::has_key())
}

#[tauri::command]
pub async fn test_connection(state: State<'_, AppState>) -> Result<TestResult, String> {
    let gw = state.gateway.lock().await;
    Ok(gw.test_connection().await)
}

#[tauri::command]
pub async fn fetch_models(state: State<'_, AppState>) -> Result<CatalogResult, String> {
    let gw = state.gateway.lock().await;
    let models = gw.fetch_models().await.map_err(|e| e.to_string())?;
    drop(gw);
    state.router.lock().unwrap().catalog = models.clone();
    state.db.log_history("catalog", &format!("Fetched {} models", models.len()), &now())?;
    Ok(CatalogResult { models, fetched_at: now(), source: BASE_URL.to_string() })
}

#[tauri::command]
pub async fn get_catalog(state: State<'_, AppState>) -> Result<Vec<ModelInfo>, String> {
    Ok(state.router.lock().unwrap().catalog.clone())
}

#[tauri::command]
pub async fn route_model(task_kind: String, state: State<'_, AppState>) -> Result<Option<String>, String> {
    Ok(state.router.lock().unwrap().route(TaskKind::from_str(&task_kind)))
}

#[tauri::command]
pub async fn set_preferred_model(task_kind: String, model: String, state: State<'_, AppState>) -> Result<(), String> {
    state.router.lock().unwrap().set_preferred(&task_kind, model);
    Ok(())
}

#[tauri::command]
pub async fn list_agents() -> Result<Vec<AgentDef>, String> { Ok(all_agents()) }

#[tauri::command]
pub async fn get_usage(state: State<'_, AppState>) -> Result<(u64, u64, f64, i64), String> {
    state.db.usage_totals()
}

#[tauri::command]
pub async fn get_history(limit: i64, state: State<'_, AppState>) -> Result<Vec<(String, String, String, String)>, String> {
    state.db.recent_history(limit)
}

#[tauri::command]
pub async fn get_tasks(state: State<'_, AppState>) -> Result<Vec<(String, String, String, String, String)>, String> {
    state.db.list_tasks()
}

#[tauri::command]
pub async fn get_system_map(state: State<'_, AppState>) -> Result<Option<(String, String, String, String)>, String> {
    state.db.latest_system_map()
}

#[tauri::command]
pub async fn save_system_map(project_name: String, nodes_json: String, edges_json: String, state: State<'_, AppState>) -> Result<(), String> {
    state.db.save_system_map(&project_name, &nodes_json, &edges_json)
}

#[tauri::command]
pub async fn start_bridge(state: State<'_, AppState>) -> Result<crate::bridge::BridgeInfo, String> {
    let token = uuid::Uuid::new_v4().to_string();
    let (info, server_state) = crate::bridge::start_bridge(token).await?;
    *state.bridge.lock().unwrap() = Some(BridgeSession { info: info.clone(), queue: server_state.queue.clone() });
    state.db.log_history("bridge", &format!("Bridge started on port {}", info.port), "127.0.0.1 only")?;
    Ok(info)
}

#[tauri::command]
pub async fn get_bridge_info(state: State<'_, AppState>) -> Result<Option<crate::bridge::BridgeInfo>, String> {
    Ok(state.bridge.lock().unwrap().as_ref().map(|s| s.info.clone()))
}

#[tauri::command]
pub async fn generate_obby_plan(state: State<'_, AppState>) -> Result<Vec<Task>, String> {
    let plan = obby_plan();
    for t in &plan {
        state.db.upsert_task(&t.id, &t.title, &t.agent_id, t.state.as_str(), &t.detail)?;
    }
    state.db.log_history("plan", "Obby plan created", &format!("{} tasks", plan.len()))?;
    Ok(plan)
}

#[tauri::command]
pub async fn generate_obby_ops(state: State<'_, AppState>) -> Result<Vec<crate::ops::Operation>, String> {
    let ops = obby_operations();
    crate::ops::validate_batch(&ops).map_err(|e| e.to_string())?;
    *state.pending_ops.lock().unwrap() = ops.clone();
    state.db.log_history("ops", "Obby operations generated", &format!("{} ops", ops.len()))?;
    Ok(ops)
}

#[tauri::command]
pub async fn get_pending_ops(state: State<'_, AppState>) -> Result<Vec<crate::ops::Operation>, String> {
    Ok(state.pending_ops.lock().unwrap().clone())
}

#[tauri::command]
pub async fn approve_and_queue_ops(state: State<'_, AppState>) -> Result<String, String> {
    let ops = state.pending_ops.lock().unwrap().clone();
    if ops.is_empty() { return Err("No pending operations. Generate first.".into()); }
    let ordered = crate::ops::topo_sort(&ops).map_err(|e| e.to_string())?;
    let batch = uuid::Uuid::new_v4().to_string();
    let bridge = state.bridge.lock().unwrap().clone().ok_or("Start the local bridge before approving operations")?;
    {
        let mut queue = bridge.queue.lock().map_err(|e| e.to_string())?;
        queue.extend(ordered.iter().map(|op| serde_json::to_value(op).unwrap_or(serde_json::Value::Null)));
    }
    for op in &ordered {
        state.db.log_op(&batch, &serde_json::to_string(op).unwrap_or_default(), "queued")?;
    }
    state.db.log_history("ops", "Operations approved & queued", &format!("batch {batch}, {} ops", ordered.len()))?;
    Ok(batch)
}

#[tauri::command]
pub async fn run_agent_task(agent_id: String, task: String, context: String, state: State<'_, AppState>) -> Result<AgentOutput, String> {
    let agent = get_agent(&agent_id).ok_or(format!("Unknown agent {agent_id}"))?;
    let gw = state.gateway.lock().await;
    let router = { state.router.lock().unwrap().clone() };
    let (out, resp) = run_agent(&gw, &router, &agent, &task, &context).await?;
    drop(gw);
    let usage = UsageRecord { id: uuid::Uuid::new_v4().to_string(), ts: now(), model: resp.model.clone(), requested_model: resp.model.clone(), prompt_tokens: resp.prompt_tokens, completion_tokens: resp.completion_tokens, total_tokens: resp.total_tokens, cost_usd: resp.cost_usd, fallback: resp.fallback, task_kind: agent.task_kind.clone() };
    state.db.record_usage(&usage)?;
    let route = RouteRecord { id: uuid::Uuid::new_v4().to_string(), ts: now(), task_kind: agent.task_kind.clone(), requested_model: resp.model.clone(), actual_model: resp.model.clone(), fallback: resp.fallback, reason: out.summary.clone() };
    state.db.record_route(&route)?;
    state.db.log_history("agent", &format!("{} ran", agent.name), &out.summary)?;
    Ok(out)
}

#[tauri::command]
pub async fn chat_with_model(model: String, message: String, state: State<'_, AppState>) -> Result<ChatResponse, String> {
    let gw = state.gateway.lock().await;
    let req = ChatRequest { model: model.clone(), messages: vec![ChatMessage { role: "user".into(), content: message }], temperature: Some(0.3), max_tokens: Some(2048), stream: false, no_fallback: false };
    let resp = gw.chat(&req).await.map_err(|e| e.to_string())?;
    drop(gw);
    let usage = UsageRecord { id: uuid::Uuid::new_v4().to_string(), ts: now(), model: resp.model.clone(), requested_model: model, prompt_tokens: resp.prompt_tokens, completion_tokens: resp.completion_tokens, total_tokens: resp.total_tokens, cost_usd: resp.cost_usd, fallback: resp.fallback, task_kind: "generic".into() };
    state.db.record_usage(&usage)?;
    Ok(resp)
}

#[tauri::command]
pub async fn get_storage_info(state: State<'_, AppState>) -> Result<serde_json::Value, String> {
    let (p, c, cost, n) = state.db.usage_totals()?;
    Ok(serde_json::json!({"prompt_tokens": p, "completion_tokens": c, "cost_usd": cost, "requests": n}))
}
