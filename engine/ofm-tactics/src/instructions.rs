use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mentality {
    VeryDefensive,
    Defensive,
    Balanced,
    Attacking,
    VeryAttacking,
}

impl Mentality {
    /// Returns [-1.0, +1.0] scale for tactical math.
    pub fn factor(self) -> f32 {
        match self {
            Self::VeryDefensive => -1.0,
            Self::Defensive => -0.5,
            Self::Balanced => 0.0,
            Self::Attacking => 0.5,
            Self::VeryAttacking => 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DefensiveLine {
    VeryLow,
    Low,
    Standard,
    High,
    VeryHigh,
}

impl DefensiveLine {
    /// Target out-of-possession backline X anchor (meters from own goal line).
    pub fn base_height_meters(self) -> f32 {
        match self {
            Self::VeryLow => 18.0,
            Self::Low => 25.0,
            Self::Standard => 33.0,
            Self::High => 42.0,
            Self::VeryHigh => 50.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PressingIntensity {
    LowBlock,
    MidBlock,
    Balanced,
    HighPress,
    Gegenpress,
}

impl PressingIntensity {
    /// Pressing trigger radius (meters) and engagement x-line (meters from own goal).
    pub fn trigger_distance(self) -> f32 {
        match self {
            Self::LowBlock => 9.5,
            Self::MidBlock => 13.0,
            Self::Balanced => 16.5,
            Self::HighPress => 22.0,
            Self::Gegenpress => 28.0,
        }
    }

    pub fn engagement_x(self) -> f32 {
        match self {
            Self::LowBlock => 38.0,
            Self::MidBlock => 54.0,
            Self::Balanced => 68.0,
            Self::HighPress => 86.0,
            Self::Gegenpress => 98.0,
        }
    }

    pub fn secondary_presser_enabled(self) -> bool {
        matches!(self, Self::HighPress | Self::Gegenpress)
    }

    pub fn stamina_cost_multiplier(self) -> f32 {
        match self {
            Self::LowBlock => 0.85,
            Self::MidBlock => 0.94,
            Self::Balanced => 1.0,
            Self::HighPress => 1.15,
            Self::Gegenpress => 1.30,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayingWidth {
    Narrow,
    Standard,
    Wide,
}

impl PlayingWidth {
    pub fn width_multiplier(self) -> f32 {
        match self {
            Self::Narrow => 0.78,
            Self::Standard => 1.0,
            Self::Wide => 1.18,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PassingDirectness {
    Short,
    Balanced,
    Direct,
}

impl PassingDirectness {
    /// Ideal preferred pass length (meters) used in pass utility evaluation.
    pub fn preferred_distance(self) -> f32 {
        match self {
            Self::Short => 11.0,
            Self::Balanced => 20.0,
            Self::Direct => 35.0,
        }
    }

    /// Bonus weight on forward progression vs retention safety.
    pub fn progression_weight(self) -> f32 {
        match self {
            Self::Short => 0.65,
            Self::Balanced => 1.0,
            Self::Direct => 1.48,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tempo {
    Slow,
    Standard,
    High,
}

impl Tempo {
    /// Decision interval multiplier (smaller = faster ball circulation).
    pub fn decision_interval_mult(self) -> f32 {
        match self {
            Self::Slow => 1.32,
            Self::Standard => 1.0,
            Self::High => 0.72,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CornerRoutine {
    #[default]
    Mixed,
    NearPost,
    FarPost,
    ShortCorner,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum FreeKickRoutine {
    #[default]
    DirectOrCross,
    ShortBuildUp,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SetPieceInstructions {
    #[serde(default)]
    pub attacking_corners: CornerRoutine,
    #[serde(default)]
    pub attacking_free_kicks: FreeKickRoutine,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OppositionInstructions {
    #[serde(default)]
    pub tight_mark_strikers: bool,
    #[serde(default)]
    pub press_playmakers: bool,
    #[serde(default)]
    pub show_onto_weaker_foot: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamInstructions {
    pub mentality: Mentality,
    pub defensive_line: DefensiveLine,
    pub pressing_intensity: PressingIntensity,
    pub playing_width: PlayingWidth,
    pub passing_directness: PassingDirectness,
    pub tempo: Tempo,
    pub counter_attack: bool,
    pub play_out_from_back: bool,
    pub offside_trap: bool,
}

impl Default for TeamInstructions {
    fn default() -> Self {
        Self {
            mentality: Mentality::Balanced,
            defensive_line: DefensiveLine::Standard,
            pressing_intensity: PressingIntensity::Balanced,
            playing_width: PlayingWidth::Standard,
            passing_directness: PassingDirectness::Balanced,
            tempo: Tempo::Standard,
            counter_attack: false,
            play_out_from_back: true,
            offside_trap: false,
        }
    }
}
