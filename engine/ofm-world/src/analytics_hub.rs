use crate::world_state::CompletedMatchRecord;
use ofm_core::{Club, Competition};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClubAnalyticsRow {
    pub club_id: String,
    pub club_name: String,
    pub short_name: String,
    pub primary_color: String,
    pub is_user: bool,
    pub matches_played: u32,
    pub xg_for_per_match: f32,
    pub xg_against_per_match: f32,
    pub goals_for_per_match: f32,
    pub goals_against_per_match: f32,
    pub possession_pct: f32,
    pub ppda: f32,
    pub pass_accuracy_pct: f32,
    pub field_tilt_pct: f32,
    pub avg_def_line_x: f32,
    pub shots_per_match: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletedMatchSummary {
    pub fixture_id: String,
    pub matchday: u32,
    pub date: String,
    pub home_club_id: String,
    pub away_club_id: String,
    pub home_name: String,
    pub away_name: String,
    pub home_goals: u8,
    pub away_goals: u8,
    pub home_xg: f32,
    pub away_xg: f32,
    pub home_possession_pct: f32,
    pub away_possession_pct: f32,
    pub is_user_home: bool,
    #[serde(default)]
    pub is_knockout: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataHubReport {
    pub competition_id: String,
    pub competition_name: String,
    pub club_analytics: Vec<ClubAnalyticsRow>,
    pub user_matches: Vec<CompletedMatchSummary>,
    pub latest_match: Option<CompletedMatchRecord>,
    pub latest_home_name: String,
    pub latest_away_name: String,
    pub latest_home_color: String,
    pub latest_away_color: String,
}

#[derive(Default)]
struct ClubAcc {
    matches: u32,
    xg_for: f32,
    xg_against: f32,
    gf: u32,
    ga: u32,
    poss_sum: f32,
    ppda_sum: f32,
    pass_acc_sum: f32,
    tilt_sum: f32,
    def_line_sum: f32,
    shots_sum: u32,
}

/// Computes 100% event-derived league analytics scatter datasets and match archives
/// strictly from real completed match records.
pub fn build_data_hub_report(
    comp: &Competition,
    clubs: &BTreeMap<String, Club>,
    completed_matches: &BTreeMap<String, CompletedMatchRecord>,
    user_club_id: &str,
) -> DataHubReport {
    let comp_clubs: BTreeMap<&str, &Club> = clubs
        .values()
        .filter(|c| c.league_id == comp.id)
        .map(|c| (c.id.as_str(), c))
        .collect();

    let mut accs: BTreeMap<&str, ClubAcc> = comp_clubs
        .keys()
        .map(|&cid| (cid, ClubAcc::default()))
        .collect();

    for rec in completed_matches.values() {
        // Strictly aggregate league matches for this competition (exclude FA Cup knockout ties)
        if rec.is_knockout
            || (!rec.competition_id.is_empty() && rec.competition_id != comp.id)
            || !comp_clubs.contains_key(rec.home_club_id.as_str())
            || !comp_clubs.contains_key(rec.away_club_id.as_str())
        {
            continue;
        }
        if let Some(ha) = accs.get_mut(rec.home_club_id.as_str()) {
            ha.matches += 1;
            ha.xg_for += rec.stats.home.xg;
            ha.xg_against += rec.stats.away.xg;
            ha.gf += rec.home_goals as u32;
            ha.ga += rec.away_goals as u32;
            ha.poss_sum += rec.stats.home.possession_pct;
            ha.ppda_sum += rec.stats.home.ppda.clamp(3.0, 28.0);
            ha.pass_acc_sum += rec.stats.home.pass_accuracy_pct;
            ha.tilt_sum += if rec.stats.home.field_tilt_pct > 0.0 {
                rec.stats.home.field_tilt_pct
            } else {
                rec.stats.home.possession_pct
            };
            ha.def_line_sum += rec.stats.home.avg_defensive_line_x;
            ha.shots_sum += rec.stats.home.shots;
        }
        if let Some(aa) = accs.get_mut(rec.away_club_id.as_str()) {
            aa.matches += 1;
            aa.xg_for += rec.stats.away.xg;
            aa.xg_against += rec.stats.home.xg;
            aa.gf += rec.away_goals as u32;
            aa.ga += rec.home_goals as u32;
            aa.poss_sum += rec.stats.away.possession_pct;
            aa.ppda_sum += rec.stats.away.ppda.clamp(3.0, 28.0);
            aa.pass_acc_sum += rec.stats.away.pass_accuracy_pct;
            aa.tilt_sum += if rec.stats.away.field_tilt_pct > 0.0 {
                rec.stats.away.field_tilt_pct
            } else {
                rec.stats.away.possession_pct
            };
            aa.def_line_sum += rec.stats.away.avg_defensive_line_x;
            aa.shots_sum += rec.stats.away.shots;
        }
    }

    let mut club_analytics: Vec<ClubAnalyticsRow> = comp_clubs
        .values()
        .map(|club| {
            let a = accs.get(club.id.as_str()).unwrap();
            let n = a.matches.max(1) as f32;
            ClubAnalyticsRow {
                club_id: club.id.clone(),
                club_name: club.name.clone(),
                short_name: club.short_name.clone(),
                primary_color: club.primary_color.clone(),
                is_user: club.id == user_club_id,
                matches_played: a.matches,
                xg_for_per_match: if a.matches > 0 { a.xg_for / n } else { 0.0 },
                xg_against_per_match: if a.matches > 0 { a.xg_against / n } else { 0.0 },
                goals_for_per_match: if a.matches > 0 { a.gf as f32 / n } else { 0.0 },
                goals_against_per_match: if a.matches > 0 { a.ga as f32 / n } else { 0.0 },
                possession_pct: if a.matches > 0 { a.poss_sum / n } else { 50.0 },
                ppda: if a.matches > 0 { a.ppda_sum / n } else { 11.0 },
                pass_accuracy_pct: if a.matches > 0 { a.pass_acc_sum / n } else { 75.0 },
                field_tilt_pct: if a.matches > 0 { a.tilt_sum / n } else { 50.0 },
                avg_def_line_x: if a.matches > 0 { a.def_line_sum / n } else { 34.0 },
                shots_per_match: if a.matches > 0 { a.shots_sum as f32 / n } else { 0.0 },
            }
        })
        .collect();
    club_analytics.sort_by(|a, b| {
        (b.xg_for_per_match - b.xg_against_per_match)
            .total_cmp(&(a.xg_for_per_match - a.xg_against_per_match))
            .then_with(|| a.club_name.cmp(&b.club_name))
    });

    // User's completed matches sorted newest first
    let mut user_records: Vec<&CompletedMatchRecord> = completed_matches
        .values()
        .filter(|r| r.home_club_id == user_club_id || r.away_club_id == user_club_id)
        .collect();
    user_records.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| b.matchday.cmp(&a.matchday)));

    let club_name = |cid: &str| {
        clubs
            .get(cid)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| cid.to_string())
    };
    let club_color = |cid: &str| {
        clubs
            .get(cid)
            .map(|c| c.primary_color.clone())
            .unwrap_or_else(|| "#3b82f6".to_string())
    };

    let user_matches: Vec<CompletedMatchSummary> = user_records
        .iter()
        .map(|r| CompletedMatchSummary {
            fixture_id: r.fixture_id.clone(),
            matchday: r.matchday,
            date: r.date.clone(),
            home_club_id: r.home_club_id.clone(),
            away_club_id: r.away_club_id.clone(),
            home_name: club_name(&r.home_club_id),
            away_name: club_name(&r.away_club_id),
            home_goals: r.home_goals,
            away_goals: r.away_goals,
            home_xg: r.stats.home.xg,
            away_xg: r.stats.away.xg,
            home_possession_pct: r.stats.home.possession_pct,
            away_possession_pct: r.stats.away.possession_pct,
            is_user_home: r.home_club_id == user_club_id,
            is_knockout: r.is_knockout,
        })
        .collect();

    let latest = user_records.first().copied().cloned();
    let (latest_home_name, latest_away_name, latest_home_color, latest_away_color) =
        if let Some(ref l) = latest {
            (
                club_name(&l.home_club_id),
                club_name(&l.away_club_id),
                club_color(&l.home_club_id),
                club_color(&l.away_club_id),
            )
        } else {
            (
                String::new(),
                String::new(),
                "#24ad73".to_string(),
                "#d8a63e".to_string(),
            )
        };

    DataHubReport {
        competition_id: comp.id.clone(),
        competition_name: comp.name.clone(),
        club_analytics,
        user_matches,
        latest_match: latest,
        latest_home_name,
        latest_away_name,
        latest_home_color,
        latest_away_color,
    }
}
