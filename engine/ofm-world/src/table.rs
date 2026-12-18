use ofm_core::{
    Club, Competition, Fixture, FixtureStatus, LeagueTableRow, TableZone, TieBreaker,
};
use std::cmp::Ordering;
use std::collections::BTreeMap;

/// Computes the official league table from completed fixtures using the competition's
/// configured tie-breaker rules (Points -> GD -> GF -> Head-to-Head -> Alphabetical).
pub fn compute_league_table(
    competition: &Competition,
    clubs: &BTreeMap<String, Club>,
    fixtures: &[Fixture],
) -> Vec<LeagueTableRow> {
    let has_matching_league = clubs.values().any(|c| c.league_id == competition.id);
    let mut rows: BTreeMap<String, LeagueTableRow> = BTreeMap::new();
    for (id, club) in clubs {
        if has_matching_league && club.league_id != competition.id {
            continue;
        }
        rows.insert(
            id.clone(),
            LeagueTableRow {
                position: 0,
                club_id: id.clone(),
                club_name: club.name.clone(),
                short_name: club.short_name.clone(),
                played: 0,
                won: 0,
                drawn: 0,
                lost: 0,
                goals_for: 0,
                goals_against: 0,
                goal_difference: 0,
                points: 0,
                recent_form: Vec::new(),
                zone: TableZone::Safe,
            },
        );
    }

    // Track head-to-head points between pairs (club_a, club_b) -> pts earned by club_a
    let mut h2h_points: BTreeMap<(String, String), u32> = BTreeMap::new();
    let mut h2h_gd: BTreeMap<(String, String), i32> = BTreeMap::new();

    for fx in fixtures {
        if fx.status != FixtureStatus::Completed
            || fx.is_knockout
            || fx.competition_id != competition.id
        {
            continue;
        }
        let (Some(hg), Some(ag)) = (fx.home_goals, fx.away_goals) else {
            continue;
        };
        let hg_u = hg as u32;
        let ag_u = ag as u32;

        if let Some(h) = rows.get_mut(&fx.home_club_id) {
            h.played += 1;
            h.goals_for += hg_u;
            h.goals_against += ag_u;
            if hg > ag {
                h.won += 1;
                h.points += 3;
                h.recent_form.push('W');
            } else if hg == ag {
                h.drawn += 1;
                h.points += 1;
                h.recent_form.push('D');
            } else {
                h.lost += 1;
                h.recent_form.push('L');
            }
            if h.recent_form.len() > 5 {
                h.recent_form.remove(0);
            }
        }
        if let Some(a) = rows.get_mut(&fx.away_club_id) {
            a.played += 1;
            a.goals_for += ag_u;
            a.goals_against += hg_u;
            if ag > hg {
                a.won += 1;
                a.points += 3;
                a.recent_form.push('W');
            } else if ag == hg {
                a.drawn += 1;
                a.points += 1;
                a.recent_form.push('D');
            } else {
                a.lost += 1;
                a.recent_form.push('L');
            }
            if a.recent_form.len() > 5 {
                a.recent_form.remove(0);
            }
        }

        let (hp, ap) = if hg > ag {
            (3, 0)
        } else if hg == ag {
            (1, 1)
        } else {
            (0, 3)
        };
        *h2h_points
            .entry((fx.home_club_id.clone(), fx.away_club_id.clone()))
            .or_insert(0) += hp;
        *h2h_points
            .entry((fx.away_club_id.clone(), fx.home_club_id.clone()))
            .or_insert(0) += ap;
        *h2h_gd
            .entry((fx.home_club_id.clone(), fx.away_club_id.clone()))
            .or_insert(0) += hg as i32 - ag as i32;
        *h2h_gd
            .entry((fx.away_club_id.clone(), fx.home_club_id.clone()))
            .or_insert(0) += ag as i32 - hg as i32;
    }

    let mut list: Vec<LeagueTableRow> = rows
        .into_values()
        .map(|mut r| {
            r.goal_difference = r.goals_for as i32 - r.goals_against as i32;
            r
        })
        .collect();

    // Precompute transitive mini-league H2H totals across each tied-points group
    // (avoids non-transitive pairwise H2H cycles in 3-way ties).
    let mut pts_groups: BTreeMap<u32, Vec<String>> = BTreeMap::new();
    for r in &list {
        pts_groups.entry(r.points).or_default().push(r.club_id.clone());
    }
    let mut mini_h2h_pts: BTreeMap<String, u32> = BTreeMap::new();
    let mut mini_h2h_gd: BTreeMap<String, i32> = BTreeMap::new();
    for group in pts_groups.values() {
        if group.len() < 2 {
            continue;
        }
        for a in group {
            let mut p_sum = 0_u32;
            let mut gd_sum = 0_i32;
            for b in group {
                if a == b {
                    continue;
                }
                p_sum += *h2h_points.get(&(a.clone(), b.clone())).unwrap_or(&0);
                gd_sum += *h2h_gd.get(&(a.clone(), b.clone())).unwrap_or(&0);
            }
            mini_h2h_pts.insert(a.clone(), p_sum);
            mini_h2h_gd.insert(a.clone(), gd_sum);
        }
    }

    list.sort_by(|a, b| {
        let mut ord = b.points.cmp(&a.points);
        if ord != Ordering::Equal {
            return ord;
        }
        for tb in &competition.tie_breakers {
            ord = match tb {
                TieBreaker::GoalDifference => b.goal_difference.cmp(&a.goal_difference),
                TieBreaker::GoalsFor => b.goals_for.cmp(&a.goals_for),
                TieBreaker::HeadToHeadPoints => {
                    let pa = *mini_h2h_pts.get(&a.club_id).unwrap_or(&0);
                    let pb = *mini_h2h_pts.get(&b.club_id).unwrap_or(&0);
                    pb.cmp(&pa)
                }
                TieBreaker::HeadToHeadGoalDifference => {
                    let ga = *mini_h2h_gd.get(&a.club_id).unwrap_or(&0);
                    let gb = *mini_h2h_gd.get(&b.club_id).unwrap_or(&0);
                    gb.cmp(&ga)
                }
                TieBreaker::Alphabetical => a.club_name.cmp(&b.club_name),
            };
            if ord != Ordering::Equal {
                return ord;
            }
        }
        a.club_name.cmp(&b.club_name)
    });

    let total = list.len();
    for (idx, row) in list.iter_mut().enumerate() {
        let pos = (idx + 1) as u32;
        row.position = pos;
        row.zone = if pos == 1 {
            TableZone::Champion
        } else if competition.promotion_spots > 0 && pos <= competition.promotion_spots as u32 {
            TableZone::Promotion
        } else if competition.continental_spots > 0 && pos <= competition.continental_spots as u32 {
            TableZone::Continental
        } else if competition.relegation_spots > 0
            && total > competition.relegation_spots as usize
            && idx >= total - competition.relegation_spots as usize
        {
            TableZone::Relegation
        } else {
            TableZone::Safe
        };
    }

    list
}
