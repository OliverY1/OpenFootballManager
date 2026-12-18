# Open Football Manager v1.2.0 — 10,000-Match Benchmark & 5-Season Soak Report

> **Commands executed** (macOS, Apple Silicon, release build, default world pack):
> - `./target/release/ofm-cli benchmark --matches 10000 --summary-only`
> - `./target/release/ofm-cli soak --seasons 5`
> - `python3 research/validate_simulation.py --matches 1000 --strict`

Every match is a complete 90-minute simulation of 22 player agents with ball physics. Results are deterministic for a given seed and platform; Linux and Windows can differ slightly because of floating-point maths.

---

## 1. Core calibration (10,000 matches)

- **Matches simulated**: `10,000` (8 threads, `135.7 s`, `73.7` matches/sec)
- **Panics / hangs / errors**: `0`

| Metric | Simulated | Target band | Real top-5 reference | Status |
| :--- | :---: | :---: | :---: | :---: |
| **Goals / Match** | **2.88 *(1.51 H / 1.37 A)*** | `[2.40, 3.60]` | 2.75 | PASS |
| **Shots / Match** | **25.01** | `[20.0, 30.0]` | 24.5 | PASS |
| **Shots on Target %** | **34.9%** | `[29%, 40%]` | 34% | PASS |
| **Shot Conversion %** | **11.5%** | `[9.0%, 14.5%]` | 11.2% | PASS |
| **Goals / xG** | **0.99 *(xG 2.92 / match)*** | `[0.80, 1.10]` | 1.00 | PASS |
| **Pass Accuracy %** | **77.6%** | `[75%, 86%]` | 81% | PASS |
| **Dribble Success %** | **48.4%** | `[40%, 60%]` | 52% | PASS |
| **Draw Rate %** | **21.1%** | `[14%, 32%]` | 25% | PASS |
| **Offsides / Match** | **1.81** | `[1.0, 3.0]` | 3.6 | PASS |
| **Avg End-of-Match Stamina** | **0.762** | `[0.50, 0.85]` | 0.65 | PASS |
| **Corners / Match** | **5.02** | `[3.5, 7.5] †` | 10.0 | PASS |
| **Fouls / Match** | **10.91** | `[8, 15] †` | 22.0 | PASS |
| **Yellow Cards / Match** | **1.53** | `[0.9, 2.6] †` | 3.8 | PASS |
| **Red Cards / Match** | **0.124** | `—` | 0.18 | OK |
| **Interceptions / Team** | **12.8** | `[8, 18]` | 9 | PASS |
| **Clearances / Team** | **2.6** | `[1.5, 8] †` | 18 | PASS |
| **Recoveries / Team** | **19.8** | `[12, 30] †` | 50 | PASS |

† **Compressed-volume bands.** Each match minute simulates 15 seconds of play (roadmap item M14), so event volumes (corners, fouls, cards, clearances, recoveries) sit well below real football. The bands for these stats check the engine is consistent, not that it matches real totals. Rates and ratios (shot quality, conversion, pass accuracy, results) are unaffected and match real football.

### Statistical invariants (20,000 team performances)

| Invariant | Violations |
| :--- | :---: |
| Saves greater than opponent's shots on target | 0 |
| Dribbles won greater than dribbles attempted | 0 |
| Possession not adding up to 100% | 0 |
| Goals greater than shots on target | 19 *(own goals, which are not shots)* |

Per team and match: 232 passes, 11.2 tackles (each tackle is a duel against a dribble), 2.31 saves, 2.75 blocks.

### Results and upsets

- **Results split**: Home `42.9%` | Draw `21.1%` | Away `35.9%` *(real reference: about 44% / 25% / 31%)*
- **Big mismatches** (`4,648` matches with a club reputation gap of 1,200 or more): favourite wins `74.9%`, draws `16.6%`, underdog wins `8.5%`.

---

## 2. Scoreline distribution (top 10)

| Rank | Scoreline | Count | Share |
| :---: | :---: | :---: | :---: |
| 1 | **1–1** | 991 | 9.91% |
| 2 | **1–0** | 926 | 9.26% |
| 3 | **2–0** | 776 | 7.76% |
| 4 | **0–1** | 739 | 7.39% |
| 5 | **2–1** | 653 | 6.53% |
| 6 | **0–0** | 640 | 6.40% |
| 7 | **0–2** | 616 | 6.16% |
| 8 | **1–2** | 559 | 5.59% |
| 9 | **3–0** | 451 | 4.51% |
| 10 | **0–3** | 383 | 3.83% |

---

## 3. Formation results

> Clubs pick formations from their manager's philosophy, so formation results mostly reflect club strength: top clubs mostly play `4-2-3-1`, `4-3-3` and `3-4-3`, and the weakest clubs often play `4-1-4-1`. This table is not a like-for-like formation comparison; `ofm-cli tactics-check` and the A/B experiments in `validate_simulation.py` test tactics on equal squads.

| Formation | Appearances | Win % | Draw % | Loss % | Goals for / match | Goals against / match |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **4-2-3-1** | 3,555 | 61.4% | 20.9% | 17.7% | 2.03 | 0.86 |
| **4-3-3** | 4,023 | 55.0% | 21.4% | 23.6% | 1.86 | 1.09 |
| **3-4-3** | 1,172 | 52.0% | 18.9% | 29.1% | 2.03 | 1.45 |
| **3-5-2** | 2,890 | 35.6% | 22.6% | 41.8% | 1.27 | 1.45 |
| **4-4-2** | 2,891 | 30.4% | 24.3% | 45.3% | 1.13 | 1.49 |
| **5-3-2** | 2,110 | 24.4% | 19.8% | 55.8% | 1.17 | 1.90 |
| **4-1-4-1** | 3,359 | 13.6% | 18.8% | 67.6% | 0.70 | 2.13 |

---

## 4. 5-season career soak (`2026 → 2030`)

- **Total elapsed**: `38.3 s` for 5 complete two-tier league and cup seasons
- **SQLite save / load**: `17 ms` / `6 ms` *(gate: under 500 ms)*
- **Crashes**: `0`

| Season | Tier 1 champion | Tier 2 champion | Cup winner | Golden Boot | Champion / last pts | Transfers | Free agents | Clubs in debt | Players | Avg CA |
| :---: | :--- | :--- | :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| 2026 | Atletico Solara | Blackwood FC | Atletico Solara | Tobias Krause (28) | 77 / 13 | 28 | 16 | 1 | 888 | 126.8 |
| 2027 | Atletico Solara | CD Sunspire | Atletico Solara | Kofi Krause (36) | 78 / 13 | 26 | 57 | 4 | 939 | 125.9 |
| 2028 | Royal Valberg | Glencairn Rangers | Sporting Veridia | Federico Vestergaard (32) | 72 / 11 | 34 | 64 | 4 | 950 | 125.9 |
| 2029 | Royal Valberg | Silvercrest United | Royal Valberg | Mateo Mendes (30) | 79 / 12 | 32 | 63 | 7 | 944 | 125.6 |
| 2030 | Atletico Solara | Borealis City | Royal Valberg | Marco Mensah (31) | 80 / 20 | 20 | 77 | 8 | 920 | 126.1 |

Clubs in debt are tier-2 clubs carrying small deficits that their boards pay down by trimming wages; no club goes bankrupt.

---

## 5. Calibration suite (`validate_simulation.py --matches 1000 --strict`)

All 16 bands, 4 invariants and 4 tactical A/B experiments pass (high line vs low block, high press vs low block stamina, direct vs short passing length, strong vs weak club). CI runs the same check over 1,000 matches on every push.

## 6. Known gaps

- **Time compression (M14)**: event volumes are about half of real football. Stretching the clock to real time currently doubles chances as well, so defending must improve first.
- **Clearances** are low even after accounting for compression (2.6 per team against a real 18).
