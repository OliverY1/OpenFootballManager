use chrono::Utc;
use ofm_world::WorldState;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

pub const CURRENT_SCHEMA_VERSION: u32 = 1;
pub const SCHEMA_VERSION: &str = "1";

#[derive(Debug, Error)]
pub enum SaveError {
    #[error("SQLite error: {0}")]
    Sql(#[from] rusqlite::Error),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Save file corrupted or missing snapshot")]
    Corrupted,
    #[error("This save was created by a newer version of Open Football Manager (schema v{found}; this build supports up to v{supported}). Please update the game to load it.")]
    UnsupportedSchemaVersion { found: u32, supported: u32 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveSlotInfo {
    pub slot_name: String,
    pub path: String,
    pub user_club_name: String,
    pub current_date: String,
    pub current_matchday: u32,
    pub season: u32,
    pub updated_at: String,
}

fn init_schema(conn: &Connection) -> Result<(), rusqlite::Error> {
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;

        CREATE TABLE IF NOT EXISTS save_meta (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS world_snapshots (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            world_json TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS match_history (
            fixture_id TEXT PRIMARY KEY,
            matchday INTEGER NOT NULL,
            date TEXT NOT NULL,
            home_club_id TEXT NOT NULL,
            away_club_id TEXT NOT NULL,
            home_goals INTEGER NOT NULL,
            away_goals INTEGER NOT NULL,
            home_xg REAL NOT NULL,
            away_xg REAL NOT NULL,
            stats_json TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS transfer_ledger (
            id TEXT PRIMARY KEY,
            date TEXT NOT NULL,
            player_id TEXT NOT NULL,
            player_name TEXT NOT NULL,
            from_club_id TEXT,
            to_club_id TEXT NOT NULL,
            fee INTEGER NOT NULL,
            weekly_wage INTEGER NOT NULL,
            is_loan INTEGER NOT NULL
        );
        ",
    )
}

pub fn sanitize_slot_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
        .collect();
    if cleaned.is_empty() {
        "career_save".to_string()
    } else {
        cleaned
    }
}

pub fn save_slot_path(saves_dir: &Path, slot_name: &str) -> PathBuf {
    saves_dir.join(format!("{}.db", sanitize_slot_name(slot_name)))
}

/// Resolves an existing save file path safely without path traversal.
/// Checks the canonical sanitized path first, then falls back to an exact single-component
/// filename stem (e.g., user-renamed `my career (1).db`) if present inside `saves_dir`.
fn resolve_existing_slot_path(saves_dir: &Path, slot_name: &str) -> Option<PathBuf> {
    let sanitized = save_slot_path(saves_dir, slot_name);
    if sanitized.exists() {
        return Some(sanitized);
    }
    let trimmed = slot_name.trim();
    if trimmed.is_empty()
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains("..")
        || trimmed.contains('\0')
    {
        return None;
    }
    let candidate_file = format!("{trimmed}.db");
    let mut comps = Path::new(&candidate_file).components();
    if matches!(
        (comps.next(), comps.next()),
        (Some(std::path::Component::Normal(_)), None)
    ) {
        let exact = saves_dir.join(candidate_file);
        if exact.is_file() {
            return Some(exact);
        }
    }
    None
}

/// Rotates up to 3 rolling backup snapshots (`.bak1`, `.bak2`, `.bak3`) before overwriting
/// an existing career save so multi-season careers are protected against accidental loss.
fn rotate_save_backups(db_path: &Path) {
    if !db_path.exists() {
        return;
    }
    let bak = |n: u8| -> PathBuf { PathBuf::from(format!("{}.bak{}", db_path.display(), n)) };
    let b3 = bak(3);
    let b2 = bak(2);
    let b1 = bak(1);
    if b3.exists() {
        let _ = fs::remove_file(&b3);
    }
    if b2.exists() {
        let _ = fs::rename(&b2, &b3);
    }
    if b1.exists() {
        let _ = fs::rename(&b1, &b2);
    }
    let _ = fs::copy(db_path, &b1);
}

/// Flushes any pending SQLite WAL frames into the main database file so rolling backups
/// (`.bak1`–`.bak3`) always contain a complete, self-contained snapshot.
fn checkpoint_wal(db_path: &Path) {
    if !db_path.exists() {
        return;
    }
    if let Ok(conn) = Connection::open(db_path) {
        let _ = conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
    }
}

/// Saves a full `WorldState` into a self-contained SQLite database with indexed
/// match_history and transfer_ledger tables for analytics & inspection.
pub fn save_career(saves_dir: &Path, slot_name: &str, world: &WorldState) -> Result<PathBuf, SaveError> {
    fs::create_dir_all(saves_dir)?;
    let db_path = save_slot_path(saves_dir, slot_name);
    checkpoint_wal(&db_path);
    rotate_save_backups(&db_path);
    let mut conn = Connection::open(&db_path)?;
    init_schema(&conn)?;

    let now = Utc::now().to_rfc3339();
    let world_json = serde_json::to_string(world)?;
    let club_name = world
        .clubs
        .get(&world.user_club_id)
        .map(|c| c.name.clone())
        .unwrap_or_else(|| world.user_club_id.clone());

    let tx = conn.transaction()?;

    let meta_pairs = [
        ("schema_version", SCHEMA_VERSION.to_string()),
        ("game_version", env!("CARGO_PKG_VERSION").to_string()),
        ("slot_name", sanitize_slot_name(slot_name)),
        ("user_club_id", world.user_club_id.clone()),
        ("user_club_name", club_name),
        ("current_date", world.current_date.clone()),
        ("current_matchday", world.current_matchday.to_string()),
        ("season", world.competition.current_season.to_string()),
        ("seed", world.seed.to_string()),
        ("updated_at", now.clone()),
    ];
    for (k, v) in &meta_pairs {
        tx.execute(
            "INSERT OR REPLACE INTO save_meta (key, value) VALUES (?1, ?2)",
            params![k, v],
        )?;
    }

    tx.execute(
        "INSERT OR REPLACE INTO world_snapshots (id, world_json, updated_at) VALUES (1, ?1, ?2)",
        params![world_json, now],
    )?;

    // Sync indexed match history (clear stale rows when overwriting an existing slot)
    tx.execute("DELETE FROM match_history", [])?;
    for rec in world.completed_matches.values() {
        let stats_json = serde_json::to_string(&rec.stats)?;
        tx.execute(
            "INSERT OR REPLACE INTO match_history
             (fixture_id, matchday, date, home_club_id, away_club_id, home_goals, away_goals, home_xg, away_xg, stats_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                rec.fixture_id,
                rec.matchday,
                rec.date,
                rec.home_club_id,
                rec.away_club_id,
                rec.home_goals,
                rec.away_goals,
                rec.stats.home.xg,
                rec.stats.away.xg,
                stats_json
            ],
        )?;
    }

    // Sync indexed transfer ledger
    tx.execute("DELETE FROM transfer_ledger", [])?;
    for tr in &world.transfers {
        tx.execute(
            "INSERT OR REPLACE INTO transfer_ledger
             (id, date, player_id, player_name, from_club_id, to_club_id, fee, weekly_wage, is_loan)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                tr.id,
                tr.date,
                tr.player_id,
                tr.player_name,
                tr.from_club_id,
                tr.to_club_id,
                tr.fee,
                tr.weekly_wage,
                if tr.is_loan { 1 } else { 0 }
            ],
        )?;
    }

    tx.commit()?;
    let _ = conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
    Ok(db_path)
}

pub fn load_career(saves_dir: &Path, slot_name: &str) -> Result<WorldState, SaveError> {
    let db_path = resolve_existing_slot_path(saves_dir, slot_name).ok_or(SaveError::Corrupted)?;
    let conn = Connection::open(&db_path)?;

    // P8: Validate schema_version before deserializing snapshot
    if let Ok(raw_ver) = conn.query_row(
        "SELECT value FROM save_meta WHERE key = 'schema_version'",
        [],
        |row| row.get::<_, String>(0),
    ) {
        let trimmed = raw_ver.trim();
        if !trimmed.is_empty() {
            let parsed = trimmed.parse::<u32>().map_err(|_| SaveError::Corrupted)?;
            if parsed > CURRENT_SCHEMA_VERSION {
                return Err(SaveError::UnsupportedSchemaVersion {
                    found: parsed,
                    supported: CURRENT_SCHEMA_VERSION,
                });
            }
        }
    }

    let world_json: String = conn
        .query_row(
            "SELECT world_json FROM world_snapshots WHERE id = 1",
            [],
            |row| row.get(0),
        )
        .map_err(|_| SaveError::Corrupted)?;
    let world: WorldState = serde_json::from_str(&world_json)?;
    Ok(world)
}

pub fn list_saves(saves_dir: &Path) -> Result<Vec<SaveSlotInfo>, SaveError> {
    if !saves_dir.exists() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(saves_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("db") {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        // Only list files that resolve_existing_slot_path can safely open
        if resolve_existing_slot_path(saves_dir, stem).is_none() {
            continue;
        }
        if let Ok(conn) = Connection::open(&path) {
            // Skip stray/corrupt .db files that do not contain a valid snapshot table row
            let has_snapshot: bool = conn
                .query_row(
                    "SELECT 1 FROM world_snapshots WHERE id = 1 LIMIT 1",
                    [],
                    |_| Ok(true),
                )
                .unwrap_or(false);
            if !has_snapshot {
                continue;
            }
            let get_meta = |key: &str| -> String {
                conn.query_row(
                    "SELECT value FROM save_meta WHERE key = ?1",
                    params![key],
                    |row| row.get::<_, String>(0),
                )
                .unwrap_or_default()
            };
            out.push(SaveSlotInfo {
                slot_name: stem.to_string(),
                path: path.to_string_lossy().to_string(),
                user_club_name: get_meta("user_club_name"),
                current_date: get_meta("current_date"),
                current_matchday: get_meta("current_matchday").parse().unwrap_or(1),
                season: get_meta("season").parse().unwrap_or(2026),
                updated_at: get_meta("updated_at"),
            });
        }
    }
    out.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    Ok(out)
}

/// Deletes a save slot `.db` file along with any WAL/SHM and `.bak1`–`.bak3` backup files.
pub fn delete_save(saves_dir: &Path, slot_name: &str) -> Result<(), SaveError> {
    let db_path = resolve_existing_slot_path(saves_dir, slot_name).ok_or(SaveError::Corrupted)?;
    fs::remove_file(&db_path)?;
    for suffix in ["-wal", "-shm", ".bak1", ".bak2", ".bak3"] {
        let extra = PathBuf::from(format!("{}{}", db_path.display(), suffix));
        if extra.exists() {
            let _ = fs::remove_file(extra);
        }
    }
    Ok(())
}

/// Renames an existing save slot to a sanitized destination name (refusing to overwrite an existing slot).
pub fn rename_save(saves_dir: &Path, old_slot: &str, new_slot_raw: &str) -> Result<String, SaveError> {
    let trimmed = new_slot_raw.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 40 {
        return Err(SaveError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Save name must be between 1 and 40 characters.",
        )));
    }
    let src_path = resolve_existing_slot_path(saves_dir, old_slot).ok_or(SaveError::Corrupted)?;
    let new_slot = sanitize_slot_name(trimmed);
    let dst_path = save_slot_path(saves_dir, &new_slot);
    if dst_path == src_path {
        return Ok(new_slot);
    }
    if dst_path.exists() {
        return Err(SaveError::Io(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            format!("A save named '{new_slot}' already exists."),
        )));
    }
    checkpoint_wal(&src_path);
    fs::rename(&src_path, &dst_path)?;
    for suffix in ["-wal", "-shm"] {
        let extra = PathBuf::from(format!("{}{}", src_path.display(), suffix));
        if extra.exists() {
            let _ = fs::remove_file(extra);
        }
    }
    if let Ok(conn) = Connection::open(&dst_path) {
        let _ = conn.execute(
            "INSERT OR REPLACE INTO save_meta (key, value) VALUES ('slot_name', ?1)",
            params![new_slot],
        );
        let _ = conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
    }
    Ok(new_slot)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack_loader::create_world_from_pack;
    use std::path::PathBuf;

    #[test]
    fn sqlite_save_and_reload_roundtrip() {
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let pack_dir = manifest_dir.join("../../data/default_world");
        let world = create_world_from_pack(&pack_dir, "club_nordhaven", 2026).unwrap();

        let tmp_dir = std::env::temp_dir().join("ofm_test_saves");
        let _ = fs::remove_dir_all(&tmp_dir);
        save_career(&tmp_dir, "test_slot", &world).unwrap();

        let saves = list_saves(&tmp_dir).unwrap();
        assert_eq!(saves.len(), 1);
        assert_eq!(saves[0].user_club_name, "FC Nordhaven");

        let loaded = load_career(&tmp_dir, "test_slot").unwrap();
        assert_eq!(loaded.seed, world.seed);
        assert_eq!(loaded.clubs.len(), world.clubs.len());
        assert_eq!(loaded.players.len(), world.players.len());
        assert_eq!(loaded.fixtures.len(), world.fixtures.len());

        // Missing save slot must return Err without creating an empty .db file
        assert!(load_career(&tmp_dir, "does_not_exist").is_err());
        assert!(!save_slot_path(&tmp_dir, "does_not_exist").exists());

        // Second save checkpoints WAL and rotates a complete loadable .bak1 backup
        save_career(&tmp_dir, "test_slot", &world).unwrap();
        let bak1 = PathBuf::from(format!("{}.bak1", save_slot_path(&tmp_dir, "test_slot").display()));
        assert!(bak1.exists());
        let bak_conn = Connection::open(&bak1).unwrap();
        let bak_json: String = bak_conn
            .query_row("SELECT world_json FROM world_snapshots WHERE id = 1", [], |r| r.get(0))
            .unwrap();
        let bak_world: WorldState = serde_json::from_str(&bak_json).unwrap();
        assert_eq!(bak_world.seed, world.seed);

        // P6: User-renamed save file with spaces/parentheses is listed AND loadable,
        // while a stray empty .db without world_snapshots is not listed.
        let spaced = tmp_dir.join("my career (1).db");
        fs::copy(save_slot_path(&tmp_dir, "test_slot"), &spaced).unwrap();
        let stray = tmp_dir.join("not_a_save.db");
        let _stray_conn = Connection::open(&stray).unwrap();
        let saves_after = list_saves(&tmp_dir).unwrap();
        assert!(saves_after.iter().any(|s| s.slot_name == "my career (1)"));
        assert!(!saves_after.iter().any(|s| s.slot_name == "not_a_save"));
        let loaded_spaced = load_career(&tmp_dir, "my career (1)").unwrap();
        assert_eq!(loaded_spaced.seed, world.seed);

        // P8: Future schema_version must be rejected with UnsupportedSchemaVersion
        let future_path = save_slot_path(&tmp_dir, "future_save");
        fs::copy(save_slot_path(&tmp_dir, "test_slot"), &future_path).unwrap();
        {
            let fconn = Connection::open(&future_path).unwrap();
            fconn
                .execute(
                    "INSERT OR REPLACE INTO save_meta (key, value) VALUES ('schema_version', '99')",
                    [],
                )
                .unwrap();
        }
        let err = load_career(&tmp_dir, "future_save").unwrap_err();
        assert!(
            matches!(
                err,
                SaveError::UnsupportedSchemaVersion {
                    found: 99,
                    supported: CURRENT_SCHEMA_VERSION
                }
            ),
            "expected UnsupportedSchemaVersion, got: {err}"
        );

        let _ = fs::remove_dir_all(&tmp_dir);
    }
}
