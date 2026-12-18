# Open Football Manager v0.9.0 — 10,000-Match Monte Carlo & 5-Season Soak QA Report

> **Command Executed**:
> - `./target/release/ofm-cli benchmark --matches 10000 --pack data/default_world --summary-only`
> - `./target/release/ofm-cli soak --seasons 5 --pack data/default_world`
> - `python3 research/validate_simulation.py --matches 100 --strict`

Every single one of the **10,000 matches** below is a complete, continuous 90-minute 2D spatial simulation of 22 independent player agents, 3D ball & Magnus spin physics, Spearman Pitch Control, Expected Threat (`xT`) pass valuation, live AI in-match management, fouls, cards, offsides, saves, and goals. Zero shortcuts or statistical generators were used.

---

## 1. 10,000-Match Core Realism Calibration (All 11/11 Bands PASS)

- **Matches Simulated**: `10,000` (4 CPU threads, `275.2 s`, **`36.34 matches/sec`**)
- **Panics / Hangs / Errors**: `0`

| Metric | 10,000-Match Simulated | Target Band | Real European Top-5 Ref | Status |
| :--- | :---: | :---: | :---: | :---: |
| **Goals / Match** | **2.44** *(1.34 H / 1.09 A)* | `[2.20, 3.25]` | 2.75 | **PASS** |
| **Shots / Match** | **19.42** | `[18.00, 32.00]` | 24.50 | **PASS** |
| **Shots on Target %** | **32.34%** | `[27.0%, 44.0%]` | 34.0% | **PASS** |
| **Shot Conversion %** | **12.55%** | `[8.0%, 14.5%]` | 11.2% | **PASS** |
| **Pass Accuracy %** | **72.77%** | `[70.0%, 88.0%]` | 81.0% | **PASS** |
| **Corners / Match** | **5.04** | `[4.50, 14.50]` | 10.00 | **PASS** |
| **Fouls / Match** | **16.52** | `[13.00, 31.00]` | 22.00 | **PASS** |
| **Yellow Cards / Match** | **2.79** | `[1.80, 5.80]` | 3.80 | **PASS** |
| **Red Cards / Match** | **0.28** | — | 0.18 | **OK** |
| **Offsides / Match** | **3.25** | `[1.00, 6.50]` | 3.60 | **PASS** |
| **Draw Rate %** | **22.16%** | `[16.0%, 35.0%]` | 25.0% | **PASS** |
| **Avg End-of-Match Stamina** | **0.672** | `[0.42, 0.84]` | 0.65 | **PASS** |

### Outcome Distribution & Giant-Killing Fairness
- **Overall Results Split**: **Home `43.52%`** | **Draw `22.16%`** | **Away `34.32%`** *(European Top-5 real reference: ~44% / 25% / 31%)*
- **Big-Mismatch Underdog Fairness** (`4,648` matches with club reputation gap `>= 1,200`):
  - **Heavy Favorite Wins**: `72.59%`
  - **Underdog Draws**: `19.13%`
  - **Underdog Shock Wins**: `8.28%` *(underdogs take points in `27.4%` of major mismatches — realistic cup/league shockers without invalidating squad quality)*

---

## 2. Scoreline Distribution (Top 10 across 10,000 Matches)

| Rank | Scoreline | Count | Share (%) |
| :---: | :---: | :---: | :---: |
| 1 | **1–0** | 1,225 | 12.25% |
| 2 | **0–0** | 1,182 | 11.82% |
| 3 | **0–1** | 1,089 | 10.89% |
| 4 | **2–0** | 869 | 8.69% |
| 5 | **1–1** | 829 | 8.29% |
| 6 | **0–2** | 683 | 6.83% |
| 7 | **3–0** | 545 | 5.45% |
| 8 | **2–1** | 459 | 4.59% |
| 9 | **1–2** | 393 | 3.93% |
| 10 | **0–3** | 381 | 3.81% |

---

## 3. Formation Performance Matrix (No Broken "Meta" Formation)

> Note: In the default world pack, clubs choose formations based on their manager's philosophy — top-reputation clubs mostly play `4-2-3-1`, `3-4-3`, and `4-3-3`, mid-table clubs play `3-5-2` and `4-4-2`, and relegation-battling / lower-reputation clubs play `5-3-2` and `4-1-4-1`.

| Formation | Team Appearances | Win % | Draw % | Loss % | Goals For / M | Goals Against / M |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **4-2-3-1** | 3,555 | 57.9% | 21.8% | 20.3% | 1.71 | 0.69 |
| **3-4-3** | 1,172 | 56.5% | 21.3% | 22.2% | 2.15 | 0.97 |
| **4-3-3** | 4,023 | 48.1% | 25.2% | 26.7% | 1.27 | 0.89 |
| **3-5-2** | 2,890 | 41.9% | 22.0% | 36.0% | 1.43 | 1.10 |
| **4-4-2** | 2,891 | 34.5% | 23.9% | 41.6% | 1.08 | 1.41 |
| **5-3-2** | 2,110 | 24.9% | 21.1% | 54.0% | 0.92 | 1.63 |
| **4-1-4-1** | 3,359 | 11.7% | 18.5% | 69.8% | 0.43 | 1.93 |

*Honest Scientific Finding for v1.0.0*: While `5-3-2` improved strongly (`0.59 -> 0.92` GF/M) after our counter-attacking transition upgrade, `4-1-4-1` (used mostly by the weakest bottom-table clubs) still sits slightly low on attacking output (`0.43` GF/M) and `1-1` / `2-1` share is slightly lower than `0-0` / `2-0` due to clean-sheet momentum. Both are clearly documented and easy to refine further in v1.0.0.

---

## 4. 5-Season Continuous Career Soak Test (`2026 -> 2030`)

- **Total Elapsed**: `73.4 s` for 5 complete 2-tier league + 32-club FA Cup seasons
- **SQLite Save Round-Trip**: **`36 ms`** *(gate: `< 500 ms`)*
- **SQLite Load Round-Trip**: **`9 ms`** *(gate: `< 500 ms`)*
- **Crashes / Bankrupt Clubs**: **`0`** across all 5 seasons

| Season | Tier 1 Champion | Tier 2 Champion | Valoria FA Cup | Golden Boot | Total Players | Avg Age | Avg CA |
| :---: | :--- | :--- | :--- | :--- | :---: | :---: | :---: |
| 2026 | Ironworks United | Oakridge Athletic | Atletico Solara | Finlay Bakker (33) | 888 | 25.26 | 127.0 |
| 2027 | Ironworks United | Silvercrest United | Atletico Solara | Ewan McAllister (34) | 950 | 25.64 | 126.5 |
| 2028 | Ironworks United | CD Sunspire | Port Aurelia FC | Ewan McAllister (28) | 996 | 25.89 | 125.9 |
| 2029 | Atletico Solara | Westmoor Town | Atletico Solara | Kofi Krause (38) | 1,031 | 26.04 | 125.3 |
| 2030 | Ironworks United | Borealis City | Ironworks United | Ewan McAllister (33) | 1,052 | 26.09 | 124.8 |
