# Open Football Manager — Technical Architecture (v1.0.0)

## 1. Architectural Principles

1. **Strict Separation of Simulation and Presentation**:
   The Rust workspace owns 100% of football simulation, rules, tactics, AI decision-making, statistics, competition scheduling, transfers, finances, training, medical risk, dressing-room dynamics, managerial career progression, and persistence. The desktop client (`app/`) is strictly a view/controller layer that renders snapshots and dispatches user commands. The renderer never computes football outcomes.
2. **Deterministic & Reproducible**:
   Every match and world simulation step uses an explicit `DeterministicRng` (`ChaCha8Rng`) seeded deterministically from `(world_seed, match_id / season / matchday)` and ordered `BTreeMap` iteration. Given identical initial state, tactical choices, and seed, two runs produce bit-for-bit identical trajectories, events, and results.
3. **Modular 9-Crate Workspace Design**:
   Each subsystem is an independent Rust crate with explicit domain boundaries, unit tests, and zero dependency on graphics or UI libraries.
4. **Data-Driven Football World**:
   Competitions, clubs, managers, and players are loaded from documented JSON data packs (`data/<pack_id>/`). Community or licensed databases can be dropped in and validated without recompiling the engine.

---

## 2. Crate Dependency Graph

```text
                  ┌─────────────┐
                  │  ofm-core   │  Domain entities, 33 attributes, Vec2/Vec3, ChaCha8 RNG, MatchEvent
                  └──────┬──────┘
                         │
          ┌──────────────┼──────────────┐
          ▼              ▼              ▼
   ┌─────────────┐ ┌───────────────┐
   │ ofm-tactics │ │ ofm-analytics │  Logistic xG, xA, PPDA, Pass Networks, 12x8 Heatmaps, Field Tilt
   └──────┬──────┘ └───────┬───────┘
          │                │
          └───────┬────────┘
                  ▼
           ┌─────────────┐
           │  ofm-match  │  22 agents + 3D Magnus ball physics, Pitch Control, xT, ET & Penalties
           └──────┬──────┘
                  │
                  ▼
           ┌─────────────┐
           │   ofm-ai    │  Lineups, opponent-aware tactics, live subs/shouts, autonomous transfers
           └──────┬──────┘
                  │
                  ▼
           ┌─────────────┐
           │  ofm-world  │  2-tier pyramid, FA Cup, FFP, scouting, training, medical, dynamics, career, media
           └──────┬──────┘
                  │
                  ▼
        ┌──────────────────┐
        │ ofm-persistence  │  SQLite (WAL + 3 rolling backups) & JSON pack validator
        └────────┬─────────┘
                 │
        ┌────────┴────────┐
        ▼                 ▼
 ┌────────────┐    ┌────────────┐
 │  ofm-cli   │    │ ofm-bridge │◄─── HTTP / TCP JSON-RPC ───► Electron + React 19 Client (`app/`)
 └────────────┘    └────────────┘                              (Legacy Godot 4 client in `client/`)
        ▲
        │
 Python Validation & Analytics (`research/`)
```

---

## 3. Rust–Desktop Integration (`ofm-bridge`)

**Architecture**: `ofm-bridge` exposes a dual-mode local loopback server (`127.0.0.1:<port>`, default `47890`, configurable via `OFM_BRIDGE_PORT`) speaking both **HTTP/1.1 JSON-RPC** (used by the Electron + React 19 client) and **newline-delimited raw TCP JSON-RPC** (used by automated E2E tests and the legacy Godot client).

- The Electron main process ([app/electron/main.cjs](../app/electron/main.cjs)) enforces a single-instance lock, verifies `/health`, spawns and supervises `ofm-bridge`, passes `?bridgePort=<port>` to the renderer, and terminates the bridge cleanly on exit or `SIGINT`/`SIGTERM`.
- `ofm-bridge` enforces socket read/write timeouts, body size caps (`10 MiB`), strict path-component validation on `pack_id`, and clean `400`/`405`/`413` HTTP responses.
- A live match snapshot (~2.5 KB JSON) streams at `10 Hz` base physics (`TICKS_PER_MINUTE = 150`, 15 real seconds = 1 match minute at `1x`) with smooth 60 FPS client-side linear interpolation on a High-DPI 2.5D Canvas pitch.

---

## 4. Module Responsibilities

| Crate / Dir | Responsibility |
|-------------|---------------|
| `ofm-core` | Player model (33 Technical/Physical/Mental/Personality attributes, hidden potential & uncertainty, contracts & loan metadata, injuries, career history), Club, AI Manager profile, Competition, Fixture, Vec2/Vec3 math, `DeterministicRng`, `MatchEvent`. |
| `ofm-tactics` | 7 formations (`4-4-2`, `4-3-3`, `4-2-3-1`, `3-5-2`, `4-1-4-1`, `5-3-2`, `3-4-3`), asymmetric In-Possession vs Out-of-Possession shapes, 18 behavioral roles, team instructions (including `offside_trap`), opposition instructions, and set-piece routines. |
| `ofm-match` | Fixed-timestep (`dt = 0.1s`) 2D spatial simulation of 22 players + 3D Magnus ball physics, Spearman Pitch Control, Expected Threat (`xT`), weather/referee models, team talks, offside, all set pieces, fouls/cards, Extra Time, and Penalty Shootouts. |
| `ofm-analytics` | Strictly event-derived statistics: calibrated logistic xG, xA, possession ticks, pass accuracy, progressive & key passes, tackles/interceptions, PPDA, average defensive line height, 1.0–10.0 match ratings, Pass Networks, 12×8 Heatmaps, and Field Tilt %. |
| `ofm-ai` | Opponent-aware AI manager lineups & formations, range-triggered in-match substitutions & tactical adjustments, underdog low-block counter blueprints, and autonomous transfer/free-agent market evaluation. |
| `ofm-world` | Career `WorldState`, 2-tier double round-robin schedules, 32-club (up to 128-club) knockout FA Cup, transitive mini-league H2H tie-breakers, parallelized matchday simulation (`std::thread::scope`), multi-season rollover with promotion/relegation & youth academy intake, fog-of-war scouting, financial ledger & FFP, weekly training & medical injury risk, dressing-room dynamics, managerial career/boardroom/job centre, season awards/Best XI, grounded media desk, and Data Hub analytics. |
| `ofm-persistence` | JSON data pack loader & full 33-attribute validator (`validate_data_pack`), SQLite (`rusqlite` bundled) career persistence with `PRAGMA wal_checkpoint(TRUNCATE)` and 3 rolling `.bak1`–`.bak3` backups. |
| `ofm-cli` | Multi-core headless benchmark runner (`benchmark`, ~30–36 matches/sec), tactical & attribute A/B runner (`tactics-check`), multi-season continuous soak tester (`soak`), and pack validator (`validate-pack`). |
| `ofm-bridge` | Stateful HTTP/TCP JSON-RPC server exposing 35+ career, management, analytics, and live match endpoints. |
| `app/` | Electron 35 + React 19 + TypeScript + Tailwind CSS v4 desktop client ("Pitchside Technical Desk" UI), 2.5D Canvas pitch, procedural Web Audio stadium engine (`stadiumAudio.ts`), and interactive SVG Data Hub. |

---

## 5. Bridge RPC Surface

- **System & Modding**: `ping`, `list_data_packs`, `validate_data_pack`, `list_clubs_in_pack`, `list_saves`, `new_career`, `save_career`, `load_career`
- **Club, Squad & Tactics**: `get_dashboard`, `get_club_info`, `get_squad`, `get_player_profile`, `get_tactics`, `set_tactics`, `change_formation`, `change_oop_formation`
- **Competitions & Transfers**: `get_league_table`, `get_cup_bracket`, `get_fixtures`, `advance_season`, `get_transfer_market`, `make_transfer_offer`, `renew_contract`, `assign_scout`, `cancel_scout_assignment`, `respond_incoming_bid`, `get_finances`, `adjust_budget_allocation`
- **Training, Medical & Dynamics**: `get_training`, `set_training_schedule`, `set_player_training_focus`, `get_medical_center`, `set_player_rested`, `get_dynamics`, `hold_team_meeting`
- **Career, Media & Data Hub**: `get_career_overview`, `update_manager_name`, `make_board_request`, `get_job_centre`, `apply_for_job`, `get_awards`, `get_media_desk`, `answer_press_conference`, `get_data_hub`, `get_match_analysis`
- **Live 2D/2.5D Match Session**: `start_next_match`, `match_step`, `match_make_substitution`, `match_set_tactics`, `match_team_talk`, `match_get_stats`, `match_finish`
