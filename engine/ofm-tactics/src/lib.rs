pub mod formations;
pub mod instructions;
pub mod roles;

pub use formations::*;
pub use instructions::*;
pub use roles::*;

use ofm_core::{Player, Position};
use serde::{Deserialize, Serialize};

fn default_oop_coord() -> f32 {
    -1.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TacticalSlot {
    pub slot_index: usize,
    pub label: String,
    pub position: Position,
    pub role: PlayerRole,
    /// Normalized in-possession anchor coordinates: x in [0.0..1.0], y in [0.0..1.0].
    pub base_x: f32,
    pub base_y: f32,
    /// Normalized out-of-possession defensive anchor coordinates (for asymmetric shapes).
    #[serde(default = "default_oop_coord")]
    pub oop_base_x: f32,
    #[serde(default = "default_oop_coord")]
    pub oop_base_y: f32,
    pub player_id: Option<String>,
}

impl TacticalSlot {
    pub fn effective_oop_x(&self) -> f32 {
        if self.oop_base_x >= 0.0 {
            self.oop_base_x
        } else {
            self.base_x
        }
    }

    pub fn effective_oop_y(&self) -> f32 {
        if self.oop_base_y >= 0.0 {
            self.oop_base_y
        } else {
            self.base_y
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamTactics {
    pub formation_name: String,
    /// Optional separate Out-of-Possession defensive formation (e.g. attack 4-3-3, defend 4-4-2 or 5-3-2).
    #[serde(default)]
    pub oop_formation_name: Option<String>,
    pub slots: Vec<TacticalSlot>,
    pub substitutes: Vec<String>,
    pub instructions: TeamInstructions,
    #[serde(default)]
    pub opposition_instructions: OppositionInstructions,
    #[serde(default)]
    pub set_pieces: SetPieceInstructions,
}

impl TeamTactics {
    pub fn from_formation(name: &str) -> Self {
        let formation = Formation::by_name(name).unwrap_or_else(Formation::f433);
        Self {
            formation_name: formation.name.to_string(),
            oop_formation_name: None,
            slots: formation.to_tactical_slots(),
            substitutes: Vec::new(),
            instructions: TeamInstructions::default(),
            opposition_instructions: OppositionInstructions::default(),
            set_pieces: SetPieceInstructions::default(),
        }
    }

    /// Applies an optional separate out-of-possession defensive shape to the 11 slots.
    /// Passing `None` resets defensive anchors to mirror the in-possession formation.
    pub fn set_oop_formation(&mut self, oop_name: Option<&str>) {
        if let Some(name) = oop_name {
            if let Some(oop_form) = Formation::by_name(name) {
                self.oop_formation_name = Some(oop_form.name.to_string());
                for (slot, def_slot) in self.slots.iter_mut().zip(oop_form.slots.iter()) {
                    slot.oop_base_x = def_slot.base_x;
                    slot.oop_base_y = def_slot.base_y;
                }
                return;
            }
        }
        self.oop_formation_name = None;
        for slot in &mut self.slots {
            slot.oop_base_x = slot.base_x;
            slot.oop_base_y = slot.base_y;
        }
    }

    /// Assigns the best available 11 players + up to 7 substitutes from a club squad
    /// based on positional familiarity, current ability, and physical condition.
    pub fn auto_pick_lineup(&mut self, squad: &[Player]) {
        let mut available: Vec<&Player> = squad.iter().filter(|p| p.is_available()).collect();
        // Sort deterministically by ID first to break ties reproducibly
        available.sort_by(|a, b| a.id.cmp(&b.id));

        let mut used_ids: Vec<String> = Vec::with_capacity(18);

        for slot in &mut self.slots {
            let mut best: Option<(&Player, f32)> = None;
            for p in &available {
                if used_ids.contains(&p.id) {
                    continue;
                }
                let fam = p.position_familiarity(slot.position);
                let ca = p.current_ability() as f32 / 200.0;
                let cond = 0.55 + 0.45 * p.condition.clamp(0.0, 1.0);
                // Strongly protect GK slot for genuine goalkeepers
                let gk_penalty = if slot.position == Position::GK && p.position != Position::GK {
                    0.15
                } else if slot.position != Position::GK && p.position == Position::GK {
                    0.10
                } else {
                    1.0
                };
                let score = (fam * 0.55 + ca * 0.45) * cond * gk_penalty;
                if best.map(|(_, s)| score > s).unwrap_or(true) {
                    best = Some((p, score));
                }
            }
            if let Some((chosen, _)) = best {
                slot.player_id = Some(chosen.id.clone());
                used_ids.push(chosen.id.clone());
            } else {
                slot.player_id = None;
            }
        }

        // Pick up to 7 substitutes: ensure 1 backup GK if available, then best outfield players
        self.substitutes.clear();
        if let Some(backup_gk) = available
            .iter()
            .filter(|p| p.position == Position::GK && !used_ids.contains(&p.id))
            .max_by(|a, b| {
                a.current_ability()
                    .cmp(&b.current_ability())
                    .then_with(|| b.id.cmp(&a.id))
            })
        {
            self.substitutes.push(backup_gk.id.clone());
            used_ids.push(backup_gk.id.clone());
        }

        let mut remaining_outfield: Vec<&Player> = available
            .iter()
            .copied()
            .filter(|p| !used_ids.contains(&p.id) && p.position != Position::GK)
            .collect();
        let sort_bench = |a: &&Player, b: &&Player| {
            let sa = (a.current_ability() as f32) * (0.6 + 0.4 * a.condition);
            let sb = (b.current_ability() as f32) * (0.6 + 0.4 * b.condition);
            sb.partial_cmp(&sa)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.id.cmp(&b.id))
        };
        remaining_outfield.sort_by(sort_bench);

        for p in remaining_outfield
            .into_iter()
            .take(7_usize.saturating_sub(self.substitutes.len()))
        {
            self.substitutes.push(p.id.clone());
            used_ids.push(p.id.clone());
        }

        if self.substitutes.len() < 7 {
            let mut extra_gks: Vec<&Player> = available
                .into_iter()
                .filter(|p| !used_ids.contains(&p.id))
                .collect();
            extra_gks.sort_by(sort_bench);
            for p in extra_gks.into_iter().take(7 - self.substitutes.len()) {
                self.substitutes.push(p.id.clone());
            }
        }
    }
}
