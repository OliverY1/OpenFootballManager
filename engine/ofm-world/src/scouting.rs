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
    let mut estimate = player.scout_estimate(eff_skill);
    // At 100% scouting knowledge, reveal exact Current Ability in the Scouting Database
    if k >= 0.999 {
        let exact_ca = player.current_ability();
        estimate.ability_low = exact_ca;
        estimate.ability_high = exact_ca;
        estimate.confidence = 1.0;
    }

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

/// Applies deterministic Fog-of-War masking to a rival/free-agent player dossier when
/// scouting knowledge is below 100%. Returns a masked `Player` copy (with noisy midpoint
/// attributes so neither the radar chart nor JSON leaks true hidden values) and a map of
/// human-readable attribute range strings (`"11–15"`, `"13–14"`, or `"?"` for hidden personality).
pub fn mask_player_for_fog_of_war(
    player: &Player,
    chief_scout: u8,
    knowledge: f32,
) -> (Player, std::collections::BTreeMap<String, String>) {
    let k = knowledge.clamp(0.15, 1.0);
    if k >= 0.999 {
        return (player.clone(), std::collections::BTreeMap::new());
    }

    let scout_factor = (chief_scout.clamp(1, 20) as f32) / 20.0;
    let uncertainty = (1.0 - k) * (1.15 - scout_factor * 0.30);
    // Half-width of attribute band: ~3 at 35% knowledge, ~2 at 60%, ~1 at 82%
    let margin = (uncertainty * 3.8).ceil().clamp(1.0, 4.0) as i32;

    let mut masked = player.clone();
    let mut ranges = std::collections::BTreeMap::new();
    let base_seed = player.development.scout_noise_seed ^ 0x5C00_7F06_u64;

    let mut mask_attr = |key: &str, idx: u64, slot: &mut u8, hide_completely: bool| {
        if hide_completely {
            *slot = 10;
            ranges.insert(key.to_string(), "?".to_string());
            return;
        }
        let h = base_seed
            .wrapping_add(idx.wrapping_mul(0x9E37_79B9_7F4A_7C15))
            .wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let max_bias = (margin - 1).max(1);
        let bias = (((h >> 32) % ((2 * max_bias + 1) as u64)) as i32) - max_bias;
        let actual = *slot as i32;
        let low = (actual + bias - margin).clamp(1, 20);
        let high = (actual + bias + margin).clamp(low, 20);
        let mid = ((low + high) / 2).clamp(1, 20) as u8;
        *slot = mid;
        let label = if low == high {
            format!("{low}")
        } else {
            format!("{low}–{high}")
        };
        ranges.insert(key.to_string(), label);
    };

    // Technical
    mask_attr("finishing", 1, &mut masked.technical.finishing, false);
    mask_attr("passing", 2, &mut masked.technical.passing, false);
    mask_attr("first_touch", 3, &mut masked.technical.first_touch, false);
    mask_attr("dribbling", 4, &mut masked.technical.dribbling, false);
    mask_attr("crossing", 5, &mut masked.technical.crossing, false);
    mask_attr("tackling", 6, &mut masked.technical.tackling, false);
    mask_attr("heading", 7, &mut masked.technical.heading, false);
    mask_attr("long_shots", 8, &mut masked.technical.long_shots, false);
    mask_attr("technique", 9, &mut masked.technical.technique, false);
    mask_attr("gk_reflexes", 10, &mut masked.technical.gk_reflexes, false);
    mask_attr("gk_handling", 11, &mut masked.technical.gk_handling, false);
    mask_attr("gk_positioning", 12, &mut masked.technical.gk_positioning, false);

    // Physical
    mask_attr("acceleration", 13, &mut masked.physical.acceleration, false);
    mask_attr("pace", 14, &mut masked.physical.pace, false);
    mask_attr("stamina", 15, &mut masked.physical.stamina, false);
    mask_attr("strength", 16, &mut masked.physical.strength, false);
    mask_attr("agility", 17, &mut masked.physical.agility, false);
    mask_attr("balance", 18, &mut masked.physical.balance, false);
    mask_attr("jumping", 19, &mut masked.physical.jumping, false);

    // Mental
    mask_attr("decisions", 20, &mut masked.mental.decisions, false);
    mask_attr("anticipation", 21, &mut masked.mental.anticipation, false);
    mask_attr("vision", 22, &mut masked.mental.vision, false);
    mask_attr("composure", 23, &mut masked.mental.composure, false);
    mask_attr("positioning", 24, &mut masked.mental.positioning, false);
    mask_attr("concentration", 25, &mut masked.mental.concentration, false);
    mask_attr("teamwork", 26, &mut masked.mental.teamwork, false);
    mask_attr("work_rate", 27, &mut masked.mental.work_rate, false);
    mask_attr("off_the_ball", 28, &mut masked.mental.off_the_ball, false);

    // Hidden personality traits require >= 75% scouting knowledge
    let hide_pers = k < 0.75;
    mask_attr("professionalism", 29, &mut masked.personality.professionalism, hide_pers);
    mask_attr("ambition", 30, &mut masked.personality.ambition, hide_pers);
    mask_attr("determination", 31, &mut masked.personality.determination, hide_pers);
    mask_attr("consistency", 32, &mut masked.personality.consistency, hide_pers);
    mask_attr("temperament", 33, &mut masked.personality.temperament, hide_pers);

    // Never expose true_potential_ceiling over JSON either
    let est = player.scout_estimate(effective_scout_skill(chief_scout, k));
    masked.development.true_potential_ceiling =
        ((est.potential_low as u16 + est.potential_high as u16) / 2) as u8;

    (masked, ranges)
}
