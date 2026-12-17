// AgentOrchestrator: plan, dependency graph, assignment, safe parallel, retries, cancellation, verification.
use crate::agents::*;
use crate::gonka::*;
use crate::models::*;
use crate::router::*;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TaskState { Waiting, Planning, Working, AwaitingApproval, Validating, Completed, Failed, Cancelled }

impl TaskState {
    pub fn as_str(&self) -> &'static str {
        match self { TaskState::Waiting => "Waiting", TaskState::Planning => "Planning", TaskState::Working => "Working", TaskState::AwaitingApproval => "Awaiting approval", TaskState::Validating => "Validating", TaskState::Completed => "Completed", TaskState::Failed => "Failed", TaskState::Cancelled => "Cancelled" }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub agent_id: String,
    pub state: TaskState,
    pub depends_on: Vec<String>,
    pub detail: String,
}

pub struct Orchestrator {
    pub tasks: HashMap<String, Task>,
    cancelled: HashSet<String>,
}

impl Orchestrator {
    pub fn new() -> Self { Self { tasks: HashMap::new(), cancelled: HashSet::new() } }
    fn cancel_set() -> HashSet<String> { HashSet::new() }

    pub fn add_task(&mut self, t: Task) { self.tasks.insert(t.id.clone(), t); }
    pub fn cancel(&mut self, id: &str) { self.cancelled.insert(id.to_string()); if let Some(t) = self.tasks.get_mut(id) { t.state = TaskState::Cancelled; } }
    pub fn is_cancelled(&self, id: &str) -> bool { self.cancelled.contains(id) }

    /// Ready tasks: dependencies completed, not cancelled.
    pub fn ready(&self) -> Vec<String> {
        self.tasks.values().filter(|t| {
            (t.state == TaskState::Waiting || t.state == TaskState::Planning)
                && t.depends_on.iter().all(|d| self.tasks.get(d).map(|x| x.state == TaskState::Completed).unwrap_or(false))
                && !self.cancelled.contains(&t.id)
        }).map(|t| t.id.clone()).collect()
    }

    /// Conflict detection: two ready tasks writing same target/name.
    pub fn conflicts(&self, ops_by_task: &HashMap<String, Vec<crate::ops::Operation>>) -> Vec<String> {
        let mut seen: HashMap<String, String> = HashMap::new();
        let mut out = Vec::new();
        for (task, ops) in ops_by_task {
            for op in ops {
                let key = format!("{}/{}", op.target, op.name);
                if let Some(other) = seen.get(&key) {
                    if other != task { out.push(format!("Conflict: {key} written by {other} and {task}")); }
                } else { seen.insert(key, task.clone()); }
            }
        }
        out
    }

    pub fn set_state(&mut self, id: &str, s: TaskState, detail: &str) {
        if let Some(t) = self.tasks.get_mut(id) { t.state = s; t.detail = detail.to_string(); }
    }
}

/// Obby plan: deterministic task graph (works even before AI responds).
pub fn obby_plan() -> Vec<Task> {
    let mk = |id: &str, title: &str, agent: &str, deps: Vec<&str>| Task {
        id: id.into(), title: title.into(), agent_id: agent.into(), state: TaskState::Waiting,
        depends_on: deps.into_iter().map(|s| s.to_string()).collect(), detail: String::new(),
    };
    vec![
        mk("t-plan", "Plan obby structure", "game-director", vec![]),
        mk("t-arch", "Design services & folders", "architect", vec!["t-plan"]),
        mk("t-map", "Generate map platforms", "map-designer", vec!["t-arch"]),
        mk("t-build", "Build spawn & baseplate", "builder", vec!["t-arch"]),
        mk("t-script", "Write checkpoint scripts", "luau-programmer", vec!["t-map", "t-build"]),
        mk("t-qa", "Validate operations", "qa-tester", vec!["t-script"]),
    ]
}

/// Deterministic obby operations (used as fallback + tests; AI output is validated the same way).
pub fn obby_operations() -> Vec<crate::ops::Operation> {
    let mk = |id: &str, kind: &str, target: &str, name: &str, class: Option<&str>, props: serde_json::Value, src: Option<&str>, deps: Vec<&str>, agent: &str| crate::ops::Operation {
        id: id.into(), kind: kind.into(), target: target.into(), name: name.into(),
        class_name: class.map(|s| s.to_string()), properties: props, script_source: src.map(|s| s.to_string()),
        depends_on: deps.into_iter().map(|s| s.to_string()).collect(), agent: agent.into(),
    };
    let checkpoint_src = "-- CheckpointServer: saves stage, teleports to checkpoint\nlocal Players = game:GetService(\"Players\")\nlocal checkpoints = workspace:WaitForChild(\"Checkpoints\")\nPlayers.PlayerAdded:Connect(function(player)\n\tplayer.CharacterAdded:Connect(function(char)\n\t\tlocal stage = Instance.new(\"IntValue\")\n\t\tstage.Name = \"Stage\"\n\t\tstage.Value = 1\n\t\tstage.Parent = player\n\t\tlocal spawn = checkpoints:FindFirstChild(\"Checkpoint1\")\n\t\tif spawn and char:FindFirstChild(\"HumanoidRootPart\") then\n\t\t\tchar.HumanoidRootPart.CFrame = spawn.CFrame + Vector3.new(0, 3, 0)\n\t\tend\n\tend)\nend)\nfor _, cp in ipairs(checkpoints:GetChildren()) do\n\tif cp:IsA(\"BasePart\") then\n\t\tcp.Touched:Connect(function(hit)\n\t\t\tlocal char = hit.Parent\n\t\t\tlocal player = Players:GetPlayerFromCharacter(char)\n\t\t\tif player and player:FindFirstChild(\"Stage\") then\n\t\t\t\tlocal n = tonumber(string.match(cp.Name, \"Checkpoint(%d+)\"))\n\t\t\t\tif n then player.Stage.Value = n end\n\t\t\tend\n\t\tend)\n\tend\nend\n";
    vec![
        mk("op-folder", "CreateFolder", "workspace", "Obby", None, serde_json::json!({}), None, vec![], "builder"),
        mk("op-base", "CreateInstance", "workspace/Obby", "Baseplate", Some("Part"), serde_json::json!({"Size":[64,1,64],"Position":[0,0,0],"Anchored":true,"Color":[0.4,0.7,0.4]}), None, vec!["op-folder"], "builder"),
        mk("op-spawn", "CreateInstance", "workspace/Obby", "SpawnLocation", Some("SpawnLocation"), serde_json::json!({"Position":[0,2,0],"Anchored":true}), None, vec!["op-folder"], "builder"),
        mk("op-cps", "CreateFolder", "workspace/Obby", "Checkpoints", None, serde_json::json!({}), None, vec!["op-folder"], "map-designer"),
        mk("op-cp1", "CreateInstance", "workspace/Obby/Checkpoints", "Checkpoint1", Some("Part"), serde_json::json!({"Size":[6,1,6],"Position":[0,1,10],"Anchored":true,"Color":[0.2,0.8,0.2]}), None, vec!["op-cps"], "map-designer"),
        mk("op-cp2", "CreateInstance", "workspace/Obby/Checkpoints", "Checkpoint2", Some("Part"), serde_json::json!({"Size":[6,1,6],"Position":[0,1,30],"Anchored":true,"Color":[0.2,0.8,0.2]}), None, vec!["op-cps"], "map-designer"),
        mk("op-cp3", "CreateInstance", "workspace/Obby/Checkpoints", "Checkpoint3", Some("Part"), serde_json::json!({"Size":[6,1,6],"Position":[0,1,50],"Anchored":true,"Color":[0.2,0.8,0.2]}), None, vec!["op-cps"], "map-designer"),
        mk("op-p1", "CreateInstance", "workspace/Obby", "Platform1", Some("Part"), serde_json::json!({"Size":[8,1,8],"Position":[0,3,18],"Anchored":true}), None, vec!["op-folder"], "map-designer"),
        mk("op-p2", "CreateInstance", "workspace/Obby", "Platform2", Some("Part"), serde_json::json!({"Size":[8,1,8],"Position":[4,5,38],"Anchored":true}), None, vec!["op-folder"], "map-designer"),
        mk("op-script", "CreateScript", "ServerScriptService", "CheckpointServer", Some("Script"), serde_json::json!({}), Some(checkpoint_src), vec!["op-cps"], "luau-programmer"),
    ]
}

pub async fn run_agent(
    gateway: &GonkaGateway,
    router: &AutoModelRouter,
    agent: &AgentDef,
    user_task: &str,
    context: &str,
) -> Result<(AgentOutput, ChatResponse), String> {
    let kind = TaskKind::from_str(&agent.task_kind);
    let model = router.route(kind).ok_or("No model available in catalog. Fetch models first.")?;
    let system = format!("{}\n\nRespond with ONLY JSON: {{\"summary\": string, \"operations\": [{{id,kind,target,name,class_name,properties,script_source,depends_on,agent}}]}}. Operations must use the allowlist.", agent.system_prompt);
    let user = format!("Task: {user_task}\n\nProject context (relevant only):\n{context}\n\nAgent: {}", agent.id);
    let req = ChatRequest { model: model.clone(), messages: vec![ChatMessage { role: "system".into(), content: system }, ChatMessage { role: "user".into(), content: user }], temperature: Some(0.3), max_tokens: Some(4096), stream: false, no_fallback: false };
    let resp = gateway.chat(&req).await.map_err(|e| e.to_string())?;
    // Validate strictly; retry once on bad JSON
    match parse_agent_output(&resp.content) {
        Ok(o) => Ok((o, resp)),
        Err(_) => {
            let req2 = ChatRequest { model: model.clone(), messages: vec![ChatMessage { role: "system".into(), content: "Return ONLY valid JSON, no markdown.".into() }, ChatMessage { role: "user".into(), content: resp.content.clone() }], temperature: Some(0.1), max_tokens: Some(4096), stream: false, no_fallback: false };
            let resp2 = gateway.chat(&req2).await.map_err(|e| e.to_string())?;
            let o = parse_agent_output(&resp2.content).map_err(|e| format!("Agent output invalid after retry: {e}"))?;
            Ok((o, resp2))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn obby_ops_valid() {
        let ops = obby_operations();
        assert!(crate::ops::validate_batch(&ops).is_ok());
        assert!(crate::ops::topo_sort(&ops).is_ok());
    }
    #[test]
    fn ready_tasks_respect_deps() {
        let mut o = Orchestrator::new();
        for t in obby_plan() { o.add_task(t); }
        let r = o.ready();
        assert_eq!(r, vec!["t-plan".to_string()]);
    }
}
