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

    // S2: Precompute transitive mini-league H2H totals across each group tied on points
    // AND every tie-breaker that precedes HeadToHead in `competition.tie_breakers`.
    let mut group_by_gd = false;
    let mut group_by_gf = false;
    for tb in &competition.tie_breakers {
        match tb {
            TieBreaker::HeadToHeadPoints | TieBreaker::HeadToHeadGoalDifference => break,
            TieBreaker::GoalDifference => group_by_gd = true,
            TieBreaker::GoalsFor => group_by_gf = true,
            TieBreaker::Alphabetical => {}
        }
    }

    let mut tie_groups: BTreeMap<(u32, i32, u32), Vec<String>> = BTreeMap::new();
    for r in &list {
        let key = (
            r.points,
            if group_by_gd { r.goal_difference } else { 0 },
            if group_by_gf { r.goals_for } else { 0 },
        );
        tie_groups.entry(key).or_default().push(r.club_id.clone());
    }
    let mut mini_h2h_pts: BTreeMap<String, u32> = BTreeMap::new();
    let mut mini_h2h_gd: BTreeMap<String, i32> = BTreeMap::new();
    for group in tie_groups.values() {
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

#[cfg(test)]
mod tests {
    use super::*;
    use ofm_core::{
        AiManagerProfile, BoardExpectation, ClubFinances, CoachingStaff, RecruitmentPhilosophy,
    };

    fn dummy_club(id: &str, name: &str) -> Club {
        Club {
            id: id.to_string(),
            name: name.to_string(),
            short_name: id.to_string(),
            country: "Valoria".to_string(),
            league_id: "l1".to_string(),
            primary_color: "#112233".to_string(),
            secondary_color: "#ffffff".to_string(),
            stadium_name: "Arena".to_string(),
            stadium_capacity: 20_000,
            supporter_base: 50_000,
            reputation: 6000,
            training_facilities: 12,
            youth_facilities: 12,
            finances: ClubFinances {
                balance: 5_000_000,
                wage_budget_weekly: 200_000,
                transfer_budget: 2_000_000,
                season_ticket_revenue: 3_000_000,
                broadcast_revenue: 10_000_000,
                commercial_revenue: 4_000_000,
                total_transfer_spent: 0,
                total_transfer_received: 0,
            },
            board_expectation: BoardExpectation::MidTable,
            staff: CoachingStaff {
                head_coach_rating: 12,
                attacking_coach: 12,
                defensive_coach: 12,
                fitness_coach: 12,
                goalkeeping_coach: 12,
                chief_scout: 12,
                head_of_youth: 12,
            },
            recruitment: RecruitmentPhilosophy {
                target_age_min: 19,
                target_age_max: 29,
                prefer_domestic: true,
                youth_focus: 0.5,
                buy_low_sell_high: false,
            },
            manager: AiManagerProfile {
                name: "Coach".to_string(),
                nationality: "Valoria".to_string(),
                age: 42,
                preferred_formation: "4-3-3".to_string(),
                secondary_formation: "4-2-3-1".to_string(),
                mentality_bias: 0,
                pressing_bias: 0,
                directness_bias: 0,
                risk_tolerance: 0.5,
                youth_preference: 0.5,
                adaptability: 0.5,
                tactical_knowledge: 12,
                man_management: 12,
                appointed_matchday: 0,
            },
        }
    }

    fn fx(id: &str, h: &str, a: &str, hg: u8, ag: u8) -> Fixture {
        Fixture {
            id: id.to_string(),
            competition_id: "l1".to_string(),
            matchday: 1,
            date: "2026-08-08".to_string(),
            home_club_id: h.to_string(),
            away_club_id: a.to_string(),
            status: FixtureStatus::Completed,
            home_goals: Some(hg),
            away_goals: Some(ag),
            home_xg: None,
            away_xg: None,
            attendance: None,
            is_knockout: false,
            round_label: None,
            went_to_extra_time: false,
            penalties_home: None,
            penalties_away: None,
        }
    }

    #[test]
    fn h2h_tiebreaker_groups_by_points_gd_and_gf_not_points_alone() {
        let comp = Competition {
            id: "l1".to_string(),
            name: "L1".to_string(),
            country: "Valoria".to_string(),
            tier: 1,
            promotion_spots: 0,
            continental_spots: 1,
            relegation_spots: 1,
            tie_breakers: vec![
                TieBreaker::GoalDifference,
                TieBreaker::GoalsFor,
                TieBreaker::HeadToHeadPoints,
                TieBreaker::Alphabetical,
            ],
            current_season: 2026,
        };
        let mut clubs = BTreeMap::new();
        for (id, name) in [("a", "Alpha"), ("b", "Beta"), ("c", "Gamma"), ("d", "Delta")] {
            clubs.insert(id.to_string(), dummy_club(id, name));
        }
        // Alpha, Beta, Gamma all end on 3 points.
        // Alpha beat Beta 1-0, Beta beat Gamma 2-0, Gamma beat Alpha 1-0?
        // Better: Gamma has GD +3 (beats Delta 4-1 -> 3 pts, GD +3, GF 4).
        // Alpha beats Beta 1-0 (Alpha: 3 pts, GD 0, GF 2), Beta beats Gamma 1-0 (Beta: 3 pts, GD 0, GF 2)
        // Wait: make Alpha and Beta tie on pts=3, GD=0, GF=1, while Gamma has pts=3, GD=+3, GF=4!
        // Alpha beats Beta 1-0, Beta beats Gamma 1-0, Gamma beats Alpha 1-0? No, give Gamma 4-0 vs Delta (loses 0-1 to Beta -> GD +3, pts 3)
        // Alpha beats Beta 1-0, loses 0-1 to Delta -> Alpha: 3 pts, GD 0, GF 1
        // Beta loses 0-1 to Alpha, beats Gamma 1-0 -> Beta: 3 pts, GD 0, GF 1
        // Gamma loses 0-1 to Beta, beats Delta 4-0 -> Gamma: 3 pts, GD +3, GF 4
        // If H2H wrongly included Gamma in the mini-league:
        //   Alpha vs {Beta,Gamma} = 3 pts, Beta vs {Alpha,Gamma} = 3 pts (tied!).
        // When H2H rightly groups ONLY {Alpha, Beta} (tied on pts=3, GD=0, GF=1):
        //   Alpha beat Beta 1-0 -> Alpha MUST finish ahead of Beta!
        let fixtures = vec![
            fx("f1", "a", "b", 1, 0),
            fx("f2", "d", "a", 1, 0),
            fx("f3", "b", "c", 1, 0),
            fx("f4", "c", "d", 4, 0),
        ];
        let table = compute_league_table(&comp, &clubs, &fixtures);
        assert_eq!(table[0].club_id, "c"); // 3 pts, GD +3
        assert_eq!(table[1].club_id, "a"); // 3 pts, GD 0, GF 1, beat Beta H2H
        assert_eq!(table[2].club_id, "b"); // 3 pts, GD 0, GF 1, lost to Alpha H2H
    }
}
