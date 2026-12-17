# Manual test checklist (CI cannot test these)

## Roblox Studio + TITAN Studio Bridge
- [ ] Install TITAN AI STUDIO (NSIS, per-user, no admin) and launch.
- [ ] In Settings, paste a real GonkaRouter key, click Test connection → OK.
- [ ] Fetch catalog → models appear (capabilities marked unknown when not documented).
- [ ] In AI Studio: Generate plan → Generate operations → Approve & queue → Start bridge (note port).
- [ ] In Roblox Studio: install TITANStudioBridge.rbxm, open dock widget, enter port + token.
- [ ] Click Pull & Apply → Obby folder, Baseplate, SpawnLocation, Checkpoints 1-3, Platform1/2 appear.
- [ ] Playtest: touching Checkpoint2 sets Stage=2; respawn teleports to checkpoint.
- [ ] Click Undo → operations revert via ChangeHistoryService.
- [ ] Click Inspect project → system map appears in Roblox Builder.
- [ ] Disconnect bridge → app reports disconnect, no crash; reconnect works.
- [ ] Verify no auto-publish happened; verify key never appears in logs/SQLite.

## GonkaRouter
- [ ] 401 with bad key shows clear error; 429/503 back off; fallback header recorded in routing history.
- [ ] Token usage + cost ($0.0040/1M after free tier) shown in Settings/Storage.
