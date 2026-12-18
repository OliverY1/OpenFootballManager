# Open Football Manager — Master Roadmap (v0.1.0 → v1.0.0)

Our goal is a **commercial Football Manager–grade** open-source desktop football simulation pairing a deterministic, scientifically calibrated **Rust simulation engine** with a **Modern Broadcast Analytics** desktop UI (React + TypeScript + Tailwind + High-DPI Canvas 2D Pitch wrapped in a native desktop shell).

---

## v0.1.0 — Initial Playable Foundation *(Completed)*
- Modular 9-crate Rust simulation workspace (`ofm-core`, `ofm-tactics`, `ofm-analytics`, `ofm-match`, `ofm-ai`, `ofm-world`, `ofm-persistence`, `ofm-cli`, `ofm-bridge`)
- Continuous 2D spatial match engine (22 independent players + 3D ball physics, full rules & set pieces) calibrated against European top-5 league data
- Evidence-based analytics (xG, xA, progressive passes, key passes, PPDA, match ratings) strictly derived from match events
- 16-club / 424-player fictional *Valoria Premier League* JSON data pack, SQLite saves, AI managers, transfer/contract foundation, and initial Godot 4 client

## v0.2.0 — Modern Broadcast UI Overhaul & Match Engine v2
- **New Desktop UI (Modern Broadcast Analytics)**: React + TypeScript + Tailwind + High-DPI 2D Canvas Pitch in a native desktop app window (`Electron` shell for zero-dependency Linux/Windows/macOS execution), club-adaptive color accents, procedural SVG club crests & kit patterns, Inbox/Manager Hub, sortable Squad views, 8-axis Attribute Radar & position heat dots on Player Profiles, and Drag-and-Drop Visual Tactics Board.
- **Match Engine v2**: Spearman Pitch Control space ownership, Expected Threat (`xT`) pass & carry valuation, 3D Magnus curve/spin physics, physical aerial/contact duels, and upgraded goalkeeper biomechanics.

## v0.3.0 — Deep Tactics, Set Pieces & Broadcast Match Director
- Asymmetric In-Possession vs Out-of-Possession shapes, Opposition Instructions & man-marking, Player Traits/Preferred Moves, and Set-Piece Routine Editor.
- Match Highlight Modes (Key / Extended / Comprehensive / Full Match), lookahead highlight buffering, instant goal replays, Team Talks & touchline shouts, and weather/pitch surface physics.

## v0.4.0 — Multi-Nation Pyramid & Cup Competitions
- 5+ playable nations with 2–3 tiers each, promotion/relegation playoffs, multi-season rollover, domestic knockout cups (extra time & penalties), continental competitions, squad registration rules, and parallelized background match simulation.

## v0.5.0 — Fog-of-War Scouting, Transfers, Agents & Club Economy
- Attribute masking & scouting assignments, player agents, multi-round structured bids (installments, bonuses, sell-on/buy-back clauses, loan-to-buy), Deadline Day drama, detailed monthly P&L ledger, and FFP/PSR financial rules.

## v0.6.0 — Training, Sports Science, Youth Academy & Dynamics
- Weekly training schedules, individual focus & position retraining, mentoring groups, ACWR workload/injury simulation, annual youth intakes & U21 squads, and dressing room hierarchy & promises.

## v0.7.0 — Autonomous AI Directors, Career Arc & Grounded Narrative
- 3-year AI club succession planning, manager hiring/sacking across the league, manager career progression (badges, job interviews, season awards, Hall of Fame), and grounded news/press conferences with an optional offline-safe LLM layer.

## v0.8.0 — Broadcast 2.5D Pitch, Dynamic Audio & Pro Data Hub
- Stadium surrounds, multi-frame animated players, TV broadcast scorebugs, reactive crowd/pitch audio engine, and full Data Hub visualizations (xG timelines, shot maps, pass networks, heatmaps, league scatter plots).

## v0.9.0 — Modding SDK, Desktop Packaging & 10,000-Match QA Gate
- Pre-game database editor, custom badge/kit/facepack loader, cross-platform desktop installers (Linux/Windows/macOS), 4K HiDPI & shortcut polish, automated 10,000-match Monte Carlo validation, and 10-season economic soak tests.

## v1.0.0 — Gold Release
- Interactive onboarding & Assistant Manager walkthrough, localization support, hardened release builds, and full v1.0.0 documentation.
