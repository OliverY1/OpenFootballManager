# Simulation Model & Calibration Reference (v0.1.0)

This document details the mathematical models inside `ofm-match`, `ofm-analytics`, and `ofm-world`, along with explicit simplifications in v0.1.0.

---

## 1. Pitch Geometry & Coordinate System

- Standard FIFA pitch: **105.0 m × 68.0 m** (`x ∈ [0, 105]`, `y ∈ [0, 68]`, height `z ≥ 0`).
- Goals: width `7.32 m` (`y ∈ [30.34, 37.66]`), crossbar height `2.44 m`.
- Penalty area: `16.5 m × 40.32 m`; 6-yard box: `5.5 m × 18.32 m`; Penalty spot: `11.0 m` from goal line.
- First half: Home attacks `+x` (toward `x = 105`), Away attacks `-x` (toward `x = 0`). Ends switch at half-time.
- Fixed simulation timestep: `dt = 0.1 s` (10 ticks per match second; 54,000 base ticks per 90-minute match + dynamic stoppage time).

---

## 2. Ball Physics

The ball maintains 3D position `(x, y, z)` and velocity `(vx, vy, vz)`:

- **Airborne (`z > 0` or `vz > 0`)**:
  - Gravity: `vz -= 9.81 * dt`
  - Aerodynamic drag: `v *= (1 - 0.035 * |v| * dt)` (clamped)
  - Turf bounce on `z <= 0`: `vz = -vz * 0.54` (zeroed below `0.45 m/s`), horizontal speed damped by `0.82`.
- **Rolling (`z == 0`)**:
  - Grass rolling deceleration: `|v| = max(0, |v| - 2.65 * dt)` (real wet/short turf deceleration is ~2.2–3.0 m/s²).
- **Kick Types**:
  - *Ground Pass*: `vz = 0`, speed sized to arrive at ~4–6 m/s at target distance (`v = sqrt(v_arrive^2 + 2 * a_roll * d)`).
  - *Through Ball*: targets leading point ahead of teammate velocity vector, weighted into space behind defensive line.
  - *Lofted Pass / Cross*: ballistic arc with `vz` computed for flight time `T`, travels above ground interception height (`z > 1.85 m`) during mid-flight.
  - *Shot*: aims at optimal gap between GK and posts; velocity (`18–31 m/s`) and angular dispersion depend on `finishing` / `long_shots` / `heading`, `composure`, `technique`, `balance`, weak-foot penalty, and defensive pressure.

---

## 3. Player Kinematics & Fatigue

Every player is simulated independently:

- **Top Speed**: `v_max = (6.3 + (pace - 1) / 19.0 * 3.1) * stamina_factor` (ranges from ~6.3 m/s to ~9.4 m/s — matching real football sprint tracking data of 23–34 km/h).
- **Acceleration**: `a_max = (3.0 + (acceleration - 1) / 19.0 * 2.8) * stamina_factor`.
- **Turning / Inertia**: Desired velocity change is limited by `agility` and `balance`, preventing instant 180° turns.
- **Stamina Model**:
  - Normalized `[0.0, 1.0]`, starts at player's pre-match condition.
  - Drain scales non-linearly with speed ratio `(speed / v_max)^2` and inversely with `stamina` attribute (`1–20`).
  - Mild recovery during low-intensity walking/standing and `+0.10` recovery at half-time.
  - Fatigue multiplier: `0.72 + 0.28 * sqrt(stamina)` on physical output, plus reduced technical precision when `stamina < 0.45`.

---

## 4. Tactical Positioning & Decision Making

- **Anchor Shift**: Base formation anchor shifts dynamically with ball coordinates, possession phase, mentality, playing width, and defensive line height.
- **Role Modifiers**: Each role applies concrete spatial offsets and action-utility weights (e.g., `InvertedFullBack` shifts inward by ~10–14 m in possession; `SweeperKeeper` advances up to 18–26 m when team uses High/Very High defensive line; `InsideForward` cuts diagonally toward half-space and prioritizes shooting on stronger foot).
- **Coordinated Pressing**: Out of possession, a team coordinator assigns **1 primary presser** (and 1 secondary support presser in High Press / Gegenpress) based on distance and pressing trigger height, while remaining teammates hold compact zonal shape and shadow passing lanes.
- **Utility-Based Ball Decisions**: Ball carrier evaluates Shoot, Pass (short/progressive/switch/through-ball/cross), Dribble/Carry, and Clearance using spatial geometry, teammate openness, opponent cover shadows, passer `vision`/`decisions`, and team tactical instructions.

---

## 5. Evidence-Based Expected Goals (xG) Model

`ofm-analytics` computes xG via a logistic model calibrated to real-world football data:

```
logit(xG) = β0 + β_dist * distance + β_angle * visible_goal_angle
          + β_header * is_header + β_pressure * pressure_index
          + β_one_on_one * is_1v1 + β_counter * is_counter
```

Penalties are assigned the empirical constant `0.76`. Every shot event logs exact coordinates, shot type, pressure, and computed xG; assists inherit the exact xG as `xA`.

---

## 6. Scientific Validation Benchmarks

Target ranges derived from European top-5 league multi-season averages (FBref / Opta / StatsBomb):

| Metric | Real-World Reference | v0.1.0 Target Band |
|--------|---------------------|--------------------|
| Goals / match | ~2.75 | 2.30 – 3.10 |
| Total shots / match | ~24.5 | 18.0 – 30.0 |
| Shots on target % | ~34% | 28% – 44% |
| Shot conversion % | ~11% | 8.5% – 14.0% |
| Pass completion % | ~81% | 72% – 87% |
| Corners / match | ~10.0 | 5.0 – 14.0 |
| Fouls / match | ~22.0 | 14.0 – 30.0 |
| Yellow cards / match | ~3.8 | 2.0 – 5.5 |
| Offsides / match | ~3.6 | 1.5 – 6.0 |
| Draw rate | ~25% | 18% – 33% |
| Home win > Away win | ~45% vs ~30% | Home win% > Away win% |

---

## 7. Explicit v0.1.0 Simplifications & Known Limitations

To uphold engineering honesty, the following are explicitly simplified in v0.1.0:
1. **Single-tier playable league (16 clubs, 30 matchdays)** with promotion/relegation zone markers and multi-tier data structures ready for v0.2 multi-league expansion.
2. **Aerial duels & curve/Magnus physics**: Ball uses realistic 3D parabolic gravity + drag + bounce, but lateral Magnus swerve spin is simplified in v0.1.0.
3. **Set-piece routines**: Corners, free kicks, throw-ins, goal kicks, and penalties are fully simulated spatially with walls/marking, though custom user-drawn set-piece routine editors are deferred to v0.2.
4. **Scouting & Transfers**: Foundations for dynamic valuations, transfer offers, loans, free agents, contract renewals, and uncertain potential estimates are implemented; multi-club bidding wars, agents, and international transfer windows are scheduled for v0.2.
5. **Injuries & Training**: Match knocks/fatigue and monthly age/minutes/facility/personality-driven attribute development run end-to-end; granular weekly training schedules are scheduled for v0.2.
