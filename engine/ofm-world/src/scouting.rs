use ofm_core::{Player, ScoutEstimate};
use serde::{Deserialize, Serialize};

pub const MAX_ACTIVE_SCOUT_ASSIGNMENTS: usize = 5;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoutingAssignment {
    pub id: String,
    pub player_id: String,
    pub player_name: String,
    pub player_position: String,
    pub club_name: String,
    pub started_date: String,
    /// Progress from 0.0 to 1.0 (1.0 = full scouting report compiled).
    pub progress: f32,
    pub weeks_completed: u32,
    pub completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoutReportSummary {
    pub player_id: String,
    pub knowledge_pct: u32,
    pub grade: String,
    pub estimate: ScoutEstimate,
    pub strengths: Vec<String>,
    pub weaknesses: Vec<String>,
}

/// Computes effective scouting knowledge for an external player, combining baseline
/// club scouting network reach with active assignment knowledge.
pub fn effective_scout_skill(chief_scout: u8, knowledge: f32) -> u8 {
    let base = (chief_scout as f32 * (0.35 + 0.65 * knowledge.clamp(0.0, 1.0)))
        .round()
        .clamp(3.0, 20.0);
    base as u8
}

/// Builds a grounded, evidence-based scout report directly from a player's actual attributes
/// (never invented facts), scaled by the club's current knowledge of that player.
pub fn build_scout_report(
    player: &Player,
    chief_scout: u8,
    knowledge: f32,
    user_club_reputation: u32,
) -> ScoutReportSummary {
    let k = knowledge.clamp(0.15, 1.0);
    let eff_skill = effective_scout_skill(chief_scout, k);
    let estimate = player.scout_estimate(eff_skill);

    let est_mid = (estimate.ability_low as f32 + estimate.ability_high as f32) * 0.5;
    let club_baseline = 86.0 + (user_club_reputation as f32 / 10_000.0) * 60.0;
    let delta = est_mid - club_baseline;

    let grade = if delta >= 14.0 {
        "A+"
    } else if delta >= 6.0 {
        "A"
    } else if delta >= -4.0 {
        "B"
    } else if delta >= -14.0 {
        "C"
    } else {
        "D"
    }
    .to_string();

    let mut pairs: Vec<(&str, u8)> = vec![
        ("Finishing", player.technical.finishing),
        ("Passing", player.technical.passing),
        ("First Touch", player.technical.first_touch),
        ("Dribbling", player.technical.dribbling),
        ("Tackling", player.technical.tackling),
        ("Pace", player.physical.pace),
        ("Stamina", player.physical.stamina),
        ("Strength", player.physical.strength),
        ("Decisions", player.mental.decisions),
        ("Vision", player.mental.vision),
        ("Composure", player.mental.composure),
        ("Positioning", player.mental.positioning),
    ];
    if player.position == ofm_core::Position::GK {
        pairs = vec![
            ("GK Reflexes", player.technical.gk_reflexes),
            ("GK Handling", player.technical.gk_handling),
            ("GK Positioning", player.technical.gk_positioning),
            ("Agility", player.physical.agility),
            ("Concentration", player.mental.concentration),
            ("Decisions", player.mental.decisions),
            ("Passing", player.technical.passing),
        ];
    }

    pairs.sort_by_key(|a| std::cmp::Reverse(a.1));
    let reveal_count = if k >= 0.85 {
        3
    } else if k >= 0.55 {
        2
    } else {
        1
    };

    let strengths: Vec<String> = pairs
        .iter()
        .take(reveal_count)
        .filter(|(_, v)| *v >= 13)
        .map(|(name, v)| format!("{} ({})", name, v))
        .collect();

    let weaknesses: Vec<String> = pairs
        .iter()
        .rev()
        .take(reveal_count)
        .filter(|(_, v)| *v <= 10)
        .map(|(name, v)| format!("{} ({})", name, v))
        .collect();

    ScoutReportSummary {
        player_id: player.id.clone(),
        knowledge_pct: (k * 100.0).round() as u32,
        grade,
        estimate,
        strengths,
        weaknesses,
    }
}
