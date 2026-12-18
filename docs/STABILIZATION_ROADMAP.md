# Stabilization Roadmap (v1.0.1 → v1.2)

This roadmap comes from a full review of Open Football Manager v1.0.0 (December 2026):

- **Measured:** the shipped `ofm-bridge` engine played three full seasons (960 league matches plus cup ties), and every match the user's club played (97) was recorded in full detail. A determinism check across two processes and a save/load round trip were also run.
- **Code review:** separate reviews of the match engine, the season/world simulation, and the bridge, saves and desktop client.

Each item lists its evidence: **Measured** (seen in simulation output), **Code** (found by reading and tracing the code), or **Both**. Sizes are rough: **S** is under half a day, **M** is one to two days, **L** is three days or more.

## What is already solid

These were verified and need no work:

- **Determinism:** the same seed gives identical results across processes (80 of 80 match results identical).
- **Save fidelity:** saving and reloading restores every observable part of the game exactly, and play continues identically.
- **Rules engine basics:** second yellow → red, five substitutions with no re-entry, no offside from goal kicks, throw-ins or corners, correct kick-offs and ends, and correct alternation in penalty shootouts.
- **Bridge contract:** every RPC call in the client matches the bridge's parameter names, and slot names and pack ids are protected against path traversal.

## Milestones at a glance

| Milestone | Theme | Why first | Size |
|---|---|---|---|
| **v1.0.1** | Don't lose progress, stay safe (**Released in v1.2.0**) | Players can lose hours of progress, and any website can reach the engine | M |
| **v1.1** | Season and economy correctness (**Released in v1.2.0**) | The schedule, transfer market and economy break within 1–3 seasons | L |
| **v1.2** | Match engine accuracy (**Released in v1.2.0**, except M14) | The statistics screens show wrong numbers, and match realism is off | L |

Prerequisite for v1.0.1 (bridge items), v1.1 and v1.2: a Rust toolchain (`rustup` or Homebrew `rust`) to build and test the engine, or doing all engine work through CI.

---

## v1.0.1 — Don't lose progress, stay safe (Implemented)

### Progress and saving

**P1. "Continue & Save" doesn't save, and nothing autosaves.** Code. Size: S.
- Where: `app/src/views/MatchView.tsx:1264`, `App.tsx:794`, bridge `match_finish`.
- Fix: track the active save slot in the client (the loaded slot, or `<club>_career` for new careers). Save it after every `match_finish` and `advance_season`. Show the slot name in the header.
- Done when: finishing a match writes the slot; killing the app afterwards loses nothing.

**P2. Closing the window, quitting, or clicking Main Menu discards unsaved progress.** Code. Size: S.
- Where: `app/electron/main.cjs:239-246`, `App.tsx:628-636`.
- Fix: on window close, quit, or Main Menu, save the active career first. The Electron main process can call `save_career` on the bridge before killing it.
- Done when: changing tactics and then pressing Cmd+Q keeps the change.

### Security

**P3. Any website can drive the engine while the game runs.** Both: a cross-origin `text/plain` POST was accepted, and its response was readable. Size: S.
- Where: `engine/ofm-bridge/src/main.rs:1471` (`Access-Control-Allow-Origin: *`).
- Fix:
  - Generate a random token on each launch in `main.cjs`, pass it to the bridge (`--token`) and to the renderer (query string, like `bridgePort`), and send it as an `X-OFM-Token` header on every RPC.
  - The bridge rejects `/rpc` calls without the token whenever a token is configured.
  - Remove the wildcard CORS header.
- Done when: a request from another origin, or without the token, gets 401.

### Engine process

**P4. The app reuses any process that answers `/health` on port 47890, and doesn't notice when the bridge crashes.** Code. Size: M.
- Where: `main.cjs:86-125`; bind `expect` at `main.rs:1612`.
- Fix:
  - Always spawn the app's own bridge on `--port 0` and read the port from the existing `OFM_BRIDGE_READY port=N` line.
  - On an unexpected exit, show "The game engine stopped. Your last autosave is safe. Restart?", then respawn and reload.
- Done when: a foreign server on 47890 no longer breaks the game, and killing `ofm-bridge` offers a restart.

**P5. One idle or non-HTTP connection can stall the single-threaded server for 5–60 s.** Code. Size: S.
- Where: `main.rs:1486`, `1563-1584`.
- Fix: read each request with a short timeout (about 1 s) and drop the raw line mode, or read requests on a separate thread and pass them to the engine loop over a channel.

### Saves and naming

**P6. Saves are listed that can't be loaded.** Code. Size: S.
- `list_saves` uses the raw file stem, while `load_career` re-sanitizes it. A file such as `my career (1).db` appears but fails as "corrupted".
- Also, the save toast shows the unsanitized name.

**P7. Manager names are limited to 48 bytes in Rust but 48 characters in the client.** Code. Size: S.
- A 17-character Cyrillic or CJK name is silently replaced by the default name.
- Where: `main.rs:165`, `world_state.rs:1513`. Use `chars().count()`.

**P8. The save schema version is written but never checked.** Code. Size: S.
- Refuse to load saves from a newer version with a clear message, and add `#[serde(default)]` to new fields from now on.

**P9. `advance_season` is accepted mid-season and auto-simulates the user's remaining fixtures.** Code. Size: S.
- Reject it unless the season is complete.

### Already done or ready

**P10. Google Drive save overhaul.** Done and committed.
- Covers the required Client Secret, expired logins, resumable uploads, conflict protection on load, readable errors, and an optional built-in Google key for release builds.
- To ship: add the `OFM_GDRIVE_CLIENT_ID` / `OFM_GDRIVE_CLIENT_SECRET` repository secrets if wanted, and release.

**P11. CI fails on every push.** Code. Size: S.
- The validation step needs `numpy`. Add `actions/setup-python` and `pip install numpy` to `.github/workflows/ci.yml`.

**Release:** tag `v1.0.1`. The release workflow builds macOS and Windows; build the Linux AppImage on Linux.

---

## v1.1 — Season and economy correctness (Implemented)

> **Status:** Released in v1.2.0: S1–S15 and S17; S16 (optional) is partly done. A 10-season soak (`ofm-cli soak --seasons 10`) is deterministic and stable: about 30 transfers a season, free agents stay at 15–80, no club exceeds its wage budget for long, champions get 68–78 points and last place 4–14. A few tier-2 clubs carry small debts (up to about $13M), which their boards pay down by trimming wages. Total money grows about 10% a year; most of it builds up at the unmanaged user club in the soak, which spends nothing.

### Schedule and competition

**S1. Clubs play 15 home games and then 15 away games.** Both: 15 of 16 clubs had home or away runs of 10 or more. Size: M.
- Where: `engine/ofm-world/src/fixtures.rs:44-49`. Under circle rotation the home/away parity never changes.
- Fix: generate a Berger table that alternates properly; the second half mirrors the first. Give odd club counts a bye instead of no fixtures (`fixtures.rs:23`).
- Test: no club ever has more than 2 consecutive home or away games, every pair plays home and away, and nobody plays twice in a round.

**S2. The head-to-head tie-breaker uses the wrong group.** Code. Size: S.
- It groups clubs by points but is applied after GD and GF (`table.rs:127-151`). Group by points, GD and GF.

**S3. Competition edge cases (custom data packs).** Code. Size: M.
- Only tiers 1 and 2 swap clubs.
- The cup always leaves out the clubs whose ids sort last when the club count isn't a power of two; use byes instead.
- `finish_remaining_ai_season_fixtures` gives up after 64 dates.

### Wages, contracts and transfers

**S4. 29 of 32 clubs start over their wage budget, which freezes the transfer market and blocks contract renewals.** Both: transfer spending was $60M, then $16M, then $0 across three seasons. Size: M.
- Where: data (`data/default_world/clubs.json`), plus the wage checks at `world_state.rs:2457`, `3263`, `3462`.
- Fix:
  - Regenerate wage budgets at about 110% of the wage bill (`research/generate_world.py`).
  - Recompute each club's wage budget every season from revenue (about 60–70% of income).
  - Check budgets on renewals and youth intakes.
- Done when: AI clubs keep trading every season and the user can renew players at any club.

**S5. The user's expiring players are released down to 11, while AI clubs auto-renew down to 15.** Code. Size: S.
- Where: `world_state.rs:2948-2957`.
- Fix: same rules for everyone, and warn the user before the end of the season about expiring contracts.

**S6. AI clubs can bid for players the user has on loan.** Code. Size: S.
- Exclude loaned-in players from bids.

### Economy

**S7. Money inflates without limit, and transfer budgets only shrink.** Both: total club money went from $581M to $3.46B in three seasons, and no club ever went into debt. Size: L.
- Where: `world_state.rs:3016-3019`, `3328`, `2609`.
- Fix:
  - Pay wages over the same weeks that revenue is spread over (currently 30 of 42).
  - Add running costs: staff, facilities and matchday operations.
  - Tie revenue to league position, attendance and division.
  - Refresh transfer budgets every season from cash, for AI clubs too.
  - Let AI clubs sell when they are short of cash.
- Test: a 10-season soak keeps total money within ±50% of the start, and some clubs struggle financially.

### Discipline and injuries

**S8. Red cards have no consequences, and there are no in-match injuries.** Both: there is no suspension code anywhere. Size: M.
- Fix:
  - Add `suspended_matches` to players (`#[serde(default)]`): 1 match for a second yellow, 3 for a straight red, 1 for every 5 yellows.
  - Exclude suspended players from user and AI lineups, and count bans down per competition match.
  - Show bans in the squad and medical screens.
  - Have the match engine emit `Injury` events, which `ofm-core` already defines, with a risk based on fatigue, and apply injury days in the world.

**S9. Injury and fitness recovery for the whole world depends on whether the user is still in the cup.** Code. Size: S.
- Where: `world_state.rs:1167`, `1240-1270`.
- Fix: base recovery on dates that actually pass, the same for every club.

### Player development

**S10. Ageing only lowers pace, acceleration and stamina, so other attributes creep up and goalkeepers improve with age.** Code. Size: M.
- Where: `development.rs:111-124`.
- Fix: decline technical, mental and goalkeeping attributes after about 31, and stop Decisions from creeping up forever.
- Test: over 10 seasons, average ability by age peaks around 27–29.

**S11. The development RNG has no season in its seed.** Code. Size: S.
- The same random draws repeat every season (`world_state.rs:1225`, and `apply_for_job` at `1961`). Mix the season into the seed.

**S12. In January, ages and contracts use the calendar year.** Code. Size: S.
- Every player ages on 1 January, contracts with one season left are valued as expiring, and January signings get an extra year.
- Fix: use the season year for contract and age logic (`world_state.rs:371`).

**S13. The free-agent pool grows by about 50 players a season.** Measured: 800 → 901 players in 3 seasons. Size: S.
- Retire unsigned free agents after one season, and balance youth intakes against retirements.

### Managers and board

**S14. A manager sacked on matchday 30 is silently reinstated at rollover.** Code. Size: S.
- Fill open vacancies before clearing them (`world_state.rs:3014`).

**S15. Board expectations and wage budgets get stuck after promotion or relegation.** Code. Size: S.
- Recompute the expectation from the club's reputation rank in its new league every season (`2794`, `2807`).

**S16. Several management systems are shallow.** Code. Size: L, optional. **Status: partly done.** Unhappy players without minutes ask to be transfer-listed, unused players lose sharpness, and you can list, loan out and release players.
- The user can never be sacked, dressing-room "unhappiness" is only a label, and AI clubs never sell for money reasons. Decide which of these to make real and which to remove from the UI.

### Statistics

**S17. Small statistics issues.** Code. Size: S.
- League awards and the season-history Golden Boot count cup goals.
- "Starts" means 45 minutes or more rather than actually starting.

---

## v1.2 — Match engine accuracy (Released in v1.2.0, except M14)

> **Status:** Done: M1–M13 and M15–M19. Open: M14, moved to the next milestone. Over 10,000 matches: see `docs/CALIBRATION_10K_REPORT.md`. Over 1,000 matches: 2.8 goals, 24.9 shots, 35% on target, goals/xG 0.96, 77.7% pass accuracy, 48% dribble success, per team 12.8 interceptions, 19.8 recoveries and 2.6 clearances (still low), and no impossible statistics. `validate_simulation.py --strict` passes over 1,000 matches in CI.

### Stat counting bugs

The match engine itself is sound. The **statistics layer** reports wrong numbers, and the Data Hub and match analysis screens display them. Fix these before any calibration so the calibration measures the right things.

| ID | Stat | Measured | Cause (Code) | Fix | Size |
|---|---|---|---|---|---|
| M1 | Dribble success | 100% in all 194 team performances | Only `Dribble { successful: true }` is ever emitted (`engine.rs:1943`) | Emit a failed dribble when the defender wins the tackle or fouls a dribbling carrier | S |
| M2 | Recoveries | 0.01 per team per match (real ~50) | Only emitted while a non-pass flight is active (`engine.rs:2698`); loose balls have no flight | Count any regain of a loose ball, including after blocks, parries, posts and heavy touches | S |
| M3 | Clearances | 0.5 per team per match (real ~18) | Only `CarrierAction::Clear`, with very narrow conditions (`decisions.rs:314`) | Count defensive headers and kicks away from the own third, and widen the Clear decision | S |
| M4 | Interceptions | 50 per team per match (real ~9) | Any first opponent touch of a pass flight counts, including dead rolled balls and keeper claims (`engine.rs:2639`) | Clear the flight when the ball stops; count only touches on a moving pass; track keeper claims separately | S |
| M5 | Saves | Exceed the opponent's shots on target in ~50 of 97 matches | `projected_goal_y` clamps its projection to 2.5 ticks (`engine.rs:2384`); off-target shots are "saved" | Project to the goal line; count a save only for shots that would have scored | S |
| M6 | Shots on target / goals without shots | — | `on_target` comes from the aim and ignores drag, curl and wind (`decisions.rs:625`); passes and deflections can score without a Shot event (`engine.rs:2112`) | Decide "on target" from the real trajectory; log own goals and deflections explicitly | M |
| M7 | Passes | Slightly undercounted | A pass to an offside receiver emits no Pass event (`engine.rs:2565`); after 6 ticks a kicker can "complete" a pass to himself | Emit the pass as unsuccessful; block self-collection as a completed pass | S |

Add invariant tests:
- `dribbles_won ≤ dribbles_attempted`
- `saves ≤ opponent shots on target`
- `goals ≤ shots on target + own goals`
- `possession` sums to 100

### Rule fixes

**M8. A penalty awarded in the last seconds of a half is thrown away.** Code. Size: S.
- The HalfTime/FullTime checks ignore `SetPiece(Penalty)` (`engine.rs:799-846`). Let the penalty be taken first.

**M9. Offside is never judged on rebounds.** Code. Size: S.
- Saves, blocks and post hits clear `flight` (`2337`, `2426`, `2093`). Remember the offside snapshot from the original shot.

**M10. Goalkeepers can't be tackled and handle the ball anywhere, including outside the box and on back-passes.** Code. Size: M.
- Where: `engine.rs:1694`.

**M11. Live tactics changes are lost or overwritten.** Code. Size: S.
- `apply_tactics` ignores `slot.player_id` (`engine.rs:467-475`).
- The client's `match_set_tactics` overwrites substitutions (`MatchView.tsx:897`).

**M12. The engine can crash with fewer than 11 available players.** Code. Size: S.
- `players[11..22]` and the hardcoded indices panic. Pad with youth players or handle short teams; this gets more likely once suspensions exist.

**M13. Small rule and tactics issues.** Code. Size: S.
- Stamina `.min(0.95)` caps actually lower fresh players.
- The home team always kicks first in shootouts.
- Keepers never take a shootout kick.
- Unequal numbers in a shootout are not evened out.
- The tempo instruction doesn't change pass timing.
- "Show onto weaker foot" ignores the preferred foot.

### Calibration

Do this after M1–M7, re-measuring with the season harness and `ofm-cli benchmark`.

**M14. Time compression.** Measured. Size: L. **Status: open.**
- Tried: 300 ticks per minute, with half the stamina drain. Volume stats became realistic, but shots rose to 54 and goals to 6.4 per match, and cutting how often players shoot still left xG near 7.4. Reverted.
- Conclusion: at real speeds, attacks create chances about 2.5× too easily per minute of play. Defensive shape, pressing and covering must improve before the clock can be stretched.
- 150 ticks per minute is 15 s of play per match minute, at real speeds. That is the main reason passes, shots, corners and fouls are only 45–60% of real values.
- Raise it to about 300–600 ticks per minute, rescaling stamina, cooldowns and timers. Then retune the live viewer's `1x` speed.

**M15. xG and the keeper's save chance disagree.** Measured: goals/xG is 1.27, and 48% of shots on target score. Size: M. **Status: done.** On target now follows the real trajectory, keepers only save shots that were going in, and the xG model was recalibrated so goals/xG is 0.96 over 1,000 matches. The shot decision was rescaled with it, so players shoot as often as before.
- The typical save probability is about 0.35, against a claimed 66–72% (`engine.rs:2403-2412`).
- Calibrate the save model against the xG model so goals/xG is about 1.0.

**M16. Home advantage is weak.** Measured: away teams won 29–40% per season. Size: S. **Status: done.** Home teams get a form share, and referees lean slightly toward them on fouls. Evenly matched games end 44% home win / 28% draw / 28% away win.
- The only home term (0.088) mostly affects clamped composure.
- Add a small, tested effect on duels, set-piece threat and referee decisions.

**M17. The gap between strong and weak teams is too steep.** Measured: last place got 4–12 points from 30 games, promoted clubs collapsed, and the top scorer reached 47 goals. Size: M. **Status: done.** Matchday team form and fewer tackles won narrowed the gap. In a 10-season soak, champions get 68–78 points, last place 4–14, top scorers 23–38 goals, and the average ability of players stays at about 126.
- Compress how ability gaps turn into outcomes, and check that it holds over a 10-season soak.

**M18. Offsides are about 2× real.** Measured. Size: S. **Status: done.** Passes and shots use one shared check of which teammates are offside, and rebounds are judged. Offsides are now 1.9 per match.
- Line-holding when the box is flooded (`positioning.rs:403`), offside-blind keeper distribution (`decisions.rs:378`), and through-ball runners who keep running.

**M19. The calibration report overstates accuracy.** Size: S. **Status: done.** `docs/CALIBRATION_10K_REPORT.md` was regenerated for v1.2.0.
- Target bands are wide enough for broken stats to pass (corners pass anywhere from 4.5 to 14.5).
- Tighten the bands in `research/validate_simulation.py`, add the invariants above, and regenerate `docs/CALIBRATION_10K_REPORT.md`.

### Calibration targets

Per team per match unless noted.

| Metric | Now (measured) | Target band |
|---|---|---|
| Goals per match (both teams) | 2.2–2.8 | 2.5–3.0 |
| Goals / xG (league) | 1.27 | 0.95–1.05 |
| Home / draw / away | ~40 / 24 / 36% | 43–47 / 22–28 / 28–32% |
| Shots | 7.6 | 11–14 |
| Shots on target | 2.3 | 3.8–4.8 |
| Goals per shot on target | 48% | 28–34% |
| Passes attempted | 257 | 400–550 |
| Pass accuracy | 73% | 78–85% |
| Corners | 2.2 | 4.5–5.5 |
| Fouls | 6.9 | 10–13 |
| Yellow cards | 1.05 | 1.7–2.3 |
| Offsides | 3.6 | 1.5–2.2 |
| Interceptions | 50 | 7–12 |
| Clearances | 0.5 | 14–22 |
| Dribble success | 100% | 45–60% |
| Last-place points (per 30 games) | 4–12 | 15–25 |
| Champion points (per 30 games) | 72–84 | 65–78 |

Floating-point note: `sin`, `cos`, `exp` and `powf` on `f32` are not guaranteed bit-identical across platforms. If replays must match across machines, use a deterministic math library. Otherwise, document that determinism holds per platform.

---

## Verification for every milestone

- **Season harness:** the script that played three seasons through `ofm-bridge` and checked determinism and save/load fidelity should be added to `research/` and run in CI on every release tag.
- **New automated tests:**
  - fixture alternation (S1);
  - money supply over a 10-season soak (S7);
  - suspensions served (S8);
  - stat invariants (M1–M7);
  - autosave and token checks in the bridge end-to-end test (`research/test_bridge_e2e.py`).
- **Before each release:** play one full season through the desktop app on macOS and Windows.
