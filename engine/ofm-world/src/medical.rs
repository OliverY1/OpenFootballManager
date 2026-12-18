use crate::training::{TeamTrainingFocus, TrainingSchedule};
use ofm_core::{Club, DeterministicRng, InjuryRecord, Player};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InjuryRiskLevel {
    Low,
    Moderate,
    Elevated,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerMedicalReport {
    pub player_id: String,
    pub player_name: String,
    pub position: String,
    pub age: u32,
    pub condition_pct: u32,
    pub sharpness_pct: u32,
    pub injury_risk_pct: u32,
    pub risk_level: InjuryRiskLevel,
    pub active_injury: Option<String>,
    pub injury_days_remaining: u32,
    #[serde(default)]
    pub suspended_matches: u8,
    pub is_rested: bool,
    pub past_injuries_count: usize,
    pub recommendation: String,
}

/// Computes realistic per-player weekly injury risk (%) from current fatigue, age,
/// club training intensity, sports science quality (`fitness_coach`), and injury history.
pub fn assess_player_medical(
    player: &Player,
    club: &Club,
    schedule: &TrainingSchedule,
    is_rested: bool,
    current_year: u32,
) -> PlayerMedicalReport {
    let age = player.age_in_year(current_year);
    let fatigue = (1.0 - player.condition).clamp(0.0, 0.75);
    let age_factor = if age >= 32 {
        1.30
    } else if age >= 29 {
        1.12
    } else {
        1.0
    };
    let history_factor = 1.0 + (player.injury_history.len().min(6) as f32) * 0.08;
    let staff_shield = 1.15 - Player::norm(club.staff.fitness_coach) * 0.35;
    let focus_mult = match schedule.team_focus {
        TeamTrainingFocus::Recovery => 0.55,
        TeamTrainingFocus::Physical => 1.25,
        _ => 1.0,
    };
    let rest_mult = if is_rested { 0.30 } else { 1.0 };

    // Baseline weekly injury probability ~0.8% for a fresh player on Normal training,
    // climbing sharply to 8-18% for fatigued players on High/Double intensity.
    let raw_pct = (0.85 + fatigue.powf(1.65) * 18.0)
        * schedule.intensity.injury_risk_multiplier()
        * focus_mult
        * age_factor
        * history_factor
        * staff_shield
        * rest_mult;

    let risk_pct = if player.injury_days_remaining > 0 {
        0
    } else {
        raw_pct.round().clamp(1.0, 45.0) as u32
    };

    let risk_level = if player.injury_days_remaining > 0 {
        InjuryRiskLevel::Low
    } else if risk_pct >= 14 {
        InjuryRiskLevel::Critical
    } else if risk_pct >= 8 {
        InjuryRiskLevel::Elevated
    } else if risk_pct >= 4 {
        InjuryRiskLevel::Moderate
    } else {
        InjuryRiskLevel::Low
    };

    let recommendation = if player.injury_days_remaining > 0 {
        format!(
            "Rehab in progress — approx. {} days until full training.",
            player.injury_days_remaining
        )
    } else if is_rested {
        "On medical light rest — recovering condition safely.".to_string()
    } else {
        match risk_level {
            InjuryRiskLevel::Critical => {
                "High muscle-strain danger — rest from training or rotate out of starting XI.".to_string()
            }
            InjuryRiskLevel::Elevated => {
                "Elevated load — consider resting from heavy sessions this week.".to_string()
            }
            InjuryRiskLevel::Moderate => "Manageable workload — monitor fatigue after next match.".to_string(),
            InjuryRiskLevel::Low => "Clears full training and match intensity.".to_string(),
        }
    };

    PlayerMedicalReport {
        player_id: player.id.clone(),
        player_name: player.name.clone(),
        position: player.position.short_label().to_string(),
        age,
        condition_pct: (player.condition * 100.0).round() as u32,
        sharpness_pct: (player.sharpness * 100.0).round() as u32,
        injury_risk_pct: risk_pct,
        risk_level,
        active_injury: player.active_injury.clone(),
        injury_days_remaining: player.injury_days_remaining,
        suspended_matches: player.suspended_matches,
        is_rested,
        past_injuries_count: player.injury_history.len(),
        recommendation,
    }
}

const INJURIES: &[(&str, u32, u32)] = &[
    ("Tight Calf", 5, 10),
    ("Bruised Shin", 5, 9),
    ("Hamstring Strain", 12, 24),
    ("Groin Pull", 10, 21),
    ("Twisted Ankle", 14, 28),
    ("Thigh Contusion", 7, 14),
    ("Knee Ligament Sprain", 28, 49),
];

/// Deterministically checks whether a player suffers a realistic training/workload injury
/// during the week based on their assessed `injury_risk_pct`.
pub fn roll_weekly_injury(
    player: &mut Player,
    risk_pct: u32,
    date: &str,
    rng: &mut DeterministicRng,
) -> Option<InjuryRecord> {
    if player.injury_days_remaining > 0 || risk_pct == 0 {
        return None;
    }
    // Calibrated weekly probability (~0.25x of risk index so a 25-man squad sees ~0.3 injuries/week)
    let prob = (risk_pct as f32 / 100.0) * 0.22;
    if !rng.chance(prob.clamp(0.0, 0.14)) {
        return None;
    }

    let (label, min_d, max_d) = INJURIES[rng.range_usize(0, INJURIES.len())];
    let days = rng.range_u32(min_d, max_d + 1);
    let rec = InjuryRecord {
        date: date.to_string(),
        injury_type: label.to_string(),
        days_out: days,
    };
    player.injury_days_remaining = days;
    player.active_injury = Some(label.to_string());
    player.condition = (player.condition - 0.15).max(0.35);
    player.morale = (player.morale - 0.08).max(0.20);
    player.injury_history.push(rec.clone());
    Some(rec)
}
