use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BoardExpectation {
    WinTitle,
    QualifyContinental,
    TopHalf,
    MidTable,
    AvoidRelegation,
}

impl BoardExpectation {
    pub fn label(self) -> &'static str {
        match self {
            Self::WinTitle => "Challenge for the Title",
            Self::QualifyContinental => "Qualify for Continental Competition",
            Self::TopHalf => "Finish in Top Half",
            Self::MidTable => "Respectable Mid-Table Finish",
            Self::AvoidRelegation => "Avoid Relegation",
        }
    }

    /// Tier-aware expectation label so lower-tier leagues display "Win Promotion"
    /// rather than "Qualify for Continental Competition".
    pub fn label_for_tier(self, tier: u8) -> &'static str {
        if tier > 1 && self == Self::QualifyContinental {
            "Win Promotion"
        } else {
            self.label()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClubFinances {
    pub balance: i64,
    pub wage_budget_weekly: i64,
    pub transfer_budget: i64,
    pub season_ticket_revenue: i64,
    pub broadcast_revenue: i64,
    pub commercial_revenue: i64,
    pub total_transfer_spent: i64,
    pub total_transfer_received: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoachingStaff {
    pub head_coach_rating: u8,     // 1..=20
    pub attacking_coach: u8,       // 1..=20
    pub defensive_coach: u8,       // 1..=20
    pub fitness_coach: u8,         // 1..=20
    pub goalkeeping_coach: u8,     // 1..=20
    pub chief_scout: u8,           // 1..=20
    pub head_of_youth: u8,         // 1..=20
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecruitmentPhilosophy {
    pub target_age_min: u8,
    pub target_age_max: u8,
    pub prefer_domestic: bool,
    pub youth_focus: f32,        // 0.0..=1.0
    pub buy_low_sell_high: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiManagerProfile {
    pub name: String,
    pub nationality: String,
    pub age: u8,
    pub preferred_formation: String, // e.g. "4-3-3", "4-2-3-1", "3-5-2"
    pub secondary_formation: String,
    pub mentality_bias: i8,          // -2..=+2
    pub pressing_bias: i8,           // -2..=+2
    pub directness_bias: i8,         // -2..=+2
    pub risk_tolerance: f32,         // 0.0..=1.0
    pub youth_preference: f32,       // 0.0..=1.0
    pub adaptability: f32,           // 0.0..=1.0
    pub tactical_knowledge: u8,      // 1..=20
    pub man_management: u8,          // 1..=20
    #[serde(default)]
    pub appointed_matchday: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Club {
    pub id: String,
    pub name: String,
    pub short_name: String,
    pub country: String,
    pub league_id: String,
    pub primary_color: String,   // Hex "#RRGGBB"
    pub secondary_color: String, // Hex "#RRGGBB"
    pub stadium_name: String,
    pub stadium_capacity: u32,
    pub supporter_base: u32,
    pub reputation: u32, // 1..=10000
    pub training_facilities: u8, // 1..=20
    pub youth_facilities: u8,    // 1..=20
    pub finances: ClubFinances,
    pub board_expectation: BoardExpectation,
    pub staff: CoachingStaff,
    pub recruitment: RecruitmentPhilosophy,
    pub manager: AiManagerProfile,
}
