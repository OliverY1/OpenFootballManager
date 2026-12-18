# Contributing to Open Football Manager

Thank you for helping build a realistic, open-source football management simulation!

## Core Engineering Rules

1. **No fake simulation**: Every feature must be backed by genuine simulation logic. Do not generate predetermined match scores and animate them afterwards, and do not fabricate statistics.
2. **Determinism is sacred**: Never use `rand::thread_rng()`, system timestamps, or `HashMap` iteration order for simulation decisions. Use `ofm_core::rng::DeterministicRng` and `BTreeMap` / sorted slices.
3. **Renderer never decides outcomes**: All game rules live in `engine/`. Godot (`client/`) only displays snapshots and sends user commands.
4. **Calibrate with data**: Any change to match physics, shot probabilities, passing, or pressing MUST be validated with `./scripts/run_validation.sh` (batch simulation benchmark) and compared against real football statistics.

## Development Workflow

```bash
# Run all Rust unit and integration tests
cargo test --workspace

# Run Clippy linter
cargo clippy --workspace --all-targets

# Build release engine & bridge
./scripts/build.sh

# Run scientific calibration benchmark (200 matches)
./scripts/run_validation.sh
```

## Pull Request Checklist

- [ ] `cargo test --workspace` passes
- [ ] `cargo clippy --workspace` passes with zero warnings
- [ ] Determinism verified (identical seed produces identical output)
- [ ] Simulation changes include before/after benchmark output from `research/validate_simulation.py`
- [ ] Documentation updated (`docs/` or `CHANGELOG.md`)
