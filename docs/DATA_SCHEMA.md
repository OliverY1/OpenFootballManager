# Data Schema & Persistence Specification (v1.0.0)

Open Football Manager uses two clean, open persistence formats:
1. **JSON Data Packs** (`data/<pack_name>/`) for defining competitions, clubs, AI managers, and players.
2. **SQLite Career Saves** (`saves/<slot>.db`) with WAL checkpointing and 3 rolling backups (`.bak1`–`.bak3`).

For a step-by-step modding guide and CLI validation workflow, see [MODDING.md](MODDING.md).

---

## 1. JSON World Data Pack Layout

```text
data/<pack_id>/
├── world.json      # World metadata, competition pyramid & season config
├── clubs.json      # Clubs, stadiums, finances, coaching staff, AI managers, recruitment
└── players.json    # Complete player database with 33 attributes, contracts & histories
```

### `world.json`
- `id`: unique pack identifier (must be a single safe directory name)
- `name`, `version`, `author`, `description`, `start_date` (`YYYY-MM-DD`)
- `competition`: primary top-tier `Competition` definition
- `competitions`: optional array of multi-tier `Competition` objects (`id`, `name`, `country`, `tier`, `promotion_spots`, `continental_spots`, `relegation_spots`, `tie_breakers`, `current_season`)

### `clubs.json`
- Identity: `id`, `name`, `short_name`, `country`, `league_id`, `primary_color` (`#RRGGBB`), `secondary_color` (`#RRGGBB`)
- Infrastructure: `stadium_name`, `stadium_capacity`, `supporter_base`, `training_facilities` (1–20), `youth_facilities` (1–20)
- Status & Finances: `reputation` (1–10000), `finances` (`balance`, `wage_budget_weekly`, `transfer_budget`, `season_ticket_revenue`, `broadcast_revenue`, `commercial_revenue`), `board_expectation`
- Coaching Staff (`staff`): `head_coach_rating`, `attacking_coach`, `defensive_coach`, `fitness_coach`, `goalkeeping_coach`, `chief_scout`, `head_of_youth` (1–20)
- AI Manager (`manager`) & Recruitment (`recruitment`): preferred/secondary formations, mentality/pressing/directness biases, risk tolerance, youth preference, adaptability, target age range

### `players.json`
- Bio: `id`, `name`, `date_of_birth`, `nationality`, `club_id` (`null` for free agents), `shirt_number`, `position`, `secondary_positions`, `preferred_foot`, `height_cm`, `weight_kg`
- **33 Attributes on a strict 1–20 scale** (all validated by `validate_data_pack`):
  - `technical` (12): `finishing`, `passing`, `first_touch`, `dribbling`, `crossing`, `tackling`, `heading`, `long_shots`, `technique`, `gk_reflexes`, `gk_handling`, `gk_positioning`
  - `physical` (7): `acceleration`, `pace`, `stamina`, `strength`, `agility`, `balance`, `jumping`
  - `mental` (9): `decisions`, `anticipation`, `vision`, `composure`, `positioning`, `concentration`, `teamwork`, `work_rate`, `off_the_ball`
  - `personality` (5): `professionalism`, `ambition`, `determination`, `consistency`, `temperament`
- `contract`: `weekly_wage`, `expiry_year`, `release_clause`, `is_loan`, `loan_from_club_id`, plus optional `loan_original_wage` / `loan_original_expiry` (preserved on loan return)
- `development`: hidden `true_potential_ceiling`, `peak_age`, `development_rate`, `growth_accumulator`, `scout_confidence`, `scout_noise_seed`

---

## 2. SQLite Career Save Schema (`schema_version = 1`)

Each career save is a self-contained SQLite database stored in `saves/<slot>.db` (`PRAGMA journal_mode = WAL`, checkpointed via `PRAGMA wal_checkpoint(TRUNCATE)` before and after rolling `.bak1`–`.bak3` backup rotation):

- `save_meta`: key-value metadata (`schema_version`, `game_version`, `slot_name`, `user_club_id`, `user_club_name`, `current_date`, `current_matchday`, `season`, `seed`, `updated_at`)
- `world_snapshots`: serialized canonical `WorldState` JSON snapshot (`#[serde(default)]` on all evolved fields for forward/backward save compatibility)
- `match_history`: indexed table of completed matches (`fixture_id`, `matchday`, `date`, `home_club_id`, `away_club_id`, `home_goals`, `away_goals`, `home_xg`, `away_xg`, `stats_json`)
- `transfer_ledger`: indexed log of completed transfers and loans (`id`, `date`, `player_id`, `player_name`, `from_club_id`, `to_club_id`, `fee`, `weekly_wage`, `is_loan`)

---

## 3. Google Drive Cloud Save Sync (`app/electron/gdrive.cjs`)

When the player chooses **Google Drive** as their save destination:
- The engine writes and WAL-checkpoints `saves/<slot>.db` locally first.
- Electron uploads the binary `.db` file via Google Drive API v3 resumable uploads (any size) into a dedicated `OpenFootballManager/` folder in the user's Google Drive using the privacy-minimal `https://www.googleapis.com/auth/drive.file` scope (OAuth 2.0 PKCE with a Desktop app client ID and secret). An existing Drive copy of the slot is updated in place.
- Club name, season, matchday, date and the local save time (`saved_at`) are stored in Drive `appProperties` for instant Start Screen listing without downloading every database.
- Downloading a Drive save first compares times: if the local `<slot>.db` is newer, the player is asked before it is replaced. It then validates the `SQLite format 3` header, rotates local backups (`.bak1` → `.bak2` → `.bak3`), deletes stale `-wal`/`-shm` files, writes atomically, and loads via `ofm-bridge`.
- The OAuth client comes from `OFM_GDRIVE_CLIENT_ID`/`OFM_GDRIVE_CLIENT_SECRET`, then a key the player pasted (`saves/.gdrive_config.json`), then the client bundled at build time (`app/electron/gdrive-client.json`, gitignored).
- Tokens (`saves/.gdrive_auth.json`) record which client issued them and are discarded when they expire, are revoked, or the client changes. Credentials are stored with `0600` permissions inside the gitignored `saves/` directory.
