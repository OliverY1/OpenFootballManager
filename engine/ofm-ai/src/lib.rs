use ofm_core::{Club, Player, Position, TeamSide};
use ofm_match::{MatchEngine, MAX_SUBS_PER_TEAM};
use ofm_tactics::{
    DefensiveLine, Mentality, PassingDirectness, PlayingWidth, PressingIntensity, TeamInstructions,
    TeamTactics, Tempo,
};

/// Generates a match-ready `TeamTactics` for an AI-managed club based on its
/// manager's philosophy, squad composition, venue, and opponent stature.
pub fn build_ai_tactics(
    club: &Club,
    squad: &[Player],
    opponent_reputation: u32,
    is_home: bool,
) -> TeamTactics {
    let mgr = &club.manager;
    let rep_diff = club.reputation as i32 - opponent_reputation as i32 + if is_home { 300 } else { -300 };

    // Choose preferred or secondary formation depending on match context
    let formation_name = if rep_diff < -900 && mgr.adaptability > 0.55 {
        mgr.secondary_formation.as_str()
    } else {
        mgr.preferred_formation.as_str()
    };

    let mut tactics = TeamTactics::from_formation(formation_name);

    // Derive instructions from manager biases + match context
    let context_ment = if rep_diff > 700 {
        1
    } else if rep_diff < -700 {
        -1
    } else {
        0
    };
    let ment_level = (mgr.mentality_bias as i32 + context_ment).clamp(-2, 2);
    let press_level = (mgr.pressing_bias as i32 + if is_home { 0 } else { -1 }).clamp(-2, 2);
    let direct_level = (mgr.directness_bias as i32).clamp(-1, 1);

    tactics.instructions = TeamInstructions {
        mentality: match ment_level {
            -2 => Mentality::VeryDefensive,
            -1 => Mentality::Defensive,
            0 => Mentality::Balanced,
            1 => Mentality::Attacking,
            _ => Mentality::VeryAttacking,
        },
        defensive_line: match (ment_level + press_level).clamp(-3, 3) {
            -3 | -2 => DefensiveLine::Low,
            -1 | 0 => DefensiveLine::Standard,
            1 | 2 => DefensiveLine::High,
            _ => DefensiveLine::VeryHigh,
        },
        pressing_intensity: match press_level {
            -2 => PressingIntensity::LowBlock,
            -1 => PressingIntensity::MidBlock,
            0 => PressingIntensity::Balanced,
            1 => PressingIntensity::HighPress,
            _ => PressingIntensity::Gegenpress,
        },
        playing_width: if matches!(formation_name, "4-3-3" | "3-4-3" | "4-4-2") {
            PlayingWidth::Wide
        } else if matches!(formation_name, "5-3-2") {
            PlayingWidth::Narrow
        } else {
            PlayingWidth::Standard
        },
        passing_directness: match direct_level {
            -1 => PassingDirectness::Short,
            0 => PassingDirectness::Balanced,
            _ => PassingDirectness::Direct,
        },
        tempo: if press_level >= 1 || mgr.risk_tolerance > 0.65 {
            Tempo::High
        } else if direct_level < 0 && ment_level <= 0 {
            Tempo::Slow
        } else {
            Tempo::Standard
        },
        counter_attack: ment_level <= 0 && direct_level >= 0,
        play_out_from_back: direct_level <= 0 && club.reputation >= 6500,
        offside_trap: press_level >= 1 && mgr.tactical_knowledge >= 14,
    };

    tactics.auto_pick_lineup(squad);
    tactics
}

/// Evaluates an in-progress match for an AI-managed side and executes realistic
/// in-game tactical adjustments and fatigue/tactical substitutions.
pub fn run_ai_in_match_management(engine: &mut MatchEngine, side: TeamSide, club: &Club) {
    let minute = engine.match_minute();
    if minute < 55 || engine.is_finished() {
        return;
    }

    let (own_score, opp_score, subs_used) = match side {
        TeamSide::Home => (engine.home_score, engine.away_score, engine.home_subs_used),
        TeamSide::Away => (engine.away_score, engine.home_score, engine.away_subs_used),
    };
    let score_diff = own_score as i32 - opp_score as i32;

    // 1. Tactical adjustment around minute 65 and 78 based on scoreline
    if minute == 65 || minute == 78 {
        let mut tactics = match side {
            TeamSide::Home => engine.home_tactics.clone(),
            TeamSide::Away => engine.away_tactics.clone(),
        };
        if score_diff < 0 {
            // Chasing a goal: raise mentality, tempo, and press
            tactics.instructions.mentality = if minute >= 78 {
                Mentality::VeryAttacking
            } else {
                Mentality::Attacking
            };
            tactics.instructions.pressing_intensity = PressingIntensity::HighPress;
            tactics.instructions.tempo = Tempo::High;
            engine.apply_tactics(side, tactics);
        } else if score_diff == 1 && minute >= 78 && club.manager.risk_tolerance < 0.70 {
            // Protecting a narrow lead late on
            tactics.instructions.mentality = Mentality::Defensive;
            tactics.instructions.defensive_line = DefensiveLine::Low;
            tactics.instructions.pressing_intensity = PressingIntensity::MidBlock;
            tactics.instructions.tempo = Tempo::Slow;
            tactics.instructions.counter_attack = true;
            engine.apply_tactics(side, tactics);
        }
    }

    // 2. Fatigue / tactical substitutions at realistic intervals (mins 60, 70, 78, 84)
    let target_subs_by_minute = match minute {
        60..=69 => 1,
        70..=77 => 2,
        78..=83 => 3,
        84..=95 => 4,
        _ => 0,
    };

    if subs_used >= target_subs_by_minute || subs_used >= MAX_SUBS_PER_TEAM {
        return;
    }

    let range = match side {
        TeamSide::Home => 0..11,
        TeamSide::Away => 11..22,
    };

    // Find most fatigued / yellow-carded outfield player on pitch
    let candidate_out = engine.players[range]
        .iter()
        .filter(|p| !p.is_gk() && !p.sent_off && p.is_on_pitch)
        .min_by(|a, b| {
            let sa = a.stamina - (a.yellow_cards as f32) * 0.12;
            let sb = b.stamina - (b.yellow_cards as f32) * 0.12;
            sa.partial_cmp(&sb).unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|p| (p.player.id.clone(), p.player.position, p.stamina));

    let Some((out_id, out_pos, out_stamina)) = candidate_out else {
        return;
    };

    if out_stamina > 0.78 && score_diff >= 0 && minute < 78 {
        return;
    }

    let bench = match side {
        TeamSide::Home => &engine.home_bench,
        TeamSide::Away => &engine.away_bench,
    };

    // Pick best matching substitute from bench (prefer attacking sub if trailing)
    let desired_pos = if score_diff < 0 && minute >= 70 && out_pos.category() != ofm_core::PositionCategory::Forward {
        Position::ST
    } else {
        out_pos
    };

    let candidate_in = bench
        .iter()
        .filter(|p| p.position != Position::GK)
        .max_by(|a, b| {
            let sa = a.position_familiarity(desired_pos) * 0.6 + (a.current_ability() as f32 / 200.0) * 0.4;
            let sb = b.position_familiarity(desired_pos) * 0.6 + (b.current_ability() as f32 / 200.0) * 0.4;
            sa.partial_cmp(&sb).unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|p| p.id.clone());

    if let Some(in_id) = candidate_in {
        let _ = engine.make_substitution(side, &out_id, &in_id);
    }
}

/// Evaluates whether an AI selling club accepts a transfer or loan offer based on
/// market valuation, squad depth, club finances, and player importance.
pub fn evaluate_transfer_offer_for_seller(
    seller: &Club,
    seller_squad: &[Player],
    player: &Player,
    offered_fee: i64,
    is_loan: bool,
    current_year: u32,
) -> (bool, String) {
    let market_val = player.market_value(current_year, seller.reputation);
    let same_pos_count = seller_squad
        .iter()
        .filter(|p| p.position == player.position)
        .count();

    if is_loan {
        // Only loan out fringe or young players if depth allows
        let age = player.age_in_year(current_year);
        if same_pos_count <= 2 && player.current_ability() >= 120 {
            return (
                false,
                format!("{} consider {} too important to the first team to loan out.", seller.name, player.name),
            );
        }
        if age <= 23 || offered_fee >= (market_val / 10) {
            return (
                true,
                format!("{} have accepted the loan proposal for {}.", seller.name, player.name),
            );
        }
        return (
            false,
            format!("{} rejected the loan proposal for {} — they prefer a permanent transfer.", seller.name, player.name),
        );
    }

    // Permanent transfer evaluation
    let mut required_mult = 1.05_f64;
    if same_pos_count <= 2 {
        required_mult += 0.25; // Scarcity premium
    }
    if seller.finances.balance < 5_000_000 {
        required_mult -= 0.15; // Financially pressured club sells closer to market value
    }
    if seller.recruitment.buy_low_sell_high && offered_fee as f64 >= market_val as f64 * 1.15 {
        required_mult -= 0.08;
    }
    let years_left = player.contract.expiry_year.saturating_sub(current_year);
    if years_left <= 1 {
        required_mult -= 0.18; // Final year of contract
    }

    let min_acceptable = ((market_val as f64 * required_mult) / 50_000.0).round() as i64 * 50_000;
    if offered_fee >= min_acceptable {
        (
            true,
            format!("{} have accepted your offer of ${:.2}M for {}.", seller.name, offered_fee as f64 / 1_000_000.0, player.name),
        )
    } else {
        (
            false,
            format!(
                "{} rejected the bid for {}. They value the player closer to ${:.2}M.",
                seller.name,
                player.name,
                min_acceptable as f64 / 1_000_000.0
            ),
        )
    }
}
