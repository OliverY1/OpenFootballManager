use crate::{PlayerRole, TacticalSlot};
use ofm_core::Position;

pub struct FormationSlotDef {
    pub label: &'static str,
    pub position: Position,
    pub default_role: PlayerRole,
    pub base_x: f32,
    pub base_y: f32,
}

pub struct Formation {
    pub name: &'static str,
    pub slots: [FormationSlotDef; 11],
}

impl Formation {
    pub fn to_tactical_slots(&self) -> Vec<TacticalSlot> {
        self.slots
            .iter()
            .enumerate()
            .map(|(i, s)| TacticalSlot {
                slot_index: i,
                label: s.label.to_string(),
                position: s.position,
                role: s.default_role,
                base_x: s.base_x,
                base_y: s.base_y,
                oop_base_x: s.base_x,
                oop_base_y: s.base_y,
                player_id: None,
            })
            .collect()
    }

    pub fn available_names() -> &'static [&'static str] {
        &["4-3-3", "4-2-3-1", "4-4-2", "3-5-2", "4-1-4-1", "5-3-2", "3-4-3"]
    }

    pub fn by_name(name: &str) -> Option<Self> {
        match name {
            "4-3-3" => Some(Self::f433()),
            "4-2-3-1" => Some(Self::f4231()),
            "4-4-2" => Some(Self::f442()),
            "3-5-2" => Some(Self::f352()),
            "4-1-4-1" => Some(Self::f4141()),
            "5-3-2" => Some(Self::f532()),
            "3-4-3" => Some(Self::f343()),
            _ => None,
        }
    }

    pub fn f433() -> Self {
        Self {
            name: "4-3-3",
            slots: [
                FormationSlotDef { label: "GK", position: Position::GK, default_role: PlayerRole::SweeperKeeper, base_x: 0.05, base_y: 0.50 },
                FormationSlotDef { label: "LB", position: Position::LB, default_role: PlayerRole::FullBack, base_x: 0.25, base_y: 0.14 },
                FormationSlotDef { label: "LCB", position: Position::CB, default_role: PlayerRole::CentralDefender, base_x: 0.22, base_y: 0.37 },
                FormationSlotDef { label: "RCB", position: Position::CB, default_role: PlayerRole::BallPlayingDefender, base_x: 0.22, base_y: 0.63 },
                FormationSlotDef { label: "RB", position: Position::RB, default_role: PlayerRole::FullBack, base_x: 0.25, base_y: 0.86 },
                FormationSlotDef { label: "DM", position: Position::DM, default_role: PlayerRole::DeepLyingPlaymaker, base_x: 0.40, base_y: 0.50 },
                FormationSlotDef { label: "LCM", position: Position::CM, default_role: PlayerRole::BoxToBox, base_x: 0.52, base_y: 0.31 },
                FormationSlotDef { label: "RCM", position: Position::CM, default_role: PlayerRole::Mezzala, base_x: 0.52, base_y: 0.69 },
                FormationSlotDef { label: "LW", position: Position::LW, default_role: PlayerRole::InsideForward, base_x: 0.72, base_y: 0.17 },
                FormationSlotDef { label: "ST", position: Position::ST, default_role: PlayerRole::AdvancedForward, base_x: 0.78, base_y: 0.50 },
                FormationSlotDef { label: "RW", position: Position::RW, default_role: PlayerRole::Winger, base_x: 0.72, base_y: 0.83 },
            ],
        }
    }

    pub fn f4231() -> Self {
        Self {
            name: "4-2-3-1",
            slots: [
                FormationSlotDef { label: "GK", position: Position::GK, default_role: PlayerRole::Goalkeeper, base_x: 0.05, base_y: 0.50 },
                FormationSlotDef { label: "LB", position: Position::LB, default_role: PlayerRole::WingBack, base_x: 0.25, base_y: 0.14 },
                FormationSlotDef { label: "LCB", position: Position::CB, default_role: PlayerRole::CentralDefender, base_x: 0.22, base_y: 0.37 },
                FormationSlotDef { label: "RCB", position: Position::CB, default_role: PlayerRole::BallPlayingDefender, base_x: 0.22, base_y: 0.63 },
                FormationSlotDef { label: "RB", position: Position::RB, default_role: PlayerRole::FullBack, base_x: 0.25, base_y: 0.86 },
                FormationSlotDef { label: "LDM", position: Position::DM, default_role: PlayerRole::DefensiveMidfielder, base_x: 0.41, base_y: 0.37 },
                FormationSlotDef { label: "RDM", position: Position::CM, default_role: PlayerRole::DeepLyingPlaymaker, base_x: 0.41, base_y: 0.63 },
                FormationSlotDef { label: "LW", position: Position::LW, default_role: PlayerRole::InsideForward, base_x: 0.64, base_y: 0.18 },
                FormationSlotDef { label: "AM", position: Position::AM, default_role: PlayerRole::AttackingMidfielder, base_x: 0.63, base_y: 0.50 },
                FormationSlotDef { label: "RW", position: Position::RW, default_role: PlayerRole::Winger, base_x: 0.64, base_y: 0.82 },
                FormationSlotDef { label: "ST", position: Position::ST, default_role: PlayerRole::AdvancedForward, base_x: 0.79, base_y: 0.50 },
            ],
        }
    }

    pub fn f442() -> Self {
        Self {
            name: "4-4-2",
            slots: [
                FormationSlotDef { label: "GK", position: Position::GK, default_role: PlayerRole::Goalkeeper, base_x: 0.05, base_y: 0.50 },
                FormationSlotDef { label: "LB", position: Position::LB, default_role: PlayerRole::FullBack, base_x: 0.24, base_y: 0.14 },
                FormationSlotDef { label: "LCB", position: Position::CB, default_role: PlayerRole::CentralDefender, base_x: 0.22, base_y: 0.37 },
                FormationSlotDef { label: "RCB", position: Position::CB, default_role: PlayerRole::CentralDefender, base_x: 0.22, base_y: 0.63 },
                FormationSlotDef { label: "RB", position: Position::RB, default_role: PlayerRole::FullBack, base_x: 0.24, base_y: 0.86 },
                FormationSlotDef { label: "LM", position: Position::LM, default_role: PlayerRole::Winger, base_x: 0.50, base_y: 0.15 },
                FormationSlotDef { label: "LCM", position: Position::CM, default_role: PlayerRole::BoxToBox, base_x: 0.48, base_y: 0.38 },
                FormationSlotDef { label: "RCM", position: Position::CM, default_role: PlayerRole::CentralMidfielder, base_x: 0.48, base_y: 0.62 },
                FormationSlotDef { label: "RM", position: Position::RM, default_role: PlayerRole::Winger, base_x: 0.50, base_y: 0.85 },
                FormationSlotDef { label: "LST", position: Position::ST, default_role: PlayerRole::DeepLyingForward, base_x: 0.75, base_y: 0.38 },
                FormationSlotDef { label: "RST", position: Position::ST, default_role: PlayerRole::AdvancedForward, base_x: 0.77, base_y: 0.62 },
            ],
        }
    }

    pub fn f352() -> Self {
        Self {
            name: "3-5-2",
            slots: [
                FormationSlotDef { label: "GK", position: Position::GK, default_role: PlayerRole::SweeperKeeper, base_x: 0.05, base_y: 0.50 },
                FormationSlotDef { label: "LCB", position: Position::CB, default_role: PlayerRole::CentralDefender, base_x: 0.22, base_y: 0.27 },
                FormationSlotDef { label: "CCB", position: Position::CB, default_role: PlayerRole::BallPlayingDefender, base_x: 0.20, base_y: 0.50 },
                FormationSlotDef { label: "RCB", position: Position::CB, default_role: PlayerRole::CentralDefender, base_x: 0.22, base_y: 0.73 },
                FormationSlotDef { label: "LWB", position: Position::LWB, default_role: PlayerRole::WingBack, base_x: 0.44, base_y: 0.12 },
                FormationSlotDef { label: "DM", position: Position::DM, default_role: PlayerRole::DeepLyingPlaymaker, base_x: 0.40, base_y: 0.50 },
                FormationSlotDef { label: "LCM", position: Position::CM, default_role: PlayerRole::BoxToBox, base_x: 0.52, base_y: 0.34 },
                FormationSlotDef { label: "RCM", position: Position::CM, default_role: PlayerRole::Mezzala, base_x: 0.52, base_y: 0.66 },
                FormationSlotDef { label: "RWB", position: Position::RWB, default_role: PlayerRole::WingBack, base_x: 0.44, base_y: 0.88 },
                FormationSlotDef { label: "LST", position: Position::ST, default_role: PlayerRole::TargetForward, base_x: 0.76, base_y: 0.38 },
                FormationSlotDef { label: "RST", position: Position::ST, default_role: PlayerRole::AdvancedForward, base_x: 0.78, base_y: 0.62 },
            ],
        }
    }

    pub fn f4141() -> Self {
        Self {
            name: "4-1-4-1",
            slots: [
                FormationSlotDef { label: "GK", position: Position::GK, default_role: PlayerRole::Goalkeeper, base_x: 0.05, base_y: 0.50 },
                FormationSlotDef { label: "LB", position: Position::LB, default_role: PlayerRole::FullBack, base_x: 0.24, base_y: 0.14 },
                FormationSlotDef { label: "LCB", position: Position::CB, default_role: PlayerRole::CentralDefender, base_x: 0.21, base_y: 0.37 },
                FormationSlotDef { label: "RCB", position: Position::CB, default_role: PlayerRole::CentralDefender, base_x: 0.21, base_y: 0.63 },
                FormationSlotDef { label: "RB", position: Position::RB, default_role: PlayerRole::FullBack, base_x: 0.24, base_y: 0.86 },
                FormationSlotDef { label: "DM", position: Position::DM, default_role: PlayerRole::DefensiveMidfielder, base_x: 0.37, base_y: 0.50 },
                FormationSlotDef { label: "LM", position: Position::LM, default_role: PlayerRole::Winger, base_x: 0.56, base_y: 0.15 },
                FormationSlotDef { label: "LCM", position: Position::CM, default_role: PlayerRole::CentralMidfielder, base_x: 0.54, base_y: 0.38 },
                FormationSlotDef { label: "RCM", position: Position::CM, default_role: PlayerRole::BoxToBox, base_x: 0.54, base_y: 0.62 },
                FormationSlotDef { label: "RM", position: Position::RM, default_role: PlayerRole::Winger, base_x: 0.56, base_y: 0.85 },
                FormationSlotDef { label: "ST", position: Position::ST, default_role: PlayerRole::AdvancedForward, base_x: 0.78, base_y: 0.50 },
            ],
        }
    }

    pub fn f532() -> Self {
        Self {
            name: "5-3-2",
            slots: [
                FormationSlotDef { label: "GK", position: Position::GK, default_role: PlayerRole::Goalkeeper, base_x: 0.05, base_y: 0.50 },
                FormationSlotDef { label: "LWB", position: Position::LWB, default_role: PlayerRole::WingBack, base_x: 0.30, base_y: 0.12 },
                FormationSlotDef { label: "LCB", position: Position::CB, default_role: PlayerRole::CentralDefender, base_x: 0.21, base_y: 0.29 },
                FormationSlotDef { label: "CCB", position: Position::CB, default_role: PlayerRole::CentralDefender, base_x: 0.19, base_y: 0.50 },
                FormationSlotDef { label: "RCB", position: Position::CB, default_role: PlayerRole::CentralDefender, base_x: 0.21, base_y: 0.71 },
                FormationSlotDef { label: "RWB", position: Position::RWB, default_role: PlayerRole::WingBack, base_x: 0.30, base_y: 0.88 },
                FormationSlotDef { label: "LCM", position: Position::CM, default_role: PlayerRole::BoxToBox, base_x: 0.48, base_y: 0.31 },
                FormationSlotDef { label: "CM", position: Position::DM, default_role: PlayerRole::DeepLyingPlaymaker, base_x: 0.44, base_y: 0.50 },
                FormationSlotDef { label: "RCM", position: Position::CM, default_role: PlayerRole::BoxToBox, base_x: 0.48, base_y: 0.69 },
                FormationSlotDef { label: "LST", position: Position::ST, default_role: PlayerRole::DeepLyingForward, base_x: 0.74, base_y: 0.38 },
                FormationSlotDef { label: "RST", position: Position::ST, default_role: PlayerRole::AdvancedForward, base_x: 0.76, base_y: 0.62 },
            ],
        }
    }

    pub fn f343() -> Self {
        Self {
            name: "3-4-3",
            slots: [
                FormationSlotDef { label: "GK", position: Position::GK, default_role: PlayerRole::SweeperKeeper, base_x: 0.05, base_y: 0.50 },
                FormationSlotDef { label: "LCB", position: Position::CB, default_role: PlayerRole::BallPlayingDefender, base_x: 0.23, base_y: 0.27 },
                FormationSlotDef { label: "CCB", position: Position::CB, default_role: PlayerRole::CentralDefender, base_x: 0.21, base_y: 0.50 },
                FormationSlotDef { label: "RCB", position: Position::CB, default_role: PlayerRole::BallPlayingDefender, base_x: 0.23, base_y: 0.73 },
                FormationSlotDef { label: "LWB", position: Position::LWB, default_role: PlayerRole::WingBack, base_x: 0.46, base_y: 0.12 },
                FormationSlotDef { label: "LCM", position: Position::CM, default_role: PlayerRole::CentralMidfielder, base_x: 0.46, base_y: 0.39 },
                FormationSlotDef { label: "RCM", position: Position::CM, default_role: PlayerRole::BoxToBox, base_x: 0.46, base_y: 0.61 },
                FormationSlotDef { label: "RWB", position: Position::RWB, default_role: PlayerRole::WingBack, base_x: 0.46, base_y: 0.88 },
                FormationSlotDef { label: "LW", position: Position::LW, default_role: PlayerRole::InsideForward, base_x: 0.71, base_y: 0.22 },
                FormationSlotDef { label: "ST", position: Position::ST, default_role: PlayerRole::AdvancedForward, base_x: 0.78, base_y: 0.50 },
                FormationSlotDef { label: "RW", position: Position::RW, default_role: PlayerRole::InsideForward, base_x: 0.71, base_y: 0.78 },
            ],
        }
    }
}
