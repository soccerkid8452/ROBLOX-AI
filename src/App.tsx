import { useState } from "react";
import Home from "./pages/Home";
import AIStudio from "./pages/AIStudio";
import AgentManager from "./pages/AgentManager";
import RobloxBuilder from "./pages/RobloxBuilder";
import ScriptStudio from "./pages/ScriptStudio";
import UIDesigner from "./pages/UIDesigner";
import QACenter from "./pages/QACenter";
import Settings from "./pages/Settings";
import Storage from "./pages/Storage";

const NAV = [
  { id: "home", label: "🏠 Home Dashboard" },
  { id: "studio", label: "🤖 AI Studio" },
  { id: "agents", label: "🧑‍💻 Agent Manager" },
  { id: "builder", label: "🧱 Roblox Builder" },
  { id: "scripts", label: "📜 Script Studio" },
  { id: "ui", label: "🎨 UI Designer" },
  { id: "qa", label: "✅ QA Center" },
  { id: "settings", label: "⚙️ GonkaRouter Settings" },
  { id: "storage", label: "💾 Storage Manager" },
];

export default function App() {
  const [page, setPage] = useState("home");
  return (
    <div className="layout">
      <div className="side">
        <h1>TITAN AI STUDIO</h1>
        <div className="sub">Roblox game studio · GonkaRouter only</div>
        {NAV.map((n) => (
          <div key={n.id} className={`nav ${page === n.id ? "active" : ""}`} onClick={() => setPage(n.id)}>{n.label}</div>
        ))}
        <div className="muted" style={{ marginTop: "auto", fontSize: 12 }}>v0.1.0 · Obby slice<br />Never auto-publishes.</div>
      </div>
      <div className="main">
        {page === "home" && <Home go={setPage} />}
        {page === "studio" && <AIStudio />}
        {page === "agents" && <AgentManager />}
        {page === "builder" && <RobloxBuilder />}
        {page === "scripts" && <ScriptStudio />}
        {page === "ui" && <UIDesigner />}
        {page === "qa" && <QACenter />}
        {page === "settings" && <Settings />}
        {page === "storage" && <Storage />}
      </div>
    </div>
  );
}
