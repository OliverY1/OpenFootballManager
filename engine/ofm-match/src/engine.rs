use crate::ball::{Ball, FlightKind};
use crate::conditions::{MatchConditions, RefereeProfile, TeamTalkEffect, TeamTalkKind};
use crate::decisions::{
    choose_ball_carrier_action, execute_clearance, execute_pass, execute_shot, CarrierAction,
};
use crate::player_agent::{MatchPlayer, PlayerActionState};
use crate::positioning::{
    attack_direction, attacking_goal_x, average_defensive_line_rel_x, build_team_movement_plan, PassRun,
    compute_off_ball_target, defending_goal_x, rel_to_world_x, rel_to_world_y, world_to_rel_x,
};
use ofm_analytics::{
    aggregate_match_stats, MatchStatsReport, MatchTelemetry, PlayerParticipantMeta,
};
use ofm_core::{
    is_in_penalty_area, DeterministicRng, MatchEvent, MatchEventKind, Player, ShotContext, ShotType,
    TeamSide,
    Vec2, Vec3, GOAL_HEIGHT, GOAL_Y_MAX, GOAL_Y_MIN, HALF_LENGTH, HALF_WIDTH, PENALTY_SPOT_DIST,
    PITCH_LENGTH, PITCH_WIDTH,
};
use ofm_tactics::{CornerRoutine, FreeKickRoutine, TeamTactics};
use serde::{Deserialize, Serialize};

pub const DT: f32 = 0.1; // 10 Hz fixed timestep (10 physics ticks per real second)
pub const TICKS_PER_MINUTE: u32 = 150; // 15 real-life seconds at 1x normal speed = 1 match minute
pub const HALF_DURATION_TICKS: u32 = 45 * TICKS_PER_MINUTE; // 6,750 ticks (11.25 real min at 1x)
pub const ET_HALF_DURATION_TICKS: u32 = 15 * TICKS_PER_MINUTE; // 2,250 ticks (3.75 real min at 1x)
pub const MAX_SUBS_PER_TEAM: u8 = 5;
/// Base chance that an opponent in a moving pass's lane cuts it out (calibrated, M4).
const INTERCEPT_BASE: f32 = 0.15;
/// Share of the home advantage bonus that also lifts the home team's matchday form (M16).
const HOME_FORM_SHARE: f32 = 0.35;
/// Spread of each team's day-to-day form. Wider means more upsets (M17).
const TEAM_FORM_STD: f32 = 0.045;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MatchPhase {
    PreKickoff,
    LivePlay,
    SetPiece(SetPieceKind),
    HalfTime,
    FullTime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SetPieceKind {
    Kickoff,
    ThrowIn,
    GoalKick,
    Corner,
    FreeKick,
    Penalty,
}

#[derive(Debug, Clone)]
pub struct PendingSetPiece {
    pub kind: SetPieceKind,
    pub team: TeamSide,
    pub spot: Vec2,
    pub timer: f32,
}

#[derive(Debug, Clone)]
pub struct TeamMatchSetup {
    pub club_id: String,
    pub club_name: String,
    pub short_name: String,
    pub primary_color: String,
    pub secondary_color: String,
    pub tactics: TeamTactics,
    pub squad: Vec<Player>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerSnapshot {
    pub id: String,
    pub name: String,
    pub shirt_number: u8,
    pub team: TeamSide,
    pub slot_index: usize,
    pub role: String,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub facing: f32,
    pub stamina: f32,
    pub state: PlayerActionState,
    pub has_ball: bool,
    pub yellow_cards: u8,
    pub sent_off: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BallSnapshot {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub spin: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchSnapshot {
    pub tick: u32,
    pub minute: u32,
    pub second: u32,
    pub half: u8,
    pub phase: MatchPhase,
    pub home_score: u8,
    pub away_score: u8,
    pub home_xg: f32,
    pub away_xg: f32,
    pub home_possession_pct: f32,
    pub away_possession_pct: f32,
    pub home_subs_used: u8,
    pub away_subs_used: u8,
    pub ball: BallSnapshot,
    pub players: Vec<PlayerSnapshot>,
    pub new_events: Vec<MatchEvent>,
    pub is_finished: bool,
    pub conditions: MatchConditions,
    pub referee: RefereeProfile,
    /// True when action is in an attacking box, set piece, or major event occurred (drives Highlight Modes).
    pub is_highlight_moment: bool,
    pub is_knockout: bool,
    pub went_to_extra_time: bool,
    pub penalties_home: Option<u8>,
    pub penalties_away: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchResult {
    pub home_club_id: String,
    pub away_club_id: String,
    pub home_score: u8,
    pub away_score: u8,
    pub went_to_extra_time: bool,
    pub penalties_home: Option<u8>,
    pub penalties_away: Option<u8>,
    pub stats: MatchStatsReport,
    pub events: Vec<MatchEvent>,
    pub seed: u64,
    pub final_stamina: std::collections::BTreeMap<String, f32>,
}

pub struct MatchEngine {
    pub home_club_id: String,
    pub away_club_id: String,
    pub home_club_name: String,
    pub away_club_name: String,
    pub home_tactics: TeamTactics,
    pub away_tactics: TeamTactics,
    pub home_bench: Vec<Player>,
    pub away_bench: Vec<Player>,

    pub players: Vec<MatchPlayer>, // 0..11 home, 11..22 away (plus subbed-off tracked in archive)
    pub subbed_off_players: Vec<MatchPlayer>,
    pub ball: Ball,

    pub tick: u32,
    pub half: u8,
    pub stoppage_ticks_half1: u32,
    pub stoppage_ticks_half2: u32,
    pub phase: MatchPhase,
    pub pending_set_piece: Option<PendingSetPiece>,

    pub home_score: u8,
    pub away_score: u8,
    pub is_knockout: bool,
    pub went_to_extra_time: bool,
    pub penalties_home: Option<u8>,
    pub penalties_away: Option<u8>,
    pub home_subs_used: u8,
    pub away_subs_used: u8,

    pub home_transition_timer: f32,
    pub away_transition_timer: f32,
    pub last_pass_kicker_by_team: [Option<(String, u32)>; 2], // (player_id, tick) for assist attribution
    pub flight_age_ticks: u32,
    /// M9: after a save, block or woodwork, the shooting team and who was offside when the shot
    /// was struck. Cleared as soon as anyone has the ball again or play restarts.
    rebound_offside: Option<(TeamSide, Vec<usize>)>,
    /// M10: the keeper currently holding the ball in his hands (only possible inside his own box
    /// and not from a teammate's back-pass). A keeper with the ball at his feet can be tackled.
    gk_in_hands: Option<usize>,
    pub home_advantage_bonus: f32,
    /// Team-level matchday sharpness/grit variance (captures underdog grit, favorite complacency & day-to-day form).
    pub home_matchday_form: f32,
    pub away_matchday_form: f32,
    pub conditions: MatchConditions,
    pub referee: RefereeProfile,
    pub home_talk: TeamTalkEffect,
    pub away_talk: TeamTalkEffect,
    pre_match_intro: Option<String>,

    pub events: Vec<MatchEvent>,
    pub telemetry: MatchTelemetry,
    pub rng: DeterministicRng,
    last_emitted_event_idx: usize,
}

impl MatchEngine {
    pub fn new(mut home: TeamMatchSetup, mut away: TeamMatchSetup, seed: u64) -> Self {
        let mut rng = DeterministicRng::from_seed(seed);
        let mut players = Vec::with_capacity(22);

        if home.tactics.slots.len() != 11 {
            home.tactics = TeamTactics::from_formation(&home.tactics.formation_name);
        }
        if away.tactics.slots.len() != 11 {
            away.tactics = TeamTactics::from_formation(&away.tactics.formation_name);
        }

        let (home_starters, home_bench) = resolve_lineup(&home.tactics, &home.squad, &home.club_id);
        let (away_starters, away_bench) = resolve_lineup(&away.tactics, &away.squad, &away.club_id);

        for (slot_idx, (slot, player)) in home.tactics.slots.iter().zip(home_starters).enumerate() {
            let init_x = rel_to_world_x((slot.base_x * HALF_LENGTH * 0.92).min(HALF_LENGTH - 2.0), TeamSide::Home, false);
            let init_y = rel_to_world_y(slot.base_y, TeamSide::Home, false);
            let mut mp = MatchPlayer::new(
                slot_idx,
                TeamSide::Home,
                slot_idx,
                player,
                slot.role,
                slot.base_x,
                slot.base_y,
                Vec2::new(init_x, init_y),
            );
            mp.oop_base_x = slot.effective_oop_x();
            mp.oop_base_y = slot.effective_oop_y();
            players.push(mp);
        }

        for (slot_idx, (slot, player)) in away.tactics.slots.iter().zip(away_starters).enumerate() {
            let init_x = rel_to_world_x((slot.base_x * HALF_LENGTH * 0.92).min(HALF_LENGTH - 2.0), TeamSide::Away, false);
            let init_y = rel_to_world_y(slot.base_y, TeamSide::Away, false);
            let mut mp = MatchPlayer::new(
                11 + slot_idx,
                TeamSide::Away,
                slot_idx,
                player,
                slot.role,
                slot.base_x,
                slot.base_y,
                Vec2::new(init_x, init_y),
            );
            mp.oop_base_x = slot.effective_oop_x();
            mp.oop_base_y = slot.effective_oop_y();
            players.push(mp);
        }

        let stoppage_1 = rng.range_u32(1, 3) * TICKS_PER_MINUTE;
        let stoppage_2 = rng.range_u32(2, 5) * TICKS_PER_MINUTE;
        let conditions = MatchConditions::generate(&mut rng);
        let referee = RefereeProfile::generate(&mut rng);

        // Roll deterministic, consistency-driven matchday form & realistic underdog grit / favorite complacency
        let avg_ca_and_prof = |slice: &[MatchPlayer]| -> (f32, f32) {
            let n = slice.len().max(1) as f32;
            let ca = slice.iter().map(|p| p.player.current_ability() as f32).sum::<f32>() / n;
            let prof = slice
                .iter()
                .map(|p| p.player.personality.professionalism as f32)
                .sum::<f32>()
                / n;
            (ca, prof)
        };
        let (home_ca, home_prof) = avg_ca_and_prof(&players[0..11]);
        let (away_ca, away_prof) = avg_ca_and_prof(&players[11..22]);
        let ca_gap = (home_ca - away_ca).abs();
        let underdog_side = if ca_gap >= 10.0 {
            if home_ca < away_ca {
                Some(TeamSide::Home)
            } else {
                Some(TeamSide::Away)
            }
        } else {
            None
        };

        for p in &mut players {
            let cons = Player::norm(p.player.personality.consistency);
            let sigma = 0.095 - cons * 0.055; // high consistency = tight variance; low = swingier
            let mut form = rng.normal_clamped(0.0, sigma, -0.13, 0.14);
            // Goalkeepers occasionally produce an inspired "blinder" match (slightly more likely for underdogs under siege)
            if p.is_gk() {
                let blinder_chance = if underdog_side == Some(p.team) { 0.14 } else { 0.07 };
                if rng.chance(blinder_chance) {
                    form = (form + rng.range_f32(0.09, 0.16)).clamp(-0.08, 0.22);
                }
            }
            p.matchday_form = form;
        }

        let mut home_matchday_form = rng.normal_clamped(0.0, TEAM_FORM_STD, -0.09, 0.09);
        let mut away_matchday_form = rng.normal_clamped(0.0, TEAM_FORM_STD, -0.09, 0.09);
        let mut pre_match_story: Option<String> = None;

        if let Some(udog) = underdog_side {
            let fav_prof = if udog == TeamSide::Home { away_prof } else { home_prof };
            // Underdogs occasionally channel high-intensity "nothing to lose" grit (~24% of big mismatches)
            if rng.chance(0.24) {
                let grit = rng.range_f32(0.045, 0.088);
                match udog {
                    TeamSide::Home => home_matchday_form = (home_matchday_form + grit).clamp(-0.06, 0.12),
                    TeamSide::Away => away_matchday_form = (away_matchday_form + grit).clamp(-0.06, 0.12),
                }
                let udog_name = if udog == TeamSide::Home {
                    &home.club_name
                } else {
                    &away.club_name
                };
                pre_match_story = Some(if ca_gap >= 24.0 {
                    format!(
                        "{} look fiercely organized and motivated as big underdogs today.",
                        udog_name
                    )
                } else {
                    format!(
                        "{} look sharp, organized and eager to test the favorites today.",
                        udog_name
                    )
                });
            }
            // Heavy favorites occasionally start complacent, inversely proportional to squad professionalism
            let complacency_prob = (0.17 - ((fav_prof - 1.0) / 19.0) * 0.10).clamp(0.05, 0.18);
            if rng.chance(complacency_prob) {
                let dip = rng.range_f32(0.035, 0.065);
                match udog.opposite() {
                    TeamSide::Home => home_matchday_form = (home_matchday_form - dip).clamp(-0.10, 0.08),
                    TeamSide::Away => away_matchday_form = (away_matchday_form - dip).clamp(-0.10, 0.08),
                }
            }
        }

        let mut engine = Self {
            home_club_id: home.club_id,
            away_club_id: away.club_id,
            home_club_name: home.club_name,
            away_club_name: away.club_name,
            home_tactics: home.tactics,
            away_tactics: away.tactics,
            home_bench,
            away_bench,
            players,
            subbed_off_players: Vec::new(),
            ball: Ball::at_center(),
            tick: 0,
            half: 1,
            stoppage_ticks_half1: stoppage_1,
            stoppage_ticks_half2: stoppage_2,
            phase: MatchPhase::SetPiece(SetPieceKind::Kickoff),
            pending_set_piece: Some(PendingSetPiece {
                kind: SetPieceKind::Kickoff,
                team: TeamSide::Home,
                spot: Vec2::new(HALF_LENGTH, HALF_WIDTH),
                timer: 0.6,
            }),
            home_score: 0,
            away_score: 0,
            is_knockout: false,
            went_to_extra_time: false,
            penalties_home: None,
            penalties_away: None,
            home_subs_used: 0,
            away_subs_used: 0,
            home_transition_timer: 0.0,
            away_transition_timer: 0.0,
            last_pass_kicker_by_team: [None, None],
            flight_age_ticks: 0,
            rebound_offside: None,
            gk_in_hands: None,
            home_advantage_bonus: 0.10, // Evidence-based home advantage (~44-48% home win rate)
            home_matchday_form,
            away_matchday_form,
            conditions,
            referee,
            home_talk: TeamTalkEffect::default(),
            away_talk: TeamTalkEffect::default(),
            pre_match_intro: None,
            events: Vec::new(),
            telemetry: MatchTelemetry::default(),
            rng,
            last_emitted_event_idx: 0,
        };

        engine.arrange_kickoff_positions(TeamSide::Home);
        let intro = if let Some(story) = pre_match_story {
            format!(
                "Kickoff! {} vs {} is underway. {}",
                engine.home_club_name, engine.away_club_name, story
            )
        } else {
            format!(
                "Kickoff! {} vs {} is underway.",
                engine.home_club_name, engine.away_club_name
            )
        };
        engine.pre_match_intro = Some(intro);
        engine
    }

    pub fn set_knockout(&mut self, knockout: bool) {
        self.is_knockout = knockout;
        // "Cup Magic": knockout underdogs showing matchday grit get a subtle extra concentration edge
        if knockout {
            if self.home_matchday_form > 0.05 {
                self.home_matchday_form = (self.home_matchday_form + 0.025).min(0.14);
            }
            if self.away_matchday_form > 0.05 {
                self.away_matchday_form = (self.away_matchday_form + 0.025).min(0.14);
            }
        }
    }

    /// Sets neutral venue mode (e.g. Cup Final), removing home-crowd advantage completely.
    pub fn set_neutral_venue(&mut self, neutral: bool) {
        self.home_advantage_bonus = if neutral { 0.0 } else { 0.10 };
    }

    #[inline]
    pub fn second_half(&self) -> bool {
        self.half == 2 || self.half == 4
    }

    #[inline]
    pub fn match_minute(&self) -> u32 {
        self.tick / TICKS_PER_MINUTE
    }

    #[inline]
    pub fn match_second(&self) -> u32 {
        ((self.tick % TICKS_PER_MINUTE) * 60) / TICKS_PER_MINUTE
    }

    #[inline]
    pub fn is_finished(&self) -> bool {
        self.phase == MatchPhase::FullTime
    }

    /// The tactics a team is currently playing with (after any live changes and substitutions).
    pub fn team_tactics(&self, team: TeamSide) -> &TeamTactics {
        self.tactics_for(team)
    }

    fn tactics_for(&self, team: TeamSide) -> &TeamTactics {
        match team {
            TeamSide::Home => &self.home_tactics,
            TeamSide::Away => &self.away_tactics,
        }
    }

    fn team_form_for(&self, team: TeamSide) -> f32 {
        match team {
            // M16: the home crowd lifts the home side's blocks, saves and duels a little
            TeamSide::Home => self.home_matchday_form + self.home_advantage_bonus * HOME_FORM_SHARE,
            TeamSide::Away => self.away_matchday_form,
        }
    }

    fn home_bonus_for(&self, team: TeamSide) -> f32 {
        match team {
            TeamSide::Home => self.home_advantage_bonus + self.home_talk.composure_delta + self.home_matchday_form,
            TeamSide::Away => self.away_talk.composure_delta + self.away_matchday_form,
        }
    }

    /// Delivers a Pre-Match Talk, Half-Time Talk, or Touchline Shout for `team`.
    pub fn apply_team_talk(&mut self, team: TeamSide, kind: TeamTalkKind) -> Result<String, String> {
        let minute = self.match_minute();
        let score_diff = match team {
            TeamSide::Home => self.home_score as i32 - self.away_score as i32,
            TeamSide::Away => self.away_score as i32 - self.home_score as i32,
        };
        let talk = match team {
            TeamSide::Home => &mut self.home_talk,
            TeamSide::Away => &mut self.away_talk,
        };
        talk.apply(kind, minute, score_diff)
    }

    /// Apply tactical updates live during a match (roles, asymmetric formation anchors, instructions).
    /// Applies a tactics change during the match (M11). Each player on the pitch takes the slot
    /// that names him, so moving players between positions works. A player the new tactics
    /// don't name (a substitute the client doesn't know about yet) keeps his current slot. The
    /// stored tactics are then rewritten to name who is really in each slot, so a change sent
    /// from an out-of-date lineup can't undo a substitution.
    pub fn apply_tactics(&mut self, team: TeamSide, mut new_tactics: TeamTactics) {
        let base = match team {
            TeamSide::Home => 0,
            TeamSide::Away => 11,
        };
        let n_slots = new_tactics.slots.len();
        let mut used = vec![false; n_slots];
        let mut assignment: Vec<Option<usize>> = vec![None; 11];
        // First pass: players named in the new tactics
        for (i, a) in assignment.iter_mut().enumerate() {
            let pid = &self.players[base + i].player.id;
            if let Some(si) = new_tactics
                .slots
                .iter()
                .position(|sl| sl.player_id.as_deref() == Some(pid.as_str()))
            {
                if !used[si] {
                    used[si] = true;
                    *a = Some(si);
                }
            }
        }
        // Second pass: everyone else keeps his current slot index if free, else the first free one
        for (i, a) in assignment.iter_mut().enumerate() {
            if a.is_none() {
                let si = if i < n_slots && !used[i] { Some(i) } else { used.iter().position(|u| !u) };
                if let Some(si) = si {
                    used[si] = true;
                    *a = Some(si);
                }
            }
        }
        for (i, a) in assignment.iter().enumerate() {
            let Some(si) = *a else { continue };
            let p_idx = base + i;
            let slot = &mut new_tactics.slots[si];
            slot.player_id = Some(self.players[p_idx].player.id.clone());
            self.players[p_idx].slot_index = si;
            self.players[p_idx].role = slot.role;
            self.players[p_idx].base_x = slot.base_x;
            self.players[p_idx].base_y = slot.base_y;
            self.players[p_idx].oop_base_x = slot.effective_oop_x();
            self.players[p_idx].oop_base_y = slot.effective_oop_y();
        }
        match team {
            TeamSide::Home => self.home_tactics = new_tactics,
            TeamSide::Away => self.away_tactics = new_tactics,
        }
    }

    /// Perform a live tactical substitution during a match.
    pub fn make_substitution(
        &mut self,
        team: TeamSide,
        player_out_id: &str,
        player_in_id: &str,
    ) -> Result<(), String> {
        if self.is_finished() {
            return Err("Match has already finished.".to_string());
        }
        let subs_used = match team {
            TeamSide::Home => self.home_subs_used,
            TeamSide::Away => self.away_subs_used,
        };
        if subs_used >= MAX_SUBS_PER_TEAM {
            return Err("Maximum substitutions (5) already used.".to_string());
        }

        let range = match team {
            TeamSide::Home => 0..11,
            TeamSide::Away => 11..22,
        };

        let out_idx = self.players[range]
            .iter()
            .find(|p| p.player.id == player_out_id && !p.sent_off)
            .map(|p| p.index)
            .ok_or_else(|| format!("Player '{}' not found on pitch or sent off.", player_out_id))?;

        let bench = match team {
            TeamSide::Home => &mut self.home_bench,
            TeamSide::Away => &mut self.away_bench,
        };
        let bench_pos = bench
            .iter()
            .position(|p| p.id == player_in_id)
            .ok_or_else(|| format!("Substitute '{}' not found on bench.", player_in_id))?;

        let incoming = bench.remove(bench_pos);
        let minute = self.match_minute();
        let mut outgoing = self.players[out_idx].clone();
        outgoing.exited_minute = Some(minute);
        outgoing.is_on_pitch = false;
        let out_name = outgoing.player.name.clone();
        let out_id = outgoing.player.id.clone();
        let pos = outgoing.pos;
        let role = outgoing.role;
        let base_x = outgoing.base_x;
        let base_y = outgoing.base_y;
        let oop_base_x = outgoing.oop_base_x;
        let oop_base_y = outgoing.oop_base_y;
        let slot_index = outgoing.slot_index;
        self.subbed_off_players.push(outgoing);

        let in_id = incoming.id.clone();
        let in_name = incoming.name.clone();
        let cons = (incoming.personality.consistency as f32 / 20.0).clamp(0.1, 1.0);
        let sub_form = self
            .rng
            .normal_clamped(0.0, 0.055 * (1.30 - cons * 0.75), -0.09, 0.09);
        let mut fresh = MatchPlayer::new(out_idx, team, slot_index, incoming, role, base_x, base_y, pos);
        fresh.oop_base_x = oop_base_x;
        fresh.oop_base_y = oop_base_y;
        fresh.matchday_form = sub_form;
        fresh.started = false;
        fresh.entered_minute = minute;
        fresh.stamina = fresh.player.condition.clamp(0.45, 1.0);
        self.players[out_idx] = fresh;

        if self.ball.owner == Some(out_idx) {
            self.ball.owner = None;
        }

        match team {
            TeamSide::Home => {
                self.home_subs_used += 1;
                if let Some(slot) = self.home_tactics.slots.get_mut(slot_index) {
                    slot.player_id = Some(in_id.clone());
                }
            }
            TeamSide::Away => {
                self.away_subs_used += 1;
                if let Some(slot) = self.away_tactics.slots.get_mut(slot_index) {
                    slot.player_id = Some(in_id.clone());
                }
            }
        }

        // Add 30 match-seconds (75 ticks at 150 ticks/min) of stoppage time per substitution (capped)
        if self.half == 1 {
            self.stoppage_ticks_half1 = (self.stoppage_ticks_half1 + TICKS_PER_MINUTE / 2).min(6 * TICKS_PER_MINUTE);
        } else if self.half == 2 {
            self.stoppage_ticks_half2 = (self.stoppage_ticks_half2 + TICKS_PER_MINUTE / 2).min(8 * TICKS_PER_MINUTE);
        }

        self.push_event(
            team,
            Some(out_id),
            Some(out_name.clone()),
            pos,
            MatchEventKind::Substitution {
                player_in_id: in_id,
                player_in_name: in_name.clone(),
            },
            format!("Substitution: {} comes on for {}.", in_name, out_name),
        );
        Ok(())
    }

    /// Advance the simulation by `ticks` fixed steps and return the current UI snapshot.
    /// Stops cleanly upon entering Half-Time (so live UI can prompt for a Half-Time talk) or Full-Time.
    pub fn step_ticks(&mut self, ticks: u32) -> MatchSnapshot {
        for _ in 0..ticks {
            if self.is_finished() {
                break;
            }
            let prev_phase = self.phase;
            self.step_one_tick();
            if self.phase == MatchPhase::HalfTime && prev_phase != MatchPhase::HalfTime {
                break;
            }
        }
        self.snapshot()
    }

    /// Run the entire match to full time (used by AI fixtures & batch validation benchmarks).
    pub fn run_to_completion(&mut self) -> MatchResult {
        while !self.is_finished() {
            self.step_one_tick();
        }
        self.build_result()
    }

    pub fn current_stats(&self) -> MatchStatsReport {
        let mut participants = Vec::new();
        let current_min = self.match_minute().max(1);
        for p in &self.players {
            let end_min = p.exited_minute.unwrap_or(current_min);
            participants.push(PlayerParticipantMeta {
                player_id: p.player.id.clone(),
                player_name: p.player.name.clone(),
                team: p.team,
                position: p.player.position,
                started: p.started,
                minutes_played: end_min.saturating_sub(p.entered_minute).max(1),
            });
        }
        for p in &self.subbed_off_players {
            let end_min = p.exited_minute.unwrap_or(current_min);
            participants.push(PlayerParticipantMeta {
                player_id: p.player.id.clone(),
                player_name: p.player.name.clone(),
                team: p.team,
                position: p.player.position,
                started: p.started,
                minutes_played: end_min.saturating_sub(p.entered_minute).max(1),
            });
        }
        aggregate_match_stats(&self.events, &self.telemetry, &participants)
    }

    pub fn build_result(&self) -> MatchResult {
        let stats = self.current_stats();
        let mut final_stamina = std::collections::BTreeMap::new();
        for p in &self.players {
            final_stamina.insert(p.player.id.clone(), p.stamina);
        }
        for p in &self.subbed_off_players {
            final_stamina.insert(p.player.id.clone(), p.stamina);
        }
        MatchResult {
            home_club_id: self.home_club_id.clone(),
            away_club_id: self.away_club_id.clone(),
            home_score: self.home_score,
            away_score: self.away_score,
            went_to_extra_time: self.went_to_extra_time,
            penalties_home: self.penalties_home,
            penalties_away: self.penalties_away,
            stats,
            events: self.events.clone(),
            seed: self.rng.seed(),
            final_stamina,
        }
    }

    pub fn snapshot(&mut self) -> MatchSnapshot {
        let new_events = self.events[self.last_emitted_event_idx..].to_vec();
        self.last_emitted_event_idx = self.events.len();

        let total_poss = (self.telemetry.home_possession_ticks + self.telemetry.away_possession_ticks).max(1) as f32;
        let home_poss = (self.telemetry.home_possession_ticks as f32 / total_poss) * 100.0;
        let away_poss = 100.0 - home_poss;

        let mut home_xg = 0.0_f32;
        let mut away_xg = 0.0_f32;
        for ev in &self.events {
            if let MatchEventKind::Shot(ctx) = &ev.kind {
                match ev.team {
                    TeamSide::Home => home_xg += ctx.xg,
                    TeamSide::Away => away_xg += ctx.xg,
                }
            }
        }

        let players = self
            .players
            .iter()
            .map(|p| PlayerSnapshot {
                id: p.player.id.clone(),
                name: p.player.name.clone(),
                shirt_number: p.player.shirt_number,
                team: p.team,
                slot_index: p.slot_index,
                role: p.role.label().to_string(),
                x: p.pos.x,
                y: p.pos.y,
                vx: p.vel.x,
                vy: p.vel.y,
                facing: p.facing,
                stamina: p.stamina,
                state: p.state,
                has_ball: self.ball.owner == Some(p.index),
                yellow_cards: p.yellow_cards,
                sent_off: p.sent_off,
            })
            .collect();

        let is_highlight = matches!(
            self.phase,
            MatchPhase::SetPiece(SetPieceKind::Corner)
                | MatchPhase::SetPiece(SetPieceKind::Penalty)
                | MatchPhase::SetPiece(SetPieceKind::FreeKick)
        ) || self.ball.pos.x < 23.0
            || self.ball.pos.x > PITCH_LENGTH - 23.0
            || new_events.iter().any(|e| {
                matches!(
                    e.kind,
                    MatchEventKind::Shot(_)
                        | MatchEventKind::Goal { .. }
                        | MatchEventKind::Save { .. }
                        | MatchEventKind::PostHit
                        | MatchEventKind::PenaltyAwarded
                        | MatchEventKind::RedCard { .. }
                        | MatchEventKind::YellowCard
                )
            });

        MatchSnapshot {
            tick: self.tick,
            minute: self.match_minute(),
            second: self.match_second(),
            half: self.half,
            phase: self.phase,
            home_score: self.home_score,
            away_score: self.away_score,
            home_xg,
            away_xg,
            home_possession_pct: home_poss,
            away_possession_pct: away_poss,
            home_subs_used: self.home_subs_used,
            away_subs_used: self.away_subs_used,
            ball: BallSnapshot {
                x: self.ball.pos.x,
                y: self.ball.pos.y,
                z: self.ball.pos.z,
                vx: self.ball.vel.x,
                vy: self.ball.vel.y,
                spin: self.ball.spin,
            },
            players,
            new_events,
            is_finished: self.is_finished(),
            conditions: self.conditions.clone(),
            referee: self.referee.clone(),
            is_highlight_moment: is_highlight,
            is_knockout: self.is_knockout,
            went_to_extra_time: self.went_to_extra_time,
            penalties_home: self.penalties_home,
            penalties_away: self.penalties_away,
        }
    }

    fn push_event(
        &mut self,
        team: TeamSide,
        player_id: Option<String>,
        player_name: Option<String>,
        position: Vec2,
        kind: MatchEventKind,
        commentary: String,
    ) {
        self.events.push(MatchEvent {
            tick: self.tick,
            minute: self.match_minute(),
            second: self.match_second(),
            team,
            player_id,
            player_name,
            position,
            kind,
            commentary,
        });
    }

    fn step_one_tick(&mut self) {
        self.tick += 1;
        if self.tick == 1 {
            if let Some(intro) = self.pre_match_intro.take() {
                self.push_event(
                    TeamSide::Home,
                    None,
                    None,
                    Vec2::new(HALF_LENGTH, HALF_WIDTH),
                    MatchEventKind::Kickoff,
                    intro,
                );
            }
        }
        self.home_transition_timer = (self.home_transition_timer - DT).max(0.0);
        self.away_transition_timer = (self.away_transition_timer - DT).max(0.0);
        self.home_talk.step(DT);
        self.away_talk.step(DT);

        // Check Half-Time and Full-Time whistles (allow active shots to finish for up to 4s)
        let active_shot = self
            .ball
            .flight
            .as_ref()
            .map(|f| f.kind == FlightKind::Shot)
            .unwrap_or(false)
            && self.flight_age_ticks < 40;
        // M8: a penalty awarded at the end of a half is always taken before the whistle
        let penalty_pending = self
            .pending_set_piece
            .as_ref()
            .is_some_and(|sp| sp.kind == SetPieceKind::Penalty);
        let hold_whistle = active_shot || penalty_pending;

        if self.half == 1
            && self.phase != MatchPhase::HalfTime
            && !hold_whistle
            && self.tick >= HALF_DURATION_TICKS + self.stoppage_ticks_half1
        {
            self.trigger_half_time();
            return;
        }
        if self.half == 2
            && self.phase != MatchPhase::HalfTime
            && !hold_whistle
            && self.tick >= HALF_DURATION_TICKS * 2 + self.stoppage_ticks_half2
        {
            if self.is_knockout && self.home_score == self.away_score {
                // Knockout tie after 90 minutes -> Extra Time!
                self.went_to_extra_time = true;
                self.half = 3;
                self.tick = HALF_DURATION_TICKS * 2;
                self.last_pass_kicker_by_team = [None, None];
                for p in &mut self.players {
                    if !p.sent_off {
                        p.stamina = p.stamina.max((p.stamina + 0.06).min(0.92));
                        p.vel = Vec2::ZERO;
                    }
                }
                self.arrange_kickoff_positions(TeamSide::Home);
                self.schedule_set_piece(
                    SetPieceKind::Kickoff,
                    TeamSide::Home,
                    Vec2::new(HALF_LENGTH, HALF_WIDTH),
                    1.2,
                );
                self.push_event(
                    TeamSide::Home,
                    None,
                    None,
                    Vec2::new(HALF_LENGTH, HALF_WIDTH),
                    MatchEventKind::Kickoff,
                    format!(
                        "Level at {}-{} after 90 minutes! Extra Time begins!",
                        self.home_score, self.away_score
                    ),
                );
                return;
            }
            self.conclude_full_time();
            return;
        }

        // Extra Time Half 1 -> Extra Time Half 2 (105')
        if self.half == 3
            && !hold_whistle
            && self.tick >= HALF_DURATION_TICKS * 2 + ET_HALF_DURATION_TICKS + TICKS_PER_MINUTE
        {
            self.half = 4;
            self.tick = HALF_DURATION_TICKS * 2 + ET_HALF_DURATION_TICKS;
            self.last_pass_kicker_by_team = [None, None];
            for p in &mut self.players {
                if !p.sent_off {
                    p.stamina = p.stamina.max((p.stamina + 0.04).min(0.90));
                    p.vel = Vec2::ZERO;
                }
            }
            self.arrange_kickoff_positions(TeamSide::Away);
            self.schedule_set_piece(
                SetPieceKind::Kickoff,
                TeamSide::Away,
                Vec2::new(HALF_LENGTH, HALF_WIDTH),
                1.0,
            );
            self.push_event(
                TeamSide::Away,
                None,
                None,
                Vec2::new(HALF_LENGTH, HALF_WIDTH),
                MatchEventKind::Kickoff,
                "Half-Time in Extra Time! Final 15 minutes underway.".to_string(),
            );
            return;
        }

        // End of Extra Time (120') -> Penalty Shootout if still level!
        if self.half == 4
            && !hold_whistle
            && self.tick >= HALF_DURATION_TICKS * 2 + ET_HALF_DURATION_TICKS * 2 + TICKS_PER_MINUTE
        {
            if self.home_score == self.away_score {
                self.resolve_penalty_shootout();
            }
            self.conclude_full_time();
            return;
        }

        match self.phase {
            MatchPhase::FullTime => return,
            MatchPhase::HalfTime => {
                // Immediately begin second half kickoff on next tick
                self.half = 2;
                self.tick = HALF_DURATION_TICKS;
                self.last_pass_kicker_by_team = [None, None];
                self.arrange_kickoff_positions(TeamSide::Away);
                self.schedule_set_piece(
                    SetPieceKind::Kickoff,
                    TeamSide::Away,
                    Vec2::new(HALF_LENGTH, HALF_WIDTH),
                    0.8,
                );
                return;
            }
            MatchPhase::SetPiece(_) => {
                self.step_set_piece();
                return;
            }
            MatchPhase::PreKickoff | MatchPhase::LivePlay => {
                self.phase = MatchPhase::LivePlay;
            }
        }

        // Sample defensive line, player average positions & 12x8 spatial heatmaps every 2 seconds (20 ticks)
        if self.tick.is_multiple_of(20) {
            let h_line = average_defensive_line_rel_x(&self.players, TeamSide::Home, self.second_half());
            let a_line = average_defensive_line_rel_x(&self.players, TeamSide::Away, self.second_half());
            self.telemetry.home_def_line_x_sum += h_line as f64;
            self.telemetry.home_def_line_samples += 1;
            self.telemetry.away_def_line_x_sum += a_line as f64;
            self.telemetry.away_def_line_samples += 1;

            if self.telemetry.home_heatmap.len() != 96 {
                self.telemetry.home_heatmap = vec![0; 96];
            }
            if self.telemetry.away_heatmap.len() != 96 {
                self.telemetry.away_heatmap = vec![0; 96];
            }

            let second_half = self.second_half();
            for p in &self.players {
                if p.sent_off {
                    continue;
                }
                let attacks_right = match (p.team, second_half) {
                    (TeamSide::Home, false) | (TeamSide::Away, true) => true,
                    (TeamSide::Home, true) | (TeamSide::Away, false) => false,
                };
                let norm_x = if attacks_right { p.pos.x } else { PITCH_LENGTH - p.pos.x };
                let norm_y = if attacks_right { p.pos.y } else { PITCH_WIDTH - p.pos.y };
                let entry = self
                    .telemetry
                    .player_pos_sums
                    .entry(p.player.id.clone())
                    .or_insert((0.0, 0.0, 0));
                entry.0 += norm_x as f64;
                entry.1 += norm_y as f64;
                entry.2 += 1;
            }

            let poss_team = self
                .ball
                .owner
                .map(|idx| self.players[idx].team)
                .or(self.ball.last_touch_team);
            if let Some(team) = poss_team {
                let attacks_right = match (team, second_half) {
                    (TeamSide::Home, false) | (TeamSide::Away, true) => true,
                    (TeamSide::Home, true) | (TeamSide::Away, false) => false,
                };
                let bx = if attacks_right {
                    self.ball.pos.x
                } else {
                    PITCH_LENGTH - self.ball.pos.x
                };
                let by = if attacks_right {
                    self.ball.pos.y
                } else {
                    PITCH_WIDTH - self.ball.pos.y
                };
                let col = ((bx / PITCH_LENGTH) * 12.0).clamp(0.0, 11.0) as usize;
                let row = ((by / PITCH_WIDTH) * 8.0).clamp(0.0, 7.0) as usize;
                let cell = row * 12 + col;
                match team {
                    TeamSide::Home => {
                        self.telemetry.home_heatmap[cell] += 1;
                        if bx >= PITCH_LENGTH * 0.666 {
                            self.telemetry.home_final_third_ticks += 1;
                        }
                    }
                    TeamSide::Away => {
                        self.telemetry.away_heatmap[cell] += 1;
                        if bx >= PITCH_LENGTH * 0.666 {
                            self.telemetry.away_final_third_ticks += 1;
                        }
                    }
                }
            }
        }

        // Track possession ticks
        if let Some(owner_idx) = self.ball.owner {
            match self.players[owner_idx].team {
                TeamSide::Home => self.telemetry.home_possession_ticks += 1,
                TeamSide::Away => self.telemetry.away_possession_ticks += 1,
            }
        } else if let Some(last_team) = self.ball.last_touch_team {
            match last_team {
                TeamSide::Home => self.telemetry.home_possession_ticks += 1,
                TeamSide::Away => self.telemetry.away_possession_ticks += 1,
            }
        }

        // 1. Handle ball carrier interactions (tackles + carrier decisions) OR free ball physics
        if let Some(owner_idx) = self.ball.owner {
            self.flight_age_ticks = 0;
            self.rebound_offside = None;
            if self.gk_in_hands.is_some_and(|g| g != owner_idx) {
                self.gk_in_hands = None;
            }
            let facing_dir = Vec2::from_angle(self.players[owner_idx].facing);
            let ball_xy = (self.players[owner_idx].pos + facing_dir * 0.45).clamp_to_pitch(0.1);
            self.ball.pos = Vec3::new(ball_xy.x, ball_xy.y, 0.0);
            self.ball.vel = Vec3::new(self.players[owner_idx].vel.x, self.players[owner_idx].vel.y, 0.0);

            // Check opposing tackles first
            if !self.check_tackles(owner_idx) {
                // Still owned by same player: run utility decision when cooldown ready
                if self.ball.owner == Some(owner_idx) && self.players[owner_idx].decision_cooldown <= 0.0 {
                    self.run_carrier_decision(owner_idx);
                }
            }
        } else {
            self.gk_in_hands = None;
            self.flight_age_ticks += 1;
            let prev_pos = self.ball.pos;
            self.ball
                .step_physics_with_env(DT, self.conditions.ground_decel(), self.conditions.wind_vec());

            // Check shot blocks, GK saves, or pass/loose ball reception FIRST so fast close-range
            // shots crossing the goal line in 1 tick still allow GK dive & defender block checks!
            self.check_ball_interactions(prev_pos);

            // Check goal, post collision, or out of bounds
            if self.ball.owner.is_none() && self.check_ball_boundaries(prev_pos) {
                return;
            }
        }

        // 2. Move all 22 players continuously
        self.step_all_players();
    }

    fn conclude_full_time(&mut self) {
        self.phase = MatchPhase::FullTime;
        let suffix = if let (Some(ph), Some(pa)) = (self.penalties_home, self.penalties_away) {
            format!(" ({ph}-{pa} on penalties)")
        } else if self.went_to_extra_time {
            " (AET)".to_string()
        } else {
            String::new()
        };
        self.push_event(
            TeamSide::Home,
            None,
            None,
            Vec2::new(HALF_LENGTH, HALF_WIDTH),
            MatchEventKind::FullTime,
            format!(
                "Full Time! {} {} - {} {}{}.",
                self.home_club_name, self.home_score, self.away_score, self.away_club_name, suffix
            ),
        );
    }

    /// Penalty shootout (M13): a coin toss decides who kicks first, every player on the pitch
    /// including the keeper is eligible (keeper last), and the side with more players left
    /// reduces its list to match the other, as the Laws require.
    fn resolve_penalty_shootout(&mut self) {
        let takers_for = |team: TeamSide| -> Vec<(String, f32)> {
            let mut list: Vec<(String, f32, bool)> = self
                .players
                .iter()
                .filter(|p| p.team == team && !p.sent_off && p.is_on_pitch)
                .map(|p| {
                    let skill = Player::norm(p.player.technical.finishing) * 0.45
                        + Player::norm(p.player.mental.composure) * 0.35
                        + Player::norm(p.player.technical.technique) * 0.20;
                    (p.player.name.clone(), skill, p.is_gk())
                })
                .collect();
            // Best takers first, the keeper last
            list.sort_by(|a, b| a.2.cmp(&b.2).then(b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal)));
            let mut out: Vec<(String, f32)> = list.into_iter().map(|(n, s, _)| (n, s)).collect();
            if out.is_empty() {
                out.push(("Penalty Taker".to_string(), 0.5));
            }
            out
        };

        let mut home_takers = takers_for(TeamSide::Home);
        let mut away_takers = takers_for(TeamSide::Away);
        let n = home_takers.len().min(away_takers.len());
        home_takers.truncate(n);
        away_takers.truncate(n);
        let gk_skill = |idx: usize| {
            Player::norm(self.players[idx].player.technical.gk_reflexes) * 0.6
                + Player::norm(self.players[idx].player.technical.gk_positioning) * 0.4
        };
        let home_gk_skill = gk_skill(0);
        let away_gk_skill = gk_skill(11);

        self.push_event(
            TeamSide::Home,
            None,
            None,
            Vec2::new(HALF_LENGTH, HALF_WIDTH),
            MatchEventKind::PenaltyAwarded,
            "Still level after 120 minutes! The match will be decided by a Penalty Shootout!".to_string(),
        );

        let first = if self.rng.chance(0.5) { TeamSide::Home } else { TeamSide::Away };
        let order = [first, first.opposite()];
        // Goals and kicks taken, indexed like `order`
        let mut goals = [0u8; 2];
        let mut taken = [0u8; 2];

        let mut round: u8 = 0;
        'shootout: loop {
            round += 1;
            for k in 0..2 {
                let side = order[k];
                let (takers, keeper_skill, spot_x) = match side {
                    TeamSide::Home => (&home_takers, away_gk_skill, PITCH_LENGTH - PENALTY_SPOT_DIST),
                    TeamSide::Away => (&away_takers, home_gk_skill, PENALTY_SPOT_DIST),
                };
                let (name, skill) = takers[(round as usize - 1) % takers.len()].clone();
                let prob = (0.74 + (skill - keeper_skill) * 0.22).clamp(0.58, 0.90);
                let scored = self.rng.chance(prob);
                taken[k] += 1;
                if scored {
                    goals[k] += 1;
                }
                let (ph, pa) = if first == TeamSide::Home { (goals[0], goals[1]) } else { (goals[1], goals[0]) };
                self.push_event(
                    side,
                    None,
                    Some(name.clone()),
                    Vec2::new(spot_x, HALF_WIDTH),
                    MatchEventKind::PenaltyAwarded,
                    format!(
                        "Penalties Rd {}: {} {}! ({}-{})",
                        round,
                        name,
                        if scored { "SCORES" } else { "MISSES" },
                        ph,
                        pa
                    ),
                );

                if round <= 5 {
                    // Decided once one side can no longer be caught within the first five kicks
                    let rem = [5 - taken[0].min(5), 5 - taken[1].min(5)];
                    if goals[0] > goals[1] + rem[1] || goals[1] > goals[0] + rem[0] {
                        break 'shootout;
                    }
                }
                if k == 1 && round >= 5 && goals[0] != goals[1] {
                    break 'shootout;
                }
            }
        }

        let (ph, pa) = if first == TeamSide::Home { (goals[0], goals[1]) } else { (goals[1], goals[0]) };
        self.penalties_home = Some(ph);
        self.penalties_away = Some(pa);
    }

    fn trigger_half_time(&mut self) {
        self.phase = MatchPhase::HalfTime;
        self.ball.place_at(Vec2::new(HALF_LENGTH, HALF_WIDTH));
        for p in &mut self.players {
            if !p.sent_off {
                p.stamina = p.stamina.max((p.stamina + 0.11).min(0.95));
                p.vel = Vec2::ZERO;
            }
        }
        self.push_event(
            TeamSide::Home,
            None,
            None,
            Vec2::new(HALF_LENGTH, HALF_WIDTH),
            MatchEventKind::HalfTime,
            format!(
                "Half-Time! {} {} - {} {}.",
                self.home_club_name, self.home_score, self.away_score, self.away_club_name
            ),
        );
    }

    fn schedule_set_piece(&mut self, kind: SetPieceKind, team: TeamSide, spot: Vec2, delay_secs: f32) {
        self.rebound_offside = None;
        self.phase = MatchPhase::SetPiece(kind);
        self.ball.place_at(spot);
        self.ball.last_touch_team = Some(team);
        self.pending_set_piece = Some(PendingSetPiece {
            kind,
            team,
            spot,
            timer: delay_secs,
        });
    }

    fn arrange_kickoff_positions(&mut self, kickoff_team: TeamSide) {
        let sh = self.second_half();
        for p in &mut self.players {
            if p.sent_off {
                continue;
            }
            let rel_x = (p.base_x * (HALF_LENGTH - 3.0)).clamp(3.0, HALF_LENGTH - 2.5);
            let wx = rel_to_world_x(rel_x, p.team, sh);
            let wy = rel_to_world_y(p.base_y, p.team, sh);
            p.pos = Vec2::new(wx, wy);
            p.vel = Vec2::ZERO;
            p.facing = if attack_direction(p.team, sh) > 0.0 {
                0.0
            } else {
                std::f32::consts::PI
            };
        }
        // Place striker of kickoff team at center spot
        if let Some(taker) = self.find_best_taker(kickoff_team, false) {
            self.players[taker].pos = Vec2::new(HALF_LENGTH, HALF_WIDTH);
        }
        self.ball.place_at(Vec2::new(HALF_LENGTH, HALF_WIDTH));
    }

    fn find_best_taker(&self, team: TeamSide, prefer_crossing: bool) -> Option<usize> {
        self.players
            .iter()
            .filter(|p| p.team == team && p.is_on_pitch && !p.sent_off && !p.is_gk())
            .max_by(|a, b| {
                let sa = if prefer_crossing {
                    a.player.technical.crossing as u16 + a.player.technical.passing as u16
                } else {
                    a.player.technical.finishing as u16 + a.player.mental.composure as u16
                };
                let sb = if prefer_crossing {
                    b.player.technical.crossing as u16 + b.player.technical.passing as u16
                } else {
                    b.player.technical.finishing as u16 + b.player.mental.composure as u16
                };
                sa.cmp(&sb).then_with(|| b.index.cmp(&a.index))
            })
            .map(|p| p.index)
    }

    fn step_set_piece(&mut self) {
        let Some(mut sp) = self.pending_set_piece.clone() else {
            self.phase = MatchPhase::LivePlay;
            return;
        };

        sp.timer -= DT;
        if sp.timer > 0.0 {
            self.pending_set_piece = Some(sp.clone());
            // Smoothly reposition players during brief set-piece setup
            self.position_players_for_set_piece(&sp);
            return;
        }

        // Execute the set piece!
        self.pending_set_piece = None;
        self.phase = MatchPhase::LivePlay;
        let sh = self.second_half();
        let home_bonus = self.home_bonus_for(sp.team);

        match sp.kind {
            SetPieceKind::Kickoff => {
                if let Some(taker) = self.find_best_taker(sp.team, false) {
                    self.players[taker].pos = sp.spot;
                    // Pass back to a central midfielder
                    if let Some(mate) = self
                        .players
                        .iter()
                        .filter(|p| p.team == sp.team && p.index != taker && !p.sent_off && !p.is_gk())
                        .min_by(|a, b| {
                            a.pos
                                .distance(sp.spot)
                                .partial_cmp(&b.pos.distance(sp.spot))
                                .unwrap_or(std::cmp::Ordering::Equal)
                        })
                        .map(|p| p.index)
                    {
                        let target = self.players[mate].pos;
                        execute_pass(
                            taker,
                            mate,
                            FlightKind::GroundPass,
                            target,
                            true,
                            false,
                            &mut self.players,
                            &mut self.ball,
                            sh,
                            home_bonus,
                            &mut self.rng,
                        );
                    }
                }
            }
            SetPieceKind::GoalKick => {
                let gk_idx = match sp.team {
                    TeamSide::Home => 0,
                    TeamSide::Away => 11,
                };
                self.players[gk_idx].pos = sp.spot;
                let instructions = self.tactics_for(sp.team).instructions.clone();
                self.ball.owner = Some(gk_idx);
                let action = choose_ball_carrier_action(
                    gk_idx,
                    &self.players,
                    &instructions,
                    sh,
                    false,
                    home_bonus,
                    &mut self.rng,
                );
                match action {
                    CarrierAction::Pass {
                        receiver_idx,
                        kind,
                        aim_point,
                    } => {
                        execute_pass(
                            gk_idx,
                            receiver_idx,
                            kind,
                            aim_point,
                            true,
                            false,
                            &mut self.players,
                            &mut self.ball,
                            sh,
                            home_bonus,
                            &mut self.rng,
                        );
                    }
                    _ => {
                        execute_clearance(gk_idx, &mut self.players, &mut self.ball, sh, &mut self.rng);
                    }
                }
            }
            SetPieceKind::ThrowIn => {
                // Closest outfield player takes throw-in to an open nearby teammate
                let taker = self
                    .players
                    .iter()
                    .filter(|p| p.team == sp.team && !p.sent_off && !p.is_gk())
                    .min_by(|a, b| {
                        a.pos
                            .distance(sp.spot)
                            .partial_cmp(&b.pos.distance(sp.spot))
                            .unwrap_or(std::cmp::Ordering::Equal)
                    })
                    .map(|p| p.index);

                if let Some(t_idx) = taker {
                    self.players[t_idx].pos = sp.spot.clamp_to_pitch(0.5);
                    let mate_opt = self
                        .players
                        .iter()
                        .filter(|p| {
                            p.team == sp.team
                                && p.index != t_idx
                                && !p.sent_off
                                && !p.is_gk()
                                && p.pos.distance(sp.spot) > 3.0
                                && p.pos.distance(sp.spot) < 28.0
                        })
                        .min_by(|a, b| {
                            a.pos
                                .distance(sp.spot)
                                .partial_cmp(&b.pos.distance(sp.spot))
                                .unwrap_or(std::cmp::Ordering::Equal)
                        })
                        .or_else(|| {
                            // Fallback: nearest outfield teammate anywhere on pitch so throw-ins never stall
                            self.players
                                .iter()
                                .filter(|p| p.team == sp.team && p.index != t_idx && !p.sent_off && !p.is_gk())
                                .min_by(|a, b| {
                                    a.pos
                                        .distance(sp.spot)
                                        .partial_cmp(&b.pos.distance(sp.spot))
                                        .unwrap_or(std::cmp::Ordering::Equal)
                                })
                        })
                        .map(|p| p.index);
                    if let Some(mate) = mate_opt {
                        let target = self.players[mate].pos;
                        execute_pass(
                            t_idx,
                            mate,
                            FlightKind::GroundPass,
                            target,
                            true,
                            false,
                            &mut self.players,
                            &mut self.ball,
                            sh,
                            home_bonus,
                            &mut self.rng,
                        );
                    }
                }
            }
            SetPieceKind::Corner => {
                if let Some(taker) = self.find_best_taker(sp.team, true) {
                    self.players[taker].pos = sp.spot.clamp_to_pitch(0.6);
                    let routine = self.tactics_for(sp.team).set_pieces.attacking_corners;
                    let goal_x = attacking_goal_x(sp.team, sh);

                    if routine == CornerRoutine::ShortCorner {
                        // Play short ground pass to nearest supporting teammate near corner flag!
                        if let Some(short_mate) = self
                            .players
                            .iter()
                            .filter(|p| p.team == sp.team && p.index != taker && !p.sent_off && !p.is_gk())
                            .min_by(|a, b| {
                                a.pos
                                    .distance(sp.spot)
                                    .partial_cmp(&b.pos.distance(sp.spot))
                                    .unwrap_or(std::cmp::Ordering::Equal)
                            })
                            .map(|p| p.index)
                        {
                            let aim = self.players[short_mate].pos;
                            execute_pass(
                                taker,
                                short_mate,
                                FlightKind::GroundPass,
                                aim,
                                true,
                                false,
                                &mut self.players,
                                &mut self.ball,
                                sh,
                                home_bonus,
                                &mut self.rng,
                            );
                            return;
                        }
                    }

                    let near_y = if sp.spot.y < HALF_WIDTH { HALF_WIDTH - 4.2 } else { HALF_WIDTH + 4.2 };
                    let far_y = if sp.spot.y < HALF_WIDTH { HALF_WIDTH + 4.5 } else { HALF_WIDTH - 4.5 };
                    let target_y = match routine {
                        CornerRoutine::NearPost => near_y,
                        CornerRoutine::FarPost => far_y,
                        _ => HALF_WIDTH + self.rng.range_f32(-4.5, 4.5),
                    };
                    let box_center = Vec2::new(
                        if goal_x > 50.0 { PITCH_LENGTH - 9.2 } else { 9.2 },
                        target_y,
                    );
                    // Pick best aerial target inside the box
                    let target_mate = self
                        .players
                        .iter()
                        .filter(|p| p.team == sp.team && p.index != taker && !p.sent_off && !p.is_gk())
                        .max_by(|a, b| {
                            let sa = a.player.technical.heading as f32 * 1.4
                                + a.player.physical.jumping as f32
                                - a.pos.distance(box_center) * 0.5;
                            let sb = b.player.technical.heading as f32 * 1.4
                                + b.player.physical.jumping as f32
                                - b.pos.distance(box_center) * 0.5;
                            sa.partial_cmp(&sb).unwrap_or(std::cmp::Ordering::Equal)
                        })
                        .map(|p| p.index);

                    if let Some(m_idx) = target_mate {
                        let aim = self.players[m_idx].pos.lerp(box_center, 0.55);
                        execute_pass(
                            taker,
                            m_idx,
                            FlightKind::Cross,
                            aim,
                            true,
                            false,
                            &mut self.players,
                            &mut self.ball,
                            sh,
                            home_bonus,
                            &mut self.rng,
                        );
                    }
                }
            }
            SetPieceKind::FreeKick => {
                let goal_x = attacking_goal_x(sp.team, sh);
                let dist_to_goal = sp.spot.distance(Vec2::new(goal_x, HALF_WIDTH));
                let fk_routine = self.tactics_for(sp.team).set_pieces.attacking_free_kicks;
                if let Some(taker) = self.find_best_taker(sp.team, dist_to_goal > 27.0) {
                    self.players[taker].pos = sp.spot.clamp_to_pitch(0.8);
                    if fk_routine == FreeKickRoutine::DirectOrCross
                        && dist_to_goal <= 27.5
                        && (sp.spot.y - HALF_WIDTH).abs() < 18.0
                    {
                        // Direct free kick shot on goal!
                        let cur_min = self.match_minute();
                        let cur_sec = self.match_second();
                        let ev = execute_shot(
                            taker,
                            ShotType::FreeKick,
                            true,
                            false,
                            None,
                            &mut self.players,
                            &mut self.ball,
                            sh,
                            home_bonus,
                            self.tick,
                            cur_min,
                            cur_sec,
                            &mut self.rng,
                        );
                        self.record_shot(ev);
                    } else if fk_routine == FreeKickRoutine::DirectOrCross && dist_to_goal <= 44.0 {
                        // Lofted delivery into the box (offside law DOES apply on free kicks!)
                        let box_spot = Vec2::new(
                            if goal_x > 50.0 { PITCH_LENGTH - 12.0 } else { 12.0 },
                            HALF_WIDTH + self.rng.range_f32(-6.0, 6.0),
                        );
                        if let Some(m_idx) = self
                            .players
                            .iter()
                            .filter(|p| p.team == sp.team && p.index != taker && !p.sent_off && !p.is_gk())
                            .min_by(|a, b| {
                                a.pos
                                    .distance(box_spot)
                                    .partial_cmp(&b.pos.distance(box_spot))
                                    .unwrap_or(std::cmp::Ordering::Equal)
                            })
                            .map(|p| p.index)
                        {
                            execute_pass(
                                taker,
                                m_idx,
                                FlightKind::Cross,
                                self.players[m_idx].pos,
                                false,
                                false,
                                &mut self.players,
                                &mut self.ball,
                                sh,
                                home_bonus,
                                &mut self.rng,
                            );
                        }
                    } else {
                        // Short pass restart (used both for ShortBuildUp routine & deep free kicks)
                        if let Some(m_idx) = self
                            .players
                            .iter()
                            .filter(|p| {
                                p.team == sp.team
                                    && p.index != taker
                                    && !p.sent_off
                                    && !p.is_gk()
                                    && p.pos.distance(sp.spot) > 4.0
                            })
                            .min_by(|a, b| {
                                a.pos
                                    .distance(sp.spot)
                                    .partial_cmp(&b.pos.distance(sp.spot))
                                    .unwrap_or(std::cmp::Ordering::Equal)
                            })
                            .map(|p| p.index)
                        {
                            let aim = self.players[m_idx].pos;
                            execute_pass(
                                taker,
                                m_idx,
                                FlightKind::GroundPass,
                                aim,
                                false,
                                false,
                                &mut self.players,
                                &mut self.ball,
                                sh,
                                home_bonus,
                                &mut self.rng,
                            );
                        }
                    }
                }
            }
            SetPieceKind::Penalty => {
                if let Some(taker) = self.find_best_taker(sp.team, false) {
                    self.players[taker].pos = sp.spot;
                    let cur_min = self.match_minute();
                    let cur_sec = self.match_second();
                    let ev = execute_shot(
                        taker,
                        ShotType::Penalty,
                        true,
                        false,
                        None,
                        &mut self.players,
                        &mut self.ball,
                        sh,
                        home_bonus,
                        self.tick,
                        cur_min,
                        cur_sec,
                        &mut self.rng,
                    );
                    self.record_shot(ev);
                }
            }
        }
        // The ball was loose while the set piece was being set up; the kick starts a new flight.
        // Without this reset the taker could "collect" his own kick on the very next tick.
        self.flight_age_ticks = 0;
    }

    fn position_players_for_set_piece(&mut self, sp: &PendingSetPiece) {
        let sh = self.second_half();
        let goal_x = attacking_goal_x(sp.team, sh);
        let box_x = if goal_x > 50.0 {
            PITCH_LENGTH - 11.0
        } else {
            11.0
        };

        for idx in 0..self.players.len() {
            if self.players[idx].sent_off {
                continue;
            }
            let p_team = self.players[idx].team;
            let is_gk = self.players[idx].is_gk();
            let target = match sp.kind {
                SetPieceKind::Corner => {
                    if is_gk && p_team != sp.team {
                        Vec2::new(rel_to_world_x(2.5, p_team, sh), HALF_WIDTH)
                    } else if is_gk {
                        Vec2::new(rel_to_world_x(12.0, p_team, sh), HALF_WIDTH)
                    } else if p_team == sp.team && self.players[idx].slot_index >= 5 {
                        // Attackers crowd penalty box
                        let y_off = ((self.players[idx].slot_index as f32) - 8.0) * 3.6;
                        Vec2::new(box_x + ((idx % 3) as f32 - 1.0) * 2.5, (HALF_WIDTH + y_off).clamp(20.0, 48.0))
                    } else if p_team != sp.team && self.players[idx].slot_index <= 8 {
                        // Defenders mark zones inside box
                        let y_off = ((self.players[idx].slot_index as f32) - 4.5) * 3.4;
                        Vec2::new(box_x + if goal_x > 50.0 { 2.0 } else { -2.0 }, (HALF_WIDTH + y_off).clamp(20.0, 48.0))
                    } else {
                        self.players[idx].pos
                    }
                }
                SetPieceKind::Penalty => {
                    if is_gk && p_team != sp.team {
                        Vec2::new(rel_to_world_x(1.2, p_team, sh), HALF_WIDTH)
                    } else if !is_gk {
                        // Everyone else outside the penalty area
                        let edge_x = if goal_x > 50.0 {
                            PITCH_LENGTH - 18.5
                        } else {
                            18.5
                        };
                        let spread_y = 18.0 + ((idx % 10) as f32) * 3.5;
                        Vec2::new(edge_x, spread_y)
                    } else {
                        self.players[idx].pos
                    }
                }
                SetPieceKind::FreeKick => {
                    let dist = sp.spot.distance(Vec2::new(goal_x, HALF_WIDTH));
                    if dist < 29.0 && p_team != sp.team && !is_gk && self.players[idx].slot_index >= 5 && self.players[idx].slot_index <= 8 {
                        // Form a realistic 4-man defensive wall 9.15m from spot toward goal!
                        let to_goal = (Vec2::new(goal_x, HALF_WIDTH) - sp.spot).normalized();
                        let perp = Vec2::new(-to_goal.y, to_goal.x);
                        let wall_slot = (self.players[idx].slot_index as f32 - 6.5) * 0.85;
                        (sp.spot + to_goal * 9.15 + perp * wall_slot).clamp_to_pitch(1.5)
                    } else {
                        self.players[idx].pos
                    }
                }
                _ => self.players[idx].pos,
            };
            self.players[idx].step_movement(target, 0.78, false, 0.4, DT);
        }
    }

    /// Runs tackle / dribble / foul duels when an opposing defender closes within 1.55m of ball carrier.
    /// Returns `true` if play was stopped (foul/penalty) or possession changed cleanly.
    fn check_tackles(&mut self, owner_idx: usize) -> bool {
        if self.players[owner_idx].control_grace > 0.0 || self.gk_in_hands == Some(owner_idx) {
            return false;
        }
        let owner_team = self.players[owner_idx].team;
        let owner_pos = self.players[owner_idx].pos;
        let sh = self.second_half();

        // Find closest ready opponent within tackle range
        let challenger = self
            .players
            .iter()
            .filter(|p| {
                p.team != owner_team
                    && p.is_on_pitch
                    && !p.sent_off
                    && !p.is_gk()
                    && p.tackle_cooldown <= 0.0
                    && p.pos.distance(owner_pos) < 1.55
            })
            .min_by(|a, b| {
                a.pos
                    .distance(owner_pos)
                    .partial_cmp(&b.pos.distance(owner_pos))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|p| p.index);

        let Some(def_idx) = challenger else {
            return false;
        };

        // Defender challenges cleanly when closing within 1.7m, stronger inside own defensive third
        let tackling_attr = Player::norm(self.players[def_idx].player.technical.tackling);
        let decisions_attr = Player::norm(self.players[def_idx].player.mental.decisions);
        let owner_rel_x = world_to_rel_x(owner_pos.x, owner_team, sh);
        let box_urgency = if owner_rel_x > 74.0 { 1.25 } else { 1.0 };
        let lunge_prob = ((0.14 + tackling_attr * 0.09) * box_urgency).min(0.42);
        if !self.rng.chance(lunge_prob) {
            return false;
        }

        // Track PPDA high defensive action if in opponent's defensive 60%
        if owner_rel_x <= 63.0 {
            match self.players[def_idx].team {
                TeamSide::Home => self.telemetry.home_high_def_actions += 1,
                TeamSide::Away => self.telemetry.away_high_def_actions += 1,
            }
        }

        self.players[def_idx].tackle_cooldown = 0.95;
        self.players[def_idx].state = PlayerActionState::Tackling;

        let def_mass = ((self.players[def_idx].player.weight_kg as f32 - 60.0) / 38.0).clamp(0.0, 1.0);
        let att_mass = ((self.players[owner_idx].player.weight_kg as f32 - 60.0) / 38.0).clamp(0.0, 1.0);

        let def_score = tackling_attr * 0.36
            + Player::norm(self.players[def_idx].player.physical.strength) * 0.18
            + def_mass * 0.06
            + Player::norm(self.players[def_idx].player.mental.anticipation) * 0.22
            + Player::norm(self.players[def_idx].player.physical.agility) * 0.18
            + self.home_bonus_for(self.players[def_idx].team);

        let att_score = Player::norm(self.players[owner_idx].player.technical.dribbling) * 0.35
            + Player::norm(self.players[owner_idx].player.physical.agility) * 0.20
            + Player::norm(self.players[owner_idx].player.physical.balance) * 0.19
            + Player::norm(self.players[owner_idx].player.physical.strength) * 0.12
            + att_mass * 0.06
            + Player::norm(self.players[owner_idx].player.technical.technique) * 0.08
            + self.home_bonus_for(owner_team);

        let def_id = self.players[def_idx].player.id.clone();
        let def_name = self.players[def_idx].player.name.clone();
        let def_team = self.players[def_idx].team;
        let att_id = self.players[owner_idx].player.id.clone();
        let att_id_for_dribble = att_id.clone();
        let att_name = self.players[owner_idx].player.name.clone();

        let box_def_bonus = if owner_rel_x > 76.0 { 0.05 } else { 0.0 };
        let win_prob = (0.30 + box_def_bonus + (def_score - att_score) * 0.64).clamp(0.20, 0.82);
        let roll = self.rng.next_f32();

        // Foul probability scales inversely with tackling/decisions & temperament, modulated fairly by Referee strictness!
        let def_goal_x = defending_goal_x(def_team, sh);
        let in_box = is_in_penalty_area(owner_pos, def_goal_x);
        let temp = Player::norm(self.players[def_idx].player.personality.temperament);
        let box_caution = if in_box { 0.22 } else { 1.0 };
        // M16: referees give the home side slightly the better of 50-50 calls
        let venue_bias = if self.home_advantage_bonus <= 0.0 {
            1.0
        } else if def_team == TeamSide::Home {
            0.90
        } else {
            1.10
        };
        let foul_prob = ((0.45 - tackling_attr * 0.065 - decisions_attr * 0.050 - temp * 0.032)
            * box_caution
            * self.referee.strictness
            * venue_bias)
            .clamp(0.060, 0.40);

        if roll < win_prob {
            // Clean tackle won! Near own goal line, last-ditch tackles occasionally deflect behind for a corner.
            let dist_to_own_byline = (owner_pos.x - def_goal_x).abs();
            if dist_to_own_byline < 21.0 && self.rng.chance(0.42) {
                let byline_x = if def_goal_x < 1.0 { -1.0 } else { 1.0 };
                let wide_y = if owner_pos.y >= HALF_WIDTH { 0.35 } else { -0.35 };
                let dir = Vec2::new(byline_x, wide_y).normalized();
                self.ball.owner = None;
                self.ball.last_touch_team = Some(def_team);
                self.ball.last_touch_player = Some(def_idx);
                self.ball.pos.z = 2.4;
                self.ball.vel = Vec3::new(dir.x * 26.0, dir.y * 26.0, 2.8);
                self.players[owner_idx].tackle_cooldown = 1.6;
                self.push_event(
                    def_team,
                    Some(def_id),
                    Some(def_name.clone()),
                    owner_pos,
                    MatchEventKind::Tackle {
                        opponent_id: Some(att_id),
                        won: true,
                    },
                    format!("{} slides in to put the ball behind for a corner!", def_name),
                );
                self.push_failed_dribble(owner_team, att_id_for_dribble, att_name.clone(), owner_pos);
                return true;
            }

            self.ball.owner = Some(def_idx);
            self.ball.last_touch_team = Some(def_team);
            self.ball.last_touch_player = Some(def_idx);
            self.players[def_idx].control_grace = 0.85;
            self.players[def_idx].decision_cooldown = 0.38;
            self.players[owner_idx].tackle_cooldown = 2.0;

            // Trigger attacking transition for team winning the ball!
            match def_team {
                TeamSide::Home => self.home_transition_timer = 5.0,
                TeamSide::Away => self.away_transition_timer = 5.0,
            }

            self.push_event(
                def_team,
                Some(def_id),
                Some(def_name.clone()),
                owner_pos,
                MatchEventKind::Tackle {
                    opponent_id: Some(att_id),
                    won: true,
                },
                format!("{} wins the ball cleanly from {}!", def_name, att_name),
            );
            self.push_failed_dribble(owner_team, att_id_for_dribble, att_name.clone(), owner_pos);
            true
        } else if roll < win_prob + foul_prob {
            // FOUL committed!
            self.push_event(
                def_team,
                Some(def_id.clone()),
                Some(def_name.clone()),
                owner_pos,
                MatchEventKind::Foul {
                    fouled_player_id: Some(att_id.clone()),
                },
                format!("Foul by {} on {}.", def_name, att_name),
            );

            // S8: Fatigue-sensitive in-match contact injury risk
            if !self.players[owner_idx].injured {
                let fatigue = (1.0 - self.players[owner_idx].stamina).clamp(0.0, 1.0);
                let inj_prob = (0.0045 + fatigue * 0.012).clamp(0.004, 0.022);
                if self.rng.chance(inj_prob) {
                    let minor = self.rng.chance(0.65);
                    self.players[owner_idx].injured = true;
                    self.players[owner_idx].stamina =
                        (self.players[owner_idx].stamina * if minor { 0.72 } else { 0.45 }).max(0.20);
                    let commentary = if minor {
                        format!("{} takes a knock from the challenge and is limping slightly.", att_name)
                    } else {
                        format!("INJURY! {} goes down injured after the challenge and cannot continue!", att_name)
                    };
                    self.push_event(
                        owner_team,
                        Some(att_id.clone()),
                        Some(att_name.clone()),
                        owner_pos,
                        MatchEventKind::Injury { minor },
                        commentary,
                    );
                    if !minor {
                        // Force an immediate replacement if a substitute is available; otherwise play on without them
                        let target_pos = self.players[owner_idx].player.position;
                        let subs_used = match owner_team {
                            TeamSide::Home => self.home_subs_used,
                            TeamSide::Away => self.away_subs_used,
                        };
                        let best_sub_id = if subs_used < 5 {
                            let bench = match owner_team {
                                TeamSide::Home => &self.home_bench,
                                TeamSide::Away => &self.away_bench,
                            };
                            bench
                                .iter()
                                .max_by(|a, b| {
                                    let sa = a.position_familiarity(target_pos) * 100.0 + a.current_ability() as f32 * 0.4;
                                    let sb = b.position_familiarity(target_pos) * 100.0 + b.current_ability() as f32 * 0.4;
                                    sa.total_cmp(&sb)
                                })
                                .map(|p| p.id.clone())
                        } else {
                            None
                        };
                        if let Some(sub_id) = best_sub_id {
                            let _ = self.make_substitution(owner_team, &att_id, &sub_id);
                        } else {
                            let exit_min = self.match_minute();
                            self.players[owner_idx].is_on_pitch = false;
                            self.players[owner_idx].exited_minute = Some(exit_min);
                        }
                    }
                }
            }

            // Card evaluation scaled fairly by referee card strictness
            let yellow_chance = ((0.17 + if in_box { 0.09 } else { 0.0 } - temp * 0.04) * self.referee.card_strictness)
                .clamp(0.06, 0.32);
            if self.rng.chance(0.0025) {
                let sent_min = self.match_minute();
                self.players[def_idx].sent_off = true;
                self.players[def_idx].is_on_pitch = false;
                self.players[def_idx].exited_minute = Some(sent_min);
                self.push_event(
                    def_team,
                    Some(def_id),
                    Some(def_name.clone()),
                    owner_pos,
                    MatchEventKind::RedCard { second_yellow: false },
                    format!("RED CARD! {} is sent off for a reckless challenge!", def_name),
                );
            } else if self.rng.chance(yellow_chance) {
                self.players[def_idx].yellow_cards += 1;
                if self.players[def_idx].yellow_cards >= 2 {
                    let sent_min = self.match_minute();
                    self.players[def_idx].sent_off = true;
                    self.players[def_idx].is_on_pitch = false;
                    self.players[def_idx].exited_minute = Some(sent_min);
                    self.push_event(
                        def_team,
                        Some(def_id),
                        Some(def_name.clone()),
                        owner_pos,
                        MatchEventKind::RedCard { second_yellow: true },
                        format!("SECOND YELLOW — RED CARD! {} receives his marching orders!", def_name),
                    );
                } else {
                    self.push_event(
                        def_team,
                        Some(def_id),
                        Some(def_name.clone()),
                        owner_pos,
                        MatchEventKind::YellowCard,
                        format!("Yellow card shown to {}.", def_name),
                    );
                }
            }

            if in_box {
                let spot = Vec2::new(
                    if def_goal_x < HALF_LENGTH {
                        PENALTY_SPOT_DIST
                    } else {
                        PITCH_LENGTH - PENALTY_SPOT_DIST
                    },
                    HALF_WIDTH,
                );
                self.push_event(
                    owner_team,
                    None,
                    None,
                    spot,
                    MatchEventKind::PenaltyAwarded,
                    format!("PENALTY awarded to {}!", if owner_team == TeamSide::Home { &self.home_club_name } else { &self.away_club_name }),
                );
                self.schedule_set_piece(SetPieceKind::Penalty, owner_team, spot, 1.6);
            } else {
                self.push_event(
                    owner_team,
                    None,
                    None,
                    owner_pos,
                    MatchEventKind::FreeKick {
                        direct: owner_pos.distance(Vec2::new(def_goal_x, HALF_WIDTH)) < 28.0,
                    },
                    "Free kick awarded.".to_string(),
                );
                self.schedule_set_piece(SetPieceKind::FreeKick, owner_team, owner_pos, 1.4);
            }
            true
        } else {
            // Attacker beats the defender on the dribble!
            self.players[owner_idx].control_grace = 0.45;
            self.push_event(
                def_team,
                Some(def_id),
                Some(def_name),
                owner_pos,
                MatchEventKind::Tackle {
                    opponent_id: Some(att_id.clone()),
                    won: false,
                },
                String::new(),
            );
            self.push_event(
                owner_team,
                Some(att_id),
                Some(att_name.clone()),
                owner_pos,
                MatchEventKind::Dribble { successful: true },
                format!("{} skips past the challenge!", att_name),
            );
            false
        }
    }

    /// M1: a challenge the ball carrier loses is a failed dribble (successful ones are logged
    /// when the carrier beats the challenge), so dribble success is no longer always 100%.
    fn push_failed_dribble(&mut self, team: TeamSide, player_id: String, player_name: String, pos: Vec2) {
        self.push_event(
            team,
            Some(player_id),
            Some(player_name),
            pos,
            MatchEventKind::Dribble { successful: false },
            String::new(),
        );
    }

    fn run_carrier_decision(&mut self, owner_idx: usize) {
        let team = self.players[owner_idx].team;
        let instructions = self.tactics_for(team).instructions.clone();
        let sh = self.second_half();
        let is_counter = match team {
            TeamSide::Home => self.home_transition_timer > 0.0,
            TeamSide::Away => self.away_transition_timer > 0.0,
        };
        let home_bonus = self.home_bonus_for(team);

        let action = choose_ball_carrier_action(
            owner_idx,
            &self.players,
            &instructions,
            sh,
            is_counter,
            home_bonus,
            &mut self.rng,
        );

        let tempo_mult = instructions.tempo.decision_interval_mult();

        match action {
            CarrierAction::Shoot { shot_type } => {
                let team_idx = if team == TeamSide::Home { 0 } else { 1 };
                let assist_id = self.last_pass_kicker_by_team[team_idx]
                    .as_ref()
                    .filter(|(pid, pass_tick)| {
                        pid != &self.players[owner_idx].player.id && self.tick.saturating_sub(*pass_tick) <= 70
                    })
                    .map(|(pid, _)| pid.clone());

                let cur_min = self.match_minute();
                let cur_sec = self.match_second();
                let ev = execute_shot(
                    owner_idx,
                    shot_type,
                    false,
                    is_counter,
                    assist_id,
                    &mut self.players,
                    &mut self.ball,
                    sh,
                    home_bonus,
                    self.tick,
                    cur_min,
                    cur_sec,
                    &mut self.rng,
                );
                self.record_shot(ev);
            }
            CarrierAction::Pass {
                receiver_idx,
                kind,
                aim_point,
            } => {
                // Record opponent defensive-zone pass for PPDA
                let rel_x = world_to_rel_x(self.players[owner_idx].pos.x, team, sh);
                if rel_x <= 63.0 {
                    match team {
                        TeamSide::Home => self.telemetry.away_opp_def_zone_passes += 1,
                        TeamSide::Away => self.telemetry.home_opp_def_zone_passes += 1,
                    }
                }
                execute_pass(
                    owner_idx,
                    receiver_idx,
                    kind,
                    aim_point,
                    false,
                    is_counter,
                    &mut self.players,
                    &mut self.ball,
                    sh,
                    home_bonus,
                    &mut self.rng,
                );
            }
            CarrierAction::Dribble { target } => {
                self.players[owner_idx].target_pos = target;
                self.players[owner_idx].state = PlayerActionState::Dribbling;
                self.players[owner_idx].decision_cooldown = (0.43 * tempo_mult).clamp(0.25, 0.72);
            }
            CarrierAction::Clear => {
                let pid = self.players[owner_idx].player.id.clone();
                let pname = self.players[owner_idx].player.name.clone();
                let pos = self.players[owner_idx].pos;
                execute_clearance(owner_idx, &mut self.players, &mut self.ball, sh, &mut self.rng);
                self.push_event(
                    team,
                    Some(pid),
                    Some(pname.clone()),
                    pos,
                    MatchEventKind::Clearance,
                    format!("{} clears the danger upfield.", pname),
                );
            }
        }
    }

    /// Pushes a shot event after deciding `on_target` from the ball's real flight (M6).
    /// `execute_shot` judges it from the aim point, which ignores drag, swerve and wind.
    fn record_shot(&mut self, mut ev: MatchEvent) {
        let on_target = self.shot_trajectory_on_target();
        if let MatchEventKind::Shot(ctx) = &mut ev.kind {
            ctx.on_target = on_target;
        }
        if let Some(fl) = self.ball.flight.as_mut() {
            fl.shot_on_target = on_target;
        }
        self.events.push(ev);
    }

    /// Simulates the free ball forward (no players) and reports whether it would cross the goal
    /// line inside the frame. Woodwork counts as off target.
    fn shot_trajectory_on_target(&self) -> bool {
        let mut ball = self.ball.clone();
        let decel = self.conditions.ground_decel();
        let wind = self.conditions.wind_vec();
        for _ in 0..80 {
            let prev = ball.pos;
            ball.step_physics_with_env(DT, decel, wind);
            let crossed_x = if ball.pos.x < 0.0 {
                0.0
            } else if ball.pos.x > PITCH_LENGTH {
                PITCH_LENGTH
            } else {
                if ball.vel.speed_2d() < 0.5 {
                    return false;
                }
                continue;
            };
            let dx = ball.pos.x - prev.x;
            let f = if dx.abs() > 1e-4 { (crossed_x - prev.x) / dx } else { 1.0 };
            let y = prev.y + (ball.pos.y - prev.y) * f;
            let z = prev.z + (ball.pos.z - prev.z) * f;
            return y > GOAL_Y_MIN + 0.19 && y < GOAL_Y_MAX - 0.19 && z < GOAL_HEIGHT - 0.18;
        }
        false
    }

    /// Checks goals, woodwork hits, corners, goal kicks, and throw-ins.
    /// Returns `true` if ball exited play and a restart was scheduled.
    fn check_ball_boundaries(&mut self, prev_pos: Vec3) -> bool {
        let pos = self.ball.pos;
        let sh = self.second_half();

        // Check goal lines (x < 0 or x > PITCH_LENGTH)
        if pos.x <= 0.0 || pos.x >= PITCH_LENGTH {
            let crossed_x = if pos.x <= 0.0 { 0.0 } else { PITCH_LENGTH };
            // Interpolate Y and Z exactly at goal line crossing
            let dx = pos.x - prev_pos.x;
            let t = if dx.abs() > 1e-5 {
                ((crossed_x - prev_pos.x) / dx).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let cross_y = prev_pos.y + (pos.y - prev_pos.y) * t;
            let cross_z = (prev_pos.z + (pos.z - prev_pos.z) * t).max(0.0);

            // Identify which team defends this goal line
            let defending_team = if (defending_goal_x(TeamSide::Home, sh) - crossed_x).abs() < 1.0 {
                TeamSide::Home
            } else {
                TeamSide::Away
            };
            let scoring_team = defending_team.opposite();

            // Check goalpost / crossbar collision!
            let hit_post = ((cross_y - GOAL_Y_MIN).abs() < 0.19 || (cross_y - GOAL_Y_MAX).abs() < 0.19)
                && cross_z <= GOAL_HEIGHT + 0.15;
            let hit_bar = (GOAL_Y_MIN..=GOAL_Y_MAX).contains(&cross_y)
                && (cross_z - GOAL_HEIGHT).abs() < 0.18;

            if hit_post || hit_bar {
                // Bounce ball physically back onto pitch!
                self.ball.pos = Vec3::new(
                    if crossed_x < 1.0 { 0.5 } else { PITCH_LENGTH - 0.5 },
                    cross_y,
                    cross_z.min(GOAL_HEIGHT),
                );
                self.ball.vel.x = -self.ball.vel.x * 0.55;
                self.ball.vel.y = self.ball.vel.y * 0.6 + self.rng.range_f32(-3.5, 3.5);
                self.ball.vel.z = self.rng.range_f32(1.5, 4.5);
                if let Some(fl) = self.ball.flight.take() {
                    self.rebound_offside = Some((fl.kicker_team, fl.offside_flagged_receivers));
                }
                self.push_event(
                    scoring_team,
                    None,
                    None,
                    self.ball.pos.xy(),
                    MatchEventKind::PostHit,
                    "OFF THE WOODWORK! So close!".to_string(),
                );
                return false;
            }

            // GOAL!
            if cross_y > GOAL_Y_MIN && cross_y < GOAL_Y_MAX && cross_z <= GOAL_HEIGHT {
                match scoring_team {
                    TeamSide::Home => self.home_score += 1,
                    TeamSide::Away => self.away_score += 1,
                }
                let (scorer_id, scorer_name, assist_id, xg, is_pen, is_hdr, is_own_goal) =
                    if let Some(fl) = &self.ball.flight {
                        if fl.kicker_team == scoring_team {
                            (
                                Some(fl.kicker_id.clone()),
                                Some(fl.kicker_name.clone()),
                                fl.assist_player_id.clone(),
                                fl.shot_xg,
                                fl.shot_is_penalty,
                                fl.shot_is_header,
                                false,
                            )
                        } else {
                            (None, Some(fl.kicker_name.clone()), None, 0.0, false, false, true)
                        }
                    } else if let Some(idx) = self.ball.last_touch_player {
                        if self.players[idx].team == scoring_team {
                            (
                                Some(self.players[idx].player.id.clone()),
                                Some(self.players[idx].player.name.clone()),
                                None,
                                0.25,
                                false,
                                false,
                                false,
                            )
                        } else {
                            (
                                None,
                                Some(self.players[idx].player.name.clone()),
                                None,
                                0.0,
                                false,
                                false,
                                true,
                            )
                        }
                    } else {
                        (None, None, None, 0.25, false, false, false)
                    };

                // M6: a goal from a pass, cross or deflection had no Shot event, so goals could
                // exceed shots on target. Log the decisive touch as an on-target shot.
                let came_from_shot = self
                    .ball
                    .flight
                    .as_ref()
                    .is_some_and(|f| f.kind == FlightKind::Shot && f.kicker_team == scoring_team);
                if !is_own_goal && !came_from_shot {
                    let touch_pos = self
                        .ball
                        .last_touch_player
                        .map(|i| self.players[i].pos)
                        .unwrap_or(Vec2::new(crossed_x, cross_y));
                    let goal_center = Vec2::new(crossed_x, HALF_WIDTH);
                    self.push_event(
                        scoring_team,
                        scorer_id.clone(),
                        scorer_name.clone(),
                        touch_pos,
                        MatchEventKind::Shot(ShotContext {
                            distance: touch_pos.distance(goal_center),
                            visible_angle: 0.0,
                            shot_type: if is_hdr { ShotType::Header } else { ShotType::Driven },
                            pressure: 0.0,
                            is_one_on_one: false,
                            is_counter: false,
                            is_set_piece: false,
                            on_target: true,
                            xg,
                            assist_player_id: assist_id.clone(),
                        }),
                        String::new(),
                    );
                }

                let club_name = if scoring_team == TeamSide::Home {
                    self.home_club_name.clone()
                } else {
                    self.away_club_name.clone()
                };
                let scorer_label = scorer_name.clone().unwrap_or_else(|| "Goal".to_string());
                let commentary = if is_own_goal {
                    format!(
                        "OWN GOAL! Unfortunate deflection off {} puts {} ahead! ({} {} - {} {})",
                        scorer_label,
                        club_name,
                        self.home_club_name,
                        self.home_score,
                        self.away_score,
                        self.away_club_name
                    )
                } else {
                    format!(
                        "GOAL! {} scores for {}! ({} {} - {} {})",
                        scorer_label,
                        club_name,
                        self.home_club_name,
                        self.home_score,
                        self.away_score,
                        self.away_club_name
                    )
                };
                self.push_event(
                    scoring_team,
                    scorer_id,
                    scorer_name,
                    Vec2::new(crossed_x, cross_y),
                    MatchEventKind::Goal {
                        assist_player_id: assist_id,
                        xg,
                        is_penalty: is_pen,
                        is_header: is_hdr,
                    },
                    commentary,
                );

                // Add 30 match-seconds (75 ticks at 150 ticks/min) of stoppage time per goal (capped)
                if self.half == 1 {
                    self.stoppage_ticks_half1 = (self.stoppage_ticks_half1 + TICKS_PER_MINUTE / 2).min(6 * TICKS_PER_MINUTE);
                } else if self.half == 2 {
                    self.stoppage_ticks_half2 = (self.stoppage_ticks_half2 + TICKS_PER_MINUTE / 2).min(8 * TICKS_PER_MINUTE);
                }

                self.arrange_kickoff_positions(defending_team);
                self.schedule_set_piece(
                    SetPieceKind::Kickoff,
                    defending_team,
                    Vec2::new(HALF_LENGTH, HALF_WIDTH),
                    2.0,
                );
                return true;
            }

            // Failed pass logging if a pass rolled out
            self.log_uncompleted_pass_if_any();

            // Corner kick vs Goal kick depending on last touch
            if self.ball.last_touch_team == Some(defending_team) {
                let corner_y = if cross_y < HALF_WIDTH { 0.8 } else { PITCH_WIDTH - 0.8 };
                let corner_x = if crossed_x < 1.0 { 0.8 } else { PITCH_LENGTH - 0.8 };
                self.push_event(
                    scoring_team,
                    None,
                    None,
                    Vec2::new(corner_x, corner_y),
                    MatchEventKind::Corner,
                    format!(
                        "Corner kick won by {}.",
                        if scoring_team == TeamSide::Home {
                            &self.home_club_name
                        } else {
                            &self.away_club_name
                        }
                    ),
                );
                self.schedule_set_piece(SetPieceKind::Corner, scoring_team, Vec2::new(corner_x, corner_y), 1.6);
            } else {
                let gk_x = if crossed_x < 1.0 { 5.5 } else { PITCH_LENGTH - 5.5 };
                self.push_event(
                    defending_team,
                    None,
                    None,
                    Vec2::new(gk_x, HALF_WIDTH),
                    MatchEventKind::GoalKick,
                    "Goal kick.".to_string(),
                );
                self.schedule_set_piece(SetPieceKind::GoalKick, defending_team, Vec2::new(gk_x, HALF_WIDTH), 1.4);
            }
            return true;
        }

        // Check touchlines (y < 0 or y > PITCH_WIDTH) -> Throw-in
        if pos.y <= 0.0 || pos.y >= PITCH_WIDTH {
            self.log_uncompleted_pass_if_any();
            let throw_team = self
                .ball
                .last_touch_team
                .map(|t| t.opposite())
                .unwrap_or(TeamSide::Home);
            let spot = Vec2::new(
                pos.x.clamp(1.5, PITCH_LENGTH - 1.5),
                if pos.y <= 0.0 { 0.5 } else { PITCH_WIDTH - 0.5 },
            );
            self.push_event(
                throw_team,
                None,
                None,
                spot,
                MatchEventKind::ThrowIn,
                String::new(),
            );
            self.schedule_set_piece(SetPieceKind::ThrowIn, throw_team, spot, 1.2);
            return true;
        }

        false
    }

    fn log_uncompleted_pass_if_any(&mut self) {
        if let Some(fl) = self.ball.flight.take() {
            if matches!(
                fl.kind,
                FlightKind::GroundPass | FlightKind::ThroughBall | FlightKind::LoftedPass | FlightKind::Cross
            ) {
                self.push_event(
                    fl.kicker_team,
                    Some(fl.kicker_id),
                    Some(fl.kicker_name),
                    fl.origin,
                    MatchEventKind::Pass {
                        target_player_id: None,
                        end_pos: self.ball.pos.xy(),
                        completed: false,
                        progressive: false,
                        key_pass: false,
                        is_through_ball: fl.kind == FlightKind::ThroughBall,
                        is_cross: fl.kind == FlightKind::Cross,
                    },
                    String::new(),
                );
            }
        }
    }

    /// Resolves shot blocks, goalkeeper saves, aerial duels, pass receptions, offsides, and interceptions.
    fn check_ball_interactions(&mut self, prev_pos: Vec3) {
        let ball_xy = self.ball.pos.xy();
        let prev_xy = prev_pos.xy();
        let ball_z = self.ball.pos.z;
        let sh = self.second_half();

        // 1. Active SHOT: check defender blocks & goalkeeper save
        if let Some(fl) = self.ball.flight.clone() {
            if fl.kind == FlightKind::Shot {
                // Check outfield defender block along ball segment (never block penalty kicks!)
                if !fl.shot_is_penalty && self.flight_age_ticks >= 1 && ball_z <= 1.85 {
                    let mut blocker: Option<usize> = None;
                    for p in &self.players {
                        if p.team == fl.kicker_team || !p.is_on_pitch || p.sent_off || p.is_gk() {
                            continue;
                        }
                        let (perp, t) = p.pos.distance_to_segment(prev_xy, ball_xy);
                        if (0.0..=1.0).contains(&t) && perp < 1.35 {
                            blocker = Some(p.index);
                            break;
                        }
                    }
                    if let Some(b_idx) = blocker {
                        let b_team = self.players[b_idx].team;
                        let block_skill = (0.34
                            + Player::norm(self.players[b_idx].player.mental.positioning) * 0.22
                            + Player::norm(self.players[b_idx].player.mental.anticipation) * 0.16
                            + self.players[b_idx].matchday_form * 0.45
                            + self.team_form_for(b_team) * 0.55)
                            .clamp(0.18, 0.78);
                        if self.rng.chance(block_skill) {
                            let b_id = self.players[b_idx].player.id.clone();
                            let b_name = self.players[b_idx].player.name.clone();
                            self.ball.last_touch_team = Some(b_team);
                            self.ball.last_touch_player = Some(b_idx);
                            self.rebound_offside = Some((fl.kicker_team, fl.offside_flagged_receivers.clone()));
                            self.ball.flight = None;
                            // Deflect loosely: shots blocked inside/near box frequently ricochet behind byline for a corner!
                            let def_goal_x = defending_goal_x(b_team, sh);
                            let dist_to_byline = (self.players[b_idx].pos.x - def_goal_x).abs();
                            if dist_to_byline < 22.0 && self.rng.chance(0.58) {
                                let byline_dir_x = if def_goal_x < 1.0 { -1.0 } else { 1.0 };
                                let wide_y = if self.players[b_idx].pos.y >= HALF_WIDTH { 0.55 } else { -0.55 };
                                let dir = Vec2::new(byline_dir_x, wide_y).normalized();
                                let spd = self.rng.range_f32(15.0, 22.0);
                                self.ball.vel = Vec3::new(dir.x * spd, dir.y * spd, self.rng.range_f32(1.5, 4.0));
                            } else {
                                let def_angle = self.ball.vel.xy().angle() + self.rng.range_f32(-1.4, 1.4);
                                let def_speed = self.rng.range_f32(7.0, 14.0);
                                self.ball.vel = Vec3::new(def_angle.cos() * def_speed, def_angle.sin() * def_speed, self.rng.range_f32(0.8, 3.0));
                            }
                            self.push_event(
                                b_team,
                                Some(b_id),
                                Some(b_name.clone()),
                                self.players[b_idx].pos,
                                MatchEventKind::Block,
                                format!("Brave block by {}!", b_name),
                            );
                            return;
                        }
                    }
                }

                // Check Goalkeeper save!
                let gk_idx = match fl.kicker_team {
                    TeamSide::Home => 11,
                    TeamSide::Away => 0,
                };
                let gk = &self.players[gk_idx];
                if gk.is_on_pitch && !gk.sent_off && gk.dive_cooldown <= 0.0 {
                    let (perp, t) = gk.pos.distance_to_segment(prev_xy, ball_xy);
                    let gk_form = gk.matchday_form + self.team_form_for(gk.team) * 0.35;
                    let dive_reach = (3.80
                        + Player::norm(gk.player.physical.agility) * 1.40
                        + Player::norm(gk.player.physical.jumping) * 0.70
                        + gk_form.clamp(-0.08, 0.20) * 1.65)
                        .clamp(3.4, 6.6);
                    // M5: `shot_on_target` comes from the simulated trajectory (see `record_shot`),
                    // so the keeper only dives at, and is only credited with saving, shots that
                    // would otherwise have scored. Wide shots fly past for goal kicks.
                    if (0.0..=1.0).contains(&t)
                        && perp <= dive_reach
                        && ball_z <= GOAL_HEIGHT + 0.35
                        && fl.shot_on_target
                    {
                        let reflexes = Player::norm(gk.player.technical.gk_reflexes);
                        let positioning = Player::norm(gk.player.technical.gk_positioning);
                        let handling = Player::norm(gk.player.technical.gk_handling);
                        let shot_spd = self.ball.vel.speed_2d();

                        // Calibrated save probability: realistic ~66-72% of shots on target are saved
                        // Inspired goalkeeper matchday form can still create iconic giant-killing displays!
                        let reach_penalty = (perp / dive_reach).powf(1.35) * 0.34;
                        let speed_penalty = ((shot_spd - 19.5).max(0.0) / 20.0) * 0.12;
                        let xg_penalty = fl.shot_xg * 0.26;
                        let gk_skill = reflexes * 0.42 + positioning * 0.34 + handling * 0.24;

                        let mut save_prob = (0.41 + gk_skill * 0.48 + gk_form * 0.28
                            - reach_penalty
                            - speed_penalty
                            - xg_penalty)
                            .clamp(0.14, 0.89);
                        if fl.shot_is_penalty {
                            save_prob = (0.18 + reflexes * 0.12).clamp(0.12, 0.32);
                        }

                        self.players[gk_idx].dive_cooldown = 0.45;
                        if self.rng.chance(save_prob) {
                            let gk_team = self.players[gk_idx].team;
                            let gk_id = self.players[gk_idx].player.id.clone();
                            let gk_name = self.players[gk_idx].player.name.clone();
                            let gk_pos = self.players[gk_idx].pos;

                            self.ball.last_touch_team = Some(gk_team);
                            self.ball.last_touch_player = Some(gk_idx);
                            self.rebound_offside = Some((fl.kicker_team, fl.offside_flagged_receivers.clone()));
                            self.ball.flight = None;

                            // Catch cleanly vs fingertip parry behind byline (corners) or rebound
                            let catch_prob = (0.20 + handling * 0.24 - (perp / dive_reach) * 0.30).clamp(0.08, 0.50);
                            let parried = !self.rng.chance(catch_prob);
                            if parried {
                                let deflect_y = if ball_xy.y >= HALF_WIDTH { 1.0 } else { -1.0 };
                                let tip_behind = self.rng.chance(0.86);
                                let deflect_x = if tip_behind {
                                    if defending_goal_x(gk_team, sh) < 1.0 { -1.0 } else { 1.0 }
                                } else if defending_goal_x(gk_team, sh) < 1.0 {
                                    1.0
                                } else {
                                    -1.0
                                };
                                let dir = Vec2::new(deflect_x * 0.92, deflect_y * 0.38).normalized();
                                let spd = if tip_behind {
                                    self.ball.pos.z = 2.45;
                                    self.rng.range_f32(24.0, 30.0)
                                } else {
                                    self.rng.range_f32(8.0, 13.0)
                                };
                                self.ball.vel = Vec3::new(dir.x * spd, dir.y * spd, self.rng.range_f32(2.4, 4.0));
                            } else {
                                self.ball.owner = Some(gk_idx);
                                self.ball.vel = Vec3::ZERO;
                                self.players[gk_idx].decision_cooldown = 0.45;
                                self.players[gk_idx].control_grace = 0.85;
                                self.gk_in_hands = Some(gk_idx);
                            }

                            self.push_event(
                                gk_team,
                                Some(gk_id),
                                Some(gk_name.clone()),
                                gk_pos,
                                MatchEventKind::Save {
                                    shot_xg: fl.shot_xg,
                                    parried,
                                },
                                if parried {
                                    format!("Superb diving parry by {}!", gk_name)
                                } else {
                                    format!("{} gathers the shot safely.", gk_name)
                                },
                            );
                            return;
                        }
                    }
                }
                return;
            }
        }

        // 2. Pass / Cross / Clearance / Loose Ball reception & interception
        if ball_z > 2.25 {
            return; // Too high to control mid-flight
        }

        let kicker_idx = self.ball.flight.as_ref().map(|f| f.kicker_index);
        let kicker_team = self.ball.flight.as_ref().map(|f| f.kicker_team);
        let flight_is_pass = self.ball.flight.as_ref().is_some_and(|f| {
            matches!(
                f.kind,
                FlightKind::GroundPass | FlightKind::ThroughBall | FlightKind::LoftedPass | FlightKind::Cross
            )
        });
        let intended_recv = self.ball.flight.as_ref().and_then(|f| f.intended_receiver);
        let ball_speed = self.ball.vel.speed_2d();
        let mut contenders: Vec<(usize, f32)> = Vec::new();

        for p in &self.players {
            if !p.is_on_pitch || p.sent_off {
                continue;
            }
            // Prevent kicker from immediately re-catching their own pass on initial flight ticks
            if Some(p.index) == kicker_idx && self.flight_age_ticks < 6 {
                continue;
            }
            let is_opponent_pass = kicker_team.map(|kt| kt != p.team).unwrap_or(false);
            // Pressing defender right next to kicker cannot magically vacuum up every crisp pass on tick 1-2
            if is_opponent_pass && self.flight_age_ticks <= 2 {
                continue;
            }

            let (perp, t) = p.pos.distance_to_segment(prev_xy, ball_xy);
            let can_use_hands = p.is_gk()
                && is_in_penalty_area(p.pos, defending_goal_x(p.team, sh))
                && !(flight_is_pass && kicker_team == Some(p.team));
            let reach = if can_use_hands {
                1.75
            } else if Some(p.index) == intended_recv {
                1.85
            } else if !is_opponent_pass {
                1.45
            } else {
                // Opponents need to be genuinely in the pass lane to intercept a moving pass
                0.78 + Player::norm(p.player.mental.anticipation) * 0.26
            };

            if (0.0..=1.0).contains(&t) && perp <= reach {
                // An opponent in the lane only cuts out a moving pass some of the time, less often
                // the faster it travels; a slow or dead ball is simply collected
                if is_opponent_pass && ball_speed > 4.0 {
                    let ant = Player::norm(p.player.mental.anticipation);
                    let agi = Player::norm(p.player.physical.agility);
                    let speed_pen = ((ball_speed - 4.0) / 24.0).clamp(0.0, 0.55);
                    let intercept_prob = (INTERCEPT_BASE + ant * 0.30 + agi * 0.12 - speed_pen).clamp(0.08, 0.70);
                    if !self.rng.chance(intercept_prob) {
                        continue;
                    }
                }
                // Score aerial duels (factoring physical height_cm + jumping + heading + strength) vs ground control
                let skill = if ball_z > 1.15 {
                    let height_norm = ((p.player.height_cm as f32 - 165.0) / 36.0).clamp(0.0, 1.0);
                    Player::norm(p.player.technical.heading) * 0.32
                        + Player::norm(p.player.physical.jumping) * 0.28
                        + height_norm * 0.22
                        + Player::norm(p.player.physical.strength) * 0.18
                } else {
                    Player::norm(p.player.mental.anticipation) * 0.40
                        + Player::norm(p.player.technical.first_touch) * 0.35
                        + Player::norm(p.player.physical.agility) * 0.25
                };
                let intended_bonus = if Some(p.index) == intended_recv { 0.8 } else { 0.0 };
                let score = (reach - perp) + skill * 0.9 + intended_bonus + self.rng.range_f32(0.0, 0.30);
                contenders.push((p.index, score));
            }
        }

        if contenders.is_empty() {
            return;
        }
        contenders.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        let winner_idx = contenders[0].0;
        let winner_team = self.players[winner_idx].team;
        let winner_id = self.players[winner_idx].player.id.clone();
        let winner_name = self.players[winner_idx].player.name.clone();
        let winner_pos = self.players[winner_idx].pos;

        // Evaluate completed pass / offside / interception if ball was in a pass flight
        if let Some(fl) = self.ball.flight.take() {
            let is_pass_kind = matches!(
                fl.kind,
                FlightKind::GroundPass | FlightKind::ThroughBall | FlightKind::LoftedPass | FlightKind::Cross
            );

            if is_pass_kind {
                if winner_team == fl.kicker_team {
                    // Check OFFSIDE!
                    if fl.offside_flagged_receivers.contains(&winner_idx) {
                        // M7: the pass still counts, as an unsuccessful one
                        self.push_event(
                            fl.kicker_team,
                            Some(fl.kicker_id.clone()),
                            Some(fl.kicker_name.clone()),
                            fl.origin,
                            MatchEventKind::Pass {
                                target_player_id: None,
                                end_pos: winner_pos,
                                completed: false,
                                progressive: false,
                                key_pass: false,
                                is_through_ball: fl.kind == FlightKind::ThroughBall,
                                is_cross: fl.kind == FlightKind::Cross,
                            },
                            String::new(),
                        );
                        self.push_event(
                            fl.kicker_team,
                            Some(winner_id),
                            Some(winner_name.clone()),
                            winner_pos,
                            MatchEventKind::Offside,
                            format!("Offside flag raised against {}.", winner_name),
                        );
                        self.schedule_set_piece(
                            SetPieceKind::FreeKick,
                            winner_team.opposite(),
                            winner_pos,
                            1.0,
                        );
                        return;
                    }

                    // M7: a pass nobody reached, collected again by its own kicker, is unsuccessful
                    if winner_idx == fl.kicker_index {
                        self.push_event(
                            fl.kicker_team,
                            Some(fl.kicker_id.clone()),
                            Some(fl.kicker_name.clone()),
                            fl.origin,
                            MatchEventKind::Pass {
                                target_player_id: None,
                                end_pos: winner_pos,
                                completed: false,
                                progressive: false,
                                key_pass: false,
                                is_through_ball: fl.kind == FlightKind::ThroughBall,
                                is_cross: fl.kind == FlightKind::Cross,
                            },
                            String::new(),
                        );
                        self.take_control_of_ball(winner_idx);
                        return;
                    }

                    // Completed pass! Check progressive criteria (>=25% closer to opponent goal or into penalty area)
                    let goal_center = Vec2::new(attacking_goal_x(fl.kicker_team, sh), HALF_WIDTH);
                    let start_dist = fl.origin.distance(goal_center);
                    let end_dist = winner_pos.distance(goal_center);
                    let progressive = (start_dist - end_dist) >= (start_dist * 0.25).max(10.0)
                        || is_in_penalty_area(winner_pos, attacking_goal_x(fl.kicker_team, sh));

                    let team_slot = if fl.kicker_team == TeamSide::Home { 0 } else { 1 };
                    self.last_pass_kicker_by_team[team_slot] = Some((fl.kicker_id.clone(), self.tick));

                    self.push_event(
                        fl.kicker_team,
                        Some(fl.kicker_id.clone()),
                        Some(fl.kicker_name.clone()),
                        fl.origin,
                        MatchEventKind::Pass {
                            target_player_id: Some(winner_id.clone()),
                            end_pos: winner_pos,
                            completed: true,
                            progressive,
                            key_pass: false,
                            is_through_ball: fl.kind == FlightKind::ThroughBall,
                            is_cross: fl.kind == FlightKind::Cross,
                        },
                        if fl.kicker_id == winner_id {
                            String::new()
                        } else if fl.kind == FlightKind::ThroughBall {
                            format!("Incisive through ball by {} finds {}!", fl.kicker_name, winner_name)
                        } else if fl.kind == FlightKind::Cross {
                            format!("{} delivers a cross toward {}!", fl.kicker_name, winner_name)
                        } else {
                            String::new()
                        },
                    );

                    // Immediate HEADER SHOT if receiving an aerial cross inside 13.5m of goal (with contested aerial check!)
                    if fl.kind == FlightKind::Cross && ball_z >= 1.15 && end_dist < 13.5 && !self.players[winner_idx].is_gk() && self.rng.chance(0.42) {
                        let bonus = self.home_bonus_for(winner_team);
                        let cur_min = self.match_minute();
                        let cur_sec = self.match_second();
                        let ev = execute_shot(
                            winner_idx,
                            ShotType::Header,
                            fl.is_set_piece,
                            fl.is_counter,
                            Some(fl.kicker_id),
                            &mut self.players,
                            &mut self.ball,
                            sh,
                            bonus,
                            self.tick,
                            cur_min,
                            cur_sec,
                            &mut self.rng,
                        );
                        self.record_shot(ev);
                        self.flight_age_ticks = 0;
                        return;
                    }
                } else {
                    // Opponent wins the pass: an unsuccessful pass for the kicker first
                    self.push_event(
                        fl.kicker_team,
                        Some(fl.kicker_id.clone()),
                        Some(fl.kicker_name.clone()),
                        fl.origin,
                        MatchEventKind::Pass {
                            target_player_id: None,
                            end_pos: winner_pos,
                            completed: false,
                            progressive: false,
                            key_pass: false,
                            is_through_ball: fl.kind == FlightKind::ThroughBall,
                            is_cross: fl.kind == FlightKind::Cross,
                        },
                        String::new(),
                    );

                    let def_goal_x = defending_goal_x(winner_team, sh);
                    let in_own_third = (winner_pos.x - def_goal_x).abs() < 33.0;
                    let aerial = ball_z > 1.15;
                    let is_gk = self.players[winner_idx].is_gk();

                    // M3: a defender meeting an aerial ball in his own third heads it clear rather
                    // than controlling it. A clearance, not an interception.
                    if aerial && in_own_third && !is_gk {
                        let to_corner = fl.kind == FlightKind::Cross
                            && is_in_penalty_area(winner_pos, def_goal_x)
                            && self.rng.chance(0.45);
                        if to_corner {
                            let byline_x = if def_goal_x < 1.0 { -1.0 } else { 1.0 };
                            let wide_y = if winner_pos.y >= HALF_WIDTH { 0.65 } else { -0.65 };
                            let dir = Vec2::new(byline_x, wide_y).normalized();
                            self.ball.owner = None;
                            self.ball.last_touch_team = Some(winner_team);
                            self.ball.last_touch_player = Some(winner_idx);
                            self.ball.vel = Vec3::new(dir.x * 16.5, dir.y * 16.5, 2.8);
                        } else {
                            execute_clearance(winner_idx, &mut self.players, &mut self.ball, sh, &mut self.rng);
                            self.flight_age_ticks = 0;
                        }
                        self.push_event(
                            winner_team,
                            Some(winner_id),
                            Some(winner_name.clone()),
                            winner_pos,
                            MatchEventKind::Clearance,
                            if to_corner {
                                format!("{} heads the cross behind for a corner.", winner_name)
                            } else {
                                format!("{} heads it clear.", winner_name)
                            },
                        );
                        return;
                    }

                    // M4: only a pass still moving at pace is intercepted; picking up a dead ball
                    // or a keeper claiming it is a recovery
                    let intercepted = ball_speed >= 4.0 && !is_gk;
                    self.push_event(
                        winner_team,
                        Some(winner_id.clone()),
                        Some(winner_name.clone()),
                        winner_pos,
                        if intercepted { MatchEventKind::Interception } else { MatchEventKind::Recovery },
                        if intercepted {
                            format!("{} reads the pass and intercepts!", winner_name)
                        } else {
                            String::new()
                        },
                    );
                    // PPDA high defensive action tracking
                    let opp_rel_x = world_to_rel_x(winner_pos.x, fl.kicker_team, sh);
                    if opp_rel_x <= 63.0 {
                        match winner_team {
                            TeamSide::Home => self.telemetry.home_high_def_actions += 1,
                            TeamSide::Away => self.telemetry.away_high_def_actions += 1,
                        }
                    }
                    match winner_team {
                        TeamSide::Home => self.home_transition_timer = 5.5,
                        TeamSide::Away => self.away_transition_timer = 5.5,
                    }
                }
            } else {
                // Loose ball / clearance recovery
                self.push_event(
                    winner_team,
                    Some(winner_id),
                    Some(winner_name),
                    winner_pos,
                    MatchEventKind::Recovery,
                    String::new(),
                );
            }
        } else {
            // M9: a rebound off the keeper, a defender's block or the woodwork reaching a player
            // who was offside when the shot was struck
            if let Some((shooting_team, flagged)) = self.rebound_offside.take() {
                if shooting_team == winner_team && flagged.contains(&winner_idx) {
                    self.push_event(
                        winner_team,
                        Some(winner_id),
                        Some(winner_name.clone()),
                        winner_pos,
                        MatchEventKind::Offside,
                        format!("Offside! {} was beyond the last defender when the shot was struck.", winner_name),
                    );
                    self.schedule_set_piece(SetPieceKind::FreeKick, winner_team.opposite(), winner_pos, 1.0);
                    return;
                }
            }
            if self.ball.last_touch_player != Some(winner_idx) {
                // M2: a loose ball after a block, parry, post hit, deflected tackle or heavy touch,
                // won by anyone but the player who last touched it
                self.push_event(
                    winner_team,
                    Some(winner_id),
                    Some(winner_name),
                    winner_pos,
                    MatchEventKind::Recovery,
                    String::new(),
                );
            }
        }

        // M3: a defender who wins the ball back near his own goal with an opponent close by
        // usually clears it first time instead of trying to play out
        let regained = self.ball.last_touch_team != Some(winner_team);
        if regained && self.should_clear_first_time(winner_idx) {
            execute_clearance(winner_idx, &mut self.players, &mut self.ball, sh, &mut self.rng);
            self.flight_age_ticks = 0;
            self.push_event(
                winner_team,
                Some(self.players[winner_idx].player.id.clone()),
                Some(self.players[winner_idx].player.name.clone()),
                winner_pos,
                MatchEventKind::Clearance,
                String::new(),
            );
            return;
        }

        self.take_control_of_ball(winner_idx);
        let hands = self.players[winner_idx].is_gk()
            && is_in_penalty_area(winner_pos, defending_goal_x(winner_team, sh))
            && !(flight_is_pass && kicker_team == Some(winner_team));
        if hands && self.ball.owner == Some(winner_idx) {
            self.gk_in_hands = Some(winner_idx);
        }
    }

    fn should_clear_first_time(&mut self, idx: usize) -> bool {
        let p = &self.players[idx];
        if p.is_gk() {
            return false;
        }
        let own_goal = Vec2::new(defending_goal_x(p.team, self.second_half()), HALF_WIDTH);
        let dist_to_goal = p.pos.distance(own_goal);
        if dist_to_goal > 30.0 {
            return false;
        }
        let nearest_opp = self
            .players
            .iter()
            .filter(|o| o.team != p.team && o.is_on_pitch && !o.sent_off)
            .map(|o| o.pos.distance(p.pos))
            .fold(f32::MAX, f32::min);
        let danger = if dist_to_goal < 18.0 { 7.0 } else { 4.5 };
        if nearest_opp > danger {
            return false;
        }
        let composure = Player::norm(p.player.mental.composure);
        let chance = if dist_to_goal < 18.0 { 0.80 } else { 0.55 } - composure * 0.25;
        self.rng.chance(chance)
    }

    /// The player who won the ball takes it: a clean first touch, or a heavy touch that runs
    /// a couple of metres away (fast ball, poor first touch, wet pitch).
    fn take_control_of_ball(&mut self, winner_idx: usize) {
        let winner_team = self.players[winner_idx].team;
        // First-touch control check (heavy touch if incoming ball is fast & poor first_touch, worsened by wet pitch!)
        let incoming_speed = self.ball.vel.speed_2d();
        let first_touch = Player::norm(self.players[winner_idx].player.technical.first_touch);
        let heavy_touch_prob = if incoming_speed > 15.0 && !self.players[winner_idx].is_gk() {
            ((incoming_speed - 14.5) / 35.0 * (1.15 - first_touch) + self.conditions.first_touch_wet_penalty())
                .clamp(0.0, 0.26)
        } else {
            0.0
        };

        self.ball.last_touch_team = Some(winner_team);
        self.ball.last_touch_player = Some(winner_idx);

        if self.rng.chance(heavy_touch_prob) {
            // Slight heavy touch bounces forward ~2-3m
            self.ball.owner = None;
            let bounce_dir = Vec2::from_angle(self.players[winner_idx].facing + self.rng.range_f32(-0.5, 0.5));
            self.ball.vel = Vec3::new(bounce_dir.x * 5.0, bounce_dir.y * 5.0, 0.6);
        } else {
            self.ball.owner = Some(winner_idx);
            self.ball.vel = Vec3::ZERO;
            self.players[winner_idx].control_grace = 0.29;
            let tempo_mult = self.tactics_for(winner_team).instructions.tempo.decision_interval_mult();
            self.players[winner_idx].decision_cooldown = (0.34 * tempo_mult).clamp(0.20, 0.58);
        }
    }

    fn step_all_players(&mut self) {
        let sh = self.second_half();
        let ball_xy = self.ball.pos.xy();
        let owner = self.ball.owner;
        let poss_team = owner.map(|i| self.players[i].team).or(self.ball.last_touch_team);

        let home_ins = self.home_tactics.instructions.clone();
        let away_ins = self.away_tactics.instructions.clone();
        let home_opp = self.home_tactics.opposition_instructions.clone();
        let away_opp = self.away_tactics.opposition_instructions.clone();

        // During a pass, the intended receiver runs onto it and the passer doesn't chase it
        let pass_run = self.ball.flight.as_ref().and_then(|f| {
            matches!(
                f.kind,
                FlightKind::GroundPass | FlightKind::ThroughBall | FlightKind::LoftedPass | FlightKind::Cross
            )
            .then(|| {
                // Meet the ball where its path passes closest to the receiver: along the ground
                // roll up to where it would stop, or at the aim point for a ball in the air.
                let rest_point = if self.ball.pos.z < 0.3 {
                    let v = self.ball.vel.xy();
                    let speed = v.length();
                    if speed > 0.1 {
                        ball_xy + v * (1.0 / speed) * (speed * speed / (2.0 * self.conditions.ground_decel()))
                    } else {
                        ball_xy
                    }
                } else {
                    f.target
                };
                let meet_point = f
                    .intended_receiver
                    .map(|r| {
                        let (_, t) = self.players[r].pos.distance_to_segment(ball_xy, rest_point);
                        ball_xy + (rest_point - ball_xy) * t.clamp(0.0, 1.0)
                    })
                    .unwrap_or(rest_point);
                PassRun {
                    team: f.kicker_team,
                    kicker: f.kicker_index,
                    receiver: f.intended_receiver,
                    meet_point,
                }
            })
        });
        let home_plan = build_team_movement_plan(
            &self.players,
            TeamSide::Home,
            ball_xy,
            owner,
            &home_ins,
            &home_opp,
            self.home_talk.press_intensity_delta,
            sh,
            pass_run.as_ref(),
        );
        let away_plan = build_team_movement_plan(
            &self.players,
            TeamSide::Away,
            ball_xy,
            owner,
            &away_ins,
            &away_opp,
            self.away_talk.press_intensity_delta,
            sh,
            pass_run.as_ref(),
        );

        let mut targets: Vec<(Vec2, f32, PlayerActionState)> = Vec::with_capacity(self.players.len());
        for p in &self.players {
            if owner == Some(p.index) {
                // Ball carrier drives smoothly toward their dribble target, slowed realistically if contained by a defender!
                let goal_center = Vec2::new(attacking_goal_x(p.team, sh), HALF_WIDTH);
                let carry_target = if p.target_pos.distance(p.pos) > 1.0 {
                    p.target_pos
                } else {
                    goal_center
                };
                let carry_dir = (carry_target - p.pos).normalized();
                let contained = self.players.iter().any(|opp| {
                    opp.team != p.team
                        && opp.is_on_pitch
                        && !opp.sent_off
                        && !opp.is_gk()
                        && opp.pos.distance(p.pos) < 3.4
                        && (opp.pos - p.pos).normalized().dot(carry_dir) > 0.25
                });
                let urgency = if contained { 0.42 } else { 0.84 };
                targets.push((carry_target, urgency, PlayerActionState::Dribbling));
            } else {
                let (ins, opp_ins, plan, trans_timer) = match p.team {
                    TeamSide::Home => (&home_ins, &home_opp, &home_plan, self.home_transition_timer),
                    TeamSide::Away => (&away_ins, &away_opp, &away_plan, self.away_transition_timer),
                };
                let in_poss = poss_team == Some(p.team);
                targets.push(compute_off_ball_target(
                    p,
                    &self.players,
                    ball_xy,
                    owner,
                    in_poss,
                    trans_timer,
                    ins,
                    opp_ins,
                    plan,
                    sh,
                ));
            }
        }

        let weather_stam = self.conditions.stamina_mult;
        for (i, (target, urgency, state)) in targets.into_iter().enumerate() {
            let has_ball = owner == Some(i);
            let press_mult = match self.players[i].team {
                TeamSide::Home => home_ins.pressing_intensity.stamina_cost_multiplier() * weather_stam,
                TeamSide::Away => away_ins.pressing_intensity.stamina_cost_multiplier() * weather_stam,
            };
            self.players[i].state = state;
            self.players[i].step_movement(target, urgency, has_ball, press_mult, DT);
        }
    }
}

fn resolve_lineup(tactics: &TeamTactics, squad: &[Player], club_id: &str) -> (Vec<Player>, Vec<Player>) {
    let mut picked_ids: Vec<String> = Vec::new();
    let mut starters: Vec<Player> = Vec::with_capacity(11);

    for slot in &tactics.slots {
        if let Some(pid) = &slot.player_id {
            if let Some(p) = squad
                .iter()
                .find(|p| &p.id == pid && !picked_ids.contains(&p.id) && p.is_available())
            {
                starters.push(p.clone());
                picked_ids.push(p.id.clone());
                continue;
            }
        }
        // Fallback: pick best remaining fit player matching slot position
        if let Some(p) = squad
            .iter()
            .filter(|p| !picked_ids.contains(&p.id) && p.is_available())
            .max_by(|a, b| {
                let sa = a.position_familiarity(slot.position) * 100.0 + a.current_ability() as f32;
                let sb = b.position_familiarity(slot.position) * 100.0 + b.current_ability() as f32;
                sa.partial_cmp(&sb).unwrap_or(std::cmp::Ordering::Equal)
            })
            .or_else(|| {
                // Emergency fallback if catastrophic injury crisis leaves < 11 fit players: pick least-injured
                squad
                    .iter()
                    .filter(|p| !picked_ids.contains(&p.id))
                    .min_by_key(|p| p.injury_days_remaining)
            })
        {
            starters.push(p.clone());
            picked_ids.push(p.id.clone());
        }
    }

    // M12: a squad with fewer than 11 players in total (a custom data pack, or injuries and
    // suspensions piling up) is completed with low-rated trialists instead of crashing the engine,
    // which assumes 11 players a side.
    while starters.len() < 11 {
        let i = starters.len();
        let position = tactics.slots.get(i).map(|s| s.position).unwrap_or(if i == 0 {
            ofm_core::Position::GK
        } else {
            ofm_core::Position::CM
        });
        starters.push(trialist_player(club_id, i, position));
    }

    let mut bench: Vec<Player> = Vec::new();
    for sid in &tactics.substitutes {
        if let Some(p) = squad
            .iter()
            .find(|p| &p.id == sid && !picked_ids.contains(&p.id) && p.is_available())
        {
            bench.push(p.clone());
            picked_ids.push(p.id.clone());
        }
    }
    // Ensure up to 7 bench players: at most 1 GK unless outfield depth is exhausted
    let mut bench_gks = bench
        .iter()
        .filter(|p| p.position == ofm_core::Position::GK)
        .count();
    for p in squad {
        if bench.len() >= 7 {
            break;
        }
        if !picked_ids.contains(&p.id) && p.is_available() {
            if p.position == ofm_core::Position::GK && bench_gks >= 1 {
                continue;
            }
            if p.position == ofm_core::Position::GK {
                bench_gks += 1;
            }
            bench.push(p.clone());
            picked_ids.push(p.id.clone());
        }
    }
    for p in squad {
        if bench.len() >= 7 {
            break;
        }
        if !picked_ids.contains(&p.id) && p.is_available() {
            bench.push(p.clone());
            picked_ids.push(p.id.clone());
        }
    }

    (starters, bench)
}

/// A low-rated stand-in used only to complete a team that cannot field eleven players.
fn trialist_player(club_id: &str, n: usize, position: ofm_core::Position) -> Player {
    use ofm_core::*;
    let skill = 6;
    let gk = if position == Position::GK { 8 } else { 3 };
    Player {
        id: format!("trialist_{club_id}_{n}"),
        name: format!("Trialist {}", n + 1),
        date_of_birth: "2008-01-01".to_string(),
        nationality: "Valoria".to_string(),
        club_id: None,
        shirt_number: (90 + n as u8).min(99),
        position,
        secondary_positions: vec![],
        preferred_foot: PreferredFoot::Right,
        height_cm: 178,
        weight_kg: 72,
        technical: TechnicalAttributes {
            finishing: skill,
            passing: skill,
            first_touch: skill,
            dribbling: skill,
            crossing: skill,
            tackling: skill,
            heading: skill,
            long_shots: skill,
            technique: skill,
            gk_reflexes: gk,
            gk_handling: gk,
            gk_positioning: gk,
        },
        physical: PhysicalAttributes {
            acceleration: skill,
            pace: skill,
            stamina: skill,
            strength: skill,
            agility: skill,
            balance: skill,
            jumping: skill,
        },
        mental: MentalAttributes {
            decisions: skill,
            anticipation: skill,
            vision: skill,
            composure: skill,
            positioning: skill,
            concentration: skill,
            teamwork: skill,
            work_rate: skill,
            off_the_ball: skill,
        },
        personality: Personality {
            professionalism: 10,
            ambition: 10,
            determination: 10,
            consistency: 10,
            temperament: 10,
        },
        contract: Contract {
            weekly_wage: 0,
            expiry_year: 0,
            release_clause: None,
            is_loan: false,
            loan_from_club_id: None,
            loan_original_wage: None,
            loan_original_expiry: None,
        },
        development: DevelopmentProfile {
            true_potential_ceiling: 60,
            peak_age: 27,
            development_rate: 1.0,
            growth_accumulator: 0.0,
            scout_confidence: 1.0,
            scout_noise_seed: 0,
        },
        condition: 1.0,
        sharpness: 0.8,
        morale: 0.6,
        injury_days_remaining: 0,
        active_injury: None,
        injury_history: vec![],
        suspended_matches: 0,
        seasons_unattached: 0,
        transfer_listed: false,
        loan_listed: false,
        season_stats: PlayerSeasonStats::default(),
        career_history: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ofm_core::*;

    #[test]
    fn high_tempo_moves_the_ball_more_often_than_slow_tempo() {
        let passes_with = |tempo: ofm_tactics::Tempo| -> u32 {
            let mut total = 0;
            for seed in 0..24 {
                let mut home = dummy_team("h", 13);
                home.tactics.instructions.tempo = tempo;
                let mut engine = MatchEngine::new(home, dummy_team("a", 13), 100 + seed);
                let res = engine.run_to_completion();
                total += res.stats.home.passes_attempted;
            }
            total
        };
        let high = passes_with(ofm_tactics::Tempo::High);
        let slow = passes_with(ofm_tactics::Tempo::Slow);
        // Measured effect is ~8–9% over 24 paired seeds; 3% leaves room for platform float noise.
        assert!(high as f32 > slow as f32 * 1.03, "high={high} slow={slow}");
    }

    #[test]
    fn short_squad_is_completed_with_trialists() {
        let mut home = dummy_team("h", 12);
        home.squad.truncate(8);
        let away = dummy_team("a", 12);
        let mut engine = MatchEngine::new(home, away, 7);
        let res = engine.run_to_completion();
        assert!(engine.players[0..11].iter().filter(|p| p.player.id.starts_with("trialist_")).count() == 3);
        assert!(res.home_score < 30);
    }

    fn dummy_player(id: &str, pos: Position, skill: u8) -> Player {
        Player {
            id: id.to_string(),
            name: format!("Player {}", id),
            date_of_birth: "2000-05-01".to_string(),
            nationality: "Valoria".to_string(),
            club_id: Some("c1".to_string()),
            shirt_number: 1,
            position: pos,
            secondary_positions: vec![],
            preferred_foot: PreferredFoot::Right,
            height_cm: 182,
            weight_kg: 76,
            technical: TechnicalAttributes {
                finishing: skill,
                passing: skill,
                first_touch: skill,
                dribbling: skill,
                crossing: skill,
                tackling: skill,
                heading: skill,
                long_shots: skill,
                technique: skill,
                gk_reflexes: if pos == Position::GK { skill } else { 3 },
                gk_handling: if pos == Position::GK { skill } else { 3 },
                gk_positioning: if pos == Position::GK { skill } else { 3 },
            },
            physical: PhysicalAttributes {
                acceleration: skill,
                pace: skill,
                stamina: skill,
                strength: skill,
                agility: skill,
                balance: skill,
                jumping: skill,
            },
            mental: MentalAttributes {
                decisions: skill,
                anticipation: skill,
                vision: skill,
                composure: skill,
                positioning: skill,
                concentration: skill,
                teamwork: skill,
                work_rate: skill,
                off_the_ball: skill,
            },
            personality: Personality {
                professionalism: 12,
                ambition: 12,
                determination: 12,
                consistency: 12,
                temperament: 12,
            },
            contract: Contract {
                weekly_wage: 20_000,
                expiry_year: 2029,
                release_clause: None,
                is_loan: false,
                loan_from_club_id: None,
                loan_original_wage: None,
                loan_original_expiry: None,
            },
            development: DevelopmentProfile {
                true_potential_ceiling: 150,
                peak_age: 27,
                development_rate: 1.0,
                growth_accumulator: 0.0,
                scout_confidence: 0.8,
                scout_noise_seed: 123,
            },
            condition: 1.0,
            sharpness: 0.9,
            morale: 0.75,
            injury_days_remaining: 0,
            active_injury: None,
            injury_history: vec![],
            suspended_matches: 0,
            seasons_unattached: 0,
            transfer_listed: false,
            loan_listed: false,
            season_stats: PlayerSeasonStats::default(),
            career_history: vec![],
        }
    }

    fn dummy_team(prefix: &str, skill: u8) -> TeamMatchSetup {
        let positions = [
            Position::GK, Position::LB, Position::CB, Position::CB, Position::RB,
            Position::DM, Position::CM, Position::CM, Position::LW, Position::ST, Position::RW,
            Position::GK, Position::CB, Position::CM, Position::ST, Position::LW,
        ];
        let squad: Vec<Player> = positions
            .iter()
            .enumerate()
            .map(|(i, &pos)| dummy_player(&format!("{prefix}_{i}"), pos, skill))
            .collect();
        let mut tactics = TeamTactics::from_formation("4-3-3");
        tactics.auto_pick_lineup(&squad);
        TeamMatchSetup {
            club_id: prefix.to_string(),
            club_name: format!("Club {prefix}"),
            short_name: prefix.to_uppercase(),
            primary_color: "#1B4D89".to_string(),
            secondary_color: "#FFFFFF".to_string(),
            tactics,
            squad,
        }
    }

    #[test]
    fn match_is_completely_deterministic_for_same_seed() {
        let mut e1 = MatchEngine::new(dummy_team("h", 13), dummy_team("a", 13), 98765);
        let mut e2 = MatchEngine::new(dummy_team("h", 13), dummy_team("a", 13), 98765);
        let r1 = e1.run_to_completion();
        let r2 = e2.run_to_completion();
        assert_eq!(r1.home_score, r2.home_score);
        assert_eq!(r1.away_score, r2.away_score);
        assert_eq!(r1.stats.home.shots, r2.stats.home.shots);
        assert_eq!(r1.stats.home.passes_completed, r2.stats.home.passes_completed);
        assert_eq!(r1.events.len(), r2.events.len());
    }

    #[test]
    fn live_substitution_works_mid_match() {
        let mut engine = MatchEngine::new(dummy_team("h", 13), dummy_team("a", 13), 42);
        engine.step_ticks(3000);
        let out_id = engine.players[9].player.id.clone();
        let in_id = engine.home_bench[1].id.clone();
        assert!(engine.make_substitution(TeamSide::Home, &out_id, &in_id).is_ok());
        assert_eq!(engine.home_subs_used, 1);
        assert_eq!(engine.players[9].player.id, in_id);
    }

    #[test]
    fn knockout_match_resolves_draws_via_extra_time_or_penalties() {
        // Test across several seeds so at least one goes to Extra Time / Penalty Shootout
        let mut saw_extra_time = false;
        for seed in 100..112 {
            let mut engine = MatchEngine::new(dummy_team("h", 13), dummy_team("a", 13), seed);
            engine.set_knockout(true);
            let res = engine.run_to_completion();
            if res.went_to_extra_time {
                saw_extra_time = true;
            }
            let decisive = res.home_score != res.away_score
                || match (res.penalties_home, res.penalties_away) {
                    (Some(ph), Some(pa)) => ph != pa,
                    _ => false,
                };
            assert!(
                decisive,
                "Knockout match seed {} ended without a decisive winner ({}-{}, pens {:?}-{:?})",
                seed, res.home_score, res.away_score, res.penalties_home, res.penalties_away
            );
        }
        assert!(saw_extra_time, "Expected at least one tied knockout match to trigger Extra Time");
    }
}
