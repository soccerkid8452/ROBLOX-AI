import { useState } from "react";
export default function ScriptStudio() {
  const [src, setSrc] = useState("-- TITAN Script Studio\n-- Edit Luau here. Validation runs locally.\nprint(\"Hello from TITAN\")\n");
  const [errors, setErrors] = useState<string[]>([]);
  const validate = () => {
    const e: string[] = [];
    if (src.includes("loadstring") && src.toLowerCase().includes("http")) e.push("Blocked: loadstring from network");
    if (!src.trim()) e.push("Script is empty");
    if (src.length > 200000) e.push("Exceeds 200K guard");
    setErrors(e);
  };
  return (
    <div><h2>Script Studio</h2>
      <div className="card"><textarea rows={16} value={src} onChange={(e) => setSrc(e.target.value)} style={{ fontFamily: "monospace" }} />
        <div className="row"><button onClick={validate}>Validate</button><span className="muted">{src.length} chars</span></div>
        {errors.length ? errors.map((e, i) => <div key={i} className="bad">{e}</div>) : <div className="ok">No validation errors.</div>}
        <div className="muted">Syntax highlighting is minimal in this slice; full editor lands in a later slice. Saving to Studio goes through the operation allowlist.</div>
      </div>
    </div>
  );
}
