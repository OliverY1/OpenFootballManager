#!/usr/bin/env python3
"""
Scientific validation & calibration suite for Open Football Manager's 2D spatial match engine.
Runs N full 90-minute matches via `ofm-cli` and compares simulated statistical distributions
against real-world European top-5 league football benchmarks (FBref / Opta / StatsBomb).
Also runs tactical & attribute differentiation experiments.
"""

import argparse
import json
import subprocess
import sys
from pathlib import Path
import numpy as np

REPO_ROOT = Path(__file__).resolve().parent.parent

# Evidence-based European top-5 league target bands
BENCHMARKS = {
    "goals_per_match": (2.20, 3.25, 2.75),
    "shots_per_match": (18.0, 32.0, 24.5),
    "sot_ratio_pct": (27.0, 44.0, 34.0),
    "shot_conversion_pct": (8.0, 14.5, 11.2),
    "pass_accuracy_pct": (70.0, 88.0, 81.0),
    "corners_per_match": (4.5, 14.5, 10.0),
    "fouls_per_match": (13.0, 31.0, 22.0),
    "yellows_per_match": (1.8, 5.8, 3.8),
    "offsides_per_match": (1.0, 6.5, 3.6),
    "draw_rate_pct": (16.0, 35.0, 25.0),
    "avg_end_stamina": (0.42, 0.84, 0.65),
}


def find_cli_binary() -> Path:
    release = REPO_ROOT / "target" / "release" / "ofm-cli"
    if release.exists():
        return release
    debug = REPO_ROOT / "target" / "debug" / "ofm-cli"
    if debug.exists():
        return debug
    raise FileNotFoundError("ofm-cli binary not found. Run `cargo build --release --bin ofm-cli` first.")


def run_json(cmd):
    res = subprocess.run(cmd, cwd=REPO_ROOT, capture_output=True, text=True, check=True)
    return json.loads(res.stdout)


def main():
    parser = argparse.ArgumentParser(description="Validate Open Football Manager simulation realism.")
    parser.add_argument("--matches", type=int, default=120, help="Number of full matches to simulate")
    parser.add_argument("--tactics-matches", type=int, default=20, help="Matches per tactical experiment")
    parser.add_argument("--seed", type=int, default=10001, help="Base deterministic seed")
    parser.add_argument("--strict", action="store_true", help="Exit non-zero if any benchmark band fails")
    args = parser.parse_args()

    cli = find_cli_binary()
    print(f"Running {args.matches} full 90-minute 2D spatial matches via {cli.name}...")
    data = run_json([
        str(cli), "benchmark",
        "--matches", str(args.matches),
        "--pack", "data/default_world",
        "--seed", str(args.seed),
    ])

    matches = data["matches"]
    n = len(matches)
    elapsed_s = data["elapsed_ms"] / 1000.0
    print(f"Simulated {n} matches in {elapsed_s:.2f}s ({n / max(elapsed_s, 0.001):.1f} matches/sec)\n")

    goals = np.array([m["home_goals"] + m["away_goals"] for m in matches], dtype=float)
    xg_tot = np.array([m["home_xg"] + m["away_xg"] for m in matches], dtype=float)
    shots = np.array([m["home_shots"] + m["away_shots"] for m in matches], dtype=float)
    sot = np.array([m["home_sot"] + m["away_sot"] for m in matches], dtype=float)
    pass_acc = np.array([(m["home_pass_acc"] + m["away_pass_acc"]) / 2.0 for m in matches], dtype=float)
    corners = np.array([m["home_corners"] + m["away_corners"] for m in matches], dtype=float)
    fouls = np.array([m["home_fouls"] + m["away_fouls"] for m in matches], dtype=float)
    yellows = np.array([m["home_yellows"] + m["away_yellows"] for m in matches], dtype=float)
    reds = np.array([m["home_reds"] + m["away_reds"] for m in matches], dtype=float)
    offsides = np.array([m["home_offsides"] + m["away_offsides"] for m in matches], dtype=float)
    stamina = np.array([(m["home_avg_end_stamina"] + m["away_avg_end_stamina"]) / 2.0 for m in matches], dtype=float)

    home_wins = sum(1 for m in matches if m["home_goals"] > m["away_goals"])
    draws = sum(1 for m in matches if m["home_goals"] == m["away_goals"])
    away_wins = sum(1 for m in matches if m["away_goals"] > m["home_goals"])

    metrics = {
        "goals_per_match": float(goals.mean()),
        "shots_per_match": float(shots.mean()),
        "sot_ratio_pct": float((sot.sum() / max(shots.sum(), 1.0)) * 100.0),
        "shot_conversion_pct": float((goals.sum() / max(shots.sum(), 1.0)) * 100.0),
        "pass_accuracy_pct": float(pass_acc.mean()),
        "corners_per_match": float(corners.mean()),
        "fouls_per_match": float(fouls.mean()),
        "yellows_per_match": float(yellows.mean()),
        "offsides_per_match": float(offsides.mean()),
        "draw_rate_pct": float(draws / n * 100.0),
        "avg_end_stamina": float(stamina.mean()),
    }

    print("=== MATCH SIMULATION CALIBRATION REPORT ===")
    print(f"{'Metric':<24} {'Simulated':>10} {'Target Band':>18} {'Real Ref':>10} {'Status':>8}")
    print("-" * 76)
    failures = []
    for k, (lo, hi, ref) in BENCHMARKS.items():
        val = metrics[k]
        ok = lo <= val <= hi
        status = "PASS" if ok else "TUNE"
        if not ok:
            failures.append((k, val, lo, hi))
        print(f"{k:<24} {val:>10.2f} {f'[{lo:.2f}, {hi:.2f}]':>18} {ref:>10.2f} {status:>8}")

    print("-" * 76)
    print(f"xG per match:            {xg_tot.mean():.2f} (Goals/xG ratio: {goals.sum()/max(xg_tot.sum(), 1e-5):.2f})")
    print(f"Results split:           Home {home_wins/n*100:.1f}% | Draw {draws/n*100:.1f}% | Away {away_wins/n*100:.1f}%")
    print(f"Red cards / match:       {reds.mean():.3f}")
    if home_wins <= away_wins:
        failures.append(("home_advantage", home_wins / n, away_wins / n, 1.0))

    # Run tactical & attribute differentiation verification
    print(f"\nRunning tactical & attribute A/B experiments ({args.tactics_matches} matches each)...")
    tac = run_json([
        str(cli), "tactics-check",
        "--matches", str(args.tactics_matches),
        "--pack", "data/default_world",
        "--seed", str(args.seed + 50000),
    ])

    print("=== TACTICAL & ATTRIBUTE DIFFERENTIATION ===")
    checks = [
        ("High Line > Low Block def line X",
         tac["high_press_avg_def_line_x"] > tac["low_block_avg_def_line_x"] + 4.0,
         f"{tac['high_press_avg_def_line_x']:.1f}m vs {tac['low_block_avg_def_line_x']:.1f}m"),
        ("High Press drains more stamina than Low Block",
         tac["high_press_avg_end_stamina"] < tac["low_block_avg_end_stamina"] - 0.02,
         f"{tac['high_press_avg_end_stamina']:.3f} vs {tac['low_block_avg_end_stamina']:.3f}"),
        ("Direct Passing avg length > Short Passing",
         tac["direct_pass_avg_len"] > tac["short_pass_avg_len"] + 1.0,
         f"{tac['direct_pass_avg_len']:.1f}m vs {tac['short_pass_avg_len']:.1f}m"),
        ("Strong club beats Weak club reliably",
         tac["strong_vs_weak_win_rate"] >= 0.50 and tac["strong_vs_weak_gd"] > 0.4,
         f"win_rate={tac['strong_vs_weak_win_rate']*100:.1f}%, avg_gd={tac['strong_vs_weak_gd']:+.2f}"),
    ]
    for label, ok, detail in checks:
        print(f"  [{'PASS' if ok else 'FAIL'}] {label:<46} ({detail})")
        if not ok:
            failures.append((label, detail, "expected", "pass"))

    # Save latest benchmark report to research/benchmarks/latest_report.json
    report_dir = REPO_ROOT / "research" / "benchmarks"
    report_dir.mkdir(parents=True, exist_ok=True)
    with open(report_dir / "latest_report.json", "w", encoding="utf-8") as f:
        json.dump({
            "matches_simulated": n,
            "elapsed_seconds": round(elapsed_s, 3),
            "metrics": metrics,
            "xg_per_match": float(xg_tot.mean()),
            "home_win_pct": round(home_wins / n * 100.0, 2),
            "draw_pct": round(draws / n * 100.0, 2),
            "away_win_pct": round(away_wins / n * 100.0, 2),
            "tactics_experiments": tac,
            "failures": [str(x) for x in failures],
        }, f, indent=2)

    if failures:
        print(f"\nCalibration check finished with {len(failures)} items outside target bands.")
        if args.strict:
            sys.exit(1)
    else:
        print("\nALL SCIENTIFIC CALIBRATION & TACTICAL DIFFERENTIATION CHECKS PASSED!")


if __name__ == "__main__":
    main()
