import { useEffect, useState } from "react";
import { api } from "../api";
export default function Home({ go }: { go: (p: string) => void }) {
  const [hasKey, setHasKey] = useState(false);
  const [usage, setUsage] = useState<any>(null);
  const [tasks, setTasks] = useState<any[]>([]);
  const [hist, setHist] = useState<any[]>([]);
  useEffect(() => { api.hasKey().then(setHasKey).catch(() => {}); api.usage().then(setUsage).catch(() => {}); api.tasks().then(setTasks).catch(() => {}); api.history(8).then(setHist).catch(() => {}); }, []);
  return (
    <div>
      <h2>Home Dashboard</h2>
      <div className="grid">
        <div className="card"><div className="muted">GonkaRouter key</div><div style={{ fontSize: 20 }}>{hasKey ? <span className="ok">● Configured</span> : <span className="warn">○ Not configured</span>}</div><div className="row" style={{ marginTop: 8 }}><button onClick={() => go("settings")}>Open Settings</button></div></div>
        <div className="card"><div className="muted">Token usage</div><div style={{ fontSize: 20 }}>{usage ? `${usage[0] + usage[1]} tokens · $${usage[2].toFixed(4)}` : "—"}</div><div className="muted">{usage ? `${usage[3]} requests` : ""}</div></div>
        <div className="card"><div className="muted">Tasks</div><div style={{ fontSize: 20 }}>{tasks.length}</div><button className="secondary" onClick={() => go("studio")}>Open AI Studio</button></div>
        <div className="card"><div className="muted">First slice</div><div>Obby with checkpoints — end-to-end</div><div className="row" style={{ marginTop: 8 }}><button onClick={() => go("builder")}>Open Roblox Builder</button></div></div>
      </div>
      <div className="card"><h3>Recent activity</h3>{hist.length === 0 ? <div className="muted">No activity yet. Generate an obby plan in AI Studio.</div> : <table><thead><tr><th>Time</th><th>Kind</th><th>Summary</th></tr></thead><tbody>{hist.map((h, i) => <tr key={i}><td>{h[0]}</td><td>{h[1]}</td><td>{h[2]}</td></tr>)}</tbody></table>}</div>
    </div>
  );
}
