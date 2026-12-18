use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TieBreaker {
    GoalDifference,
    GoalsFor,
    HeadToHeadPoints,
    HeadToHeadGoalDifference,
    Alphabetical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Competition {
    pub id: String,
    pub name: String,
    pub country: String,
    pub tier: u8,
    pub promotion_spots: u8,
    pub continental_spots: u8,
    pub relegation_spots: u8,
    pub tie_breakers: Vec<TieBreaker>,
    pub current_season: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FixtureStatus {
    Scheduled,
    Completed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fixture {
    pub id: String,
    pub competition_id: String,
    pub matchday: u32,
    pub date: String, // YYYY-MM-DD
    pub home_club_id: String,
    pub away_club_id: String,
    pub status: FixtureStatus,
    pub home_goals: Option<u8>,
    pub away_goals: Option<u8>,
    pub home_xg: Option<f32>,
    pub away_xg: Option<f32>,
    pub attendance: Option<u32>,
    #[serde(default)]
    pub is_knockout: bool,
    #[serde(default)]
    pub round_label: Option<String>,
    #[serde(default)]
    pub went_to_extra_time: bool,
    #[serde(default)]
    pub penalties_home: Option<u8>,
    #[serde(default)]
    pub penalties_away: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeagueTableRow {
    pub position: u32,
    pub club_id: String,
    pub club_name: String,
    pub short_name: String,
    pub played: u32,
    pub won: u32,
    pub drawn: u32,
    pub lost: u32,
    pub goals_for: u32,
    pub goals_against: u32,
    pub goal_difference: i32,
    pub points: u32,
    pub recent_form: Vec<char>, // 'W', 'D', 'L' (last 5)
    pub zone: TableZone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TableZone {
    Champion,
    Promotion,
    Continental,
    Safe,
    Relegation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeasonHistoryEntry {
    pub season: u32,
    pub tier1_champion: String,
    pub tier2_champion: String,
    pub cup_winner: String,
    pub promoted_clubs: Vec<String>,
    pub relegated_clubs: Vec<String>,
    pub top_scorer_name: String,
    pub top_scorer_goals: u32,
}
