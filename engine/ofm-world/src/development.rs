use crate::training::{IndividualFocus, TeamTrainingFocus, TrainingSchedule};
use ofm_core::{Club, DeterministicRng, Player, Position};

/// Simulates monthly player development using default Balanced training schedule.
pub fn apply_monthly_development(
    player: &mut Player,
    club: Option<&Club>,
    current_year: u32,
    rng: &mut DeterministicRng,
) {
    let default_sched = TrainingSchedule::default();
    let _ = apply_monthly_development_with_training(
        player,
        club,
        &default_sched,
        IndividualFocus::Balanced,
        current_year,
        rng,
    );
}

/// Simulates monthly player development driven by age, hidden potential ceiling,
/// playing minutes, coaching quality, facilities, personality, team training schedule,
/// and individual training focus. Returns `Some((attribute_label, new_value))` when
/// an attribute genuinely increases by +1.
pub fn apply_monthly_development_with_training(
    player: &mut Player,
    club: Option<&Club>,
    schedule: &TrainingSchedule,
    individual_focus: IndividualFocus,
    current_year: u32,
    rng: &mut DeterministicRng,
) -> Option<(String, u8)> {
    let age = player.age_in_year(current_year);
    let ca = player.current_ability();
    let ceiling = player.development.true_potential_ceiling;

    // Injured players lose sharpness and stall growth
    if player.injury_days_remaining > 10 {
        player.development.growth_accumulator -= 0.15;
        return None;
    }

    let coach_focus_rating = club
        .map(|c| match schedule.team_focus {
            TeamTrainingFocus::Attacking => c.staff.attacking_coach,
            TeamTrainingFocus::Defending => c.staff.defensive_coach,
            TeamTrainingFocus::Physical | TeamTrainingFocus::Recovery => c.staff.fitness_coach,
            TeamTrainingFocus::Tactical | TeamTrainingFocus::Balanced => c.staff.head_coach_rating,
        })
        .unwrap_or(11);

    let facility_factor = club
        .map(|c| Player::norm(c.training_facilities) * 0.50 + Player::norm(coach_focus_rating) * 0.50)
        .unwrap_or(0.35);

    let personality_factor = Player::norm(player.personality.professionalism) * 0.55
        + Player::norm(player.personality.determination) * 0.30
        + Player::norm(player.personality.ambition) * 0.15;

    let minutes_factor = (player.season_stats.minutes_played as f32 / 900.0).clamp(0.15, 1.15);
    let intensity_mult = schedule.intensity.growth_multiplier();
    let recovery_penalty = if schedule.team_focus == TeamTrainingFocus::Recovery {
        0.78
    } else {
        1.0
    };
    // S16: Dressing-room morale meaningfully affects training receptiveness
    let morale_mult = if player.morale < 0.40 {
        0.82
    } else if player.morale > 0.78 {
        1.08
    } else {
        1.0
    };

    if age <= player.development.peak_age as u32 && ca < ceiling {
        let headroom = ((ceiling - ca) as f32 / 35.0).clamp(0.1, 1.5);
        let age_curve = if age <= 21 {
            1.28
        } else if age <= 24 {
            0.96
        } else {
            0.55
        };

        let delta = 0.28
            * headroom
            * age_curve
            * player.development.development_rate
            * intensity_mult
            * recovery_penalty
            * morale_mult
            * (0.55 + facility_factor * 0.55)
            * (0.60 + personality_factor * 0.55)
            * (0.50 + minutes_factor * 0.65);

        player.development.growth_accumulator += delta;

        if player.development.growth_accumulator >= 1.0 {
            let before_ca = player.current_ability();
            let (label, new_val) = boost_focused_attribute(
                player,
                schedule.team_focus,
                individual_focus,
                rng,
            );
            if new_val > 0 {
                player.development.growth_accumulator -= 1.0;
                let _ = before_ca;
                return Some((label, new_val));
            }
        }
    } else if age > (player.development.peak_age as u32 + 2) {
        // S10: Realistic post-peak ageing across physical, technical, mental & goalkeeping
        // attributes (no unbounded Decisions creep; goalkeepers also decline past their peak).
        let years_past = (age - player.development.peak_age as u32 - 2) as f32;
        let decline_prob = (years_past * 0.11 * (1.22 - personality_factor * 0.40)).clamp(0.04, 0.42);
        if rng.chance(decline_prob) {
            if player.position == Position::GK {
                // Goalkeepers lose reflexes, agility, and eventually positioning/handling
                match rng.range_usize(0, 5) {
                    0 => player.technical.gk_reflexes = player.technical.gk_reflexes.saturating_sub(1).max(4),
                    1 => player.physical.agility = player.physical.agility.saturating_sub(1).max(4),
                    2 => player.physical.jumping = player.physical.jumping.saturating_sub(1).max(4),
                    3 => player.technical.gk_handling = player.technical.gk_handling.saturating_sub(1).max(4),
                    _ => player.technical.gk_positioning = player.technical.gk_positioning.saturating_sub(1).max(5),
                }
                if age >= 34 && rng.chance(0.45) {
                    player.mental.concentration = player.mental.concentration.saturating_sub(1).max(5);
                }
            } else {
                // Physical decline for outfield players
                player.physical.pace = player.physical.pace.saturating_sub(1).max(3);
                if rng.chance(0.60) {
                    player.physical.acceleration = player.physical.acceleration.saturating_sub(1).max(3);
                }
                if rng.chance(0.50) {
                    player.physical.stamina = player.physical.stamina.saturating_sub(1).max(4);
                }
                if rng.chance(0.35) {
                    player.physical.agility = player.physical.agility.saturating_sub(1).max(4);
                }
                // Technical & mental sharpness decline past 31-32
                if age >= 32 && rng.chance(0.55) {
                    match rng.range_usize(0, 6) {
                        0 => player.technical.dribbling = player.technical.dribbling.saturating_sub(1).max(4),
                        1 => player.technical.first_touch = player.technical.first_touch.saturating_sub(1).max(4),
                        2 => player.technical.tackling = player.technical.tackling.saturating_sub(1).max(4),
                        3 => player.technical.finishing = player.technical.finishing.saturating_sub(1).max(4),
                        4 => player.technical.passing = player.technical.passing.saturating_sub(1).max(5),
                        _ => player.technical.crossing = player.technical.crossing.saturating_sub(1).max(4),
                    }
                }
                if age >= 33 && rng.chance(0.40) {
                    match rng.range_usize(0, 4) {
                        0 => player.mental.work_rate = player.mental.work_rate.saturating_sub(1).max(4),
                        1 => player.mental.off_the_ball = player.mental.off_the_ball.saturating_sub(1).max(4),
                        2 => player.mental.anticipation = player.mental.anticipation.saturating_sub(1).max(5),
                        _ => player.mental.concentration = player.mental.concentration.saturating_sub(1).max(5),
                    }
                }
            }
        }
    }

    None
}

fn inc(attr: &mut u8, label: &str) -> (String, u8) {
    if *attr >= 20 {
        return (label.to_string(), 0); // Signal capped attribute so caller does not log phantom +1
    }
    *attr += 1;
    (label.to_string(), *attr)
}

fn boost_focused_attribute(
    p: &mut Player,
    team_focus: TeamTrainingFocus,
    individual: IndividualFocus,
    rng: &mut DeterministicRng,
) -> (String, u8) {
    // 65% chance to steer directly into the assigned IndividualFocus if non-Balanced
    if individual != IndividualFocus::Balanced && rng.chance(0.65) {
        let roll = rng.range_usize(0, 4);
        return match individual {
            IndividualFocus::Finishing => match roll {
                0 => inc(&mut p.technical.finishing, "Finishing"),
                1 => inc(&mut p.mental.composure, "Composure"),
                2 => inc(&mut p.mental.off_the_ball, "Off The Ball"),
                _ => inc(&mut p.technical.long_shots, "Long Shots"),
            },
            IndividualFocus::Playmaking => match roll {
                0 => inc(&mut p.technical.passing, "Passing"),
                1 => inc(&mut p.mental.vision, "Vision"),
                2 => inc(&mut p.technical.first_touch, "First Touch"),
                _ => inc(&mut p.mental.decisions, "Decisions"),
            },
            IndividualFocus::Defending => match roll {
                0 => inc(&mut p.technical.tackling, "Tackling"),
                1 => inc(&mut p.mental.positioning, "Positioning"),
                2 => inc(&mut p.mental.anticipation, "Anticipation"),
                _ => inc(&mut p.mental.concentration, "Concentration"),
            },
            IndividualFocus::AerialAndStrength => match roll {
                0 => inc(&mut p.technical.heading, "Heading"),
                1 => inc(&mut p.physical.strength, "Strength"),
                2 => inc(&mut p.physical.jumping, "Jumping"),
                _ => inc(&mut p.physical.balance, "Balance"),
            },
            IndividualFocus::PaceAndStamina => match roll {
                0 => inc(&mut p.physical.pace, "Pace"),
                1 => inc(&mut p.physical.acceleration, "Acceleration"),
                2 => inc(&mut p.physical.stamina, "Stamina"),
                _ => inc(&mut p.mental.work_rate, "Work Rate"),
            },
            IndividualFocus::Goalkeeping => match roll {
                0 => inc(&mut p.technical.gk_reflexes, "GK Reflexes"),
                1 => inc(&mut p.technical.gk_handling, "GK Handling"),
                2 => inc(&mut p.technical.gk_positioning, "GK Positioning"),
                _ => inc(&mut p.physical.agility, "Agility"),
            },
            IndividualFocus::Balanced => boost_position_attribute(p, rng),
        };
    }

    // 40% chance to steer toward TeamTrainingFocus when non-Balanced
    if !matches!(team_focus, TeamTrainingFocus::Balanced | TeamTrainingFocus::Recovery)
        && p.position != Position::GK
        && rng.chance(0.40)
    {
        let roll = rng.range_usize(0, 3);
        return match team_focus {
            TeamTrainingFocus::Attacking => match roll {
                0 => inc(&mut p.technical.finishing, "Finishing"),
                1 => inc(&mut p.technical.crossing, "Crossing"),
                _ => inc(&mut p.mental.off_the_ball, "Off The Ball"),
            },
            TeamTrainingFocus::Defending => match roll {
                0 => inc(&mut p.technical.tackling, "Tackling"),
                1 => inc(&mut p.mental.positioning, "Positioning"),
                _ => inc(&mut p.technical.heading, "Heading"),
            },
            TeamTrainingFocus::Tactical => match roll {
                0 => inc(&mut p.mental.decisions, "Decisions"),
                1 => inc(&mut p.mental.teamwork, "Teamwork"),
                _ => inc(&mut p.technical.passing, "Passing"),
            },
            TeamTrainingFocus::Physical => match roll {
                0 => inc(&mut p.physical.stamina, "Stamina"),
                1 => inc(&mut p.physical.strength, "Strength"),
                _ => inc(&mut p.physical.acceleration, "Acceleration"),
            },
            _ => boost_position_attribute(p, rng),
        };
    }

    boost_position_attribute(p, rng)
}

fn boost_position_attribute(p: &mut Player, rng: &mut DeterministicRng) -> (String, u8) {
    let roll = rng.range_usize(0, 6);
    match p.position {
        Position::GK => match roll {
            0 => inc(&mut p.technical.gk_reflexes, "GK Reflexes"),
            1 => inc(&mut p.technical.gk_handling, "GK Handling"),
            2 => inc(&mut p.technical.gk_positioning, "GK Positioning"),
            3 => inc(&mut p.mental.concentration, "Concentration"),
            4 => inc(&mut p.mental.decisions, "Decisions"),
            _ => inc(&mut p.physical.agility, "Agility"),
        },
        Position::CB => match roll {
            0 => inc(&mut p.technical.tackling, "Tackling"),
            1 => inc(&mut p.mental.positioning, "Positioning"),
            2 => inc(&mut p.technical.heading, "Heading"),
            3 => inc(&mut p.mental.anticipation, "Anticipation"),
            4 => inc(&mut p.physical.strength, "Strength"),
            _ => inc(&mut p.technical.passing, "Passing"),
        },
        Position::LB | Position::RB | Position::LWB | Position::RWB => match roll {
            0 => inc(&mut p.technical.crossing, "Crossing"),
            1 => inc(&mut p.technical.tackling, "Tackling"),
            2 => inc(&mut p.physical.stamina, "Stamina"),
            3 => inc(&mut p.physical.pace, "Pace"),
            4 => inc(&mut p.mental.positioning, "Positioning"),
            _ => inc(&mut p.technical.passing, "Passing"),
        },
        Position::DM | Position::CM => match roll {
            0 => inc(&mut p.technical.passing, "Passing"),
            1 => inc(&mut p.mental.vision, "Vision"),
            2 => inc(&mut p.mental.decisions, "Decisions"),
            3 => inc(&mut p.technical.first_touch, "First Touch"),
            4 => inc(&mut p.physical.stamina, "Stamina"),
            _ => inc(&mut p.technical.tackling, "Tackling"),
        },
        Position::AM | Position::LW | Position::RW | Position::LM | Position::RM => match roll {
            0 => inc(&mut p.technical.dribbling, "Dribbling"),
            1 => inc(&mut p.technical.passing, "Passing"),
            2 => inc(&mut p.mental.vision, "Vision"),
            3 => inc(&mut p.technical.technique, "Technique"),
            4 => inc(&mut p.mental.off_the_ball, "Off The Ball"),
            _ => inc(&mut p.physical.acceleration, "Acceleration"),
        },
        Position::ST => match roll {
            0 => inc(&mut p.technical.finishing, "Finishing"),
            1 => inc(&mut p.mental.off_the_ball, "Off The Ball"),
            2 => inc(&mut p.mental.composure, "Composure"),
            3 => inc(&mut p.technical.first_touch, "First Touch"),
            4 => inc(&mut p.mental.anticipation, "Anticipation"),
            _ => inc(&mut p.physical.acceleration, "Acceleration"),
        },
    }
}
