use ofm_core::{Club, Fixture, LeagueTableRow, Player};
use ofm_tactics::{DefensiveLine, Mentality, PassingDirectness, PressingIntensity, TeamTactics};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PressTone {
    Assertive,
    Measured,
    Cautious,
}

impl PressTone {
    pub fn from_str_opt(s: &str) -> Option<Self> {
        match s {
            "Assertive" => Some(Self::Assertive),
            "Measured" => Some(Self::Measured),
            "Cautious" => Some(Self::Cautious),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PressOption {
    pub tone: PressTone,
    pub tone_label: String,
    pub quote: String,
    pub projected_effect: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PressQuestion {
    pub id: String,
    pub journalist: String,
    pub outlet: String,
    pub topic: String,
    pub question: String,
    pub options: Vec<PressOption>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PressConferencePack {
    pub matchday: u32,
    pub already_completed: bool,
    pub context_banner: String,
    pub questions: Vec<PressQuestion>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PressConferenceOutcome {
    pub headline: String,
    pub summary: String,
    pub morale_delta: f32,
    pub media_delta: f32,
    pub reputation_delta: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssistantBriefing {
    pub fixture_label: String,
    pub opponent_name: String,
    pub opponent_formation: String,
    pub opponent_style_summary: String,
    pub danger_man: String,
    pub tactical_advice: Vec<String>,
    pub fitness_warnings: Vec<String>,
}

/// Generates a 100% grounded pre-match tactical dossier from the real opponent's
/// tactics, league position, player attributes, and user squad condition.
#[allow(clippy::too_many_arguments)]
pub fn build_assistant_briefing(
    user_club: &Club,
    user_squad: &[Player],
    user_tactics: &TeamTactics,
    next_fixture: Option<&Fixture>,
    opponent_club: Option<&Club>,
    opponent_squad: &[Player],
    opponent_tactics: Option<&TeamTactics>,
    table: &[LeagueTableRow],
) -> AssistantBriefing {
    let Some(fx) = next_fixture else {
        return AssistantBriefing {
            fixture_label: "Season Complete".to_string(),
            opponent_name: "None Scheduled".to_string(),
            opponent_formation: "—".to_string(),
            opponent_style_summary: "All scheduled matches for this campaign are complete. Review awards and advance to the new season.".to_string(),
            danger_man: "—".to_string(),
            tactical_advice: vec![
                "Use the off-season rollover to integrate youth academy graduates and review expiring contracts.".to_string(),
            ],
            fitness_warnings: Vec::new(),
        };
    };

    let opp_name = opponent_club
        .map(|c| c.name.clone())
        .unwrap_or_else(|| "Upcoming Opponent".to_string());
    let venue = if fx.home_club_id == user_club.id {
        "Home"
    } else {
        "Away"
    };
    let comp_label = fx
        .round_label
        .clone()
        .unwrap_or_else(|| format!("Matchday {}", fx.matchday));
    let fixture_label = format!("{} ({}) — {} on {}", opp_name, venue, comp_label, fx.date);

    let opp_form = opponent_tactics
        .map(|t| {
            if let Some(ref oop) = t.oop_formation_name {
                format!("{} (defends {})", t.formation_name, oop)
            } else {
                t.formation_name.clone()
            }
        })
        .unwrap_or_else(|| "4-3-3".to_string());

    let mut advice = Vec::new();
    let style_summary = if let Some(ot) = opponent_tactics {
        let ins = &ot.instructions;
        let line_txt = match ins.defensive_line {
            DefensiveLine::VeryHigh | DefensiveLine::High => {
                advice.push(
                    "Their high defensive line leaves space in behind — consider Direct passing or pacy forwards running the channels.".to_string(),
                );
                "high defensive line"
            }
            DefensiveLine::VeryLow | DefensiveLine::Low => {
                advice.push(
                    "They defend in a deep block — stretch them with Wide playing width and patient short combinations around the box.".to_string(),
                );
                "deep defensive block"
            }
            DefensiveLine::Standard => "balanced mid-block line",
        };
        let press_txt = match ins.pressing_intensity {
            PressingIntensity::Gegenpress | PressingIntensity::HighPress => {
                advice.push(
                    "Expect aggressive counter-pressing — play composed ball-playing defenders or bypass the first press with direct switches.".to_string(),
                );
                "aggressive pressing"
            }
            PressingIntensity::LowBlock => {
                advice.push(
                    "They concede midfield territory — push your fullbacks higher and dominate possession in their half.".to_string(),
                );
                "passive pressing"
            }
            _ => "moderate pressing",
        };
        let ment_txt = match ins.mentality {
            Mentality::VeryAttacking | Mentality::Attacking => "front-foot attacking approach",
            Mentality::Defensive | Mentality::VeryDefensive => "cautious, counter-focused setup",
            Mentality::Balanced => "measured balanced mentality",
        };
        let pass_txt = match ins.passing_directness {
            PassingDirectness::Direct => "direct vertical progression",
            PassingDirectness::Short => "short possession build-up",
            PassingDirectness::Balanced => "mixed passing tempo",
        };
        format!(
            "{} set up in a {} with a {}, {}, {}, and {}.",
            opp_name, opp_form, ment_txt, line_txt, press_txt, pass_txt
        )
    } else {
        format!("{} are expected to line up in a balanced shape.", opp_name)
    };

    // Identify real outfield danger man from opponent squad (exclude GKs unless no outfielders available)
    let danger = opponent_squad
        .iter()
        .filter(|p| p.is_available() && p.position != ofm_core::Position::GK)
        .max_by(|a, b| {
            let score = |p: &Player| {
                let atk_bias = match p.position.category() {
                    ofm_core::PositionCategory::Forward => 6.0,
                    ofm_core::PositionCategory::Midfielder => 3.5,
                    _ => 0.0,
                };
                p.current_ability() as f32
                    + atk_bias
                    + p.season_stats.goals as f32 * 5.0
                    + p.season_stats.assists as f32 * 3.5
            };
            score(a).total_cmp(&score(b))
        })
        .or_else(|| opponent_squad.iter().filter(|p| p.is_available()).max_by_key(|p| p.current_ability()));

    let danger_man = if let Some(dp) = danger {
        if dp.season_stats.appearances == 0 {
            advice.push(format!(
                "Key threat: {} ({}) leads their frontline quality — consider tight marking or showing onto weaker foot in Opposition Instructions.",
                dp.name,
                dp.position.short_label(),
            ));
            format!(
                "{} ({}) — key attacking outlet ahead of season opener",
                dp.name,
                dp.position.short_label(),
            )
        } else {
            advice.push(format!(
                "Key threat: {} ({}, {}G/{}A in {} apps). Consider tight marking or showing onto weaker foot in Opposition Instructions.",
                dp.name,
                dp.position.short_label(),
                dp.season_stats.goals,
                dp.season_stats.assists,
                dp.season_stats.appearances
            ));
            format!(
                "{} ({}) — {} goals, {} assists, {:.2} avg rating",
                dp.name,
                dp.position.short_label(),
                dp.season_stats.goals,
                dp.season_stats.assists,
                dp.season_stats.average_rating()
            )
        }
    } else {
        "Balanced collective threat".to_string()
    };

    if let (Some(u_row), Some(o_row)) = (
        table.iter().find(|r| r.club_id == user_club.id),
        opponent_club.and_then(|oc| table.iter().find(|r| r.club_id == oc.id)),
    ) {
        if u_row.played >= 3 && o_row.played >= 3 && o_row.position + 5 < u_row.position {
            advice.push(format!(
                "{} sit #{} ({} pts) vs our #{} — staying compact early and capitalizing on transitions can spring an upset.",
                opp_name, o_row.position, o_row.points, u_row.position
            ));
        } else if u_row.played < 3 {
            if let Some(oc) = opponent_club {
                if oc.reputation > user_club.reputation + 700 {
                    advice.push(format!(
                        "{} enter with higher top-flight pedigree — stay compact defensively in the opening 20 minutes and strike on transitions.",
                        opp_name
                    ));
                }
            }
        }
    }

    // Real fitness & availability warnings from user starting XI
    let mut fitness_warnings = Vec::new();
    for slot in &user_tactics.slots {
        if let Some(ref pid) = slot.player_id {
            if let Some(p) = user_squad.iter().find(|sp| &sp.id == pid) {
                if p.suspended_matches > 0 {
                    fitness_warnings.push(format!(
                        "{} ({}) is SUSPENDED ({} match{}) and must be replaced in the XI.",
                        p.name,
                        slot.label,
                        p.suspended_matches,
                        if p.suspended_matches == 1 { "" } else { "es" }
                    ));
                } else if p.injury_days_remaining > 0 {
                    fitness_warnings.push(format!(
                        "{} ({}) is INJURED ({}d remaining) and must be replaced in the XI.",
                        p.name,
                        slot.label,
                        p.injury_days_remaining
                    ));
                } else if p.condition < 0.78 {
                    fitness_warnings.push(format!(
                        "{} ({}) is fatigued at {:.0}% condition — consider rotating or resting from training.",
                        p.name,
                        slot.label,
                        p.condition * 100.0
                    ));
                }
            }
        }
    }

    AssistantBriefing {
        fixture_label,
        opponent_name: opp_name,
        opponent_formation: opp_form,
        opponent_style_summary: style_summary,
        danger_man,
        tactical_advice: advice,
        fitness_warnings,
    }
}

/// Generates 3 data-grounded press conference questions strictly referencing actual
/// league position, next opponent, star performer, and squad health.
#[allow(clippy::too_many_arguments)]
pub fn build_press_conference(
    matchday: u32,
    already_completed: bool,
    user_club: &Club,
    user_squad: &[Player],
    next_fixture: Option<&Fixture>,
    opponent_club: Option<&Club>,
    table: &[LeagueTableRow],
    board_score: u8,
    tier: u8,
) -> PressConferencePack {
    let u_row = table.iter().find(|r| r.club_id == user_club.id);
    let played = u_row.map(|r| r.played).unwrap_or(0);
    let pos = u_row.map(|r| r.position).unwrap_or(8);
    let pts = u_row.map(|r| r.points).unwrap_or(0);
    let opp_name = opponent_club
        .map(|c| c.name.clone())
        .unwrap_or_else(|| "our next opponent".to_string());

    let context_banner = if let Some(fx) = next_fixture {
        let comp = fx
            .round_label
            .clone()
            .unwrap_or_else(|| format!("Matchday {}", fx.matchday));
        format!("Pre-Match Media Briefing — {} vs {} ({})", user_club.name, opp_name, comp)
    } else {
        format!("End-of-Season Media Review — {} (#{} place, {} pts)", user_club.name, pos, pts)
    };

    // Question 1: Upcoming opponent & expectations (pre-season neutral when played == 0)
    let q1 = PressQuestion {
        id: "q_matchup".to_string(),
        journalist: "Elena Morales".to_string(),
        outlet: "Valoria Football Gazette".to_string(),
        topic: "Matchday Expectations".to_string(),
        question: if next_fixture.is_some() && played == 0 {
            format!(
                "Ahead of {}'s opening match of the campaign against {}, how confident are you that the squad is ready to set the tone?",
                user_club.name, opp_name
            )
        } else if next_fixture.is_some() {
            format!(
                "With {} sitting {} on {} points ahead of facing {}, how confident are you of taking control of this match?",
                user_club.name, crate::career::ordinal(pos), pts, opp_name
            )
        } else {
            format!(
                "Wrapping up the season in {} place with {} points, how do you assess the squad's campaign?",
                crate::career::ordinal(pos), pts
            )
        },
        options: vec![
            PressOption {
                tone: PressTone::Assertive,
                tone_label: "Assertive".to_string(),
                quote: format!(
                    "We respect {}, but if we execute our game plan at full intensity we expect to impose ourselves and win.",
                    opp_name
                ),
                projected_effect: "+Morale for ambitious players, +Media standing (slight pressure)".to_string(),
            },
            PressOption {
                tone: PressTone::Measured,
                tone_label: "Measured".to_string(),
                quote: "Every match at this level is decided by small details. We have prepared thoroughly and will focus on our own performance.".to_string(),
                projected_effect: "Steady morale boost across squad, professional board impression".to_string(),
            },
            PressOption {
                tone: PressTone::Cautious,
                tone_label: "Cautious".to_string(),
                quote: format!(
                    "{} are a difficult opponent and we cannot take anything for granted — staying disciplined defensively comes first.",
                    opp_name
                ),
                projected_effect: "Relieves matchday pressure; modest morale response".to_string(),
            },
        ],
    };

    // Question 2: Top outfield performer OR injury/suspension list (100% real squad data)
    let top_player = user_squad
        .iter()
        .filter(|p| p.position != ofm_core::Position::GK)
        .max_by(|a, b| {
            a.season_stats
                .goals
                .cmp(&b.season_stats.goals)
                .then_with(|| a.season_stats.assists.cmp(&b.season_stats.assists))
                .then_with(|| a.current_ability().cmp(&b.current_ability()))
        })
        .or_else(|| user_squad.iter().max_by_key(|p| p.current_ability()));
    let injured_count = user_squad.iter().filter(|p| !p.is_available()).count();

    let q2 = if injured_count >= 2 {
        PressQuestion {
            id: "q_squad_depth".to_string(),
            journalist: "Marcus Thorne".to_string(),
            outlet: "Pitchside Wire".to_string(),
            topic: "Squad Fitness & Rotation".to_string(),
            question: format!(
                "You currently have {} players sidelined in the treatment room. Does this stretch your squad depth heading into the next fixture?",
                injured_count
            ),
            options: vec![
                PressOption {
                    tone: PressTone::Assertive,
                    tone_label: "Back Squad Depth".to_string(),
                    quote: "Injuries are part of football and give other players a real chance to stake a claim in the starting eleven.".to_string(),
                    projected_effect: "+Morale for rotation players, strong leadership signal".to_string(),
                },
                PressOption {
                    tone: PressTone::Measured,
                    tone_label: "Trust Medical Team".to_string(),
                    quote: "Our medical staff are managing workloads carefully and we will only select players who are genuinely ready to compete.".to_string(),
                    projected_effect: "Balanced positive reception from squad & board".to_string(),
                },
                PressOption {
                    tone: PressTone::Cautious,
                    tone_label: "Acknowledge Strain".to_string(),
                    quote: "Losing multiple players is never ideal, so we may need to manage our tempo carefully over the 90 minutes.".to_string(),
                    projected_effect: "Lowers external expectations; neutral morale".to_string(),
                },
            ],
        }
    } else if let Some(star) = top_player {
        let has_contrib = star.season_stats.goals > 0 || star.season_stats.assists > 0;
        PressQuestion {
            id: "q_star_player".to_string(),
            journalist: "Marcus Thorne".to_string(),
            outlet: "Pitchside Wire".to_string(),
            topic: "Key Player Spotlight".to_string(),
            question: if has_contrib {
                format!(
                    "{} has contributed {} goal{} and {} assist{} so far this season. How vital is their influence on your tactical setup?",
                    star.name,
                    star.season_stats.goals,
                    if star.season_stats.goals == 1 { "" } else { "s" },
                    star.season_stats.assists,
                    if star.season_stats.assists == 1 { "" } else { "s" }
                )
            } else {
                format!(
                    "As one of the squad's standout {} players, how central is {} ({}) to your tactical blueprint this season?",
                    star.position.short_label(),
                    star.name,
                    star.position.short_label()
                )
            },
            options: vec![
                PressOption {
                    tone: PressTone::Assertive,
                    tone_label: "Praise Publicly".to_string(),
                    quote: format!(
                        "{} has been outstanding in training and matches — when they play with this conviction, they raise everyone around them.",
                        star.name
                    ),
                    projected_effect: "Strong morale boost for key players & squad confidence".to_string(),
                },
                PressOption {
                    tone: PressTone::Measured,
                    tone_label: "Credit Team Effort".to_string(),
                    quote: format!(
                        "{} deserves credit, but those numbers come from the collective movement and work rate of the entire team.",
                        star.name
                    ),
                    projected_effect: "Broad dressing-room unity & cohesion support".to_string(),
                },
                PressOption {
                    tone: PressTone::Cautious,
                    tone_label: "Demand Consistency".to_string(),
                    quote: "We know the quality is there, and the challenge now is maintaining that standard week after week.".to_string(),
                    projected_effect: "Appeals to high-professionalism players; keeps feet grounded".to_string(),
                },
            ],
        }
    } else {
        PressQuestion {
            id: "q_tactics".to_string(),
            journalist: "Marcus Thorne".to_string(),
            outlet: "Pitchside Wire".to_string(),
            topic: "Tactical Identity".to_string(),
            question: "Supporters have noticed clear structural adjustments on the pitch lately. Are you satisfied with how the squad is absorbing your tactics?".to_string(),
            options: vec![
                PressOption {
                    tone: PressTone::Assertive,
                    tone_label: "Confident".to_string(),
                    quote: "The players are buying into our principles and you can see our tactical identity sharpening every week.".to_string(),
                    projected_effect: "+Morale, +Media standing".to_string(),
                },
                PressOption {
                    tone: PressTone::Measured,
                    tone_label: "Balanced".to_string(),
                    quote: "There is good progress, though we always refine our details based on the opposition.".to_string(),
                    projected_effect: "Steady squad morale".to_string(),
                },
                PressOption {
                    tone: PressTone::Cautious,
                    tone_label: "Demanding".to_string(),
                    quote: "We still have work to do out of possession before I will be completely satisfied.".to_string(),
                    projected_effect: "Professional response; slight pressure".to_string(),
                },
            ],
        }
    };

    // Question 3: Board & ambition pressure
    let q3 = PressQuestion {
        id: "q_ambition".to_string(),
        journalist: "David Kowalski".to_string(),
        outlet: "Continental Sport Daily".to_string(),
        topic: "Board & Season Targets".to_string(),
        question: if board_score >= 70 {
            format!(
                "With board confidence high and the club's target set to '{}', are you looking to push even further this season?",
                user_club.board_expectation.label_for_tier(tier)
            )
        } else {
            format!(
                "There is scrutiny around the club's target to '{}'. Do you feel the backing of the boardroom right now?",
                user_club.board_expectation.label_for_tier(tier)
            )
        },
        options: vec![
            PressOption {
                tone: PressTone::Assertive,
                tone_label: "Show Ambition".to_string(),
                quote: "We are not here just to make up the numbers — our ambition is to finish as high as our performances can carry us.".to_string(),
                projected_effect: "+Reputation & supporter enthusiasm".to_string(),
            },
            PressOption {
                tone: PressTone::Measured,
                tone_label: "One Game at a Time".to_string(),
                quote: "Our dialogue with the board is constructive. We judge ourselves on consistent performances one fixture at a time.".to_string(),
                projected_effect: "Positive board & media impression".to_string(),
            },
            PressOption {
                tone: PressTone::Cautious,
                tone_label: "Manage Expectations".to_string(),
                quote: "Building a sustainable project takes patience, and we need to stay realistic through the ups and downs of a long season.".to_string(),
                projected_effect: "Tempers pressure; neutral media impact".to_string(),
            },
        ],
    };

    PressConferencePack {
        matchday,
        already_completed,
        context_banner,
        questions: vec![q1, q2, q3],
    }
}

pub fn resolve_press_conference(
    tones: &[PressTone],
    user_club_name: &str,
    manager_name: &str,
    board_score: u8,
) -> PressConferenceOutcome {
    let mut assertive = 0_i32;
    let mut measured = 0_i32;
    let mut cautious = 0_i32;
    for t in tones {
        match t {
            PressTone::Assertive => assertive += 1,
            PressTone::Measured => measured += 1,
            PressTone::Cautious => cautious += 1,
        }
    }

    let (morale_delta, media_delta, rep_delta, headline, summary) = if assertive >= 2 {
        let bonus = if board_score >= 55 { 0.032 } else { 0.015 };
        (
            bonus,
            0.035,
            25,
            format!("{} Boss {} Projects Confidence Ahead of Action", user_club_name, manager_name),
            format!(
                "{} struck a bold, front-foot tone with reporters, backing the squad's mentality and raising dressing-room belief.",
                manager_name
            ),
        )
    } else if measured >= 2 || (assertive == 1 && measured == 1 && cautious == 1) {
        (
            0.025,
            0.028,
            15,
            format!("Composed {} Keeps {} Focused on the Pitch", manager_name, user_club_name),
            format!(
                "{} handled the media room with calm authority, earning praise from the boardroom and keeping the dressing room settled.",
                manager_name
            ),
        )
    } else {
        (
            0.010,
            0.010,
            5,
            format!("{} Plays Down Pressure at {}", manager_name, user_club_name),
            format!(
                "{} delivered a disciplined, low-key briefing aimed at taking pressure off the players before kickoff.",
                manager_name
            ),
        )
    };

    PressConferenceOutcome {
        headline,
        summary,
        morale_delta,
        media_delta,
        reputation_delta: rep_delta,
    }
}
