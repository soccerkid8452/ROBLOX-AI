import { useEffect, useState } from "react";
import { api } from "../api";
export default function Settings() {
  const [key, setKey] = useState("");
  const [has, setHas] = useState(false);
  const [models, setModels] = useState<any[]>([]);
  const [test, setTest] = useState("");
  const [err, setErr] = useState("");
  const refresh = async () => { setHas(await api.hasKey()); setModels(await api.catalog()); };
  useEffect(() => { refresh().catch(() => {}); }, []);
  const save = async () => { setErr(""); try { await api.setKey(key); setKey(""); await refresh(); } catch (e: any) { setErr(String(e)); } };
  const doTest = async () => { setErr(""); try { const r = await api.test(); setTest(r.ok ? `OK: ${r.message}` : `FAIL: ${r.message}`); } catch (e: any) { setErr(String(e)); } };
  const fetch = async () => { setErr(""); try { const r = await api.fetchModels(); setModels(r.models); setTest(`Fetched ${r.models.length} models at ${r.fetched_at}`); } catch (e: any) { setErr(String(e)); } };
  return (
    <div><h2>GonkaRouter Settings</h2>{err && <div className="card"><span className="bad">{err}</span></div>}
      <div className="card"><h3>API key {has && <span className="ok">● stored</span>}</h3>
        <div className="muted">Stored in Windows Credential Manager (DPAPI). Never shown again, never sent to React/plugin/logs/SQLite.</div>
        <input type="password" placeholder="sk-…" value={key} onChange={(e) => setKey(e.target.value)} />
        <div className="row"><button onClick={save} disabled={!key}>Save key</button><button className="secondary" onClick={doTest}>Test connection</button><button className="secondary" onClick={fetch}>Fetch catalog</button><button className="danger" onClick={async () => { await api.clearKey(); await refresh(); }}>Remove key</button></div>
        {test && <div style={{ marginTop: 8 }}>{test}</div>}
      </div>
      <div className="card"><h3>Model catalog ({models.length})</h3>{models.length === 0 ? <div className="muted">No catalog yet. Save a key and fetch.</div> : <table><thead><tr><th>Model</th><th>Capabilities</th><th>Known?</th></tr></thead><tbody>{models.map((m) => <tr key={m.id}><td>{m.id}</td><td>{(m.capabilities || []).join(", ") || "—"}</td><td>{m.capabilities_known ? "yes" : "unknown"}</td></tr>)}</tbody></table>}
        <div className="muted">Pricing: $0.0040 per 1M tokens after 1M free tokens. No free/unlimited claims.</div></div>
    </div>
  );
}
