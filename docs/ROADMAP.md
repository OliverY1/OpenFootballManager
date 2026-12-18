# Open Football Manager — Version History & Roadmap (v0.1.0 → v1.0.0)

Open Football Manager pairs a deterministic, scientifically calibrated **9-crate Rust simulation engine** with a **Pitchside Technical Desk** desktop client (**Electron + React 19 + TypeScript + Tailwind CSS v4 + High-DPI 2.5D Canvas Pitch**).

---

## Completed Releases (v0.1.0 → v1.0.0)

- **v0.1.0 — Initial Playable Foundation**: 9-crate Rust workspace, continuous 2D spatial match engine (22 independent players + 3D ball physics), logistic xG & event-derived analytics, SQLite saves, JSON data packs, and initial Godot 4 client.
- **v0.2.0 — Modern Desktop UI & Match Engine v2**: Electron + React + TypeScript desktop client with High-DPI 2D Canvas pitch, procedural SVG club crests, 8-axis attribute radar, drag-and-drop tactics board, Spearman Pitch Control, Expected Threat (`xT`), and 3D Magnus spin physics.
- **v0.3.0 — Deep Tactics & Broadcast Match Director**: Asymmetric In-Possession / Out-of-Possession shapes, Opposition Instructions, Set-Piece routines, Highlight Modes (Full / Extended / Key), instant goal replays, Team Talks & touchline shouts, and live weather/referee physics.
- **v0.4.0 — Multi-Tier Pyramid & Valoria FA Cup**: 32 clubs / 824 players across Tier 1 & Tier 2 with active promotion/relegation, 32-club single-elimination FA Cup with Extra Time & Penalty Shootouts, parallelized matchday simulation, and multi-season rollover with Youth Academy intakes.
- **v0.5.0 — Commercial UI Polish, Autonomous Transfers, Scouting & FFP**: Pitchside Technical Desk matte-graphite redesign, Summer/Winter transfer windows, autonomous AI transfer market & incoming bids, fog-of-war scouting assignments, financial ledger, FFP compliance, and 52-week budget reallocation.
- **v0.6.0 — Training, Sports Science & Dressing Room Dynamics**: Weekly team focus & workload intensity schedules, individual development focuses, Medical & Injury Risk Center with Medical Rest toggling, squad hierarchy & Team Meetings, symmetric Sim-to-FT, and realistic giant-killing variance.
- **v0.7.0 — Manager Career, Boardroom, Job Centre, Awards & Media Desk**: Coaching licences (`National C → Continental Pro`), Board Confidence & Boardroom Requests, autonomous AI managerial sackings/appointments & live Job Centre, evidence-based Season Awards & Best XI, Assistant Manager Pre-Match Briefing, and grounded Press Conferences.
- **v0.8.0 — Broadcast 2.5D Stadium Pitch, Procedural Audio & Pro Data Hub**: 2.5D perspective stadium pitch with running stride kinematics, zero-asset Web Audio API stadium soundscape, Pass Networks, 12×8 Pitch Heatmaps, Field Tilt %, and League Quadrant Scatter Plots.
- **v0.9.0 — 10,000-Match QA Gate, Modding SDK & Ergonomics**: Multi-core `ofm-cli` (~36 matches/sec), 10,000-match Monte Carlo validation & 5-season continuous soak tests, JSON Data Pack Validator + Start Screen pack picker, 3-slot rolling `.bak1`–`.bak3` backups, `15s/min` real-time `1x` match pacing, and global keyboard shortcuts.
- **v1.0.0 — Gold Release**: Full-stack engine, persistence, bridge, and desktop UI hardening (recalibrated xG `Goals/xG ~1.17`, exact `1x`–`32x` tick pacing, transitive H2H table tie-breakers, rollover & transfer exploit guards, WCAG kit contrast, native `<dialog>` modals, official Open Football Manager logo & desktop icon, and complete v1.0.0 documentation).

---

## Next: Stabilization (v1.0.1 → v1.2)

A full review of v1.0.0 found save-safety, season, economy and match-statistics problems. The prioritized fix plan, with evidence and acceptance tests for each item, is in [STABILIZATION_ROADMAP.md](STABILIZATION_ROADMAP.md).

- **v1.0.1 — Don't lose progress, stay safe**: autosave, save on quit, an engine access token, and bridge supervision.
- **v1.1 — Season and economy correctness**: home/away fixture alternation, wage budgets and the transfer market, money supply, suspensions and injuries, ageing.
- **v1.2 — Match engine accuracy**: stat counting fixes, rule edge cases, and calibration against real-league targets.

---

## Post-1.0 Ideas (Community & Future Extensions)

- Multi-nation continental club competitions and international windows.
- Pre-game graphical JSON data pack editor and custom crest/facepack asset loader.
- Optional offline-safe local LLM narrative layer grounded strictly in SQLite career facts.
- Cross-platform packaged desktop installers (AppImage, `.dmg` and Windows `.exe` shipped).
