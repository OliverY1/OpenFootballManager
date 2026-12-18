# Open Football Manager (v0.1.0)

An ambitious, open-source, evidence-based football management simulation built with a **deterministic Rust spatial match engine**, a **Godot 4 2D desktop client**, **SQLite persistence**, **JSON modding data packs**, and a **Python scientific calibration suite**.

> **Philosophy**: Realism over superficial feature count. Every match outcome emerges from 22 independently simulated players and 3D ball physics; every statistic (including xG, xA, progressive passes, and PPDA) is computed strictly from simulated match events; and every run is deterministic and reproducible from its seed.

---

## Key Features (v0.1.0 — Initial Playable Foundation)

- **Continuous Live 2D Spatial Match Engine (`ofm-match`)**:
  - 22 independent player agents with acceleration, top speed, turning inertia, facing orientation, stamina/fatigue curves, and attribute-driven utility decision-making.
  - 3D ball physics with grass rolling friction, parabolic lofted trajectories, aerodynamic drag, turf bounce restitution, shot blocks, deflections, goalkeeper diving saves/parries, and woodwork collisions.
  - Complete football rules: kickoffs, throw-ins, goal kicks, corners, direct & indirect free kicks (with defensive walls), penalty kicks, offside detection at pass release, fouls, yellow/red cards, live substitutions (up to 5), and dynamic stoppage time.
- **Observable Tactical Engine (`ofm-tactics`)**:
  - 7 formations (`4-3-3`, `4-2-3-1`, `4-4-2`, `3-5-2`, `4-1-4-1`, `5-3-2`, `3-4-3`) and 18 functional player roles (`SweeperKeeper`, `BallPlayingDefender`, `InvertedFullBack`, `WingBack`, `DeepLyingPlaymaker`, `BoxToBox`, `Mezzala`, `InsideForward`, `TargetForward`, `DeepLyingForward`, etc.).
  - Team instructions (Mentality, Defensive Line, Pressing Intensity, Playing Width, Passing Directness, Tempo, Counter-Attack, Play Out From Back, Offside Trap) that measurably alter pitch geometry, pressing PPDA, passing distance, and fatigue.
- **Comprehensive Player & World Model (`ofm-core`, `ofm-world`, `ofm-ai`)**:
  - 16 fictional clubs and 424 unique players (including 24 free agents) in the data-driven *Valoria Premier League* (`data/default_world/`).
  - 28 individual Technical, Physical, and Mental attributes (1–20 scale), Personality traits, uncertain hidden potential revealed via noisy scouting estimates, contracts, market valuations, monthly development, and finances.
  - AI managers with distinct philosophies who pick squads, adapt tactics to opponents/venues, make in-match substitutions/adjustments, and evaluate transfer/loan offers based on squad depth and club finances.
- **Evidence-Based Football Analytics (`ofm-analytics`)**:
  - Calibrated logistic Expected Goals (xG), Expected Assists (xA), possession ticks, pass completion, progressive passes, key passes, tackles, interceptions, recoveries, PPDA, average defensive line height, and event-derived 1.0–10.0 match ratings.
- **Godot 4 Desktop Management Client (`client/`)**:
  - Live 60 FPS interpolated 2D pitch with zoom modes, stamina arcs, tactical shape lines, 3D ball height shadow, live commentary, live stats, live touchline tactics, and live substitutions.
  - Full management loop: Start/Load Career, Dashboard, Squad, Player Profiles (with 3-column attributes & contract renewals), Visual Tactics Board, League Table, Fixtures, Transfer Market, Club Info, and SQLite Save/Load.

---

## Prerequisites

- **Rust** (`1.78+`, `cargo` & `rustc`) — [rustup.rs](https://rustup.rs/)
- **Godot 4** (`4.3+` Standard) — [godotengine.org](https://godotengine.org/download)
- **Python 3.10+** with `numpy` (optional, for running the scientific calibration benchmark & data generator)

SQLite is compiled directly into the Rust binary via `rusqlite`'s `bundled` feature — no system SQLite installation is required.

---

## Quick Start

### 1. Build the Rust Simulation Engine & Bridge

```bash
chmod +x scripts/*.sh
./scripts/build.sh
```

### 2. Launch the Godot 4 Game Client

```bash
./scripts/run_game.sh
```

*(If Godot 4 is installed outside your `PATH`, pass `GODOT_BIN=/path/to/Godot_v4.x_linux.x86_64 ./scripts/run_game.sh` or open `client/project.godot` directly in the Godot 4 Editor and press **F5**.)*

The Godot client automatically spawns and manages the compiled `ofm-bridge` process on `127.0.0.1:47890`.

### 3. Run Automated Tests & Scientific Calibration Benchmark

```bash
./scripts/run_validation.sh 100
```

This runs all Rust workspace unit tests, builds release binaries, simulates 100 full 90-minute 2D spatial matches + 40 tactical A/B experiment matches, and checks simulated football metrics against real European top-5 league reference bands.

---

## Project Structure

```text
OpenFootballManager/
├── Cargo.toml                 # Rust workspace root (9 modular crates)
├── data/default_world/        # Moddable JSON world data pack (world, clubs, players)
├── docs/                      # Architecture, simulation math, data schema & roadmap
├── engine/
│   ├── ofm-core/              # Entities, attributes, math, events, ChaCha8 RNG
│   ├── ofm-tactics/           # Formations, 18 behavioral roles, team instructions
│   ├── ofm-analytics/         # Calibrated logistic xG, xA, PPDA, match ratings
│   ├── ofm-match/             # Continuous 2D spatial match engine (22 agents + 3D ball)
│   ├── ofm-ai/                # AI managers (lineups, tactics, live subs, transfers)
│   ├── ofm-world/             # Career state, schedule, table, transfers, development
│   ├── ofm-persistence/       # JSON pack loader & SQLite career save/load
│   ├── ofm-cli/               # Headless batch simulator & tactical A/B runner
│   └── ofm-bridge/            # Local TCP JSON-RPC server bridging Rust <-> Godot
├── client/                    # Godot 4 desktop client (scenes, scripts, 2D pitch renderer)
├── research/                  # Python world generator & scientific validation suite
└── scripts/                   # build.sh, run_game.sh, run_validation.sh
```

---

## Documentation

- [Technical Architecture & Bridge Protocol](docs/ARCHITECTURE.md)
- [Simulation Physics, xG Model & Known v0.1.0 Limitations](docs/SIMULATION_MODEL.md)
- [JSON Modding Schema & SQLite Save Format](docs/DATA_SCHEMA.md)
- [Project Roadmap](docs/ROADMAP.md)
- [Contributing Guidelines](CONTRIBUTING.md)
- [Changelog](CHANGELOG.md)

---

## License

Released under the [MIT License](LICENSE). Third-party Rust crates (`serde`, `rand`, `rand_chacha`, `rusqlite`, `chrono`, `thiserror`) are permissively licensed under MIT / Apache-2.0 / Public Domain (SQLite). All fictional clubs, players, and procedural graphics in v0.1.0 are original and free of third-party trademarked assets.
