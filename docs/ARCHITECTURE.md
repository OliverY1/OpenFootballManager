# Open Football Manager — Technical Architecture (v0.1.0)

## 1. Architectural Principles

1. **Strict Separation of Simulation and Presentation**:
   The Rust engine owns 100% of football simulation, rules, tactics, AI decision-making, statistics, competition scheduling, transfers, finances, and persistence. The Godot 4 client is strictly a view/controller layer that renders snapshots and dispatches user commands. The renderer never computes match outcomes.
2. **Deterministic & Reproducible**:
   Every match and world simulation step uses an explicit `ChaCha8Rng` seeded deterministically from `(world_seed, match_id / tick)`. Given identical initial state, tactical choices, and seed, two runs produce bit-for-bit identical trajectories, events, and results.
3. **Modular Workspace Design**:
   Each subsystem is an independent Rust crate with explicit domain boundaries, unit tests, and zero dependency on graphics or UI libraries.
4. **Data-Driven Football World**:
   Competitions, clubs, managers, and players are loaded from documented JSON data packs (`data/default_world/`). Real-world or community-created databases can be dropped in without recompiling the engine.

---

## 2. Crate Dependency Graph

```
                  ┌─────────────┐
                  │  ofm-core   │  Domain entities, attributes, seeded RNG, Vec2/Vec3, MatchEvent
                  └──────┬──────┘
                         │
          ┌──────────────┼──────────────┐
          ▼              ▼              ▼
   ┌─────────────┐ ┌───────────┐ ┌──────────────┐
   │ ofm-tactics │ │ofm-analytics│ │              │
   └──────┬──────┘ └─────┬─────┘ │              │
          │              │       │              │
          └──────┬───────┘       │              │
                 ▼               │              │
          ┌─────────────┐        │              │
          │  ofm-match  │◄───────┘              │
          └──────┬──────┘                       │
                 │                              │
                 ▼                              │
          ┌─────────────┐                       │
          │   ofm-ai    │                       │
          └──────┬──────┘                       │
                 │                              │
                 ▼                              │
          ┌─────────────┐                       │
          │  ofm-world  │                       │
          └──────┬──────┘                       │
                 │                              │
                 ▼                              │
       ┌──────────────────┐                     │
       │ ofm-persistence  │ (SQLite + JSON pack)│
       └────────┬─────────┘                     │
                │                               │
       ┌────────┴────────┐                      │
       ▼                 ▼                      │
┌────────────┐    ┌────────────┐                │
│  ofm-cli   │    │ ofm-bridge │◄─── TCP JSON-RPC ───► Godot 4 Client (`client/`)
└────────────┘    └────────────┘
       ▲
       │
Python Validation & Analytics (`research/`)
```

---

## 3. Rust–Godot Integration Decision (Local TCP JSON-RPC vs GDExtension)

**Decision**: For v0.1.0, `ofm-bridge` exposes a local loopback TCP (`127.0.0.1:<port>`) newline-delimited JSON-RPC 2.0 server, automatically launched and owned by the Godot 4 client (`client/scripts/engine_client.gd`).

**Rationale**:
- **Version resilience**: Works seamlessly across all Godot 4.x releases (4.3–4.8+) without GDExtension ABI mismatches or requiring `libclang`/bindgen toolchains for contributors.
- **Architectural purity**: Guarantees zero accidental coupling between rendering nodes and simulation state.
- **Performance**: A full live match frame snapshot (22 players, ball position/velocity, clock, score, phase, recent events) is ~2.5 KB of JSON. At 10–20 Hz simulation snapshots with smooth 60 FPS client-side linear interpolation, loopback TCP latency is <0.1 ms (<1% CPU overhead).
- **Multi-client & tooling**: Headless tests, Python analytics, or future alternative clients can speak the exact same protocol.

*Future path*: If frame-level heatmaps or large multi-league real-time visualizations require zero-copy shared memory in later versions, an optional GDExtension transport can implement the exact same command/query boundary without altering any simulation crate.

---

## 4. Module Responsibilities

| Crate | Responsibility |
|-------|---------------|
| `ofm-core` | Player model (30+ attributes, personality, contract, career stats, hidden potential & uncertainty), Club, Manager, Competition, Fixture, Vec2/Vec3 math, `DeterministicRng`, `MatchEvent`. |
| `ofm-tactics` | Formations (`4-4-2`, `4-3-3`, `4-2-3-1`, `3-5-2`, `4-1-4-1`, `5-3-2`, `3-4-3`), 15+ player roles with concrete in/out-of-possession spatial & behavioral modifiers, team instructions (mentality, defensive line, pressing, width, directness, tempo, transitions). |
| `ofm-match` | Fixed-timestep (`dt = 0.1s`) 2D spatial simulation of 22 players + 3D ball physics, offside detection, set pieces (kickoff, throw-in, goal kick, corner, free kick, penalty), stamina/fatigue, fouls/cards, live substitutions, live tactical changes, and tick snapshot emission. |
| `ofm-analytics` | Strictly event-derived statistics: calibrated logistic xG model, xA, possession ticks, passing accuracy, progressive passes, key passes, tackles, interceptions, recoveries, PPDA, and 1.0–10.0 match ratings. |
| `ofm-ai` | AI manager profiles (philosophy, preferred formations, risk tolerance, youth/transfer preference), lineup selection, tactical selection, in-match tactical adjustments & substitutions, transfer target evaluation & contract renewal decisions. |
| `ofm-world` | Career game state (`WorldState`), double round-robin fixture generator, league table with tie-breakers (points, GD, GF, head-to-head), financial ledger, transfer market engine (dynamic valuation, negotiation, loans, free agents), monthly player development & injury recovery. |
| `ofm-persistence` | JSON data pack loader/validator and SQLite (`rusqlite` bundled) career save/load repository with schema versioning and save slot metadata. |
| `ofm-cli` | Headless match runner, batch simulation benchmark tool (N matches with CSV/JSON analytics output), and tactical A/B comparison harness. |
| `ofm-bridge` | Stateful local TCP JSON-RPC server managing active career session, live step-by-step match session, and save/load requests for Godot. |

---

## 5. Bridge Protocol Summary

Line-delimited JSON requests (`{"id": 1, "method": "...", "params": {...}}`) and responses (`{"id": 1, "result": ...}` or `{"id": 1, "error": ...}`):

- **Career Lifecycle**: `ping`, `list_data_packs`, `list_saves`, `new_career`, `load_career`, `save_career`, `delete_save`
- **World Inspection**: `get_dashboard`, `get_club_info`, `get_squad`, `get_player_profile`, `get_tactics`, `set_tactics`, `set_lineup`, `get_league_table`, `get_fixtures`, `get_transfer_market`, `make_transfer_offer`, `renew_contract`, `advance_day`
- **Live Match Session**: `start_next_match`, `match_step` (advances N simulation ticks, returns interpolated snapshot + newly generated events/commentary), `match_set_tactics`, `match_make_substitution`, `match_get_stats`, `match_finish` (commits match result, updates table, stats, development, AI fixtures on same matchday)
