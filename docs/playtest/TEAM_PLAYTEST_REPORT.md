# Open Football Manager v1.0.1 — AI Senior QA Swarm Playtest Report

**Date:** 2026-12-18  
**Build Under Test:** Open Football Manager `v1.0.1` (`app/dist` + `target/release/ofm-bridge`) launched locally from `/home/oliver/OpenFootballManager` via Electron  
**Test Methodology:** Exploratory, zero-prior-guide interactive playtesting by 4 independent AI Senior Software Testers running isolated Electron + `ofm-bridge` sessions via Chrome DevTools Protocol (`1180x740`, `1500x920`, `1920x1080`), with visual screenshot inspection, DOM/network/console monitoring, and multi-week career progression.  
**Source Code Integrity:** Verified zero modifications, additions, or deletions in `/home/oliver/OpenFootballManager` (`git status` and `git diff` identical to pre-test baseline; `saves/` restored and `sth_career.db` SHA-256 unchanged).

---

## 1. Swarm Roster & Coverage

| Tester | Persona / Focus | Career Scope Played | Runtime Stability | Report |
|---|---|---|---|---|
| **QA1** | First-Time User & Core Career Loop | Valkyrie SC (Tier 1), MD 1–5 + FA Cup R32, Save/Load roundtrip | 0 JS errors, 0 failed RPCs | [qa1_report.md](./qa1_report.md) |
| **QA2** | Matchday & Tactics Specialist | FC Nordhaven (Tier 1), 3 full interactive matches (2D & 2.5D, Data Hub) | 0 JS errors, 0 failed RPCs | [qa2_report.md](./qa2_report.md) |
| **QA3** | Transfers, Strategy & Career Depth | Sporting Veridia (Tier 1, 11 MDs + Summer Window) → Copperfield SC (Tier 2 via Job Centre) | 0 JS errors, 0 failed RPCs | [qa3_report.md](./qa3_report.md) |
| **QA4** | UI/UX, Persistence & Edge-Case Breaker | Meridian Albion (Tier 1), boundary inputs, rapid-click races, responsive viewports, cold-restart reload | 0 JS errors, 0 failed RPCs | [qa4_report.md](./qa4_report.md) |

---

## 2. Overall Player Experience Assessment

- **What Shines:**
  - **Rock-solid runtime stability:** Across 20+ simulated/played matchdays, dozens of screen transitions, rapid UI stress, and cold-restart save/load cycles, **zero uncaught JS exceptions, zero console errors, and zero failed HTTP/RPC calls** occurred.
  - **Genuine tactical cause-and-effect:** Dual-phase (`ATK` / `DEF`) formations, roles, pressing/line/width instructions, and live touchline shouts visibly reshape `Avg Def Line`, `PPDA`, `Field Tilt %`, pass networks, and chance creation.
  - **Visual polish & Data Hub:** The dark broadcast UI, 2D Top-Down / 2.5D Stadium match engine (`1x`–`32x`, `Space` pause, `0.65x` goal replays), and SVG Data Hub (`12×8` heatmaps, Pass Networks, League Scatter Plots) feel cohesive and rewarding.
  - **Solid core persistence & guardrails:** SQLite save/load roundtrips preserved full career, financial ledger, training, medical, dynamics, scouting, and Data Hub history; FFP budget clamping, negative wage/fee checks, and double-click protections held up cleanly.
- **Biggest Pain Points:**
  - **Broken transfer market economy & missing player-selling tools:** Inflated valuations (`$15M–$189M`) vs. budgets (`$800K–$48M`) yielded **0 AI-to-AI club transfers** and **0 incoming bids** across the August window, while managers have no way to sell/transfer-list/loan-list/release their own players.
  - **Scouting Fog-of-War bypass:** Clicking `Inspect Full Dossier` on an unscouted player (`34%–37%` knowledge) immediately reveals exact Current Ability and all exact `1–20` attributes.
  - **Match engine accounting & commentary immersion glitches:** Self-pass commentary (`"X finds X!"`), impossible `7 Goals` from `6 Shots on Target`, and un-normalized Shot Map halves.
  - **UI state races & responsive/table clipping:** Rapid sibling clicks in `Tactics`/`Training` drop updates; `Home` clips bottom financials at `1180x740`; long save names break `SAVED CAREERS`.

---

## 3. Consolidated Findings & Bug Inventory (Prioritized)

### High Priority

1. **[HIGH] Transfer Economy Imbalance Yields Zero AI-to-AI Club Transfers & Zero Incoming Bids** *(QA3)*
   - Player valuations (`$15.55M–$33.45M` for Tier 2 teenagers; `$75M–$189M` for Tier 1 players) far exceed club transfer budgets (`$800K–$4.2M` Tier 2; `$3.5M–$48M` Tier 1). Across the entire August Summer Window (`MD 1`–`MD 4`), there were **0 AI-to-AI club transfers** and **0 incoming bids** (only 9 AI free-agent signings).
2. **[HIGH] No Way to Sell, Transfer-List, Loan-List, or Release Own Players** *(QA3)*
   - Own player dossiers expose only `CONTRACT RENEWAL` (`Offer Contract`). Combined with 0 incoming bids, managers cannot offload unwanted players or trim wage bills.
3. **[HIGH] Scouting Fog-of-War Completely Bypassed via `Inspect Full Dossier`** *(QA3, QA4 — independently confirmed)*
   - Players at `34%–37%` knowledge show `CA EST.` ranges in `Scouting Database`, yet `Inspect Full Dossier` immediately reveals exact `CURRENT ABILITY` and all exact attributes (`Finishing`, `Decisions`, hidden personality traits). Conversely, `100%` scouted players still display a `CA EST.` range in the database table (and viewing a rival dossier shifts sidebar highlight to `Squad`).
4. **[HIGH] Scouting Database Capped at 60 Players Without Sorting or Club/League/Value Filters** *(QA3)*
   - Shows only 60 of 824 players sorted downward by CA/value (`$46M–$189M`), column headers don't sort, searching by club name returns `0`, and `Competitions` clubs aren't clickable.
5. **[HIGH] Stale-State Concurrent-RPC Race Condition in `Tactics` and `Training & Medical`** *(QA2, QA4 — independently confirmed)*
   - Triggering two sibling controls synchronously/rapidly (e.g., `Defending` + `Light` in Training, or `Bal` Mentality + `High` Defensive Line in Tactics) causes the second call to overwrite the first with stale React state.
6. **[HIGH] Match Stat Accounting Mismatch: `7 Goals` Scored from `6 Shots on Target`** *(QA2)*
   - In MD3 (`Ironworks United 7–3 FC Nordhaven`), `DATA` reported `7 Goals`, `17 Total Shots`, `6 Shots on Target`, and `4` Nordhaven GK saves (`4 + 1 = 5 != 6` in MD1 as well).
7. **[HIGH] Match Commentary Emits Self-Passes & Self-Crosses (`"X finds X!"`)** *(QA1, QA2 — independently confirmed)*
   - Repeatedly logged in every match across multiple clubs (e.g., `"Incisive through ball by Seo-Jun Carvalho finds Seo-Jun Carvalho!"`, `"Oliver Vogel delivers a cross toward Oliver Vogel!"`).

### Medium Priority

8. **[MED] Unbalanced Home/Away League Schedule (15 Consecutive Home, 12 Consecutive Away)** *(QA1)*
   - Valkyrie SC (`SEED 20260808`) had 3 Away (MD 1–3), **15 consecutive Home** league games (MD 4–18), and **12 consecutive Away** league games (MD 19–30).
9. **[MED] Shot Map Fails to Normalize Attacking Direction Across Halves** *(QA2)*
   - Unlike the adjacent normalized `12×8` heatmap, both live `DATA -> SHOT MAP` and `Data Hub -> Match Shot Map` plot 1st- and 2nd-half shots in opposite goals.
10. **[MED] Outfield Players Assignable to `GK` (and Outfield Roles to `GK`) Without Warning** *(QA2, QA4 — independently confirmed)*
    - Assigning an outfield `LB` or `ST` to `GK`, or giving `GK` the `Wing-Back` role, triggers no warning and launches the match normally.
11. **[MED] Long Save Slot Names Break `SAVED CAREERS` Table Layout** *(QA1, QA4 — independently confirmed)*
    - Long slot names force horizontal overflow, wrap club names, and push Season/MD and Date columns off-screen.
12. **[MED] `Home` Dashboard Clips Bottom Financial Summary at Minimum `1180x740` Viewport** *(QA4)*
    - `<main class="overflow-hidden">` clips `BALANCE`, `WAGE USE`, `Transfers`, and `Club & FFP` at the bottom of `KEY PERFORMERS` with no scrollbar.
13. **[MED] Cup-Week Header Date Desync & Financial Ledger / Data Hub Misattribution** *(QA1, QA3)*
    - After MD 5 (`2026-09-05`), the top header jumps to `MD 6 • 2026-09-12` before the `2026-09-08` FA Cup R32 tie; Data Hub labels the `2026-09-08` FA Cup tie as `MD 5`; and `Club & FFP` logged `2026-09-08` Cup gate receipts on `2026-09-12` (an away league match).
14. **[MED] Matchday 1 Pre-Season Alphabetical Rank Distorts Briefing, Job Centre & Awards** *(QA1, QA2, QA3 — independently confirmed)*
    - Before a ball is kicked (`0W-0D-0L`), alphabetical ordering (`#12`–`#15`) triggers `Under Pressure` / `Apply` in Job Centre, populates `Manager of the Season` at `0 pts`, and drives GK `"0 goals, 0 assists"` / `"upset"` media prompts. (Also: newly hired AI manager `Tomas Doyle` started at `Insecure (37%)` on Day 0, and `Oakridge Athletic` / `CD Sunspire` in Tier 2 had `"Qualify for Continental Competition"` expectations.)
15. **[MED] `25 / 25 REGISTERED` Squad Cap Silently Expands Instead of Enforcing Registration** *(QA3, QA4 — independently confirmed)*
    - Signing players expands the badge to `26 / 26` → `28 / 28` (`29 players`) with no registration rule or unregister UI.
16. **[MED] Boardroom `Head Coach Rating` Reads Club Staff Attribute After Switching Clubs** *(QA3)*
    - After earning `Continental A Licence` (`20/20`) and joining `Copperfield SC`, `Boardroom Requests` displays Copperfield's `8/20` club staff rating instead of the manager's `20/20`.

### Low / UX Polish

17. **Live Match State & Pacing Polish** *(QA1, QA2)*: Clock shows `45:12 • 2ND HALF` while paused at Half-Time; pre-kickoff feed says `"is underway"`; `"GOAL — GOAL!"` doubled prefix; truncated HT touchline prompt persists into 69'; no mid-match formation switch or 7-man bench picker (auto-picked 2 GKs on bench); `OUT OF POSS` shape keeps attacking slot labels; `0'–120'` xG axis on 90-min matches; `Key Highlights` pacing slowed by mandatory `0.65x` goal replays; extreme 2nd-half stamina swing (`0.01 xG` H1 → `7 goals / 5.76 xG` H2).
18. **Save Management & Contract UX** *(QA1, QA4)*: No in-app Delete/Rename for saved careers; blank/whitespace save names silently fall back without error; `Offer Contract` defaults (`3 yrs`) immediately overwrite longer contracts (`EXP 2030 → 2029`) with no confirmation, dropping player value.
19. **Input, Layout & Copy Polish** *(QA1, QA2, QA3, QA4)*: Search icon overlaps placeholder text in `Squad` and `Transfers`; `Tactics` buttons truncate (`V. ...`, `Ge...`) and live scoreboard weather/xG hide at `1180x740`; `Manager Profile` modal ignores `Escape`; `CONCLUDE PRESS CONFERENCE` sits below the fold; header toasts persist across transitions and truncate; Data Hub scatter plot labels overlap; minor copy (`1ASSISTS`, `1 apps`, `"progress steady in 16th place"`).
20. **Simulation Balance / Telemetry Nits** *(QA3)*: Unused reserves stayed at `100%` match sharpness after 11 matchdays; `0` injuries in 11 MDs on `Normal` workload; flat `$3.5M/$3.0M` facility upgrade costs across Tier 1 & Tier 2; `Finances & FFP` confidence remained pinned at `66%` despite `+$9.71M` balance recovery.
