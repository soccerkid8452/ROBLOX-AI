import { useEffect, useState } from "react";
import { api } from "../api";
export default function Storage() {
  const [s, setS] = useState<any>(null);
  useEffect(() => { api.storage().then(setS).catch(() => {}); }, []);
  return (
    <div><h2>Storage Manager</h2><div className="card">{s ? <table><tbody><tr><td>Prompt tokens</td><td>{s.prompt_tokens}</td></tr><tr><td>Completion tokens</td><td>{s.completion_tokens}</td></tr><tr><td>Cost (USD)</td><td>{s.cost_usd.toFixed(4)}</td></tr><tr><td>Requests</td><td>{s.requests}</td></tr></tbody></table> : <div className="muted">No usage yet.</div>}
      <div className="muted">SQLite lives in the app data dir. Cleanup (vacuum, backup pruning) ships in the next slice.</div></div></div>
  );
}
