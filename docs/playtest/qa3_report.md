# Open Football Manager — QA Playtest Report (Tester 3: Club Strategy, Transfers & Career Depth)

**Tester Persona:** Sporting Director / Long-Term Career Strategist  
**Build Under Test:** Open Football Manager `v1.0.1` (Seed `20260808`, Electron + `ofm-bridge`)  
**Playtest Scope:**  
- **Career 1 (`qa3_veridia`):** Started at **Sporting Veridia** (Valoria Premier League, Tier 1, `$26.00M` transfer budget, `Qualify for Continental Competition`) and progressed across **11 matchdays** (`2026-08-08` through `2026-10-17`, including the full August Summer Transfer Window, window closure, and Valoria FA Cup Round of 32).  
- **Career Continuation / Job Switch:** Tested Save & Reload persistence on `qa3_veridia`, then applied via Job Centre after Matchday 10 to take over **Copperfield SC** (Valoria Championship, Tier 2, `#16`) following their manager's dismissal.  
- **Runtime Telemetry:** Zero uncaught JS exceptions, zero React errors, and zero failed HTTP/RPC calls (`>= 400`) across the entire session (only the standard Electron `Insecure Content-Security-Policy` dev warning on startup).

---

## Executive Summary

Open Football Manager's macro-management loop has strong structural bones: the **FFP Watchlist**, **Weekly Financial Ledger**, **5-slot Scout Progression**, **Boardroom Request Cooldowns & Confidence Refusals**, **Press Conferences**, **Team Meetings**, **Post-MD10 AI Manager Sackings**, and **Mid-Career Job Switching** all connect cleanly to SQLite persistence and update across tabs.

However, from a **Sporting Director / Transfer Strategist** standpoint, the **transfer market and player valuation systems have critical depth and economy gaps**:
1. **Scouting Fog-of-War is completely bypassed** by clicking `Inspect Full Dossier`, which exposes exact Current Ability and all 30+ exact attributes even at `37%` knowledge.
2. **Player valuations ($15M–$189M) are wildly detached from club transfer budgets ($800K–$48M)**, resulting in **0 AI-to-AI club transfers** and **0 incoming bids** across the entire August Summer Window.
3. **You cannot sell, transfer-list, loan-list, or release your own players**, leaving no player-initiated way to offload surplus squad members or raise transfer funds.
4. **The Scouting Database is capped at 60 rows**, cannot sort columns, cannot search by club name, and has no value/budget/league filter—making it nearly impossible to discover affordable Tier 2 or lower-table players.

---

## High-Priority Bugs & Design/Economy Failures

### [HIGH-1] Scouting Fog-of-War Completely Bypassed by "Inspect Full Dossier"
- **Where:** `Transfers` → `Scouting Database` → select any unscouted player (`KNOW: 37%`) → `Inspect Full Dossier`
- **Observed:**  
  - In the `Scouting Database` table (`06_transfers.png`, `16_transfer_player_selected.png`), `Haruto Cisse` (FC Nordhaven) shows `KNOW: 37%`, `CA EST.: 179–187`, `PA EST.: 183–185`, and only one strength (`Dribbling (20)`).  
  - Clicking `Inspect Full Dossier` (`18_player_dossier.png`) immediately reveals his **exact** `CURRENT ABILITY: 183` and every single exact `1–20` attribute across Technical, Mental, Physical, and hidden Personality traits (`Professionalism 16`, `Ambition 15`, `Determination 10`, `Consistency 12`, `Temperament 11`).  
  - Additionally, opening an opponent player's dossier switches the active sidebar highlight from `Transfers` to `Squad` (`18_player_dossier.png`).
  - Conversely, even when a scout finishes a `100% (COMPLETE)` report (`midseason_out.txt`), the `Scouting Database` table still displays a range (`181–185` for Haruto Cisse) instead of `183`.
- **Expected:** Unscouted dossiers should mask/blur/range attributes and hide exact CA/PA according to scouting knowledge %, while `100%` scouted players should show exact CA in the database table.

### [HIGH-2] Transfer Valuations vs. Club Budgets Break the Economy & Produce Zero AI-to-AI Transfers
- **Where:** `Start Screen`, `Transfers` → `Scouting Database` & `Incoming Bids & Feed`
- **Observed:**  
  - Club transfer budgets range from **$800K–$4.20M** in Tier 2 (Valoria Championship) and **$3.50M–$48.00M** in Tier 1 (Valoria Premier League).  
  - Meanwhile, player valuations are inflated across the board (`p1e_sign_and_bid.mjs`, `06_transfers.png`):
    - Top Tier 1 players: **$116M–$189M** (e.g., `Enzo Solberg` $188.95M, `Finlay Bakker` $182.50M).
    - Sporting Veridia's 18yo/19yo backups (`Diego Sato` CA 138, `Tariq Lindholm` CA 144): **$75.60M**.
    - Tier 2 teenagers with D-grade ability: `Kofi Doyle` (CB, age 18, CA `91–99`, **Millbrook FC** whose transfer budget is `$1.60M`) is valued at **$15.55M**; `Kasper Doyle` (CM, age 19, CA `97–107`, **Brambleton Town**, budget `$800K`) is valued at **$16.30M**; `Viktor Doyle` (GK, age 20, **Ravenhill Albion**, budget `$1.50M`) is **$33.45M**.
    - Harborview FC demanded **$11.75M** (`1.3x` of `$9.05M` value) for 32-year-old D-grade `Liam Doyle` (CA 119).
  - **Consequence over the full August Summer Window (`2026-08-08` to `2026-08-29`, `multiweek_out.txt`):** Across all 31 AI clubs, there were **0 AI-to-AI club transfers**, **0 AI loan deals**, and **0 incoming bids** for any Sporting Veridia player. The entire `World Transfer Activity Feed` (`12 deals`) consisted solely of our 3 signings plus 9 AI `Free Agent → Club` moves.
- **Expected:** Valuations (especially for lower-CA, Tier 2, and developing players) should scale realistically with league tier and club budgets so AI clubs actively buy, sell, loan, and bid on user players during transfer windows.

### [HIGH-3] No Way to Sell, Transfer-List, Loan-List, or Release Own Players
- **Where:** `Squad` → Click any own player (e.g., `Oscar Castellanos`, `22_own_player_dossier.png`)
- **Observed:** Inspecting our own player dossier shows only `CONTRACT RENEWAL` (`Offer Contract`). There is no button anywhere in `Squad`, `Transfers`, or the player dossier to **Transfer List**, **Loan List**, **Offer to Clubs**, or **Release/Terminate Contract**. Combined with 0 incoming AI bids (`HIGH-2`), a user manager has no way to offload unwanted players or trim their wage bill (`95%` wage usage).
- **Expected:** Managers/Sporting Directors need actions to Transfer List, Loan List, Offer Out, or Release players.

### [HIGH-4] Scouting Database Capped at 60 Players with No Club, League, or Value Filters & No Column Sorting
- **Where:** `Transfers` → `Scouting Database` (`06_transfers.png`), `Competitions`
- **Observed:**  
  - Out of `824 players` in the world, the database renders only `"60 PLAYERS SHOWN"`, sorted strictly from highest CA/value downward (`$46M–$189M`).
  - Clicking column headers (`VALUE`, `AGE`, `CA EST.`) does not sort (`p1_transfers.mjs`).
  - Typing a club name (`"Blackwood"`) into `Search player database...` returns `0 PLAYERS SHOWN` (`p1b_transfers_probe.mjs`).
  - Clicking clubs in `Competitions` standings does nothing (`cursor: auto`, `p1d_sign_and_sell.mjs`).
  - **Impact:** A Tier 1 mid-table club (`$26M` budget) or Tier 2 club (`$800K–$4.2M` budget) literally cannot browse affordable players in the transfer market without guessing common player surnames in the text box.
- **Expected:** Support column sorting, club/league/max-value/age filters (or pagination), and clickable clubs in `Competitions` to inspect rival squads.

---

## Medium-Priority Bugs & Logic Issues

### [MEDIUM-1] Financial Ledger Misattributes FA Cup / Away Match Gate Receipts
- **Where:** `Club & FFP` → `Season Financial Ledger` vs. `Schedule` (`midseason_out.txt`)
- **Repro Steps:**
  1. Play `FA CUP • ROUND OF 32` at home vs `Ironworks United` on `2026-09-08` (`Sporting Veridia 0 – 3 Ironworks United`).
  2. Play `MD 6` away at `Meridian Albion` on `2026-09-12` (`Meridian Albion 0 – 1 Sporting Veridia`).
  3. Open `Club & FFP` and inspect `SEASON FINANCIAL LEDGER`.
- **Observed:** `2026-09-08` has **zero** ledger entries (no FA Cup gate receipts). Instead, on `2026-09-12` (the away match at Meridian Albion), the ledger logs:  
  `2026-09-12 | GATE RECEIPTS | Home gate receipts vs Ironworks United | +$1.38M`
- **Expected:** Gate receipts for the `2026-09-08` home FA Cup match should be attributed to `2026-09-08` (the actual match date) rather than appearing 4 days later on the MD 6 away date.

### [MEDIUM-2] Boardroom "Head Coach Rating" Reads Club Staff Rating Instead of User Manager Rating After Club Switch
- **Where:** `Career & Board` → `Manager & Boardroom` → `Boardroom Requests` (`p6_out.txt`)
- **Repro Steps:**
  1. At Sporting Veridia, complete `Study Continental A Licence` (`$300.0K`). Observe header/requests update to `Head Coach Rating 20/20` and `Continental A Licence`.
  2. Apply to `Copperfield SC` via `Job Centre` at MD 11.
  3. Open `Career & Board` at Copperfield SC.
- **Observed:** The dossier retains `Continental A Licence` and `Reputation 7565 / 10000`, yet `Boardroom Requests` displays `Training 7/20 • Youth Academy 7/20 • Head Coach Rating 8/20` (reading Copperfield's club staff `headCoach` attribute instead of the user's `20/20` rating).
- **Expected:** Either the human manager's coaching rating should carry over consistently with their licence/reputation, or the label should clearly distinguish club coaching staff from the manager's personal rating.

### [MEDIUM-3] Matchday 1 (0 Matches Played) Context & Expectation Bugs
- **Where:** `Start Screen`, `Media & Briefing`, `Career & Board` → `Job Centre` & `Season Awards & Best XI`
- **Observed on MD 1 (`0W–0D–0L` across all clubs):**
  1. **Tier 2 Board Expectations (`tier2` screen dump):** `Oakridge Athletic` and `CD Sunspire` (Tier 2 Championship clubs) have Board Expectation `"Qualify for Continental Competition"`.
  2. **Media & Briefing (`12_media.png`):** Because MD 1 standings are ordered alphabetically (`Atletico Solara #1`, `Borealis City #2`, ..., `Sporting Veridia #13`), the Assistant Manager claims `"Borealis City sit #2 (0 pts) vs our #13 — staying compact early and capitalizing on transitions can spring an upset"` (despite Veridia having rep 79 vs Borealis rep 67), and Q1/Q2 reference `"sitting 13th on 0 points"` and `"0 goals and 0 assists so far this season"`.
  3. **Job Centre (`29_job_centre.png`):** On MD 1 before any match is played, `Silvercrest United` (Tier 2, alphabetical `#15` with title expectation) starts at `Under Pressure (42%)` with an active `Apply` button, and `Royal Valberg` (Tier 1, alphabetical `#12`) starts at `Under Pressure (47%)`.
  4. **Season Awards (`30_season_awards.png`):** `Manager of the Season` is already populated on MD 1 with `Mikkel Rasmussen (Borealis City) #2 place — 0 pts (0W-0D-0L, GD +0)` while `Live Team of the Season` correctly waits for 1 matchday.
  5. **Dynamics (`34_team_meeting.png`):** Holding a MD 1 `Rally Squad` meeting logs `"the squad vowed to turn results around together"` when 0 matches have been played.

### [MEDIUM-4] Squad Registration Counter (`25 / 25 REGISTERED`) Scales Without Enforcement
- **Where:** `Squad` (`p1f_complete_transfers.mjs`, `p5_out.txt`)
- **Observed:** Starting squad shows `25 / 25 REGISTERED`. After signing `Mikael Mensah`, `Liam Doyle`, `Kasper Doyle` (loan), and `Moritz Esposito` (outside window), the squad silently expands to `26 / 26 REGISTERED` → `28 / 28 REGISTERED` → `29 PLAYERS`. There is no 25-man registration cap or unregister UI, making the `X / X REGISTERED` badge misleading.

### [MEDIUM-5] Newly Appointed AI Replacement Immediately `Insecure (37%)` & Data Hub Mislabels FA Cup Match
- **Where:** `Career & Board` → `Job Centre`, `Data Hub` (`p7_out.txt`, `53_job_centre_after_switch.png`)
- **Observed:**
  1. Immediately upon departing Sporting Veridia (`#9` in Tier 1) for Copperfield SC on MD 11, Sporting Veridia appointed AI manager `Tomas Doyle`, who on **Day 0** of his tenure was already `Insecure (37%)` with an active `Apply` button (and there is no cooldown preventing the user from immediately applying back or jumping to another club on the same day).
  2. In `Data Hub` for Copperfield SC, the `2026-09-08` FA Cup Round of 32 match vs Atletico Solara (`0–2`) is labeled in the dropdown as `MD 5 (2026-09-08) — Atletico Solara 2-0 Copperfield SC` alongside the real `MD 5 (2026-09-05) — Port Driftwood 4-2 Copperfield SC`.

---

## Low-Priority / UX & Balance Observations

- **Board Confidence Text vs. Relegation Zone (`Copperfield SC`):** Sitting `#16` (dead last, 5 consecutive losses, `Competitions: 34%`) with objective `Avoid Relegation`, board text states `"The board considers progress steady in 16th place against the 'Avoid Relegation' target."`
- **Flat Facility Upgrade Costs Across Tiers:** Upgrading `Training Ground` at Copperfield SC (`7/20 → 8/20`, club balance `$4.29M`) costs the exact same `$3.50M` as upgrading Sporting Veridia (`19/20 → 20/20`, club balance `$46.80M`), and `Expand Youth Academy` costs a flat `$3.00M` (`7/20 → 8/20`).
- **Header Toast Truncation:** Board refusal message truncates in the top header pill (`"The board refused to inject extra transfer funds wh..."`, `47_job_centre_md11.png`).
- **Loan Fee Ledger Category:** Loan fee for `Kasper Doyle` (`-$500.0K`) is categorized as `TRANSFER FEE` (`Transfer fee for Kasper Doyle...`) rather than `LOAN FEE`.
- **Static `Finances & FFP` Confidence Score:** At Sporting Veridia, `Finances & FFP` confidence dropped `90% → 66%` after spending `$12.55M`, then remained pinned at `66%` across MD 1–MD 11 even as the Club Balance recovered by `+$9.71M` (`$34.25M → $43.96M`).
- **Match Sharpness Never Decays for Unused Reserves:** At MD 11 (`Training & Medical`), unused players (`Kasper Doyle`, `Liam Doyle`, `Mikael Mensah`, `Moritz Esposito`, `Tariq Lindholm`) all remained at `100%` match sharpness with 0 minutes played.
- **Zero Injuries Across 11 Matchdays & Extreme AI Scorelines:** Sporting Veridia had `0` injuries across 11 matches (`Normal` workload), while AI Tier 2/Cup simulations produced extreme outliers such as `SC Montclair 10–2 Copperfield SC` (on `3.98` xG), `Stonehaven Town 8–0 Lakeside Dynamo`, and `Olympique Rivage 7–1 Redbridge Wanderers`.
- **0.00 xG Goal Stat:** On MD 1 (`38_md1_after_sim.png`), `Seo-Jun Hofmann` was listed as `Top Scorer • 1 Apps • 0.00 xG • 1 GOALS`.

---

## Verified Working Systems (Strengths)

- **Offer & Budget Validation:** Properly blocks over-budget bids (`Insufficient transfer budget ($26.00M available)`), negative fees (`Transfer fee must be 0 or greater`), zero/negative salaries (`Weekly salary offer must be positive`), closed-window club bids (`Transfer window is closed (Winter Window opens Jan 1). Only free agents can be registered outside open windows.`), and unrealistic loan attempts (`FC Nordhaven consider Kasper Carvalho too important to the first team to loan out`).
- **Free Agent Counter-Feedback:** Free agents reject lowball offers with actionable wage expectations (`Mikael Mensah rejected personal terms — they expect around $66772/week`) and can be signed outside windows.
- **Budget Reallocation Guardrail:** `Club & FFP` prevents reducing the wage cap below the active wage bill (`Wage budget cannot be reduced below current weekly wage bill ($1239000/wk)`), while allowing upward reallocation (`+$25K/w Wages` adjusted Transfer `$13.75M → $12.45M` and Wage Cap `$1.28M → $1.31M`).
- **Scouting Assignments Lifecycle:** Enforces the `5/5` concurrent limit, progresses knowledge cleanly (`37% → 82% → 100% (COMPLETE)` over 2 matchdays), and automatically frees slots upon completion while retaining completed reports.
- **Boardroom Requests & Cooldowns:** `Study Continental A Licence` deducted `-$300.0K`, logged to the financial ledger, boosted Reputation (`7200 → 7516`), imposed an `8 MD` cooldown, and after cooldown expired, `Increase Transfer Budget` was realistically refused while board confidence was `< 60%`.
- **Media & Dynamics Feedback Loops:** Press conferences update Media Standing (`58% → 62%`), Squad Morale (`+3.2%`), and Reputation (`+25`), and publish articles to the Manager Inbox; Team Meetings (`Rally Squad`) boost Atmosphere (`72% → 81%`), Manager Support (`41% → 44%`), and enforce a 4-MD cooldown (`NEXT: MD 5`).
- **Post-MD10 Job Market & Save/Reload Persistence:** `Copperfield SC` dismissed `Moritz Krause` after MD 10 (`#16`, `33%` security), opened a Job Centre vacancy, allowed seamless club transition with Managerial History preserved (`Sporting Veridia 2026–2026 3-5-3`), and `qa3_veridia` saved/reloaded with exact budget, squad, ledger, and matchday state intact (`sth_career.db` untouched).

---

## Evidence Artifacts (Stored in `/tmp/ofm_qa3/`)
- `01_home.png`, `03_career_loaded.png`, `06_transfers.png`, `07_club_ffp.png`, `08_career_board.png`, `10_fa_cup.png`, `12_media.png`
- `16_transfer_player_selected.png`, `18_player_dossier.png` (Fog-of-War bypass), `19_over_budget_offer.png`, `20_scout_assignments.png`, `22_own_player_dossier.png`
- `27_bids_feed_after_deals.png`, `28_ffp_after_transfers.png`, `29_job_centre.png`, `30_season_awards.png`, `36_press_conf_done.png`, `38_md1_after_sim.png`
- `39_ffp_midseason.png`, `40_fa_cup_after_r32.png`, `45_season_awards_populated.png`, `47_job_centre_md11.png`, `52_after_job_apply.png`, `53_job_centre_after_switch.png`, `54_data_hub.png`
- Full DOM & progression logs: `survey_out.txt`, `multiweek_out.txt`, `midseason_out.txt`, `p5_out.txt`, `p6_out.txt`, `p7_out.txt`, `cdp_events.jsonl`
