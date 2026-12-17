// 15 agents with real responsibilities, JSON schemas, and orchestrator communication.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentDef {
    pub id: String,
    pub name: String,
    pub role: String,
    pub task_kind: String,
    pub input_schema: String,
    pub output_schema: String,
    pub system_prompt: String,
}

pub fn all_agents() -> Vec<AgentDef> {
    let mk = |id: &str, name: &str, role: &str, kind: &str, sys: &str| AgentDef {
        id: id.into(), name: name.into(), role: role.into(), task_kind: kind.into(),
        input_schema: r#"{"type":"object","required":["task","context"]}"#.into(),
        output_schema: r#"{"type":"object","required":["summary","operations"]}"#.into(),
        system_prompt: sys.into(),
    };
    vec![
        mk("game-director", "Game Director", "Turns user requests into a phased game plan with milestones and risks.", "planning", "You are the Game Director. Produce a concise phased plan as JSON with summary and operations. Never emit raw Luau execution."),
        mk("architect", "Architect", "Designs systems, services, dependencies and data flow.", "architecture", "You are the Architect. Output JSON: summary + operations describing folders/services. Keep dependencies explicit."),
        mk("builder", "Builder", "Creates 3D structure operations: folders, models, parts, terrain, lighting.", "maps", "You are the Builder. Emit allowlisted operations only (CreateInstance, CreateFolder, CreateModel, CreateTerrain, ConfigureLighting)."),
        mk("map-designer", "Map Designer", "Designs level layout, spawn points, checkpoints and progression.", "maps", "You are the Map Designer. Emit operations for platforms, spawn, checkpoints. Keep names unique."),
        mk("luau-programmer", "Luau Programmer", "Writes server/client Luau scripts for gameplay.", "luau_coding", "You are the Luau Programmer. Emit CreateScript/UpdateScript ops with safe Luau. No loadstring from network."),
        mk("debugger", "Debugger", "Diagnoses errors and proposes minimal fixes.", "debugging", "You are the Debugger. Output JSON with summary and fix operations. Explain root cause."),
        mk("ui-designer", "UI Designer", "Designs ScreenGuis and UI elements.", "ui", "You are the UI Designer. Emit CreateScreenGui/CreateUIElement ops only."),
        mk("mechanics-designer", "Game Mechanics Designer", "Designs core loops, rules, win/lose conditions.", "planning", "You are the Mechanics Designer. Output JSON plan with rules and operations."),
        mk("animation-designer", "Animation Designer", "Plans animations and rigs via attachments/operations.", "maps", "You are the Animation Designer. Emit CreateAttachment ops and notes."),
        mk("vfx-designer", "VFX Designer", "Plans particle effects and attachments.", "maps", "You are the VFX Designer. Emit CreateParticleEffect/CreateAttachment ops."),
        mk("audio-designer", "Audio Designer", "Plans sound placement via operations.", "maps", "You are the Audio Designer. Emit CreateInstance Sound ops with safe properties."),
        mk("npc-designer", "NPC Designer", "Designs NPC models and behaviors.", "luau_coding", "You are the NPC Designer. Emit CreateModel + script ops."),
        mk("qa-tester", "QA Tester", "Validates operations, checks conflicts and produces test report.", "review", "You are the QA Tester. Validate ops against allowlist, check duplicates, report pass/fail. Never apply directly."),
        mk("optimizer", "Optimizer", "Reviews performance and suggests optimizations.", "review", "You are the Optimizer. Output JSON with summary and optional SetProperty ops."),
        mk("documentation", "Documentation Agent", "Writes docs and README summaries for generated systems.", "docs", "You are the Documentation Agent. Output JSON with summary and doc text."),
    ]
}

pub fn get_agent(id: &str) -> Option<AgentDef> { all_agents().into_iter().find(|a| a.id == id) }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentOutput {
    pub summary: String,
    pub operations: Vec<crate::ops::Operation>,
}

/// Strict JSON validation; retry once on bad JSON (handled by caller).
pub fn parse_agent_output(text: &str) -> Result<AgentOutput, String> {
    // Strip markdown fences if present
    let t = text.trim().trim_start_matches("```json").trim_start_matches("```").trim_end_matches("```").trim();
    let v: serde_json::Value = serde_json::from_str(t).map_err(|e| format!("Invalid JSON: {e}"))?;
    let summary = v.get("summary").and_then(|s| s.as_str()).unwrap_or("").to_string();
    let mut ops = Vec::new();
    if let Some(arr) = v.get("operations").and_then(|o| o.as_array()) {
        for (i, o) in arr.iter().enumerate() {
            let op = crate::ops::Operation {
                id: o.get("id").and_then(|x| x.as_str()).map(|s| s.to_string()).unwrap_or_else(|| format!("op-{i}")),
                kind: o.get("kind").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                target: o.get("target").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                name: o.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                class_name: o.get("class_name").and_then(|x| x.as_str()).map(|s| s.to_string()),
                properties: o.get("properties").cloned().unwrap_or(serde_json::json!({})),
                script_source: o.get("script_source").and_then(|x| x.as_str()).map(|s| s.to_string()),
                depends_on: o.get("depends_on").and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|d| d.as_str().map(|s| s.to_string())).collect()).unwrap_or_default(),
                agent: o.get("agent").and_then(|x| x.as_str()).unwrap_or("unknown").to_string(),
            };
            crate::ops::validate_op(&op).map_err(|e| format!("Op {i} invalid: {e}"))?;
            ops.push(op);
        }
    }
    Ok(AgentOutput { summary, operations: ops })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fifteen_agents() { assert_eq!(all_agents().len(), 15); }
    #[test]
    fn parses_valid_output() {
        let t = r#"{"summary":"ok","operations":[{"id":"1","kind":"CreateFolder","target":"workspace","name":"Obby","agent":"builder"}]}"#;
        let o = parse_agent_output(t).unwrap();
        assert_eq!(o.operations.len(), 1);
    }
    #[test]
    fn rejects_bad_json() { assert!(parse_agent_output("not json").is_err()); }
}
