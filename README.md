# TITAN AI STUDIO

Roblox game development studio: describe a game in normal language, 15 AI agents plan and build it inside your real Roblox Studio project via **TITAN Studio Bridge**.

- **Stack:** Tauri 2 (Windows) · React + TypeScript · Rust · SQLite · Luau plugin (Rojo-compatible)
- **AI:** GonkaRouter only (`https://api.gonkarouter.io/v1`). No local models. Pricing: 1M free tokens, then $0.0040/1M.
- **Safety:** agents emit allowlisted structured operations only; preview → approve → apply → verify; ChangeHistoryService undo; never auto-publishes.
- **Bridge:** 127.0.0.1 only, random port, per-session token, no arbitrary Luau from network.

## First slice: obby
"Create a simple obby with checkpoints" — plan → agents → operations → preview → approve → apply in Studio → verify → report.

## Develop
```powershell
npm ci
npm run dev
cargo test --manifest-path src-tauri/Cargo.toml
npm run typecheck
npm test -- --run
rojo build default.project.json -o TITANStudioBridge.rbxm
npm run tauri build
```
CI: `.github/workflows/windows.yml` (Windows, Node 24, Rust stable, cargo test, typecheck, rojo build, tauri build).

See MANUAL_TEST_CHECKLIST.md for Studio + real-key tests CI cannot run.

## Windows install location
The NSIS installer is configured for current-user only (no admin) and defaults to `%USERPROFILE%\\TITAN AI STUDIO` (for example `C:\\Users\\Alice\\TITAN AI STUDIO`). The application data/database stays in Tauri's app-data directory, separate from the install folder. The Studio Bridge `.rbxm` remains a separate artifact.
