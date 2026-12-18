use crate::ball::{Ball, BallFlight, FlightKind};
use crate::player_agent::{MatchPlayer, PlayerActionState};
use crate::positioning::{attacking_goal_x, offside_line_rel_x, world_to_rel_x};
use crate::spatial::{expected_threat_at, pitch_control_at};
use ofm_analytics::{compute_shot_xg, XgInput};
use ofm_core::{
    DeterministicRng, MatchEvent, MatchEventKind, Player, PreferredFoot, ShotContext, ShotType,
    TeamSide, Vec2, Vec3, GOAL_HEIGHT, GOAL_Y_MAX, GOAL_Y_MIN, HALF_WIDTH, PITCH_LENGTH,
    PITCH_WIDTH,
};
use ofm_tactics::TeamInstructions;

/// Computes defensive pressure index [0.0..1.5] on a player from nearby opponents.
pub fn compute_defensive_pressure(
    pos: Vec2,
    team: TeamSide,
    target_goal_x: f32,
    players: &[MatchPlayer],
) -> f32 {
    let goal_dir = (Vec2::new(target_goal_x, HALF_WIDTH) - pos).normalized();
    let mut pressure = 0.0_f32;
    for opp in players {
        if opp.team == team || !opp.is_on_pitch || opp.sent_off || opp.is_gk() {
            continue;
        }
        let d = opp.pos.distance(pos);
        if d < 5.5 {
            let to_opp = (opp.pos - pos).normalized();
            let in_front = if to_opp.dot(goal_dir) > 0.2 { 1.35 } else { 0.75 };
            pressure += ((5.5 - d) / 5.5) * in_front;
        }
    }
    pressure.clamp(0.0, 1.5)
}

/// Checks if a shooter has a clear 1v1 against the goalkeeper (no outfield defender closer to goal in cone).
pub fn is_one_on_one(
    pos: Vec2,
    team: TeamSide,
    target_goal_x: f32,
    players: &[MatchPlayer],
) -> bool {
    let goal_center = Vec2::new(target_goal_x, HALF_WIDTH);
    let dist_to_goal = pos.distance(goal_center);
    if dist_to_goal > 22.0 {
        return false;
    }
    for opp in players {
        if opp.team == team || !opp.is_on_pitch || opp.sent_off || opp.is_gk() {
            continue;
        }
        let (perp, t) = opp.pos.distance_to_segment(pos, goal_center);
        if t > 0.05 && t < 0.95 && perp < 4.5 {
            return false;
        }
    }
    true
}

/// Evaluates whether a pass lane `from -> to` is unobstructed by opposing players.
/// Returns minimum clearance distance in meters.
pub fn pass_lane_clearance(
    from: Vec2,
    to: Vec2,
    team: TeamSide,
    players: &[MatchPlayer],
) -> f32 {
    let mut min_dist = 100.0_f32;
    for opp in players {
        if opp.team == team || !opp.is_on_pitch || opp.sent_off {
            continue;
        }
        let (perp, t) = opp.pos.distance_to_segment(from, to);
        if t > 0.08 && t < 0.96 {
            // Adjust for opponent's anticipation/interception reach
            let effective = perp - Player::norm(opp.player.mental.anticipation) * 0.45;
            min_dist = min_dist.min(effective);
        }
    }
    min_dist
}

pub enum CarrierAction {
    Shoot {
        shot_type: ShotType,
    },
    Pass {
        receiver_idx: usize,
        kind: FlightKind,
        aim_point: Vec2,
    },
    Dribble {
        target: Vec2,
    },
    Clear,
}

/// Utility-based decision engine for the player currently controlling the ball.
/// Every attribute (vision, decisions, finishing, passing, dribbling, composure)
/// and every tactical instruction directly shapes the selected action.
pub fn choose_ball_carrier_action(
    carrier_idx: usize,
    players: &[MatchPlayer],
    instructions: &TeamInstructions,
    second_half: bool,
    is_counter: bool,
    home_bonus: f32,
    rng: &mut DeterministicRng,
) -> CarrierAction {
    let carrier = &players[carrier_idx];
    let team = carrier.team;
    let beh = carrier.role.behavior();
    let goal_x = attacking_goal_x(team, second_half);
    let goal_center = Vec2::new(goal_x, HALF_WIDTH);
    let dist_to_goal = carrier.pos.distance(goal_center);
    let rel_x = world_to_rel_x(carrier.pos.x, team, second_half);
    let pressure = compute_defensive_pressure(carrier.pos, team, goal_x, players);

    // Goalkeeper distribution: never shoot; pass short if PlayOutFromBack or punt long
    if carrier.is_gk() {
        return choose_gk_distribution(carrier_idx, players, instructions, second_half, rng);
    }

    let decisions = Player::norm(carrier.player.mental.decisions);
    let vision = Player::norm(carrier.player.mental.vision);
    let finishing = Player::norm(carrier.player.technical.finishing);
    let long_shots = Player::norm(carrier.player.technical.long_shots);
    let dribbling = Player::norm(carrier.player.technical.dribbling);
    let crossing = Player::norm(carrier.player.technical.crossing);
    let mentality = instructions.mentality.factor();

    // 1. Evaluate SHOOTING utility (realistic mix of box chances & selective edge-of-box efforts)
    let mut best_shoot_score = -10.0_f32;
    let mut chosen_shot_type = ShotType::Driven;
    if dist_to_goal < 28.0 && rel_x > 69.0 {
        let one_v_one = is_one_on_one(carrier.pos, team, goal_x, players);
        let shot_type = if dist_to_goal > 18.5 {
            ShotType::LongShot
        } else if one_v_one || finishing > 0.65 {
            ShotType::Placed
        } else {
            ShotType::Driven
        };
        let (xg, _, angle) = compute_shot_xg(XgInput {
            shot_pos: carrier.pos,
            target_goal_x: goal_x,
            shot_type,
            defensive_pressure: pressure,
            is_one_on_one: one_v_one,
            is_counter_attack: is_counter,
            is_set_piece: false,
        });

        let skill = if dist_to_goal > 18.5 {
            long_shots
        } else {
            finishing
        };
        let min_viable_xg = 0.055;
        if xg >= min_viable_xg && angle > 0.18 {
            best_shoot_score = 2.38
                + xg * 5.2
                + beh.shoot_tendency * 0.55
                + skill * 0.72
                + mentality * 0.28
                + if one_v_one { 1.15 } else { 0.0 }
                - if dist_to_goal > 19.5 { 0.46 } else { 0.0 }
                - pressure * 0.46;
            chosen_shot_type = shot_type;
        }
    }

    // 2. Evaluate PASSING / THROUGH-BALL / CROSSING options
    let mut best_pass: Option<(usize, FlightKind, Vec2, f32)> = None;
    let pref_dist = instructions.passing_directness.preferred_distance();
    let prog_weight = instructions.passing_directness.progression_weight();
    let opp_offside = offside_line_rel_x(players, team, second_half);

    // Vision governs how far downfield a player can accurately spot complex passes
    let max_vision_range = 24.0 + vision * 38.0;

    for mate in players {
        if mate.team != team || mate.index == carrier_idx || !mate.is_on_pitch || mate.sent_off {
            continue;
        }
        let dist = carrier.pos.distance(mate.pos);
        if dist < 4.5 || dist > max_vision_range {
            continue;
        }
        // Avoid passing back to GK unless under pressure in defensive half
        if mate.is_gk() && (rel_x > 42.0 || pressure < 0.25) {
            continue;
        }

        let mate_rel_x = world_to_rel_x(mate.pos.x, team, second_half);
        // Smart passers check if teammate is clearly offside
        let clearly_offside = mate_rel_x > opp_offside - 0.6 && mate_rel_x > rel_x + 0.5 && mate_rel_x > 52.5;
        if clearly_offside && rng.chance(0.91 + decisions * 0.08) {
            continue;
        }

        let clearance = pass_lane_clearance(carrier.pos, mate.pos, team, players);
        let mate_pressure = compute_defensive_pressure(mate.pos, team, goal_x, players);

        // Determine pass type: Cross, Through Ball, Lofted Switch, or Ground Pass
        let in_crossing_zone = rel_x > 78.0
            && (carrier.pos.y < 16.5 || carrier.pos.y > PITCH_WIDTH - 16.5)
            && mate_rel_x > 85.0
            && (mate.pos.y - HALF_WIDTH).abs() < 15.0;

        let mut kind = FlightKind::GroundPass;
        let mut aim_point = mate.pos + mate.vel * (dist / 22.0).min(0.55);

        if in_crossing_zone {
            kind = FlightKind::Cross;
            aim_point = (mate.pos + mate.vel * 0.45).clamp_to_pitch(2.0);
        } else if mate_rel_x > rel_x + 8.0
            && mate_rel_x > 60.0
            && mate.pos.distance(goal_center) < dist_to_goal - 6.0
            && mate.role.behavior().run_in_behind > 0.55
            && dist > 12.0
            && dist < 38.0
        {
            // Through ball into space ahead of runner!
            let lead_x = if goal_x > 50.0 { 5.0 } else { -5.0 };
            let lead = Vec2::new(mate.pos.x + lead_x, mate.pos.y + mate.vel.y * 0.5).clamp_to_pitch(3.0);
            if pass_lane_clearance(carrier.pos, lead, team, players) > 1.8 {
                kind = FlightKind::ThroughBall;
                aim_point = lead;
            }
        } else if dist > 26.0 && (clearance < 2.6 || matches!(instructions.passing_directness, ofm_tactics::PassingDirectness::Direct)) {
            kind = FlightKind::LoftedPass;
        }

        let effective_clearance = if matches!(kind, FlightKind::LoftedPass | FlightKind::Cross) {
            clearance.max(4.0)
        } else {
            clearance
        };

        if effective_clearance < 1.35 {
            continue; // Blocked lane
        }

        // Utility scoring — v2 uses Spearman Pitch Control & Expected Threat (xT) gain!
        let est_flight_t = (dist / 19.0).clamp(0.25, 2.2);
        let target_pc = pitch_control_at(aim_point, team, players, est_flight_t);
        let cur_xt = expected_threat_at(carrier.pos, team, second_half);
        let target_xt = expected_threat_at(aim_point, team, second_half);
        let xt_gain = (target_xt - cur_xt) * 2.2; // balanced reward for genuine threat creation

        let gain_x = (mate_rel_x - rel_x) / 30.0;
        let dist_penalty = ((dist - pref_dist).abs() / 22.0) * 0.72;
        let safety_score = (effective_clearance.min(5.0) / 5.0) * 0.85
            + (target_pc - 0.45) * 1.35
            - mate_pressure * 0.32;
        let progression_score = gain_x * (1.30 * prog_weight + mentality * 0.34 + beh.pass_risk * 0.30)
            + xt_gain * (1.35 + vision * 0.52) * target_pc;

        let mut score = 1.48 + safety_score + progression_score - dist_penalty;

        if matches!(kind, FlightKind::Cross) {
            score += 0.55 + beh.cross_tendency * 0.60 + crossing * 0.35;
        }
        if matches!(kind, FlightKind::ThroughBall) {
            score += 0.52 + vision * 0.45 + if is_counter { 0.50 } else { 0.0 };
        }
        // Extra reward for feeding a free teammate in the final third / box
        if mate_rel_x > 82.0 && mate_pressure < 0.40 {
            score += 0.52;
        }
        // Discourage excessive unpressured backwards recycling
        if gain_x < -0.15 && pressure < 0.30 {
            score -= 0.45;
        }
        // Noise inversely proportional to Decisions attribute (smarter players pick optimal passes)
        let noise = rng.normal_clamped(0.0, 0.30 - decisions * 0.18, -0.5, 0.5);
        score += noise + home_bonus * 0.15;

        if best_pass.as_ref().map(|b| score > b.3).unwrap_or(true) {
            best_pass = Some((mate.index, kind, aim_point, score));
        }
    }

    // 3. Evaluate DRIBBLING / CARRYING forward
    let to_goal = (goal_center - carrier.pos).normalized();
    // Inside forwards cut diagonally inward; wingers drive down flank
    let mut dribble_dir = to_goal;
    if beh.in_poss_inward_shift > 5.0 && rel_x > 65.0 {
        let inward = Vec2::new(to_goal.x, (HALF_WIDTH - carrier.pos.y).signum() * 0.55).normalized();
        dribble_dir = to_goal.lerp(inward, 0.45).normalized();
    } else if beh.in_poss_inward_shift < -3.0 && rel_x < 86.0 {
        let flank_y = if carrier.pos.y < HALF_WIDTH { -0.35 } else { 0.35 };
        dribble_dir = Vec2::new(to_goal.x, flank_y).normalized();
    }

    let dribble_probe = (carrier.pos + dribble_dir * 8.0).clamp_to_pitch(2.0);
    let space_ahead = pass_lane_clearance(carrier.pos, dribble_probe, team, players);
    let dribble_pc = pitch_control_at(dribble_probe, team, players, 0.9);
    let dribble_xt_gain = (expected_threat_at(dribble_probe, team, second_half)
        - expected_threat_at(carrier.pos, team, second_half))
        * 3.2;
    let dribble_score = 0.95
        + (space_ahead.min(6.0) / 6.0) * 0.55
        + (dribble_pc - 0.45) * 0.85
        + dribble_xt_gain
        + dribbling * 0.45
        + beh.dribble_tendency * 0.40
        + if is_counter { 0.35 } else { 0.0 }
        - pressure * 1.35
        + rng.normal_clamped(0.0, 0.20, -0.30, 0.30);

    // 4. Defensive / Emergency Clearance in own defensive third or penalty box under pressure
    let pass_score_est = best_pass.as_ref().map(|b| b.3).unwrap_or(-10.0);
    let in_danger_zone = rel_x < 22.0 && (carrier.pos.y - HALF_WIDTH).abs() < 22.0;
    if (rel_x < 30.0 && pressure > 0.54 && pass_score_est < 1.42)
        || (in_danger_zone && pressure > 0.42 && pass_score_est < 1.55)
    {
        return CarrierAction::Clear;
    }

    // Choose highest-utility action
    let pass_score = best_pass.as_ref().map(|b| b.3).unwrap_or(-10.0);
    if best_shoot_score >= pass_score && best_shoot_score >= dribble_score {
        CarrierAction::Shoot {
            shot_type: chosen_shot_type,
        }
    } else if pass_score >= dribble_score {
        let (idx, kind, aim, _) = best_pass.unwrap();
        CarrierAction::Pass {
            receiver_idx: idx,
            kind,
            aim_point: aim,
        }
    } else {
        CarrierAction::Dribble {
            target: dribble_probe,
        }
    }
}

fn choose_gk_distribution(
    gk_idx: usize,
    players: &[MatchPlayer],
    instructions: &TeamInstructions,
    second_half: bool,
    rng: &mut DeterministicRng,
) -> CarrierAction {
    let gk = &players[gk_idx];
    let team = gk.team;

    if instructions.play_out_from_back {
        // Look for an open short defender or DM
        let mut best_short: Option<(usize, f32)> = None;
        for mate in players {
            if mate.team != team || mate.index == gk_idx || !mate.is_on_pitch || mate.sent_off {
                continue;
            }
            let d = gk.pos.distance(mate.pos);
            if d < 10.0 || d > 32.0 {
                continue;
            }
            let clear = pass_lane_clearance(gk.pos, mate.pos, team, players);
            if clear > 2.4 {
                let score = clear - d * 0.05;
                if best_short.map(|(_, s)| score > s).unwrap_or(true) {
                    best_short = Some((mate.index, score));
                }
            }
        }
        if let Some((idx, _)) = best_short {
            return CarrierAction::Pass {
                receiver_idx: idx,
                kind: FlightKind::GroundPass,
                aim_point: players[idx].pos,
            };
        }
    }

    // Otherwise loft long distribution toward midfield/striker
    let mut best_long: Option<(usize, f32)> = None;
    for mate in players {
        if mate.team != team || mate.index == gk_idx || !mate.is_on_pitch || mate.sent_off {
            continue;
        }
        let rel_x = world_to_rel_x(mate.pos.x, team, second_half);
        if rel_x > 42.0 && rel_x < 78.0 {
            let score = Player::norm(mate.player.technical.heading)
                + Player::norm(mate.player.physical.strength)
                + rng.range_f32(0.0, 0.5);
            if best_long.map(|(_, s)| score > s).unwrap_or(true) {
                best_long = Some((mate.index, score));
            }
        }
    }

    if let Some((idx, _)) = best_long {
        CarrierAction::Pass {
            receiver_idx: idx,
            kind: FlightKind::LoftedPass,
            aim_point: players[idx].pos,
        }
    } else {
        CarrierAction::Clear
    }
}

/// Teammates of `kicker_idx` standing in an offside position at the instant the ball is played:
/// in the opponents' half, beyond both the ball and the second-last defender.
pub fn offside_positioned_teammates(kicker_idx: usize, players: &[MatchPlayer], second_half: bool) -> Vec<usize> {
    let team = players[kicker_idx].team;
    let offside_line = offside_line_rel_x(players, team, second_half);
    let ball_rel_x = world_to_rel_x(players[kicker_idx].pos.x, team, second_half);
    let threshold = offside_line.max(ball_rel_x).max(52.5);
    players
        .iter()
        .filter(|m| {
            m.team == team
                && m.index != kicker_idx
                && m.is_on_pitch
                && !m.sent_off
                && world_to_rel_x(m.pos.x, team, second_half) > threshold + 0.15
        })
        .map(|m| m.index)
        .collect()
}

/// Executes a kick for a pass, through ball, or cross and sets ball flight state + offside flags.
#[allow(clippy::too_many_arguments)]
pub fn execute_pass(
    kicker_idx: usize,
    receiver_idx: usize,
    kind: FlightKind,
    aim_point: Vec2,
    is_set_piece: bool,
    is_counter: bool,
    players: &mut [MatchPlayer],
    ball: &mut Ball,
    second_half: bool,
    home_bonus: f32,
    rng: &mut DeterministicRng,
) {
    let team = players[kicker_idx].team;
    let kicker_pos = players[kicker_idx].pos;
    let kicker_id = players[kicker_idx].player.id.clone();
    let kicker_name = players[kicker_idx].player.name.clone();
    let goal_x = attacking_goal_x(team, second_half);
    let pressure = compute_defensive_pressure(kicker_pos, team, goal_x, players);

    // Record teammates who are in an offside position at the exact instant of release!
    // (No offside on throw-ins, corners, or goal kicks — handled by caller setting is_set_piece appropriately)
    let offside_flagged = if !is_set_piece {
        offside_positioned_teammates(kicker_idx, players, second_half)
    } else {
        Vec::new()
    };

    let skill_attr = if matches!(kind, FlightKind::Cross) {
        Player::norm(players[kicker_idx].player.technical.crossing)
    } else {
        Player::norm(players[kicker_idx].player.technical.passing)
    };
    let technique = Player::norm(players[kicker_idx].player.technical.technique);
    let composure = players[kicker_idx].effective_composure(home_bonus);

    let dist = kicker_pos.distance(aim_point);
    // Angular inaccuracy in radians scaled by skill, technique, composure, pressure, and pass length
    let base_spread = match kind {
        FlightKind::GroundPass => 0.068,
        FlightKind::ThroughBall => 0.115,
        FlightKind::LoftedPass => 0.135,
        FlightKind::Cross => 0.185,
        _ => 0.095,
    };
    let skill_factor = 1.20 - (skill_attr * 0.55 + technique * 0.25 + composure * 0.20) * 0.82;
    let pressure_factor = 1.0 + pressure * 0.38;
    let dist_factor = (0.75 + dist / 52.0).min(1.5);
    let angle_err = rng.normal_clamped(0.0, base_spread * skill_factor * pressure_factor * dist_factor, -0.38, 0.38);

    let delta = aim_point - kicker_pos;
    let aimed_angle = delta.angle() + angle_err;
    let actual_dist = (dist * rng.normal_clamped(1.0, 0.045 * skill_factor, 0.86, 1.18)).max(2.0);
    let final_target = (kicker_pos + Vec2::from_angle(aimed_angle) * actual_dist).clamp_to_pitch(0.2);

    let vel = match kind {
        FlightKind::LoftedPass | FlightKind::Cross => {
            let apex = (3.2 + dist * 0.11).clamp(3.2, 8.2);
            Ball::lofted_velocity(kicker_pos, final_target, apex)
        }
        FlightKind::ThroughBall => Ball::ground_pass_velocity(kicker_pos, final_target, 3.8, 24.5),
        _ => Ball::ground_pass_velocity(kicker_pos, final_target, 6.2, 24.0),
    };

    let launch_dir = Vec2::from_angle(aimed_angle);
    let launch_xy = (kicker_pos + launch_dir * 0.75).clamp_to_pitch(0.15);

    ball.owner = None;
    ball.pos = Vec3::new(launch_xy.x, launch_xy.y, 0.15);
    ball.vel = vel;
    // Apply physical Magnus swerve spin on whipped crosses and long lofted switches
    ball.spin = if matches!(kind, FlightKind::Cross | FlightKind::LoftedPass) {
        let foot_sign = match players[kicker_idx].player.preferred_foot {
            PreferredFoot::Left => -1.0,
            _ => 1.0,
        };
        foot_sign * (2.5 + technique * 4.5)
    } else {
        0.0
    };
    ball.last_touch_team = Some(team);
    ball.last_touch_player = Some(kicker_idx);
    ball.flight = Some(BallFlight {
        kind,
        kicker_index: kicker_idx,
        kicker_id,
        kicker_name,
        kicker_team: team,
        intended_receiver: Some(receiver_idx),
        origin: kicker_pos,
        target: final_target,
        is_set_piece,
        is_counter,
        shot_xg: 0.0,
        shot_on_target: false,
        shot_is_header: false,
        shot_is_penalty: false,
        assist_player_id: None,
        offside_flagged_receivers: offside_flagged,
    });

    players[kicker_idx].facing = aimed_angle;
    players[kicker_idx].state = PlayerActionState::Passing;
    players[kicker_idx].decision_cooldown = 0.45;
    // Trigger receiver run toward target on through balls
    if matches!(kind, FlightKind::ThroughBall) {
        players[receiver_idx].active_run_target = Some(final_target);
        players[receiver_idx].active_run_timer = 2.0;
    }
}

/// Executes a shot toward the opposing goal, computes evidence-based xG,
/// launches realistic 3D shot trajectory, and emits the Shot `MatchEvent`.
#[allow(clippy::too_many_arguments)]
pub fn execute_shot(
    shooter_idx: usize,
    shot_type: ShotType,
    is_set_piece: bool,
    is_counter: bool,
    assist_player_id: Option<String>,
    players: &mut [MatchPlayer],
    ball: &mut Ball,
    second_half: bool,
    home_bonus: f32,
    tick: u32,
    minute: u32,
    second: u32,
    rng: &mut DeterministicRng,
) -> MatchEvent {
    let team = players[shooter_idx].team;
    let shooter_pos = players[shooter_idx].pos;
    let shooter_id = players[shooter_idx].player.id.clone();
    let shooter_name = players[shooter_idx].player.name.clone();
    let goal_x = attacking_goal_x(team, second_half);

    let pressure = if matches!(shot_type, ShotType::Penalty) {
        0.0
    } else {
        compute_defensive_pressure(shooter_pos, team, goal_x, players)
    };
    let one_v_one = if matches!(shot_type, ShotType::Penalty) {
        false
    } else {
        is_one_on_one(shooter_pos, team, goal_x, players)
    };

    let (xg, distance, visible_angle) = compute_shot_xg(XgInput {
        shot_pos: shooter_pos,
        target_goal_x: goal_x,
        shot_type,
        defensive_pressure: pressure,
        is_one_on_one: one_v_one,
        is_counter_attack: is_counter,
        is_set_piece,
    });

    // Find opponent goalkeeper to aim away from them
    let gk_y = players
        .iter()
        .find(|p| p.team != team && p.is_gk() && p.is_on_pitch)
        .map(|p| p.pos.y)
        .unwrap_or(HALF_WIDTH);

    let aim_corner_y = if gk_y >= HALF_WIDTH {
        GOAL_Y_MIN + 0.75
    } else {
        GOAL_Y_MAX - 0.75
    };

    let skill = match shot_type {
        ShotType::Header => Player::norm(players[shooter_idx].player.technical.heading),
        ShotType::LongShot | ShotType::FreeKick => {
            Player::norm(players[shooter_idx].player.technical.long_shots)
        }
        _ => Player::norm(players[shooter_idx].player.technical.finishing),
    };
    let technique = Player::norm(players[shooter_idx].player.technical.technique);
    let composure = players[shooter_idx].effective_composure(home_bonus);
    let balance = Player::norm(players[shooter_idx].player.physical.balance);

    let combined_skill = skill * 0.45 + composure * 0.25 + technique * 0.18 + balance * 0.12;

    // Lateral target spread in meters at the goal line (calibrated so ~34-38% of shots are on target)
    let base_y_std = match shot_type {
        ShotType::Penalty => 1.75,
        ShotType::Header => 5.8,
        ShotType::LongShot => 7.6,
        ShotType::FreeKick => 6.0,
        ShotType::Placed => 5.0,
        ShotType::Driven => 5.6,
    };
    let dist_scale = (distance / 14.0).clamp(0.78, 1.95);
    let y_std = base_y_std * (1.58 - combined_skill * 1.00) * (1.0 + pressure * 0.48) * dist_scale;
    let target_y = aim_corner_y + rng.normal_clamped(0.0, y_std, -12.0, 12.0);

    // Height at goal line (meters): > GOAL_HEIGHT = over the bar!
    let height_skill_adj = (combined_skill - 0.60) * 0.42;
    let target_z = (match shot_type {
        ShotType::Penalty => rng.normal_clamped(1.10, 0.72, 0.1, 3.0),
        ShotType::Placed => rng.normal_clamped(1.10, 0.85, 0.08, 3.8),
        ShotType::Header => rng.normal_clamped(1.65, 1.05, 0.1, 4.4),
        ShotType::LongShot | ShotType::FreeKick => rng.normal_clamped(1.85, 1.20, 0.1, 4.8),
        ShotType::Driven => rng.normal_clamped(1.38, 0.96, 0.1, 4.2),
    } - height_skill_adj)
        .max(0.08);

    let on_target = (GOAL_Y_MIN..=GOAL_Y_MAX).contains(&target_y) && target_z <= GOAL_HEIGHT;

    let shot_speed = match shot_type {
        ShotType::Header => rng.range_f32(15.5, 20.5),
        ShotType::Placed => rng.range_f32(19.5, 25.0),
        ShotType::Penalty => rng.range_f32(24.0, 29.5),
        ShotType::FreeKick => rng.range_f32(22.5, 28.0),
        ShotType::LongShot => rng.range_f32(24.5, 31.5),
        ShotType::Driven => rng.range_f32(23.0, 29.5),
    } * (0.88 + technique * 0.16);

    let aim_vec = Vec2::new(goal_x, target_y) - shooter_pos;
    let aim_dist = aim_vec.length().max(1.0);
    let dir = aim_vec * (1.0 / aim_dist);
    let flight_time = (aim_dist / shot_speed).max(0.12);
    // Compute initial vz so ball arrives near target_z under gravity
    let vz = ((target_z - 0.18 + 0.5 * crate::ball::GRAVITY * flight_time * flight_time)
        / flight_time)
        .clamp(0.2, 13.5);

    ball.owner = None;
    ball.pos = Vec3::new(shooter_pos.x, shooter_pos.y, 0.20);
    ball.vel = Vec3::new(dir.x * shot_speed, dir.y * shot_speed, vz);
    // Finesse / curled shots and direct free kicks apply realistic Magnus swerve!
    ball.spin = match shot_type {
        ShotType::FreeKick => {
            let s = match players[shooter_idx].player.preferred_foot {
                PreferredFoot::Left => -1.0,
                _ => 1.0,
            };
            s * (5.5 + technique * 5.0)
        }
        ShotType::Placed | ShotType::LongShot => {
            let s = match players[shooter_idx].player.preferred_foot {
                PreferredFoot::Left => -1.0,
                _ => 1.0,
            };
            s * (2.2 + technique * 3.8)
        }
        _ => 0.0,
    };
    ball.last_touch_team = Some(team);
    ball.last_touch_player = Some(shooter_idx);
    ball.flight = Some(BallFlight {
        kind: FlightKind::Shot,
        kicker_index: shooter_idx,
        kicker_id: shooter_id.clone(),
        kicker_name: shooter_name.clone(),
        kicker_team: team,
        intended_receiver: None,
        origin: shooter_pos,
        target: Vec2::new(goal_x, target_y),
        is_set_piece,
        is_counter,
        shot_xg: xg,
        shot_on_target: on_target,
        shot_is_header: matches!(shot_type, ShotType::Header),
        shot_is_penalty: matches!(shot_type, ShotType::Penalty),
        assist_player_id: assist_player_id.clone(),
        // M9: who was offside when the shot was struck, in case it rebounds to them
        offside_flagged_receivers: if matches!(shot_type, ShotType::Penalty) {
            Vec::new()
        } else {
            offside_positioned_teammates(shooter_idx, players, second_half)
        },
    });

    players[shooter_idx].facing = dir.angle();
    players[shooter_idx].state = PlayerActionState::Shooting;
    players[shooter_idx].decision_cooldown = 0.7;

    let commentary = match shot_type {
        ShotType::Penalty => format!("{} steps up and strikes the penalty!", shooter_name),
        ShotType::Header => format!("{} rises to meet it with a header!", shooter_name),
        ShotType::LongShot => format!("{} lets fly from {:.0}m out!", shooter_name, distance),
        ShotType::FreeKick => format!("{} curls a direct free kick toward goal!", shooter_name),
        _ => format!("{} shoots from {:.0}m (xG {:.2})!", shooter_name, distance, xg),
    };

    MatchEvent {
        tick,
        minute,
        second,
        team,
        player_id: Some(shooter_id),
        player_name: Some(shooter_name),
        position: shooter_pos,
        kind: MatchEventKind::Shot(ShotContext {
            distance,
            visible_angle,
            shot_type,
            pressure,
            is_one_on_one: one_v_one,
            is_counter,
            is_set_piece,
            on_target,
            xg,
            assist_player_id,
        }),
        commentary,
    }
}

/// Executes an emergency defensive clearance upfield.
pub fn execute_clearance(
    player_idx: usize,
    players: &mut [MatchPlayer],
    ball: &mut Ball,
    second_half: bool,
    rng: &mut DeterministicRng,
) {
    let team = players[player_idx].team;
    let pos = players[player_idx].pos;
    let dir_x = if attacking_goal_x(team, second_half) > 50.0 {
        1.0
    } else {
        -1.0
    };
    let target = Vec2::new(
        (pos.x + dir_x * rng.range_f32(30.0, 48.0)).clamp(5.0, PITCH_LENGTH - 5.0),
        (pos.y + rng.range_f32(-18.0, 18.0)).clamp(3.0, PITCH_WIDTH - 3.0),
    );
    ball.owner = None;
    ball.pos = Vec3::new(pos.x, pos.y, 0.25);
    ball.vel = Ball::lofted_velocity(pos, target, rng.range_f32(5.5, 9.0));
    ball.last_touch_team = Some(team);
    ball.last_touch_player = Some(player_idx);
    ball.flight = Some(BallFlight {
        kind: FlightKind::Clearance,
        kicker_index: player_idx,
        kicker_id: players[player_idx].player.id.clone(),
        kicker_name: players[player_idx].player.name.clone(),
        kicker_team: team,
        intended_receiver: None,
        origin: pos,
        target,
        is_set_piece: false,
        is_counter: false,
        shot_xg: 0.0,
        shot_on_target: false,
        shot_is_header: false,
        shot_is_penalty: false,
        assist_player_id: None,
        offside_flagged_receivers: Vec::new(),
    });
    players[player_idx].decision_cooldown = 0.5;
}
