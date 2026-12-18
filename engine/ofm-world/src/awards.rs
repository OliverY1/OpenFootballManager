use crate::career::expected_position_ceiling;
use ofm_core::{Club, Competition, LeagueTableRow, Player, PositionCategory};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AwardWinner {
    pub award_name: String,
    pub recipient_id: String,
    pub recipient_name: String,
    pub club_name: String,
    pub position: String,
    pub metric_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BestXiPlayer {
    pub slot: String,
    pub player_id: String,
    pub player_name: String,
    pub club_name: String,
    pub position: String,
    pub appearances: u32,
    pub goals: u32,
    pub assists: u32,
    pub average_rating: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeasonAwards {
    pub season: u32,
    pub league_name: String,
    pub golden_boot: Option<AwardWinner>,
    pub playmaker: Option<AwardWinner>,
    pub player_of_the_season: Option<AwardWinner>,
    pub young_player: Option<AwardWinner>,
    pub golden_glove: Option<AwardWinner>,
    pub manager_of_the_season: Option<AwardWinner>,
    pub team_of_the_season: Vec<BestXiPlayer>,
}

/// Computes evidence-based awards (either live mid-season races or final end-of-season awards)
/// strictly from real simulated player season stats and league table performance.
pub fn compute_season_awards(
    season: u32,
    comp: &Competition,
    clubs: &BTreeMap<String, Club>,
    players: &BTreeMap<String, Player>,
    table: &[LeagueTableRow],
    user_club_id: &str,
    user_manager_name: &str,
) -> SeasonAwards {
    let comp_club_ids: std::collections::BTreeSet<&str> = clubs
        .values()
        .filter(|c| c.league_id == comp.id)
        .map(|c| c.id.as_str())
        .collect();

    let max_played = table.iter().map(|r| r.played).max().unwrap_or(0);
    let min_apps = ((max_played as f32 * 0.35).ceil() as u32).max(1);

    let comp_players: Vec<&Player> = players
        .values()
        .filter(|p| {
            p.club_id
                .as_deref()
                .map(|cid| comp_club_ids.contains(cid))
                .unwrap_or(false)
                && p.season_stats.appearances > 0
        })
        .collect();

    let club_name_of = |p: &Player| -> String {
        p.club_id
            .as_deref()
            .and_then(|cid| clubs.get(cid))
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "Free Agent".to_string())
    };

    // S17: League awards use league-only tallies (falling back cleanly for pre-v1.1 saves)
    let lg_goals = |p: &Player| -> u32 {
        if p.season_stats.league_appearances > 0 {
            p.season_stats.league_goals
        } else {
            p.season_stats.goals
        }
    };
    let lg_assists = |p: &Player| -> u32 {
        if p.season_stats.league_appearances > 0 {
            p.season_stats.league_assists
        } else {
            p.season_stats.assists
        }
    };
    let lg_apps = |p: &Player| -> u32 {
        if p.season_stats.league_appearances > 0 {
            p.season_stats.league_appearances
        } else {
            p.season_stats.appearances
        }
    };

    // 1. Golden Boot (most league goals; tie-break league assists, average rating)
    let golden_boot = comp_players
        .iter()
        .copied()
        .max_by(|a, b| {
            lg_goals(a)
                .cmp(&lg_goals(b))
                .then_with(|| lg_assists(a).cmp(&lg_assists(b)))
                .then_with(|| {
                    a.season_stats
                        .average_rating()
                        .total_cmp(&b.season_stats.average_rating())
                })
                .then_with(|| b.name.cmp(&a.name))
        })
        .map(|p| AwardWinner {
            award_name: "Golden Boot".to_string(),
            recipient_id: p.id.clone(),
            recipient_name: p.name.clone(),
            club_name: club_name_of(p),
            position: p.position.short_label().to_string(),
            metric_label: format!(
                "{} league goal{} ({} app{}, {:.2} xG)",
                lg_goals(p),
                if lg_goals(p) == 1 { "" } else { "s" },
                lg_apps(p),
                if lg_apps(p) == 1 { "" } else { "s" },
                p.season_stats.xg
            ),
        });

    // 2. Playmaker Award (most league assists; tie-break key passes, league goals)
    let playmaker = comp_players
        .iter()
        .copied()
        .max_by(|a, b| {
            lg_assists(a)
                .cmp(&lg_assists(b))
                .then_with(|| a.season_stats.key_passes.cmp(&b.season_stats.key_passes))
                .then_with(|| lg_goals(a).cmp(&lg_goals(b)))
                .then_with(|| b.name.cmp(&a.name))
        })
        .map(|p| AwardWinner {
            award_name: "Playmaker Award".to_string(),
            recipient_id: p.id.clone(),
            recipient_name: p.name.clone(),
            club_name: club_name_of(p),
            position: p.position.short_label().to_string(),
            metric_label: format!(
                "{} league assist{} ({} key pass{}, {:.2} xA)",
                lg_assists(p),
                if lg_assists(p) == 1 { "" } else { "s" },
                p.season_stats.key_passes,
                if p.season_stats.key_passes == 1 { "" } else { "es" },
                p.season_stats.xa
            ),
        });

    // Helper score for Player of the Season / Best XI
    let impact_score = |p: &Player| -> f32 {
        let avg = p.season_stats.average_rating();
        let g_contrib = (p.season_stats.goals as f32 * 0.045) + (p.season_stats.assists as f32 * 0.032);
        let def_contrib = ((p.season_stats.tackles_won + p.season_stats.interceptions) as f32) * 0.004;
        let gk_contrib = p.season_stats.saves as f32 * 0.008;
        avg + (g_contrib + def_contrib + gk_contrib).min(0.85)
    };

    let qualified: Vec<&Player> = comp_players
        .iter()
        .copied()
        .filter(|p| p.season_stats.appearances >= min_apps)
        .collect();
    let pool = if qualified.is_empty() {
        &comp_players
    } else {
        &qualified
    };

    // 3. Player of the Season
    let player_of_the_season = pool
        .iter()
        .copied()
        .max_by(|a, b| {
            impact_score(a)
                .total_cmp(&impact_score(b))
                .then_with(|| b.name.cmp(&a.name))
        })
        .map(|p| AwardWinner {
            award_name: "Player of the Season".to_string(),
            recipient_id: p.id.clone(),
            recipient_name: p.name.clone(),
            club_name: club_name_of(p),
            position: p.position.short_label().to_string(),
            metric_label: format!(
                "{:.2} avg rating ({}G / {}A in {} apps)",
                p.season_stats.average_rating(),
                p.season_stats.goals,
                p.season_stats.assists,
                p.season_stats.appearances
            ),
        });

    // 4. Young Player of the Season (age <= 22)
    let young_player = pool
        .iter()
        .copied()
        .filter(|p| p.age_in_year(season) <= 22)
        .max_by(|a, b| {
            impact_score(a)
                .total_cmp(&impact_score(b))
                .then_with(|| b.name.cmp(&a.name))
        })
        .map(|p| AwardWinner {
            award_name: "Young Player of the Season".to_string(),
            recipient_id: p.id.clone(),
            recipient_name: p.name.clone(),
            club_name: club_name_of(p),
            position: p.position.short_label().to_string(),
            metric_label: format!(
                "Age {} — {:.2} avg rating ({}G / {}A)",
                p.age_in_year(season),
                p.season_stats.average_rating(),
                p.season_stats.goals,
                p.season_stats.assists
            ),
        });

    // 5. Golden Glove (top GK by average rating + saves + club defensive record)
    let table_ga: BTreeMap<&str, (u32, u32)> = table
        .iter()
        .map(|r| (r.club_id.as_str(), (r.goals_against, r.played.max(1))))
        .collect();
    let golden_glove = pool
        .iter()
        .copied()
        .filter(|p| p.position.category() == PositionCategory::Goalkeeper)
        .max_by(|a, b| {
            let gk_score = |p: &Player| -> f32 {
                let (ga, pl) = p
                    .club_id
                    .as_deref()
                    .and_then(|cid| table_ga.get(cid))
                    .copied()
                    .unwrap_or((30, 20));
                let ga_per_game = ga as f32 / pl as f32;
                p.season_stats.average_rating() + (p.season_stats.saves as f32 * 0.012) - (ga_per_game * 0.35)
            };
            gk_score(a)
                .total_cmp(&gk_score(b))
                .then_with(|| b.name.cmp(&a.name))
        })
        .map(|p| AwardWinner {
            award_name: "Golden Glove".to_string(),
            recipient_id: p.id.clone(),
            recipient_name: p.name.clone(),
            club_name: club_name_of(p),
            position: "GK".to_string(),
            metric_label: format!(
                "{} saves, {:.2} avg rating ({} apps)",
                p.season_stats.saves,
                p.season_stats.average_rating(),
                p.season_stats.appearances
            ),
        });

    // 6. Manager of the Season (only populated once at least 1 matchday has been played)
    let manager_of_the_season = if max_played == 0 {
        None
    } else {
        table
            .iter()
            .filter_map(|row| {
                let club = clubs.get(&row.club_id)?;
                let expected = expected_position_ceiling(club.board_expectation, table.len()) as f32;
                let overperf = expected - row.position as f32;
                let ppg = if row.played == 0 {
                    0.0
                } else {
                    row.points as f32 / row.played as f32
                };
                let title_bonus = if row.position == 1 { 4.2 } else { 0.0 };
                let score = ppg * 10.0 + overperf * 1.15 + title_bonus;
                let mgr_name = if club.id == user_club_id {
                    user_manager_name.to_string()
                } else {
                    club.manager.name.clone()
                };
                Some((score, row, club, mgr_name))
            })
            .max_by(|a, b| a.0.total_cmp(&b.0).then_with(|| b.1.position.cmp(&a.1.position)))
            .map(|(_, row, club, mgr_name)| AwardWinner {
                award_name: "Manager of the Season".to_string(),
                recipient_id: club.id.clone(),
                recipient_name: mgr_name,
                club_name: club.name.clone(),
                position: "MGR".to_string(),
                metric_label: format!(
                    "#{} place — {} pts ({}W-{}D-{}L, GD {:+})",
                    row.position, row.points, row.won, row.drawn, row.lost, row.goal_difference
                ),
            })
    };

    // 7. Team of the Season (4-3-3 Best XI strictly from real simulated stats)
    let pick_top = |cat: PositionCategory, count: usize, slot_labels: &[&str]| -> Vec<BestXiPlayer> {
        let mut cands: Vec<&Player> = pool
            .iter()
            .copied()
            .filter(|p| p.position.category() == cat)
            .collect();
        cands.sort_by(|a, b| {
            impact_score(b)
                .total_cmp(&impact_score(a))
                .then_with(|| a.name.cmp(&b.name))
        });
        cands
            .into_iter()
            .take(count)
            .enumerate()
            .map(|(idx, p)| BestXiPlayer {
                slot: slot_labels
                    .get(idx)
                    .copied()
                    .unwrap_or(p.position.short_label())
                    .to_string(),
                player_id: p.id.clone(),
                player_name: p.name.clone(),
                club_name: club_name_of(p),
                position: p.position.short_label().to_string(),
                appearances: p.season_stats.appearances,
                goals: p.season_stats.goals,
                assists: p.season_stats.assists,
                average_rating: p.season_stats.average_rating(),
            })
            .collect()
    };

    let mut best_xi = Vec::with_capacity(11);
    best_xi.extend(pick_top(PositionCategory::Goalkeeper, 1, &["GK"]));
    best_xi.extend(pick_top(
        PositionCategory::Defender,
        4,
        &["DEF", "DEF", "DEF", "DEF"],
    ));
    best_xi.extend(pick_top(
        PositionCategory::Midfielder,
        3,
        &["MID", "MID", "MID"],
    ));
    best_xi.extend(pick_top(
        PositionCategory::Forward,
        3,
        &["FWD", "FWD", "FWD"],
    ));

    SeasonAwards {
        season,
        league_name: comp.name.clone(),
        golden_boot,
        playmaker,
        player_of_the_season,
        young_player,
        golden_glove,
        manager_of_the_season,
        team_of_the_season: best_xi,
    }
}
