use ofm_core::{MatchEvent, MatchEventKind, Position, TeamSide};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TeamMatchStats {
    pub goals: u32,
    pub xg: f32,
    pub shots: u32,
    pub shots_on_target: u32,
    pub possession_ticks: u32,
    pub possession_pct: f32,
    pub passes_attempted: u32,
    pub passes_completed: u32,
    pub pass_accuracy_pct: f32,
    pub avg_pass_length: f32,
    pub progressive_passes: u32,
    pub key_passes: u32,
    pub crosses: u32,
    pub dribbles_attempted: u32,
    pub dribbles_won: u32,
    pub tackles_attempted: u32,
    pub tackles_won: u32,
    pub interceptions: u32,
    pub recoveries: u32,
    pub clearances: u32,
    pub saves: u32,
    pub blocks: u32,
    pub fouls: u32,
    pub yellow_cards: u32,
    pub red_cards: u32,
    pub corners: u32,
    pub offsides: u32,
    pub ppda: f32,
    pub avg_defensive_line_x: f32,
    #[serde(default)]
    pub field_tilt_pct: f32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlayerMatchStats {
    pub player_id: String,
    pub player_name: String,
    pub team: Option<TeamSide>,
    pub position: Option<Position>,
    #[serde(default)]
    pub started: bool,
    pub minutes_played: u32,
    pub goals: u32,
    pub assists: u32,
    pub xg: f32,
    pub xa: f32,
    pub shots: u32,
    pub shots_on_target: u32,
    pub passes_attempted: u32,
    pub passes_completed: u32,
    pub progressive_passes: u32,
    pub key_passes: u32,
    pub dribbles_attempted: u32,
    pub dribbles_won: u32,
    pub tackles_attempted: u32,
    pub tackles_won: u32,
    pub interceptions: u32,
    pub recoveries: u32,
    pub clearances: u32,
    pub saves: u32,
    pub fouls: u32,
    pub yellow_card: bool,
    pub red_card: bool,
    pub rating: f32,
    #[serde(default)]
    pub avg_x: f32,
    #[serde(default)]
    pub avg_y: f32,
    #[serde(default)]
    pub touches: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MatchTelemetry {
    pub home_possession_ticks: u32,
    pub away_possession_ticks: u32,
    /// Opponent passes in their own defensive 60% vs defensive actions in that zone (for PPDA)
    pub home_opp_def_zone_passes: u32,
    pub home_high_def_actions: u32,
    pub away_opp_def_zone_passes: u32,
    pub away_high_def_actions: u32,
    pub home_def_line_x_sum: f64,
    pub home_def_line_samples: u32,
    pub away_def_line_x_sum: f64,
    pub away_def_line_samples: u32,
    /// 12x8 (96-cell) spatial possession heatmaps normalized to each team's left-to-right attacking frame.
    #[serde(default)]
    pub home_heatmap: Vec<u32>,
    #[serde(default)]
    pub away_heatmap: Vec<u32>,
    #[serde(default)]
    pub home_final_third_ticks: u32,
    #[serde(default)]
    pub away_final_third_ticks: u32,
    /// Per-player normalized attacking-frame position sums: player_id -> (sum_x, sum_y, samples)
    #[serde(default)]
    pub player_pos_sums: BTreeMap<String, (f64, f64, u32)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PassNetworkLink {
    pub team: TeamSide,
    pub from_id: String,
    pub to_id: String,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerParticipantMeta {
    pub player_id: String,
    pub player_name: String,
    pub team: TeamSide,
    pub position: Position,
    #[serde(default)]
    pub started: bool,
    pub minutes_played: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShotLogEntry {
    pub minute: u32,
    pub team: TeamSide,
    pub player_name: String,
    pub x: f32,
    pub y: f32,
    pub xg: f32,
    pub on_target: bool,
    pub is_goal: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MatchStatsReport {
    pub home: TeamMatchStats,
    pub away: TeamMatchStats,
    pub players: BTreeMap<String, PlayerMatchStats>,
    pub shots_log: Vec<ShotLogEntry>,
    #[serde(default)]
    pub pass_network: Vec<PassNetworkLink>,
    #[serde(default)]
    pub home_heatmap: Vec<u32>,
    #[serde(default)]
    pub away_heatmap: Vec<u32>,
}

/// Strictly derives all team and player statistics from simulated `MatchEvent` logs
/// and continuous tick telemetry. Never fabricates any metric.
pub fn aggregate_match_stats(
    events: &[MatchEvent],
    telemetry: &MatchTelemetry,
    participants: &[PlayerParticipantMeta],
) -> MatchStatsReport {
    let mut home = TeamMatchStats::default();
    let mut away = TeamMatchStats::default();
    let mut players: BTreeMap<String, PlayerMatchStats> = BTreeMap::new();

    for meta in participants {
        players.insert(
            meta.player_id.clone(),
            PlayerMatchStats {
                player_id: meta.player_id.clone(),
                player_name: meta.player_name.clone(),
                team: Some(meta.team),
                position: Some(meta.position),
                started: meta.started,
                minutes_played: meta.minutes_played,
                rating: 6.2,
                ..Default::default()
            },
        );
    }

    let mut home_pass_len_sum = 0.0_f32;
    let mut away_pass_len_sum = 0.0_f32;
    let mut shots_log: Vec<ShotLogEntry> = Vec::new();
    let mut pass_pairs: BTreeMap<(TeamSide, String, String), u32> = BTreeMap::new();

    for ev in events {
        let team_stats = match ev.team {
            TeamSide::Home => &mut home,
            TeamSide::Away => &mut away,
        };
        let p_id = ev.player_id.as_deref();

        match &ev.kind {
            MatchEventKind::Pass {
                target_player_id,
                end_pos,
                completed,
                progressive,
                key_pass,
                is_cross,
                ..
            } => {
                team_stats.passes_attempted += 1;
                let dist = ev.position.distance(*end_pos);
                match ev.team {
                    TeamSide::Home => home_pass_len_sum += dist,
                    TeamSide::Away => away_pass_len_sum += dist,
                }
                if *completed {
                    team_stats.passes_completed += 1;
                    if let (Some(src), Some(dst)) = (p_id, target_player_id.as_deref()) {
                        if src != dst {
                            let (a, b) = if src < dst {
                                (src.to_string(), dst.to_string())
                            } else {
                                (dst.to_string(), src.to_string())
                            };
                            *pass_pairs.entry((ev.team, a, b)).or_insert(0) += 1;
                        }
                    }
                }
                if *progressive && *completed {
                    team_stats.progressive_passes += 1;
                }
                if *key_pass {
                    team_stats.key_passes += 1;
                }
                if *is_cross {
                    team_stats.crosses += 1;
                }
                if let Some(id) = p_id {
                    if let Some(ps) = players.get_mut(id) {
                        ps.passes_attempted += 1;
                        if *completed {
                            ps.passes_completed += 1;
                        }
                        if *progressive && *completed {
                            ps.progressive_passes += 1;
                        }
                        if *key_pass {
                            ps.key_passes += 1;
                        }
                    }
                }
            }
            MatchEventKind::Dribble { successful } => {
                team_stats.dribbles_attempted += 1;
                if *successful {
                    team_stats.dribbles_won += 1;
                }
                if let Some(id) = p_id {
                    if let Some(ps) = players.get_mut(id) {
                        ps.dribbles_attempted += 1;
                        if *successful {
                            ps.dribbles_won += 1;
                        }
                    }
                }
            }
            MatchEventKind::Tackle { won, .. } => {
                team_stats.tackles_attempted += 1;
                if *won {
                    team_stats.tackles_won += 1;
                }
                if let Some(id) = p_id {
                    if let Some(ps) = players.get_mut(id) {
                        ps.tackles_attempted += 1;
                        if *won {
                            ps.tackles_won += 1;
                        }
                    }
                }
            }
            MatchEventKind::Interception => {
                team_stats.interceptions += 1;
                if let Some(id) = p_id {
                    if let Some(ps) = players.get_mut(id) {
                        ps.interceptions += 1;
                    }
                }
            }
            MatchEventKind::Recovery => {
                team_stats.recoveries += 1;
                if let Some(id) = p_id {
                    if let Some(ps) = players.get_mut(id) {
                        ps.recoveries += 1;
                    }
                }
            }
            MatchEventKind::Clearance => {
                team_stats.clearances += 1;
                if let Some(id) = p_id {
                    if let Some(ps) = players.get_mut(id) {
                        ps.clearances += 1;
                    }
                }
            }
            MatchEventKind::Shot(ctx) => {
                team_stats.shots += 1;
                team_stats.xg += ctx.xg;
                if ctx.on_target {
                    team_stats.shots_on_target += 1;
                }
                // Normalize coordinates across halves & extra time so Home shots always attack right (x -> 105)
                // and Away shots always attack left (x -> 0) on the Data Hub Shot Map.
                let dist_right = ev
                    .position
                    .distance(ofm_core::Vec2::new(ofm_core::PITCH_LENGTH, ofm_core::HALF_WIDTH));
                let dist_left = ev
                    .position
                    .distance(ofm_core::Vec2::new(0.0, ofm_core::HALF_WIDTH));
                let attacked_right =
                    (dist_right - ctx.distance).abs() <= (dist_left - ctx.distance).abs();
                let want_right = ev.team == TeamSide::Home;
                let (norm_x, norm_y) = if attacked_right == want_right {
                    (ev.position.x, ev.position.y)
                } else {
                    (
                        ofm_core::PITCH_LENGTH - ev.position.x,
                        ofm_core::PITCH_WIDTH - ev.position.y,
                    )
                };
                shots_log.push(ShotLogEntry {
                    minute: ev.minute,
                    team: ev.team,
                    player_name: ev.player_name.clone().unwrap_or_default(),
                    x: norm_x,
                    y: norm_y,
                    xg: ctx.xg,
                    on_target: ctx.on_target,
                    is_goal: false,
                });
                if let Some(id) = p_id {
                    if let Some(ps) = players.get_mut(id) {
                        ps.shots += 1;
                        ps.xg += ctx.xg;
                        if ctx.on_target {
                            ps.shots_on_target += 1;
                        }
                    }
                }
                if let Some(assist_id) = &ctx.assist_player_id {
                    if let Some(ps) = players.get_mut(assist_id) {
                        ps.xa += ctx.xg;
                        ps.key_passes += 1;
                    }
                    team_stats.key_passes += 1;
                }
            }
            MatchEventKind::Save { .. } => {
                team_stats.saves += 1;
                if let Some(id) = p_id {
                    if let Some(ps) = players.get_mut(id) {
                        ps.saves += 1;
                    }
                }
            }
            MatchEventKind::Block => {
                team_stats.blocks += 1;
            }
            MatchEventKind::Goal {
                assist_player_id, ..
            } => {
                team_stats.goals += 1;
                if let Some(id) = p_id {
                    // Only flag matching recent shot & credit player goal when scorer belongs to scoring team (not own goal)
                    if let Some(ps) = players.get_mut(id) {
                        if ps.team == Some(ev.team) {
                            ps.goals += 1;
                            if let Some(last_shot) = shots_log
                                .iter_mut()
                                .rev()
                                .find(|s| s.team == ev.team && ev.minute.saturating_sub(s.minute) <= 1)
                            {
                                last_shot.is_goal = true;
                            }
                        }
                    }
                }
                if let Some(assist_id) = assist_player_id {
                    if let Some(ps) = players.get_mut(assist_id) {
                        if ps.team == Some(ev.team) {
                            ps.assists += 1;
                        }
                    }
                }
            }
            MatchEventKind::Foul { .. } => {
                team_stats.fouls += 1;
                if let Some(id) = p_id {
                    if let Some(ps) = players.get_mut(id) {
                        ps.fouls += 1;
                    }
                }
            }
            MatchEventKind::YellowCard => {
                team_stats.yellow_cards += 1;
                if let Some(id) = p_id {
                    if let Some(ps) = players.get_mut(id) {
                        ps.yellow_card = true;
                    }
                }
            }
            MatchEventKind::RedCard { .. } => {
                team_stats.red_cards += 1;
                if let Some(id) = p_id {
                    if let Some(ps) = players.get_mut(id) {
                        ps.red_card = true;
                    }
                }
            }
            MatchEventKind::Corner => {
                team_stats.corners += 1;
            }
            MatchEventKind::Offside => {
                team_stats.offsides += 1;
            }
            _ => {}
        }
    }

    // Possession percentages
    home.possession_ticks = telemetry.home_possession_ticks;
    away.possession_ticks = telemetry.away_possession_ticks;
    let total_poss = (home.possession_ticks + away.possession_ticks).max(1) as f32;
    home.possession_pct = (home.possession_ticks as f32 / total_poss) * 100.0;
    away.possession_pct = (away.possession_ticks as f32 / total_poss) * 100.0;

    // Pass accuracy & average pass length
    if home.passes_attempted > 0 {
        home.pass_accuracy_pct =
            (home.passes_completed as f32 / home.passes_attempted as f32) * 100.0;
        home.avg_pass_length = home_pass_len_sum / home.passes_attempted as f32;
    }
    if away.passes_attempted > 0 {
        away.pass_accuracy_pct =
            (away.passes_completed as f32 / away.passes_attempted as f32) * 100.0;
        away.avg_pass_length = away_pass_len_sum / away.passes_attempted as f32;
    }

    // PPDA (lower = more intense high press)
    home.ppda = if telemetry.home_high_def_actions > 0 {
        telemetry.home_opp_def_zone_passes as f32 / telemetry.home_high_def_actions as f32
    } else {
        telemetry.home_opp_def_zone_passes as f32
    };
    away.ppda = if telemetry.away_high_def_actions > 0 {
        telemetry.away_opp_def_zone_passes as f32 / telemetry.away_high_def_actions as f32
    } else {
        telemetry.away_opp_def_zone_passes as f32
    };

    if telemetry.home_def_line_samples > 0 {
        home.avg_defensive_line_x =
            (telemetry.home_def_line_x_sum / telemetry.home_def_line_samples as f64) as f32;
    }
    if telemetry.away_def_line_samples > 0 {
        away.avg_defensive_line_x =
            (telemetry.away_def_line_x_sum / telemetry.away_def_line_samples as f64) as f32;
    }

    // Territory / Field Tilt (% of final-third possession share)
    let total_ft = telemetry.home_final_third_ticks + telemetry.away_final_third_ticks;
    if total_ft > 0 {
        home.field_tilt_pct = (telemetry.home_final_third_ticks as f32 / total_ft as f32) * 100.0;
        away.field_tilt_pct = 100.0 - home.field_tilt_pct;
    } else {
        home.field_tilt_pct = 50.0;
        away.field_tilt_pct = 50.0;
    }

    // Compute event-driven player ratings (1.0 .. 10.0) & average attacking-frame positions
    for ps in players.values_mut() {
        ps.touches = ps.passes_attempted
            + ps.shots
            + ps.dribbles_attempted
            + ps.tackles_attempted
            + ps.interceptions
            + ps.clearances
            + ps.saves;
        if let Some(&(sx, sy, cnt)) = telemetry.player_pos_sums.get(&ps.player_id) {
            if cnt > 0 {
                ps.avg_x = (sx / cnt as f64) as f32;
                ps.avg_y = (sy / cnt as f64) as f32;
            }
        }
        let mut r = 6.2_f32;
        r += ps.goals as f32 * 1.15;
        r += ps.assists as f32 * 0.72;
        r += ps.key_passes as f32 * 0.14;
        r += ps.progressive_passes as f32 * 0.06;
        r += ps.shots_on_target as f32 * 0.12;
        r += ps.dribbles_won as f32 * 0.14;
        r += ps.tackles_won as f32 * 0.16;
        r += ps.interceptions as f32 * 0.18;
        r += ps.clearances as f32 * 0.06;
        r += ps.saves as f32 * 0.32;

        if ps.passes_attempted >= 10 {
            let acc = ps.passes_completed as f32 / ps.passes_attempted as f32;
            r += (acc - 0.76) * 1.2;
        }
        // Clean sheet / goals conceded adjustment for GK and defenders
        let team_conceded = match ps.team {
            Some(TeamSide::Home) => away.goals,
            Some(TeamSide::Away) => home.goals,
            None => 0,
        };
        if matches!(
            ps.position,
            Some(Position::GK)
                | Some(Position::CB)
                | Some(Position::LB)
                | Some(Position::RB)
                | Some(Position::LWB)
                | Some(Position::RWB)
        ) {
            if team_conceded == 0 && ps.minutes_played >= 60 {
                r += 0.45;
            } else {
                r -= (team_conceded as f32) * 0.22;
            }
        }
        r -= ps.fouls as f32 * 0.08;
        if ps.yellow_card {
            r -= 0.25;
        }
        if ps.red_card {
            r -= 1.5;
        }
        ps.rating = (r * 10.0).round().clamp(10.0, 100.0) / 10.0;
    }

    let pass_network: Vec<PassNetworkLink> = pass_pairs
        .into_iter()
        .filter(|(_, count)| *count >= 2)
        .map(|((team, from_id, to_id), count)| PassNetworkLink {
            team,
            from_id,
            to_id,
            count,
        })
        .collect();

    let home_heatmap = if telemetry.home_heatmap.len() == 96 {
        telemetry.home_heatmap.clone()
    } else {
        vec![0; 96]
    };
    let away_heatmap = if telemetry.away_heatmap.len() == 96 {
        telemetry.away_heatmap.clone()
    } else {
        vec![0; 96]
    };

    MatchStatsReport {
        home,
        away,
        players,
        shots_log,
        pass_network,
        home_heatmap,
        away_heatmap,
    }
}
