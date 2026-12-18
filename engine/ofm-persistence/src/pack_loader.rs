use ofm_core::{Club, Competition, Player, Position};
use ofm_world::WorldState;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PackError {
    #[error("I/O error reading data pack: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON parse error in data pack: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Data pack validation error: {0}")]
    Invalid(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub start_date: String,
    pub competition: Competition,
    #[serde(default)]
    pub competitions: Vec<Competition>,
}

#[derive(Debug, Clone)]
pub struct LoadedDataPack {
    pub manifest: WorldManifest,
    pub clubs: Vec<Club>,
    pub players: Vec<Player>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataPackValidationReport {
    pub dir_name: String,
    pub pack_id: String,
    pub pack_name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub valid: bool,
    pub competitions_count: usize,
    pub clubs_count: usize,
    pub players_count: usize,
    pub free_agents_count: usize,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

fn is_valid_hex_color(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())
}

/// Validates a JSON data pack directory for schema correctness, referential integrity,
/// squad depth, goalkeepers, hex colors, and attribute bounds (1..=20).
pub fn validate_data_pack(dir: &Path) -> DataPackValidationReport {
    let dir_name = dir
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "unknown".to_string());

    let pack = match load_data_pack(dir) {
        Ok(p) => p,
        Err(e) => {
            return DataPackValidationReport {
                dir_name: dir_name.clone(),
                pack_id: dir_name,
                pack_name: "Invalid Pack".to_string(),
                version: "—".to_string(),
                author: "—".to_string(),
                description: String::new(),
                valid: false,
                competitions_count: 0,
                clubs_count: 0,
                players_count: 0,
                free_agents_count: 0,
                errors: vec![e.to_string()],
                warnings: Vec::new(),
            };
        }
    };

    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    let comps = if pack.manifest.competitions.is_empty() {
        vec![pack.manifest.competition.clone()]
    } else {
        pack.manifest.competitions.clone()
    };

    let mut comp_ids = BTreeSet::new();
    for c in &comps {
        if !comp_ids.insert(c.id.clone()) {
            errors.push(format!("Duplicate competition id '{}'", c.id));
        }
    }

    let mut club_ids = BTreeSet::new();
    let mut league_club_counts: BTreeMap<String, usize> = BTreeMap::new();
    for club in &pack.clubs {
        if !club_ids.insert(club.id.clone()) {
            errors.push(format!("Duplicate club id '{}'", club.id));
        }
        if !comp_ids.contains(&club.league_id) {
            errors.push(format!(
                "Club '{}' references unknown league_id '{}'",
                club.name, club.league_id
            ));
        }
        *league_club_counts.entry(club.league_id.clone()).or_insert(0) += 1;
        if !is_valid_hex_color(&club.primary_color) || !is_valid_hex_color(&club.secondary_color) {
            warnings.push(format!(
                "Club '{}' has non-standard kit color ({} / {})",
                club.name, club.primary_color, club.secondary_color
            ));
        }
        if club.stadium_capacity < 500 {
            warnings.push(format!("Club '{}' has unusually small stadium ({})", club.name, club.stadium_capacity));
        }
    }

    for comp in &comps {
        let cnt = league_club_counts.get(&comp.id).copied().unwrap_or(0);
        if cnt < 2 || !cnt.is_multiple_of(2) {
            errors.push(format!(
                "Competition '{}' has {} clubs (must be an even number >= 2)",
                comp.id, cnt
            ));
        }
    }

    let mut player_ids = BTreeSet::new();
    let mut squad_counts: BTreeMap<String, (usize, usize)> = BTreeMap::new(); // (total, gk)
    let mut free_agents = 0_usize;

    for p in &pack.players {
        if !player_ids.insert(p.id.clone()) {
            errors.push(format!("Duplicate player id '{}'", p.id));
        }
        if let Some(ref cid) = p.club_id {
            if !club_ids.contains(cid) {
                errors.push(format!("Player '{}' references unknown club_id '{}'", p.name, cid));
            } else {
                let entry = squad_counts.entry(cid.clone()).or_insert((0, 0));
                entry.0 += 1;
                if p.position == Position::GK {
                    entry.1 += 1;
                }
            }
        } else {
            free_agents += 1;
        }
        let attrs = [
            p.technical.finishing,
            p.technical.passing,
            p.technical.first_touch,
            p.technical.dribbling,
            p.technical.crossing,
            p.technical.tackling,
            p.technical.heading,
            p.technical.long_shots,
            p.technical.technique,
            p.technical.gk_reflexes,
            p.technical.gk_handling,
            p.technical.gk_positioning,
            p.physical.acceleration,
            p.physical.pace,
            p.physical.stamina,
            p.physical.strength,
            p.physical.agility,
            p.physical.balance,
            p.physical.jumping,
            p.mental.decisions,
            p.mental.anticipation,
            p.mental.vision,
            p.mental.composure,
            p.mental.positioning,
            p.mental.concentration,
            p.mental.teamwork,
            p.mental.work_rate,
            p.mental.off_the_ball,
            p.personality.professionalism,
            p.personality.ambition,
            p.personality.determination,
            p.personality.consistency,
            p.personality.temperament,
        ];
        if attrs.iter().any(|&a| a == 0 || a > 20) {
            errors.push(format!("Player '{}' has attribute outside valid 1..=20 range", p.name));
        }
    }

    for club in &pack.clubs {
        let (total, gks) = squad_counts.get(&club.id).copied().unwrap_or((0, 0));
        if total < 16 {
            errors.push(format!(
                "Club '{}' only has {} players (minimum 16 required for matchday XI + bench)",
                club.name, total
            ));
        } else if total < 20 {
            warnings.push(format!("Club '{}' has thin squad depth ({} players)", club.name, total));
        }
        if gks < 1 {
            errors.push(format!("Club '{}' has 0 goalkeepers", club.name));
        } else if gks < 2 {
            warnings.push(format!("Club '{}' has only 1 goalkeeper", club.name));
        }
    }

    DataPackValidationReport {
        dir_name,
        pack_id: pack.manifest.id,
        pack_name: pack.manifest.name,
        version: pack.manifest.version,
        author: pack.manifest.author,
        description: pack.manifest.description,
        valid: errors.is_empty(),
        competitions_count: comps.len(),
        clubs_count: pack.clubs.len(),
        players_count: pack.players.len(),
        free_agents_count: free_agents,
        errors,
        warnings,
    }
}

/// Discovers and validates all data packs installed in `data_dir`.
pub fn list_data_packs(data_dir: &Path) -> Vec<DataPackValidationReport> {
    let mut reports = Vec::new();
    if let Ok(entries) = fs::read_dir(data_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() && path.join("world.json").exists() {
                reports.push(validate_data_pack(&path));
            }
        }
    }
    reports.sort_by(|a, b| {
        let a_def = a.dir_name == "default_world";
        let b_def = b.dir_name == "default_world";
        b_def.cmp(&a_def).then_with(|| a.dir_name.cmp(&b.dir_name))
    });
    reports
}

/// Loads a JSON data pack directory (`world.json`, `clubs.json`, `players.json`).
pub fn load_data_pack(dir: &Path) -> Result<LoadedDataPack, PackError> {
    let manifest_raw = fs::read_to_string(dir.join("world.json"))?;
    let clubs_raw = fs::read_to_string(dir.join("clubs.json"))?;
    let players_raw = fs::read_to_string(dir.join("players.json"))?;

    let manifest: WorldManifest = serde_json::from_str(&manifest_raw)?;
    let clubs: Vec<Club> = serde_json::from_str(&clubs_raw)?;
    let players: Vec<Player> = serde_json::from_str(&players_raw)?;

    if clubs.len() < 2 || !clubs.len().is_multiple_of(2) {
        return Err(PackError::Invalid(format!(
            "Expected an even number of clubs >= 2, found {}",
            clubs.len()
        )));
    }
    if players.is_empty() {
        return Err(PackError::Invalid("Data pack contains zero players".to_string()));
    }

    Ok(LoadedDataPack {
        manifest,
        clubs,
        players,
    })
}

/// Instantiates a fresh career `WorldState` from a JSON data pack.
pub fn create_world_from_pack(
    dir: &Path,
    user_club_id: &str,
    seed: u64,
) -> Result<WorldState, PackError> {
    let report = validate_data_pack(dir);
    if !report.valid {
        return Err(PackError::Invalid(report.errors.join("; ")));
    }
    let pack = load_data_pack(dir)?;
    if !pack.clubs.iter().any(|c| c.id == user_club_id) {
        return Err(PackError::Invalid(format!(
            "Club '{}' does not exist in pack '{}'",
            user_club_id, pack.manifest.id
        )));
    }
    let competitions = if pack.manifest.competitions.is_empty() {
        vec![pack.manifest.competition.clone()]
    } else {
        pack.manifest.competitions
    };
    Ok(WorldState::new_with_competitions(
        pack.manifest.name,
        pack.manifest.start_date,
        competitions,
        pack.clubs,
        pack.players,
        user_club_id.to_string(),
        seed,
    ))
}
