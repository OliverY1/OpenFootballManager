use crate::player_agent::{MatchPlayer, PlayerActionState};
use ofm_core::{
    Player, Position, TeamSide, Vec2, HALF_LENGTH, HALF_WIDTH, PENALTY_AREA_LENGTH, PITCH_LENGTH,
    PITCH_WIDTH,
};
use ofm_tactics::{OppositionInstructions, TeamInstructions};

/// Returns +1.0 if `team` attacks toward x = 105, -1.0 if attacking toward x = 0.
#[inline]
pub fn attack_direction(team: TeamSide, second_half: bool) -> f32 {
    match (team, second_half) {
        (TeamSide::Home, false) | (TeamSide::Away, true) => 1.0,
        (TeamSide::Away, false) | (TeamSide::Home, true) => -1.0,
    }
}

/// X coordinate of the goal `team` is attacking (105.0 or 0.0).
#[inline]
pub fn attacking_goal_x(team: TeamSide, second_half: bool) -> f32 {
    if attack_direction(team, second_half) > 0.0 {
        PITCH_LENGTH
    } else {
        0.0
    }
}

/// X coordinate of the goal `team` is defending (0.0 or 105.0).
#[inline]
pub fn defending_goal_x(team: TeamSide, second_half: bool) -> f32 {
    if attack_direction(team, second_half) > 0.0 {
        0.0
    } else {
        PITCH_LENGTH
    }
}

/// Convert team-relative distance from own goal line [0..105] to pitch world X.
#[inline]
pub fn rel_to_world_x(rel_x: f32, team: TeamSide, second_half: bool) -> f32 {
    let clamped = rel_x.clamp(0.5, PITCH_LENGTH - 0.5);
    if attack_direction(team, second_half) > 0.0 {
        clamped
    } else {
        PITCH_LENGTH - clamped
    }
}

/// Convert pitch world X into team-relative distance from own goal line [0..105].
#[inline]
pub fn world_to_rel_x(world_x: f32, team: TeamSide, second_half: bool) -> f32 {
    if attack_direction(team, second_half) > 0.0 {
        world_x
    } else {
        PITCH_LENGTH - world_x
    }
}

/// Convert team-relative Y (0=left touchline from team's perspective, 1=right touchline) to world Y.
#[inline]
pub fn rel_to_world_y(rel_y_norm: f32, team: TeamSide, second_half: bool) -> f32 {
    let y = if attack_direction(team, second_half) > 0.0 {
        rel_y_norm * PITCH_WIDTH
    } else {
        (1.0 - rel_y_norm) * PITCH_WIDTH
    };
    y.clamp(2.0, PITCH_WIDTH - 2.0)
}

/// Returns the team-relative X of the second-last defender (offside line) for `defending_team`.
/// Returned in `attacking_team`'s own-goal-relative X coordinates!
pub fn offside_line_rel_x(
    players: &[MatchPlayer],
    attacking_team: TeamSide,
    second_half: bool,
) -> f32 {
    let defending_team = attacking_team.opposite();
    let mut xs: Vec<f32> = players
        .iter()
        .filter(|p| p.team == defending_team && p.is_on_pitch && !p.sent_off)
        .map(|p| world_to_rel_x(p.pos.x, attacking_team, second_half))
        .collect();
    // Sort descending (closest to attacking team's target goal first)
    xs.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
    if xs.len() >= 2 {
        xs[1].max(HALF_LENGTH)
    } else {
        HALF_LENGTH
    }
}

/// Average backline relative X (meters from own goal) of outfield defenders (used for telemetry & offside).
pub fn average_defensive_line_rel_x(
    players: &[MatchPlayer],
    team: TeamSide,
    second_half: bool,
) -> f32 {
    let mut def_xs: Vec<f32> = players
        .iter()
        .filter(|p| p.team == team && p.is_on_pitch && !p.sent_off && !p.is_gk() && p.base_x <= 0.32)
        .map(|p| world_to_rel_x(p.pos.x, team, second_half))
        .collect();
    if def_xs.is_empty() {
        def_xs = players
            .iter()
            .filter(|p| p.team == team && p.is_on_pitch && !p.sent_off && !p.is_gk())
            .map(|p| world_to_rel_x(p.pos.x, team, second_half))
            .collect();
    }
    if def_xs.is_empty() {
        return 30.0;
    }
    def_xs.iter().sum::<f32>() / def_xs.len() as f32
}

/// Coordinated team-level pressing & loose-ball chaser assignments.
pub struct TeamMovementPlan {
    pub primary_presser: Option<usize>,
    pub secondary_presser: Option<usize>,
    pub loose_ball_chaser: Option<usize>,
    /// Where the chaser should run; the ball itself when `None`.
    pub chase_target: Option<Vec2>,
}

/// A pass in flight: who kicked it, who it is meant for, and where that player should meet it.
pub struct PassRun {
    pub team: TeamSide,
    pub kicker: usize,
    pub receiver: Option<usize>,
    pub meet_point: Vec2,
}

#[allow(clippy::too_many_arguments)]
pub fn build_team_movement_plan(
    players: &[MatchPlayer],
    team: TeamSide,
    ball_pos: Vec2,
    ball_owner: Option<usize>,
    instructions: &TeamInstructions,
    opp_instructions: &OppositionInstructions,
    talk_press_delta: f32,
    second_half: bool,
    pass_run: Option<&PassRun>,
) -> TeamMovementPlan {
    let ball_rel_x = world_to_rel_x(ball_pos.x, team, second_half);

    // Loose ball: assign single closest outfield player (or GK if inside box & closest)
    if ball_owner.is_none() {
        // Our own pass in flight: the intended receiver runs to meet it, and the passer never
        // chases his own pass (he used to, being closest to the ball at the moment of the kick).
        let own_pass = pass_run.filter(|r| r.team == team);
        if let Some(run) = own_pass {
            if let Some(r) = run.receiver.filter(|&r| players[r].is_on_pitch && !players[r].sent_off) {
                return TeamMovementPlan {
                    primary_presser: None,
                    secondary_presser: None,
                    loose_ball_chaser: Some(r),
                    chase_target: Some(run.meet_point),
                };
            }
        }
        let mut best: Option<(usize, f32)> = None;
        for p in players {
            if p.team != team || !p.is_on_pitch || p.sent_off {
                continue;
            }
            if own_pass.is_some_and(|r| r.kicker == p.index) {
                continue;
            }
            let d = p.pos.distance(ball_pos);
            let penalty = if p.is_gk() && ball_rel_x > 18.0 {
                100.0
            } else {
                0.0
            };
            let score = d + penalty;
            if best.map(|(_, s)| score < s).unwrap_or(true) {
                best = Some((p.index, score));
            }
        }
        return TeamMovementPlan {
            primary_presser: None,
            secondary_presser: None,
            loose_ball_chaser: best.map(|(i, _)| i),
            chase_target: None,
        };
    }

    let owner_idx = ball_owner.unwrap();
    if players[owner_idx].team == team {
        // In possession: no pressers needed
        return TeamMovementPlan {
            primary_presser: None,
            secondary_presser: None,
            loose_ball_chaser: None,
            chase_target: None,
        };
    }

    // Out of possession: coordinated pressing!
    // Only engage if ball is within team's pressing engagement_x (distance from own goal).
    let carrier = &players[owner_idx];
    let press_playmaker_bonus = if opp_instructions.press_playmakers
        && matches!(carrier.player.position, Position::DM | Position::CM | Position::AM)
    {
        10.0
    } else {
        0.0
    };
    let engage_x = (instructions.pressing_intensity.engagement_x()
        + press_playmaker_bonus
        + talk_press_delta * 28.0)
        .clamp(30.0, 102.0);
    if ball_rel_x > engage_x {
        return TeamMovementPlan {
            primary_presser: None,
            secondary_presser: None,
            loose_ball_chaser: None,
            chase_target: None,
        };
    }

    let trigger_dist = (instructions.pressing_intensity.trigger_distance() + talk_press_delta * 10.0).max(7.5);
    let mut candidates: Vec<(usize, f32)> = players
        .iter()
        .filter(|p| p.team == team && p.is_on_pitch && !p.sent_off && !p.is_gk())
        .filter_map(|p| {
            let d = p.pos.distance(ball_pos);
            if d <= trigger_dist + 14.0 {
                let role_beh = p.role.behavior();
                // Prefer players positioned goal-side of ball with high press willingness & stamina
                let p_rel_x = world_to_rel_x(p.pos.x, team, second_half);
                let goal_side_bonus = if p_rel_x <= ball_rel_x + 3.0 { -2.5 } else { 3.5 };
                let stamina_pen = (1.0 - p.stamina) * 4.0;
                let score = d + goal_side_bonus + stamina_pen - role_beh.press_willingness * 3.0;
                Some((p.index, score))
            } else {
                None
            }
        })
        .collect();

    candidates.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));

    let primary = candidates.first().map(|(i, _)| *i);
    // In own defensive third (< 32m), always deploy a secondary cover defender to shut down box runs!
    let secondary = if (instructions.pressing_intensity.secondary_presser_enabled() || ball_rel_x < 32.0)
        && candidates.len() >= 2
        && ball_rel_x < engage_x - 4.0
    {
        Some(candidates[1].0)
    } else {
        None
    };

    TeamMovementPlan {
        primary_presser: primary,
        secondary_presser: secondary,
        loose_ball_chaser: None,
        chase_target: None,
    }
}

/// Computes desired target position, urgency [0.3..1.0], and action state for a single player
/// during live play (when they are NOT the current ball owner).
#[allow(clippy::too_many_arguments)]
pub fn compute_off_ball_target(
    p: &MatchPlayer,
    players: &[MatchPlayer],
    ball_pos: Vec2,
    ball_owner: Option<usize>,
    in_possession: bool,
    transition_timer: f32,
    instructions: &TeamInstructions,
    opp_instructions: &OppositionInstructions,
    plan: &TeamMovementPlan,
    second_half: bool,
) -> (Vec2, f32, PlayerActionState) {
    let team = p.team;

    // 1. Goalkeeper positioning
    if p.is_gk() {
        return compute_gk_target(p, ball_pos, in_possession, instructions, second_half);
    }

    // 2. Loose ball chaser
    if plan.loose_ball_chaser == Some(p.index) {
        let target = plan.chase_target.unwrap_or(ball_pos);
        return (target.clamp_to_pitch(1.0), 1.0, PlayerActionState::ChasingBall);
    }

    // 3. Coordinated Pressing (Out of possession)
    if !in_possession {
        if plan.primary_presser == Some(p.index) {
            // Approach goal-side of ball carrier; optionally shepherd wide onto weaker foot!
            let own_goal = Vec2::new(defending_goal_x(team, second_half), HALF_WIDTH);
            let to_goal = (own_goal - ball_pos).normalized();
            // M13: stand on the side of the carrier's stronger foot so he has to go onto his
            // weaker one. A two-footed carrier (or an unknown one) is shown down the line.
            let lateral_shepherd = if opp_instructions.show_onto_weaker_foot {
                let carrier_foot = ball_owner.map(|i| players[i].player.preferred_foot);
                // Unit vector to the carrier's left, as he faces the goal he is attacking
                let attack_sign = (own_goal.x - HALF_LENGTH).signum();
                let carrier_left = Vec2::new(0.0, attack_sign);
                match carrier_foot {
                    Some(ofm_core::PreferredFoot::Right) => carrier_left * -1.1,
                    Some(ofm_core::PreferredFoot::Left) => carrier_left * 1.1,
                    _ if (ball_pos.y - HALF_WIDTH).abs() > 10.0 => {
                        Vec2::new(0.0, (HALF_WIDTH - ball_pos.y).signum() * 1.1)
                    }
                    _ => Vec2::ZERO,
                }
            } else {
                Vec2::ZERO
            };
            let press_target = (ball_pos + to_goal * 0.9 + lateral_shepherd).clamp_to_pitch(1.0);
            let urgency = match instructions.pressing_intensity {
                ofm_tactics::PressingIntensity::Gegenpress => 1.0,
                ofm_tactics::PressingIntensity::HighPress => 0.95,
                ofm_tactics::PressingIntensity::Balanced => 0.88,
                _ => 0.80,
            };
            return (press_target, urgency, PlayerActionState::Pressing);
        }
        if plan.secondary_presser == Some(p.index) {
            // Cut off nearest central passing lane while closing space
            let own_goal = Vec2::new(defending_goal_x(team, second_half), HALF_WIDTH);
            let cover_point = ball_pos.lerp(own_goal, 0.16) + Vec2::new(0.0, (p.pos.y - ball_pos.y).signum() * 3.5);
            return (cover_point.clamp_to_pitch(2.0), 0.86, PlayerActionState::Pressing);
        }
    }

    // 4. Tactical Shape Anchor Calculation
    let beh = p.role.behavior();
    let ball_rel_x = world_to_rel_x(ball_pos.x, team, second_half);
    let ball_norm_x = (ball_rel_x / PITCH_LENGTH).clamp(0.0, 1.0);
    let ball_norm_y = (ball_pos.y / PITCH_WIDTH).clamp(0.0, 1.0);
    let mentality_shift = instructions.mentality.factor() * 7.5; // -7.5m .. +7.5m

    // Compute dynamic X in team-relative meters
    let mut rel_x = if in_possession {
        // In possession: stretch vertically with ball progression + role shift + mentality
        let base_m = p.base_x * PITCH_LENGTH;
        let ball_pull = if p.base_x >= 0.48 {
            ((ball_norm_x - 0.5) * 34.0).max(-4.5)
        } else {
            (ball_norm_x - 0.5) * 34.0
        };
        let transition_boost = if instructions.counter_attack && p.base_x >= 0.46 {
            let surge = if transition_timer > 0.0 { 15.0 } else { 6.5 };
            surge * (0.55 + beh.run_in_behind * 0.65)
        } else {
            0.0
        };
        let in_poss_ment = if p.base_x >= 0.52 && mentality_shift < 0.0 {
            mentality_shift * 0.35
        } else {
            mentality_shift
        };
        base_m + ball_pull + beh.in_poss_x_shift + in_poss_ment + transition_boost
    } else {
        // Out of possession: compact defensive block anchored to DefensiveLine height & OOP asymmetric shape!
        let def_line_m = instructions.defensive_line.base_height_meters()
            + if instructions.offside_trap && p.oop_base_x <= 0.30 {
                2.8
            } else {
                0.0
            };
        let line_shift = (ball_norm_x - 0.5) * 26.0;
        let target_backline = (def_line_m + line_shift).clamp(11.0, 60.0);
        // Compress vertical spacing between lines (compactness) using Out-of-Possession anchor!
        let line_offset = if instructions.offside_trap && p.oop_base_x <= 0.30 {
            // Offside trap pulls fullbacks and center-backs into a flat, synchronized line
            (p.oop_base_x - 0.22) * 18.0
        } else {
            (p.oop_base_x - 0.22) * 58.0
        };
        target_backline + line_offset + beh.out_poss_x_shift + mentality_shift * 0.55
    };

    // Compute dynamic Y in pitch world meters (asymmetric OOP Y when defending!)
    let active_base_y = if in_possession { p.base_y } else { p.oop_base_y };
    let base_world_y = rel_to_world_y(active_base_y, team, second_half);
    let width_mult = if in_possession {
        instructions.playing_width.width_multiplier()
    } else {
        0.78 // Compact horizontally when defending!
    };
    let mut target_y = HALF_WIDTH + (base_world_y - HALF_WIDTH) * width_mult;

    // Lateral ball-oriented shift (whole team slides toward ball flank)
    let lateral_pull = if in_possession { 0.24 } else { 0.38 };
    target_y += (ball_norm_y - 0.5) * PITCH_WIDTH * lateral_pull;

    // Apply Role inward/outward shift in possession (e.g. InvertedFullBack tucks into midfield,
    // InsideForward cuts inside toward central lane, Winger/WingBack stretches wide)
    if in_possession && beh.in_poss_inward_shift.abs() > 0.1 {
        let dir_to_center = (HALF_WIDTH - base_world_y).signum();
        target_y += dir_to_center * beh.in_poss_inward_shift;
    }

    // 5. Intelligent Off-The-Ball Movement (In Possession)
    let mut state = PlayerActionState::HoldingShape;
    let mut urgency = 0.62;

    if in_possession {
        let off_ball = Player::norm(p.player.mental.off_the_ball);
        let opp_offside = offside_line_rel_x(players, team, second_half);

        // Active committed run in behind
        if let Some(run_target) = p.active_run_target {
            if p.active_run_timer > 0.0 {
                return (run_target.clamp_to_pitch(1.5), 0.96, PlayerActionState::MakingRun);
            }
        }

        // Strikers & Inside Forwards play on shoulder of last defender, timing runs to stay onside
        if p.base_x >= 0.62 && beh.run_in_behind > 0.55 {
            let ideal_shoulder = (opp_offside - 4.6 + (1.0 - off_ball) * 1.6).min(PITCH_LENGTH - 6.5);
            if ball_rel_x > 50.0 && rel_x > ideal_shoulder - 8.0 {
                rel_x = rel_x.min(ideal_shoulder);
                state = PlayerActionState::MakingRun;
                urgency = 0.84;
            } else {
                rel_x = rel_x.min(opp_offside - 4.8);
            }
        } else {
            // Respect offside line for midfielders/fullbacks too
            rel_x = rel_x.min(opp_offside - 5.2);
        }

        // Support passing triangles: nearby midfielders/deep-lying players offer clean outlet angles
        if let Some(owner_idx) = ball_owner {
            let owner_pos = players[owner_idx].pos;
            let dist_to_owner = p.pos.distance(owner_pos);
            if dist_to_owner > 7.0 && dist_to_owner < 24.0 && beh.drop_deep > 0.45 {
                let target_world = Vec2::new(rel_to_world_x(rel_x, team, second_half), target_y);
                let nudged = target_world.lerp(owner_pos, 0.18 * beh.drop_deep);
                rel_x = world_to_rel_x(nudged.x, team, second_half);
                target_y = nudged.y;
                state = PlayerActionState::Supporting;
                urgency = 0.72;
            }
        }

        // Attackers flood box when ball is in wide crossing zone
        if ball_rel_x > 74.0 && (ball_pos.y < 16.0 || ball_pos.y > PITCH_WIDTH - 16.0)
            && p.base_x >= 0.60 {
                rel_x = rel_x.max(91.0).min(opp_offside - 0.8);
                let box_y = HALF_WIDTH + (p.base_y - 0.5) * 16.0;
                target_y = target_y + (box_y - target_y) * 0.55;
                state = PlayerActionState::MakingRun;
                urgency = 0.90;
            }
    } else {
        // 6. Zonal Marking & Runner Tracking (Out of Possession)
        let pos_attr = Player::norm(p.player.mental.positioning);
        let anchor_world = Vec2::new(rel_to_world_x(rel_x, team, second_half), target_y);

        // Check if an opposing attacker is threatening inside this defender's zone (~11m)
        let mut mark_target: Option<Vec2> = None;
        let mut closest_opp_dist = 11.5_f32;
        for opp in players {
            if opp.team == team || !opp.is_on_pitch || opp.sent_off || opp.is_gk() {
                continue;
            }
            let d = opp.pos.distance(anchor_world);
            if d < closest_opp_dist {
                closest_opp_dist = d;
                // Position goal-side between opponent and own goal; tight-mark strikers if instructed!
                let own_goal = Vec2::new(defending_goal_x(team, second_half), HALF_WIDTH);
                let tight = opp_instructions.tight_mark_strikers
                    && matches!(opp.player.position, Position::ST | Position::LW | Position::RW);
                let cushion = if tight {
                    (1.45 - pos_attr * 0.55).max(0.75)
                } else {
                    2.6 - pos_attr * 1.1
                };
                let goal_side = opp.pos + (own_goal - opp.pos).normalized() * cushion;
                mark_target = Some(goal_side);
            }
        }
        if let Some(mt) = mark_target {
            let blend = 0.42 + pos_attr * 0.28;
            let final_pt = anchor_world.lerp(mt, blend);
            rel_x = world_to_rel_x(final_pt.x, team, second_half);
            target_y = final_pt.y;
            state = PlayerActionState::Marking;
            urgency = if ball_rel_x < 35.0 { 0.86 } else { 0.72 };
        } else {
            urgency = if ball_rel_x < 35.0 { 0.82 } else { 0.66 };
        }
    }

    // 7. Teammate personal-space separation to prevent clumping
    let mut world_target = Vec2::new(
        rel_to_world_x(rel_x.clamp(7.0, PITCH_LENGTH - 3.5), team, second_half),
        target_y.clamp(2.5, PITCH_WIDTH - 2.5),
    );

    let min_sep = if in_possession { 5.5 } else { 4.0 };
    for mate in players {
        if mate.team != team || mate.index == p.index || !mate.is_on_pitch || mate.sent_off {
            continue;
        }
        let diff = world_target - mate.pos;
        let d = diff.length();
        if d > 0.05 && d < min_sep {
            world_target += diff * ((min_sep - d) * 0.35 / d);
        }
    }

    (world_target.clamp_to_pitch(1.5), urgency, state)
}

fn compute_gk_target(
    p: &MatchPlayer,
    ball_pos: Vec2,
    in_possession: bool,
    instructions: &TeamInstructions,
    second_half: bool,
) -> (Vec2, f32, PlayerActionState) {
    let team = p.team;
    let beh = p.role.behavior();
    let ball_rel_x = world_to_rel_x(ball_pos.x, team, second_half);

    // Sweeper Keeper advances higher when team has possession & high defensive line
    let max_depth = if in_possession {
        let line_bonus = (instructions.defensive_line.base_height_meters() - 25.0).max(0.0) * 0.32;
        (beh.gk_sweep_depth + line_bonus).min(26.0)
    } else {
        beh.gk_sweep_depth.min(13.0)
    };

    let desired_rel_x = if ball_rel_x < 22.0 {
        // Shot-stopping positioning: come off line 2-6m to narrow shooting angle
        (2.0 + (ball_rel_x / 22.0) * 4.5).min(7.5)
    } else {
        (3.5 + ((ball_rel_x - 22.0) / 80.0) * max_depth).clamp(3.0, max_depth)
    };

    // Bisect angle between ball and goal center laterally
    let gk_pos_attr = Player::norm(p.player.technical.gk_positioning);
    let lateral_factor = 0.14 + gk_pos_attr * 0.06;
    let desired_y = (HALF_WIDTH + (ball_pos.y - HALF_WIDTH) * lateral_factor)
        .clamp(HALF_WIDTH - 3.3, HALF_WIDTH + 3.3);

    // If ball is loose inside own penalty area, sweep out aggressively
    if ball_rel_x < PENALTY_AREA_LENGTH - 2.0 && (ball_pos.y - HALF_WIDTH).abs() < 16.0 {
        let target = Vec2::new(rel_to_world_x(desired_rel_x, team, second_half), desired_y);
        return (target, 0.90, PlayerActionState::Goalkeeping);
    }

    let target = Vec2::new(rel_to_world_x(desired_rel_x, team, second_half), desired_y);
    (target, 0.72, PlayerActionState::Goalkeeping)
}
