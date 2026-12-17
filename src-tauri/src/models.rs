use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub id: String,
    pub owned_by: Option<String>,
    pub context_length: Option<u64>,
    pub capabilities: Vec<String>,
    pub price_per_1m_input: Option<f64>,
    pub price_per_1m_output: Option<f64>,
    pub capabilities_known: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage { pub role: String, pub content: String }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub temperature: Option<f64>,
    pub max_tokens: Option<u32>,
    pub stream: bool,
    pub no_fallback: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    pub content: String,
    pub model: String,
    pub fallback: bool,
    pub fallback_model: Option<String>,
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub total_tokens: u64,
    pub cost_usd: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageRecord {
    pub id: String,
    pub ts: String,
    pub model: String,
    pub requested_model: String,
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub total_tokens: u64,
    pub cost_usd: f64,
    pub fallback: bool,
    pub task_kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteRecord {
    pub id: String,
    pub ts: String,
    pub task_kind: String,
    pub requested_model: String,
    pub actual_model: String,
    pub fallback: bool,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestResult { pub ok: bool, pub message: String, pub model: Option<String> }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogResult { pub models: Vec<ModelInfo>, pub fetched_at: String, pub source: String }
