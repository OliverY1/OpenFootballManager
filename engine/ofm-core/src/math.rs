use serde::{Deserialize, Serialize};
use std::ops::{Add, AddAssign, Mul, Sub, SubAssign};

/// Standard FIFA pitch dimensions in meters.
pub const PITCH_LENGTH: f32 = 105.0;
pub const PITCH_WIDTH: f32 = 68.0;
pub const HALF_LENGTH: f32 = PITCH_LENGTH * 0.5;
pub const HALF_WIDTH: f32 = PITCH_WIDTH * 0.5;

pub const GOAL_WIDTH: f32 = 7.32;
pub const GOAL_HEIGHT: f32 = 2.44;
pub const GOAL_Y_MIN: f32 = HALF_WIDTH - GOAL_WIDTH * 0.5; // 30.34
pub const GOAL_Y_MAX: f32 = HALF_WIDTH + GOAL_WIDTH * 0.5; // 37.66

pub const PENALTY_AREA_LENGTH: f32 = 16.5;
pub const PENALTY_AREA_WIDTH: f32 = 40.32;
pub const PENALTY_AREA_Y_MIN: f32 = HALF_WIDTH - PENALTY_AREA_WIDTH * 0.5; // 13.84
pub const PENALTY_AREA_Y_MAX: f32 = HALF_WIDTH + PENALTY_AREA_WIDTH * 0.5; // 54.16
pub const PENALTY_SPOT_DIST: f32 = 11.0;

pub const SIX_YARD_LENGTH: f32 = 5.5;
pub const SIX_YARD_WIDTH: f32 = 18.32;
pub const SIX_YARD_Y_MIN: f32 = HALF_WIDTH - SIX_YARD_WIDTH * 0.5;
pub const SIX_YARD_Y_MAX: f32 = HALF_WIDTH + SIX_YARD_WIDTH * 0.5;

pub const CENTER_CIRCLE_RADIUS: f32 = 9.15;

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    #[inline]
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    #[inline]
    pub fn from_angle(rad: f32) -> Self {
        Self {
            x: rad.cos(),
            y: rad.sin(),
        }
    }

    #[inline]
    pub fn length_sq(self) -> f32 {
        self.x * self.x + self.y * self.y
    }

    #[inline]
    pub fn length(self) -> f32 {
        self.length_sq().sqrt()
    }

    #[inline]
    pub fn distance(self, other: Self) -> f32 {
        (self - other).length()
    }

    #[inline]
    pub fn distance_sq(self, other: Self) -> f32 {
        (self - other).length_sq()
    }

    #[inline]
    pub fn normalized(self) -> Self {
        let len = self.length();
        if len > 1e-6 {
            Self {
                x: self.x / len,
                y: self.y / len,
            }
        } else {
            Self::ZERO
        }
    }

    #[inline]
    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y
    }

    #[inline]
    pub fn angle(self) -> f32 {
        self.y.atan2(self.x)
    }

    #[inline]
    pub fn clamp_to_pitch(self, margin: f32) -> Self {
        Self {
            x: self.x.clamp(margin, PITCH_LENGTH - margin),
            y: self.y.clamp(margin, PITCH_WIDTH - margin),
        }
    }

    #[inline]
    pub fn lerp(self, other: Self, t: f32) -> Self {
        Self {
            x: self.x + (other.x - self.x) * t,
            y: self.y + (other.y - self.y) * t,
        }
    }

    /// Shortest perpendicular distance from point `self` to segment `a -> b`,
    /// along with the projection parameter `t` in `[0, 1]`.
    pub fn distance_to_segment(self, a: Self, b: Self) -> (f32, f32) {
        let ab = b - a;
        let len_sq = ab.length_sq();
        if len_sq < 1e-6 {
            return (self.distance(a), 0.0);
        }
        let t = ((self - a).dot(ab) / len_sq).clamp(0.0, 1.0);
        let proj = a + ab * t;
        (self.distance(proj), t)
    }
}

impl Add for Vec2 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl AddAssign for Vec2 {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl Sub for Vec2 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl SubAssign for Vec2 {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl Mul<f32> for Vec2 {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: f32) -> Self {
        Self::new(self.x * rhs, self.y * rhs)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    #[inline]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    #[inline]
    pub fn xy(self) -> Vec2 {
        Vec2::new(self.x, self.y)
    }

    #[inline]
    pub fn speed_2d(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    #[inline]
    pub fn speed_3d(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
}

/// Computes the visible angle (in radians) subtended by the goal mouth from a shot point.
pub fn visible_goal_angle(pos: Vec2, goal_x: f32) -> f32 {
    let post_top = Vec2::new(goal_x, GOAL_Y_MIN) - pos;
    let post_bot = Vec2::new(goal_x, GOAL_Y_MAX) - pos;
    let denom = post_top.length() * post_bot.length();
    if denom < 1e-5 {
        return std::f32::consts::PI;
    }
    let cos_theta = (post_top.dot(post_bot) / denom).clamp(-1.0, 1.0);
    cos_theta.acos()
}

/// Wrap angle difference into [-PI, PI].
pub fn wrap_angle(mut angle: f32) -> f32 {
    while angle > std::f32::consts::PI {
        angle -= std::f32::consts::TAU;
    }
    while angle < -std::f32::consts::PI {
        angle += std::f32::consts::TAU;
    }
    angle
}

/// Check if a coordinate lies inside the penalty area of the goal at `goal_x` (0.0 or 105.0).
pub fn is_in_penalty_area(pos: Vec2, goal_x: f32) -> bool {
    let in_y = pos.y >= PENALTY_AREA_Y_MIN && pos.y <= PENALTY_AREA_Y_MAX;
    if !in_y {
        return false;
    }
    if goal_x < HALF_LENGTH {
        pos.x >= 0.0 && pos.x <= PENALTY_AREA_LENGTH
    } else {
        pos.x >= PITCH_LENGTH - PENALTY_AREA_LENGTH && pos.x <= PITCH_LENGTH
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goal_angle_decreases_with_distance_and_wider_angle() {
        let central_close = visible_goal_angle(Vec2::new(94.0, HALF_WIDTH), PITCH_LENGTH);
        let central_far = visible_goal_angle(Vec2::new(75.0, HALF_WIDTH), PITCH_LENGTH);
        let wide_close = visible_goal_angle(Vec2::new(94.0, 16.0), PITCH_LENGTH);
        assert!(central_close > central_far);
        assert!(central_close > wide_close);
    }

    #[test]
    fn segment_distance_works() {
        let (dist, t) =
            Vec2::new(5.0, 3.0).distance_to_segment(Vec2::new(0.0, 0.0), Vec2::new(10.0, 0.0));
        assert!((dist - 3.0).abs() < 1e-5);
        assert!((t - 0.5).abs() < 1e-5);
    }
}
