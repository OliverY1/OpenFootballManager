<p align="center">
  <img src="assets/logo.png" alt="Open Football Manager Logo" width="128" height="128" />
</p>

<h1 align="center">Open Football Manager</h1>

<p align="center">
  <strong>v1.2.0</strong> — An open-source, deterministic, evidence-based football management simulation built with a <strong>9-crate Rust spatial match engine</strong>, an <strong>Electron + React 19 + High-DPI 2.5D Canvas desktop client</strong>, <strong>SQLite persistence</strong>, <strong>JSON modding data packs</strong>, and a <strong>Python scientific calibration suite</strong>.
</p>

---

> **Core Philosophy**: Football realism over superficial feature count. Every match outcome emerges from 22 independently simulated players and 3D Magnus ball physics; every statistic (xG, xA, Pass Networks, 12×8 Heatmaps, Field Tilt, PPDA, match ratings) is derived strictly from simulated match events; and every match or multi-season career is 100% deterministic and reproducible from its seed.

---

## Highlights (v1.2.0)

### Live 2.5D Spatial Match Engine (`ofm-match`, `ofm-tactics`)
- **22 Autonomous Players & 3D Ball Physics**: Continuous 10 Hz physics (`dt = 0.1s`, `150` ticks per match minute — 15 real seconds = 1 game minute at true `1x` speed, with `1x`–`32x` playback speeds), acceleration/deceleration, turning inertia, stamina/fatigue curves, 3D Magnus curve/spin, wind drift, pitch surface wetness, and collision ordering that evaluates goalkeeper dives and blocks before goal-line checks.
- **Tactical Intelligence**: 7 formations (`4-3-3`, `4-2-3-1`, `4-4-2`, `3-5-2`, `4-1-4-1`, `5-3-2`, `3-4-3`), asymmetric In-Possession vs Out-of-Possession shapes, 18 behavioral roles (`SweeperKeeper`, `InvertedFullBack`, `BallPlayingDefender`, `DeepLyingPlaymaker`, `Mezzala`, `InsideForward`, `TargetForward`, etc.), Opposition Instructions, Set-Piece routines, and `offside_trap`.
- **Broadcast Presentation & Optional Stadium Audio**: Toggleable **2.5D Stadium** vs **2D Top-Down** perspective with stadium surrounds, floodlights, LED hoardings, dugouts, running stride kinematics, Highlight Modes (Full / Extended / Key), instant 0.65× goal replays, touchline team talks, live substitutions, and an optional zero-asset **Web Audio API** stadium soundscape (muted by default, toggleable in-match with synthesized stadium reverb, organic crowd ambience, and speed-aware SFX).
- **Full Football Rules**: Kickoffs, throw-ins, goal kicks, corners, free kicks with 4-man walls, penalties, offside detection at pass release, fouls, yellow/red cards, dynamic stoppage time, knockout **Extra Time**, and attribute-driven **Penalty Shootouts**.

### Deep Football Management World (`ofm-world`, `ofm-ai`, `ofm-analytics`)
- **2-Tier Pyramid & Domestic Cup**: 32 fictional clubs and 824 players across the *Valoria Premier League* (Tier 1) and *Valoria Championship* (Tier 2) with active promotion/relegation, transitive mini-league head-to-head tie-breakers, parallelized matchday simulation, and the 32-club single-elimination *Valoria FA Cup*.
- **Transfers, Scouting & Finances / FFP**: Summer & Winter transfer windows, autonomous AI transfer market & incoming bids for your players, fog-of-war scouting assignments narrowing CA/PA ranges, chronological club financial ledger, FFP compliance checks, and zero-sum 52-week Transfer ↔ Wage budget reallocation.
- **Training, Medical Center & Dressing Room Dynamics**: Weekly team focus & workload intensity schedules, per-player individual development focuses, live injury risk modeling with Medical Rest toggling, annual Youth Academy intakes, veteran retirement, squad hierarchy, and interactive Team Meetings.
- **Career Progression, Boardroom, Awards & Media Desk**: Coaching licences (`National C → Continental Pro`), Board Confidence & Boardroom Requests, autonomous AI managerial sackings/appointments & live **Job Centre**, evidence-based Season Awards & Best XI, Assistant Manager Pre-Match Briefing, and data-grounded Press Conferences.
- **Pro Data Hub**: Interactive SVG **Pass Networks**, **12×8 Possession Heatmaps**, **Field Tilt %**, **Match Shot Maps**, and **League Quadrant Scatter Plots** (*xG vs xGA* and *Possession vs PPDA*).

### Persistence, Cloud Saves, Modding SDK & Desktop Ergonomics (`ofm-persistence`, `ofm-cli`, `app/`)
- **Local SQLite & Google Drive Cloud Saves**: Choose between saving locally (`saves/<slot>.db` with `PRAGMA wal_checkpoint(TRUNCATE)` and automatic 3-slot `.bak1`–`.bak3` backup rotation) or syncing directly to your **Google Drive** (`OpenFootballManager/` folder via OAuth 2.0 PKCE + Drive API v3, minimal `drive.file` scope). Switch between **Local** and **Google Drive** saves right from the Save dialog and Start Screen.
- **JSON Modding SDK**: Drop custom worlds into `data/<pack_id>/`, validate all 33 player attributes, squad depths, and hex colors via `ofm-cli validate-pack`, and select packs directly from the Start Screen ([docs/MODDING.md](docs/MODDING.md)).
- **Keyboard Shortcuts**: `1`–`9` tab navigation, `Ctrl+S` Save Career dialog, `Space` live match Play/Pause, `?` Shortcuts dialog.

---

## Scientific Calibration (Verified)

Validated via `python3 research/validate_simulation.py --matches 1000 --strict` (all bands, invariants and tactical A/B checks pass, also in CI) and a **10,000-match benchmark** ([docs/CALIBRATION_10K_REPORT.md](docs/CALIBRATION_10K_REPORT.md)):

| Metric | Simulated (v1.2.0, 10,000 matches) | Target Band | Real Top-5 Ref | Status |
|--------|-------------------:|------------:|---------------:|:------:|
| Goals / match | **2.88** | [2.40, 3.60] | 2.75 | PASS |
| xG / match (Goals/xG) | **2.92 (0.99)** | [0.80, 1.10] | 2.75 (1.00) | PASS |
| Shots / match | **25.0** | [20, 30] | 24.5 | PASS |
| Shots on target % | **34.9%** | [29%, 40%] | 34% | PASS |
| Shot conversion % | **11.5%** | [9.0%, 14.5%] | 11.2% | PASS |
| Pass accuracy % | **77.6%** | [75%, 86%] | 81% | PASS |
| Dribble success % | **48.4%** | [40%, 60%] | 52% | PASS |
| Draw rate % | **21.1%** | [14%, 32%] | 25% | PASS |
| Home / Draw / Away | **43% / 21% / 36%** | Home > Away | 44% / 25% / 31% | PASS |
| Red cards / match | **0.12** | — | 0.18 | OK |

Event volumes such as corners, fouls and clearances are about half of real football, because each match minute simulates 15 seconds of play; see the report.

---

## Prerequisites

- **Rust** (`1.78+`, `cargo` & `rustc`) — [rustup.rs](https://rustup.rs/)
- **Node.js** (`20+` & `npm`) — for the Electron + React 19 desktop client (`app/`)
- **Python 3.10+** with `numpy` *(optional, for running the scientific calibration & E2E suites)*

SQLite is bundled directly into the Rust binary via `rusqlite` — no system SQLite installation is required.

---

## Quick Start

### Option A: Download the Desktop App

Prebuilt apps are on the [GitHub Releases](https://github.com/OliverY1/OpenFootballManager/releases) page. Each one bundles the Rust simulation engine, world data, and desktop client, so you don't need Rust or Node.js.

| Platform | Latest build |
|---|---|
| Linux (x64) | [v1.2.0](https://github.com/OliverY1/OpenFootballManager/releases/tag/v1.2.0) |
| macOS, Windows | [v1.0.0](https://github.com/OliverY1/OpenFootballManager/releases/tag/v1.0.0) (v1.2.0 builds coming) |

#### macOS (`.dmg`)

Download the installer for your Mac:
- **Apple Silicon (M1 and later)**: `Open-Football-Manager-1.0.0-mac-arm64.dmg`
- **Intel**: `Open-Football-Manager-1.0.0-mac-x64.dmg`

Open the `.dmg` and drag **Open Football Manager** into **Applications**. Requires macOS 11 Big Sur or later.

The app is ad-hoc signed but not notarized by Apple, so the first launch is blocked. To allow it, open **System Settings → Privacy & Security** and click **Open Anyway** next to the Open Football Manager message. Or run this once in Terminal:

```bash
xattr -dr com.apple.quarantine "/Applications/Open Football Manager.app"
```

Saves and preferences are stored in `~/Library/Application Support/Open Football Manager/saves/` (or your chosen Google Drive folder).

#### Windows (`.exe`)

Download one of these (64-bit Windows 10 or 11):
- **Installer**: `Open-Football-Manager-1.0.0-windows-x64-setup.exe` adds Start menu and desktop shortcuts and an uninstaller.
- **Portable**: `Open-Football-Manager-1.0.0-windows-x64-portable.exe` runs without installing.

The app is not code-signed, so Windows SmartScreen may show **"Windows protected your PC"** the first time. Click **More info → Run anyway**.

Saves and preferences are stored in `%APPDATA%\Open Football Manager\saves\` (or your chosen Google Drive folder). Uninstalling keeps your saves.

#### Linux (`.AppImage` or `.tar.gz`)

For 64-bit Linux (built on Ubuntu 22.04; works on most current distributions). Download one of these from the v1.2.0 release:

- **AppImage**: `Open-Football-Manager-1.2.0-linux-x86_64.AppImage`, a single file that runs without installing:

  ```bash
  chmod +x Open-Football-Manager-1.2.0-linux-x86_64.AppImage
  ./Open-Football-Manager-1.2.0-linux-x86_64.AppImage
  ```

  AppImages need FUSE 2. If it doesn't start, install it (`sudo apt install libfuse2t64` on Ubuntu 24.04, `libfuse2` on 22.04) or run it with `--appimage-extract-and-run`.

- **Tarball**: `Open-Football-Manager-1.2.0-linux-x64.tar.gz`, no FUSE needed:

  ```bash
  tar -xzf Open-Football-Manager-1.2.0-linux-x64.tar.gz
  ./Open-Football-Manager-1.2.0-linux-x64/open-football-manager-app
  ```

On systems that restrict Chromium's sandbox (for example Ubuntu 24.04), the app starts without it automatically.

Saves and preferences are stored in `~/.config/Open Football Manager/saves/` (or your chosen Google Drive folder).

### Option B: Build from Source

#### 1. Build the Rust Engine & Desktop Client

```bash
chmod +x scripts/*.sh
./scripts/build.sh
cd app && npm install && npm run build && cd ..
```

#### 2. Launch Open Football Manager

```bash
./scripts/run_game.sh
```

Or build your own standalone app:

```bash
./scripts/package_linux.sh   # Linux .AppImage + .tar.gz (run on Linux)
./scripts/package_mac.sh     # macOS arm64 + x64 .dmg (run on macOS; needs rustup)
```

On Windows, in PowerShell:

```powershell
.\scripts\package_windows.ps1   # Windows x64 setup .exe + portable .exe
```

Pushing a `v*` tag also builds the macOS and Windows apps on GitHub Actions ([`release.yml`](.github/workflows/release.yml)) and attaches them to the release.

The Electron desktop app automatically spawns and supervises the compiled Rust `ofm-bridge` engine on `127.0.0.1:47890` (override with `OFM_BRIDGE_PORT=<port>`).

### Optional: Enable Google Drive Cloud Saves

On first launch (or anytime via **Settings**), select **Google Drive** and choose either:
- **Google Drive for desktop folder** *(no Google Cloud setup)*: Click **Use Detected Drive** or **Choose Folder...** to point at your Google Drive for desktop or GNOME Online Accounts folder.
- **Sign in with Google** (browser sign-in, `drive.file` scope only, so the game can only see files it created):
  - If the build includes a Google key (see below), just click **Sign in with Google**.
  - Otherwise the game walks you through creating your own free key: turn on the [Google Drive API](https://console.cloud.google.com/apis/library/drive.googleapis.com), add your Google account as a **Test user** under [Google Auth Platform → Audience](https://console.cloud.google.com/auth/audience), create an OAuth client of type **Desktop app** under [Credentials](https://console.cloud.google.com/apis/credentials), and paste its **Client ID and Client Secret** (both are required).
  - While your Google Cloud app is in **Testing**, Google ends sign-ins after 7 days and the game asks you to sign in again. Set the publishing status to **In production** to avoid that.

Sign-in tokens are stored locally in `saves/.gdrive_auth.json` with `0600` permissions. Loading a Drive save that is older than your local save of the same name asks before replacing it, and keeps the local copy as `.bak1`.

**Bundling a Google key into release builds:** create a Desktop app OAuth client in your own Google Cloud project (Drive API on, consent screen **In production**), then set the repository secrets `OFM_GDRIVE_CLIENT_ID` and `OFM_GDRIVE_CLIENT_SECRET`. The release workflow writes them into the app at build time (`app/scripts/write-gdrive-client.cjs`); for local builds, export the same environment variables before `npm run dist:*`. Players can still switch to their own key in the app.

### 3. Run Tests, E2E & Calibration Validation

```bash
cargo test --workspace
python3 research/test_bridge_e2e.py
python3 research/validate_simulation.py --matches 100 --strict
./target/release/ofm-cli soak --seasons 2 --pack data/default_world --seed 2026
```

---

## Project Structure

```text
OpenFootballManager/
├── Cargo.toml                 # Rust workspace root (9 modular crates, v1.2.0)
├── assets/logo.png            # Official Open Football Manager emblem (512×512)
├── data/default_world/        # Moddable 32-club / 824-player JSON world data pack
├── docs/                      # Architecture, simulation model, schema, modding & 10k report
├── engine/
│   ├── ofm-core/              # Entities, 33 attributes, Vec2/Vec3 math, ChaCha8 RNG, events
│   ├── ofm-tactics/           # 7 formations, dual-phase shapes, 18 roles, instructions
│   ├── ofm-analytics/         # Calibrated logistic xG, xA, PPDA, pass networks, 12×8 heatmaps
│   ├── ofm-match/             # Continuous 2D/3D spatial match engine (22 agents + ball)
│   ├── ofm-ai/                # AI managers (lineups, tactics, live subs/shouts, transfers)
│   ├── ofm-world/             # Career state, pyramid, FA Cup, FFP, training, dynamics, media
│   ├── ofm-persistence/       # JSON pack validator & SQLite save/load with rolling backups
│   ├── ofm-cli/               # Parallel headless benchmark, soak test & pack validator CLI
│   └── ofm-bridge/            # Local HTTP/TCP JSON-RPC server bridging Rust <-> Electron
├── app/                       # Electron 35 + React 19 + TypeScript + Tailwind v4 client
├── client/                    # Legacy Godot 4 client (optional via ./scripts/run_game.sh --godot)
├── research/                  # Python world generator, E2E bridge tests & calibration suite
└── scripts/                   # build.sh, run_game.sh, run_validation.sh
```

---

## Documentation

- [Technical Architecture & Bridge Protocol](docs/ARCHITECTURE.md)
- [Simulation Physics, xG Model & Calibration](docs/SIMULATION_MODEL.md)
- [10,000-Match Monte Carlo Calibration Report](docs/CALIBRATION_10K_REPORT.md)
- [Data Schema & SQLite Save Format](docs/DATA_SCHEMA.md)
- [Modding SDK & Data Pack Guide](docs/MODDING.md)
- [Version History & Roadmap](docs/ROADMAP.md)
- [Contributing Guidelines](CONTRIBUTING.md)
- [Changelog](CHANGELOG.md)

---

## License

Released under the [MIT License](LICENSE). Third-party Rust and JavaScript dependencies are permissively licensed under MIT / Apache-2.0 / Public Domain (SQLite). All fictional clubs, players, procedural audio, and graphics are original and free of third-party trademarked assets.
