# Simulation Model & Calibration Reference (v1.0.0)

This document details the physics, spatial intelligence, probability models, and scientific validation benchmarks inside `ofm-match`, `ofm-analytics`, and `ofm-world` as shipped in **v1.0.0**.

---

## 1. Pitch Geometry & Match Clock

- Standard FIFA pitch: **105.0 m × 68.0 m** (`x ∈ [0, 105]`, `y ∈ [0, 68]`, height `z ≥ 0`).
- Goals: width `7.32 m` (`y ∈ [30.34, 37.66]`), crossbar height `2.44 m`.
- Penalty area: `16.5 m × 40.32 m`; 6-yard box: `5.5 m × 18.32 m`; Penalty spot: `11.0 m` from goal line.
- First half: Home attacks `+x` (toward `x = 105`), Away attacks `-x` (toward `x = 0`). Ends switch at half-time (and between Extra Time halves in knockout ties).
- Fixed physics timestep: `dt = 0.1 s` (`10 Hz`), with **`TICKS_PER_MINUTE = 150`** (15 real-life seconds at true `1x` normal player speed = 1 match minute; `13,500` base ticks per 90 minutes + dynamic stoppage time capped at 6 min H1 / 8 min H2).

---

## 2. 3D Ball Physics & Weather

The ball maintains 3D position `(x, y, z)`, velocity `(vx, vy, vz)`, and lateral/top spin:

- **Airborne (`z > 0` or `vz > 0`)**:
  - Gravity: `vz -= 9.81 * dt`
  - Aerodynamic drag, wind vector drift (`wind_x`, `wind_y`), and **Magnus lateral swerve** driven by spin.
  - Turf bounce on `z <= 0`: restitution adjusted by `pitch_wetness`, horizontal speed damped on impact.
- **Rolling (`z == 0`)**:
  - Grass rolling deceleration scaled by pitch surface wetness (wet turf skids faster; heavy rain slows passes slightly).
- **Kick Types**: Ground passes, leading through balls, lofted switches/crosses, driven/placed shots, headers, free kicks over 4-man walls, corners (Near Post / Far Post / Short / Mixed), and penalty kicks.
- **Collision Ordering**: Goalkeeper diving save checks (evaluated against live curved/wind-drifted trajectories toward the goal mouth) and defender shot-block checks execute **before** goal-line boundary checks on every tick so fast/close-range shots cannot tunnel past keepers.

---

## 3. Player Kinematics, Matchday Form & Fatigue

Every player is simulated independently:

- **Top Speed**: `v_max = (6.3 + (pace - 1) / 19.0 * 3.1) * stamina_factor` (~6.3–9.4 m/s, matching real sprint tracking data of 23–34 km/h).
- **Acceleration & Turning**: Bounded by `acceleration`, `agility`, and `balance`, preventing instant 180° turns.
- **Stamina & Fatigue**: Non-linear drain proportional to `(speed / v_max)^2` and inversely scaled by `stamina` and weather `stamina_mult`. Half-time breather restores stamina; extra-time transitions provide brief recovery.
- **Matchday Form & Realistic Upsets**: Consistency-driven per-match form, rare inspired goalkeeper performances, and subtle underdog grit / favorite complacency produce authentic giant-killing upsets without artificial scripting.

---

## 4. Tactical Intelligence & Spatial Valuation

- **Dual-Phase Shapes**: Teams maintain separate In-Possession and optional Out-of-Possession formation anchors, shifted dynamically by ball location, mentality, width, defensive line height, and the active `offside_trap` flag.
- **18 Behavioral Roles**: Concrete spatial offsets and action weights (e.g., `InvertedFullBack` tucks into central midfield in possession; `SweeperKeeper` sweeps behind a high line; `InsideForward` attacks half-spaces; `Mezzala` creates wide midfield overloads).
- **Pitch Control & Expected Threat (`xT`)**: Ball carriers combine Spearman-style space ownership, `xT` zone progression, cover-shadow interception risk, and personal `vision`/`decisions`/`composure` to choose between passing, carrying, crossing, clearing, or shooting.
- **Coordinated Pressing**: Out of possession, teams assign primary and secondary pressers based on pressing intensity and opposition instructions (`tight_mark_strikers`, `press_playmakers`, `show_onto_weaker_foot`) while teammates hold compact zonal lanes.

---

## 5. Evidence-Based Expected Goals (xG) & Telemetry

`ofm-analytics` computes xG via a calibrated logistic model:

```text
logit(xG) = -1.28 + β_dist * distance + β_angle * visible_goal_angle
          + β_header * is_header + β_pressure * pressure_index
          + β_one_on_one * is_1v1 + β_counter * is_counter
```

Penalties receive the empirical constant `0.76`. Own goals never credit the defender with a goal or distort shot xG logs. Every match also records per-player average attacking positions (`avg_x`, `avg_y`, `touches`), completed **Pass Network** links, **12×8 Possession Heatmaps**, and **Field Tilt %** strictly from simulated ticks and events.

---

## 6. Scientific Validation Benchmarks

Verified via `research/validate_simulation.py --matches 100 --strict` (all 15/15 checks passing) and the 10,000-match Monte Carlo suite ([CALIBRATION_10K_REPORT.md](CALIBRATION_10K_REPORT.md)):

| Metric | Real-World Ref | Target Band | v1.0.0 Verified (100-Match Strict) | Status |
|--------|---------------|-------------|------------------------------------|--------|
| Goals / match | 2.75 | [2.20, 3.25] | **2.86** | PASS |
| Shots / match | 24.50 | [18.00, 32.00] | **20.55** | PASS |
| Shots on target % | 34.0% | [27.0%, 44.0%] | **31.87%** | PASS |
| Shot conversion % | 11.2% | [8.0%, 14.5%] | **13.92%** | PASS |
| Pass completion % | 81.0% | [70.0%, 88.0%] | **73.20%** | PASS |
| Corners / match | 10.00 | [4.50, 14.50] | **5.99** | PASS |
| Fouls / match | 22.00 | [13.00, 31.00] | **13.89** | PASS |
| Yellow cards / match | 3.80 | [1.80, 5.80] | **2.02** | PASS |
| Red cards / match | 0.16 | ~0.12 – 0.22 | **0.15** | PASS |
| Offsides / match | 3.60 | [1.00, 6.50] | **3.93** | PASS |
| Draw rate % | 25.0% | [16.0%, 35.0%] | **25.00%** | PASS |
| Home / Draw / Away | 45% / 25% / 30% | Home > Away | **46.0% / 25.0% / 29.0%** | PASS |
| xG / match (Goals/xG) | ~2.75 (1.00) | ~0.85 – 1.25 | **2.44 (1.17)** | PASS |

**Tactical & Attribute Differentiation A/B Checks (4/4 PASS)**:
- High Line vs Low Block average defensive line: **48.7m vs 20.5m**
- High Press vs Low Block end-of-match stamina: **0.509 vs 0.684**
- Direct Passing vs Short Passing average pass length: **25.6m vs 16.4m**
- Strong Club vs Weak Club reliability: **50.0% win rate, +0.80 avg GD**
