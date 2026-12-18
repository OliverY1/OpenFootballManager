# Open Football Manager — QA Playtest Report (Tester 2: Matchday & Tactics Specialist)

**Tester**: Tester 2 (Senior QA Playtester — Matchday & Tactics Specialist)  
**Build**: Open Football Manager `v1.0.1` (Seed `20260808`, World: Valoria Football Pyramid — 32 clubs, 824 players)  
**Club Managed**: FC Nordhaven (`NOR`, Tier 1: Valoria Premier League) — Save slot `qa2_nor_career` (`sth_career.db` untouched)  
**Matches Played Interactively**: 3 full league matches (MD1 vs Redbridge Wanderers `0–4`, MD2 vs Meridian Albion `0–4`, MD3 vs Ironworks United `7–3`)  
**Runtime / Console Telemetry**: 0 JS exceptions, 0 console errors, 0 failed network/RPC requests across all 3 matches (only standard Electron dev CSP warning in console).

---

## Executive Summary & Gameplay Narrative

Playing as an engaged football tactician at title-contending **FC Nordhaven**, the core tactical loop — scouting opposition profiles in **Media & Briefing**, configuring dual-phase formations (`ATK` + `DEF`), player roles, team/opposition instructions, and set pieces in **Tactics**, managing live **2D/2.5D** matches with touchline shouts, live tactical sliders, and substitutions, and reviewing post-match **Data Hub** pass networks and territory heatmaps — is genuinely compelling, responsive, and visually clean.

### Match-by-Match Tactical Experience
1. **MD1 — Redbridge Wanderers `0–4` FC Nordhaven** (`xG 0.06 – 1.51`, `Possession 43% – 57%`, `PPDA 6.0 vs 3.4`, `Avg Def Line 25.8m vs 42.2m`)
   - **Pre-match prep**: Assistant Briefing flagged Redbridge's `4-1-4-1 (defends 5-3-2)` deep block and passive pressing, recommending wide width, short combinations, and pushing fullbacks high.
   - **Tactical setup**: Kept `4-3-3` in possession, set `4-4-2` out of possession, swapped higher-CA `Oliver Vogel (LB)` and `Jonas Morales (RB)` in as `Wing-Back`s, set `Attacking`, `High Line`, `High Press`, `Wide`, `Short`, `High Tempo`, `Show Wingers Onto Weaker Foot`, and `Whip to Near Post` corners.
   - **Execution & feel**: The tactical identity showed up clearly in live telemetry — our defensive line sat at `45.8m` vs Redbridge's `24.1m` block, PPDA dropped to `3.5`, and newly-installed Wing-Back `Oliver Vogel` assisted twice via crosses as `Finlay Bakker` scored a hat-trick (`3–0` HT, `4–0` FT after `98:00` stoppage time). Tested `2.5D Stadium` vs `2D Top-Down`, `Action 1.9x` camera, `Shape` links, `Pause/Resume`, Half-Time `Replay` (`0.65x`), `Praise` shout, 3 live substitutions (`Wisniewski`, `Ndiaye`, `Carvalho`), and late `Defensive / Mid Block` game management.
2. **MD2 — Meridian Albion `0–4` FC Nordhaven** (`xG 0.07 – 1.66`, `Possession 51% – 49%`, `PPDA 3.3`, `Avg Def Line 39.8m`)
   - **Tactical experiment**: Switched to `ATK: 4-2-3-1` / `DEF: 4-1-4-1` via `AUTO XI` (bringing in `AM Florian Sorensen`), `Balanced` mentality, `Mid Block`, `Direct` passing, `Counter-Attack on Transitions`, `Use High Offside Trap`, and `Short Corner Routine`.
   - **Execution**: Tested `2.5D Stadium` + `Tactical 1.4x` camera, `Encourage` shout, `Key Highlights` mode, 1 live substitution, and `Sim to FT`. `Sorensen` scored twice (`10.0` rating) and `Carvalho` added `1G 2A` (`10.0` rating).
3. **MD3 — Ironworks United `7–3` FC Nordhaven** (`xG 5.77 – 1.29`, `Possession 51% – 49%`)
   - **Top-of-the-table clash**: Both clubs entered `2W-0D-0L` (`6 pts`). Tested `Spacebar` Play/Pause shortcut, `Key Highlights` at `32x`, and live touchline reactions.
   - **Dramatic 2nd-half collapse**: Nordhaven dominated the 1st half (`0–3`, Ironworks `0.01 xG`). In the 2nd half, with Nordhaven players tiring (`Carvalho 37% stam`, starters ~30–45% stamina) against Ironworks' counter-attacking `3-5-2` + our `Use High Offside Trap`, Ironworks exploded for **7 goals (`5.76 xG`) in ~35 minutes** even after switching to `Very Attacking` + `Gegenpress` + `Fire Up` and making 2 subs (`7–3` FT).

---

## Reproducible Bugs & Data Integrity Issues

### [BUG-1] Severe Commentary Regression: Players Pass / Cross to Themselves (`"X finds X"`)
- **Severity**: High (Immersion / Match Engine Event Formatting)
- **Observed**: Across **all 3 matches**, `"Incisive through ball by [Player A] finds [Player A]!"` and `"[Player A] delivers a cross toward [Player A]!"` fire repeatedly — often multiple times in the same minute.
- **Concrete Evidence**:
  - MD1 Feed:
    - `17'` *"Incisive through ball by Jonas Morales finds Jonas Morales!"* (printed **3 consecutive times** in `17'`)
    - `32'` *"Oliver Vogel delivers a cross toward Oliver Vogel!"*
    - `41'` *"Oliver Vogel delivers a cross toward Oliver Vogel!"*
    - `43'` *"Incisive through ball by Enzo Okafor finds Enzo Okafor!"* (twice in `43'`)
    - `96'` *"Incisive through ball by Min-Jun Wisniewski finds Min-Jun Wisniewski!"*
  - MD2 Feed:
    - `0'` *"Incisive through ball by Tariq Mercier finds Tariq Mercier!"* (printed **3 times** in `0'`)
  - MD3 Feed:
    - `41'` *"Marco Park delivers a cross toward Marco Park!"*
    - `42'` *"Incisive through ball by Kofi Dominguez finds Kofi Dominguez!"*
    - `62'` *"Incisive through ball by Finlay Moreau finds Finlay Moreau!"*
- **Repro Steps**: Start any match at `4x`–`32x` in `Full Match` or `Key Highlights` and read the `FEED` tab. Occurs within the first 1–2 match minutes.

### [BUG-2] Post-Match / Live Stat Mismatch: `7 Goals` Scored from Only `6 Shots on Target`
- **Severity**: High (Analytics / Stat Accounting Integrity)
- **Observed**: In MD3 (`Ironworks United 7 – 3 FC Nordhaven`, screenshot `21f_md3_final_data.png`), the live/FT `DATA` panel reports for Ironworks United:
  - **Goals**: `7`
  - **Total Shots**: `17`
  - **Shots on Target**: `6`
  - **Opponent (Nordhaven) Saves**: `4`
  - *(Also seen in MD1 `12b_full_time_data.png`: Nordhaven had `4 Goals`, `6 Shots on Target`, and Redbridge GK had `1 Save` (`4 + 1 = 5 != 6`).)*
- **Impact**: Scoring 7 goals from 6 shots on target is impossible, and `Goals + Opponent Saves` (`7 + 4 = 11`) does not reconcile with `Shots on Target` (`6`).
- **Repro Steps**: Play MD3 to Full Time and inspect `DATA` tab (`Total Shots`, `Shots on Target`, `Saves` vs scoreboard).

### [BUG-3] Shot Map Fails to Normalize Attacking Direction Across Halves
- **Severity**: Medium (Data Visualization Bug — Live `DATA` & `Data Hub`)
- **Observed**: Both the in-match `DATA -> SHOT MAP` (`10_half_time.png`, `12b_full_time_data.png`) and post-match `Data Hub -> Match Shot Map` (`14a_data_hub_main.png`, `14c_data_hub_nordhaven.png`, `19_data_hub_md2_4231.png`) plot raw pitch coordinates across halves.
  - Because teams swap ends at Half-Time, FC Nordhaven's 1st-half shots appear in the **left** penalty box and their 2nd-half shots appear in the **right** penalty box — mixed into the same goals as Redbridge's/Meridian's shots.
- **Note**: The adjacent `12×8 Possession Heatmap & Territory Tilt` in `Data Hub` explicitly normalizes left-to-right (`"normalized left-to-right attacking direction (→)"`), whereas the Shot Map does not.
- **Repro Steps**: Complete any match with shots in both halves and inspect `DATA -> SHOT MAP` or `Data Hub -> Match Shot Map`.

### [BUG-4] Tactics Allows Assigning Outfield Players to `GK` and Outfield Roles to `GK` Slot Without Warning
- **Severity**: Medium (Lineup Validation / Tactical UX)
- **Observed**: In `Tactics` (`05d_tactics_configured.png`), while `SLOT: GK (GK)` was selected:
  1. Clicking `LB Oliver Vogel` in `SQUAD POOL` assigned him directly into the `GK` slot (`12 Vogel GK`) with zero out-of-position warning, badge, or penalty indicator.
  2. The `ASSIGNED ROLE` dropdown lists all **18** roles (`Goalkeeper` through `Deep-Lying Forward`) for every slot, allowing `GK` to be assigned `Wing-Back` (`"Surges high down the touchline in possession to deliver whipped crosses."`).
- **Repro Steps**: Open `Tactics`, keep `GK` slot selected, click an outfield player in `SQUAD POOL`, and open `ASSIGNED ROLE`.

### [BUG-5] Synchronous/Rapid Tactical Instruction Clicks Drop Earlier State Updates
- **Severity**: Medium (React State Update Race)
- **Observed**: When two or more tactical instruction buttons (`MENTALITY`, `DEFENSIVE LINE`, `PRESSING`, `WIDTH`, `DIRECTNESS`, `TEMPO`) are triggered in the same UI render tick (e.g., rapid programmatic or fast-queued updates), only the last button's change persists (`05e_tactics_final_md1.png` retained only `Tempo: High`, dropping `Mentality: Atk` and `Line: High`). Sequential clicks spaced `~150–200ms` apart persist reliably (`05f_tactics_ready_for_match.png`).

---

## Matchday State, Pacing & UX Findings

### [UX-1] Scoreboard Clock Shows `"45:12 • 2ND HALF"` During Half-Time Pause
- **Evidence**: `10_half_time.png`, `21c_md3_ft.png`.
- **Detail**: When the referee blows for Half-Time (`"Half-Time! Deliver a Half-Time Team Talk or adjust tactics before the 2nd half."`, `Resume` button active), the top scoreboard clock already displays `45:12 • 2ND HALF` / `45:16 • 2ND HALF` instead of `HALF TIME`.

### [UX-2] Doubled `"GOAL — GOAL!"` Banner Prefix
- **Evidence**: `21d_md3_actual_ft.png`.
- **Detail**: Live goal overlay banner prints `GOAL — GOAL! EWAN MCALLISTER SCORES FOR IRONWORKS UNITED!`.

### [UX-3] Touchline Hint Truncates at Half-Time & Remains Stuck in 2nd Half
- **Evidence**: `10_half_time.png`, `21c_md3_ft.png`, `21d_md3_actual_ft.png`.
- **Detail**: At Half-Time, `"Half-Time! Deliver a Half-Time Team Talk or adjust tactics before th..."` is clipped with ellipsis at 1500px viewport width. Moreover, if the manager clicks `Resume` without issuing a Half-Time shout, this stale Half-Time message stays visible deep into the 2nd half (still showing at `69:37 • 2ND HALF` in MD3).

### [UX-4] Pre-Match Feed Declares Match Underway Before Kickoff
- **Evidence**: `07_md1_prematch.png`, `21a_md3_prematch.png`.
- **Detail**: Immediately upon entering Matchday (clock `00:00 • 1ST HALF`, button `Kick Off`, hint `"press Play to kick off"`), `FEED` already displays `0' Kickoff! [Home] vs [Away] is underway.` In MD3, it also calls undefeated #2 Ironworks United `"big underdogs"`.

### [UX-5] In-Match `TACTICS` Limited to 5 Sliders; No Matchday Bench Selection
- **Evidence**: `08b_pre_tactics_tab.png`, `08c_pre_subs_tab.png`.
- **Detail**:
  - Live `TACTICS` exposes `Mentality`, `Defensive Line`, `Pressing Intensity`, `Passing Directness`, and `Tempo`, but does **not** allow formation switches (e.g., `4-2-3-1` → `5-3-2`), width changes, role changes, or opposition instructions mid-match.
  - Pre-match `Tactics` has no matchday bench selector; the 7-man bench is auto-picked, and in MD1 it placed **2 backup goalkeepers** (`Mateo Park [GK]`, `Alvaro Novak [GK]`) on the 7-man bench while omitting backup fullback `Kieran Kowalski`.

### [UX-6] `PHASE: OUT OF POSS` Retains In-Possession Slot Labels
- **Evidence**: `16a_tactics_4231_in_poss.png`.
- **Detail**: Setting `ATK: 4-2-3-1` and `DEF: 4-1-4-1` correctly repositions the 11 dots when toggling `PHASE: OUT OF POSS`, but the labels under the dots remain their attacking slot names (`RDM` on the LM spot, `LW` on LCM, `AM` on RCM).

### [UX-7] `Key Highlights` Mode Still Slow When High-Event Halves Trigger Auto-Replays
- **Detail**: Even at `32x` in `Key Highlights` mode, a 45-minute half with several highlights took `>30s` (MD3 1st half) and `>45s` (MD3 2nd half up to `69:37`), because highlights slow playback and goals auto-trigger `REPLAY • 0.65X` (disabling `Resume`/`Play` until replay finishes). Also, `Sim to FT` is great when wanting instant completion, though `Key Highlights` feels closer to `Extended Highlights` in pacing.

### [UX-8] Minor Analytics, Briefing & Save-Slot Polish
- **xG Timeline X-Axis (`12b_full_time_data.png`, `21f_md3_final_data.png`)**: League matches render a `0' – 45' – 90' – 120'` axis, leaving empty `90'–120'` space.
- **Data Hub Default Team (`14a_data_hub_main.png`)**: Match Analysis defaults to the Home club (`Redbridge Wanderers`) rather than the player's club (`FC Nordhaven`).
- **Scatter Plot Label Overlap (`14b_data_hub_tab_1.png`)**: Club abbreviations (`VAL/IRN/VER` and `NOR/VER/AUR/MER`) collide with each other and with the `HIGH-PRESSING DOMINATORS` quadrant label.
- **MD1 Media Briefing (`04_media_briefing_clean.png`)**: References alphabetical pre-kickoff table rank (`"sitting 4th on 0 points"`).
- **2nd-Half Extreme Swing (`21f_md3_final_data.png`)**: Allowing `0.01 xG` in 45 minutes then conceding **7 goals (`5.76 xG`) in 35 minutes** after stamina dropped (`37%`) and offside trap/gegenpress stayed active feels overly punishing/volatile.
- **Auto-Save Slot Naming on `Take Charge`**: Clicking `Take Charge` immediately writes `<abbr>_career.db` (e.g., `nor_career.db`) without prompting for a slot name first, though the in-game `Save` modal cleanly supports naming a custom slot (`qa2_nor_career`).

---

## What Worked Very Well (Strengths)
- **Dual-phase Tactics (`ATK` vs `DEF`) & Assistant Briefing**: Clear tactical cause-and-effect — switching to attacking `Wing-Back`s (`Vogel`, `Morales`), `Wide` width, and `High Press` visibly shifted `Avg Def Line` (`42.2m` vs `25.8m`), `PPDA` (`3.4`), `Field Tilt` (`91.4%`), and wide-cross goal creation.
- **2D / 2.5D Match Engine & Live Overlays**: Smooth switching between `2D Top-Down` and `2.5D Stadium`, `Full Pitch / Tactical 1.4x / Action 1.9x`, toggleable `Names`, `Stamina` rings, and tactical `Shape` link lines; clean `Spacebar` Play/Pause shortcut; reliable live substitutions (`SUBS 0/5` updates pitch players immediately in their exact slot).
- **Post-Match Data Hub**: `12×8 Possession Heatmap`, `Pass Network` (node size = touches, weighted links), `League Scatter Plots`, and `Season Analytics Ledger` provide genuine Football Manager-grade tactical feedback.
- **Stability**: Zero runtime crashes, zero console JS errors, and zero failed HTTP/bridge calls across 3 complete matches and dozens of screen transitions.
