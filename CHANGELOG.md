# Changelog

All notable changes to Open Football Manager are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.2.0] - 2026-12-18

Season, economy and match-engine accuracy (roadmap v1.1 and v1.2), plus fixes for the findings of the v1.0.1 playtest (`docs/playtest/`). First Linux release.

### Added
- **Linux desktop app**: x64 AppImage and `.tar.gz`, built on Ubuntu 22.04 and smoke-tested in CI. A launcher turns off Chromium's sandbox only on systems that block it, such as Ubuntu 24.04 with AppArmor user-namespace restrictions; otherwise the app would not start there.
- **Selling players**: you can transfer-list or loan-list your own players, offer them to clubs (bids arrive when a club can afford them), and release them for a severance payment. You must keep at least 15 players and a goalkeeper. AI clubs bid for listed players and make loan offers. Incoming bids show whether they are loans, with the proposed wage. Senior players starved of minutes may ask to be transfer-listed.
- **Squad limit**: clubs can register at most 32 players. Buying a player or signing a free agent beyond that is refused with an explanation.
- **Saved careers**: rename and delete saves from the start screen. Long save names no longer break the table, and names made only of spaces are refused.
- **Scouting database**: pages through every player instead of the top 60. Sortable columns (name, club, age, knowledge, ability, potential, value), search by club or nationality, and filters for league, free agents, maximum value and maximum age. Clubs in the Competitions screen open their squads, and their players open dossiers.
- **Kick-off check**: a warning before kick-off if an outfield player is in goal or a goalkeeper is in an outfield slot. Tactics also warns when you make that change and only offers goalkeeper roles in goal.

### Fixed
- **Fog of war**: a dossier of a player you haven't fully scouted shows estimated ranges, not exact ability and attributes. Fully scouted players show exact ability in the scouting database. Opening a dossier keeps the sidebar on the screen you came from.
- **Transfer market**: player values now fit club budgets in both tiers, so AI clubs trade with each other (about 30 transfers a season) and bid for your players.
- **Rapid clicks**: quick changes in Tactics (including formation changes), Training & Medical and live touchline instructions no longer overwrite each other.
- **Match commentary and screens**: no more "X finds X!" passes or crosses to oneself, no "is underway" before kick-off, no "GOAL — GOAL!", and half-time shows 45:00. The shot map shows both halves attacking the same goal. The xG timeline only extends to 120' when a match goes to extra time. The automatic bench takes at most one spare goalkeeper. Out-of-possession slots use the right labels.
- **Calendar and finances in cup weeks**: the date no longer jumps past a midweek cup tie, the header shows the cup round when it is next, Data Hub labels cup ties as cup ties, and gate receipts and cup prize money are booked on the match date.
- **Matchday 1 oddities**: before any games are played, alphabetical table order no longer puts managers under pressure, fills Manager of the Season or prompts "upset" questions. Newly appointed managers get a grace period. Tier-2 clubs aim to "Win Promotion" instead of "Qualify for Continental Competition", in board reports and press questions too.
- **Head coach rating**: your coaching licence goes with you when you change clubs.
- **Squad fitness and injuries**: unused players lose match sharpness, and training injuries can happen in shorter weeks.
- **Board and finances**: board finance confidence follows the club balance instead of sticking at one value. Facility upgrades cost less in tier 2. Clubs in debt must trim their wage bill each season, so debts stay small.
- **Layout**: the Home screen scrolls instead of clipping the financial summary at 1180×740. Search icons no longer cover the placeholder text. Tactics buttons fit, toasts wrap and clear when you change screens, the press conference button stays visible, the Manager Profile dialog closes with Escape, and award lines read "1 assist" and "1 app".
- **Contract offers**: offers default to at least the current contract length, and shortening a contract needs a confirmation.
- **CI**: the simulation check runs 1,000 matches, and the tempo test uses 24 matches, so neither fails by chance on Linux.
- **CI build**: the season rollover didn't compile after the cup-bye change, and with a non-power-of-two club count it also dropped the clubs that get a first-round bye.
- **Home and away runs**: the second half of the season now starts from first-half round 2, so no club plays more than two home or two away games in a row, at any league size (the halfway point used to give some clubs three).
- **Season economy** (S4, S7):
  - Renewals now pay the market rate for a player's current ability. Before, they added 4% to the old wage, so academy graduates who became stars stayed on their youth wages.
  - AI clubs only renew players they can afford within their wage budget.
  - Every season the board sets each club's wage budget from expected revenue and its transfer budget from cash in the bank, so budgets recover after a good season and dry up in debt.
  - Operating costs were lowered (clubs lost about $100M a season between them), and AI clubs with large cash piles reinvest part of the surplus in facilities. Over an 8-season soak, money now grows a few percent a year, and clubs stay within their wage budgets.
- **Free agents** (S13): players unsigned for a full season leave the game, so the free-agent pool stays at 40–80 players instead of growing every year.
- **Sacked managers** (S14): AI clubs whose manager was sacked late in the season appoint a new one at season end instead of silently keeping the old one.
- **Board expectations** (S15): they are now set every season from the club's reputation rank in its league, so promoted and relegated clubs get sensible targets.
- **Match statistics** (M1–M7):
  - Failed dribbles are counted (dribble success was always 100%).
  - Loose-ball recoveries are counted (they were almost always 0).
  - Defenders head aerial balls clear in their own third and clear first-time under pressure, so clearances are counted.
  - Only passes cut out while moving count as interceptions (about 47 per team before).
  - A shot is on target only if its actual flight path, including swerve and wind, would score. Keepers only save, and are only credited with, shots that were going in, so saves can no longer exceed the opponent's shots on target.
  - Goals from deflections or passes log a shot.
  - Offside passes, and passes collected again by their own kicker, count as unsuccessful passes.
- **Passing**: the intended receiver now runs to meet a pass, and the passer no longer chases his own pass. That chase used to account for about a third of all "completed" passes. A set-piece taker can no longer collect his own kick.
- **Match rules** (M8–M13):
  - A penalty awarded at the end of a half is taken before the whistle.
  - Offside is judged on rebounds off the keeper, a block or the woodwork.
  - Keepers handle the ball only inside their own box and not from a teammate's back-pass. Elsewhere they play it with their feet and can be tackled.
  - Live tactics changes keep substitutions and respect which player is in which slot.
  - A team without eleven fit players is completed with trialists instead of crashing the engine.
  - A coin toss decides who kicks first in a shootout. Keepers can take a kick, and the side with more players reduces its list to match.
  - Stamina recovery no longer lowers fresh players to 95%.
  - "Show onto weaker foot" uses the carrier's actual preferred foot.

### Changed
- **Match engine calibration** (M15–M17), measured over 1,000 matches:
  - Goals per match: 2.8.
  - Goals per xG: 0.96 (the xG model was recalibrated; players shoot as often as before).
  - Pass accuracy: 78%.
  - Dribble success: 48%.
  - Evenly matched games end 44% home win / 28% draw / 28% away win.
  - Last-place clubs usually get 9–14 points from 30 games (was 4–12), and the gap stays stable over a 10-season run.
- **Calibration check** (M19): `research/validate_simulation.py` uses tighter bands, checks interceptions, clearances, recoveries, dribble success and goals per xG, and fails on impossible statistics (saves above the opponent's shots on target, dribbles won above attempts, possession not adding up to 100%). The tactical A/B checks run 100 matches each, so the strong-versus-weak check no longer fails by chance.
- `ofm-cli benchmark` reports interceptions, clearances, recoveries, dribbles, saves and invariant violations. `ofm-cli soak` reports total money, clubs over their wage budget, free agents, transfers per season, the wage bill and champion and last-place points.

## [1.0.1] - 2026-12-18

### Added
- **Autosave & Save-on-Quit (`App.tsx`, `StartScreen.tsx`, `app/electron/main.cjs`, `preload.cjs`)**:
  - Tracks the active save slot across new and loaded careers, displays it in the top header, pre-fills the Save dialog, and autosaves automatically on career creation, after every match (`Continue & Save`), after season rollover, on club switches, when returning to the Main Menu, and on window close / app quit (`Cmd+Q` / `Alt+F4`).
- **Engine Launch Token, Bridge Supervision & Non-Blocking Concurrency (`ofm-bridge`, `main.cjs`, `api.ts`)**:
  - Generates a fresh 256-bit random token per launch passed via `OFM_BRIDGE_TOKEN` / `X-OFM-Token` and removes wildcard CORS (`Access-Control-Allow-Origin: *`), returning `401 Unauthorized` to cross-origin or unauthenticated requests.
  - Spawns a dedicated `ofm-bridge` instance on an OS-assigned port (`--port 0`, parsing `OFM_BRIDGE_READY port=N`) instead of reusing arbitrary listeners on port `47890`, and detects unexpected bridge exits with a one-click **Restart Engine** prompt that restores the last autosave.
  - Moves HTTP connection reading onto bounded worker threads with a 1-second initial read timeout feeding the single-threaded engine via an `mpsc` channel so idle or malformed sockets cannot stall the game.
- **macOS Desktop App (`.dmg`)**: Ad-hoc signed installers for Apple Silicon (`arm64`) and Intel (`x64`), requiring macOS 11+. They bundle a universal `ofm-bridge` engine binary and the default world data. Build locally with `scripts/package_mac.sh` (`npm run dist:mac`).
- **Windows Desktop App (`.exe`)**: x64 NSIS installer (Start menu and desktop shortcuts, uninstaller that keeps saves) and a portable `.exe`, for Windows 10/11. `ofm-bridge.exe` links the C runtime statically, so the Visual C++ Redistributable is not needed. Build locally with `scripts/package_windows.ps1` (`npm run dist:win`).
- **Release Workflow (`.github/workflows/release.yml`)**: Builds the macOS `.dmg` and Windows `.exe` apps on GitHub Actions, runs the engine tests on Windows, smoke-tests the packaged apps, and attaches them to the GitHub Release on `v*` tag pushes. It can also be run manually for an existing tag and a chosen platform.

### Fixed
- **Save Listing, Schema Check & Canonical Slot Naming (`ofm-persistence`, `ofm-bridge`, `App.tsx`)**:
  - `list_saves` now skips stray `.db` files without a valid snapshot and `load_career` safely resolves both sanitized and user-renamed single-component filenames (e.g. `my career (1).db`). `save_career` returns the canonical sanitized `slot_name` so the save toast and active slot always match the file on disk.
  - `load_career` validates `schema_version` and refuses saves created by newer incompatible versions with a clear error message.
- **Unicode Manager Names & Mid-Season Rollover Guard (`ofm-world`, `ofm-bridge`)**:
  - Manager name and nationality length checks now count Unicode characters (`chars().count()`) instead of UTF-8 bytes so Cyrillic, CJK, and accented names up to 48 characters are preserved.
  - `advance_season` / `advance_to_next_season` now rejects mid-season calls while the user still has scheduled fixtures remaining.
- **CI Workflow (`.github/workflows/ci.yml`)**: Added `actions/setup-python`, `numpy` installation, and `research/test_bridge_e2e.py` (including token/CORS/concurrency/autosave checks) so CI passes on every push.
- The engine process no longer opens a console window on Windows (`windowsHide`).
- `electron-builder` no longer tries to publish on its own when run in CI (`--publish never`).
- **Google Drive save setup overhaul** (`app/electron/gdrive.cjs`, `GoogleDriveConnectCard.tsx`):
  - Optional built-in Google key for release builds (`OFM_GDRIVE_CLIENT_ID`/`OFM_GDRIVE_CLIENT_SECRET` repository secrets), so players can just click **Sign in with Google**. Players can still use their own key, change it, or remove it.
  - Step-by-step setup with direct links to the Drive API, test users and Credentials pages in Google Cloud Console.
  - Expired or revoked sign-ins (Google ends them after 7 days in Testing mode) now sign the player out with an explanation, instead of staying "Signed in" while every save fails.
  - Sign-in now catches an unticked Drive permission, a disabled Drive API and "Access blocked" (test users) with clear messages. Errors no longer show Electron's `Error invoking remote method` prefix.
  - Uploads use resumable uploads, so saves over 5 MB work. A failed check for an existing Drive copy no longer creates a duplicate, and a failed upload says the career was still saved locally.
  - Loading a Drive save that is older than the local save asks before replacing it. Replaced saves go through the normal `.bak1`–`.bak3` rotation, and stale `-wal`/`-shm` files are removed.
  - Drive listing errors show in the Saved Careers panel instead of looking like "no saves". Listing handles more than 100 files and shows one entry per save. A missing Google Drive for desktop folder is reported.
- **Google Drive sign-in**: Google requires the Client Secret for Desktop App OAuth clients, so the setup form now requires it (it was marked optional, causing `client_secret is missing.`). A missing or rejected Client ID/Secret now reopens the setup form instead of failing on every sign-in attempt.

## [1.0.0] - 2026-12-18

### Added
- **Official Open Football Manager Logo & Branding**: Added `assets/logo.png`, `app/public/logo.png`, and `app/electron/icon.png` wired into the Electron desktop window icon, HTML favicon, Start Screen masthead, sidebar footer, and README.
- **First-Time Manager & Save Storage Setup (`FirstTimeSetupView.tsx`, `PreferencesDialog.tsx`)**: On first launch, players create their Manager Identity (name, nationality, preferred formation — applied directly to new careers) and choose their default save location (**Local Storage** vs **Google Drive**), changeable anytime via the Start Screen or in-game Settings modal.
- **Local vs Google Drive Cloud Save & Load (`app/electron/gdrive.cjs`, `preload.cjs`, `GoogleDriveConnectCard.tsx`)**: Players can save/load locally (`saves/*.db`) or sync to Google Drive via **Sign in with Google** (opens system browser with OAuth 2.0 PKCE, live cancel button, and automatic return focus to the game window) or via a **synced Google Drive folder** (auto-detected Google Drive Desktop / GVFS mount or native OS folder picker).
- **Complete v1.0.0 Documentation Suite**: Updated [README.md](README.md), [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), [docs/SIMULATION_MODEL.md](docs/SIMULATION_MODEL.md), [docs/DATA_SCHEMA.md](docs/DATA_SCHEMA.md), and [docs/ROADMAP.md](docs/ROADMAP.md) to reflect the complete Electron + React 19 + 9-crate Rust v1.0.0 architecture, 33-attribute modding schema, Google Drive cloud sync, and verified 15/15 calibration benchmarks.
- **Full-Stack Stability & Exploit Regression Tests**: Added Rust unit tests covering negative transfer-fee rejection, zero-sum budget reallocation precision, loaned-player renewal guards, missing-slot SQLite non-creation, and WAL-checkpointed `.bak1` backup integrity.

### Changed
- Bumped all 9 Rust workspace crates, `app/package.json`, `scripts/run_game.sh`, and in-match stadium LED signage (`MATCH ENGINE 1.0`) to **v1.0.0** for the Gold Release.

## [0.9.0] - 2026-12-18

### Added
- **10,000-Match Monte Carlo & 5-Season Continuous Soak QA Gate (`ofm-cli`, `docs/CALIBRATION_10K_REPORT.md`)**:
  - Parallelized `ofm-cli benchmark` across all CPU cores (`std::thread::scope`, **`36.3 matches/sec`**) with `--summary-only` generating full 10,000-match calibration bands, exact scoreline histograms, big-underdog giant-killing rates, and formation fairness matrices.
  - Added `ofm-cli soak --seasons N` simulating full consecutive 2-tier league + FA Cup seasons with SQLite save/load timing verification (`36ms` save / `9ms` load).
  - Verified **11/11 match bands PASS across 10,000 full 90-minute 2D spatial matches** (`2.44` goals/match, `19.42` shots, `32.3%` SoT, `12.6%` conversion, `72.8%` pass accuracy, `5.04` corners, `16.5` fouls, `2.79` yellows, `3.25` offsides, `43.5% / 22.2% / 34.3%` Home/Draw/Away, `8.3%` big-underdog wins / `19.1%` draws).
- **Modding SDK & Data Pack Validator (`ofm-persistence/src/pack_loader.rs`, `docs/MODDING.md`)**:
  - Added `validate_data_pack` and `list_data_packs` validating schemas, unique IDs, even club counts, squad depth (`>= 16` players, goalkeepers), `#RRGGBB` hex colors, and attribute bounds (`1..=20`).
  - Added `ofm-cli validate-pack`, `list_data_packs` / `validate_data_pack` bridge RPCs, and a Start Screen multi-pack selector.
- **Rolling Save Backup Rotation (`ofm-persistence/src/sqlite_repo.rs`)**:
  - Automatically rotates up to 3 rolling `.bak1`–`.bak3` SQLite snapshots before overwriting an existing career save.
- **Desktop Ergonomics & Keyboard Shortcuts (`App.tsx`, `MatchView.tsx`)**:
  - Added `1`–`9` instant tab navigation, `Ctrl+S` quick-save, `Space` live match Play/Pause, and `?` Keyboard Shortcuts overlay.
- **Engine Polish**:
  - Recalibrated true `1x` normal player speed with `15` real-life seconds per game minute (`TICKS_PER_MINUTE = 150`), added a stoppage-time whistle safety guard, upgraded counter-attacking transitions for low-block formations, completed full FA Cup rollover in season soak, and added veteran retirement (`age >= 37`) to preserve long-term demographic balance.

### Fixed
- **Live Match Engine, xG & AI (`ofm-match`, `ofm-analytics`, `ofm-tactics`, `ofm-ai`)**:
  - Recalibrated logistic xG intercept (`-2.38` → `-1.28`) so simulated `Goals / xG` aligns realistically (`~1.1` vs prior `2.33`), and fixed own-goal attribution so own goals never credit the defender with a goal or corrupt shot logs.
  - Fixed stoppage-time tick unit bug (`300` → `75` ticks per 30s at `150` ticks/min, capped at 6m/8m), reordered `check_ball_interactions` before `check_ball_boundaries` so close-range/fast shots allow GK dive & defender block checks, evaluated GK saves against live curved/wind-drifted trajectories, and sharpened finishing & GK skill curves (15/15 strict calibration & A/B checks passing, `2.86` goals/match, `25.0%` draws, `0.15` red cards/match).
  - Wired the `offside_trap` tactical instruction into defensive line positioning, closed spacing gaps in `4-1-4-1`, guarded `MatchEngine::new` & `resolve_lineup` against injured starters or malformed slot lists, hardened `make_substitution` (no post-FT subs, preserves true condition, copies OOP anchors, rolls matchday form), cleared assist state across Half-Time/Extra-Time transitions, fixed red-card `is_on_pitch`/`exited_minute` state, fixed `FreeKickRoutine::ShortBuildUp`, throw-in fallbacks, and penalty blocker exclusion, and prevented minute `0`/`45` team-talk spam.
  - Replaced exact-minute AI substitution/tactics triggers with ranges so multi-minute steps never skip AI adjustments, stopped trailing AI from subbing strikers into defensive slots, and hardened AI transfer seller & recruitment guards (minimum squad & GK depth, free-agent targeting, `DM`/`RW` needs).
- **World State, Multi-Season Rollover, Persistence & Bridge (`ofm-core`, `ofm-world`, `ofm-persistence`, `ofm-bridge`)**:
  - Replaced non-transitive pairwise H2H table sorting with transitive tied-group mini-league H2H totals, filtered knockout fixtures out of league Data Hub analytics, fixed `1st/2nd/3rd` ordinals and `media_standing` serde defaults, prevented capped-`20` attribute gains from burning growth accumulators, ran weekly injury risk checks before condition recovery, and prevented calendar rewinds on mid-week cup ties.
  - Fixed `advance_to_next_season` to compute season awards BEFORE promotion/relegation mutates `club.league_id`, restore parent `loan_original_wage` / `loan_original_expiry` on loan returns, protect minimum club squad & GK depth during contract expiry and veteran retirement, reset per-season cooldowns/vacancies/transfer totals, prune retired players from scouting/focus maps, and repair user lineups when starters depart.
  - Closed negative transfer fee, loaned-player poaching/renewal, and budget-reallocation rounding exploits; fixed `sct_XXXX`/`bid_XXXX` ID collisions; added `PRAGMA wal_checkpoint(TRUNCATE)` around rolling `.bak1`–`.bak3` backups; cleared stale SQLite ledger rows on slot overwrite; prevented `load_career` from creating empty `.db` files for missing slots; expanded `validate_data_pack` to all 33 player attributes and 0-club competitions; and hardened `ofm-bridge` (pack path traversal sanitization, free-agent zero valuation, monotonic AI tick tracking across Extra Time, socket timeouts & `400`/`405`/`413` HTTP error handling).
- **Desktop Client & Electron (`app/`)**:
  - Fixed `MatchView` speed math (`stepMs = 100` so `1x`–`32x` map cleanly to `1`–`32` ticks/100ms, fixing `2x == 1x`), live `subOut` sync on sub/red card, replay & goal-banner timer cleanup, kit-clash WCAG luminance contrast, pre-kickoff `50%–50%` possession, Yellow/Red card feed highlights, Extra Time `120'` xG axis, Snow/Cloudy weather icons, dynamic tactical shape lines, live tactics error rollback, and `Sim to FT` double-click guards.
  - Added full career state cache resets on club switch/rollover/save load/logout, dynamic `clubsMap` loading per data pack, native accessible `<dialog>` modals (Keyboard Shortcuts & Abandon Live Match confirmation), Save guard during live matches, injury indicators across Squad/Tactics/Player Profile, Free Agent & loan UI guards, true `>100%` wage overspend display, default `.ofm-table` cell padding in `@layer base`, responsive horizontal scroll wrappers, error/retry states on all views, and Electron `main.cjs` single-instance lock, dynamic `bridgePort`, JSON health verification, and clean signal shutdown.

## [0.8.0] - 2026-12-18

### Added
- **Broadcast 2.5D Stadium Pitch Presentation (`MatchView.tsx`)**:
  - Toggleable **2.5D Stadium** vs **2D Top-Down** perspective with architectural seating tier surrounds, corner floodlight glow cones, far-touchline LED advertising hoardings, near-touchline team dugouts, diagonal goal-net mesh, fluttering corner flags, and velocity-driven running stride kinematics for all 22 players.
- **Dynamic Procedural Stadium Audio Engine (`app/src/audio/stadiumAudio.ts`)**:
  - Pure Web Audio API synthesis (zero external assets, 100% offline): continuous filtered stadium crowd ambience reacting smoothly to real-time ball threat proximity, dual-tone modulated referee pea-whistles (kickoff, fouls, offsides, half-time, full-time), leather ball kicks, metallic woodwork clangs, crowd gasps on saves, and erupting stadium goal roars — with one-click toolbar audio toggle.
- **Spatial Match Telemetry (`ofm-analytics`, `ofm-match`)**:
  - Records real per-player attacking-frame average positions (`avg_x`, `avg_y`, `touches`), event-derived **Pass Network** links (`>= 2` completed passes), 12×8 (96-cell) **Possession Heatmaps**, and **Field Tilt %** (final-third possession share) with zero impact on match determinism or calibration.
- **Pro Data Hub (`ofm-world/src/analytics_hub.rs`, `DataHubView.tsx`)**:
  - Dedicated **Data Hub** sidebar view featuring interactive **Pass Network** SVGs (clickable player nodes + weighted pass links), **12×8 Pitch Heatmaps** & Territory Tilt cards, **Match Shot Map** archive inspector, and two live **League Quadrant Scatter Plots** (*Attacking xG vs Defensive xGA* and *Possession % vs PPDA Pressing Intensity*) backed by `get_data_hub` and `get_match_analysis` RPCs.

## [0.7.0] - 2026-12-18

### Added
- **Manager Career Profile, Boardroom Confidence & Requests (`ofm-world/src/career.rs`)**:
  - Persistent managerial dossier tracking matches, W-D-L record, win rate, goals for/against, coaching licence progression (`National C` → `Continental Pro`), dynamic reputation, tactical identity derived from actual tactics, trophy cabinet, and multi-club history.
  - Transparent **Board Confidence** score (`A+`–`F`, job security rating) broken down into **Competitions**, **Finances & FFP**, and **Dressing Room**.
  - Actionable **Boardroom Requests** (8-matchday cooldown): Upgrade Training Ground (`+$1` level), Expand Youth Academy (`+$1` level), Increase Transfer Budget from surplus cash, and Fund Next Coaching Licence.
- **Autonomous AI Managerial Merry-Go-Round & Live Job Centre (`ofm-world/src/career.rs`, `world_state.rs`)**:
  - AI clubs continuously monitor manager job security against `BoardExpectation`, deterministically dismissing severely underperforming managers after Matchday 10, opening real **Job Vacancies**, and appointing realistic replacement managers with distinct formations & tactical philosophies.
  - Interactive **Job Centre** with league-wide manager security across both tiers and **Apply for Job** board interview evaluation — allowing seamless mid-career club switches.
- **Evidence-Based Season Awards & Best XI (`ofm-world/src/awards.rs`)**:
  - Live in-season races and archived end-of-season awards strictly computed from simulated match stats: **Player of the Season**, **Golden Boot**, **Playmaker Award**, **Young Player of the Season**, **Golden Glove**, **Manager of the Season**, and **Team of the Season (4-3-3 Best XI)**.
- **Grounded Media Desk & Assistant Manager Tactical Briefing (`ofm-world/src/media.rs`)**:
  - **Assistant Manager Pre-Match Briefing**: Automatically scouts the upcoming opponent's real formation, defensive line, pressing style, top danger man, and flags injured or fatigued starters in your XI.
  - **Interactive Pre-Match Press Conferences**: 3 data-grounded journalist questions per matchday with Assertive / Measured / Cautious responses producing real squad morale, media standing, and reputation impacts plus published Inbox headlines.
- **New Desktop Views & Bridge API (`CareerMediaViews.tsx`, `ofm-bridge`)**:
  - Added **Career & Board** (Manager & Boardroom, Job Centre, Season Awards & Best XI) and **Media & Briefing** tabs plus 8 new RPC endpoints (`get_career_overview`, `update_manager_name`, `make_board_request`, `get_job_centre`, `apply_for_job`, `get_awards`, `get_media_desk`, `answer_press_conference`). All new `WorldState` fields use `#[serde(default)]` for full save backward compatibility.

## [0.6.0] - 2026-12-18

### Added
- **Weekly Training Schedules & Individual Development Focuses (`ofm-world/src/training.rs`, `development.rs`)**:
  - Configure weekly **Team Focus** (`Balanced`, `Attacking`, `Defending`, `Tactical`, `Physical`, `Recovery`) and **Workload Intensity** (`Light`, `Normal`, `High`, `DoubleIntensity`) with genuine trade-offs across growth rate (`0.72x–1.44x`), weekly condition recovery, sharpness gain, and workload injury risk.
  - Assign per-player **Individual Focuses** (`Finishing`, `Playmaking`, `Defending`, `AerialAndStrength`, `PaceAndStamina`, `Goalkeeping`) that steer monthly attribute gains and log every `+1` improvement in the Attribute Progress Log.
- **Medical & Injury Risk Center (`ofm-world/src/medical.rs`)**:
  - Live per-player injury risk modeling (`Low` / `Moderate` / `Elevated` / `Critical`) driven by fatigue, age, training load, injury history, and `fitness_coach` quality.
  - Realistic symmetric weekly training injuries across all clubs, automatic removal of newly injured starters from tactics, and one-click **Medical Rest** toggling to slash injury risk by 70% and accelerate condition recovery.
- **Dressing Room Dynamics & Team Meetings (`ofm-world/src/dynamics.rs`)**:
  - Evidence-based squad hierarchy (`Team Leader`, `Highly Influential`, `Regular`, `Fringe`), weighted Dressing Room Atmosphere, Manager Support (league position vs board expectation + form), Tactical Cohesion, and playing-time happiness tracking.
  - Interactive **Hold Team Meeting** actions (`Praise Form`, `Rally Squad`, `Demand More`) with a 4-matchday cooldown and context-sensitive squad reactions.
- **Engine Fairness & Realistic Giant-Killing Mechanics**:
  - Symmetric **Sim-to-FT** Assistant Manager handling, neutral-venue FA Cup Finals (`0.0` home bonus), symmetric AI half-time/touchline team talks, and symmetric FFP spending checks across all clubs.
  - Consistency-driven matchday form, rare inspired goalkeeper "blinder" displays, underdog grit / favorite complacency, and AI underdog low-block counterattacking blueprints.
  - **Full Match** set as the standard live match viewing mode.
- **Reorganized FM24-Style Manager Hub (`DashboardView.tsx`)**: Compact Club Status Ribbon, unified Matchday Preparation + Starting XI Mini-Pitch, aligned Top-8 Standings, clickable Key Performers, and category-accented Manager Inbox.

## [0.5.0] - 2026-12-18

### Changed
- **Ground-Up Desktop UI Redesign ("Pitchside Technical Desk")**: Removed generic dark-SaaS card styling (`rounded-xl`, slate-navy gradients, neon translucent pills, bouncing banners, emojis) in favor of a sharp, matte-graphite commercial desktop aesthetic (`2px` architectural flush panels separated by `1px` hairlines, condensed athletic display typography via `Nimbus Sans Narrow`, tabular monospace telemetry, dense sortable ledgers, club-color identity rails, and an FM-style anchored Continue/Matchday command bar) without altering any simulation or management functionality.

### Added
- **Autonomous AI Transfer Market & Transfer Windows (`ofm-ai`, `ofm-world`)**:
  - Real European-style transfer windows (Summer: August, Winter: January) while keeping free agents signable year-round.
  - AI clubs analyze positional depth/quality deficits (`identify_ai_transfer_need`), evaluate targets against club recruitment philosophy (`score_ai_transfer_target`), execute autonomous AI-to-AI / free-agent signings, and submit interactive **Incoming Transfer Bids** for your players (Accept / Reject directly in the Transfers hub).
- **Fog-of-War Scouting Assignments (`ofm-world/src/scouting.rs`)**:
  - External players start with partial knowledge and wider CA/PA uncertainty bands.
  - Assign up to 5 concurrent scouts to compile 100% reports over weekly matchdays, narrowing CA/PA ranges and revealing grounded `A+`–`D` grades plus attribute-verified strengths and weaknesses.
- **Club Finances Ledger, FFP Compliance & Budget Allocation (`ofm-world/src/finances.rs`)**:
  - Tracks real matchday gate receipts, weekly broadcast/commercial income, squad wages, prize money, and transfer fees in a chronological season ledger.
  - Evaluates live Financial Fair Play status (`Compliant` / `Watchlist` / `Breach`, blocking fee-paying transfers during a breach) and adds 52-week Transfer ↔ Wage budget reallocation controls.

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
