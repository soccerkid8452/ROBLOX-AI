import { useEffect, useState } from "react";
import { api } from "../api";
export default function AgentManager() {
  const [agents, setAgents] = useState<any[]>([]);
  const [agentId, setAgentId] = useState("");
  const [task, setTask] = useState("Create a simple obby with checkpoints");
  const [ctx, setCtx] = useState("Workspace has Baseplate. No existing Obby folder.");
  const [out, setOut] = useState("");
  const [err, setErr] = useState("");
  useEffect(() => { api.agents().then(setAgents).catch(() => {}); }, []);
  const run = async () => { setErr(""); try { const r = await api.runAgent(agentId, task, ctx); setOut(JSON.stringify(r, null, 2)); } catch (e: any) { setErr(String(e)); } };
  return (
    <div><h2>Agent Manager — 15 agents</h2>{err && <div className="card"><span className="bad">{err}</span></div>}
      <div className="grid">{agents.map((a) => <div className="card" key={a.id}><div style={{ fontWeight: 700 }}>{a.name}</div><div className="muted">{a.role}</div><div className="muted">routes: {a.task_kind}</div><button className="secondary" onClick={() => setAgentId(a.id)}>Select</button></div>)}</div>
      <div className="card"><h3>Run agent</h3><div className="row"><select value={agentId} onChange={(e) => setAgentId(e.target.value)}><option value="">Select agent</option>{agents.map((a) => <option key={a.id} value={a.id}>{a.name}</option>)}</select></div>
        <textarea rows={2} value={task} onChange={(e) => setTask(e.target.value)} /><textarea rows={2} value={ctx} onChange={(e) => setCtx(e.target.value)} />
        <button disabled={!agentId} onClick={run}>Run agent (real AI call)</button>{out && <pre>{out}</pre>}</div>
    </div>
  );
}
