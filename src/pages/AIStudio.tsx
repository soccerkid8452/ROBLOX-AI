import { useEffect, useState } from "react";
import { api } from "../api";
export default function AIStudio() {
  const [plan, setPlan] = useState<any[]>([]);
  const [ops, setOps] = useState<any[]>([]);
  const [msg, setMsg] = useState("");
  const [chatMsg, setChatMsg] = useState("");
  const [err, setErr] = useState("");
  const [catalog, setCatalog] = useState<any[]>([]);
  const [model, setModel] = useState("");
  const [chatOut, setChatOut] = useState("");
  const [tasks, setTasks] = useState<any[]>([]);
  const run = async (fn: () => Promise<any>, ok: (r: any) => void) => { setErr(""); try { ok(await fn()); } catch (e: any) { setErr(String(e)); } };
  useEffect(() => { api.catalog().then(setCatalog).catch(() => {}); api.tasks().then(setTasks).catch(() => {}); }, []);
  return (
    <div>
      <h2>AI Studio</h2>
      {err && <div className="card" style={{ borderColor: "var(--red)" }}><span className="bad">{err}</span></div>}
      <div className="card">
        <h3>Obby acceptance test — “Create a simple obby with checkpoints”</h3>
        <div className="row">
          <button onClick={() => run(api.obbyPlan, setPlan)}>1. Generate plan</button>
          <button onClick={() => run(api.obbyOps, setOps)}>2. Generate operations</button>
          <button onClick={() => run(api.approve, (b) => setMsg(`Approved. Batch ${b} queued for bridge.`))}>3. Approve & queue</button>
          <button className="secondary" onClick={() => run(api.startBridge, (b) => setMsg(`Bridge on 127.0.0.1:${b.port}`))}>Start bridge</button>
        </div>
        {msg && <div className="ok" style={{ marginTop: 8 }}>{msg}</div>}
        {plan.length > 0 && <><h4>Plan ({plan.length} tasks)</h4><table><thead><tr><th>Task</th><th>Agent</th><th>State</th></tr></thead><tbody>{plan.map((t) => <tr key={t.id}><td>{t.title}</td><td>{t.agent_id}</td><td>{t.state}</td></tr>)}</tbody></table></>}
        {ops.length > 0 && <><h4>Operations ({ops.length}) — preview before apply</h4><table><thead><tr><th>Kind</th><th>Target</th><th>Name</th><th>Agent</th></tr></thead><tbody>{ops.map((o) => <tr key={o.id}><td>{o.kind}</td><td>{o.target}</td><td>{o.name}</td><td>{o.agent}</td></tr>)}</tbody></table></>}
      </div>
      <div className="card">
        <h3>Chat (via GonkaGateway)</h3>
        <div className="row"><select value={model} onChange={(e) => setModel(e.target.value)}><option value="">Select model (fetch catalog in Settings)</option>{catalog.map((m) => <option key={m.id} value={m.id}>{m.id}</option>)}</select></div>
        <textarea rows={3} placeholder="Ask the selected model..." onChange={(e) => setChatMsg(e.target.value)} />
        <div className="row"><button disabled={!model} onClick={() => run(() => api.chat(model, chatMsg), (r) => setChatOut(`${r.content}\n\n[model: ${r.model}${r.fallback ? " (fallback)" : ""} · ${r.total_tokens} tokens · $${r.cost_usd.toFixed(5)}]`))}>Send</button></div>
        {chatOut && <pre>{chatOut}</pre>}
      </div>
      <div className="card"><h3>Tasks (SQLite)</h3>{tasks.length === 0 ? <div className="muted">No tasks yet.</div> : <table><thead><tr><th>Title</th><th>Agent</th><th>State</th></tr></thead><tbody>{tasks.map((t, i) => <tr key={i}><td>{t[1]}</td><td>{t[2]}</td><td>{t[3]}</td></tr>)}</tbody></table>}</div>
    </div>
  );
}
