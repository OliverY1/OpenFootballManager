# Changelog

All notable changes to Open Football Manager are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.4.0] - 2026-12-18

### Added
- **2-Tier Football Pyramid (`data/default_world/`, `ofm-world`)**: Expanded the playable world to **32 clubs and 824 players** across **Valoria Premier League (Tier 1, 16 clubs)** and **Valoria Championship (Tier 2, 16 clubs)** with distinct financial, reputation, stadium, and squad-quality tiers, selectable directly from the Start Screen.
- **Valoria FA Cup (Domestic Knockout Competition)**:
  - Full 32-club single-elimination bracket (`Round of 32` -> `Round of 16` -> `Quarter-Finals` -> `Semi-Finals` -> `Final`) interleaved chronologically with league matchdays, complete with automatic deterministic next-round draws and Cup Final prize money (`$4.0M` winner / `$1.8M` runner-up).
  - Dedicated **Valoria FA Cup** broadcast bracket tab in the desktop client (`CupBracketView`).
- **Knockout Extra Time & Penalty Shootouts (`ofm-match`, `MatchView`)**:
  - Level knockout ties at 90 minutes automatically proceed to 30 minutes of Extra Time (`ET 1ST HALF` & `ET 2ND HALF`) with authentic stamina breathers.
  - Ties still level at 120 minutes resolve via an attribute-driven 5-round + sudden-death Penalty Shootout (takers ranked by `finishing`, `composure`, `technique` vs GK `gk_reflexes` & `gk_positioning`), with mathematical early clinching, per-kick commentary, and `AET` / `PENS x–y` broadcast scorebug display.
- **Parallelized Multi-Tier Matchday Simulation (`ofm-world`)**: AI fixtures across Tier 1, Tier 2, and active Cup rounds simulate in parallel via `std::thread::scope` and re-integrate sequentially in deterministic fixture order for faster matchdays with 100% bit-exact determinism.
- **Full Multi-Season Rollover (`advance_to_next_season`)**:
  - Active **Promotion & Relegation** (bottom 3 of Tier 1 drop to Tier 2; top 3 of Tier 2 earn promotion with broadcast & transfer budget boosts and updated board expectations).
  - Automatic archival of player season stats into `career_history` and world champions/Golden Boot into `season_history`.
  - Loan returns, AI core-player contract renewals, and free-agent releases for expired contracts.
  - **Deterministic Youth Academy Intake**: 2 realistic 17–18 year old graduates per club every season, calibrated to `youth_facilities` and `head_of_youth`.
  - One-click **End-of-Season Review & Advance to Next Season** workflow on the Manager Hub.

## [0.3.0] - 2026-12-18

### Added
- **Asymmetric In-Possession & Out-of-Possession Formations (`ofm-tactics`, `ofm-match`, `TacticsView`)**: Configure separate attacking and defensive shapes (e.g., attack `4-3-3`, defend `5-3-2` or `4-4-2`) with live animated shape preview on the Tactics board.
- **Opposition Instructions & Set-Piece Routines**: Tight-mark opposing strikers, trigger presses on playmakers, show wingers onto weaker foot, plus configurable corner routines (`Mixed`, `NearPost`, `FarPost`, `ShortCorner`) and free-kick styles (`DirectOrCross`, `ShortBuildUp`).
- **Weather, Pitch Surface & Referee Personalities (`conditions.rs`)**: Deterministic matchday weather (`Clear`, `Cloudy`, `LightRain`, `HeavyRain`, `Windy`, `Snow`) physically altering wet-turf rolling friction, first-touch slip risk, airborne wind drift, and stamina drain — rendered with rain/snow particles on the 2D pitch — alongside fair per-match referee strictness & card thresholds.
- **Team Talks & Touchline Shouts (`match_team_talk`)**: Pre-match, half-time, and touchline shouts (`Encourage`, `Demand More`, `Focus`, `Calm Down`, `Praise`, `Fire Up`) with realistic context-sensitive composure/pressing effects and cooldowns.
- **Broadcast Match Director (`MatchView`)**:
  - **Key Highlights**, **Extended Highlights**, and **Full Match** viewing modes.
  - **0.65x Slow-Motion Instant Goal Replays** powered by a 42-frame rolling snapshot ring buffer.
  - **Interactive Live Shot Map (SVG)** alongside the cumulative xG Step-Chart.
- **Re-Calibrated Honest xG Model (`ofm-analytics`)**: Verified across 100 full matches (`2.76` goals/match vs `2.75` real European reference, `26%` draw rate, `42% / 26% / 32%` Home/Draw/Away split).

## [0.2.0] - 2026-12-18

### Added
- **Modern Broadcast Analytics Desktop UI (`app/`)**: Brand-new desktop client built with React, TypeScript, Tailwind CSS, High-DPI HTML5 Canvas 2D pitch, and Electron native window shell:
  - Club-adaptive dynamic header theming and procedural SVG club crests with distinct kit patterns.
  - Manager Hub / Inbox dashboard with next-fixture broadcast preview, financial gauges, and live mini-standings.
  - Accessible sortable Squad Table with position filters, condition bars, and star-rating indicators.
  - FM24-style Player Profile Dossier with 8-axis SVG attribute octagon radar, positional familiarity pitch map, 3-column 1–20 attribute grid, and contract renewal panel.
  - Interactive Drag-and-Drop Visual Tactics Board with live role descriptions and segmented team instruction controls.
  - Broadcast Matchday View with 60 FPS interpolated Canvas 2D pitch, stadium vignette, ball spin trail, live SVG cumulative xG step-chart, touchline tactics, and live substitutions.
- **Match Engine v2 (`ofm-match`, `ofm-analytics`)**:
  - Spearman-inspired continuous Pitch Control model accounting for player velocity, inertia, and reaction time.
  - Karun Singh Expected Threat (`xT`) 12×8 bilinear surface for intelligent pass & carry evaluation.
  - 3D Magnus swerve/spin physics on whipped crosses, finesse shots, and direct free kicks.
  - Physical height/weight aerial and body-contact duel resolution.
  - Event-derived `shots_log` telemetry for live xG timelines and shot analytics.
- **Dual-Protocol `ofm-bridge`**: Auto-detects HTTP/1.1 JSON-RPC (with CORS) and raw TCP JSON-RPC transparently on the same port.

## [0.1.0] - 2026-12-17

### Added
- **Rust Simulation Workspace**: Modular architecture across 9 crates (`ofm-core`, `ofm-tactics`, `ofm-analytics`, `ofm-match`, `ofm-ai`, `ofm-world`, `ofm-persistence`, `ofm-cli`, `ofm-bridge`).
- **Continuous 2D Spatial Match Engine (`ofm-match`)**:
  - 22 independent player agents with acceleration, top speed, turning inertia, orientation, fatigue/stamina, and attribute-driven decision making.
  - 3D ball physics (ground rolling friction, parabolic lofted flight, drag, turf bounces, deflections, post/crossbar collisions).
  - Full football laws: kickoffs, throw-ins, goal kicks, corners, direct/indirect free kicks with walls, penalties, offsides, fouls, yellow/red cards, live substitutions, stoppage time.
- **Tactical Engine (`ofm-tactics`)**: 7 formations, 15+ functional player roles (including Inverted Fullback, Sweeper Keeper, Inside Forward, Mezzala, Deep-Lying Playmaker, Box-to-Box), and team instructions (mentality, defensive line, pressing intensity, width, directness, tempo, transition instructions).
- **Evidence-Based Football Analytics (`ofm-analytics`)**: Calibrated logistic xG model, xA, possession ticks, pass completion, progressive passes, key passes, tackles, interceptions, recoveries, PPDA, and 1.0–10.0 player match ratings strictly derived from simulation events.
- **AI Managers & Autonomous World (`ofm-ai`, `ofm-world`)**: 16 fictional clubs with distinct finances, stadiums, academies, and AI managers; double round-robin league table with tie-breakers; transfer market (dynamic valuation, permanent transfers, loans, free agents, contract renewals); monthly player development.
- **Persistence & Modding (`ofm-persistence`)**: JSON world data packs (`data/default_world/`) and SQLite career save/load (`saves/*.db`).
- **Godot 4 Desktop Client (`client/`)**: Live 2D animated top-down pitch with smooth interpolation, player orientation/stamina indicators, 3D ball elevation shadow, zoom/pan, live commentary, live tactics & substitutions, and full management UI (Dashboard, Squad, Player Profile, Tactics, Fixtures, League Table, Transfers, Club Info).
- **Scientific Validation Suite (`research/`)**: Automated multi-match calibration benchmark comparing simulated football metrics against real-world European top-5 league data.
