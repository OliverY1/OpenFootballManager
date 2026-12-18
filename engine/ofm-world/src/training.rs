use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TrainingIntensity {
    Light,
    #[default]
    Normal,
    High,
    DoubleIntensity,
}

impl TrainingIntensity {
    pub fn growth_multiplier(self) -> f32 {
        match self {
            Self::Light => 0.72,
            Self::Normal => 1.00,
            Self::High => 1.24,
            Self::DoubleIntensity => 1.44,
        }
    }

    pub fn condition_recovery(self) -> f32 {
        match self {
            Self::Light => 0.34,
            Self::Normal => 0.28,
            Self::High => 0.21,
            Self::DoubleIntensity => 0.13,
        }
    }

    pub fn sharpness_gain(self) -> f32 {
        match self {
            Self::Light => 0.01,
            Self::Normal => 0.03,
            Self::High => 0.05,
            Self::DoubleIntensity => 0.07,
        }
    }

    pub fn injury_risk_multiplier(self) -> f32 {
        match self {
            Self::Light => 0.55,
            Self::Normal => 1.00,
            Self::High => 1.55,
            Self::DoubleIntensity => 2.35,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TeamTrainingFocus {
    #[default]
    Balanced,
    Attacking,
    Defending,
    Tactical,
    Physical,
    Recovery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum IndividualFocus {
    #[default]
    Balanced,
    Finishing,
    Playmaking,
    Defending,
    AerialAndStrength,
    PaceAndStamina,
    Goalkeeping,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrainingSchedule {
    pub team_focus: TeamTrainingFocus,
    pub intensity: TrainingIntensity,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainingGainLog {
    pub date: String,
    pub player_id: String,
    pub player_name: String,
    pub attribute: String,
    pub new_value: u8,
}
