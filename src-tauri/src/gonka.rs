// GonkaGateway — the ONLY AI provider service. All AI calls go through here.
use crate::models::*;
use reqwest::Client;
use std::time::Duration;

pub const BASE_URL: &str = "https://api.gonkarouter.io/v1";
pub const PRICE_PER_1M: f64 = 0.0040; // $0.0040 per 1M tokens after free tier (input+output)

#[derive(Debug, thiserror::Error)]
pub enum GatewayError {
    #[error("Missing GonkaRouter API key. Add it in Settings.")]
    MissingKey,
    #[error("Authentication failed (401). Check your GonkaRouter API key.")]
    Unauthorized,
    #[error("Insufficient balance. Top up at https://gonkarouter.io/dashboard")]
    InsufficientBalance,
    #[error("Rate limited (429). Retrying with backoff...")]
    RateLimited,
    #[error("Gateway unavailable (503). Retrying with backoff...")]
    Unavailable,
    #[error("Request timed out (idle cap 90s / stream cap 10min).")]
    Timeout,
    #[error("Gateway error: {0}")]
    Other(String),
}

pub struct GonkaGateway {
    client: Client,
    api_key: Option<String>,
}

impl GonkaGateway {
    pub fn new(api_key: Option<String>) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(600))
            .build()
            .expect("reqwest client");
        Self { client, api_key }
    }

    pub fn set_key(&mut self, key: Option<String>) { self.api_key = key; }

    fn key(&self) -> Result<String, GatewayError> {
        self.api_key.clone().filter(|k| !k.trim().is_empty()).ok_or(GatewayError::MissingKey)
    }

    pub async fn fetch_models(&self) -> Result<Vec<ModelInfo>, GatewayError> {
        let key = self.key()?;
        let resp = self.client.get(format!("{BASE_URL}/models"))
            .header("Authorization", format!("Bearer {key}"))
            .header("x-api-key", &key)
            .send().await.map_err(|e| GatewayError::Other(e.to_string()))?;
        let status = resp.status();
        if status.as_u16() == 401 { return Err(GatewayError::Unauthorized); }
        if status.as_u16() == 429 { return Err(GatewayError::RateLimited); }
        if status.as_u16() == 503 { return Err(GatewayError::Unavailable); }
        if !status.is_success() { return Err(GatewayError::Other(format!("models HTTP {status}"))); }
        let v: serde_json::Value = resp.json().await.map_err(|e| GatewayError::Other(e.to_string()))?;
        Ok(parse_models(&v))
    }

    pub async fn chat(&self, req: &ChatRequest) -> Result<ChatResponse, GatewayError> {
        let key = self.key()?;
        let mut last_err: Option<GatewayError> = None;
        for attempt in 0..3 {
            match self.chat_once(req, &key).await {
                Ok(r) => return Ok(r),
                Err(GatewayError::RateLimited) | Err(GatewayError::Unavailable) => {
                    last_err = Some(if attempt == 0 { GatewayError::RateLimited } else { GatewayError::Unavailable });
                    tokio::time::sleep(Duration::from_millis(500 * (attempt as u64 + 1))).await;
                }
                Err(e) => return Err(e),
            }
        }
        Err(last_err.unwrap_or(GatewayError::Unavailable))
    }

    async fn chat_once(&self, req: &ChatRequest, key: &str) -> Result<ChatResponse, GatewayError> {
        let body = serde_json::json!({
            "model": req.model,
            "messages": req.messages,
            "temperature": req.temperature.unwrap_or(0.3),
            "max_tokens": req.max_tokens.unwrap_or(2048),
            "stream": false,
        });
        let resp = self.client.post(format!("{BASE_URL}/chat/completions"))
            .header("Authorization", format!("Bearer {key}"))
            .header("x-api-key", key)
            .header("Content-Type", "application/json")
            .header("X-Gonka-No-Fallback", if req.no_fallback { "true" } else { "false" })
            .json(&body)
            .send().await.map_err(|e| if e.is_timeout() { GatewayError::Timeout } else { GatewayError::Other(e.to_string()) })?;
        let status = resp.status();
        let fallback_hdr = resp.headers().get("X-Gonka-Fallback").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
        let fallback_model = resp.headers().get("X-Gonka-Fallback-Model").and_then(|v| v.to_str().ok()).map(|s| s.to_string());
        if status.as_u16() == 401 { return Err(GatewayError::Unauthorized); }
        if status.as_u16() == 402 { return Err(GatewayError::InsufficientBalance); }
        if status.as_u16() == 429 { return Err(GatewayError::RateLimited); }
        if status.as_u16() == 503 { return Err(GatewayError::Unavailable); }
        if !status.is_success() {
            let t = resp.text().await.unwrap_or_default();
            if t.to_lowercase().contains("insufficient") || t.to_lowercase().contains("balance") {
                return Err(GatewayError::InsufficientBalance);
            }
            return Err(GatewayError::Other(format!("chat HTTP {status}: {}", &t[..t.len().min(300)])));
        }
        let v: serde_json::Value = resp.json().await.map_err(|e| GatewayError::Other(e.to_string()))?;
        let content = v.get("choices").and_then(|c| c.get(0)).and_then(|c| c.get("message")).and_then(|m| m.get("content")).and_then(|c| c.as_str()).unwrap_or("").to_string();
        let model = v.get("model").and_then(|m| m.as_str()).unwrap_or(&req.model).to_string();
        let usage = v.get("usage").cloned().unwrap_or(serde_json::json!({}));
        let prompt_tokens = usage.get("prompt_tokens").and_then(|n| n.as_u64()).unwrap_or(0);
        let completion_tokens = usage.get("completion_tokens").and_then(|n| n.as_u64()).unwrap_or(0);
        let total = usage.get("total_tokens").and_then(|n| n.as_u64()).unwrap_or(prompt_tokens + completion_tokens);
        let cost = (total as f64) * PRICE_PER_1M / 1_000_000.0;
        let fallback = fallback_hdr.eq_ignore_ascii_case("true") || fallback_hdr.eq_ignore_ascii_case("1") || model != req.model;
        Ok(ChatResponse { content, model, fallback, fallback_model, prompt_tokens, completion_tokens, total_tokens: total, cost_usd: cost })
    }

    pub async fn test_connection(&self) -> TestResult {
        match self.fetch_models().await {
            Ok(models) => TestResult { ok: true, message: format!("Connected. {} models available.", models.len()), model: models.first().map(|m| m.id.clone()) },
            Err(e) => TestResult { ok: false, message: e.to_string(), model: None },
        }
    }
}

pub fn parse_models(v: &serde_json::Value) -> Vec<ModelInfo> {
    let mut out = Vec::new();
    if let Some(data) = v.get("data").and_then(|d| d.as_array()) {
        for m in data {
            let id = m.get("id").and_then(|i| i.as_str()).unwrap_or("unknown").to_string();
            let owned_by = m.get("owned_by").and_then(|o| o.as_str()).map(|s| s.to_string());
            let ctx = m.get("context_length").and_then(|c| c.as_u64());
            // Never hardcode capabilities: only trust explicit fields, else unknown.
            let mut caps = Vec::new();
            if let Some(arr) = m.get("capabilities").and_then(|c| c.as_array()) {
                for c in arr { if let Some(s) = c.as_str() { caps.push(s.to_string()); } }
            }
            if let Some(arr) = m.get("supported_parameters").and_then(|c| c.as_array()) {
                for c in arr { if let Some(s) = c.as_str() { caps.push(s.to_string()); } }
            }
            let known = !caps.is_empty();
            out.push(ModelInfo { id, owned_by, context_length: ctx, capabilities: caps, price_per_1m_input: Some(PRICE_PER_1M), price_per_1m_output: Some(PRICE_PER_1M), capabilities_known: known });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_models() {
        let v = serde_json::json!({"data":[{"id":"MiniMaxAI/MiniMax-M2.7","owned_by":"minimax"}]});
        let ms = parse_models(&v);
        assert_eq!(ms.len(), 1);
        assert_eq!(ms[0].id, "MiniMaxAI/MiniMax-M2.7");
        assert!(!ms[0].capabilities_known); // unknown stays unknown
    }
    #[test]
    fn price_constant() { assert!((PRICE_PER_1M - 0.0040).abs() < 1e-9); }
}
