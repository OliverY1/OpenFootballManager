# Open Football Manager — QA1 Playtest Report
**Persona:** First-Time User & Core Career Loop (Senior QA Playtester)  
**Build Tested:** `Open Football Manager v1.0.1` (Electron + `ofm-bridge`, SEED `20260808`)  
**Session Scope:** Cold start → Manager profile & club selection → Valkyrie SC (`Tier 1: Valoria Premier League`) → Pre-match setup (Squad, Player Detail, Tactics, Training & Medical, Dynamics, Media & Briefing, Schedule, Career & Board) → Live 2D Matchday 1 + MD 2–5 + Valoria FA Cup Round of 32 (`2026-08-08` to `2026-09-12`) → Save & Load round-trip (`qa1_vlk_md1`, `qa1_vlk_after_cup`).  
**Artifacts / Screenshots:** Stored in `/tmp/ofm_qa1/` (`01_start_screen.png` – `41_media_concluded.png`). Repo files untouched; `sth_career.db` untouched; Electron process cleanly terminated.

---

## 1. Executive Summary & Runtime Health
* **Overall Playtest Impression:** The game makes a strong first impression. The dark UI is clean, responsive, and immediately readable; the core career loop (Squad → Tactics → Training/Medical → Dynamics → Media → Matchday → Inbox) flows smoothly without hangs or crashes; and the 2D match engine with `1x`–`32x` speeds, touchline shouts, `Space` pause/resume, and FA Cup penalty shootouts feels engaging.
* **Console & Network Health:** **0 uncaught exceptions**, **0 failed network/RPC requests**, and **0 HTTP ≥ 400 responses** across the entire session (only Electron's standard dev-build CSP console warning).
* **Key Issues Found:** **7 functional/visual bugs** (3 Medium, 4 Low/Medium) and **7 UX/onboarding friction items**.

---

## 2. Reproducible Bugs

### BUG-1 (Medium): Fixture Generator Produces 15 Consecutive Home Matches Followed by 12 Consecutive Away Matches
* **Area:** Schedule / Fixture Calendar (`Engine / World`)
* **Observed:** On Valkyrie SC's `Schedule` screen (`21_schedule.png`), league fixtures do not alternate Home/Away:
  * **MD 1 – MD 3** (`2026-08-08` to `2026-08-22`): 3 consecutive **Away** matches
  * **MD 4 – MD 18** (`2026-08-29` to `2026-12-05`): **15 consecutive Home league matches** in a row (plus FA Cup R32 at Home on `2026-09-08`)
  * **MD 19 – MD 30** (`2026-12-12` to `2027-02-27`): **12 consecutive Away league matches** in a row
* **Expected:** Home/Away league fixtures should alternate roughly evenly across the season rather than clustering 15 home games then 12 away games.
* **Repro:** Start a career with Valkyrie SC (SEED `20260808`) → open sidebar `Schedule` → observe `HOME` / `AWAY` columns for MD 1–30.
* **Evidence:** `/tmp/ofm_qa1/21_schedule.png`

---

### BUG-2 (Medium): Header Date & Matchday Desync During Cup Week (`2026-09-12 • MD 6` Shown Before `2026-09-08` Cup Tie)
* **Area:** Home Dashboard / Top Header Calendar
* **Observed:** Immediately after finishing League MD 5 (`2026-09-05`), the top-left header advances to `Valoria Premier League (2026) • MD 6 • 2026-09-12`, while the Matchday Preparation card directly below displays `VALORIA FA CUP — ROUND OF 32` scheduled for **`2026-09-08`** (4 days *earlier* than the header's displayed date) and the top-right CTA reads `VALORIA FA CUP • ROUND OF 32`.
* **Expected:** While the next fixture is the FA Cup Round of 32 on `2026-09-08`, the top-bar date/context should display `2026-09-08` (and the cup tie), not the future MD 6 league date `2026-09-12`.
* **Repro:** Advance past MD 5 (`2026-09-05`) in any career with an upcoming `2026-09-08` FA Cup tie → inspect Home header vs Matchday Preparation card.
* **Evidence:** `/tmp/ofm_qa1/30_home_after_md5.png`

---

### BUG-3 (Medium): Long Save Slot Names Break Saved Careers Layout & Clip Season/Date Columns
* **Area:** Start Screen → `SAVED CAREERS`
* **Observed:** When any save in `saves/` has a long slot name (observed in local saves list alongside our `qa1_` saves), the `SAVED CAREERS` table expands horizontally, forcing a horizontal scrollbar, wrapping club names (`Valkyrie SC`) onto two lines, and **pushing the Season/MD (`S2026 • MD 6`) and Date (`2026-09-12`) columns completely off-screen to the right**.
* **Expected:** Save slot names should truncate cleanly (`text-overflow: ellipsis` / `max-width`) so Club, Season/MD, and Date columns remain visible without horizontal overflow.
* **Repro:** Have a long save filename in `saves/` → open Start Screen / `Return to Main Menu` → inspect `SAVED CAREERS` panel at `1500x920`.
* **Evidence:** `/tmp/ofm_qa1/39_main_menu_with_saves.png`

---

### BUG-4 (Low/Medium): Pre-Match Briefing Picks Opposing GK as "Primary Danger Man" & Asks About GK's "0 Goals and 0 Assists"
* **Area:** `Media & Briefing` (Assistant Manager Briefing & Press Conference)
* **Observed:** On Matchday 1 (`Valkyrie SC` vs `Cinderford Athletic`, before any goals/ratings exist), the Assistant Manager Briefing selects Cinderford's goalkeeper as `PRIMARY DANGER MAN`:
  > `Tobias Schuster (GK) — 0 goals, 0 assists, 0.00 avg rating`  
  > `Key threat: Tobias Schuster (GK, CA 157, 0G/0A this season). Consider tight marking or showing onto weaker foot in Opposition Instructions.`  
  Simultaneously, Press Conference Q2 asks about Valkyrie's own goalkeeper:
  > `"Oliver Bramwell has contributed 0 goals and 0 assists so far this season. How vital is their influence on your tactical setup?"`
* **Expected:** Goalkeepers should be excluded from outfield "Primary Danger Man / tight marking / goals & assists" templates (or given GK-specific clean-sheet/save templates). By MD 6, once stats existed, the danger man correctly shifted to an outfield attacker (`Haruto Cisse (LW)`).
* **Repro:** Start new career on MD 1 → open `Media & Briefing` (`6`).
* **Evidence:** `/tmp/ofm_qa1/20_media_briefing.png`

---

### BUG-5 (Low/Medium): Match Commentary Generates Self-Passes ("Incisive through ball by X finds X!")
* **Area:** Live Match Engine Commentary Feed
* **Observed:** During Matchday 1 live simulation (`Cinderford Athletic vs Valkyrie SC`), the commentary feed emitted two self-passes in the opening two minutes:
  * `0' Incisive through ball by Seo-Jun Carvalho finds Seo-Jun Carvalho!`
  * `1' Incisive through ball by Youssef Jansen finds Youssef Jansen!`
* **Expected:** Pass recipient formatting should reference the actual receiver (not the passer) or exclude self-targeted pass templates when a pass/carry resolves to the same player ID.
* **Repro:** Start MD 1 live match and watch the `FEED` panel in the opening minutes.
* **Evidence:** `/tmp/ofm_qa1/28_md1_live_match.png`

---

### BUG-6 (Low): Squad Filter Input Magnifying Glass Icon Overlaps Placeholder Text
* **Area:** `Squad` → Search/Filter Input
* **Observed:** In the top-right search bar (`Filter player or position...`), the magnifying glass icon renders directly over the `F` of `Filter`. Inspecting computed styles via CDP confirmed `paddingLeft: '9.1px'`, leaving insufficient room for the left-positioned icon.
* **Expected:** Input `padding-left` should accommodate the icon (~`28px`–`32px`).
* **Repro:** Open `Squad` (`2`) and inspect the top-right filter input.
* **Evidence:** `/tmp/ofm_qa1/12_squad_screen.png`

---

### BUG-7 (Low): Instant Silent Contract Renewal Allows Accidentally Shortening Contract & Dropping Player Value
* **Area:** `Squad` → Player Detail → `CONTRACT RENEWAL`
* **Observed:** Opening Oliver Bramwell's profile (`$50.0K/wk • EXP 2030`, Estimated Value `$129.45M`), the `CONTRACT RENEWAL` box defaults to `52500` (raw number with no `$` or `/wk` unit label) and `3 yrs`. Clicking `Offer Contract` immediately and unconditionally signs a 3-year contract (`EXP 2029` — **one year shorter** than his existing 2030 deal) and drops his Estimated Value from `$129.45M` to `$118.20M` with no negotiation or confirmation prompt. (Negative wage `-5000` is properly rejected with `"Enter a valid positive weekly wage."`.)
* **Expected:** Either warn/confirm when an offer shortens an existing contract term, default length to at least the remaining term, and display `$` / `/wk` units on the wage input.
* **Repro:** Open `Squad` → click `Oliver Bramwell` → click `Offer Contract` with default `52500` / `3 yrs`.
* **Evidence:** `/tmp/ofm_qa1/13_player_detail.png`, `/tmp/ofm_qa1/16_contract_negative_wage.png`

---

## 3. UX, Onboarding & Polish Observations

1. **Inconsistent `Escape` Key Handling Across Modals:** `Keyboard Shortcuts (?)` cleanly closes on `Escape` (`Close (Esc)`), whereas `Manager Profile & Save Storage` ignores `Escape` and requires clicking `Close` or `Cancel`.
2. **Silent Fallback on Empty Save Slot Name:** Clearing the `SAVE SLOT NAME` field in the `Save Career` modal and clicking `Save Locally` does not show a validation error (unlike `Manager Profile`, which validates `Manager name must be at least 2 characters.`) — instead it silently saves to the active slot name (`vlk_career.db`) and closes the modal.
3. **Stale Toast Persistence & Truncation:**
   * Toast notifications survive screen transitions (`Preferences saved...` remained visible after `Take Charge`, and `Saved career locally to saves/qa1_vlk_after_cup.db` remained visible after `Return to Main Menu` and reloading the career).
   * Long toast messages truncate mid-word (`The board funded your Continental A Licence ($300...` in `26_job_centre.png`).
4. **Pre-Kickoff Match Feed Prematurely Says Match Is Underway:** Entering Matchday 1 before pressing `Kick Off` shows `"Deliver a Pre-Match Team Talk or press Play to kick off."` at bottom-left, yet the `FEED` panel already reads `0' Kickoff! Cinderford Athletic vs Valkyrie SC is underway.` (`27_matchday1_screen.png`).
5. **Pre-Season Alphabetical Rank Impacts MD 1 Confidence & Job Centre:** Before any match is played on MD 1, alphabetical sorting places Valkyrie SC at `#15`, which makes `Career & Board` show `Competitions 55% (#15 vs top 8)`, hides Valkyrie SC from the Home `TOP 8` table, and causes `Job Centre` (`26_job_centre.png`) to label `Royal Valberg` (`47%`) and `Sporting Veridia` (`49%`) as `Under Pressure` with `ACTION: Safe` while the header states `"You can also approach any club marked Insecure or Under Pressure below."`
6. **Press Conference `CONCLUDE PRESS CONFERENCE` Button Sits Below the Fold:** At `1500x920`, answering all 3 press questions leaves `CONCLUDE PRESS CONFERENCE` scrolled off the bottom of the right-hand pane without a sticky action bar or scroll cue.
7. **Unexplained Scouting Percentage & Dashboard Whitespace:**
   * Player Detail shows `POT 163–168 (78%)` without a tooltip explaining `(78%)` (scout knowledge/confidence).
   * Home's `KEY PERFORMERS` card has a large empty vertical gap between the 3 players and its `BALANCE / WAGE USE` footer (`07_after_take_charge.png`).
   * `Manager Profile & Save Storage` shows `Sign in with Google` / `Choose Folder...` prominently even when `Local Disk` is selected (`02_profile_modal.png`).

---

## 4. What Worked Well (Verified Passes)
* **Club Selection & Onboarding:** Tier 1 / Tier 2 switching, club stats, seed entry, and `Manager name must be at least 2 characters.` inline validation worked cleanly.
* **Squad, Player Detail & Tactics:** Position filters (`ALL/GK/DEF/MID/FWD`), radar attribute chart, positional map, `ATK/DEF` formations, `PHASE: IN POSS / OUT OF POSS` toggle, and `AUTO XI` worked reliably.
* **Training & Medical:** Switching workload (`Double` → `GROWTH 1.44x / INJURY LOAD 2.35x`, `High` → `1.24x / 1.55x`), tracking youth `NEXT GAIN` (`Declan Traore` reached `10%`), flagging `ELEVATED (10%)` fatigue risk after 5 matches, and placing `Moritz Richter` on light medical rest (`Rest Player` → `Resume Full`) all worked smoothly.
* **Dynamics, Board & Cup:** `Rally Squad` team meeting boosted Atmosphere (`70% → 79%`) and locked until `MD 5` (correctly unlocking again at MD 5); `Study Continental A Licence` deducted `$300K` and boosted Reputation (`6500 → 6816`) and Head Coach Rating (`17 → 18`); FA Cup Round of 32 resolved via `PENS 5 – 3` and generated the Round of 16 draw (`2026-10-20`).
* **Shortcuts & Save/Load Persistence:** Keys `1`–`9`, `?`, and `Space` (Match Pause/Resume) all worked; saving `qa1_vlk_after_cup`, returning to Main Menu, and reloading restored exact state (Manager `Alex Mercer`, `Continental A Licence`, `High` workload, `Moritz Richter` on medical rest, MD 6 fixtures, and inbox history).
