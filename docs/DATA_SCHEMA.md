# Data Schema & Modding Specification (v0.1.0)

Open Football Manager uses two clean persistence formats:
1. **JSON Data Packs** (`data/<pack_name>/`) for defining leagues, clubs, managers, and players.
2. **SQLite Databases** (`saves/<slot>.db`) for saving and loading active careers.

---

## 1. JSON World Data Pack Layout

```
data/default_world/
├── world.json      # World metadata, competition definition, season config
├── clubs.json      # Clubs, stadiums, finances, AI managers, recruitment profiles
└── players.json    # Complete player database with attributes, contracts, histories
```

### `world.json`
- `id`: unique pack identifier (e.g. `"default_world"`)
- `name`, `version`, `author`, `description`
- `start_date`: ISO-8601 date (`"2026-08-01"`)
- `competition`: `{ id, name, country, tier, rounds, promotion_spots, relegation_spots, tie_breakers }`

### `clubs.json`
Array of `ClubSeed` objects:
- Identity: `id`, `name`, `short_name`, `country`, `primary_color`, `secondary_color`
- Infrastructure: `stadium_name`, `stadium_capacity`, `training_facilities` (1–20), `youth_facilities` (1–20), `supporter_base`
- Status & Finance: `reputation` (1–10000), `balance`, `wage_budget`, `transfer_budget`, `board_expectation`
- AI Manager: `manager` (`name`, `nationality`, `preferred_formation`, `mentality`, `pressing`, `directness`, `risk_tolerance`, `youth_preference`, `adaptability`)
- Recruitment philosophy: `target_age_min`, `target_age_max`, `prefer_domestic`, `buy_low_sell_high`

### `players.json`
Array of `PlayerSeed` objects:
- Bio: `id`, `name`, `date_of_birth`, `nationality`, `club_id` (nullable for free agents), `shirt_number`, `position`, `secondary_positions`, `preferred_foot`, `height_cm`, `weight_kg`
- Attributes (1–20 scale):
  - `technical`: `finishing`, `passing`, `first_touch`, `dribbling`, `crossing`, `tackling`, `heading`, `long_shots`, `technique`, `goalkeeping_reflexes`, `goalkeeping_handling`, `goalkeeping_positioning`
  - `physical`: `acceleration`, `pace`, `stamina`, `strength`, `agility`, `balance`, `jumping`
  - `mental`: `decisions`, `anticipation`, `vision`, `composure`, `positioning`, `concentration`, `teamwork`, `work_rate`, `off_the_ball`
- Personality (1–20): `professionalism`, `ambition`, `determination`, `consistency`, `temperament`
- Development: `true_potential_ceiling` (hidden from user; exposed only via noisy scout ranges), `development_curve`
- Contract: `weekly_wage`, `expiry_year`, `release_clause`

---

## 2. SQLite Career Save Schema (`schema_version = 1`)

Each career save is a self-contained SQLite file stored in `saves/<save_name>.db` with WAL mode enabled:

- `save_meta`: key-value metadata (`schema_version`, `game_version`, `save_name`, `user_club_id`, `current_date`, `season`, `seed`, `updated_at`)
- `world_snapshots`: serialized canonical `WorldState` JSON document with checksum integrity verification
- `match_history`: indexed table of completed matches (`fixture_id`, `matchday`, `home_club_id`, `away_club_id`, `home_goals`, `away_goals`, `home_xg`, `away_xg`, `stats_json`, `events_json`) for fast querying and Python analytics inspection
- `transfer_ledger`: indexed log of completed transfers and loans (`id`, `date`, `player_id`, `from_club_id`, `to_club_id`, `fee`, `is_loan`, `weekly_wage`)

Because `match_history` and `transfer_ledger` are stored in normalized relational tables alongside the canonical snapshot, researchers can inspect any saved career directly with `sqlite3` or Python!
