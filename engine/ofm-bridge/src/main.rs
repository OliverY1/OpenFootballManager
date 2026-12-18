use ofm_ai::run_ai_in_match_management;
use ofm_core::{TeamSide};
use ofm_match::{MatchEngine, TeamTalkKind};
use ofm_persistence::{create_world_from_pack, list_saves, load_career, load_data_pack, save_career};
use ofm_tactics::{Formation, PlayerRole, TeamTactics};
use ofm_world::{TransferOfferRequest, WorldState};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::env;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;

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
    last_ai_eval_minute: u32,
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

    fn handle(&mut self, method: &str, params: Value) -> Result<Value, String> {
        match method {
            "ping" => Ok(json!({ "status": "ok", "version": env!("CARGO_PKG_VERSION") })),

            "list_clubs_in_pack" => {
                let pack_id = params
                    .get("pack_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("default_world");
                let pack = load_data_pack(&self.data_dir.join(pack_id)).map_err(|e| e.to_string())?;
                let clubs_summary: Vec<Value> = pack
                    .clubs
                    .iter()
                    .map(|c| {
                        let squad_count = pack
                            .players
                            .iter()
                            .filter(|p| p.club_id.as_deref() == Some(c.id.as_str()))
                            .count();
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
                            "board_expectation": c.board_expectation.label(),
                            "manager_name": c.manager.name,
                            "squad_count": squad_count
                        })
                    })
                    .collect();
                let competitions = if pack.manifest.competitions.is_empty() {
                    vec![pack.manifest.competition.clone()]
                } else {
                    pack.manifest.competitions.clone()
                };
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
                let club_id = params
                    .get("club_id")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing club_id")?;
                let seed = params
                    .get("seed")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(20260808);
                let world = create_world_from_pack(&self.data_dir.join(pack_id), club_id, seed)
                    .map_err(|e| e.to_string())?;
                self.world = Some(world);
                self.active_match = None;
                self.get_dashboard()
            }

            "save_career" => {
                let world = self.world.as_ref().ok_or("No active career")?;
                let slot = params
                    .get("slot_name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("autosave");
                let path = save_career(&self.saves_dir, slot, world).map_err(|e| e.to_string())?;
                Ok(json!({ "saved": true, "path": path.to_string_lossy() }))
            }

            "load_career" => {
                let slot = params
                    .get("slot_name")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing slot_name")?;
                let world = load_career(&self.saves_dir, slot).map_err(|e| e.to_string())?;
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
                let wage_bill = world.club_weekly_wage_bill(cid);
                let squad_size = world.club_squad(cid).len();
                Ok(json!({
                    "club": club,
                    "weekly_wage_bill": wage_bill,
                    "squad_size": squad_size,
                    "board_expectation_label": club.board_expectation.label()
                }))
            }

            "get_squad" => {
                let world = self.world.as_ref().ok_or("No active career")?;
                let cid = params
                    .get("club_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&world.user_club_id);
                let club = world.clubs.get(cid).ok_or("Club not found")?;
                let year = world.current_year();
                let scout_skill = world
                    .clubs
                    .get(&world.user_club_id)
                    .map(|c| c.staff.chief_scout)
                    .unwrap_or(12);
                let squad: Vec<Value> = world
                    .club_squad(cid)
                    .into_iter()
                    .map(|p| {
                        let ca = p.current_ability();
                        let val = p.market_value(year, club.reputation);
                        let est = p.scout_estimate(scout_skill);
                        json!({
                            "id": p.id,
                            "name": p.name,
                            "shirt_number": p.shirt_number,
                            "position": p.position.short_label(),
                            "age": p.age_in_year(year),
                            "nationality": p.nationality,
                            "current_ability": ca,
                            "scout_estimate": est,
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
                        })
                    })
                    .collect();
                Ok(json!({ "club_name": club.name, "players": squad }))
            }

            "get_player_profile" => {
                let world = self.world.as_ref().ok_or("No active career")?;
                let pid = params
                    .get("player_id")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing player_id")?;
                let p = world.players.get(pid).ok_or("Player not found")?;
                let year = world.current_year();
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
                let scout_skill = world
                    .clubs
                    .get(&world.user_club_id)
                    .map(|c| c.staff.chief_scout)
                    .unwrap_or(12);
                Ok(json!({
                    "player": p,
                    "club_name": club_name,
                    "age": p.age_in_year(year),
                    "current_ability": p.current_ability(),
                    "market_value": p.market_value(year, club_rep),
                    "scout_estimate": p.scout_estimate(scout_skill),
                    "is_user_player": p.club_id.as_deref() == Some(world.user_club_id.as_str())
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
                if params.get("auto_pick").and_then(|v| v.as_bool()).unwrap_or(false) {
                    let squad = world.club_squad(&world.user_club_id);
                    tactics.auto_pick_lineup(&squad);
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
                    .to_lowercase();
                let pos_filter = params.get("position").and_then(|v| v.as_str()).unwrap_or("ALL");
                let free_only = params.get("free_agents_only").and_then(|v| v.as_bool()).unwrap_or(false);

                let year = world.current_year();
                let user_club = world.clubs.get(&world.user_club_id).ok_or("User club missing")?;
                let scout_skill = user_club.staff.chief_scout;

                let mut targets: Vec<Value> = world
                    .players
                    .values()
                    .filter(|p| p.club_id.as_deref() != Some(world.user_club_id.as_str()))
                    .filter(|p| !free_only || p.club_id.is_none())
                    .filter(|p| pos_filter == "ALL" || p.position.short_label() == pos_filter)
                    .filter(|p| query.is_empty() || p.name.to_lowercase().contains(&query))
                    .map(|p| {
                        let (cname, rep) = p
                            .club_id
                            .as_deref()
                            .and_then(|cid| world.clubs.get(cid))
                            .map(|c| (c.name.clone(), c.reputation))
                            .unwrap_or_else(|| ("Free Agent".to_string(), 5500));
                        let est = p.scout_estimate(scout_skill);
                        let val = if p.club_id.is_none() {
                            0
                        } else {
                            p.market_value(year, rep)
                        };
                        json!({
                            "id": p.id,
                            "name": p.name,
                            "position": p.position.short_label(),
                            "age": p.age_in_year(year),
                            "nationality": p.nationality,
                            "club_name": cname,
                            "is_free_agent": p.club_id.is_none(),
                            "market_value": val,
                            "weekly_wage": p.contract.weekly_wage,
                            "expiry_year": p.contract.expiry_year,
                            "scout_estimate": est,
                            "sort_ca": p.current_ability()
                        })
                    })
                    .collect();

                targets.sort_by(|a, b| {
                    b["sort_ca"]
                        .as_u64()
                        .unwrap_or(0)
                        .cmp(&a["sort_ca"].as_u64().unwrap_or(0))
                });
                targets.truncate(60);

                Ok(json!({
                    "transfer_budget": user_club.finances.transfer_budget,
                    "wage_budget_weekly": user_club.finances.wage_budget_weekly,
                    "current_wage_bill": world.club_weekly_wage_bill(&world.user_club_id),
                    "players": targets,
                    "recent_transfers": world.transfers
                }))
            }

            "make_transfer_offer" => {
                let world = self.world.as_mut().ok_or("No active career")?;
                let req = TransferOfferRequest {
                    buyer_club_id: world.user_club_id.clone(),
                    player_id: params
                        .get("player_id")
                        .and_then(|v| v.as_str())
                        .ok_or("Missing player_id")?
                        .to_string(),
                    fee: params.get("fee").and_then(|v| v.as_i64()).unwrap_or(0),
                    weekly_wage: params
                        .get("weekly_wage")
                        .and_then(|v| v.as_i64())
                        .unwrap_or(15_000),
                    contract_years: params
                        .get("contract_years")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(3) as u32,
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
                let years = params
                    .get("contract_years")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(3) as u32;
                let uid = world.user_club_id.clone();
                let resp = world.renew_player_contract(&uid, pid, wage, years);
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
                    last_ai_eval_minute: 0,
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
                let cur_min = session.engine.match_minute();
                if cur_min > session.last_ai_eval_minute {
                    session.last_ai_eval_minute = cur_min;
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
                session.engine.apply_tactics(session.user_side, new_tactics);
                Ok(json!({ "ok": true }))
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
                let session = self.active_match.take().ok_or("No active match")?;
                let world = self.world.as_mut().ok_or("No active career")?;
                let mut engine = session.engine;
                let ai_club = world.clubs.get(&session.ai_club_id).cloned();
                // If user clicks finish early or after full time, ensure engine runs to completion cleanly
                while !engine.is_finished() {
                    engine.step_ticks(600);
                    if let Some(ac) = &ai_club {
                        run_ai_in_match_management(&mut engine, session.ai_side, ac);
                    }
                }
                let result = engine.build_result();
                let stats_val = serde_json::to_value(&result.stats).unwrap();
                world.commit_match_and_simulate_matchday(&session.fixture_id, result)?;
                Ok(json!({
                    "committed": true,
                    "stats": stats_val,
                    "dashboard": self.get_dashboard()?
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
        let user_pos = table
            .iter()
            .find(|r| r.club_id == world.user_club_id)
            .map(|r| r.position)
            .unwrap_or(1);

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
                "is_home": f.home_club_id == world.user_club_id,
                "competition_name": world.competition_name(&f.competition_id),
                "is_knockout": f.is_knockout,
                "round_label": f.round_label
            })
        });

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
            "season_complete": world.season_complete,
            "season_history": world.season_history,
            "cup_winner_name": world.cup_winner_name(),
            "user_club": {
                "id": user_club.id,
                "name": user_club.name,
                "short_name": user_club.short_name,
                "primary_color": user_club.primary_color,
                "secondary_color": user_club.secondary_color,
                "league_position": user_pos,
                "balance": user_club.finances.balance,
                "transfer_budget": user_club.finances.transfer_budget,
                "wage_budget_weekly": user_club.finances.wage_budget_weekly,
                "weekly_wage_bill": world.club_weekly_wage_bill(&user_club.id),
                "board_expectation": user_club.board_expectation.label(),
            },
            "next_fixture": next_fixture,
            "top_table": table.into_iter().take(8).collect::<Vec<_>>(),
            "news": world.news.iter().take(10).collect::<Vec<_>>()
        }))
    }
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

fn write_http_response(writer: &mut TcpStream, status: &str, body: &str) {
    let resp = format!(
        "HTTP/1.1 {status}\r\n\
         Content-Type: application/json; charset=utf-8\r\n\
         Access-Control-Allow-Origin: *\r\n\
         Access-Control-Allow-Methods: POST, GET, OPTIONS\r\n\
         Access-Control-Allow-Headers: Content-Type\r\n\
         Content-Length: {}\r\n\
         Connection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = writer.write_all(resp.as_bytes());
    let _ = writer.flush();
}

fn handle_client(stream: TcpStream, state: &mut BridgeState) {
    let mut reader = BufReader::new(stream.try_clone().expect("clone stream"));
    let mut writer = stream;

    let mut first_line = String::new();
    if reader.read_line(&mut first_line).unwrap_or(0) == 0 {
        return;
    }
    let trimmed = first_line.trim();
    if trimmed.is_empty() {
        return;
    }

    // Auto-detect HTTP/1.1 requests vs persistent raw TCP JSON-RPC streams!
    if trimmed.starts_with("POST ") || trimmed.starts_with("GET ") || trimmed.starts_with("OPTIONS ") {
        let mut content_length: usize = 0;
        loop {
            let mut hline = String::new();
            if reader.read_line(&mut hline).unwrap_or(0) == 0 {
                break;
            }
            let h = hline.trim();
            if h.is_empty() {
                break;
            }
            if let Some((k, v)) = h.split_once(':') {
                if k.trim().eq_ignore_ascii_case("content-length") {
                    content_length = v.trim().parse().unwrap_or(0);
                }
            }
        }

        if trimmed.starts_with("OPTIONS ") {
            write_http_response(&mut writer, "204 No Content", "");
            return;
        }
        if trimmed.starts_with("GET ") {
            let health = json!({ "status": "ok", "version": env!("CARGO_PKG_VERSION") }).to_string();
            write_http_response(&mut writer, "200 OK", &health);
            return;
        }

        let mut body_buf = vec![0u8; content_length.min(10 * 1024 * 1024)];
        if content_length > 0 && reader.read_exact(&mut body_buf).is_err() {
            write_http_response(&mut writer, "400 Bad Request", r#"{"error":"Incomplete body"}"#);
            return;
        }
        let body_str = String::from_utf8_lossy(&body_buf);
        let rpc_resp = dispatch_json(&body_str, state);
        let encoded = serde_json::to_string(&rpc_resp).unwrap_or_else(|_| "{}".to_string());
        write_http_response(&mut writer, "200 OK", &encoded);
        return;
    }

    // Raw newline-delimited TCP JSON-RPC mode (used by Godot 4 client & TCP tests)
    let first_resp = dispatch_json(trimmed, state);
    if let Ok(encoded) = serde_json::to_string(&first_resp) {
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
        let resp = dispatch_json(&raw, state);
        if let Ok(encoded) = serde_json::to_string(&resp) {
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
            _ => i += 1,
        }
    }

    let listener = TcpListener::bind(("127.0.0.1", port)).expect("Failed to bind ofm-bridge TCP port");
    let actual_port = listener.local_addr().unwrap().port();
    println!("OFM_BRIDGE_READY port={}", actual_port);
    let _ = std::io::stdout().flush();

    let mut state = BridgeState::new(data_dir, saves_dir);
    for stream in listener.incoming().flatten() {
        handle_client(stream, &mut state);
    }
}
