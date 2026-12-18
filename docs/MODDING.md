# Open Football Manager — Modding SDK Guide (v0.9.0)

Open Football Manager is 100% data-driven. Any community creator can build custom nations, real or fictional leagues, historical databases, or fantasy pyramids simply by placing a folder inside `data/`.

## 1. Data Pack Directory Layout

Every data pack is a subdirectory under `data/<pack_id>/` containing three JSON files:

```text
data/
  my_custom_league/
    world.json     # Pack metadata, start date, and competition hierarchy (Tier 1, Tier 2, ...)
    clubs.json     # Club identities, kit hex colors, stadiums, finances, staff & AI managers
    players.json   # Players (1-20 Technical / Physical / Mental / Personality attributes, contracts, club_id or null for free agents)
```

Packs placed in `data/` are **automatically discovered** on the Start Screen and validated before launching a career.

## 2. Schema Requirements & Validation Rules

Run the official CLI validator at any time before sharing a pack:

```bash
./target/release/ofm-cli validate-pack --pack data/my_custom_league
```

The validator enforces:
1. **Valid JSON schemas** matching `WorldManifest`, `Vec<Club>`, and `Vec<Player>`.
2. **Unique IDs** across all competitions, clubs, and players.
3. **Even club counts** (`>= 2`) in every league competition so double round-robin fixtures balance cleanly.
4. **Valid referential links**: every club's `league_id` matches a defined competition, and every player's `club_id` (unless `null` for a free agent) matches a defined club.
5. **Squad completeness**: at least **16 players** and **1 goalkeeper** per club (warnings issued below 20 players or 2 goalkeepers).
6. **Attribute bounds**: all player technical, physical, mental, and personality attributes must be integers in `1..=20`.
7. **Kit colors**: `#RRGGBB` hex strings for `primary_color` and `secondary_color`.

## 3. Benchmarking Your Custom Database

You can run our parallelized Monte Carlo calibration suite against your custom pack to verify goal rates, scorelines, and tactical balance across thousands of simulated 90-minute matches:

```bash
./target/release/ofm-cli benchmark --pack data/my_custom_league --matches 1000 --summary-only
```

## 4. Save Backup Safety

Whenever you save a career to `saves/<slot>.db`, Open Football Manager automatically rotates up to **3 rolling backups** (`<slot>.db.bak1`, `.bak2`, `.bak3`) before writing the new snapshot.
