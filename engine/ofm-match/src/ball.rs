use ofm_core::{TeamSide, Vec2, Vec3, HALF_LENGTH, HALF_WIDTH};
use serde::{Deserialize, Serialize};

pub const GRAVITY: f32 = 9.81;
pub const GROUND_DECEL: f32 = 2.65; // m/s^2 grass rolling deceleration
pub const AIR_DRAG: f32 = 0.008; // realistic aerodynamic drag coefficient for a size-5 football
pub const MAGNUS_COEFF: f32 = 0.018; // lateral curve acceleration per (rad/s * m/s)
pub const SPIN_DECAY: f32 = 0.55; // spin attenuation per second
pub const BOUNCE_RESTITUTION: f32 = 0.54;
pub const BOUNCE_HORIZ_DAMP: f32 = 0.84;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FlightKind {
    Loose,
    GroundPass,
    ThroughBall,
    LoftedPass,
    Cross,
    Shot,
    Clearance,
}

/// Active pass or shot metadata tracked while the ball travels in space.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BallFlight {
    pub kind: FlightKind,
    pub kicker_index: usize,
    pub kicker_id: String,
    pub kicker_name: String,
    pub kicker_team: TeamSide,
    pub intended_receiver: Option<usize>,
    pub origin: Vec2,
    pub target: Vec2,
    pub is_set_piece: bool,
    pub is_counter: bool,
    pub shot_xg: f32,
    pub shot_on_target: bool,
    pub shot_is_header: bool,
    pub shot_is_penalty: bool,
    pub assist_player_id: Option<String>,
    pub offside_flagged_receivers: Vec<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ball {
    pub pos: Vec3,
    pub vel: Vec3,
    /// Lateral Magnus swerve spin in rad/s (curves whipped crosses, finesse shots & free kicks).
    pub spin: f32,
    /// Index into `MatchEngine::players` if someone currently controls the ball.
    pub owner: Option<usize>,
    pub last_touch_team: Option<TeamSide>,
    pub last_touch_player: Option<usize>,
    pub flight: Option<BallFlight>,
}

impl Default for Ball {
    fn default() -> Self {
        Self::at_center()
    }
}

impl Ball {
    pub fn at_center() -> Self {
        Self {
            pos: Vec3::new(HALF_LENGTH, HALF_WIDTH, 0.0),
            vel: Vec3::ZERO,
            spin: 0.0,
            owner: None,
            last_touch_team: None,
            last_touch_player: None,
            flight: None,
        }
    }

    pub fn place_at(&mut self, xy: Vec2) {
        self.pos = Vec3::new(xy.x, xy.y, 0.0);
        self.vel = Vec3::ZERO;
        self.spin = 0.0;
        self.owner = None;
        self.flight = None;
    }

    /// Advance free-moving 3D ball physics with default dry turf and calm wind.
    pub fn step_physics(&mut self, dt: f32) {
        self.step_physics_with_env(dt, GROUND_DECEL, Vec2::ZERO);
    }

    /// Advance free-moving 3D ball physics by `dt` seconds with pitch wetness friction & wind.
    pub fn step_physics_with_env(&mut self, dt: f32, ground_decel: f32, wind: Vec2) {
        if self.owner.is_some() {
            self.spin = 0.0;
            return;
        }

        let speed_3d = self.vel.speed_3d();
        if self.pos.z > 0.01 || self.vel.z > 0.01 {
            // Lateral Magnus force perpendicular to horizontal velocity: F_m ~ spin x v
            if self.spin.abs() > 0.05 {
                let ax_m = -self.vel.y * self.spin * MAGNUS_COEFF;
                let ay_m = self.vel.x * self.spin * MAGNUS_COEFF;
                self.vel.x += ax_m * dt;
                self.vel.y += ay_m * dt;
                self.spin *= (1.0 - SPIN_DECAY * dt).max(0.0);
            }

            // Aerodynamic wind drift on airborne balls
            if self.pos.z > 0.25 {
                let wind_coupling = 0.14;
                self.vel.x += (wind.x - self.vel.x * 0.05) * wind_coupling * dt;
                self.vel.y += (wind.y - self.vel.y * 0.05) * wind_coupling * dt;
            }

            // Airborne flight with gravity + aerodynamic drag
            let drag = (1.0 - AIR_DRAG * speed_3d * dt).max(0.65);
            self.vel.x *= drag;
            self.vel.y *= drag;
            self.vel.z = self.vel.z * drag - GRAVITY * dt;

            self.pos.x += self.vel.x * dt;
            self.pos.y += self.vel.y * dt;
            self.pos.z += self.vel.z * dt;

            if self.pos.z <= 0.0 {
                self.pos.z = 0.0;
                self.spin *= 0.45;
                if self.vel.z.abs() > 0.55 {
                    self.vel.z = -self.vel.z * BOUNCE_RESTITUTION;
                    self.vel.x *= BOUNCE_HORIZ_DAMP;
                    self.vel.y *= BOUNCE_HORIZ_DAMP;
                } else {
                    self.vel.z = 0.0;
                }
            }
        } else {
            // Ground rolling motion with pitch-wetness-dependent grass friction
            self.pos.z = 0.0;
            self.vel.z = 0.0;
            self.spin *= (1.0 - 2.5 * dt).max(0.0);
            let speed_2d = self.vel.speed_2d();
            if speed_2d > 0.05 {
                let new_speed = (speed_2d - ground_decel * dt).max(0.0);
                let scale = new_speed / speed_2d;
                self.vel.x *= scale;
                self.vel.y *= scale;
                self.pos.x += self.vel.x * dt;
                self.pos.y += self.vel.y * dt;
            } else {
                self.vel = Vec3::ZERO;
            }
        }
    }

    /// Computes launch velocity for a ground pass of distance `d` arriving at `arrival_speed`.
    pub fn ground_pass_velocity(from: Vec2, to: Vec2, arrival_speed: f32, max_speed: f32) -> Vec3 {
        let delta = to - from;
        let dist = delta.length().max(0.1);
        let dir = delta * (1.0 / dist);
        let speed = (arrival_speed * arrival_speed + 2.0 * GROUND_DECEL * dist)
            .sqrt()
            .clamp(7.0, max_speed);
        Vec3::new(dir.x * speed, dir.y * speed, 0.0)
    }

    /// Computes parabolic lofted trajectory velocity (for crosses, switches, clearances).
    pub fn lofted_velocity(from: Vec2, to: Vec2, apex_height: f32) -> Vec3 {
        let delta = to - from;
        let dist = delta.length().max(0.5);
        let dir = delta * (1.0 / dist);
        let apex = apex_height.clamp(2.2, 11.0);
        let vz = (2.0 * GRAVITY * apex).sqrt();
        let flight_time = (2.0 * vz / GRAVITY).max(0.45);
        // Compensate slightly for air drag during flight
        let horiz_speed = ((dist / flight_time) * 1.12).clamp(8.0, 29.0);
        Vec3::new(dir.x * horiz_speed, dir.y * horiz_speed, vz)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ground_ball_decelerates_to_rest() {
        let mut ball = Ball::at_center();
        ball.vel = Vec3::new(15.0, 0.0, 0.0);
        for _ in 0..80 {
            ball.step_physics(0.1);
        }
        assert!(ball.vel.speed_2d() < 0.1);
        assert!(ball.pos.x > HALF_LENGTH + 30.0 && ball.pos.x < HALF_LENGTH + 55.0);
    }

    #[test]
    fn lofted_ball_rises_and_bounces_on_turf() {
        let mut ball = Ball::at_center();
        ball.vel = Ball::lofted_velocity(Vec2::new(50.0, 34.0), Vec2::new(80.0, 34.0), 5.0);
        let mut max_z = 0.0_f32;
        for _ in 0..40 {
            ball.step_physics(0.1);
            max_z = max_z.max(ball.pos.z);
        }
        assert!(max_z > 3.5);
    }
}
