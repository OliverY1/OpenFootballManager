use crate::math::Vec2;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TeamSide {
    Home,
    Away,
}

impl TeamSide {
    #[inline]
    pub fn opposite(self) -> Self {
        match self {
            Self::Home => Self::Away,
            Self::Away => Self::Home,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShotType {
    Placed,
    Driven,
    Header,
    LongShot,
    Penalty,
    FreeKick,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShotContext {
    pub distance: f32,
    pub visible_angle: f32,
    pub shot_type: ShotType,
    pub pressure: f32,
    pub is_one_on_one: bool,
    pub is_counter: bool,
    pub is_set_piece: bool,
    pub on_target: bool,
    pub xg: f32,
    pub assist_player_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MatchEventKind {
    Kickoff,
    Pass {
        target_player_id: Option<String>,
        end_pos: Vec2,
        completed: bool,
        progressive: bool,
        key_pass: bool,
        is_through_ball: bool,
        is_cross: bool,
    },
    Dribble {
        successful: bool,
    },
    Tackle {
        opponent_id: Option<String>,
        won: bool,
    },
    Interception,
    Recovery,
    Clearance,
    Shot(ShotContext),
    Save {
        shot_xg: f32,
        parried: bool,
    },
    Block,
    PostHit,
    Goal {
        assist_player_id: Option<String>,
        xg: f32,
        is_penalty: bool,
        is_header: bool,
    },
    Foul {
        fouled_player_id: Option<String>,
    },
    YellowCard,
    RedCard {
        second_yellow: bool,
    },
    Offside,
    Corner,
    FreeKick {
        direct: bool,
    },
    ThrowIn,
    GoalKick,
    PenaltyAwarded,
    Substitution {
        player_in_id: String,
        player_in_name: String,
    },
    Injury {
        minor: bool,
    },
    HalfTime,
    FullTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchEvent {
    pub tick: u32,
    pub minute: u32,
    pub second: u32,
    pub team: TeamSide,
    pub player_id: Option<String>,
    pub player_name: Option<String>,
    pub position: Vec2,
    pub kind: MatchEventKind,
    pub commentary: String,
}
