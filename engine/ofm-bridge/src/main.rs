use ofm_ai::run_ai_in_match_management;
use ofm_core::{TeamSide};
use ofm_match::{MatchEngine, TeamTalkKind};
use ofm_persistence::{
    create_world_from_pack, delete_save, list_data_packs, list_saves, load_career, load_data_pack,
    rename_save, sanitize_slot_name, save_career, validate_data_pack,
};
use ofm_tactics::{Formation, PlayerRole, TeamTactics};
use ofm_world::{
    build_data_hub_report, mask_player_for_fog_of_war, BoardRequestKind, IndividualFocus,
    PressTone, TeamMeetingTone, TransferOfferRequest, WorldState,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::env;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;
use std::time::Duration;

#[derive(Deserialize)]
struct RpcRequest {
    id: u64,
    method: String,
    #[serde(default)]
    params: Value,
}

#[derive(Serialize)]
struct RpcResponse {
    id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

struct ActiveMatchSession {
    fixture_id: String,
    user_side: TeamSide,
    ai_side: TeamSide,
    ai_club_id: String,
    last_ai_eval_tick: u32,
    engine: MatchEngine,
}

struct BridgeState {
    data_dir: PathBuf,
    saves_dir: PathBuf,
    world: Option<WorldState>,
    active_match: Option<ActiveMatchSession>,
}

impl BridgeState {
    fn new(data_dir: PathBuf, saves_dir: PathBuf) -> Self {
        Self {
            data_dir,
            saves_dir,
            world: None,
            active_match: None,
        }
    }

    fn resolve_pack_dir(&self, pack_id: &str) -> Result<PathBuf, String> {
        let trimmed = pack_id.trim();
        if trimmed.is_empty() || trimmed.contains('/') || trimmed.contains('\\') || trimmed.contains("..") {
            return Err("Invalid data pack identifier.".to_string());
        }
        let mut comps = Path::new(trimmed).components();
        match (comps.next(), comps.next()) {
            (Some(Component::Normal(_)), None) => Ok(self.data_dir.join(trimmed)),
            _ => Err("Invalid data pack identifier.".to_string()),
        }
    }

    fn handle(&mut self, method: &str, params: Value) -> Result<Value, String> {
        match method {
            "ping" => Ok(json!({ "status": "ok", "version": env!("CARGO_PKG_VERSION") })),

            "list_data_packs" => {
                let packs = list_data_packs(&self.data_dir);
                Ok(json!({ "packs": packs }))
            }

            "validate_data_pack" => {
                let pack_id = params
                    .get("pack_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("default_world");
                let pack_dir = self.resolve_pack_dir(pack_id)?;
                let report = validate_data_pack(&pack_dir);
                Ok(serde_json::to_value(report).unwrap())
            }

            "list_clubs_in_pack" => {
                let pack_id = params
                    .get("pack_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("default_world");
                let pack_dir = self.resolve_pack_dir(pack_id)?;
                let pack = load_data_pack(&pack_dir).map_err(|e| e.to_string())?;
                let competitions = if pack.manifest.competitions.is_empty() {
                    vec![pack.manifest.competition.clone()]
                } else {
                    pack.manifest.competitions.clone()
                };
                let clubs_summary: Vec<Value> = pack
                    .clubs
                    .iter()
                    .map(|c| {
                        let squad_count = pack
                            .players
                            .iter()
                            .filter(|p| p.club_id.as_deref() == Some(c.id.as_str()))
                            .count();
                        let tier = competitions
                            .iter()
                            .find(|comp| comp.id == c.league_id)
                            .map(|comp| comp.tier)
                            .unwrap_or(1);
                        json!({
                            "id": c.id,
                            "name": c.name,
                            "short_name": c.short_name,
                            "league_id": c.league_id,
                            "primary_color": c.primary_color,
                            "secondary_color": c.secondary_color,
                            "stadium_name": c.stadium_name,
                            "stadium_capacity": c.stadium_capacity,
                            "reputation": c.reputation,
                            "transfer_budget": c.finances.transfer_budget,
                            "wage_budget_weekly": c.finances.wage_budget_weekly,
                            "board_expectation": c.board_expectation.label_for_tier(tier),
                            "manager_name": c.manager.name,
                            "squad_count": squad_count
                        })
                    })
                    .collect();
                Ok(json!({
                    "manifest": pack.manifest,
                    "competitions": competitions,
                    "clubs": clubs_summary
                }))
            }

            "list_saves" => {
                let saves = list_saves(&self.saves_dir).map_err(|e| e.to_string())?;
                Ok(json!({ "saves": saves }))
            }

            "new_career" => {
                let pack_id = params
                    .get("pack_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("default_world");
                let pack_dir = self.resolve_pack_dir(pack_id)?;
                let club_id = params
                    .get("club_id")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing club_id")?;
                let seed = params
                    .get("seed")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(20260808);
                let mut world = create_world_from_pack(&pack_dir, club_id, seed)
                    .map_err(|e| e.to_string())?;
                if let Some(mname) = params.get("manager_name").and_then(|v| v.as_str()) {
                    let trimmed = mname.trim();
                    let char_count = trimmed.chars().count();
                    if (2..=48).contains(&char_count) {
                        world.manager_profile.name = trimmed.to_string();
                    }
                }
                if let Some(mnat) = params.get("manager_nationality").and_then(|v| v.as_str()) {
                    let trimmed = mnat.trim();
                    let char_count = trimmed.chars().count();
                    if !trimmed.is_empty() && char_count <= 48 {
                        world.manager_profile.nationality = trimmed.to_string();
                    }
                }
                if let Some(form) = params.get("preferred_formation").and_then(|v| v.as_str()) {
                    if Formation::available_names().contains(&form) {
                        let mut tac = TeamTactics::from_formation(form);
                        let squad = world.club_squad(club_id);
                        tac.auto_pick_lineup(&squad);
                        world.club_tactics.insert(club_id.to_string(), tac);
                    }
                }
                self.world = Some(world);
                self.active_match = None;
                self.get_dashboard()
            }

            "save_career" => {
                let world = self.world.as_ref().ok_or("No active career")?;
                let slot = if let Some(raw) = params.get("slot_name").and_then(|v| v.as_str()) {
                    let trimmed = raw.trim();
                    if trimmed.is_empty() {
                        return Err("Save slot name cannot be empty.".to_string());
                    }
                    if trimmed.chars().count() > 40 {
                        return Err("Save slot name must be 40 characters or fewer.".to_string());
                    }
                    trimmed
                } else {
                    "autosave"
                };
                let canonical = sanitize_slot_name(slot);
                let path = save_career(&self.saves_dir, &canonical, world).map_err(|e| e.to_string())?;
                Ok(json!({
                    "saved": true,
                    "slot_name": canonical,
                    "path": path.to_string_lossy()
                }))
            }

            "delete_save" => {
                let slot = params
                    .get("slot_name")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing slot_name")?;
                delete_save(&self.saves_dir, slot).map_err(|e| e.to_string())?;
                let saves = list_saves(&self.saves_dir).map_err(|e| e.to_string())?;
                Ok(json!({ "deleted": true, "saves": saves }))
            }

            "rename_save" => {
                let old_slot = params
                    .get("old_slot_name")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing old_slot_name")?;
                let new_slot = params
                    .get("new_slot_name")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing new_slot_name")?;
                let canonical =
                    rename_save(&self.saves_dir, old_slot, new_slot).map_err(|e| e.to_string())?;
                let saves = list_saves(&self.saves_dir).map_err(|e| e.to_string())?;
                Ok(json!({ "renamed": true, "slot_name": canonical, "saves": saves }))
            }

            "load_career" => {
                let slot = params
                    .get("slot_name")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing slot_name")?;
                let mut world = load_career(&self.saves_dir, slot).map_err(|e| e.to_string())?;
                if !world.clubs.contains_key(&world.user_club_id) {
                    return Err(format!(
                        "Save file '{}' references missing club '{}'.",
                        slot, world.user_club_id
                    ));
                }
                world.ensure_manager_profile_initialized();
                self.world = Some(world);
                self.active_match = None;
                self.get_dashboard()
            }

            "get_dashboard" => self.get_dashboard(),

            "get_club_info" => {
                let world = self.world.as_ref().ok_or("No active career")?;
                let cid = params
                    .get("club_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&world.user_club_id);
                let club = world.clubs.get(cid).ok_or("Club not found")?;
                let tier = world
                    .all_competitions()
                    .into_iter()
                    .find(|c| c.id == club.league_id)
                    .map(|c| c.tier)
                    .unwrap_or(1);
                let wage_bill = world.club_weekly_wage_bill(cid);
                let squad_size = world.club_squad(cid).len();
                Ok(json!({
                    "club": club,
                    "weekly_wage_bill": wage_bill,
                    "squad_size": squad_size,
                    "board_expectation_label": club.board_expectation.label_for_tier(tier)
                }))
            }

            "get_squad" => {
                let world = self.world.as_ref().ok_or("No active career")?;
                let cid = params
                    .get("club_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&world.user_club_id);
                let club = world.clubs.get(cid).ok_or("Club not found")?;
                let is_own_club = cid == world.user_club_id;
                let year = world.current_year();
                let tier = world
                    .all_competitions()
                    .into_iter()
                    .find(|c| c.id == club.league_id)
                    .map(|c| c.tier)
                    .unwrap_or(1);
                let squad: Vec<Value> = world
                    .club_squad(cid)
                    .into_iter()
                    .map(|p| {
                        let knowledge = world.player_scout_knowledge(&p.id);
                        let is_fully_scouted = is_own_club || knowledge >= 0.999;
                        let eff_skill = world.effective_scout_skill_for(&p.id);
                        let val = p.market_value(year, club.reputation);
                        let est = p.scout_estimate(eff_skill);
                        json!({
                            "id": p.id,
                            "name": p.name,
                            "shirt_number": p.shirt_number,
                            "position": p.position.short_label(),
                            "age": p.age_in_year(year),
                            "nationality": p.nationality,
                            "current_ability": if is_fully_scouted { json!(p.current_ability()) } else { Value::Null },
                            "scout_estimate": est,
                            "knowledge_pct": (knowledge * 100.0).round() as u32,
                            "condition": p.condition,
                            "morale": p.morale,
                            "weekly_wage": p.contract.weekly_wage,
                            "expiry_year": p.contract.expiry_year,
                            "market_value": val,
                            "appearances": p.season_stats.appearances,
                            "goals": p.season_stats.goals,
                            "assists": p.season_stats.assists,
                            "avg_rating": p.season_stats.average_rating(),
                            "injured_days": p.injury_days_remaining,
                            "suspended_matches": p.suspended_matches,
                            "transfer_listed": p.transfer_listed,
                            "loan_listed": p.loan_listed,
                            "is_loan": p.contract.is_loan,
                        })
                    })
                    .collect();
                Ok(json!({
                    "club_id": club.id,
                    "club_name": club.name,
                    "is_own_club": is_own_club,
                    "league_name": world.competition_name(&club.league_id),
                    "manager_name": if is_own_club { world.manager_profile.name.clone() } else { club.manager.name.clone() },
                    "stadium_name": club.stadium_name,
                    "stadium_capacity": club.stadium_capacity,
                    "reputation": club.reputation,
                    "board_expectation_label": club.board_expectation.label_for_tier(tier),
                    "players": squad
                }))
            }

            "get_player_profile" => {
                let world = self.world.as_ref().ok_or("No active career")?;
                let pid = params
                    .get("player_id")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing player_id")?;
                let p = world.players.get(pid).ok_or("Player not found")?;
                let year = world.current_year();
                let is_user_player = p.club_id.as_deref() == Some(world.user_club_id.as_str());
                let knowledge = world.player_scout_knowledge(&p.id);
                let is_fully_scouted = is_user_player || knowledge >= 0.999;
                let chief_scout = world
                    .clubs
                    .get(&world.user_club_id)
                    .map(|c| c.staff.chief_scout)
                    .unwrap_or(12);
                let (masked_player, attribute_ranges) = if is_fully_scouted {
                    (p.clone(), std::collections::BTreeMap::new())
                } else {
                    mask_player_for_fog_of_war(p, chief_scout, knowledge)
                };
                let club_rep = p
                    .club_id
                    .as_deref()
                    .and_then(|cid| world.clubs.get(cid))
                    .map(|c| c.reputation)
                    .unwrap_or(6000);
                let club_name = p
                    .club_id
                    .as_deref()
                    .and_then(|cid| world.clubs.get(cid))
                    .map(|c| c.name.clone())
                    .unwrap_or_else(|| "Free Agent".to_string());
                let eff_skill = world.effective_scout_skill_for(&p.id);
                let scout_report = world.scout_report_for_player(&p.id);
                let market_value = if p.club_id.is_none() {
                    0
                } else {
                    p.market_value(year, club_rep)
                };
                let years_rem = p.contract.expiry_year.saturating_sub(year).clamp(1, 3) as i64;
                let severance_estimate =
                    (p.contract.weekly_wage * (10 + years_rem * 6)).max(20_000);
                Ok(json!({
                    "player": masked_player,
                    "club_name": club_name,
                    "age": p.age_in_year(year),
                    "current_ability": if is_fully_scouted { json!(p.current_ability()) } else { Value::Null },
                    "attribute_ranges": attribute_ranges,
                    "is_fully_scouted": is_fully_scouted,
                    "knowledge_pct": (knowledge * 100.0).round() as u32,
                    "market_value": market_value,
                    "severance_estimate": severance_estimate,
                    "scout_estimate": p.scout_estimate(eff_skill),
                    "scout_report": scout_report,
                    "is_user_player": is_user_player
                }))
            }

            "get_tactics" => {
                let world = self.world.as_ref().ok_or("No active career")?;
                let tactics = world
                    .club_tactics
                    .get(&world.user_club_id)
                    .cloned()
                    .ok_or("Tactics not initialized")?;
                let roles: Vec<Value> = PlayerRole::all()
                    .iter()
                    .map(|r| json!({ "id": r, "label": r.label() }))
                    .collect();
                Ok(json!({
                    "tactics": tactics,
                    "formations": Formation::available_names(),
                    "roles": roles
                }))
            }

            "set_tactics" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                let tactics_val = params.get("tactics").ok_or("Missing tactics")?;
                let mut tactics: TeamTactics =
                    serde_json::from_value(tactics_val.clone()).map_err(|e| e.to_string())?;
                if tactics.slots.len() != 11 {
                    return Err(format!(
                        "Tactics must define exactly 11 starting slots (got {}).",
                        tactics.slots.len()
                    ));
                }
                if params.get("auto_pick").and_then(|v| v.as_bool()).unwrap_or(false) {
                    let squad = world.club_squad(&world.user_club_id);
                    tactics.auto_pick_lineup(&squad);
                } else {
                    let mut seen_ids = BTreeSet::new();
                    for slot in &tactics.slots {
                        if let Some(ref pid) = slot.player_id {
                            let Some(pl) = world.players.get(pid) else {
                                return Err(format!("Selected player '{}' does not exist.", pid));
                            };
                            if pl.club_id.as_deref() != Some(world.user_club_id.as_str()) {
                                return Err(format!("{} does not belong to your club.", pl.name));
                            }
                            if !seen_ids.insert(pid.as_str()) {
                                return Err(format!("{} is assigned to multiple starting slots.", pl.name));
                            }
                        }
                    }
                }
                world
                    .club_tactics
                    .insert(world.user_club_id.clone(), tactics.clone());
                Ok(json!({ "tactics": tactics }))
            }

            "change_formation" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                let name = params
                    .get("formation_name")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing formation_name")?;
                let old_tactics = world.club_tactics.get(&world.user_club_id).cloned();
                let mut new_tactics = TeamTactics::from_formation(name);
                if let Some(old) = old_tactics {
                    new_tactics.instructions = old.instructions;
                    new_tactics.opposition_instructions = old.opposition_instructions;
                    new_tactics.set_pieces = old.set_pieces;
                    if let Some(oop) = old.oop_formation_name.as_deref() {
                        new_tactics.set_oop_formation(Some(oop));
                    }
                }
                let squad = world.club_squad(&world.user_club_id);
                new_tactics.auto_pick_lineup(&squad);
                world
                    .club_tactics
                    .insert(world.user_club_id.clone(), new_tactics.clone());
                Ok(json!({ "tactics": new_tactics }))
            }

            "change_oop_formation" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                let oop_name = params.get("oop_formation_name").and_then(|v| v.as_str());
                let tactics = world
                    .club_tactics
                    .get_mut(&world.user_club_id)
                    .ok_or("Tactics not initialized")?;
                tactics.set_oop_formation(oop_name);
                Ok(json!({ "tactics": tactics.clone() }))
            }

            "get_league_table" => {
                let world = self.world.as_ref().ok_or("No active career")?;
                let all_comps = world.all_competitions();
                let requested_id = params.get("competition_id").and_then(|v| v.as_str());
                let selected_comp = requested_id
                    .and_then(|cid| all_comps.iter().find(|c| c.id == cid).cloned())
                    .unwrap_or_else(|| world.user_competition());
                Ok(json!({
                    "competition": selected_comp,
                    "competitions": all_comps,
                    "table": world.league_table_for(&selected_comp.id),
                    "user_club_id": world.user_club_id
                }))
            }

            "get_cup_bracket" => {
                let world = self.world.as_ref().ok_or("No active career")?;
                let round_order = [
                    "Round of 128",
                    "Round of 64",
                    "Round of 32",
                    "Round of 16",
                    "Quarter-Finals",
                    "Semi-Finals",
                    "Final",
                ];
                let mut rounds = Vec::new();
                for label in round_order {
                    let matching: Vec<_> = world
                        .cup_fixtures
                        .iter()
                        .filter(|f| f.round_label.as_deref() == Some(label))
                        .collect();
                    if matching.is_empty() {
                        continue;
                    }
                    let date = matching[0].date.clone();
                    let ties: Vec<Value> = matching
                        .into_iter()
                        .map(|f| {
                            let hc = world.clubs.get(&f.home_club_id);
                            let ac = world.clubs.get(&f.away_club_id);
                            json!({
                                "id": f.id,
                                "date": f.date,
                                "home_club_id": f.home_club_id,
                                "away_club_id": f.away_club_id,
                                "home_name": hc.map(|c| c.name.as_str()).unwrap_or(""),
                                "away_name": ac.map(|c| c.name.as_str()).unwrap_or(""),
                                "home_short": hc.map(|c| c.short_name.as_str()).unwrap_or(""),
                                "away_short": ac.map(|c| c.short_name.as_str()).unwrap_or(""),
                                "home_color": hc.map(|c| c.primary_color.as_str()).unwrap_or("#334155"),
                                "away_color": ac.map(|c| c.primary_color.as_str()).unwrap_or("#334155"),
                                "status": f.status,
                                "home_goals": f.home_goals,
                                "away_goals": f.away_goals,
                                "went_to_extra_time": f.went_to_extra_time,
                                "penalties_home": f.penalties_home,
                                "penalties_away": f.penalties_away,
                                "is_user_match": f.home_club_id == world.user_club_id || f.away_club_id == world.user_club_id
                            })
                        })
                        .collect();
                    rounds.push(json!({
                        "round_label": label,
                        "date": date,
                        "ties": ties
                    }));
                }
                Ok(json!({
                    "cup_name": world.cup_name,
                    "season": world.competition.current_season,
                    "winner_club_id": world.cup_winner_club_id(),
                    "winner_name": world.cup_winner_name(),
                    "user_club_id": world.user_club_id,
                    "rounds": rounds
                }))
            }

            "advance_season" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                let summary = world.advance_to_next_season()?;
                self.active_match = None;
                Ok(json!({
                    "summary": summary,
                    "dashboard": self.get_dashboard()?
                }))
            }

            "get_fixtures" => {
                let world = self.world.as_ref().ok_or("No active career")?;
                let only_user = params
                    .get("only_user")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let comp_filter = params.get("competition_id").and_then(|v| v.as_str());
                let user_comp_id = world.user_competition().id;

                let mut combined: Vec<_> = world
                    .fixtures
                    .iter()
                    .chain(world.cup_fixtures.iter())
                    .filter(|f| {
                        if only_user {
                            return f.home_club_id == world.user_club_id
                                || f.away_club_id == world.user_club_id;
                        }
                        if let Some(cid) = comp_filter {
                            if cid != "ALL" {
                                return f.competition_id == cid;
                            }
                            return true;
                        }
                        f.competition_id == user_comp_id || f.is_knockout
                    })
                    .collect();
                combined.sort_by(|a, b| {
                    a.date
                        .cmp(&b.date)
                        .then_with(|| a.matchday.cmp(&b.matchday))
                        .then_with(|| a.id.cmp(&b.id))
                });

                let items: Vec<Value> = combined
                    .into_iter()
                    .map(|f| {
                        let hn = world.clubs.get(&f.home_club_id).map(|c| c.name.as_str()).unwrap_or("");
                        let an = world.clubs.get(&f.away_club_id).map(|c| c.name.as_str()).unwrap_or("");
                        json!({
                            "id": f.id,
                            "competition_id": f.competition_id,
                            "competition_name": world.competition_name(&f.competition_id),
                            "matchday": f.matchday,
                            "date": f.date,
                            "home_club_id": f.home_club_id,
                            "away_club_id": f.away_club_id,
                            "home_name": hn,
                            "away_name": an,
                            "status": f.status,
                            "home_goals": f.home_goals,
                            "away_goals": f.away_goals,
                            "home_xg": f.home_xg,
                            "away_xg": f.away_xg,
                            "is_knockout": f.is_knockout,
                            "round_label": f.round_label,
                            "went_to_extra_time": f.went_to_extra_time,
                            "penalties_home": f.penalties_home,
                            "penalties_away": f.penalties_away,
                            "is_user_match": f.home_club_id == world.user_club_id || f.away_club_id == world.user_club_id
                        })
                    })
                    .collect();
                Ok(json!({
                    "current_matchday": world.current_matchday,
                    "competitions": world.all_competitions(),
                    "cup_name": world.cup_name,
                    "fixtures": items
                }))
            }

            "get_transfer_market" => {
                let world = self.world.as_ref().ok_or("No active career")?;
                let query = params
                    .get("query")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_lowercase();
                let pos_filter = params.get("position").and_then(|v| v.as_str()).unwrap_or("ALL");
                let free_only = params
                    .get("free_agents_only")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let league_filter = params
                    .get("league_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("ALL");
                let max_value = params.get("max_value").and_then(|v| v.as_i64()).filter(|&v| v > 0);
                let max_age = params.get("max_age").and_then(|v| v.as_u64()).filter(|&v| v > 0);
                let listed_only = params
                    .get("listed_only")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let sort_by = params
                    .get("sort_by")
                    .and_then(|v| v.as_str())
                    .unwrap_or("ca");
                let sort_asc = params
                    .get("sort_dir")
                    .and_then(|v| v.as_str())
                    .map(|s| s.eq_ignore_ascii_case("asc"))
                    .unwrap_or(false);
                let page_size = params
                    .get("page_size")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(50)
                    .clamp(10, 200) as usize;
                let req_page = params
                    .get("page")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(1)
                    .max(1) as usize;

                let year = world.current_year();
                let user_club = world.clubs.get(&world.user_club_id).ok_or("User club missing")?;

                let mut targets: Vec<Value> = world
                    .players
                    .values()
                    .filter(|p| p.club_id.as_deref() != Some(world.user_club_id.as_str()))
                    .filter(|p| !free_only || p.club_id.is_none())
                    .filter(|p| {
                        if league_filter == "ALL" {
                            true
                        } else if league_filter == "FREE" {
                            p.club_id.is_none()
                        } else {
                            p.club_id
                                .as_deref()
                                .and_then(|cid| world.clubs.get(cid))
                                .map(|c| c.league_id == league_filter)
                                .unwrap_or(false)
                        }
                    })
                    .filter(|p| pos_filter == "ALL" || p.position.short_label() == pos_filter)
                    .filter(|p| !listed_only || p.transfer_listed || p.loan_listed || p.club_id.is_none())
                    .filter_map(|p| {
                        let age = p.age_in_year(year);
                        if let Some(ma) = max_age {
                            if (age as u64) > ma {
                                return None;
                            }
                        }
                        let (cname, rep, league_id) = p
                            .club_id
                            .as_deref()
                            .and_then(|cid| world.clubs.get(cid))
                            .map(|c| (c.name.clone(), c.reputation, c.league_id.clone()))
                            .unwrap_or_else(|| ("Free Agent".to_string(), 5500, "FREE".to_string()));
                        if !query.is_empty()
                            && !p.name.to_lowercase().contains(&query)
                            && !cname.to_lowercase().contains(&query)
                            && !p.nationality.to_lowercase().contains(&query)
                        {
                            return None;
                        }
                        let val = if p.club_id.is_none() {
                            0
                        } else {
                            p.market_value(year, rep)
                        };
                        if let Some(mv) = max_value {
                            if val > mv {
                                return None;
                            }
                        }
                        let report = world.scout_report_for_player(&p.id);
                        let est = report
                            .as_ref()
                            .map(|r| r.estimate.clone())
                            .unwrap_or_else(|| p.scout_estimate(user_club.staff.chief_scout));
                        let knowledge_pct = report.as_ref().map(|r| r.knowledge_pct).unwrap_or(30);
                        let grade = report
                            .as_ref()
                            .map(|r| r.grade.clone())
                            .unwrap_or_else(|| "B".to_string());
                        let strengths = report.as_ref().map(|r| r.strengths.clone()).unwrap_or_default();
                        let weaknesses = report.as_ref().map(|r| r.weaknesses.clone()).unwrap_or_default();
                        // Sort strictly by scouted midpoint (never leaking raw hidden CA!)
                        let sort_ca = (est.ability_low as u64 + est.ability_high as u64) / 2;
                        let sort_pa = (est.potential_low as u64 + est.potential_high as u64) / 2;
                        Some(json!({
                            "id": p.id,
                            "name": p.name,
                            "position": p.position.short_label(),
                            "age": age,
                            "nationality": p.nationality,
                            "club_id": p.club_id,
                            "club_name": cname,
                            "league_id": league_id,
                            "is_free_agent": p.club_id.is_none(),
                            "transfer_listed": p.transfer_listed,
                            "loan_listed": p.loan_listed,
                            "market_value": val,
                            "weekly_wage": p.contract.weekly_wage,
                            "expiry_year": p.contract.expiry_year,
                            "scout_estimate": est,
                            "exact_ca": if knowledge_pct >= 100 { json!(p.current_ability()) } else { Value::Null },
                            "knowledge_pct": knowledge_pct,
                            "scout_grade": grade,
                            "scout_strengths": strengths,
                            "scout_weaknesses": weaknesses,
                            "sort_ca": sort_ca,
                            "sort_pa": sort_pa
                        }))
                    })
                    .collect();

                targets.sort_by(|a, b| {
                    if sort_by == "club" {
                        // Free agents always sort after club players, whichever direction is chosen.
                        let a_free = a["is_free_agent"].as_bool().unwrap_or(false);
                        let b_free = b["is_free_agent"].as_bool().unwrap_or(false);
                        if a_free != b_free {
                            return a_free.cmp(&b_free);
                        }
                    }
                    let ord = match sort_by {
                        "pa" => a["sort_pa"]
                            .as_u64()
                            .unwrap_or(0)
                            .cmp(&b["sort_pa"].as_u64().unwrap_or(0)),
                        "value" => a["market_value"]
                            .as_i64()
                            .unwrap_or(0)
                            .cmp(&b["market_value"].as_i64().unwrap_or(0)),
                        "wage" => a["weekly_wage"]
                            .as_i64()
                            .unwrap_or(0)
                            .cmp(&b["weekly_wage"].as_i64().unwrap_or(0)),
                        "age" => a["age"]
                            .as_u64()
                            .unwrap_or(0)
                            .cmp(&b["age"].as_u64().unwrap_or(0)),
                        "knowledge" => a["knowledge_pct"]
                            .as_u64()
                            .unwrap_or(0)
                            .cmp(&b["knowledge_pct"].as_u64().unwrap_or(0)),
                        "name" => a["name"]
                            .as_str()
                            .unwrap_or("")
                            .cmp(b["name"].as_str().unwrap_or("")),
                        "club" => a["club_name"]
                            .as_str()
                            .unwrap_or("")
                            .to_lowercase()
                            .cmp(&b["club_name"].as_str().unwrap_or("").to_lowercase())
                            .then_with(|| {
                                a["name"]
                                    .as_str()
                                    .unwrap_or("")
                                    .cmp(b["name"].as_str().unwrap_or(""))
                            }),
                        _ => a["sort_ca"]
                            .as_u64()
                            .unwrap_or(0)
                            .cmp(&b["sort_ca"].as_u64().unwrap_or(0)),
                    };
                    let directed = if sort_asc { ord } else { ord.reverse() };
                    directed.then_with(|| {
                        a["id"]
                            .as_str()
                            .unwrap_or("")
                            .cmp(b["id"].as_str().unwrap_or(""))
                    })
                });

                let total_matching = targets.len();
                let total_pages = total_matching.div_ceil(page_size).max(1);
                let page = req_page.min(total_pages);
                let start = (page - 1) * page_size;
                let page_items: Vec<Value> = targets
                    .into_iter()
                    .skip(start)
                    .take(page_size)
                    .collect();

                Ok(json!({
                    "transfer_budget": user_club.finances.transfer_budget,
                    "wage_budget_weekly": user_club.finances.wage_budget_weekly,
                    "current_wage_bill": world.club_weekly_wage_bill(&world.user_club_id),
                    "transfer_window": world.transfer_window(),
                    "incoming_bids": world.incoming_bids,
                    "scouting_assignments": world.scouting_assignments,
                    "competitions": world.all_competitions(),
                    "total_matching": total_matching,
                    "page": page,
                    "page_size": page_size,
                    "total_pages": total_pages,
                    "players": page_items,
                    "recent_transfers": world.transfers
                }))
            }

            "set_player_transfer_status" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                let pid = params
                    .get("player_id")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing player_id")?;
                let tl = params.get("transfer_listed").and_then(|v| v.as_bool());
                let ll = params.get("loan_listed").and_then(|v| v.as_bool());
                let (transfer_listed, loan_listed, message) =
                    world.set_player_transfer_status(pid, tl, ll)?;
                Ok(json!({
                    "transfer_listed": transfer_listed,
                    "loan_listed": loan_listed,
                    "message": message
                }))
            }

            "offer_player_to_clubs" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                let pid = params
                    .get("player_id")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing player_id")?;
                let for_loan = params
                    .get("for_loan")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let message = world.offer_player_to_clubs(pid, for_loan)?;
                Ok(json!({
                    "message": message,
                    "incoming_bids": world.incoming_bids,
                    "dashboard": self.get_dashboard()?
                }))
            }

            "release_player" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                let pid = params
                    .get("player_id")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing player_id")?;
                let message = world.release_player(pid)?;
                Ok(json!({
                    "released": true,
                    "message": message,
                    "dashboard": self.get_dashboard()?
                }))
            }

            "assign_scout" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                let pid = params
                    .get("player_id")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing player_id")?;
                let assignment = world.assign_scout(pid)?;
                Ok(json!({
                    "assignment": assignment,
                    "assignments": world.scouting_assignments
                }))
            }

            "cancel_scout_assignment" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                let aid = params
                    .get("assignment_id")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing assignment_id")?;
                let removed = world.cancel_scout_assignment(aid);
                Ok(json!({
                    "removed": removed,
                    "assignments": world.scouting_assignments
                }))
            }

            "respond_incoming_bid" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                let bid_id = params
                    .get("bid_id")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing bid_id")?;
                let accept = params
                    .get("accept")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let message = world.respond_to_incoming_bid(bid_id, accept)?;
                let bids = world.incoming_bids.clone();
                Ok(json!({
                    "message": message,
                    "incoming_bids": bids,
                    "dashboard": self.get_dashboard()?
                }))
            }

            "get_finances" => {
                let world = self.world.as_ref().ok_or("No active career")?;
                let club = world.clubs.get(&world.user_club_id).ok_or("User club missing")?;
                Ok(json!({
                    "ffp": world.user_ffp_report(),
                    "ledger": world.financial_ledger,
                    "club_finances": club.finances
                }))
            }

            "adjust_budget_allocation" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                let delta = params
                    .get("transfer_delta")
                    .and_then(|v| v.as_i64())
                    .ok_or("Missing transfer_delta")?;
                let ffp = world.adjust_budget_allocation(delta)?;
                Ok(json!({
                    "ffp": ffp,
                    "dashboard": self.get_dashboard()?
                }))
            }

            // === v0.6.0 TRAINING, MEDICAL & DYNAMICS ENDPOINTS ===
            "get_training" => {
                let world = self.world.as_ref().ok_or("No active career")?;
                let club = world.clubs.get(&world.user_club_id).ok_or("User club missing")?;
                let year = world.current_year();
                let players: Vec<Value> = world
                    .club_squad(&world.user_club_id)
                    .into_iter()
                    .map(|p| {
                        let focus = world
                            .player_training_focus
                            .get(&p.id)
                            .copied()
                            .unwrap_or(IndividualFocus::Balanced);
                        json!({
                            "id": p.id,
                            "name": p.name,
                            "position": p.position.short_label(),
                            "age": p.age_in_year(year),
                            "ca": p.current_ability(),
                            "condition_pct": (p.condition * 100.0).round() as u32,
                            "sharpness_pct": (p.sharpness * 100.0).round() as u32,
                            "growth_pct": (p.development.growth_accumulator.clamp(0.0, 1.0) * 100.0).round() as u32,
                            "focus": focus,
                            "is_rested": world.rested_players.contains(&p.id),
                            "injured_days": p.injury_days_remaining
                        })
                    })
                    .collect();
                Ok(json!({
                    "schedule": world.training_schedule,
                    "players": players,
                    "training_log": world.training_log,
                    "training_facilities": club.training_facilities,
                    "staff": club.staff
                }))
            }

            "set_training_schedule" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                let mut sched = world.training_schedule.clone();
                if let Some(tf) = params.get("team_focus") {
                    sched.team_focus = serde_json::from_value(tf.clone()).map_err(|e| e.to_string())?;
                }
                if let Some(inten) = params.get("intensity") {
                    sched.intensity =
                        serde_json::from_value(inten.clone()).map_err(|e| e.to_string())?;
                }
                world.set_training_schedule(sched.clone());
                Ok(json!({
                    "schedule": sched,
                    "reports": world.user_medical_reports()
                }))
            }

            "set_player_training_focus" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                let pid = params
                    .get("player_id")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing player_id")?;
                let focus_val = params.get("focus").ok_or("Missing focus")?;
                let focus: IndividualFocus =
                    serde_json::from_value(focus_val.clone()).map_err(|e| e.to_string())?;
                world.set_player_training_focus(pid, focus)?;
                Ok(json!({ "ok": true }))
            }

            "get_medical_center" => {
                let world = self.world.as_ref().ok_or("No active career")?;
                let club = world.clubs.get(&world.user_club_id).ok_or("User club missing")?;
                Ok(json!({
                    "reports": world.user_medical_reports(),
                    "schedule": world.training_schedule,
                    "fitness_coach": club.staff.fitness_coach
                }))
            }

            "set_player_rested" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                let pid = params
                    .get("player_id")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing player_id")?;
                let rested = params
                    .get("rested")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                world.set_player_rested(pid, rested)?;
                Ok(json!({
                    "ok": true,
                    "reports": world.user_medical_reports()
                }))
            }

            "get_dynamics" => {
                let world = self.world.as_ref().ok_or("No active career")?;
                Ok(serde_json::to_value(world.user_dynamics_report()).unwrap())
            }

            "hold_team_meeting" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                let tone_val = params.get("tone").ok_or("Missing tone")?;
                let tone: TeamMeetingTone =
                    serde_json::from_value(tone_val.clone()).map_err(|e| e.to_string())?;
                let message = world.hold_team_meeting(tone)?;
                let dynamics = world.user_dynamics_report();
                Ok(json!({
                    "message": message,
                    "dynamics": dynamics,
                    "dashboard": self.get_dashboard()?
                }))
            }

            "make_transfer_offer" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                let fee = params.get("fee").and_then(|v| v.as_i64()).unwrap_or(0);
                let weekly_wage = params
                    .get("weekly_wage")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(15_000);
                let contract_years_raw = params
                    .get("contract_years")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(3);
                if fee < 0 || weekly_wage <= 0 || contract_years_raw == 0 || contract_years_raw > 5 {
                    return Err("Invalid transfer terms: fee must be >= 0, weekly wage > 0, and contract 1–5 years.".to_string());
                }
                let req = TransferOfferRequest {
                    buyer_club_id: world.user_club_id.clone(),
                    player_id: params
                        .get("player_id")
                        .and_then(|v| v.as_str())
                        .ok_or("Missing player_id")?
                        .to_string(),
                    fee,
                    weekly_wage,
                    contract_years: contract_years_raw as u32,
                    is_loan: params.get("is_loan").and_then(|v| v.as_bool()).unwrap_or(false),
                };
                let resp = world.submit_transfer_offer(req);
                Ok(serde_json::to_value(resp).unwrap())
            }

            "renew_contract" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                let pid = params
                    .get("player_id")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing player_id")?;
                let wage = params
                    .get("weekly_wage")
                    .and_then(|v| v.as_i64())
                    .ok_or("Missing weekly_wage")?;
                let years_raw = params
                    .get("contract_years")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(3);
                if wage <= 0 || years_raw == 0 || years_raw > 5 {
                    return Err("Invalid contract renewal terms: wage must be > 0 and contract 1–5 years.".to_string());
                }
                let uid = world.user_club_id.clone();
                let resp = world.renew_player_contract(&uid, pid, wage, years_raw as u32);
                Ok(serde_json::to_value(resp).unwrap())
            }

            // === LIVE 2D MATCH SESSION ENDPOINTS ===
            "start_next_match" => {
                let world = self.world.as_ref().ok_or("No active career")?;
                let next_fx = world
                    .next_user_fixture()
                    .ok_or("No remaining scheduled fixtures in this season!")?
                    .clone();
                let mut engine = world.build_live_match_for_fixture(&next_fx.id)?;

                let user_side = if next_fx.home_club_id == world.user_club_id {
                    TeamSide::Home
                } else {
                    TeamSide::Away
                };
                let ai_side = user_side.opposite();
                let ai_club_id = if ai_side == TeamSide::Home {
                    next_fx.home_club_id.clone()
                } else {
                    next_fx.away_club_id.clone()
                };

                let home_club = world.clubs.get(&next_fx.home_club_id).unwrap();
                let away_club = world.clubs.get(&next_fx.away_club_id).unwrap();
                let snap = engine.snapshot();

                let user_bench: Vec<Value> = match user_side {
                    TeamSide::Home => &engine.home_bench,
                    TeamSide::Away => &engine.away_bench,
                }
                .iter()
                .map(|p| {
                    json!({
                        "id": p.id,
                        "name": p.name,
                        "shirt_number": p.shirt_number,
                        "position": p.position.short_label(),
                        "condition": p.condition,
                        "ca": p.current_ability()
                    })
                })
                .collect();

                let user_tactics = match user_side {
                    TeamSide::Home => engine.home_tactics.clone(),
                    TeamSide::Away => engine.away_tactics.clone(),
                };

                self.active_match = Some(ActiveMatchSession {
                    fixture_id: next_fx.id.clone(),
                    user_side,
                    ai_side,
                    ai_club_id,
                    last_ai_eval_tick: 0,
                    engine,
                });

                Ok(json!({
                    "fixture_id": next_fx.id,
                    "matchday": next_fx.matchday,
                    "competition_name": world.competition_name(&next_fx.competition_id),
                    "is_knockout": next_fx.is_knockout,
                    "round_label": next_fx.round_label,
                    "user_side": user_side,
                    "home_club": {
                        "id": home_club.id,
                        "name": home_club.name,
                        "short_name": home_club.short_name,
                        "primary_color": home_club.primary_color,
                        "secondary_color": home_club.secondary_color,
                    },
                    "away_club": {
                        "id": away_club.id,
                        "name": away_club.name,
                        "short_name": away_club.short_name,
                        "primary_color": away_club.primary_color,
                        "secondary_color": away_club.secondary_color,
                    },
                    "user_bench": user_bench,
                    "user_tactics": user_tactics,
                    "snapshot": snap
                }))
            }

            "match_step" => {
                let ticks = params.get("ticks").and_then(|v| v.as_u64()).unwrap_or(5).clamp(1, 3000) as u32;
                let world = self.world.as_ref().ok_or("No active career")?;
                let session = self.active_match.as_mut().ok_or("No active match")?;

                let snap = session.engine.step_ticks(ticks);
                // Track monotonic tick delta so AI keeps managing properly even across Extra Time clock rewinds
                if session.engine.tick >= session.last_ai_eval_tick.saturating_add(ofm_match::TICKS_PER_MINUTE) {
                    session.last_ai_eval_tick = session.engine.tick;
                    if let Some(ai_club) = world.clubs.get(&session.ai_club_id) {
                        run_ai_in_match_management(&mut session.engine, session.ai_side, ai_club);
                    }
                }
                Ok(serde_json::to_value(snap).unwrap())
            }

            "match_make_substitution" => {
                let session = self.active_match.as_mut().ok_or("No active match")?;
                let out_id = params
                    .get("player_out_id")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing player_out_id")?;
                let in_id = params
                    .get("player_in_id")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing player_in_id")?;
                session
                    .engine
                    .make_substitution(session.user_side, out_id, in_id)?;

                let user_bench: Vec<Value> = match session.user_side {
                    TeamSide::Home => &session.engine.home_bench,
                    TeamSide::Away => &session.engine.away_bench,
                }
                .iter()
                .map(|p| {
                    json!({
                        "id": p.id,
                        "name": p.name,
                        "shirt_number": p.shirt_number,
                        "position": p.position.short_label(),
                        "condition": p.condition,
                        "ca": p.current_ability()
                    })
                })
                .collect();

                Ok(json!({
                    "ok": true,
                    "user_bench": user_bench,
                    "snapshot": session.engine.snapshot()
                }))
            }

            "match_set_tactics" => {
                let session = self.active_match.as_mut().ok_or("No active match")?;
                let tactics_val = params.get("tactics").ok_or("Missing tactics")?;
                let new_tactics: TeamTactics =
                    serde_json::from_value(tactics_val.clone()).map_err(|e| e.to_string())?;
                if new_tactics.slots.len() != 11 {
                    return Err("Live tactics must define exactly 11 slots.".to_string());
                }
                session.engine.apply_tactics(session.user_side, new_tactics);
                // Return what the engine is actually playing, with substitutes in their slots
                let applied = session.engine.team_tactics(session.user_side);
                Ok(json!({ "ok": true, "tactics": applied }))
            }

            "match_team_talk" => {
                let session = self.active_match.as_mut().ok_or("No active match")?;
                let kind_val = params.get("kind").ok_or("Missing team talk kind")?;
                let kind: TeamTalkKind =
                    serde_json::from_value(kind_val.clone()).map_err(|e| e.to_string())?;
                let message = session.engine.apply_team_talk(session.user_side, kind)?;
                Ok(json!({ "ok": true, "message": message }))
            }

            "match_get_stats" => {
                let session = self.active_match.as_ref().ok_or("No active match")?;
                let stats = session.engine.current_stats();
                Ok(serde_json::to_value(stats).unwrap())
            }

            "match_finish" => {
                let (fixture_id, result, stats_val) = {
                    let world = self.world.as_ref().ok_or("No active career")?;
                    let session = self.active_match.as_mut().ok_or("No active match")?;
                    let user_club = world.clubs.get(&world.user_club_id).cloned();
                    let ai_club = world.clubs.get(&session.ai_club_id).cloned();
                    // Symmetric Sim-to-FT: Assistant Manager handles subs, shouts & adjustments for
                    // the user's club identically to the AI manager for any skipped minutes!
                    while !session.engine.is_finished() {
                        session.engine.step_ticks(300);
                        if let Some(uc) = &user_club {
                            run_ai_in_match_management(&mut session.engine, session.user_side, uc);
                        }
                        if let Some(ac) = &ai_club {
                            run_ai_in_match_management(&mut session.engine, session.ai_side, ac);
                        }
                    }
                    let result = session.engine.build_result();
                    let stats_val = serde_json::to_value(&result.stats).unwrap();
                    (session.fixture_id.clone(), result, stats_val)
                };
                {
                    let world = self.world.as_mut().ok_or("No active career")?;
                    world.commit_match_and_simulate_matchday(&fixture_id, result)?;
                }
                self.active_match = None;
                Ok(json!({
                    "committed": true,
                    "stats": stats_val,
                    "dashboard": self.get_dashboard()?
                }))
            }

            "get_career_overview" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                world.ensure_manager_profile_initialized();
                let club = world.clubs.get(&world.user_club_id).ok_or("User club missing")?;
                let tier = world.user_competition().tier;
                let training_upgrade_cost: i64 = if tier >= 2 { 1_400_000 } else { 3_500_000 };
                let youth_upgrade_cost: i64 = if tier >= 2 { 1_200_000 } else { 3_000_000 };
                let board_conf = world.user_board_confidence();
                let next_badge = world.manager_profile.coaching_badge.next();
                Ok(json!({
                    "manager": world.manager_profile,
                    "win_rate_pct": world.manager_profile.win_rate_pct(),
                    "badge_label": world.manager_profile.coaching_badge.label(),
                    "personal_coaching_rating": world.manager_profile.personal_coaching_rating(),
                    "next_badge_label": next_badge.map(|b| b.label()),
                    "next_badge_cost": next_badge.map(|b| b.course_cost()),
                    "tactical_identity": world.user_tactical_identity(),
                    "board_confidence": board_conf,
                    "club_facilities": {
                        "club_name": club.name,
                        "training_facilities": club.training_facilities,
                        "youth_facilities": club.youth_facilities,
                        "balance": club.finances.balance,
                        "transfer_budget": club.finances.transfer_budget,
                        "head_coach_rating": club.staff.head_coach_rating,
                        "training_upgrade_cost": training_upgrade_cost,
                        "youth_upgrade_cost": youth_upgrade_cost,
                    },
                    "season_history": world.season_history
                }))
            }

            "update_manager_name" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                let name = params
                    .get("name")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing name")?;
                world.update_manager_name(name.to_string())?;
                Ok(json!({ "ok": true, "name": world.manager_profile.name }))
            }

            "make_board_request" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                let kind_str = params
                    .get("kind")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing board request kind")?;
                let kind = BoardRequestKind::from_str_opt(kind_str)
                    .ok_or("Unknown board request kind")?;
                let message = world.make_board_request(kind)?;
                Ok(json!({
                    "approved": true,
                    "message": message,
                    "board_confidence": world.user_board_confidence()
                }))
            }

            "get_job_centre" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                world.ensure_manager_profile_initialized();
                Ok(json!({
                    "vacancies": world.job_vacancies,
                    "league_managers": world.league_manager_statuses(),
                    "movements": world.manager_movements,
                    "manager_reputation": world.manager_profile.reputation,
                    "badge_label": world.manager_profile.coaching_badge.label(),
                    "user_club_id": world.user_club_id
                }))
            }

            "apply_for_job" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                let cid = params
                    .get("club_id")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing club_id")?;
                let message = world.apply_for_job(cid)?;
                self.active_match = None;
                Ok(json!({
                    "hired": true,
                    "message": message,
                    "dashboard": self.get_dashboard()?
                }))
            }

            "get_awards" => {
                let world = self.world.as_ref().ok_or("No active career")?;
                let comp_id = params.get("competition_id").and_then(|v| v.as_str());
                let live_awards = world.live_season_awards(comp_id);
                let active_comp = comp_id
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| world.user_competition().id);
                Ok(json!({
                    "live_awards": live_awards,
                    "archived_awards": world.season_awards,
                    "competitions": world.all_competitions(),
                    "active_competition_id": active_comp
                }))
            }

            "get_media_desk" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                world.ensure_manager_profile_initialized();
                Ok(json!({
                    "briefing": world.assistant_briefing(),
                    "press_conference": world.press_conference_pack(),
                    "media_standing_pct": (world.manager_profile.media_standing * 100.0).round() as u32
                }))
            }

            "answer_press_conference" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                let tones_arr = params
                    .get("tones")
                    .and_then(|v| v.as_array())
                    .ok_or("Missing tones array")?;
                let mut tones = Vec::with_capacity(tones_arr.len());
                for item in tones_arr {
                    let s = item.as_str().ok_or("Invalid tone entry")?;
                    let tone = PressTone::from_str_opt(s).ok_or("Unknown press tone")?;
                    tones.push(tone);
                }
                let outcome = world.answer_press_conference(&tones)?;
                Ok(json!({
                    "outcome": outcome,
                    "press_conference": world.press_conference_pack(),
                    "media_standing_pct": (world.manager_profile.media_standing * 100.0).round() as u32
                }))
            }

            "get_data_hub" => {
                let world = self.world.as_ref().ok_or("No active career")?;
                let comp = params
                    .get("competition_id")
                    .and_then(|v| v.as_str())
                    .and_then(|cid| world.all_competitions().into_iter().find(|c| c.id == cid))
                    .unwrap_or_else(|| world.user_competition());
                let hub = build_data_hub_report(
                    &comp,
                    &world.clubs,
                    &world.completed_matches,
                    &world.user_club_id,
                );
                Ok(json!({
                    "hub": hub,
                    "competitions": world.all_competitions()
                }))
            }

            "get_match_analysis" => {
                let world = self.world.as_ref().ok_or("No active career")?;
                let fid = params
                    .get("fixture_id")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing fixture_id")?;
                let rec = world
                    .completed_matches
                    .get(fid)
                    .ok_or("Completed match record not found")?;
                let h = world.clubs.get(&rec.home_club_id);
                let a = world.clubs.get(&rec.away_club_id);
                Ok(json!({
                    "match": rec,
                    "home_name": h.map(|c| c.name.as_str()).unwrap_or(&rec.home_club_id),
                    "away_name": a.map(|c| c.name.as_str()).unwrap_or(&rec.away_club_id),
                    "home_color": h.map(|c| c.primary_color.as_str()).unwrap_or("#24ad73"),
                    "away_color": a.map(|c| c.primary_color.as_str()).unwrap_or("#d8a63e"),
                }))
            }

            _ => Err(format!("Unknown RPC method: {method}")),
        }
    }

    fn get_dashboard(&self) -> Result<Value, String> {
        let world = self.world.as_ref().ok_or("No active career")?;
        let user_club = world
            .clubs
            .get(&world.user_club_id)
            .ok_or("User club not found")?;
        let table = world.league_table();
        let user_row = table.iter().find(|r| r.club_id == world.user_club_id);
        let user_pos = user_row.map(|r| r.position).unwrap_or(1);
        let user_form: Vec<char> = user_row.map(|r| r.recent_form.clone()).unwrap_or_default();
        let user_played = user_row.map(|r| r.played).unwrap_or(0);
        let user_points = user_row.map(|r| r.points).unwrap_or(0);
        let user_gd = user_row.map(|r| r.goal_difference).unwrap_or(0);

        // Quick lookup of club league position across all pyramid tiers (for league & FA Cup cards)
        let mut club_positions: std::collections::BTreeMap<String, u32> = std::collections::BTreeMap::new();
        for comp in world.all_competitions() {
            for r in world.league_table_for(&comp.id) {
                club_positions.insert(r.club_id, r.position);
            }
        }

        let user_comp = world.user_competition();
        let next_fixture = world.next_user_fixture().map(|f| {
            let hn = world.clubs.get(&f.home_club_id).map(|c| c.name.as_str()).unwrap_or("");
            let an = world.clubs.get(&f.away_club_id).map(|c| c.name.as_str()).unwrap_or("");
            json!({
                "id": f.id,
                "matchday": f.matchday,
                "date": f.date,
                "home_club_id": f.home_club_id,
                "away_club_id": f.away_club_id,
                "home_name": hn,
                "away_name": an,
                "home_position": club_positions.get(&f.home_club_id).copied(),
                "away_position": club_positions.get(&f.away_club_id).copied(),
                "is_home": f.home_club_id == world.user_club_id,
                "competition_name": world.competition_name(&f.competition_id),
                "is_knockout": f.is_knockout,
                "round_label": f.round_label
            })
        });

        // Grounded Squad Pulse & Leaders directly from real player stats/morale/condition
        let squad = world.club_squad(&world.user_club_id);
        let sq_len = squad.len().max(1) as f32;
        let avg_morale_pct = (squad.iter().map(|p| p.morale).sum::<f32>() / sq_len * 100.0).round() as u32;
        let avg_condition_pct = (squad.iter().map(|p| p.condition).sum::<f32>() / sq_len * 100.0).round() as u32;
        let injured_count = squad.iter().filter(|p| p.injury_days_remaining > 0).count();

        let top_scorer = squad
            .iter()
            .max_by(|a, b| {
                a.season_stats
                    .goals
                    .cmp(&b.season_stats.goals)
                    .then_with(|| a.technical.finishing.cmp(&b.technical.finishing))
                    .then_with(|| a.current_ability().cmp(&b.current_ability()))
            })
            .map(|p| {
                json!({
                    "id": p.id,
                    "name": p.name,
                    "position": p.position.short_label(),
                    "shirt_number": p.shirt_number,
                    "goals": p.season_stats.goals,
                    "xg": p.season_stats.xg,
                    "appearances": p.season_stats.appearances
                })
            });

        let top_assister = squad
            .iter()
            .max_by(|a, b| {
                a.season_stats
                    .assists
                    .cmp(&b.season_stats.assists)
                    .then_with(|| a.season_stats.key_passes.cmp(&b.season_stats.key_passes))
                    .then_with(|| (a.technical.passing as u16 + a.mental.vision as u16).cmp(&(b.technical.passing as u16 + b.mental.vision as u16)))
            })
            .map(|p| {
                json!({
                    "id": p.id,
                    "name": p.name,
                    "position": p.position.short_label(),
                    "shirt_number": p.shirt_number,
                    "assists": p.season_stats.assists,
                    "xa": p.season_stats.xa,
                    "key_passes": p.season_stats.key_passes
                })
            });

        let top_rated = squad
            .iter()
            .max_by(|a, b| {
                a.season_stats
                    .average_rating()
                    .partial_cmp(&b.season_stats.average_rating())
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| a.current_ability().cmp(&b.current_ability()))
            })
            .map(|p| {
                json!({
                    "id": p.id,
                    "name": p.name,
                    "position": p.position.short_label(),
                    "shirt_number": p.shirt_number,
                    "avg_rating": p.season_stats.average_rating(),
                    "ca": p.current_ability(),
                    "condition": p.condition
                })
            });

        let tactics_summary = world.club_tactics.get(&world.user_club_id).map(|t| {
            let slots: Vec<Value> = t
                .slots
                .iter()
                .map(|s| {
                    let p = s.player_id.as_deref().and_then(|pid| world.players.get(pid));
                    json!({
                        "slot_index": s.slot_index,
                        "label": s.label,
                        "base_x": s.base_x,
                        "base_y": s.base_y,
                        "player_name": p.map(|pl| pl.name.as_str()).unwrap_or(""),
                        "shirt_number": p.map(|pl| pl.shirt_number).unwrap_or(0)
                    })
                })
                .collect();
            json!({
                "formation_name": t.formation_name,
                "oop_formation_name": t.oop_formation_name,
                "mentality": t.instructions.mentality,
                "pressing_intensity": t.instructions.pressing_intensity,
                "defensive_line": t.instructions.defensive_line,
                "slots": slots
            })
        });

        let pending_bids_count = world
            .incoming_bids
            .iter()
            .filter(|b| b.status == ofm_world::IncomingBidStatus::Pending)
            .count();

        Ok(json!({
            "world_name": world.world_name,
            "competition_name": user_comp.name,
            "user_league_id": user_comp.id,
            "user_tier": user_comp.tier,
            "competitions": world.all_competitions(),
            "cup_name": world.cup_name,
            "season": world.competition.current_season,
            "current_date": world.current_date,
            "current_matchday": world.current_matchday,
            "seed": world.seed,
            "manager_name": world.manager_profile.name,
            "manager_nationality": world.manager_profile.nationality,
            "season_complete": world.season_complete,
            "season_history": world.season_history,
            "cup_winner_name": world.cup_winner_name(),
            "transfer_window": world.transfer_window(),
            "pending_bids_count": pending_bids_count,
            "ffp_status": world.user_ffp_report().status,
            "user_club": {
                "id": user_club.id,
                "name": user_club.name,
                "short_name": user_club.short_name,
                "primary_color": user_club.primary_color,
                "secondary_color": user_club.secondary_color,
                "stadium_name": user_club.stadium_name,
                "stadium_capacity": user_club.stadium_capacity,
                "reputation": user_club.reputation,
                "league_position": user_pos,
                "played": user_played,
                "points": user_points,
                "goal_difference": user_gd,
                "recent_form": user_form,
                "balance": user_club.finances.balance,
                "transfer_budget": user_club.finances.transfer_budget,
                "wage_budget_weekly": user_club.finances.wage_budget_weekly,
                "weekly_wage_bill": world.club_weekly_wage_bill(&user_club.id),
                "board_expectation": user_club.board_expectation.label_for_tier(user_comp.tier),
            },
            "squad_pulse": {
                "avg_morale_pct": avg_morale_pct,
                "avg_condition_pct": avg_condition_pct,
                "injured_count": injured_count,
                "squad_size": squad.len(),
                "top_scorer": top_scorer,
                "top_assister": top_assister,
                "top_rated": top_rated,
            },
            "tactics_summary": tactics_summary,
            "next_fixture": next_fixture,
            "top_table": table.into_iter().take(8).collect::<Vec<_>>(),
            "news": world.news.iter().take(10).collect::<Vec<_>>()
        }))
    }
}

struct EngineJob {
    raw_json: String,
    reply_tx: mpsc::SyncSender<String>,
}

fn dispatch_json(raw: &str, state: &mut BridgeState) -> RpcResponse {
    match serde_json::from_str::<RpcRequest>(raw) {
        Ok(req) => match state.handle(&req.method, req.params) {
            Ok(res) => RpcResponse {
                id: req.id,
                result: Some(res),
                error: None,
            },
            Err(err) => RpcResponse {
                id: req.id,
                result: None,
                error: Some(err),
            },
        },
        Err(e) => RpcResponse {
            id: 0,
            result: None,
            error: Some(format!("Malformed JSON request: {e}")),
        },
    }
}

fn constant_time_eq(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn allowed_cors_origin(origin: Option<&str>) -> Option<&str> {
    let raw = origin?.trim();
    match raw {
        "null" | "http://localhost:5173" | "http://127.0.0.1:5173" => Some(raw),
        _ => None,
    }
}

fn write_http_response(
    writer: &mut TcpStream,
    status: &str,
    body: &str,
    cors_origin: Option<&str>,
) {
    let cors_headers = match cors_origin {
        Some(orig) => format!(
            "Access-Control-Allow-Origin: {orig}\r\n\
             Vary: Origin\r\n\
             Access-Control-Allow-Methods: POST, GET, OPTIONS\r\n\
             Access-Control-Allow-Headers: Content-Type, X-OFM-Token\r\n"
        ),
        None => String::new(),
    };
    let resp = format!(
        "HTTP/1.1 {status}\r\n\
         Content-Type: application/json; charset=utf-8\r\n\
         {cors_headers}\
         Content-Length: {}\r\n\
         Connection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = writer.write_all(resp.as_bytes());
    let _ = writer.flush();
}

const MAX_HTTP_BODY_BYTES: usize = 10 * 1024 * 1024;
const MAX_CONCURRENT_CONNS: usize = 64;

fn execute_on_engine(tx: &mpsc::Sender<EngineJob>, raw_json: String) -> Option<String> {
    let (reply_tx, reply_rx) = mpsc::sync_channel(1);
    tx.send(EngineJob { raw_json, reply_tx }).ok()?;
    reply_rx.recv().ok()
}

fn handle_client(
    stream: TcpStream,
    engine_tx: &mpsc::Sender<EngineJob>,
    expected_token: Option<&str>,
) {
    // P5: Short initial read timeout so idle/non-HTTP sockets never stall the bridge
    let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(15)));
    let Ok(cloned) = stream.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(cloned);
    let mut writer = stream;

    let mut first_line = String::new();
    if reader.read_line(&mut first_line).unwrap_or(0) == 0 {
        return;
    }
    let trimmed = first_line.trim();
    if trimmed.is_empty() {
        return;
    }

    let is_http = trimmed.contains(" HTTP/");
    if is_http {
        let mut content_length: usize = 0;
        let mut bad_content_length = false;
        let mut origin_header: Option<String> = None;
        let mut token_header: Option<String> = None;
        let mut header_count = 0usize;

        loop {
            let mut hline = String::new();
            if reader.read_line(&mut hline).unwrap_or(0) == 0 {
                break;
            }
            let h = hline.trim();
            if h.is_empty() {
                break;
            }
            header_count += 1;
            if header_count > 128 {
                write_http_response(&mut writer, "431 Request Header Fields Too Large", r#"{"error":"Too many headers"}"#, None);
                return;
            }
            if let Some((k, v)) = h.split_once(':') {
                let key = k.trim();
                let val = v.trim();
                if key.eq_ignore_ascii_case("content-length") {
                    match val.parse::<usize>() {
                        Ok(len) => content_length = len,
                        Err(_) => bad_content_length = true,
                    }
                } else if key.eq_ignore_ascii_case("origin") {
                    origin_header = Some(val.to_string());
                } else if key.eq_ignore_ascii_case("x-ofm-token") {
                    token_header = Some(val.to_string());
                }
            }
        }

        let cors_origin = allowed_cors_origin(origin_header.as_deref());

        if trimmed.starts_with("OPTIONS ") {
            write_http_response(&mut writer, "204 No Content", "", cors_origin);
            return;
        }
        if trimmed.starts_with("GET ") {
            let health = json!({
                "status": "ok",
                "version": env!("CARGO_PKG_VERSION"),
                "auth_required": expected_token.is_some()
            })
            .to_string();
            write_http_response(&mut writer, "200 OK", &health, cors_origin);
            return;
        }
        if !trimmed.starts_with("POST ") {
            write_http_response(
                &mut writer,
                "405 Method Not Allowed",
                r#"{"error":"Method not allowed"}"#,
                None,
            );
            return;
        }

        // P3: Enforce shared launch token on all POST /rpc calls when configured
        if let Some(required) = expected_token {
            let authorized = token_header
                .as_deref()
                .map(|provided| constant_time_eq(provided, required))
                .unwrap_or(false);
            if !authorized {
                write_http_response(
                    &mut writer,
                    "401 Unauthorized",
                    r#"{"error":"Missing or invalid X-OFM-Token"}"#,
                    None,
                );
                return;
            }
        }

        if bad_content_length {
            write_http_response(
                &mut writer,
                "400 Bad Request",
                r#"{"error":"Invalid Content-Length"}"#,
                cors_origin,
            );
            return;
        }
        if content_length > MAX_HTTP_BODY_BYTES {
            write_http_response(
                &mut writer,
                "413 Payload Too Large",
                r#"{"error":"Payload exceeds 10 MiB limit"}"#,
                cors_origin,
            );
            return;
        }

        // Allow up to 5s to read large POST bodies once headers are validated
        let _ = reader.get_ref().set_read_timeout(Some(Duration::from_secs(5)));
        let mut body_buf = vec![0u8; content_length];
        if content_length > 0 && reader.read_exact(&mut body_buf).is_err() {
            write_http_response(
                &mut writer,
                "400 Bad Request",
                r#"{"error":"Incomplete body"}"#,
                cors_origin,
            );
            return;
        }
        let body_str = String::from_utf8_lossy(&body_buf).into_owned();
        let encoded = execute_on_engine(engine_tx, body_str)
            .unwrap_or_else(|| r#"{"id":0,"error":"Engine shutting down"}"#.to_string());
        write_http_response(&mut writer, "200 OK", &encoded, cors_origin);
        return;
    }

    // Raw newline-delimited TCP JSON-RPC mode is disabled whenever a token is configured
    // so unauthenticated local sockets cannot bypass HTTP token auth.
    if expected_token.is_some() {
        write_http_response(
            &mut writer,
            "401 Unauthorized",
            r#"{"error":"HTTP POST with X-OFM-Token required"}"#,
            None,
        );
        return;
    }

    // Legacy local TCP JSON-RPC mode (used when running without --token in CLI tests)
    let _ = reader.get_ref().set_read_timeout(Some(Duration::from_secs(15)));
    if let Some(encoded) = execute_on_engine(engine_tx, trimmed.to_string()) {
        if writer.write_all(encoded.as_bytes()).is_err() || writer.write_all(b"\n").is_err() {
            return;
        }
        let _ = writer.flush();
    }

    for line in reader.lines() {
        let Ok(raw) = line else { break };
        if raw.trim().is_empty() {
            continue;
        }
        if let Some(encoded) = execute_on_engine(engine_tx, raw) {
            if writer.write_all(encoded.as_bytes()).is_err() || writer.write_all(b"\n").is_err() {
                break;
            }
            let _ = writer.flush();
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut port: u16 = 47890;
    let mut data_dir = PathBuf::from("data");
    let mut saves_dir = PathBuf::from("saves");
    let mut token: Option<String> = env::var("OFM_BRIDGE_TOKEN")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--port" if i + 1 < args.len() => {
                port = args[i + 1].parse().unwrap_or(47890);
                i += 2;
            }
            "--data-dir" if i + 1 < args.len() => {
                data_dir = PathBuf::from(&args[i + 1]);
                i += 2;
            }
            "--saves-dir" if i + 1 < args.len() => {
                saves_dir = PathBuf::from(&args[i + 1]);
                i += 2;
            }
            "--token" if i + 1 < args.len() => {
                let t = args[i + 1].trim().to_string();
                token = if t.is_empty() { None } else { Some(t) };
                i += 2;
            }
            _ => i += 1,
        }
    }

    let listener = TcpListener::bind(("127.0.0.1", port)).expect("Failed to bind ofm-bridge TCP port");
    let actual_port = listener.local_addr().unwrap().port();
    println!("OFM_BRIDGE_READY port={}", actual_port);
    let _ = std::io::stdout().flush();

    // Dedicated single-threaded engine owner fed by non-blocking connection reader threads
    let (engine_tx, engine_rx) = mpsc::channel::<EngineJob>();
    let engine_data_dir = data_dir;
    let engine_saves_dir = saves_dir;
    thread::spawn(move || {
        let mut state = BridgeState::new(engine_data_dir, engine_saves_dir);
        while let Ok(job) = engine_rx.recv() {
            let rpc_resp = dispatch_json(&job.raw_json, &mut state);
            let encoded = serde_json::to_string(&rpc_resp).unwrap_or_else(|_| "{}".to_string());
            let _ = job.reply_tx.send(encoded);
        }
    });

    let active_conns = Arc::new(AtomicUsize::new(0));
    let shared_token: Arc<Option<String>> = Arc::new(token);

    for stream in listener.incoming().flatten() {
        if active_conns.load(Ordering::Relaxed) >= MAX_CONCURRENT_CONNS {
            drop(stream);
            continue;
        }
        active_conns.fetch_add(1, Ordering::Relaxed);
        let tx = engine_tx.clone();
        let tok = Arc::clone(&shared_token);
        let counter = Arc::clone(&active_conns);
        thread::spawn(move || {
            handle_client(stream, &tx, tok.as_deref());
            counter.fetch_sub(1, Ordering::Relaxed);
        });
    }
}
