# QA4 Exploratory Playtest & Edge-Case Report — Open Football Manager v1.0.1

**Tester:** Tester 4 (Senior QA Playtester — UI/UX, Persistence & Edge-Case Breaker)  
**Environment:** Linux (`DISPLAY=:0`), Electron launched with `--remote-debugging-port=19234 --user-data-dir=/tmp/ofm_qa4_ud`, automated & visually verified via CDP + Node.js v24.21.0 (`1180x740`, `1500x920`, `1920x1080`).  
**Save Isolation:** Exclusively created/loaded `qa4_*` slots (`qa4_test`, `qa4_bad_slot`, `qa4_unicode__`, `qa4_long_*`); never modified `sth_career.db` or any repository source file.  
**Console / Network Telemetry:** 0 uncaught JS exceptions, 0 `console.error` events, 0 failed network/RPC calls across the entire session (only 1 startup Electron dev-mode CSP warning in `/tmp/ofm_qa4/cdp_events.jsonl`).

---

## Executive Summary

Open Football Manager v1.0.1 delivers a deep, cohesive football management loop with strong SQLite persistence and generally solid double-click/financial clamping protections. Across a full multi-hour-equivalent exploratory test covering the Start Screen, Cloud Save UI, all 13 career tabs, Live 2D/2.5D Matchday, and a cold-restart persistence roundtrip, **6 actionable bugs** (1 High, 3 Medium, 2 Low-Medium) and **several responsive/UX polish issues** were identified and reproduced empirically.

The most significant functional defects are:
1. **Stale-state concurrent-RPC race conditions** in both **Tactics** and **Training & Medical** where clicking two settings rapidly silently loses the first update.
2. **An untruncated long save-slot name** breaking the Start Screen `SAVED CAREERS` table layout.
3. **Viewport clipping at the minimum `1180x740` window size** on the Home dashboard (`overflow-hidden` cuts off the bottom financial summary).
4. **A scouting fog-of-war bypass** where `Inspect Full Dossier` reveals all exact attributes for 34%-known players.

---

## Detailed Bug Reports

### BUG-1 (High / Concurrency): Stale-State RPC Overwrite Race Condition in `Training & Medical` and `Tactics`
- **Area:** `Training & Medical` (Focus + Workload), `Tactics` (Mentality + Defensive Line)
- **Summary:** Clicking two independent configuration controls in rapid succession (before the first RPC resolves) causes the second call to send stale React state for the first control, silently reverting the user's first click.
- **Repro Steps (`Training & Medical`):**
  1. Open `Training & Medical` while set to `Attacking` focus and `High` workload.
  2. Rapidly click `Defending` (Weekly Team Focus) and then `Light` (Workload Intensity) synchronously / within ~10ms.
  3. Wait for both updates to settle.
- **Observed Result:** Header toast reports `Training updated: Attacking (Light)` — the `Defending` focus selection is lost and reverted to `Attacking`.
- **Repro Steps (`Tactics`):**
  1. Open `Tactics` while set to `Very Attacking` Mentality and `Standard` Defensive Line.
  2. Rapidly click `Bal` (Mentality) and then `High` (Defensive Line).
- **Observed Result:** Final persisted state is `{"mentality": "Balanced", "defLine": "Standard"}` — the `High` Defensive Line selection is silently lost.
- **Expected Result:** Mutations should either merge patch fields server-side/client-side via functional state updates or queue/serialize pending updates so rapid clicks never clobber sibling settings.

---

### BUG-2 (Medium / UI Layout): Long Save Slot Name Breaks Start Screen `SAVED CAREERS` Layout
- **Area:** `Save Career` modal & Start Screen `SAVED CAREERS` table
- **Summary:** The `Save Career` slot name input accepts 100+ character strings without length limit or table truncation, causing horizontal overflow and pushing season/date columns out of view on the Start Screen.
- **Repro Steps:**
  1. Start a career and click `Save` in the top bar.
  2. Enter `qa4_long_` + 100 `'a'` characters (109 chars total) and click `Save Locally`.
  3. Click `Return to Main Menu` and inspect the bottom-right `SAVED CAREERS` panel.
- **Observed Result:** The 109-char slot name expands the table column horizontally, introduces a horizontal scrollbar inside `SAVED CAREERS`, pushes `S2026 • MD 1` and `2026-08-08` completely off-screen, and forces club names (`Meridian Albion`, `Valkyrie SC`) to wrap onto two narrow lines.
- **Evidence:** `/tmp/ofm_qa4/08_after_return_main_menu.png`
- **Expected Result:** Enforce a reasonable `maxLength` (e.g., 40–48 chars) in `Save Career` and apply `truncate` / `max-w` with `overflow-hidden text-ellipsis` to the slot column in `SAVED CAREERS`.

---

### BUG-3 (Medium / Responsive UI): Home Screen Clips Bottom Financial Card at Minimum `1180x740` Viewport
- **Area:** `Home` dashboard at `1180x740`
- **Summary:** The `<main>` container uses `overflow-hidden` (`clientHeight: 677, scrollHeight: 677`), while the left column (`MATCHDAY PREPARATION` + `KEY PERFORMERS`) exceeds 677px at `740px` window height.
- **Repro Steps:**
  1. Resize/set viewport to `1180x740` (minimum window size).
  2. Navigate to `Home`.
- **Observed Result:** At the bottom of the `KEY PERFORMERS` card, `BALANCE $14.40M`, `WAGE USE 88%`, `Transfers`, and `Club & FFP` are sliced vertically at the bottom edge of the window with no scrollbar to reach them.
- **Evidence:** `/tmp/ofm_qa4/tab_home_1180.png`
- **Expected Result:** Either make `<main>` vertically scrollable (`overflow-y-auto`) at compact heights or tighten vertical spacing on `Home` so all cards and footer actions remain unclipped at `1180x740`.

---

### BUG-4 (Medium / Gameplay & Fog-of-War): `Inspect Full Dossier` Bypasses Scouting Knowledge Fog-of-War
- **Area:** `Transfers -> Scouting Database -> Inspect Full Dossier`
- **Summary:** Players at default `34%` scouting knowledge show obscured `CA EST.` / `PA EST.` ranges in the Scouting Database table and prompt the user to `"Assign Scout for Full 100% Report"`, yet clicking `Inspect Full Dossier` immediately reveals all exact attributes and exact Current Ability.
- **Repro Steps:**
  1. Open `Transfers -> Scouting Database` and select an unscouted player at `34%` knowledge (e.g., Free Agent `Mikael Mensah`, listed as `CA EST. 155–167`, `PA EST. 161–172`).
  2. Click `Inspect Full Dossier`.
- **Observed Result:** The Player Dossier immediately displays `CURRENT ABILITY 161` and exact values for every Technical, Mental, Physical, and Personality attribute (`Finishing 14`, `Decisions 18`, etc.) without needing to assign a scout.
- **Evidence:** `/tmp/ofm_qa4/11_transfers_free_agent.png`, `/tmp/ofm_qa4/12_player_dossier.png`
- **Expected Result:** Unscouted attributes/CA in the dossier should show estimated ranges or masked values until scouting knowledge reaches higher thresholds.

---

### BUG-5 (Low-Medium / Save & Lineup UX): Missing Save Slot Delete/Rename Management & Silent Fallback on Invalid Save Names
- **Area:** Start Screen `SAVED CAREERS`, `Save Career` modal
- **Observations:**
  1. **No in-app delete or rename:** Neither `SAVED CAREERS` rows (`<tr class="cursor-pointer">`) nor the `Save Career` modal provide a UI action to delete or rename local saves. Any typo or test slot remains permanently in the list unless deleted manually from disk.
  2. **Silent fallback on blank/whitespace save names:** Entering `""` or `"   "` in the `Save Career` modal keeps `Save Locally` enabled and closes the modal silently without validation feedback (falling back to the active slot name). Slashes/emoji (`qa4_bad/slot`, `qa4_unicode_⚽`) are silently sanitized to `_` (`qa4_bad_slot`, `qa4_unicode__`) with no preview.
  3. **No out-of-position GK warning:** Assigning an outfield Striker (`#21 Gabriel Okafor`) to the `GK` slot in `Tactics` and clicking `Proceed To Match` launches the match immediately with no warning (`/tmp/ofm_qa4/09_tactics_st_in_gk.png`, `/tmp/ofm_qa4/09_match_with_st_in_gk.png`).
  4. **Squad Registration Cap Expansion:** Squad displays `25 / 25 REGISTERED`, yet signing a Free Agent (`Kofi Gallagher`) immediately expands the cap to `26 / 26 REGISTERED` rather than enforcing a 25-man registration limit.

---

### BUG-6 (Low / Visual & Copy Polish): Search Input Icon Overlap, Truncated Labels at `1180x740`, and Pluralization
- **Search Icon Overlap:** In `Squad` (`/tmp/ofm_qa4/tab_squad_1180.png`) and `Transfers` (`/tmp/ofm_qa4/tab_transfers_1180.png`), the magnifying glass SVG overlaps the first character of `"Filter player or position..."` and `"Search player database..."` due to insufficient left input padding.
- **Tactics Button Truncation (`1180x740`):** Segmented buttons in `TACTICAL INSTRUCTIONS` truncate to `"V. ..."`, `"V. L..."`, and `"Ge..."` (`/tmp/ofm_qa4/tab_tactics_1180.png`).
- **Live Match Header Details Hidden (`1180x740`):** Weather, referee, possession bar, and xG summary in the top-right scoreboard disappear at `1180x740` (`/tmp/ofm_qa4/10_match_1180x740.png`).
- **Start Screen Settings Modal State:** Expanding `Change your Google key` inside `Manager Profile & Save Storage` remains expanded if the modal is closed and reopened; at `1180x740` when expanded, `Save Preferences` extends below `y=740` (`/tmp/ofm_qa4/03_modal_expanded_1180x740.png`, though the modal overlay does scroll).
- **Copy/Pluralization:** `"1ASSISTS"`, `"10.00RATING"` on `Home` Key Performers; `"1 apps"`, `"1 assists"` in `Career & Board -> Season Awards` (`/tmp/ofm_qa4/14_season_awards.png`).

---

## Persistence & Boundary Verification Summary

### Full Cold-Restart Persistence Roundtrip (`qa4_test.db`) — **PASSED**
After playing MD 1 (3–1 win over Olympique Rivage), making tactical/training/squad/FFP/boardroom changes, saving `qa4_test`, killing Electron (`task-16`), relaunching Electron, and reloading `qa4_test`:
- **League & Date:** Preserved `#1`, `MD 2 • 2026-08-15`, `1W-0D-0L`.
- **Finances & FFP:** Preserved `$8.00M` Transfer Budget, `$691.0K/w` wages, `$15.48M` balance, `+$1.08M` Net P/L, dynamic `FFP: WATCHLIST (80.9%)`, and all 6 Season Financial Ledger entries.
- **Squad & Contracts:** Preserved `26 / 26` squad including newly signed Free Agent `Kofi Gallagher` (`$25.0K/wk`) and renewed `Dario Ekstrom` (`$46.0K/wk`, `$82.55M` value).
- **Tactics & Training:** Preserved `4-2-3-1`, `Very Attacking`, and `Attacking (High)` training.
- **Dynamics, Transfers, Board & Data Hub:** Preserved `NEXT: MD 5` meeting cooldown, `1/5` active scout assignment (`Haruto Cisse`), `Continental B Licence` (`Rep 6178`), and full MD 1 Pass Network / Shot Map / Scatter Plots in `Data Hub`.

### Input Validation & Double-Click Protections — **PASSED**
- **Manager Name:** Blank/whitespace/`1`-char names rejected (`"Manager name must be between 2 and 48 characters."`) in both Settings and `Rename`; XSS (`<script>alert(1)</script>`) and 250-char strings safely escaped and truncated.
- **Seed Input:** Non-numeric `"not-a-number"` gracefully fell back to `20260808`.
- **Cloud Save UI (Unauthenticated):** `Save & Sync to Drive` remained properly `disabled`; `Google Drive` tab rendered clean sign-in/desktop-folder fallback without errors.
- **FFP Budget Clamping:** Repeatedly clicking `+$2.6M Transfer` and `+$50K/w Wages` clamped cleanly with clear errors (`"Wage budget cannot be reduced below current weekly wage bill ($661000/wk)."` and `"Transfer budget cannot go below $0."`).
- **Contract & Transfer Boundaries:** Negative/zero wages (`-5000`, `0`, `-1000`) and over-budget offers (`999999999`) did not corrupt budgets or wages.
- **Idempotent Double-Clicks:** Rapid double-clicks on `Take Charge`, `Praise Form`, `Study Continental B Licence`, `Assign Scout`, `Submit Official Offer` (`"Player already belongs to your club."`), `Apply` in Job Centre (`"You are already managing this club."`), and `MATCHDAY 2` all behaved cleanly without duplicate mutations.
- **Keyboard & Modals:** `Escape` closed Settings, Shortcuts, Save Career, and Rename modals cleanly with no focus traps.
