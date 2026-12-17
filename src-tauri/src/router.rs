// AutoModelRouter: capability registry + task routing with fallback history.
use crate::models::*;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TaskKind { Planning, LuauCoding, Debugging, Architecture, Ui, Maps, Review, Docs, Coordination, Generic }

impl TaskKind {
    pub fn as_str(&self) -> &'static str {
        match self { TaskKind::Planning => "planning", TaskKind::LuauCoding => "luau_coding", TaskKind::Debugging => "debugging", TaskKind::Architecture => "architecture", TaskKind::Ui => "ui", TaskKind::Maps => "maps", TaskKind::Review => "review", TaskKind::Docs => "docs", TaskKind::Coordination => "coordination", TaskKind::Generic => "generic" }
    }
    pub fn from_str(s: &str) -> Self {
        match s { "planning" => TaskKind::Planning, "luau_coding" => TaskKind::LuauCoding, "debugging" => TaskKind::Debugging, "architecture" => TaskKind::Architecture, "ui" => TaskKind::Ui, "maps" => TaskKind::Maps, "review" => TaskKind::Review, "docs" => TaskKind::Docs, "coordination" => TaskKind::Coordination, _ => TaskKind::Generic }
    }
}

#[derive(Debug, Clone)]
pub struct AutoModelRouter {
    pub catalog: Vec<ModelInfo>,
    pub preferred: HashMap<String, String>, // task_kind -> model id
}

impl AutoModelRouter {
    pub fn new(catalog: Vec<ModelInfo>) -> Self { Self { catalog, preferred: HashMap::new() } }

    pub fn set_preferred(&mut self, kind: &str, model: String) { self.preferred.insert(kind.to_string(), model); }

    /// Pick a model for a task. Never invents capabilities: if catalog is empty, returns None.
    pub fn route(&self, kind: TaskKind) -> Option<String> {
        if let Some(m) = self.preferred.get(kind.as_str()) {
            if self.catalog.iter().any(|c| c.id == *m) { return Some(m.clone()); }
        }
        // Heuristic scoring on known capabilities only; unknown models score neutral.
        let want: &[&str] = match kind {
            TaskKind::LuauCoding | TaskKind::Debugging => &["code", "coding", "tool_calling", "tools"],
            TaskKind::Planning | TaskKind::Architecture | TaskKind::Coordination => &["reasoning", "planning", "long_context"],
            TaskKind::Ui | TaskKind::Docs => &["writing", "ui"],
            TaskKind::Maps | TaskKind::Review | TaskKind::Generic => &[],
        };
        let mut best: Option<(i32, String)> = None;
        for m in &self.catalog {
            let mut score = 0;
            for w in want {
                if m.capabilities.iter().any(|c| c.to_lowercase().contains(w)) { score += 2; }
            }
            if m.context_length.unwrap_or(0) >= 100_000 { score += 1; }
            if best.as_ref().map(|(s, _)| score > *s).unwrap_or(true) { best = Some((score, m.id.clone())); }
        }
        best.map(|(_, id)| id)
    }

    pub fn capability_registry(&self) -> Vec<(String, bool, Vec<String>)> {
        self.catalog.iter().map(|m| (m.id.clone(), m.capabilities_known, m.capabilities.clone())).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cat() -> Vec<ModelInfo> {
        vec![
            ModelInfo { id: "a".into(), owned_by: None, context_length: Some(200000), capabilities: vec!["code".into()], price_per_1m_input: None, price_per_1m_output: None, capabilities_known: true },
            ModelInfo { id: "b".into(), owned_by: None, context_length: Some(8000), capabilities: vec![], price_per_1m_input: None, price_per_1m_output: None, capabilities_known: false },
        ]
    }
    #[test]
    fn routes_coding_to_code_model() { let r = AutoModelRouter::new(cat()); assert_eq!(r.route(TaskKind::LuauCoding).as_deref(), Some("a")); }
    #[test]
    fn empty_catalog_routes_none() { let r = AutoModelRouter::new(vec![]); assert!(r.route(TaskKind::Generic).is_none()); }
}
