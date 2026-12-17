import { useEffect, useState } from "react";
import { api } from "../api";
export default function RobloxBuilder() {
  const [ops, setOps] = useState<any[]>([]);
  const [bridge, setBridge] = useState<any>(null);
  const [sysmap, setSysmap] = useState<any>(null);
  const [err, setErr] = useState("");
  const load = async () => { try { setOps(await api.pendingOps()); setBridge(await api.bridgeInfo()); setSysmap(await api.systemMap()); } catch (e: any) { setErr(String(e)); } };
  useEffect(() => { load(); }, []);
  return (
    <div><h2>Roblox Builder</h2>{err && <div className="card"><span className="bad">{err}</span></div>}
      <div className="card"><h3>Bridge</h3>{bridge ? <div>Connected at <code>127.0.0.1:{bridge.port}</code> (token required). Install <code>TITANStudioBridge.rbxm</code> in Studio and paste port + token.</div> : <div className="muted">Bridge not started. Start it in AI Studio.</div>}<div className="row"><button onClick={load}>Refresh</button></div></div>
      <div className="card"><h3>Operation preview ({ops.length})</h3>{ops.length === 0 ? <div className="muted">No pending ops. Generate in AI Studio.</div> : <table><thead><tr><th>Kind</th><th>Target</th><th>Name</th></tr></thead><tbody>{ops.map((o) => <tr key={o.id}><td>{o.kind}</td><td>{o.target}</td><td>{o.name}</td></tr>)}</tbody></table>}</div>
      <div className="card"><h3>System map</h3>{sysmap ? <pre>{JSON.stringify(sysmap, null, 2)}</pre> : <div className="muted">No inspection data yet. The bridge reports hierarchy/services/parts/scripts/GUIs here.</div>}</div>
    </div>
  );
}
