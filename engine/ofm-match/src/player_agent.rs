use ofm_core::{wrap_angle, Player, Position, TeamSide, Vec2};
use ofm_tactics::PlayerRole;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerActionState {
    Idle,
    HoldingShape,
    MakingRun,
    Supporting,
    Pressing,
    Marking,
    ChasingBall,
    Dribbling,
    Passing,
    Shooting,
    Tackling,
    Goalkeeping,
    SentOff,
}

/// Live simulated agent representing one of the 22 players on the pitch.
#[derive(Debug, Clone)]
pub struct MatchPlayer {
    pub index: usize,
    pub team: TeamSide,
    pub slot_index: usize,
    pub player: Player,
    pub role: PlayerRole,
    pub base_x: f32, // normalized [0..1] in-possession
    pub base_y: f32, // normalized [0..1] in-possession
    pub oop_base_x: f32, // normalized [0..1] out-of-possession
    pub oop_base_y: f32, // normalized [0..1] out-of-possession

    // Continuous spatial kinematics
    pub pos: Vec2,
    pub vel: Vec2,
    pub facing: f32, // radians
    pub target_pos: Vec2,
    pub stamina: f32, // 0.0..=1.0

    // Decision & action state
    pub state: PlayerActionState,
    pub decision_cooldown: f32,
    pub control_grace: f32,
    pub tackle_cooldown: f32,
    pub dive_cooldown: f32,

    // Disciplinary & participation tracking
    pub yellow_cards: u8,
    pub sent_off: bool,
    pub started: bool,
    pub injured: bool,
    pub entered_minute: u32,
    pub exited_minute: Option<u32>,
    pub is_on_pitch: bool,

    // Off-the-ball run commitment
    pub active_run_target: Option<Vec2>,
    pub active_run_timer: f32,

    /// Pre-match form variance rolled deterministically from `personality.consistency`.
    /// Centered at 0.0 (typical range -0.14..+0.18; upper tail represents an inspired display).
    pub matchday_form: f32,
}

impl MatchPlayer {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        index: usize,
        team: TeamSide,
        slot_index: usize,
        player: Player,
        role: PlayerRole,
        base_x: f32,
        base_y: f32,
        initial_pos: Vec2,
    ) -> Self {
        let stamina = player.condition.clamp(0.45, 1.0);
        let facing = if team == TeamSide::Home {
            0.0
        } else {
            std::f32::consts::PI
        };
        Self {
            index,
            team,
            slot_index,
            player,
            role,
            base_x,
            base_y,
            oop_base_x: base_x,
            oop_base_y: base_y,
            pos: initial_pos,
            vel: Vec2::ZERO,
            facing,
            target_pos: initial_pos,
            stamina,
            state: PlayerActionState::HoldingShape,
            decision_cooldown: 0.0,
            control_grace: 0.0,
            tackle_cooldown: 0.0,
            dive_cooldown: 0.0,
            yellow_cards: 0,
            sent_off: false,
            started: true,
            injured: false,
            entered_minute: 0,
            exited_minute: None,
            is_on_pitch: true,
            active_run_target: None,
            active_run_timer: 0.0,
            matchday_form: 0.0,
        }
    }

    #[inline]
    pub fn is_gk(&self) -> bool {
        self.slot_index == 0 || matches!(self.role, PlayerRole::Goalkeeper | PlayerRole::SweeperKeeper)
    }

    #[inline]
    pub fn fatigue_factor(&self) -> f32 {
        0.72 + 0.28 * self.stamina.clamp(0.0, 1.0).sqrt()
    }

    /// Maximum sprint speed in m/s derived from Pace attribute and stamina.
    pub fn max_speed(&self, has_ball: bool) -> f32 {
        let base = 6.35 + Player::norm(self.player.physical.pace) * 3.05; // 6.35..9.40 m/s
        let dribble_factor = if has_ball {
            0.84 + Player::norm(self.player.technical.dribbling) * 0.10
        } else {
            1.0
        };
        base * self.fatigue_factor() * dribble_factor
    }

    /// Acceleration in m/s^2 derived from Acceleration attribute and stamina.
    pub fn max_acceleration(&self) -> f32 {
        let base = 3.1 + Player::norm(self.player.physical.acceleration) * 2.7; // 3.1..5.8 m/s^2
        base * self.fatigue_factor()
    }

    /// Turning agility in rad/s derived from Agility & Balance.
    pub fn turn_rate(&self) -> f32 {
        let agi = Player::norm(self.player.physical.agility);
        let bal = Player::norm(self.player.physical.balance);
        3.6 + (agi * 0.65 + bal * 0.35) * 4.2 // 3.6..7.8 rad/s
    }

    /// Effective technical composure accounting for fatigue and home/morale modifier.
    pub fn effective_composure(&self, home_bonus: f32) -> f32 {
        let base = Player::norm(self.player.mental.composure);
        let fatigue_pen = if self.stamina < 0.45 {
            (0.45 - self.stamina) * 0.35
        } else {
            0.0
        };
        (base + home_bonus + self.matchday_form * 0.70 - fatigue_pen).clamp(0.05, 1.0)
    }

    /// Move player continuously toward `target` with realistic acceleration,
    /// deceleration, turning inertia, and stamina expenditure.
    pub fn step_movement(
        &mut self,
        target: Vec2,
        urgency: f32, // 0.35 (jog) .. 1.0 (full sprint)
        has_ball: bool,
        pressing_stamina_mult: f32,
        dt: f32,
    ) {
        if self.sent_off || !self.is_on_pitch {
            self.vel = Vec2::ZERO;
            self.state = PlayerActionState::SentOff;
            return;
        }

        self.target_pos = target;
        self.decision_cooldown = (self.decision_cooldown - dt).max(0.0);
        self.control_grace = (self.control_grace - dt).max(0.0);
        self.tackle_cooldown = (self.tackle_cooldown - dt).max(0.0);
        self.dive_cooldown = (self.dive_cooldown - dt).max(0.0);
        if self.active_run_timer > 0.0 {
            self.active_run_timer = (self.active_run_timer - dt).max(0.0);
            if self.active_run_timer <= 0.0 {
                self.active_run_target = None;
            }
        }

        let to_target = target - self.pos;
        let dist = to_target.length();
        let max_spd = self.max_speed(has_ball) * urgency.clamp(0.25, 1.0);
        let max_acc = self.max_acceleration();

        // Smooth arrival deceleration curve within 2.5m of target
        let desired_speed = if dist < 0.25 {
            0.0
        } else if dist < 2.8 {
            max_spd * (dist / 2.8).sqrt()
        } else {
            max_spd
        };

        let desired_vel = if dist > 0.05 {
            to_target * (desired_speed / dist)
        } else {
            Vec2::ZERO
        };

        // Turning inertia: sharp direction changes cost momentum inversely with agility
        let cur_speed = self.vel.length();
        if desired_speed > 0.3 && cur_speed > 1.2 {
            let cur_dir = self.vel * (1.0 / cur_speed);
            let des_dir = to_target * (1.0 / dist);
            let alignment = cur_dir.dot(des_dir).clamp(-1.0, 1.0);
            if alignment < 0.4 {
                let agi = Player::norm(self.player.physical.agility);
                let brake = 1.0 - (0.4 - alignment) * (0.35 - agi * 0.18);
                self.vel = self.vel * brake.clamp(0.55, 1.0);
            }
        }

        let dv = desired_vel - self.vel;
        let dv_len = dv.length();
        let max_dv = max_acc * dt * if desired_speed < cur_speed { 1.45 } else { 1.0 };
        if dv_len > max_dv && dv_len > 1e-5 {
            self.vel += dv * (max_dv / dv_len);
        } else {
            self.vel = desired_vel;
        }

        // Clamp speed to physical maximum
        let new_speed = self.vel.length();
        let hard_max = self.max_speed(has_ball);
        if new_speed > hard_max {
            self.vel = self.vel * (hard_max / new_speed);
        }

        self.pos += self.vel * dt;
        self.pos = self.pos.clamp_to_pitch(0.5);

        // Smooth facing orientation update
        if new_speed > 0.35 {
            let desired_angle = self.vel.angle();
            let diff = wrap_angle(desired_angle - self.facing);
            let max_turn = self.turn_rate() * dt;
            self.facing = wrap_angle(self.facing + diff.clamp(-max_turn, max_turn));
        }

        // Stamina dynamics calibrated over 90 game minutes (15 real-time seconds/min = 1350s):
        // High-stamina (18) outfield player finishes around 60-72% stamina;
        // low-stamina (8) player in high press drops to 38-52% by minute 75 (triggering subs!).
        let speed_ratio = (new_speed / hard_max.max(1.0)).clamp(0.0, 1.0);
        let stam_attr = Player::norm(self.player.physical.stamina);
        let work_rate_cost = 0.85 + Player::norm(self.player.mental.work_rate) * 0.25;
        let gk_mult = if self.is_gk() { 0.20 } else { 1.0 };

        if speed_ratio > 0.20 {
            let base_drain = (0.000160 + 0.00080 * speed_ratio * speed_ratio)
                * (1.35 - stam_attr * 0.50)
                * work_rate_cost
                * pressing_stamina_mult
                * gk_mult;
            self.stamina = (self.stamina - base_drain * dt).clamp(0.18, 1.0);
        } else {
            // Mild aerobic recovery while standing/walking
            let rec = (0.000032 + stam_attr * 0.000036) * dt;
            // Recovery tops out at 95%, but never pulls a fresher player down to it (M13)
            self.stamina = self.stamina.max((self.stamina + rec).min(0.95));
        }
    }

    pub fn position(&self) -> Position {
        self.player.position
    }
}
