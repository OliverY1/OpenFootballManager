use ofm_core::{Club, DeterministicRng, Player, Position};

/// Simulates monthly player development and age-related physical decline.
/// Accounts for age, hidden potential ceiling, playing minutes, coaching quality,
/// training facilities, personality (professionalism/determination), and injuries.
pub fn apply_monthly_development(
    player: &mut Player,
    club: Option<&Club>,
    current_year: u32,
    rng: &mut DeterministicRng,
) {
    let age = player.age_in_year(current_year);
    let ca = player.current_ability();
    let ceiling = player.development.true_potential_ceiling;

    // Injured players lose sharpness and stall growth
    if player.injury_days_remaining > 10 {
        player.development.growth_accumulator -= 0.15;
        return;
    }

    let facility_factor = club
        .map(|c| Player::norm(c.training_facilities) * 0.55 + Player::norm(c.staff.head_coach_rating) * 0.45)
        .unwrap_or(0.35);

    let personality_factor = Player::norm(player.personality.professionalism) * 0.55
        + Player::norm(player.personality.determination) * 0.30
        + Player::norm(player.personality.ambition) * 0.15;

    let minutes_factor = (player.season_stats.minutes_played as f32 / 900.0).clamp(0.15, 1.15);

    if age <= player.development.peak_age as u32 && ca < ceiling {
        let headroom = ((ceiling - ca) as f32 / 35.0).clamp(0.1, 1.5);
        let age_curve = if age <= 21 {
            1.25
        } else if age <= 24 {
            0.95
        } else {
            0.55
        };

        let delta = 0.28
            * headroom
            * age_curve
            * player.development.development_rate
            * (0.55 + facility_factor * 0.55)
            * (0.60 + personality_factor * 0.55)
            * (0.50 + minutes_factor * 0.65);

        player.development.growth_accumulator += delta;

        if player.development.growth_accumulator >= 1.0 {
            player.development.growth_accumulator -= 1.0;
            boost_position_attribute(player, rng);
        }
    } else if age > (player.development.peak_age as u32 + 2) {
        // Gradual physical decline in early/mid 30s, partially offset by professionalism
        let years_past = (age - player.development.peak_age as u32 - 2) as f32;
        let decline_prob = (years_past * 0.09 * (1.2 - personality_factor * 0.45)).clamp(0.03, 0.35);
        if rng.chance(decline_prob) {
            player.physical.pace = player.physical.pace.saturating_sub(1).max(3);
            if rng.chance(0.55) {
                player.physical.acceleration = player.physical.acceleration.saturating_sub(1).max(3);
            }
            if rng.chance(0.45) {
                player.physical.stamina = player.physical.stamina.saturating_sub(1).max(4);
            }
        }
        // Experience still slightly sharpens mental decisions
        if rng.chance(0.08) {
            player.mental.decisions = (player.mental.decisions + 1).min(20);
        }
    }
}

fn boost_position_attribute(p: &mut Player, rng: &mut DeterministicRng) {
    let roll = rng.range_usize(0, 6);
    match p.position {
        Position::GK => match roll {
            0 => p.technical.gk_reflexes = (p.technical.gk_reflexes + 1).min(20),
            1 => p.technical.gk_handling = (p.technical.gk_handling + 1).min(20),
            2 => p.technical.gk_positioning = (p.technical.gk_positioning + 1).min(20),
            3 => p.mental.concentration = (p.mental.concentration + 1).min(20),
            4 => p.mental.decisions = (p.mental.decisions + 1).min(20),
            _ => p.physical.agility = (p.physical.agility + 1).min(20),
        },
        Position::CB => match roll {
            0 => p.technical.tackling = (p.technical.tackling + 1).min(20),
            1 => p.mental.positioning = (p.mental.positioning + 1).min(20),
            2 => p.technical.heading = (p.technical.heading + 1).min(20),
            3 => p.mental.anticipation = (p.mental.anticipation + 1).min(20),
            4 => p.physical.strength = (p.physical.strength + 1).min(20),
            _ => p.technical.passing = (p.technical.passing + 1).min(20),
        },
        Position::LB | Position::RB | Position::LWB | Position::RWB => match roll {
            0 => p.technical.crossing = (p.technical.crossing + 1).min(20),
            1 => p.technical.tackling = (p.technical.tackling + 1).min(20),
            2 => p.physical.stamina = (p.physical.stamina + 1).min(20),
            3 => p.physical.pace = (p.physical.pace + 1).min(20),
            4 => p.mental.positioning = (p.mental.positioning + 1).min(20),
            _ => p.technical.passing = (p.technical.passing + 1).min(20),
        },
        Position::DM | Position::CM => match roll {
            0 => p.technical.passing = (p.technical.passing + 1).min(20),
            1 => p.mental.vision = (p.mental.vision + 1).min(20),
            2 => p.mental.decisions = (p.mental.decisions + 1).min(20),
            3 => p.technical.first_touch = (p.technical.first_touch + 1).min(20),
            4 => p.physical.stamina = (p.physical.stamina + 1).min(20),
            _ => p.technical.tackling = (p.technical.tackling + 1).min(20),
        },
        Position::AM | Position::LW | Position::RW | Position::LM | Position::RM => match roll {
            0 => p.technical.dribbling = (p.technical.dribbling + 1).min(20),
            1 => p.technical.passing = (p.technical.passing + 1).min(20),
            2 => p.mental.vision = (p.mental.vision + 1).min(20),
            3 => p.technical.technique = (p.technical.technique + 1).min(20),
            4 => p.mental.off_the_ball = (p.mental.off_the_ball + 1).min(20),
            _ => p.physical.acceleration = (p.physical.acceleration + 1).min(20),
        },
        Position::ST => match roll {
            0 => p.technical.finishing = (p.technical.finishing + 1).min(20),
            1 => p.mental.off_the_ball = (p.mental.off_the_ball + 1).min(20),
            2 => p.mental.composure = (p.mental.composure + 1).min(20),
            3 => p.technical.first_touch = (p.technical.first_touch + 1).min(20),
            4 => p.mental.anticipation = (p.mental.anticipation + 1).min(20),
            _ => p.physical.acceleration = (p.physical.acceleration + 1).min(20),
        },
    }
}
