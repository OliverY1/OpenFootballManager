use crate::player_agent::MatchPlayer;
use crate::positioning::world_to_rel_x;
use ofm_core::{Player, TeamSide, Vec2, PITCH_LENGTH, PITCH_WIDTH};

/// Empirical 12x8 Expected Threat (xT) surface modeled on Karun Singh's published
/// European top-flight Markov transition values (x: own goal -> opponent goal, y: symmetrical).
#[rustfmt::skip]
const XT_GRID: [[f32; 12]; 8] = [
    [0.006, 0.008, 0.009, 0.011, 0.014, 0.017, 0.022, 0.029, 0.041, 0.059, 0.088, 0.095],
    [0.007, 0.009, 0.011, 0.013, 0.016, 0.021, 0.027, 0.036, 0.052, 0.078, 0.125, 0.155],
    [0.008, 0.010, 0.012, 0.015, 0.019, 0.024, 0.032, 0.045, 0.068, 0.112, 0.215, 0.305],
    [0.008, 0.010, 0.012, 0.016, 0.020, 0.026, 0.035, 0.050, 0.078, 0.135, 0.265, 0.415],
    [0.008, 0.010, 0.012, 0.016, 0.020, 0.026, 0.035, 0.050, 0.078, 0.135, 0.265, 0.415],
    [0.008, 0.010, 0.012, 0.015, 0.019, 0.024, 0.032, 0.045, 0.068, 0.112, 0.215, 0.305],
    [0.007, 0.009, 0.011, 0.013, 0.016, 0.021, 0.027, 0.036, 0.052, 0.078, 0.125, 0.155],
    [0.006, 0.008, 0.009, 0.011, 0.014, 0.017, 0.022, 0.029, 0.041, 0.059, 0.088, 0.095],
];

/// Bilinearly interpolated Expected Threat (`xT`) value at pitch world coordinate `pos`
/// from the attacking perspective of `team`.
pub fn expected_threat_at(pos: Vec2, team: TeamSide, second_half: bool) -> f32 {
    let rel_x = world_to_rel_x(pos.x, team, second_half).clamp(0.0, PITCH_LENGTH - 0.01);
    let y = pos.y.clamp(0.0, PITCH_WIDTH - 0.01);

    let fx = (rel_x / PITCH_LENGTH) * 11.0;
    let fy = (y / PITCH_WIDTH) * 7.0;
    let ix = (fx.floor() as usize).min(10);
    let iy = (fy.floor() as usize).min(6);
    let tx = fx - ix as f32;
    let ty = fy - iy as f32;

    let v00 = XT_GRID[iy][ix];
    let v10 = XT_GRID[iy][ix + 1];
    let v01 = XT_GRID[iy + 1][ix];
    let v11 = XT_GRID[iy + 1][ix + 1];

    let top = v00 + (v10 - v00) * tx;
    let bot = v01 + (v11 - v01) * tx;
    top + (bot - top) * ty
}

/// Estimates physical time (seconds) for player `p` to reach world point `target`,
/// accounting for reaction time (anticipation/decisions), inertial momentum (`vel`),
/// and current fatigued top sprint speed (`pace` + `stamina`).
#[inline]
pub fn time_to_intercept(p: &MatchPlayer, target: Vec2) -> f32 {
    let ant = Player::norm(p.player.mental.anticipation);
    let dec = Player::norm(p.player.mental.decisions);
    let reaction_time = 0.62 - (ant * 0.6 + dec * 0.4) * 0.28; // 0.34s .. 0.62s

    // After reaction time, player has drifted along current velocity
    let pos_after_react = p.pos + p.vel * reaction_time;
    let rem_dist = pos_after_react.distance(target);
    let max_spd = p.max_speed(false).max(4.5);
    reaction_time + rem_dist / max_spd
}

/// Spearman-inspired continuous Pitch Control model:
/// Returns probability in `[0.0, 1.0]` that `team` will control a ball arriving at
/// `target` in `ball_flight_time` seconds.
pub fn pitch_control_at(
    target: Vec2,
    team: TeamSide,
    players: &[MatchPlayer],
    ball_flight_time: f32,
) -> f32 {
    const SIGMA: f32 = 0.45; // time-to-intercept logistic uncertainty (seconds)
    let mut team_inf = 0.0_f32;
    let mut opp_inf = 0.0_f32;

    for p in players {
        if !p.is_on_pitch || p.sent_off {
            continue;
        }
        // Fast spatial cull: players > 32m away contribute negligibly
        if p.pos.distance_sq(target) > 1024.0 {
            continue;
        }
        let tti = time_to_intercept(p, target);
        let logit = ((ball_flight_time - tti) / SIGMA).clamp(-8.0, 8.0);
        let arrival_prob = 1.0 / (1.0 + (-logit).exp());
        // Goalkeepers have higher control reach near their own box
        let weight = if p.is_gk() { 1.15 } else { 1.0 };
        if p.team == team {
            team_inf += arrival_prob * weight;
        } else {
            opp_inf += arrival_prob * weight;
        }
    }

    let total = team_inf + opp_inf;
    if total < 1e-4 {
        0.5
    } else {
        (team_inf / total).clamp(0.02, 0.98)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xt_increases_toward_opponent_goal_and_center() {
        let own_half = expected_threat_at(Vec2::new(25.0, 34.0), TeamSide::Home, false);
        let midfield = expected_threat_at(Vec2::new(60.0, 34.0), TeamSide::Home, false);
        let wide_box = expected_threat_at(Vec2::new(96.0, 8.0), TeamSide::Home, false);
        let central_box = expected_threat_at(Vec2::new(96.0, 34.0), TeamSide::Home, false);
        assert!(own_half < midfield);
        assert!(midfield < wide_box);
        assert!(wide_box < central_box);
        assert!(central_box > 0.25);
    }
}
