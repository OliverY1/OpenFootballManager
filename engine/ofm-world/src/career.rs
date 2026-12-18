use ofm_core::{AiManagerProfile, BoardExpectation, Club, DeterministicRng, LeagueTableRow};
use ofm_tactics::{DefensiveLine, Mentality, PassingDirectness, PressingIntensity, TeamTactics};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CoachingBadge {
    NationalC,
    NationalB,
    NationalA,
    ContinentalB,
    ContinentalA,
    ContinentalPro,
}

impl CoachingBadge {
    pub fn label(self) -> &'static str {
        match self {
            Self::NationalC => "National C Licence",
            Self::NationalB => "National B Licence",
            Self::NationalA => "National A Licence",
            Self::ContinentalB => "Continental B Licence",
            Self::ContinentalA => "Continental A Licence",
            Self::ContinentalPro => "Continental Pro Licence",
        }
    }

    pub fn rank(self) -> u8 {
        match self {
            Self::NationalC => 1,
            Self::NationalB => 2,
            Self::NationalA => 3,
            Self::ContinentalB => 4,
            Self::ContinentalA => 5,
            Self::ContinentalPro => 6,
        }
    }

    pub fn next(self) -> Option<Self> {
        match self {
            Self::NationalC => Some(Self::NationalB),
            Self::NationalB => Some(Self::NationalA),
            Self::NationalA => Some(Self::ContinentalB),
            Self::ContinentalB => Some(Self::ContinentalA),
            Self::ContinentalA => Some(Self::ContinentalPro),
            Self::ContinentalPro => None,
        }
    }

    pub fn course_cost(self) -> i64 {
        match self {
            Self::NationalC => 15_000,
            Self::NationalB => 35_000,
            Self::NationalA => 75_000,
            Self::ContinentalB => 150_000,
            Self::ContinentalA => 300_000,
            Self::ContinentalPro => 500_000,
        }
    }

    pub fn reputation_bonus(self) -> u32 {
        match self {
            Self::NationalC => 0,
            Self::NationalB => 250,
            Self::NationalA => 450,
            Self::ContinentalB => 700,
            Self::ContinentalA => 950,
            Self::ContinentalPro => 1300,
        }
    }

    /// Personal coaching rating (1..=20) conferred by the manager's earned licence.
    pub fn base_coaching_rating(self) -> u8 {
        match self {
            Self::NationalC => 10,
            Self::NationalB => 12,
            Self::NationalA => 14,
            Self::ContinentalB => 16,
            Self::ContinentalA => 18,
            Self::ContinentalPro => 20,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrophyRecord {
    pub season: u32,
    pub competition_name: String,
    pub club_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManagerClubSpell {
    pub club_id: String,
    pub club_name: String,
    pub start_season: u32,
    pub end_season: Option<u32>,
    pub matches: u32,
    pub wins: u32,
    pub draws: u32,
    pub losses: u32,
    pub best_finish: Option<u32>,
}

fn default_media_standing() -> f32 {
    0.58
}

pub fn ordinal(n: u32) -> String {
    let rem100 = n % 100;
    let suffix = if (11..=13).contains(&rem100) {
        "th"
    } else {
        match n % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        }
    };
    format!("{n}{suffix}")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManagerProfile {
    pub name: String,
    pub nationality: String,
    pub coaching_badge: CoachingBadge,
    pub reputation: u32,
    pub matches_managed: u32,
    pub wins: u32,
    pub draws: u32,
    pub losses: u32,
    pub goals_for: u32,
    pub goals_against: u32,
    pub trophies: Vec<TrophyRecord>,
    pub club_history: Vec<ManagerClubSpell>,
    #[serde(default = "default_media_standing")]
    pub media_standing: f32, // 0.0..=1.0
}

impl Default for ManagerProfile {
    fn default() -> Self {
        Self {
            name: "Alex Vance".to_string(),
            nationality: "Valoria".to_string(),
            coaching_badge: CoachingBadge::NationalA,
            reputation: 5600,
            matches_managed: 0,
            wins: 0,
            draws: 0,
            losses: 0,
            goals_for: 0,
            goals_against: 0,
            trophies: Vec::new(),
            club_history: Vec::new(),
            media_standing: 0.58,
        }
    }
}

impl ManagerProfile {
    pub fn for_starting_club(club: &Club, season: u32) -> Self {
        let (badge, rep) = if club.reputation >= 8000 {
            (CoachingBadge::ContinentalA, (club.reputation - 900).max(6400))
        } else if club.reputation >= 6800 {
            (CoachingBadge::ContinentalB, (club.reputation - 700).max(5600))
        } else {
            (CoachingBadge::NationalA, (club.reputation.saturating_sub(400)).max(4600))
        };
        Self {
            name: "Alex Vance".to_string(),
            nationality: club.country.clone(),
            coaching_badge: badge,
            reputation: rep,
            matches_managed: 0,
            wins: 0,
            draws: 0,
            losses: 0,
            goals_for: 0,
            goals_against: 0,
            trophies: Vec::new(),
            club_history: vec![ManagerClubSpell {
                club_id: club.id.clone(),
                club_name: club.name.clone(),
                start_season: season,
                end_season: None,
                matches: 0,
                wins: 0,
                draws: 0,
                losses: 0,
                best_finish: None,
            }],
            media_standing: 0.58,
        }
    }

    pub fn win_rate_pct(&self) -> f32 {
        if self.matches_managed == 0 {
            0.0
        } else {
            (self.wins as f32 / self.matches_managed as f32) * 100.0
        }
    }

    pub fn personal_coaching_rating(&self) -> u8 {
        let rep_bonus = if self.reputation >= 8500 {
            2
        } else if self.reputation >= 7000 {
            1
        } else {
            0
        };
        (self.coaching_badge.base_coaching_rating() + rep_bonus).min(20)
    }
}

pub fn derive_tactical_identity(tactics: &TeamTactics) -> String {
    let ins = &tactics.instructions;
    let press = match ins.pressing_intensity {
        PressingIntensity::Gegenpress => "Gegenpressing",
        PressingIntensity::HighPress => "High-Pressing",
        PressingIntensity::LowBlock => "Low-Block",
        PressingIntensity::MidBlock => "Compact Mid-Block",
        PressingIntensity::Balanced => "Structured",
    };
    let style = match (ins.mentality, ins.passing_directness, ins.defensive_line) {
        (Mentality::Attacking | Mentality::VeryAttacking, PassingDirectness::Short, _) => {
            "Possession Football"
        }
        (_, PassingDirectness::Direct, DefensiveLine::Low | DefensiveLine::VeryLow) => {
            "Counter-Attacking"
        }
        (Mentality::Attacking | Mentality::VeryAttacking, PassingDirectness::Direct, _) => {
            "Vertical Direct Attack"
        }
        (Mentality::Defensive | Mentality::VeryDefensive, _, _) => "Pragmatic Control",
        (_, PassingDirectness::Short, _) => "Control Possession",
        _ => "Balanced Transitions",
    };
    format!("{} {} ({})", press, style, tactics.formation_name)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BoardRequestKind {
    UpgradeTrainingFacilities,
    UpgradeYouthFacilities,
    IncreaseTransferBudget,
    FundCoachingBadge,
}

impl BoardRequestKind {
    pub fn from_str_opt(s: &str) -> Option<Self> {
        match s {
            "UpgradeTrainingFacilities" => Some(Self::UpgradeTrainingFacilities),
            "UpgradeYouthFacilities" => Some(Self::UpgradeYouthFacilities),
            "IncreaseTransferBudget" => Some(Self::IncreaseTransferBudget),
            "FundCoachingBadge" => Some(Self::FundCoachingBadge),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoardConfidenceReport {
    pub overall_score: u8,
    pub grade: String,
    pub job_security: String,
    pub competition_score: u8,
    pub finance_score: u8,
    pub dynamics_score: u8,
    pub league_position: u32,
    pub expected_max_position: u32,
    pub board_summary: String,
    pub can_make_request: bool,
    pub request_cooldown_remaining: u32,
}

pub fn expected_position_ceiling(exp: BoardExpectation, league_size: usize) -> u32 {
    let n = league_size.max(8) as u32;
    match exp {
        BoardExpectation::WinTitle => 2,
        BoardExpectation::QualifyContinental => 4.min(n),
        BoardExpectation::TopHalf => (n / 2).max(4),
        BoardExpectation::MidTable => ((n * 3) / 4).max(8),
        BoardExpectation::AvoidRelegation => n.saturating_sub(3).max(1),
    }
}

pub fn compute_board_confidence(
    club: &Club,
    table: &[LeagueTableRow],
    ffp_status: &str,
    dressing_room_atmosphere: f32,
    current_matchday: u32,
    last_request_matchday: u32,
    tier: u8,
) -> BoardConfidenceReport {
    let target = club.board_expectation.label_for_tier(tier);
    let row = table.iter().find(|r| r.club_id == club.id);
    let pos = row.map(|r| r.position).unwrap_or((table.len() / 2).max(1) as u32);
    let played = row.map(|r| r.played).unwrap_or(0);
    let expected = expected_position_ceiling(club.board_expectation, table.len());

    // Competition score (0..=100)
    let form_points: f32 = row
        .map(|r| {
            r.recent_form
                .iter()
                .map(|&ch| match ch {
                    'W' => 3.0,
                    'D' => 1.0,
                    _ => 0.0,
                })
                .sum::<f32>()
        })
        .unwrap_or(6.0);
    let form_ratio = if played == 0 {
        0.55
    } else {
        let denom = (played.min(5) * 3) as f32;
        (form_points / denom).clamp(0.0, 1.0)
    };

    // Before a ball is kicked (played == 0), alphabetical table rank must not distort confidence
    let pos_delta = if played == 0 {
        0
    } else {
        expected as i32 - pos as i32
    };
    let season_weight = if played == 0 {
        0.0
    } else {
        (played as f32 / 10.0).clamp(0.25, 1.0)
    };
    let raw_comp = 68.0 + (pos_delta as f32 * 5.8 * season_weight) + ((form_ratio - 0.5) * 26.0);
    let competition_score = raw_comp.clamp(12.0, 99.0).round() as u8;

    // Finance score (0..=100) — continuous with cash balance so positive cash flow recovers score
    let mut raw_fin: f32 = match ffp_status {
        "Compliant" => 74.0,
        "Watchlist" => 52.0,
        _ => 24.0,
    };
    raw_fin += (club.finances.balance as f32 / 3_000_000.0).clamp(-20.0, 20.0);
    let finance_score = raw_fin.clamp(10.0, 98.0).round() as u8;

    // Dynamics score
    let dynamics_score = (dressing_room_atmosphere * 100.0).clamp(15.0, 98.0).round() as u8;

    let overall = (competition_score as f32 * 0.58
        + finance_score as f32 * 0.22
        + dynamics_score as f32 * 0.20)
        .clamp(10.0, 99.0)
        .round() as u8;

    let grade = match overall {
        90..=100 => "A+",
        80..=89 => "A",
        72..=79 => "B+",
        64..=71 => "B",
        52..=63 => "C",
        40..=51 => "D",
        _ => "F",
    }
    .to_string();

    let job_security = match overall {
        86..=100 => "Untouchable",
        75..=85 => "Very Secure",
        64..=74 => "Secure",
        52..=63 => "Stable",
        42..=51 => "Under Pressure",
        30..=41 => "Insecure",
        _ => "Precarious",
    }
    .to_string();

    let pos_ord = ordinal(pos);
    let n_clubs = table.len().max(8) as u32;
    let in_relegation_zone = pos > n_clubs.saturating_sub(3);
    let board_summary = if played < 3 {
        format!(
            "Early in the campaign — the board expects '{}' (top {} finish) and sustainable finances.",
            target,
            expected
        )
    } else if pos <= expected && overall >= 72 {
        format!(
            "The board is delighted with {} place, outperforming the '{}' remit while keeping FFP {}.",
            pos_ord,
            target,
            ffp_status
        )
    } else if in_relegation_zone && club.board_expectation == BoardExpectation::AvoidRelegation && pos > expected {
        format!(
            "Sitting {} inside the relegation zone puts the club below its 'Avoid Relegation' target — points are needed urgently.",
            pos_ord
        )
    } else if pos > expected + 2 || overall < 48 {
        format!(
            "Sitting {} leaves the club behind its '{}' objective (top {}). Results must improve quickly.",
            pos_ord,
            target,
            expected
        )
    } else if pos <= expected {
        format!(
            "The board is satisfied with {} place, on track for the '{}' target.",
            pos_ord, target
        )
    } else {
        format!(
            "Sitting {} is just short of the '{}' target (top {}) — the board expects a push up the table.",
            pos_ord, target, expected
        )
    };

    let cooldown = 8_u32;
    let elapsed = current_matchday.saturating_sub(last_request_matchday);
    let can_make_request = last_request_matchday == 0 || elapsed >= cooldown;
    let remaining = if can_make_request {
        0
    } else {
        cooldown.saturating_sub(elapsed)
    };

    BoardConfidenceReport {
        overall_score: overall,
        grade,
        job_security,
        competition_score,
        finance_score,
        dynamics_score,
        league_position: pos,
        expected_max_position: expected,
        board_summary,
        can_make_request,
        request_cooldown_remaining: remaining,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobVacancy {
    pub club_id: String,
    pub club_name: String,
    pub league_name: String,
    pub tier: u8,
    pub club_reputation: u32,
    pub league_position: u32,
    pub board_expectation: String,
    pub transfer_budget: i64,
    pub opened_date: String,
    pub opened_matchday: u32,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManagerMovement {
    pub date: String,
    pub club_id: String,
    pub club_name: String,
    pub manager_name: String,
    pub action: String, // "Sacked", "Appointed", "Resigned"
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeagueManagerStatusRow {
    pub club_id: String,
    pub club_name: String,
    pub short_name: String,
    pub league_name: String,
    pub tier: u8,
    pub manager_name: String,
    pub is_user: bool,
    pub is_vacant: bool,
    pub league_position: u32,
    pub expectation: String,
    pub security_score: u8,
    pub security_label: String,
    pub club_reputation: u32,
    pub preferred_formation: String,
}

const MANAGER_FIRST_NAMES: &[&str] = &[
    "Marco", "Lukas", "Henrik", "Diego", "Tomas", "Julian", "Matteo", "Niels", "Rafa", "Callum",
    "Olivier", "Stefan", "Adriano", "Gareth", "Soren", "Viktor", "Ruben", "Martin", "Kieran",
    "Fabian",
];

const MANAGER_LAST_NAMES: &[&str] = &[
    "Bellini", "Keller", "Lindqvist", "Mendoza", "Novak", "Vogel", "Conti", "Berg", "Serrano",
    "McAllister", "Laurent", "Bauer", "Costa", "Houghton", "Dahl", "Kral", "Silva", "Heller",
    "Doyle", "Richter",
];

const MANAGER_FORMATIONS: &[(&str, &str)] = &[
    ("4-3-3", "4-2-3-1"),
    ("4-2-3-1", "4-4-2"),
    ("4-4-2", "4-1-4-1"),
    ("3-5-2", "5-3-2"),
    ("4-1-4-1", "4-3-3"),
    ("3-4-3", "5-3-2"),
    ("5-3-2", "4-4-2"),
];

pub fn generate_replacement_ai_manager(
    club: &Club,
    rng: &mut DeterministicRng,
) -> AiManagerProfile {
    let f = MANAGER_FIRST_NAMES[rng.range_usize(0, MANAGER_FIRST_NAMES.len())];
    let l = MANAGER_LAST_NAMES[rng.range_usize(0, MANAGER_LAST_NAMES.len())];
    let (pref, sec) = MANAGER_FORMATIONS[rng.range_usize(0, MANAGER_FORMATIONS.len())];

    let rep_scale = (club.reputation as f32 / 10_000.0).clamp(0.45, 0.95);
    let tac_base = (10.0 + rep_scale * 8.0 + rng.range_f32(-1.5, 2.0)).clamp(10.0, 19.0) as u8;
    let mm_base = (10.0 + rep_scale * 7.5 + rng.range_f32(-1.5, 2.0)).clamp(10.0, 19.0) as u8;

    let mentality_bias = if club.reputation >= 7400 {
        rng.range_u32(0, 3) as i8
    } else if club.reputation <= 5800 {
        rng.range_u32(0, 3) as i8 - 2
    } else {
        rng.range_u32(0, 5) as i8 - 2
    };
    let pressing_bias = (rng.range_u32(0, 5) as i8 - 2).clamp(-2, 2);
    let directness_bias = (rng.range_u32(0, 5) as i8 - 2).clamp(-2, 2);

    AiManagerProfile {
        name: format!("{} {}", f, l),
        nationality: club.country.clone(),
        age: rng.range_u32(36, 61) as u8,
        preferred_formation: pref.to_string(),
        secondary_formation: sec.to_string(),
        mentality_bias,
        pressing_bias,
        directness_bias,
        risk_tolerance: rng.range_f32(0.32, 0.80),
        youth_preference: rng.range_f32(0.35, 0.82),
        adaptability: rng.range_f32(0.42, 0.86),
        tactical_knowledge: tac_base,
        man_management: mm_base,
        appointed_matchday: 0,
    }
}

/// Evaluates how secure an AI club's current manager is (0..=100).
/// Pre-season / opening 2 matches and newly appointed mid-season replacements receive
/// a honeymoon grace window so alphabetical MD1 standings or inherited crises never
/// mark a manager as "Under Pressure / Insecure" before they have managed games.
pub fn evaluate_ai_manager_security(club: &Club, row: &LeagueTableRow, league_size: usize) -> u8 {
    if row.played < 3 {
        return 72;
    }
    if club.manager.appointed_matchday > 0
        && row.played < club.manager.appointed_matchday.saturating_add(4)
    {
        return 70;
    }
    let expected = expected_position_ceiling(club.board_expectation, league_size);
    let pos_delta = expected as i32 - row.position as i32;
    let weight = (row.played as f32 / 12.0).clamp(0.25, 1.0);
    let recent_pts: f32 = row
        .recent_form
        .iter()
        .map(|&ch| match ch {
            'W' => 3.0,
            'D' => 1.0,
            _ => 0.0,
        })
        .sum();
    let form_factor = if row.played == 0 {
        0.5
    } else {
        (recent_pts / (row.played.min(5) * 3) as f32).clamp(0.0, 1.0)
    };
    let score = 62.0 + (pos_delta as f32 * 6.5 * weight) + ((form_factor - 0.45) * 28.0);
    score.clamp(8.0, 98.0).round() as u8
}
