use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Position {
    GK,
    LB,
    CB,
    RB,
    LWB,
    RWB,
    DM,
    CM,
    LM,
    RM,
    AM,
    LW,
    RW,
    ST,
}

impl Position {
    pub fn category(self) -> PositionCategory {
        match self {
            Position::GK => PositionCategory::Goalkeeper,
            Position::LB | Position::CB | Position::RB | Position::LWB | Position::RWB => {
                PositionCategory::Defender
            }
            Position::DM | Position::CM | Position::LM | Position::RM | Position::AM => {
                PositionCategory::Midfielder
            }
            Position::LW | Position::RW | Position::ST => PositionCategory::Forward,
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Position::GK => "GK",
            Position::LB => "LB",
            Position::CB => "CB",
            Position::RB => "RB",
            Position::LWB => "LWB",
            Position::RWB => "RWB",
            Position::DM => "DM",
            Position::CM => "CM",
            Position::LM => "LM",
            Position::RM => "RM",
            Position::AM => "AM",
            Position::LW => "LW",
            Position::RW => "RW",
            Position::ST => "ST",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PositionCategory {
    Goalkeeper,
    Defender,
    Midfielder,
    Forward,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PreferredFoot {
    Right,
    Left,
    Either,
}

/// Technical attributes on a 1–20 scale (Football Manager convention).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct TechnicalAttributes {
    pub finishing: u8,
    pub passing: u8,
    pub first_touch: u8,
    pub dribbling: u8,
    pub crossing: u8,
    pub tackling: u8,
    pub heading: u8,
    pub long_shots: u8,
    pub technique: u8,
    pub gk_reflexes: u8,
    pub gk_handling: u8,
    pub gk_positioning: u8,
}

/// Physical attributes on a 1–20 scale.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct PhysicalAttributes {
    pub acceleration: u8,
    pub pace: u8,
    pub stamina: u8,
    pub strength: u8,
    pub agility: u8,
    pub balance: u8,
    pub jumping: u8,
}

/// Mental attributes on a 1–20 scale.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct MentalAttributes {
    pub decisions: u8,
    pub anticipation: u8,
    pub vision: u8,
    pub composure: u8,
    pub positioning: u8,
    pub concentration: u8,
    pub teamwork: u8,
    pub work_rate: u8,
    pub off_the_ball: u8,
}

/// Personality traits on a 1–20 scale affecting training, consistency, and match temperament.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Personality {
    pub professionalism: u8,
    pub ambition: u8,
    pub determination: u8,
    pub consistency: u8,
    pub temperament: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contract {
    pub weekly_wage: i64,
    pub expiry_year: u32,
    pub release_clause: Option<i64>,
    pub is_loan: bool,
    pub loan_from_club_id: Option<String>,
    #[serde(default)]
    pub loan_original_wage: Option<i64>,
    #[serde(default)]
    pub loan_original_expiry: Option<u32>,
}

/// Hidden & uncertain development state.
/// Potential is never a guaranteed ceiling: injuries, playing time, coaching,
/// facilities, and personality determine how much is realized.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DevelopmentProfile {
    pub true_potential_ceiling: u8, // 1..=200 internal scale, hidden from UI
    pub peak_age: u8,
    pub development_rate: f32,
    pub growth_accumulator: f32,
    pub scout_confidence: f32, // 0.0..=1.0
    pub scout_noise_seed: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoutEstimate {
    pub ability_low: u8,
    pub ability_high: u8,
    pub potential_low: u8,
    pub potential_high: u8,
    pub confidence: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InjuryRecord {
    pub date: String,
    pub injury_type: String,
    pub days_out: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlayerSeasonStats {
    pub appearances: u32,
    pub starts: u32,
    pub minutes_played: u32,
    pub goals: u32,
    pub assists: u32,
    pub xg: f32,
    pub xa: f32,
    pub shots: u32,
    pub shots_on_target: u32,
    pub passes_attempted: u32,
    pub passes_completed: u32,
    pub key_passes: u32,
    pub progressive_passes: u32,
    pub tackles_won: u32,
    pub interceptions: u32,
    pub saves: u32,
    pub yellow_cards: u32,
    pub red_cards: u32,
    pub rating_sum: f32,
    pub rating_count: u32,
    #[serde(default)]
    pub league_appearances: u32,
    #[serde(default)]
    pub league_goals: u32,
    #[serde(default)]
    pub league_assists: u32,
}

impl PlayerSeasonStats {
    pub fn average_rating(&self) -> f32 {
        if self.rating_count == 0 {
            0.0
        } else {
            self.rating_sum / self.rating_count as f32
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CareerHistoryEntry {
    pub season: u32,
    pub club_name: String,
    pub appearances: u32,
    pub goals: u32,
    pub assists: u32,
    pub average_rating: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    pub id: String,
    pub name: String,
    pub date_of_birth: String, // YYYY-MM-DD
    pub nationality: String,
    pub club_id: Option<String>,
    pub shirt_number: u8,
    pub position: Position,
    pub secondary_positions: Vec<Position>,
    pub preferred_foot: PreferredFoot,
    pub height_cm: u16,
    pub weight_kg: u16,

    pub technical: TechnicalAttributes,
    pub physical: PhysicalAttributes,
    pub mental: MentalAttributes,
    pub personality: Personality,

    pub contract: Contract,
    pub development: DevelopmentProfile,

    pub condition: f32, // 0.0..=1.0 physical freshness
    pub sharpness: f32, // 0.0..=1.0 match sharpness
    pub morale: f32,    // 0.0..=1.0

    pub injury_days_remaining: u32,
    pub active_injury: Option<String>,
    pub injury_history: Vec<InjuryRecord>,
    #[serde(default)]
    pub suspended_matches: u8,
    #[serde(default)]
    pub seasons_unattached: u8,
    #[serde(default)]
    pub transfer_listed: bool,
    #[serde(default)]
    pub loan_listed: bool,
    pub season_stats: PlayerSeasonStats,
    pub career_history: Vec<CareerHistoryEntry>,
}

impl Player {
    /// Normalize a 1–20 attribute to [0.0, 1.0].
    #[inline]
    pub fn norm(attr: u8) -> f32 {
        ((attr.clamp(1, 20) - 1) as f32) / 19.0
    }

    pub fn age_in_year(&self, current_year: u32) -> u32 {
        let birth_year: u32 = self
            .date_of_birth
            .split('-')
            .next()
            .and_then(|s| s.parse().ok())
            .unwrap_or(2000);
        current_year.saturating_sub(birth_year)
    }

    pub fn is_available(&self) -> bool {
        self.injury_days_remaining == 0 && self.suspended_matches == 0
    }

    /// Position-weighted current ability summary (1–200 scale) for UI, scouting,
    /// valuation, and AI heuristics. The match engine NEVER uses this scalar to
    /// override individual attributes.
    pub fn current_ability(&self) -> u8 {
        let t = &self.technical;
        let p = &self.physical;
        let m = &self.mental;

        let weighted_20: f32 = match self.position {
            Position::GK => {
                t.gk_reflexes as f32 * 0.22
                    + t.gk_handling as f32 * 0.18
                    + t.gk_positioning as f32 * 0.20
                    + m.concentration as f32 * 0.10
                    + m.decisions as f32 * 0.08
                    + m.anticipation as f32 * 0.07
                    + p.agility as f32 * 0.07
                    + p.jumping as f32 * 0.05
                    + t.passing as f32 * 0.03
            }
            Position::CB => {
                t.tackling as f32 * 0.17
                    + m.positioning as f32 * 0.16
                    + t.heading as f32 * 0.12
                    + p.strength as f32 * 0.11
                    + p.jumping as f32 * 0.08
                    + m.anticipation as f32 * 0.09
                    + m.concentration as f32 * 0.08
                    + m.decisions as f32 * 0.07
                    + p.pace as f32 * 0.06
                    + t.passing as f32 * 0.06
            }
            Position::LB | Position::RB | Position::LWB | Position::RWB => {
                t.tackling as f32 * 0.13
                    + p.pace as f32 * 0.12
                    + p.stamina as f32 * 0.12
                    + t.crossing as f32 * 0.11
                    + m.positioning as f32 * 0.11
                    + p.acceleration as f32 * 0.09
                    + t.passing as f32 * 0.09
                    + m.work_rate as f32 * 0.08
                    + m.decisions as f32 * 0.08
                    + t.dribbling as f32 * 0.07
            }
            Position::DM => {
                t.tackling as f32 * 0.15
                    + m.positioning as f32 * 0.14
                    + t.passing as f32 * 0.13
                    + m.decisions as f32 * 0.11
                    + m.anticipation as f32 * 0.10
                    + p.stamina as f32 * 0.09
                    + m.teamwork as f32 * 0.08
                    + p.strength as f32 * 0.07
                    + m.composure as f32 * 0.07
                    + t.first_touch as f32 * 0.06
            }
            Position::CM => {
                t.passing as f32 * 0.16
                    + m.decisions as f32 * 0.13
                    + m.vision as f32 * 0.12
                    + t.first_touch as f32 * 0.11
                    + p.stamina as f32 * 0.11
                    + m.work_rate as f32 * 0.09
                    + t.technique as f32 * 0.08
                    + m.composure as f32 * 0.07
                    + m.teamwork as f32 * 0.07
                    + t.tackling as f32 * 0.06
            }
            Position::AM => {
                m.vision as f32 * 0.15
                    + t.passing as f32 * 0.14
                    + t.dribbling as f32 * 0.12
                    + t.first_touch as f32 * 0.11
                    + t.technique as f32 * 0.10
                    + m.decisions as f32 * 0.10
                    + m.off_the_ball as f32 * 0.09
                    + t.finishing as f32 * 0.07
                    + m.composure as f32 * 0.06
                    + p.agility as f32 * 0.06
            }
            Position::LM | Position::RM | Position::LW | Position::RW => {
                p.pace as f32 * 0.14
                    + p.acceleration as f32 * 0.12
                    + t.dribbling as f32 * 0.14
                    + t.crossing as f32 * 0.11
                    + t.technique as f32 * 0.09
                    + m.off_the_ball as f32 * 0.10
                    + t.first_touch as f32 * 0.08
                    + t.finishing as f32 * 0.08
                    + p.agility as f32 * 0.07
                    + m.decisions as f32 * 0.07
            }
            Position::ST => {
                t.finishing as f32 * 0.20
                    + m.off_the_ball as f32 * 0.14
                    + m.composure as f32 * 0.12
                    + t.first_touch as f32 * 0.10
                    + p.acceleration as f32 * 0.09
                    + p.pace as f32 * 0.08
                    + t.heading as f32 * 0.07
                    + t.dribbling as f32 * 0.07
                    + p.strength as f32 * 0.07
                    + m.anticipation as f32 * 0.06
            }
        };

        (weighted_20 * 10.0).round().clamp(1.0, 200.0) as u8
    }

    /// Returns a noisy scouting estimate so potential is uncertain and partially hidden.
    pub fn scout_estimate(&self, scout_skill: u8) -> ScoutEstimate {
        let ca = self.current_ability() as i32;
        let pa = self.development.true_potential_ceiling.max(self.current_ability()) as i32;
        let conf = (self.development.scout_confidence * 0.65 + Self::norm(scout_skill) * 0.35)
            .clamp(0.2, 0.96);

        let ca_margin = ((1.0 - conf) * 14.0).round() as i32;
        let pa_margin = ((1.0 - conf) * 28.0).round().max(6.0) as i32;

        // Deterministic noise offset from player's scout_noise_seed
        let hash = self
            .development
            .scout_noise_seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let bias = (((hash >> 32) % 11) as i32) - 5;

        ScoutEstimate {
            ability_low: (ca - ca_margin).clamp(1, 200) as u8,
            ability_high: (ca + ca_margin).clamp(1, 200) as u8,
            potential_low: (pa + bias - pa_margin).clamp(ca, 200) as u8,
            potential_high: (pa + bias + pa_margin).clamp(ca, 200) as u8,
            confidence: conf,
        }
    }

    /// Weekly wage a player of this ability expects on a new contract. The curve is fitted to
    /// the default world's starting contracts (wage ≈ 9,750 × (CA/100)^3.4), so a renewal pays
    /// what an existing player of the same ability earns. Teenagers earn a little less.
    pub fn market_wage(&self, current_year: u32) -> i64 {
        let ca = self.current_ability() as f64;
        let age_mult = if self.age_in_year(current_year) <= 19 { 0.75 } else { 1.0 };
        let wage = (ca / 100.0).powf(3.4) * 9_750.0 * age_mult;
        (((wage / 500.0).round() as i64) * 500).max(2_500)
    }

    /// Market-sensitive valuation factoring in ability, age curve, uncertain potential,
    /// contract length, transfer-list status, and club reputation — calibrated to club
    /// transfer budgets across Tier 1 ($3.5M–$48M) and Tier 2 ($800K–$4.2M).
    pub fn market_value(&self, current_year: u32, club_reputation: u32) -> i64 {
        let ca = self.current_ability() as f64;
        let age = self.age_in_year(current_year) as f64;
        let pa = self.development.true_potential_ceiling.max(self.current_ability()) as f64;

        // Steep ability power curve anchored at CA=120 (~$5.6M baseline before multipliers)
        let base = ((ca / 120.0).powf(4.7)) * 5_600_000.0;

        // Potential premium scales proportionally to base ability (so Tier 2 teenagers cost
        // ~$0.8M–$2.5M rather than $16M–$33M, while elite wonderkids reach $35M–$55M).
        let pot_gap = (pa - ca).max(0.0);
        let pot_age_weight = ((25.0 - age).max(0.0) / 8.0).min(1.0);
        let pot_bonus = base * (pot_gap / 55.0).min(0.85) * pot_age_weight * 0.58;

        // Age multiplier: peaks 22–26, drops steeply past 30
        let age_mult = if age <= 21.0 {
            1.12
        } else if age <= 26.0 {
            1.18 - (age - 24.0).abs() * 0.03
        } else if age <= 30.0 {
            1.02 - (age - 26.0) * 0.13
        } else {
            (0.46 - (age - 30.0) * 0.08).max(0.07)
        };

        // Contract remaining years multiplier (expiring contract depresses transfer fee)
        let years_left = self.contract.expiry_year.saturating_sub(current_year) as f64;
        let contract_mult = match years_left as u32 {
            0 => 0.35,
            1 => 0.68,
            2 => 0.92,
            3 => 1.05,
            _ => 1.14,
        };

        // Club reputation multiplier (Tier 2 ~0.42–0.70, Tier 1 ~0.75–1.30)
        let rep_norm = (club_reputation.min(10_000) as f64 / 10_000.0).clamp(0.20, 1.0);
        let rep_mult = 0.24 + rep_norm.powf(1.35) * 1.18;

        let list_mult = if self.transfer_listed { 0.82 } else { 1.0 };

        let raw = (base + pot_bonus) * age_mult * contract_mult * rep_mult * list_mult;
        let step = if raw < 1_000_000.0 { 25_000.0 } else { 50_000.0 };
        (((raw / step).round() as i64) * (step as i64)).max(50_000)
    }

    /// Returns a suitability score [0.0, 1.0] for playing in a given position.
    pub fn position_familiarity(&self, target: Position) -> f32 {
        if self.position == target {
            1.0
        } else if self.secondary_positions.contains(&target) {
            0.84
        } else if self.position.category() == target.category() {
            0.66
        } else {
            0.35
        }
    }
}
