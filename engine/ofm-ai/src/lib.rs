use ofm_core::{Club, Player, Position, TeamSide};
use ofm_match::{MatchEngine, TeamTalkKind, MAX_SUBS_PER_TEAM};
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

    // Underdog Giant-Killing Tactical Blueprint: when facing a massive favorite, defend in a
    // compact low-block out of possession and break fast with high-tempo direct counterattacks!
    if rep_diff <= -1200 {
        tactics.instructions.mentality = Mentality::Balanced;
        tactics.instructions.defensive_line = DefensiveLine::Low;
        tactics.instructions.pressing_intensity = PressingIntensity::LowBlock;
        tactics.instructions.passing_directness = PassingDirectness::Direct;
        tactics.instructions.tempo = Tempo::High;
        tactics.instructions.counter_attack = true;
        tactics.instructions.play_out_from_back = false;
        tactics.instructions.offside_trap = false;
        tactics.set_oop_formation(Some("5-3-2"));
    }

    tactics.auto_pick_lineup(squad);
    tactics
}

/// Evaluates an in-progress match for an AI-managed side (or user's Assistant Manager
/// when simulating to Full Time) and executes realistic team talks, tactical adjustments,
/// and fatigue/tactical substitutions symmetrically.
pub fn run_ai_in_match_management(engine: &mut MatchEngine, side: TeamSide, club: &Club) {
    if engine.is_finished() {
        return;
    }
    let minute = engine.match_minute();
    let (own_score, opp_score, subs_used) = match side {
        TeamSide::Home => (engine.home_score, engine.away_score, engine.home_subs_used),
        TeamSide::Away => (engine.away_score, engine.home_score, engine.away_subs_used),
    };
    let score_diff = own_score as i32 - opp_score as i32;

    // 0. Symmetric Half-Time team talk & 2nd-half touchline shout (range-checked so multi-minute steps never miss)
    if (45..=49).contains(&minute) {
        let talk = if score_diff <= -2 {
            TeamTalkKind::FireUp
        } else if score_diff == -1 {
            TeamTalkKind::DemandMore
        } else if score_diff == 0 {
            TeamTalkKind::Encourage
        } else if score_diff == 1 {
            TeamTalkKind::Focus
        } else {
            TeamTalkKind::Praise
        };
        let _ = engine.apply_team_talk(side, talk);
    } else if (70..=75).contains(&minute) {
        let shout = if score_diff < 0 {
            TeamTalkKind::FireUp
        } else if score_diff == 1 {
            TeamTalkKind::CalmDown
        } else {
            TeamTalkKind::Focus
        };
        let _ = engine.apply_team_talk(side, shout);
    }

    if minute < 55 {
        return;
    }

    // 1. Tactical adjustment around minute 65 and 78 based on scoreline (range-checked for multi-min steps)
    if (64..=67).contains(&minute) || (77..=81).contains(&minute) {
        let mut tactics = match side {
            TeamSide::Home => engine.home_tactics.clone(),
            TeamSide::Away => engine.away_tactics.clone(),
        };
        if score_diff < 0 {
            // Chasing a goal: raise mentality, tempo, and press
            let target_ment = if minute >= 77 {
                Mentality::VeryAttacking
            } else {
                Mentality::Attacking
            };
            if tactics.instructions.mentality != target_ment {
                tactics.instructions.mentality = target_ment;
                tactics.instructions.pressing_intensity = PressingIntensity::HighPress;
                tactics.instructions.tempo = Tempo::High;
                engine.apply_tactics(side, tactics);
            }
        } else if score_diff == 1 && minute >= 77 && club.manager.risk_tolerance < 0.70
            && tactics.instructions.mentality != Mentality::Defensive
        {
            // Protecting a narrow lead late on
            tactics.instructions.mentality = Mentality::Defensive;
            tactics.instructions.defensive_line = DefensiveLine::Low;
            tactics.instructions.pressing_intensity = PressingIntensity::MidBlock;
            tactics.instructions.tempo = Tempo::Slow;
            tactics.instructions.counter_attack = true;
            engine.apply_tactics(side, tactics);
        }
    }

    // 2. Fatigue / tactical substitutions at realistic intervals (incl. Extra Time)
    let target_subs_by_minute = match minute {
        60..=69 => 1,
        70..=77 => 2,
        78..=83 => 3,
        84..=95 => 4,
        96..=125 => 5,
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

    // Pick best matching substitute from bench: never put a striker into a defensive slot!
    // When trailing late, upgrade an attacking/midfield slot to a forward, but replace defenders like-for-like.
    let desired_pos = if score_diff < 0
        && minute >= 70
        && out_pos.category() == ofm_core::PositionCategory::Midfielder
    {
        Position::AM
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
    if offered_fee < 0 {
        return (false, "Invalid negative transfer fee.".to_string());
    }
    if seller_squad.len() <= 16 {
        return (
            false,
            format!(
                "{} cannot afford to lose {} with only {} players in their squad.",
                seller.name,
                player.name,
                seller_squad.len()
            ),
        );
    }
    let market_val = player.market_value(current_year, seller.reputation);
    let same_pos_count = seller_squad
        .iter()
        .filter(|p| p.position == player.position)
        .count();
    if player.position == Position::GK && same_pos_count <= 2 {
        return (
            false,
            format!("{} refuse to weaken their goalkeeper department.", seller.name),
        );
    }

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
    let seller_wage_bill: i64 = seller_squad.iter().map(|p| p.contract.weekly_wage).sum();
    if seller.finances.balance < 0 {
        required_mult -= 0.22; // Cash-strapped club actively needs to sell
    } else if seller.finances.balance < 5_000_000 {
        required_mult -= 0.14; // Financially pressured club sells closer to market value
    }
    if seller_wage_bill > seller.finances.wage_budget_weekly {
        required_mult -= 0.10; // Over wage budget -> eager to trim payroll
    }
    if seller.recruitment.buy_low_sell_high && offered_fee as f64 >= market_val as f64 * 1.15 {
        required_mult -= 0.08;
    }
    let years_left = player.contract.expiry_year.saturating_sub(current_year);
    if years_left <= 1 {
        required_mult -= 0.18; // Final year of contract
    }
    required_mult = required_mult.max(0.72);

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

/// Analyzes an AI club's current squad depth and quality relative to its reputation
/// and returns the highest-priority positional need (if any) for transfer recruitment.
pub fn identify_ai_transfer_need(club: &Club, squad: &[Player]) -> Option<Position> {
    if squad.len() >= 29 {
        return None;
    }

    // Target baseline CA expected for a starter at this club's stature
    let target_ca = (88.0 + (club.reputation as f32 / 10_000.0) * 62.0).clamp(95.0, 152.0);

    let groups: &[(&[Position], usize, Position)] = &[
        (&[Position::GK], 2, Position::GK),
        (&[Position::CB], 4, Position::CB),
        (&[Position::LB, Position::LWB], 2, Position::LB),
        (&[Position::RB, Position::RWB], 2, Position::RB),
        (&[Position::DM], 2, Position::DM),
        (&[Position::CM], 3, Position::CM),
        (&[Position::AM, Position::LM, Position::RM], 2, Position::AM),
        (&[Position::LW], 2, Position::LW),
        (&[Position::RW], 2, Position::RW),
        (&[Position::ST], 2, Position::ST),
    ];

    let mut best_need: Option<(f32, Position)> = None;
    for &(positions, min_depth, recruit_pos) in groups {
        let mut group_cas: Vec<u8> = squad
            .iter()
            .filter(|p| positions.contains(&p.position))
            .map(|p| p.current_ability())
            .collect();
        group_cas.sort_unstable_by(|a, b| b.cmp(a));

        let count = group_cas.len();
        let top_ca = group_cas.first().copied().unwrap_or(60) as f32;
        let depth_deficit = if count < min_depth {
            (min_depth - count) as f32 * 22.0
        } else {
            0.0
        };
        let quality_deficit = (target_ca - top_ca).max(0.0);
        let score = depth_deficit + quality_deficit;

        if score > 6.0 && best_need.map(|(s, _)| score > s).unwrap_or(true) {
            best_need = Some((score, recruit_pos));
        }
    }

    best_need.map(|(_, pos)| pos)
}

/// Scores how suitable a transfer target is for a specific AI buying club based on
/// positional fit, recruitment philosophy (age range, youth focus), and financial feasibility.
pub fn score_ai_transfer_target(
    buyer: &Club,
    needed_pos: Position,
    candidate: &Player,
    estimated_fee: i64,
    current_year: u32,
) -> Option<f32> {
    if candidate.position != needed_pos && candidate.position_familiarity(needed_pos) < 0.65 {
        return None;
    }
    if estimated_fee > buyer.finances.transfer_budget {
        return None;
    }

    let age = candidate.age_in_year(current_year);
    if age > 33 {
        return None;
    }
    let ca = candidate.current_ability() as f32;
    let target_ca = (88.0 + (buyer.reputation as f32 / 10_000.0) * 62.0).clamp(95.0, 152.0);
    // Avoid buying players massively below club level or unrealistically above club reputation
    if ca < target_ca - 16.0 || ca > target_ca + 18.0 {
        return None;
    }

    let mut score = ca;
    if age >= buyer.recruitment.target_age_min as u32 && age <= buyer.recruitment.target_age_max as u32 {
        score += 12.0;
    }
    if age <= 22 && buyer.recruitment.youth_focus > 0.55 {
        score += 14.0 * buyer.recruitment.youth_focus;
    }
    if candidate.club_id.is_none() {
        score += 10.0; // Free agents are attractive value
    }
    if candidate.position == needed_pos {
        score += 8.0;
    }
    Some(score)
}
