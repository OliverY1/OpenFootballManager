use ofm_core::{Club, LeagueTableRow, Player};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HierarchyTier {
    TeamLeader,
    HighlyInfluential,
    Regular,
    Fringe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TeamMeetingTone {
    Praise,
    Rally,
    DemandStandards,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerDynamicsRow {
    pub player_id: String,
    pub player_name: String,
    pub position: String,
    pub age: u32,
    pub hierarchy: HierarchyTier,
    pub morale_pct: u32,
    pub minutes_played: u32,
    pub status_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClubDynamicsReport {
    pub dressing_room_atmosphere_pct: u32,
    pub manager_support_pct: u32,
    pub cohesion_pct: u32,
    pub team_leaders: Vec<String>,
    pub unhappy_count: usize,
    pub meeting_available: bool,
    pub next_meeting_matchday: u32,
    pub summary: String,
    pub players: Vec<PlayerDynamicsRow>,
}

/// Evaluates dressing room atmosphere, squad hierarchy, playing-time happiness, and
/// managerial support strictly from actual squad stats, morale, age, and league standing.
pub fn compute_club_dynamics(
    club: &Club,
    squad: &[Player],
    league_row: Option<&LeagueTableRow>,
    league_size: usize,
    current_matchday: u32,
    current_year: u32,
    last_meeting_matchday: u32,
) -> ClubDynamicsReport {
    let avg_ca: f32 = if squad.is_empty() {
        110.0
    } else {
        squad.iter().map(|p| p.current_ability() as f32).sum::<f32>() / squad.len() as f32
    };
    let matches_played = league_row.map(|r| r.played).unwrap_or(0);
    let max_possible_mins = (matches_played * 90).max(90);

    // Score influence for hierarchy (veteran leaders + high CA + professionalism/determination)
    let mut scored: Vec<(&Player, f32)> = squad
        .iter()
        .map(|p| {
            let age = p.age_in_year(current_year) as f32;
            let leadership = p.personality.professionalism as f32 * 0.45
                + p.personality.determination as f32 * 0.35
                + (age - 18.0).clamp(0.0, 14.0) * 0.7
                + (p.current_ability() as f32 / 12.0)
                + (p.season_stats.starts as f32 * 0.35);
            (p, leadership)
        })
        .collect();
    scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    let mut rows = Vec::with_capacity(squad.len());
    let mut team_leaders = Vec::new();
    let mut weighted_morale_sum = 0.0_f32;
    let mut weight_total = 0.0_f32;
    let mut unhappy_count = 0_usize;

    for (idx, (p, _)) in scored.iter().enumerate() {
        let hierarchy = if idx < 3 {
            team_leaders.push(p.name.clone());
            HierarchyTier::TeamLeader
        } else if idx < 8 {
            HierarchyTier::HighlyInfluential
        } else if idx < 18 {
            HierarchyTier::Regular
        } else {
            HierarchyTier::Fringe
        };

        let weight = match hierarchy {
            HierarchyTier::TeamLeader => 2.2,
            HierarchyTier::HighlyInfluential => 1.4,
            HierarchyTier::Regular => 1.0,
            HierarchyTier::Fringe => 0.6,
        };
        weighted_morale_sum += p.morale * weight;
        weight_total += weight;

        let mins = p.season_stats.minutes_played;
        let min_share = mins as f32 / max_possible_mins as f32;
        let ca = p.current_ability() as f32;

        let status_note = if p.injury_days_remaining > 0 {
            format!("Injured ({}d remaining)", p.injury_days_remaining)
        } else if p.suspended_matches > 0 {
            format!(
                "Suspended ({} match{})",
                p.suspended_matches,
                if p.suspended_matches == 1 { "" } else { "es" }
            )
        } else if matches_played >= 4 && ca >= avg_ca + 2.0 && min_share < 0.28 {
            unhappy_count += 1;
            "Concerned about lack of first-team minutes".to_string()
        } else if p.morale < 0.48 {
            unhappy_count += 1;
            "Low confidence after recent performances".to_string()
        } else if p.season_stats.average_rating() >= 7.15 && p.season_stats.appearances >= 2 {
            "Thriving in current tactical system".to_string()
        } else if p.morale >= 0.78 {
            "Delighted with club atmosphere".to_string()
        } else {
            "Content with squad role".to_string()
        };

        rows.push(PlayerDynamicsRow {
            player_id: p.id.clone(),
            player_name: p.name.clone(),
            position: p.position.short_label().to_string(),
            age: p.age_in_year(current_year),
            hierarchy,
            morale_pct: (p.morale * 100.0).round() as u32,
            minutes_played: mins,
            status_note,
        });
    }

    let atmosphere = if weight_total > 0.0 {
        ((weighted_morale_sum / weight_total) * 100.0).round().clamp(15.0, 99.0) as u32
    } else {
        70
    };

    // Manager support from league position relative to scaled BoardExpectation + recent form
    let expected_pos: i32 = crate::career::expected_position_ceiling(club.board_expectation, league_size) as i32;
    let actual_pos = league_row.map(|r| r.position as i32).unwrap_or(expected_pos);
    let pos_delta = expected_pos - actual_pos; // positive = outperforming expectations
    let form_bonus: i32 = league_row
        .map(|r| {
            r.recent_form
                .iter()
                .map(|c| match c {
                    'W' => 3,
                    'D' => 0,
                    _ => -3,
                })
                .sum()
        })
        .unwrap_or(0);

    let support = (68 + pos_delta * 3 + form_bonus + ((atmosphere as i32 - 70) / 3))
        .clamp(20, 98) as u32;

    // Tactical cohesion climbs with matches played together and high professionalism
    let avg_prof = if squad.is_empty() {
        12.0
    } else {
        squad.iter().map(|p| p.personality.professionalism as f32).sum::<f32>() / squad.len() as f32
    };
    let cohesion = (52.0 + (matches_played.min(20) as f32) * 1.4 + (avg_prof - 10.0) * 1.6)
        .round()
        .clamp(35.0, 96.0) as u32;

    let next_meeting_md = if last_meeting_matchday == 0 {
        1
    } else {
        last_meeting_matchday + 4
    };
    let meeting_available = current_matchday >= next_meeting_md;

    let summary = if atmosphere >= 76 && support >= 75 {
        "Unified dressing room strongly backing the manager's tactical vision.".to_string()
    } else if unhappy_count >= 3 || atmosphere < 58 {
        "Dressing room tension detected — consider rotating fringe starters or holding a team meeting.".to_string()
    } else {
        "Stable squad harmony with solid professionalism across the first team.".to_string()
    };

    ClubDynamicsReport {
        dressing_room_atmosphere_pct: atmosphere,
        manager_support_pct: support,
        cohesion_pct: cohesion,
        team_leaders,
        unhappy_count,
        meeting_available,
        next_meeting_matchday: next_meeting_md,
        summary,
        players: rows,
    }
}
