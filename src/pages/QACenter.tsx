import { useEffect, useState } from "react";
import { api } from "../api";
export default function QACenter() {
  const [ops, setOps] = useState<any[]>([]);
  const [result, setResult] = useState("");
  const run = async () => {
    const o = await api.pendingOps();
    setOps(o);
    const seen = new Set<string>(); const issues: string[] = [];
    for (const op of o) { const k = `${op.target}/${op.name}`; if (seen.has(k)) issues.push(`Duplicate: ${k}`); seen.add(k); if (!op.kind) issues.push("Missing kind"); }
    setResult(issues.length ? `FAIL: ${issues.join("; ")}` : `PASS: ${o.length} operations validated, no duplicates.`);
  };
  useEffect(() => { api.pendingOps().then(setOps).catch(() => {}); }, []);
  return (
    <div><h2>QA Center</h2><div className="card"><div className="row"><button onClick={run}>Validate pending ops</button></div>{result && <div style={{ marginTop: 8 }}>{result}</div>}
      <div className="muted">Manual checklist: see MANUAL_TEST_CHECKLIST.md (Studio + real key cannot be tested in CI).</div></div></div>
  );
}
