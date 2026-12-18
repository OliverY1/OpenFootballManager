use ofm_core::{Club, Competition, Player};
use ofm_world::WorldState;
use serde::{Deserialize, Serialize};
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
