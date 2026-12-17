# TITAN AI STUDIO

## Download

- **Windows (per-user NSIS installer):** [Open the latest GitHub Actions build](https://github.com/soccerkid8452/ROBLOX-AI/actions/workflows/windows.yml?query=branch%3Amain), select the latest successful run, then download the **installer** artifact ZIP and run the `.exe` inside. It installs under `%USERPROFILE%\TITAN AI STUDIO` without admin elevation.
- **Linux x86_64 (AppImage):** [Open the latest GitHub Actions build](https://github.com/soccerkid8452/ROBLOX-AI/actions/workflows/windows.yml?query=branch%3Amain), select the latest successful run, then download the **linux-appimage-x86_64** artifact. The AppImage is built on Ubuntu 22.04 for x86_64. It is an experimental portable package, not verified on every distro/version; the host needs compatible glibc and WebKitGTK 4.1. Launch compatibility has not yet been manually tested across distros.
- **Roblox Studio plugin:** download the separate `bridge` artifact from that same run; it is not installed by the desktop installer.

Roblox game development studio: describe a game in normal language, 15 AI agents plan and build it inside your real Roblox Studio project via **TITAN Studio Bridge**.

- **Stack:** Tauri 2 · React + TypeScript · Rust · SQLite · Luau plugin (Rojo-compatible)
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
CI: `.github/workflows/windows.yml` builds the Windows NSIS installer and Linux x86_64 AppImage (Node 24, Rust stable, tests, Rojo on Windows).

See MANUAL_TEST_CHECKLIST.md for Studio + real-key tests CI cannot run.

## Windows install location
The NSIS installer is configured for current-user only (no admin) and defaults to `%USERPROFILE%\\TITAN AI STUDIO` (for example `C:\\Users\\Alice\\TITAN AI STUDIO`). The application data/database stays in Tauri's app-data directory, separate from the install folder. The Studio Bridge `.rbxm` remains a separate artifact.
