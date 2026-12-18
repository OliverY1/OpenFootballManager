use crate::awards::{compute_season_awards, SeasonAwards};
use crate::career::{
    compute_board_confidence, derive_tactical_identity, evaluate_ai_manager_security,
    generate_replacement_ai_manager, BoardConfidenceReport, BoardRequestKind, JobVacancy,
    LeagueManagerStatusRow, ManagerClubSpell, ManagerMovement, ManagerProfile, TrophyRecord,
};
use crate::development::apply_monthly_development_with_training;
use crate::dynamics::{compute_club_dynamics, ClubDynamicsReport, TeamMeetingTone};
use crate::finances::{
    compute_ffp_report, is_club_in_ffp_breach, FfpReport, FinanceCategory, FinancialTransaction,
};
use crate::fixtures::{
    cup_round_schedule, generate_cup_round, generate_double_round_robin_with_prefix,
};
use crate::media::{
    build_assistant_briefing, build_press_conference, resolve_press_conference, AssistantBriefing,
    PressConferenceOutcome, PressConferencePack, PressTone,
};
use crate::medical::{assess_player_medical, roll_weekly_injury, PlayerMedicalReport};
use crate::scouting::{
    build_scout_report, effective_scout_skill, ScoutReportSummary, ScoutingAssignment,
    MAX_ACTIVE_SCOUT_ASSIGNMENTS,
};
use crate::table::compute_league_table;
use crate::training::{
    IndividualFocus, TeamTrainingFocus, TrainingGainLog, TrainingSchedule,
};
use crate::transfers::{
    transfer_window_status, ContractRenewalResponse, IncomingBidStatus, IncomingTransferBid,
    TransferOfferRequest, TransferOfferResponse, TransferRecord, TransferWindowStatus,
};
use crate::youth::generate_youth_intake_for_club;
use chrono::{Datelike, Duration, NaiveDate};
use ofm_ai::{
    build_ai_tactics, evaluate_transfer_offer_for_seller, identify_ai_transfer_need,
    run_ai_in_match_management, score_ai_transfer_target,
};
use ofm_analytics::MatchStatsReport;
use ofm_core::{
    BoardExpectation, CareerHistoryEntry, Club, Competition, DeterministicRng, Fixture,
    FixtureStatus, InjuryRecord, LeagueTableRow, MatchEventKind, Player, PlayerSeasonStats,
    SeasonHistoryEntry, TeamSide,
};
use ofm_match::{MatchEngine, MatchResult, TeamMatchSetup};
use ofm_tactics::TeamTactics;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const CUP_COMPETITION_ID: &str = "comp_valoria_cup";

/// Board expectation for a club ranked `rank` (0 = highest reputation) of `n` in its league.
/// For a 16-club league: 1st–3rd title, 4th–6th continental, 7th–9th top half,
/// 10th–12th mid-table, 13th–16th avoid relegation.
fn expectation_for_rank(rank: usize, n: usize) -> BoardExpectation {
    let pos16 = rank * 16 / n.max(1);
    match pos16 {
        0..=2 => BoardExpectation::WinTitle,
        3..=5 => BoardExpectation::QualifyContinental,
        6..=8 => BoardExpectation::TopHalf,
        9..=11 => BoardExpectation::MidTable,
        _ => BoardExpectation::AvoidRelegation,
    }
}

/// Cost of one facility level, as the board charges the user for a training upgrade.
const FACILITY_UPGRADE_COST: i64 = 3_500_000;
/// Maximum registered senior squad size for any club (user or AI).
pub const MAX_SQUAD_SIZE: usize = 32;

fn default_cup_name() -> String {
    "Valoria FA Cup".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewsItem {
    pub date: String,
    pub headline: String,
    pub body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletedMatchRecord {
    pub fixture_id: String,
    #[serde(default)]
    pub competition_id: String,
    #[serde(default)]
    pub is_knockout: bool,
    pub matchday: u32,
    pub date: String,
    pub home_club_id: String,
    pub away_club_id: String,
    pub home_goals: u8,
    pub away_goals: u8,
    #[serde(default)]
    pub went_to_extra_time: bool,
    #[serde(default)]
    pub penalties_home: Option<u8>,
    #[serde(default)]
    pub penalties_away: Option<u8>,
    pub stats: MatchStatsReport,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldState {
    pub world_name: String,
    pub seed: u64,
    pub current_date: String,
    pub current_matchday: u32,
    pub user_club_id: String,
    /// Primary (top-tier) competition kept for backward compatibility with v0.1–v0.3 saves.
    pub competition: Competition,
    /// Full pyramid of league competitions (Tier 1, Tier 2, ...).
    #[serde(default)]
    pub competitions: Vec<Competition>,
    #[serde(default = "default_cup_name")]
    pub cup_name: String,
    pub clubs: BTreeMap<String, Club>,
    pub players: BTreeMap<String, Player>,
    pub club_tactics: BTreeMap<String, TeamTactics>,
    pub fixtures: Vec<Fixture>,
    #[serde(default)]
    pub cup_fixtures: Vec<Fixture>,
    pub transfers: Vec<TransferRecord>,
    pub news: Vec<NewsItem>,
    pub completed_matches: BTreeMap<String, CompletedMatchRecord>,
    #[serde(default)]
    pub season_history: Vec<SeasonHistoryEntry>,
    #[serde(default)]
    pub season_complete: bool,
    #[serde(default)]
    pub season_start_date: String,
    #[serde(default)]
    cup_prizes_awarded_season: u32,
    #[serde(default)]
    pub incoming_bids: Vec<IncomingTransferBid>,
    #[serde(default)]
    pub scouting_assignments: Vec<ScoutingAssignment>,
    #[serde(default)]
    pub player_knowledge: BTreeMap<String, f32>,
    #[serde(default)]
    pub financial_ledger: Vec<FinancialTransaction>,
    #[serde(default)]
    pub training_schedule: TrainingSchedule,
    #[serde(default)]
    pub player_training_focus: BTreeMap<String, IndividualFocus>,
    #[serde(default)]
    pub rested_players: BTreeSet<String>,
    #[serde(default)]
    pub training_log: Vec<TrainingGainLog>,
    #[serde(default)]
    pub last_team_meeting_matchday: u32,
    #[serde(default)]
    pub manager_profile: ManagerProfile,
    #[serde(default)]
    pub job_vacancies: Vec<JobVacancy>,
    #[serde(default)]
    pub manager_movements: Vec<ManagerMovement>,
    #[serde(default)]
    pub season_awards: Vec<SeasonAwards>,
    #[serde(default)]
    pub last_board_request_matchday: u32,
    #[serde(default)]
    pub last_press_conference_matchday: u32,
    /// Clubs granted a first-round bye when total club count is not a power of two (S3).
    #[serde(default)]
    pub cup_bye_clubs: Vec<String>,
    /// Tracks the last season in which the user received an expiring-contract warning (S5).
    #[serde(default)]
    pub expiry_warning_sent_season: u32,
    /// Tracks the matchday on which the user last switched clubs via Job Centre.
    #[serde(default)]
    pub last_job_switch_matchday: u32,
}

impl WorldState {
    pub fn new(
        world_name: String,
        start_date: String,
        competition: Competition,
        clubs_vec: Vec<Club>,
        players_vec: Vec<Player>,
        user_club_id: String,
        seed: u64,
    ) -> Self {
        Self::new_with_competitions(
            world_name,
            start_date,
            vec![competition],
            clubs_vec,
            players_vec,
            user_club_id,
            seed,
        )
    }

    pub fn new_with_competitions(
        world_name: String,
        start_date: String,
        mut competitions: Vec<Competition>,
        clubs_vec: Vec<Club>,
        players_vec: Vec<Player>,
        user_club_id: String,
        seed: u64,
    ) -> Self {
        competitions.sort_by_key(|c| c.tier);
        let primary_comp = competitions
            .first()
            .cloned()
            .expect("At least one competition is required");

        let mut clubs = BTreeMap::new();
        for c in clubs_vec {
            clubs.insert(c.id.clone(), c);
        }
        let mut players = BTreeMap::new();
        for p in players_vec {
            players.insert(p.id.clone(), p);
        }

        // Generate double round-robin schedules for every league tier
        let fixtures = Self::build_league_schedules(&competitions, &clubs, &start_date);

        // Generate Valoria FA Cup opening round across all clubs in the pyramid (with byes if non-power-of-2)
        let (cup_fixtures, cup_bye_clubs) = Self::build_opening_cup_round(
            primary_comp.current_season,
            &start_date,
            &clubs,
            seed,
        );

        // Initialize starting tactics for every club
        let mut club_tactics = BTreeMap::new();
        for (cid, club) in &clubs {
            let squad: Vec<Player> = players
                .values()
                .filter(|p| p.club_id.as_deref() == Some(cid.as_str()))
                .cloned()
                .collect();
            let tactics = build_ai_tactics(club, &squad, 7000, true);
            club_tactics.insert(cid.clone(), tactics);
        }

        let user_club = clubs.get(&user_club_id);
        let club_name = user_club
            .map(|c| c.name.clone())
            .unwrap_or_else(|| user_club_id.clone());
        let user_comp_name = user_club
            .and_then(|c| competitions.iter().find(|comp| comp.id == c.league_id))
            .map(|c| c.name.clone())
            .unwrap_or_else(|| primary_comp.name.clone());

        let news = vec![NewsItem {
            date: start_date.clone(),
            headline: format!("Welcome to {}", club_name),
            body: format!(
                "You have been appointed manager of {} for the {} {} season (plus the {}). Inspect your squad, finalize your tactical setup, and prepare for Matchday 1.",
                club_name, primary_comp.current_season, user_comp_name, default_cup_name()
            ),
        }];

        let manager_profile = clubs
            .get(&user_club_id)
            .map(|c| ManagerProfile::for_starting_club(c, primary_comp.current_season))
            .unwrap_or_default();

        Self {
            world_name,
            seed,
            current_date: start_date.clone(),
            current_matchday: 1,
            user_club_id,
            competition: primary_comp,
            competitions,
            cup_name: default_cup_name(),
            clubs,
            players,
            club_tactics,
            fixtures,
            cup_fixtures,
            transfers: Vec::new(),
            news,
            completed_matches: BTreeMap::new(),
            season_history: Vec::new(),
            season_complete: false,
            season_start_date: start_date,
            cup_prizes_awarded_season: 0,
            incoming_bids: Vec::new(),
            scouting_assignments: Vec::new(),
            player_knowledge: BTreeMap::new(),
            financial_ledger: Vec::new(),
            training_schedule: TrainingSchedule::default(),
            player_training_focus: BTreeMap::new(),
            rested_players: BTreeSet::new(),
            training_log: Vec::new(),
            last_team_meeting_matchday: 0,
            manager_profile,
            job_vacancies: Vec::new(),
            manager_movements: Vec::new(),
            season_awards: Vec::new(),
            last_board_request_matchday: 0,
            last_press_conference_matchday: 0,
            cup_bye_clubs,
            expiry_warning_sent_season: 0,
            last_job_switch_matchday: 0,
        }
    }

    fn build_league_schedules(
        competitions: &[Competition],
        clubs: &BTreeMap<String, Club>,
        start_date: &str,
    ) -> Vec<Fixture> {
        let mut all_fixtures = Vec::new();
        let multi_tier = competitions.len() > 1;
        for comp in competitions {
            let mut league_club_ids: Vec<String> = clubs
                .values()
                .filter(|c| c.league_id == comp.id)
                .map(|c| c.id.clone())
                .collect();
            // Fallback for single-league legacy packs where club.league_id might differ
            if league_club_ids.is_empty() && !multi_tier {
                league_club_ids = clubs.keys().cloned().collect();
            }
            league_club_ids.sort();
            let prefix = format!("t{}_s{}", comp.tier, comp.current_season);
            let mut tier_fx = generate_double_round_robin_with_prefix(
                &comp.id,
                &prefix,
                &league_club_ids,
                start_date,
            );
            all_fixtures.append(&mut tier_fx);
        }
        all_fixtures
    }

    /// Builds the opening cup round across ALL clubs in the world.
    /// When the club count is not a power of two (e.g., 20 clubs in a custom pack),
    /// the lowest-reputation `2 * (N - P)` clubs play a Preliminary Round and the
    /// remaining highest-reputation clubs receive a bye into the next power-of-two round (S3).
    fn build_opening_cup_round(
        season: u32,
        start_date: &str,
        clubs: &BTreeMap<String, Club>,
        seed: u64,
    ) -> (Vec<Fixture>, Vec<String>) {
        let n = clubs.len();
        if n < 2 {
            return (Vec::new(), Vec::new());
        }
        let mut prev_pow2 = 2usize;
        while prev_pow2 * 2 <= n {
            prev_pow2 *= 2;
        }
        let mut cup_rng = DeterministicRng::from_seed(
            seed ^ ((season as u64).wrapping_mul(0x517C_C1B7_2722_0A95)) ^ 0xFAC0_0001,
        );

        if n == prev_pow2 {
            let mut all_club_ids: Vec<String> = clubs.keys().cloned().collect();
            all_club_ids.sort();
            let (label, md_slot, date_str) = cup_round_schedule(start_date, n);
            let ties = generate_cup_round(
                CUP_COMPETITION_ID,
                season,
                1,
                label,
                md_slot,
                &date_str,
                &all_club_ids,
                &mut cup_rng,
            );
            return (ties, Vec::new());
        }

        // Non-power-of-two: lowest-reputation 2*(N - prev_pow2) clubs play Preliminary Round;
        // top clubs get a bye into the power-of-two round so every club participates.
        let mut by_rep: Vec<&Club> = clubs.values().collect();
        by_rep.sort_by(|a, b| a.reputation.cmp(&b.reputation).then_with(|| a.id.cmp(&b.id)));
        let prelim_clubs_count = 2 * (n - prev_pow2);
        let prelim_clubs: Vec<String> = by_rep[..prelim_clubs_count]
            .iter()
            .map(|c| c.id.clone())
            .collect();
        let bye_clubs: Vec<String> = by_rep[prelim_clubs_count..]
            .iter()
            .map(|c| c.id.clone())
            .collect();

        let start_d = NaiveDate::parse_from_str(start_date, "%Y-%m-%d")
            .unwrap_or_else(|_| NaiveDate::from_ymd_opt(2026, 8, 8).unwrap());
        let prelim_date = (start_d + Duration::days(3)).format("%Y-%m-%d").to_string();
        let ties = generate_cup_round(
            CUP_COMPETITION_ID,
            season,
            1,
            "Preliminary Round",
            1,
            &prelim_date,
            &prelim_clubs,
            &mut cup_rng,
        );
        (ties, bye_clubs)
    }

    pub fn all_competitions(&self) -> Vec<Competition> {
        if self.competitions.is_empty() {
            vec![self.competition.clone()]
        } else {
            self.competitions.clone()
        }
    }

    pub fn user_competition(&self) -> Competition {
        let user_league = self
            .clubs
            .get(&self.user_club_id)
            .map(|c| c.league_id.as_str());
        if let Some(lid) = user_league {
            if let Some(comp) = self.competitions.iter().find(|c| c.id == lid) {
                return comp.clone();
            }
        }
        self.competition.clone()
    }

    pub fn competition_name(&self, competition_id: &str) -> String {
        if competition_id == CUP_COMPETITION_ID {
            return self.cup_name.clone();
        }
        if let Some(comp) = self.competitions.iter().find(|c| c.id == competition_id) {
            return comp.name.clone();
        }
        self.competition.name.clone()
    }

    /// S12: Always returns the football season year (rather than calendar year flipping on Jan 1)
    /// so player ages, contract valuations, and contract expiry lengths stay consistent across
    /// the January transfer window.
    pub fn current_year(&self) -> u32 {
        self.competition.current_season
    }

    fn effective_season_start(&self) -> String {
        if !self.season_start_date.is_empty() {
            self.season_start_date.clone()
        } else {
            format!("{}-08-08", self.competition.current_season)
        }
    }

    pub fn club_squad(&self, club_id: &str) -> Vec<Player> {
        let mut squad: Vec<Player> = self
            .players
            .values()
            .filter(|p| p.club_id.as_deref() == Some(club_id))
            .cloned()
            .collect();
        squad.sort_by(|a, b| {
            a.position
                .cmp(&b.position)
                .then_with(|| a.shirt_number.cmp(&b.shirt_number))
        });
        squad
    }

    pub fn club_weekly_wage_bill(&self, club_id: &str) -> i64 {
        self.players
            .values()
            .filter(|p| p.club_id.as_deref() == Some(club_id))
            .map(|p| p.contract.weekly_wage)
            .sum()
    }

    pub fn league_table_for(&self, competition_id: &str) -> Vec<LeagueTableRow> {
        let comp = self
            .competitions
            .iter()
            .find(|c| c.id == competition_id)
            .cloned()
            .unwrap_or_else(|| self.competition.clone());
        compute_league_table(&comp, &self.clubs, &self.fixtures)
    }

    pub fn league_table(&self) -> Vec<LeagueTableRow> {
        let comp = self.user_competition();
        compute_league_table(&comp, &self.clubs, &self.fixtures)
    }

    pub fn find_fixture(&self, fixture_id: &str) -> Option<&Fixture> {
        self.fixtures
            .iter()
            .find(|f| f.id == fixture_id)
            .or_else(|| self.cup_fixtures.iter().find(|f| f.id == fixture_id))
    }

    fn find_fixture_mut(&mut self, fixture_id: &str) -> Option<&mut Fixture> {
        if let Some(fx) = self.fixtures.iter_mut().find(|f| f.id == fixture_id) {
            return Some(fx);
        }
        self.cup_fixtures.iter_mut().find(|f| f.id == fixture_id)
    }

    /// Returns the user's next chronological scheduled fixture across both league and domestic cup.
    pub fn next_user_fixture(&self) -> Option<&Fixture> {
        self.fixtures
            .iter()
            .chain(self.cup_fixtures.iter())
            .filter(|f| {
                f.status == FixtureStatus::Scheduled
                    && (f.home_club_id == self.user_club_id || f.away_club_id == self.user_club_id)
            })
            .min_by(|a, b| {
                a.date
                    .cmp(&b.date)
                    .then_with(|| a.is_knockout.cmp(&b.is_knockout))
                    .then_with(|| a.id.cmp(&b.id))
            })
    }

    /// Creates a live `MatchEngine` for any league or domestic cup fixture.
    pub fn build_live_match_for_fixture(&self, fixture_id: &str) -> Result<MatchEngine, String> {
        let fx = self
            .find_fixture(fixture_id)
            .ok_or_else(|| format!("Fixture '{}' not found.", fixture_id))?;

        let home_club = self
            .clubs
            .get(&fx.home_club_id)
            .ok_or("Home club not found")?;
        let away_club = self
            .clubs
            .get(&fx.away_club_id)
            .ok_or("Away club not found")?;

        let home_squad = self.club_squad(&home_club.id);
        let away_squad = self.club_squad(&away_club.id);

        // User club uses configured tactics; AI opponent adapts dynamically to venue & opponent
        let home_tactics = if home_club.id == self.user_club_id {
            self.club_tactics
                .get(&home_club.id)
                .cloned()
                .unwrap_or_else(|| {
                    build_ai_tactics(home_club, &home_squad, away_club.reputation, true)
                })
        } else {
            build_ai_tactics(home_club, &home_squad, away_club.reputation, true)
        };

        let away_tactics = if away_club.id == self.user_club_id {
            self.club_tactics
                .get(&away_club.id)
                .cloned()
                .unwrap_or_else(|| {
                    build_ai_tactics(away_club, &away_squad, home_club.reputation, false)
                })
        } else {
            build_ai_tactics(away_club, &away_squad, home_club.reputation, false)
        };

        let match_seed = self.fixture_seed(&fx.id, fx.matchday);
        let mut engine = MatchEngine::new(
            TeamMatchSetup {
                club_id: home_club.id.clone(),
                club_name: home_club.name.clone(),
                short_name: home_club.short_name.clone(),
                primary_color: home_club.primary_color.clone(),
                secondary_color: home_club.secondary_color.clone(),
                tactics: home_tactics,
                squad: home_squad,
            },
            TeamMatchSetup {
                club_id: away_club.id.clone(),
                club_name: away_club.name.clone(),
                short_name: away_club.short_name.clone(),
                primary_color: away_club.primary_color.clone(),
                secondary_color: away_club.secondary_color.clone(),
                tactics: away_tactics,
                squad: away_squad,
            },
            match_seed,
        );
        engine.set_knockout(fx.is_knockout);
        // Domestic Cup Finals are played on neutral ground with zero home-crowd bias
        if fx.is_knockout && fx.round_label.as_deref() == Some("Final") {
            engine.set_neutral_venue(true);
        }
        Ok(engine)
    }

    pub fn fixture_seed(&self, fixture_id: &str, matchday: u32) -> u64 {
        let mut hash: u64 = self.seed ^ ((matchday as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        for b in fixture_id.bytes() {
            hash = hash.wrapping_mul(31).wrapping_add(b as u64);
        }
        hash
    }

    /// Simulates a batch of AI fixtures in parallel using scoped worker threads, then returns
    /// results in the exact original fixture order to preserve 100% determinism.
    fn simulate_fixtures_parallel(&self, fixture_ids: &[String]) -> Vec<(String, MatchResult)> {
        if fixture_ids.is_empty() {
            return Vec::new();
        }
        type MatchSimJob = (usize, String, MatchEngine, Option<Club>, Option<Club>);
        let mut jobs: Vec<MatchSimJob> = Vec::with_capacity(fixture_ids.len());
        for (idx, fid) in fixture_ids.iter().enumerate() {
            if let Ok(engine) = self.build_live_match_for_fixture(fid) {
                let hc = self.clubs.get(&engine.home_club_id).cloned();
                let ac = self.clubs.get(&engine.away_club_id).cloned();
                jobs.push((idx, fid.clone(), engine, hc, ac));
            }
        }
        if jobs.is_empty() {
            return Vec::new();
        }

        let max_workers = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
            .clamp(1, 8)
            .min(jobs.len());

        let mut buckets: Vec<Vec<MatchSimJob>> = (0..max_workers).map(|_| Vec::new()).collect();
        for (i, job) in jobs.into_iter().enumerate() {
            buckets[i % max_workers].push(job);
        }

        let mut all_results: Vec<(usize, String, MatchResult)> =
            Vec::with_capacity(fixture_ids.len());
        std::thread::scope(|s| {
            let mut handles = Vec::with_capacity(buckets.len());
            for bucket in buckets {
                handles.push(s.spawn(move || {
                    let mut out = Vec::with_capacity(bucket.len());
                    for (idx, fid, mut engine, home_club, away_club) in bucket {
                        while !engine.is_finished() {
                            engine.step_ticks(300);
                            if let Some(hc) = &home_club {
                                run_ai_in_match_management(&mut engine, TeamSide::Home, hc);
                            }
                            if let Some(ac) = &away_club {
                                run_ai_in_match_management(&mut engine, TeamSide::Away, ac);
                            }
                        }
                        let res = engine.build_result();
                        out.push((idx, fid, res));
                    }
                    out
                }));
            }
            for h in handles {
                if let Ok(mut part) = h.join() {
                    all_results.append(&mut part);
                }
            }
        });

        all_results.sort_by_key(|(idx, _, _)| *idx);
        all_results
            .into_iter()
            .map(|(_, fid, res)| (fid, res))
            .collect()
    }

    /// Commits a completed match result into `WorldState`, updates player season stats,
    /// stamina, league table, finances, and simulates all remaining AI fixtures on or before
    /// the same date across both tiers and the Valoria FA Cup in parallel.
    pub fn commit_match_and_simulate_matchday(
        &mut self,
        fixture_id: &str,
        result: MatchResult,
    ) -> Result<(), String> {
        let (matchday, fx_date, is_cup) = {
            let fx = self
                .find_fixture(fixture_id)
                .ok_or("Fixture not found")?;
            if fx.status == FixtureStatus::Completed {
                return Err(format!("Fixture '{}' has already been completed.", fixture_id));
            }
            (fx.matchday, fx.date.clone(), fx.is_knockout)
        };

        self.apply_match_result(fixture_id, &result);

        // Simulate all other scheduled fixtures (Tier 1, Tier 2, and FA Cup) on or before fx_date in parallel!
        let other_fixtures: Vec<String> = self
            .fixtures
            .iter()
            .chain(self.cup_fixtures.iter())
            .filter(|f| {
                f.status == FixtureStatus::Scheduled
                    && f.id != fixture_id
                    && f.date <= fx_date
            })
            .map(|f| f.id.clone())
            .collect();

        let sim_results = self.simulate_fixtures_parallel(&other_fixtures);
        for (other_id, res) in sim_results {
            self.apply_match_result(&other_id, &res);
        }

        // Advance Valoria FA Cup bracket if the current round just finished
        self.progress_cup_if_round_complete();

        // Advance calendar and run recovery/finances/development
        self.advance_post_matchday(&fx_date, matchday, is_cup);

        // If the user has finished all their matches for the season (e.g. knocked out of the Cup
        // before the Cup Final), auto-simulate any remaining AI-only cup/league fixtures so the
        // season cleanly reaches `season_complete = true`.
        if self.next_user_fixture().is_none() {
            self.finish_remaining_ai_season_fixtures();
        }
        self.refresh_season_complete_flag();

        Ok(())
    }

    fn finish_remaining_ai_season_fixtures(&mut self) {
        // S3: Generous safety bound (512 date batches) supports custom packs with large leagues/cups.
        for _guard in 0..512 {
            let earliest_date = self
                .fixtures
                .iter()
                .chain(self.cup_fixtures.iter())
                .filter(|f| f.status == FixtureStatus::Scheduled)
                .map(|f| f.date.clone())
                .min();
            let Some(date) = earliest_date else {
                break;
            };
            let batch_info: Vec<(String, u32, bool)> = self
                .fixtures
                .iter()
                .chain(self.cup_fixtures.iter())
                .filter(|f| f.status == FixtureStatus::Scheduled && f.date == date)
                .map(|f| (f.id.clone(), f.matchday, f.is_knockout))
                .collect();
            if batch_info.is_empty() {
                break;
            }
            let batch: Vec<String> = batch_info.iter().map(|(id, _, _)| id.clone()).collect();
            let is_cup_only = batch_info.iter().all(|(_, _, ko)| *ko);
            let batch_md = batch_info
                .iter()
                .filter(|(_, _, ko)| !*ko)
                .map(|(_, md, _)| *md)
                .next()
                .unwrap_or(self.current_matchday);

            let results = self.simulate_fixtures_parallel(&batch);
            for (fid, res) in results {
                self.apply_match_result(&fid, &res);
            }
            self.progress_cup_if_round_complete();
            self.advance_post_matchday(&date, batch_md, is_cup_only);
        }
    }

    fn refresh_season_complete_flag(&mut self) {
        let all_league_done = self
            .fixtures
            .iter()
            .all(|f| f.status == FixtureStatus::Completed);
        let all_cup_done = self
            .cup_fixtures
            .iter()
            .all(|f| f.status == FixtureStatus::Completed);
        let was_complete = self.season_complete;
        self.season_complete = all_league_done && all_cup_done;

        if self.season_complete && !was_complete {
            let t1_champ = self
                .competitions
                .first()
                .and_then(|c| self.league_table_for(&c.id).first().cloned())
                .map(|r| r.club_name)
                .unwrap_or_else(|| "TBD".to_string());
            let cup_champ = self
                .cup_winner_name()
                .unwrap_or_else(|| "TBD".to_string());
            self.news.insert(
                0,
                NewsItem {
                    date: self.current_date.clone(),
                    headline: format!("Season {} Complete!", self.competition.current_season),
                    body: format!(
                        "{} lifted the {} title and {} won the {}. Open the Dashboard to review the season and advance to {}.",
                        t1_champ,
                        self.competition.name,
                        cup_champ,
                        self.cup_name,
                        self.competition.current_season + 1
                    ),
                },
            );
        }
    }

    fn fixture_winner_club_id(fx: &Fixture) -> Option<String> {
        if fx.status != FixtureStatus::Completed {
            return None;
        }
        let hg = fx.home_goals?;
        let ag = fx.away_goals?;
        if hg > ag {
            Some(fx.home_club_id.clone())
        } else if ag > hg {
            Some(fx.away_club_id.clone())
        } else {
            let ph = fx.penalties_home.unwrap_or(0);
            let pa = fx.penalties_away.unwrap_or(0);
            if ph >= pa {
                Some(fx.home_club_id.clone())
            } else {
                Some(fx.away_club_id.clone())
            }
        }
    }

    pub fn cup_winner_club_id(&self) -> Option<String> {
        let final_fx = self
            .cup_fixtures
            .iter()
            .rev()
            .find(|f| f.round_label.as_deref() == Some("Final") && f.status == FixtureStatus::Completed)?;
        Self::fixture_winner_club_id(final_fx)
    }

    pub fn cup_winner_name(&self) -> Option<String> {
        let wid = self.cup_winner_club_id()?;
        self.clubs.get(&wid).map(|c| c.name.clone())
    }

    /// Checks whether all ties in the current Valoria FA Cup round are complete, and either draws
    /// the next knockout round or awards Cup Final prize money.
    fn progress_cup_if_round_complete(&mut self) {
        if self.cup_fixtures.is_empty() {
            return;
        }
        if self
            .cup_fixtures
            .iter()
            .any(|f| f.status != FixtureStatus::Completed)
        {
            return;
        }

        // Identify the most recently completed round by its date
        let Some(latest_date) = self.cup_fixtures.iter().map(|f| f.date.clone()).max() else {
            return;
        };
        let latest_ties: Vec<Fixture> = self
            .cup_fixtures
            .iter()
            .filter(|f| f.date == latest_date)
            .cloned()
            .collect();

        if latest_ties.len() == 1 && self.cup_bye_clubs.is_empty() {
            // The Final has concluded — award Cup prize money once per season!
            let season = self.competition.current_season;
            if self.cup_prizes_awarded_season != season {
                self.cup_prizes_awarded_season = season;
                let final_fx = &latest_ties[0];
                if let Some(winner_id) = Self::fixture_winner_club_id(final_fx) {
                    let runner_up_id = if winner_id == final_fx.home_club_id {
                        final_fx.away_club_id.clone()
                    } else {
                        final_fx.home_club_id.clone()
                    };
                    if let Some(w) = self.clubs.get_mut(&winner_id) {
                        w.finances.balance += 4_000_000;
                        w.finances.transfer_budget += 2_000_000;
                    }
                    if winner_id == self.user_club_id {
                        self.record_user_finance_on(
                            &latest_date,
                            FinanceCategory::PrizeMoney,
                            4_000_000,
                            format!("{} Winner Prize Money", self.cup_name),
                        );
                    }
                    if let Some(ru) = self.clubs.get_mut(&runner_up_id) {
                        ru.finances.balance += 1_800_000;
                    }
                    if runner_up_id == self.user_club_id {
                        self.record_user_finance_on(
                            &latest_date,
                            FinanceCategory::PrizeMoney,
                            1_800_000,
                            format!("{} Runner-Up Prize Money", self.cup_name),
                        );
                    }
                    let w_name = self
                        .clubs
                        .get(&winner_id)
                        .map(|c| c.name.clone())
                        .unwrap_or_else(|| winner_id.clone());
                    if winner_id == self.user_club_id {
                        self.manager_profile.trophies.push(TrophyRecord {
                            season,
                            competition_name: self.cup_name.clone(),
                            club_name: w_name.clone(),
                        });
                        self.manager_profile.reputation =
                            (self.manager_profile.reputation + 450).min(10_000);
                    }
                    let ru_name = self
                        .clubs
                        .get(&runner_up_id)
                        .map(|c| c.name.clone())
                        .unwrap_or(runner_up_id);
                    self.news.insert(
                        0,
                        NewsItem {
                            date: latest_date,
                            headline: format!("{} Win the {}!", w_name, self.cup_name),
                            body: format!(
                                "{} defeated {} in the {} Final to claim the trophy and $4.00M in prize money.",
                                w_name, ru_name, self.cup_name
                            ),
                        },
                    );
                }
            }
            return;
        }

        // Extract advancing winners from the completed round plus any first-round bye clubs (S3)
        let mut winners: Vec<String> = Vec::with_capacity(latest_ties.len() + self.cup_bye_clubs.len());
        for tie in &latest_ties {
            if let Some(wid) = Self::fixture_winner_club_id(tie) {
                winners.push(wid);
            }
        }
        if !self.cup_bye_clubs.is_empty() {
            winners.extend(std::mem::take(&mut self.cup_bye_clubs));
        }
        if winners.len() < 2 {
            return;
        }

        let distinct_rounds = {
            let mut dates: Vec<&str> = self.cup_fixtures.iter().map(|f| f.date.as_str()).collect();
            dates.sort_unstable();
            dates.dedup();
            dates.len() as u32
        };
        let next_round_num = distinct_rounds + 1;
        let season = self.competition.current_season;
        let start_date = self.effective_season_start();
        let (label, md_slot, date_str) = cup_round_schedule(&start_date, winners.len());
        let mut cup_rng = DeterministicRng::from_seed(
            self.seed
                ^ ((season as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
                ^ ((next_round_num as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9)),
        );
        let new_ties = generate_cup_round(
            CUP_COMPETITION_ID,
            season,
            next_round_num,
            label,
            md_slot,
            &date_str,
            &winners,
            &mut cup_rng,
        );

        let user_tie_note = new_ties
            .iter()
            .find(|t| t.home_club_id == self.user_club_id || t.away_club_id == self.user_club_id)
            .map(|t| {
                let opp_id = if t.home_club_id == self.user_club_id {
                    &t.away_club_id
                } else {
                    &t.home_club_id
                };
                let venue = if t.home_club_id == self.user_club_id {
                    "at home against"
                } else {
                    "away at"
                };
                let opp_name = self
                    .clubs
                    .get(opp_id)
                    .map(|c| c.name.as_str())
                    .unwrap_or("opponent");
                format!(" Your club has been drawn {} {} on {}.", venue, opp_name, t.date)
            })
            .unwrap_or_default();

        self.cup_fixtures.extend(new_ties);
        self.news.insert(
            0,
            NewsItem {
                date: latest_date,
                headline: format!("{} {} Draw Made", self.cup_name, label),
                body: format!(
                    "The {} draw for the {} is complete ({} clubs remaining).{}",
                    label,
                    self.cup_name,
                    winners.len(),
                    user_tie_note
                ),
            },
        );
    }

    fn apply_match_result(&mut self, fixture_id: &str, result: &MatchResult) {
        let mut matchday = 0;
        let mut date = self.current_date.clone();
        let mut round_label: Option<String> = None;
        let mut is_knockout = false;
        let mut competition_id = String::new();

        let home_comp_tier = self
            .clubs
            .get(&result.home_club_id)
            .and_then(|hc| {
                self.competitions
                    .iter()
                    .find(|c| c.id == hc.league_id)
                    .map(|c| c.tier)
            })
            .unwrap_or(1);
        let home_league_pos_factor: f32 = if !is_knockout {
            let table = self.league_table_for(
                self.clubs
                    .get(&result.home_club_id)
                    .map(|c| c.league_id.as_str())
                    .unwrap_or(&self.competition.id),
            );
            let total = table.len().max(1) as f32;
            table
                .iter()
                .find(|r| r.club_id == result.home_club_id)
                .map(|r| 1.0 - ((r.position.saturating_sub(1)) as f32 / total))
                .unwrap_or(0.5)
        } else {
            0.75
        };

        let home_att = self.find_fixture(fixture_id).and_then(|fx| {
            self.clubs.get(&fx.home_club_id).map(|hc| {
                // S7: Attendance responds to club reputation AND live league standing
                let fill = (0.64
                    + (hc.reputation as f32 / 10_000.0) * 0.22
                    + home_league_pos_factor * 0.12)
                    .clamp(0.58, 0.99);
                (hc.stadium_capacity as f32 * fill) as u32
            })
        });

        if let Some(fx) = self.find_fixture_mut(fixture_id) {
            fx.status = FixtureStatus::Completed;
            fx.home_goals = Some(result.home_score);
            fx.away_goals = Some(result.away_score);
            fx.home_xg = Some(result.stats.home.xg);
            fx.away_xg = Some(result.stats.away.xg);
            fx.went_to_extra_time = result.went_to_extra_time;
            fx.penalties_home = result.penalties_home;
            fx.penalties_away = result.penalties_away;
            fx.attendance = home_att;
            matchday = fx.matchday;
            date = fx.date.clone();
            round_label = fx.round_label.clone();
            is_knockout = fx.is_knockout;
            competition_id = fx.competition_id.clone();
        }

        // S7: Gate receipts tied to actual attendance & division ticket pricing
        let mut user_gate_receipt: Option<i64> = None;
        if let Some(hc) = self.clubs.get_mut(&result.home_club_id) {
            let att = home_att.unwrap_or((hc.stadium_capacity as f32 * 0.80) as u32) as i64;
            let ticket_price: i64 = if home_comp_tier == 1 { 28 } else { 16 };
            let ticket_income = att * ticket_price;
            hc.finances.balance += ticket_income;
            if hc.id == self.user_club_id {
                user_gate_receipt = Some(ticket_income);
            }
        }
        if let Some(amt) = user_gate_receipt {
            let away_name = self
                .clubs
                .get(&result.away_club_id)
                .map(|c| c.name.clone())
                .unwrap_or_else(|| "Opponent".to_string());
            // Record gate receipts on the exact fixture date (never misattributing mid-week Cup gates to the next league date)
            self.record_user_finance_on(
                &date,
                FinanceCategory::GateReceipts,
                amt,
                format!("Home gate receipts vs {}", away_name),
            );
        }

        // S8: Count down existing suspensions for players at the two clubs that just played
        for player in self.players.values_mut() {
            if player.suspended_matches > 0
                && (player.club_id.as_deref() == Some(result.home_club_id.as_str())
                    || player.club_id.as_deref() == Some(result.away_club_id.as_str()))
            {
                player.suspended_matches = player.suspended_matches.saturating_sub(1);
            }
        }

        // S8: Collect red-card bans and in-match injuries directly from simulated match events
        let mut new_bans: BTreeMap<String, (u8, &'static str)> = BTreeMap::new();
        let mut match_injuries: Vec<(String, bool)> = Vec::new();
        for ev in &result.events {
            match &ev.kind {
                MatchEventKind::RedCard { second_yellow } => {
                    if let Some(pid) = &ev.player_id {
                        let (games, reason) = if *second_yellow {
                            (1_u8, "two yellow cards")
                        } else {
                            (3_u8, "a straight red card")
                        };
                        let entry = new_bans.entry(pid.clone()).or_insert((0, reason));
                        entry.0 = entry.0.max(games);
                        entry.1 = reason;
                    }
                }
                MatchEventKind::Injury { minor } => {
                    if let Some(pid) = &ev.player_id {
                        match_injuries.push((pid.clone(), *minor));
                    }
                }
                _ => {}
            }
        }

        // Update individual player season stats and post-match condition/morale
        let mut user_ban_notes: Vec<String> = Vec::new();
        for (pid, pstats) in &result.stats.players {
            if let Some(player) = self.players.get_mut(pid) {
                player.season_stats.appearances += 1;
                // S17: True starts from MatchEngine (never counting 45'+ substitutes as starts)
                if pstats.started {
                    player.season_stats.starts += 1;
                }
                if !is_knockout {
                    player.season_stats.league_appearances += 1;
                    player.season_stats.league_goals += pstats.goals;
                    player.season_stats.league_assists += pstats.assists;
                }
                player.season_stats.minutes_played += pstats.minutes_played;
                player.season_stats.goals += pstats.goals;
                player.season_stats.assists += pstats.assists;
                player.season_stats.xg += pstats.xg;
                player.season_stats.xa += pstats.xa;
                player.season_stats.shots += pstats.shots;
                player.season_stats.shots_on_target += pstats.shots_on_target;
                player.season_stats.passes_attempted += pstats.passes_attempted;
                player.season_stats.passes_completed += pstats.passes_completed;
                player.season_stats.key_passes += pstats.key_passes;
                player.season_stats.progressive_passes += pstats.progressive_passes;
                player.season_stats.tackles_won += pstats.tackles_won;
                player.season_stats.interceptions += pstats.interceptions;
                player.season_stats.saves += pstats.saves;
                if pstats.yellow_card {
                    player.season_stats.yellow_cards += 1;
                    // S8: 1-match ban on every 5th yellow card accumulated in the season
                    if !pstats.red_card && player.season_stats.yellow_cards.is_multiple_of(5) {
                        player.suspended_matches = player.suspended_matches.saturating_add(1);
                        if player.club_id.as_deref() == Some(self.user_club_id.as_str()) {
                            user_ban_notes.push(format!(
                                "{} (1 match — {} yellow cards)",
                                player.name, player.season_stats.yellow_cards
                            ));
                        }
                    }
                }
                if pstats.red_card {
                    player.season_stats.red_cards += 1;
                }
                if let Some(&(ban_games, reason)) = new_bans.get(pid) {
                    player.suspended_matches = player.suspended_matches.saturating_add(ban_games);
                    if player.club_id.as_deref() == Some(self.user_club_id.as_str()) {
                        user_ban_notes.push(format!(
                            "{} ({} match{} — {})",
                            player.name,
                            ban_games,
                            if ban_games == 1 { "" } else { "es" },
                            reason
                        ));
                    }
                }
                player.season_stats.rating_sum += pstats.rating;
                player.season_stats.rating_count += 1;

                if let Some(&end_stam) = result.final_stamina.get(pid) {
                    player.condition = end_stam.clamp(0.35, 0.98);
                }
                player.sharpness = (player.sharpness + 0.04).min(1.0);
                let morale_delta = (pstats.rating - 6.4) * 0.03;
                player.morale = (player.morale + morale_delta).clamp(0.20, 1.0);
            }
        }

        // S8: Apply in-match injuries to WorldState players
        let mut user_match_injury_notes: Vec<String> = Vec::new();
        if !match_injuries.is_empty() {
            let mut inj_rng = DeterministicRng::from_seed(result.seed ^ 0x1A10_BEEF_u64);
            let minor_types = ["Bruised Shin", "Tight Calf", "Thigh Contusion", "Ankle Knock"];
            let major_types = [
                "Hamstring Strain",
                "Twisted Ankle",
                "Groin Tear",
                "Knee Ligament Sprain",
            ];
            for (pid, minor) in match_injuries {
                if let Some(player) = self.players.get_mut(&pid) {
                    let (label, days) = if minor {
                        let idx = inj_rng.range_usize(0, minor_types.len());
                        (minor_types[idx], inj_rng.range_usize(7, 19) as u32)
                    } else {
                        let idx = inj_rng.range_usize(0, major_types.len());
                        (major_types[idx], inj_rng.range_usize(21, 52) as u32)
                    };
                    if days > player.injury_days_remaining {
                        player.injury_days_remaining = days;
                        player.active_injury = Some(label.to_string());
                        player.condition = (player.condition * 0.65).clamp(0.25, 0.70);
                        player.injury_history.push(InjuryRecord {
                            date: date.clone(),
                            injury_type: label.to_string(),
                            days_out: days,
                        });
                        if player.club_id.as_deref() == Some(self.user_club_id.as_str()) {
                            user_match_injury_notes.push(format!(
                                "{} ({}, ~{} days)",
                                player.name, label, days
                            ));
                        }
                    }
                }
            }
        }

        if !user_ban_notes.is_empty() {
            self.news.insert(
                0,
                NewsItem {
                    date: date.clone(),
                    headline: "Disciplinary Suspension Issued".to_string(),
                    body: format!(
                        "Suspension{} confirmed following the match: {}.",
                        if user_ban_notes.len() > 1 { "s" } else { "" },
                        user_ban_notes.join(", ")
                    ),
                },
            );
        }
        if !user_match_injury_notes.is_empty() {
            self.news.insert(
                0,
                NewsItem {
                    date: date.clone(),
                    headline: "Matchday Injury Report".to_string(),
                    body: format!(
                        "Medical staff assessed match injuries: {}.",
                        user_match_injury_notes.join(", ")
                    ),
                },
            );
        }

        // Add news item if user club played
        if result.home_club_id == self.user_club_id || result.away_club_id == self.user_club_id {
            let h_name = self
                .clubs
                .get(&result.home_club_id)
                .map(|c| c.name.as_str())
                .unwrap_or("Home");
            let a_name = self
                .clubs
                .get(&result.away_club_id)
                .map(|c| c.name.as_str())
                .unwrap_or("Away");
            let tag = if is_knockout {
                format!(
                    "{} ({})",
                    self.cup_name,
                    round_label.as_deref().unwrap_or("Knockout")
                )
            } else {
                format!("Matchday {}", matchday)
            };
            let suffix = match (result.penalties_home, result.penalties_away) {
                (Some(ph), Some(pa)) => format!(" (PENS {}-{})", ph, pa),
                _ if result.went_to_extra_time => " (AET)".to_string(),
                _ => String::new(),
            };
            self.news.insert(
                0,
                NewsItem {
                    date: date.clone(),
                    headline: format!(
                        "{}: {} {} - {} {}{}",
                        tag, h_name, result.home_score, result.away_score, a_name, suffix
                    ),
                    body: format!(
                        "xG: {:.2} - {:.2} | Possession: {:.0}% - {:.0}% | Shots: {} - {}",
                        result.stats.home.xg,
                        result.stats.away.xg,
                        result.stats.home.possession_pct,
                        result.stats.away.possession_pct,
                        result.stats.home.shots,
                        result.stats.away.shots
                    ),
                },
            );
            if self.news.len() > 40 {
                self.news.truncate(40);
            }

            // Record user manager career statistics & reputation delta
            let user_is_home = result.home_club_id == self.user_club_id;
            let (u_goals, o_goals, opp_id) = if user_is_home {
                (result.home_score as u32, result.away_score as u32, &result.away_club_id)
            } else {
                (result.away_score as u32, result.home_score as u32, &result.home_club_id)
            };
            let user_rep = self
                .clubs
                .get(&self.user_club_id)
                .map(|c| c.reputation)
                .unwrap_or(6500);
            let opp_rep = self
                .clubs
                .get(opp_id)
                .map(|c| c.reputation)
                .unwrap_or(6500);
            let is_win = u_goals > o_goals
                || (u_goals == o_goals
                    && match (result.penalties_home, result.penalties_away) {
                        (Some(ph), Some(pa)) => {
                            if user_is_home {
                                ph > pa
                            } else {
                                pa > ph
                            }
                        }
                        _ => false,
                    });
            let is_draw = u_goals == o_goals && !is_win && result.penalties_home.is_none();

            self.manager_profile.matches_managed += 1;
            self.manager_profile.goals_for += u_goals;
            self.manager_profile.goals_against += o_goals;
            if is_win {
                self.manager_profile.wins += 1;
                let upset_bonus = if opp_rep > user_rep + 500 { 45 } else { 22 };
                self.manager_profile.reputation =
                    (self.manager_profile.reputation + upset_bonus).min(10_000);
            } else if is_draw {
                self.manager_profile.draws += 1;
                if opp_rep > user_rep + 700 {
                    self.manager_profile.reputation =
                        (self.manager_profile.reputation + 15).min(10_000);
                }
            } else {
                self.manager_profile.losses += 1;
                let loss_pen = if user_rep > opp_rep + 600 { 30 } else { 14 };
                self.manager_profile.reputation =
                    self.manager_profile.reputation.saturating_sub(loss_pen).max(2000);
            }

            if let Some(spell) = self
                .manager_profile
                .club_history
                .iter_mut()
                .rev()
                .find(|s| s.club_id == self.user_club_id && s.end_season.is_none())
            {
                spell.matches += 1;
                if is_win {
                    spell.wins += 1;
                } else if is_draw {
                    spell.draws += 1;
                } else {
                    spell.losses += 1;
                }
            }
        }

        self.completed_matches.insert(
            fixture_id.to_string(),
            CompletedMatchRecord {
                fixture_id: fixture_id.to_string(),
                competition_id,
                is_knockout,
                matchday,
                date,
                home_club_id: result.home_club_id.clone(),
                away_club_id: result.away_club_id.clone(),
                home_goals: result.home_score,
                away_goals: result.away_score,
                went_to_extra_time: result.went_to_extra_time,
                penalties_home: result.penalties_home,
                penalties_away: result.penalties_away,
                stats: result.stats.clone(),
            },
        );
    }

    fn advance_post_matchday(&mut self, match_date: &str, completed_matchday: u32, is_cup: bool) {
        let prev_world = NaiveDate::parse_from_str(&self.current_date, "%Y-%m-%d")
            .unwrap_or_else(|_| NaiveDate::from_ymd_opt(2026, 8, 8).unwrap());
        let cur = NaiveDate::parse_from_str(match_date, "%Y-%m-%d").unwrap_or(prev_world);
        let step_days = if is_cup { 4 } else { 7 };
        // Never rewind world calendar backwards, and never jump past an upcoming mid-week Cup or League fixture!
        let mut candidate_next = cur + Duration::days(step_days);
        if let Some(earliest_upcoming) = self
            .fixtures
            .iter()
            .chain(self.cup_fixtures.iter())
            .filter(|f| f.status == FixtureStatus::Scheduled)
            .filter_map(|f| NaiveDate::parse_from_str(&f.date, "%Y-%m-%d").ok())
            .filter(|d| *d > cur)
            .min()
        {
            if earliest_upcoming < candidate_next {
                candidate_next = earliest_upcoming;
            }
        }
        let next = if candidate_next > prev_world {
            candidate_next
        } else {
            prev_world
        };
        // S9: Base worldwide recovery & injury healing strictly on actual calendar days elapsed
        let days_elapsed = (next - prev_world).num_days().max(0) as u32;
        let month_changed = next.month() != prev_world.month() || next.year() != prev_world.year();
        self.current_date = next.format("%Y-%m-%d").to_string();
        if !is_cup {
            self.current_matchday = completed_matchday + 1;
        }

        // S7: Balanced season finances on league matchdays — full 52-week annual wages,
        // revenue streams, and realistic operating/staff/facility costs spread across the exact
        // number of league rounds so money supply neither hyperinflates nor starves clubs.
        if !is_cup {
            let league_rounds: BTreeMap<String, i64> = self
                .all_competitions()
                .into_iter()
                .map(|c| {
                    let max_md = self
                        .fixtures
                        .iter()
                        .filter(|f| !f.is_knockout && f.competition_id == c.id)
                        .map(|f| f.matchday)
                        .max()
                        .unwrap_or(30)
                        .max(1) as i64;
                    (c.id, max_md)
                })
                .collect();
            let comp_tiers: BTreeMap<String, u8> = self
                .all_competitions()
                .into_iter()
                .map(|c| (c.id, c.tier))
                .collect();

            let club_ids: Vec<String> = self.clubs.keys().cloned().collect();
            let mut user_weekly: Option<(i64, i64, i64, i64, i64)> = None;
            for cid in &club_ids {
                let wage_bill = self.club_weekly_wage_bill(cid);
                if let Some(club) = self.clubs.get_mut(cid) {
                    let rounds = *league_rounds.get(&club.league_id).unwrap_or(&30);
                    let tier = *comp_tiers.get(&club.league_id).unwrap_or(&1);

                    let md_bcast = club.finances.broadcast_revenue / rounds;
                    let md_comm = club.finances.commercial_revenue / rounds;
                    let md_st = club.finances.season_ticket_revenue / rounds;
                    // Exact 52-week annual player wages spread across all league rounds
                    let md_wages = (wage_bill * 52) / rounds;

                    // Realistic annual operating costs: coaching staff, facilities, stadium ops & admin
                    let staff_sum = club.staff.head_coach_rating as i64
                        + club.staff.attacking_coach as i64
                        + club.staff.defensive_coach as i64
                        + club.staff.fitness_coach as i64
                        + club.staff.goalkeeping_coach as i64
                        + club.staff.chief_scout as i64
                        + club.staff.head_of_youth as i64;
                    let annual_staff = staff_sum * if tier == 1 { 32_000 } else { 15_000 };
                    let annual_facilities = (club.training_facilities as i64 + club.youth_facilities as i64)
                        * if tier == 1 { 340_000 } else { 130_000 };
                    let annual_stadium_ops = club.stadium_capacity as i64 * if tier == 1 { 200 } else { 100 };
                    let annual_rev_base = club.finances.broadcast_revenue
                        + club.finances.commercial_revenue
                        + club.finances.season_ticket_revenue;
                    let annual_admin = annual_rev_base * 13 / 100;
                    let md_ops = (annual_staff + annual_facilities + annual_stadium_ops + annual_admin) / rounds;

                    club.finances.balance += (md_bcast + md_comm + md_st) - md_wages - md_ops;
                    if cid == &self.user_club_id {
                        user_weekly = Some((md_bcast, md_comm, md_st, md_wages, md_ops));
                    }
                }
            }
            if let Some((bcast, comm, st, wages, ops)) = user_weekly {
                self.record_user_finance(
                    FinanceCategory::Broadcast,
                    bcast,
                    "Matchday broadcast distribution".to_string(),
                );
                self.record_user_finance(
                    FinanceCategory::Commercial,
                    comm,
                    "Commercial & sponsorship income".to_string(),
                );
                if st > 0 {
                    self.record_user_finance(
                        FinanceCategory::GateReceipts,
                        st,
                        "Amortized season-ticket revenue".to_string(),
                    );
                }
                self.record_user_finance(
                    FinanceCategory::Wages,
                    -wages,
                    "First-team squad wages (annualized cycle)".to_string(),
                );
                self.record_user_finance(
                    FinanceCategory::Facilities,
                    -ops,
                    "Staff salaries, facilities & matchday operations".to_string(),
                );
            }
        }

        // S9 & S11: Between-match injury risk, calendar-date recovery, sharpness & development
        // Mix current_season into seed so draws never repeat across seasons!
        let year = self.current_year();
        let mut dev_rng = DeterministicRng::from_seed(
            self.seed
                ^ ((self.competition.current_season as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
                ^ ((completed_matchday as u64 + if is_cup { 997 } else { 0 }) * 7919),
        );
        let clubs_snapshot = self.clubs.clone();
        let user_schedule = self.training_schedule.clone();
        let ai_schedule = TrainingSchedule::default();
        let cur_date_str = self.current_date.clone();
        let mut new_user_injuries: Vec<(String, String, u32)> = Vec::new();
        let mut new_training_gains: Vec<TrainingGainLog> = Vec::new();
        let day_fraction = (days_elapsed as f32 / 7.0).clamp(0.0, 2.0);

        let played_today: BTreeSet<String> = self
            .completed_matches
            .values()
            .filter(|m| m.date == match_date)
            .flat_map(|m| m.stats.players.keys().cloned())
            .collect();

        for player in self.players.values_mut() {
            let is_user_player = player.club_id.as_deref() == Some(self.user_club_id.as_str());
            let is_rested = is_user_player && self.rested_players.contains(&player.id);
            let sched = if is_user_player { &user_schedule } else { &ai_schedule };

            if player.injury_days_remaining > 0 {
                player.injury_days_remaining =
                    player.injury_days_remaining.saturating_sub(days_elapsed);
                if player.injury_days_remaining == 0 {
                    player.active_injury = None;
                }
            } else if !is_cup && days_elapsed >= 3 {
                // Roll realistic training/workload injury risk using pre-recovery fatigue symmetrically
                if let Some(club_ref) = player
                    .club_id
                    .as_deref()
                    .and_then(|id| clubs_snapshot.get(id))
                {
                    let med = assess_player_medical(player, club_ref, sched, is_rested, year);
                    if let Some(rec) = roll_weekly_injury(player, med.injury_risk_pct, &cur_date_str, &mut dev_rng) {
                        if is_user_player {
                            new_user_injuries.push((player.name.clone(), rec.injury_type, rec.days_out));
                        }
                    }
                }
            }

            let weekly_rec = if is_rested {
                0.38
            } else {
                sched.intensity.condition_recovery()
                    + if sched.team_focus == TeamTrainingFocus::Recovery { 0.09 } else { 0.0 }
            };
            player.condition = (player.condition + weekly_rec * day_fraction).min(1.0);
            if !is_cup && days_elapsed >= 3 && player.injury_days_remaining == 0 {
                if played_today.contains(&player.id) {
                    if !is_rested {
                        player.sharpness = (player.sharpness + sched.intensity.sharpness_gain()).min(1.0);
                    }
                } else {
                    // Unused reserves gradually lose match sharpness down toward ~60–75% without minutes
                    let train_keep = if is_rested { 0.0 } else { sched.intensity.sharpness_gain() * 0.35 };
                    player.sharpness = (player.sharpness - 0.032 + train_keep).clamp(0.45, 0.94);
                }
            }

            if month_changed {
                let club_ref = player
                    .club_id
                    .as_deref()
                    .and_then(|id| clubs_snapshot.get(id));
                let ind_focus = if is_user_player {
                    self.player_training_focus
                        .get(&player.id)
                        .copied()
                        .unwrap_or(IndividualFocus::Balanced)
                } else {
                    IndividualFocus::Balanced
                };
                if let Some((attr, new_val)) = apply_monthly_development_with_training(
                    player,
                    club_ref,
                    sched,
                    ind_focus,
                    year,
                    &mut dev_rng,
                ) {
                    if is_user_player {
                        new_training_gains.push(TrainingGainLog {
                            date: cur_date_str.clone(),
                            player_id: player.id.clone(),
                            player_name: player.name.clone(),
                            attribute: attr,
                            new_value: new_val,
                        });
                    }
                }
            }
        }

        // S5: Warn the user in the final weeks of the season about expiring contracts
        if !is_cup && self.expiry_warning_sent_season != self.competition.current_season {
            let user_league_max_md = self
                .fixtures
                .iter()
                .filter(|f| !f.is_knockout && f.competition_id == self.user_competition().id)
                .map(|f| f.matchday)
                .max()
                .unwrap_or(30);
            if self.current_matchday >= user_league_max_md.saturating_sub(5) {
                let expiring: Vec<String> = self
                    .players
                    .values()
                    .filter(|p| {
                        p.club_id.as_deref() == Some(self.user_club_id.as_str())
                            && !p.contract.is_loan
                            && p.contract.expiry_year <= self.competition.current_season
                    })
                    .map(|p| format!("{} ({})", p.name, p.position.short_label()))
                    .collect();
                if !expiring.is_empty() {
                    self.expiry_warning_sent_season = self.competition.current_season;
                    self.news.insert(
                        0,
                        NewsItem {
                            date: self.current_date.clone(),
                            headline: format!(
                                "Contract Alert: {} Player{} Expiring This Season",
                                expiring.len(),
                                if expiring.len() == 1 { "" } else { "s" }
                            ),
                            body: format!(
                                "The following players have contracts expiring at the end of the {} season and will depart on free transfers unless renewed: {}.",
                                self.competition.current_season,
                                expiring.join(", ")
                            ),
                        },
                    );
                }
            }
        }

        // Always keep user starting XI free of newly injured or suspended players
        {
            let squad = self.club_squad(&self.user_club_id);
            if let Some(tac) = self.club_tactics.get_mut(&self.user_club_id) {
                let has_unavailable_starter = tac.slots.iter().any(|s| {
                    s.player_id
                        .as_deref()
                        .and_then(|pid| squad.iter().find(|p| p.id == pid))
                        .map(|p| !p.is_available())
                        .unwrap_or(false)
                });
                if has_unavailable_starter {
                    tac.auto_pick_lineup(&squad);
                }
            }
        }

        // S16: Make dressing-room unhappiness real — senior players starved of minutes request a transfer
        if !is_cup && completed_matchday >= 8 && completed_matchday.is_multiple_of(4) {
            let user_sq = self.club_squad(&self.user_club_id);
            let avg_ca = if user_sq.is_empty() {
                110.0
            } else {
                user_sq.iter().map(|p| p.current_ability() as f32).sum::<f32>() / user_sq.len() as f32
            };
            let max_mins = (completed_matchday * 90).max(90) as f32;
            let mut transfer_req_player: Option<String> = None;
            for p in self.players.values_mut() {
                if p.club_id.as_deref() == Some(self.user_club_id.as_str())
                    && !p.contract.is_loan
                    && !p.transfer_listed
                    && p.injury_days_remaining == 0
                    && p.current_ability() as f32 >= avg_ca + 3.0
                    && (p.season_stats.minutes_played as f32 / max_mins) < 0.20
                    && p.morale < 0.48
                {
                    p.transfer_listed = true;
                    p.morale = (p.morale - 0.06).max(0.20);
                    transfer_req_player = Some(p.name.clone());
                    break;
                }
            }
            if let Some(pname) = transfer_req_player {
                self.news.insert(
                    0,
                    NewsItem {
                        date: self.current_date.clone(),
                        headline: format!("Transfer Request: {} Wants First-Team Football", pname),
                        body: format!(
                            "Frustrated by limited playing time, {} has asked to be placed on the transfer list.",
                            pname
                        ),
                    },
                );
            }
        }
        if !new_user_injuries.is_empty() {
            for (pname, itype, days) in &new_user_injuries {
                self.news.insert(
                    0,
                    NewsItem {
                        date: cur_date_str.clone(),
                        headline: format!("Medical Alert: {} Out ({} days)", pname, days),
                        body: format!(
                            "{} suffered a {} in training and is expected to be sidelined for approximately {} days.",
                            pname, itype, days
                        ),
                    },
                );
            }
            let squad = self.club_squad(&self.user_club_id);
            if let Some(tac) = self.club_tactics.get_mut(&self.user_club_id) {
                let has_injured_starter = tac.slots.iter().any(|s| {
                    s.player_id
                        .as_deref()
                        .and_then(|pid| squad.iter().find(|p| p.id == pid))
                        .map(|p| !p.is_available())
                        .unwrap_or(false)
                });
                if has_injured_starter {
                    tac.auto_pick_lineup(&squad);
                }
            }
        }

        for gain in new_training_gains {
            self.training_log.insert(0, gain);
        }
        if self.training_log.len() > 80 {
            self.training_log.truncate(80);
        }

        // Progress active scouting assignments, autonomous AI transfer market & AI managerial market
        if !is_cup {
            self.advance_scouting_assignments();
            if transfer_window_status(&self.current_date).is_open {
                self.run_ai_transfer_window_tick(completed_matchday);
            }
            self.run_ai_managerial_market_tick(completed_matchday);
        }
    }

    pub fn set_training_schedule(&mut self, schedule: TrainingSchedule) {
        self.training_schedule = schedule;
    }

    pub fn set_player_training_focus(&mut self, player_id: &str, focus: IndividualFocus) -> Result<(), String> {
        let p = self.players.get(player_id).ok_or("Player not found")?;
        if p.club_id.as_deref() != Some(self.user_club_id.as_str()) {
            return Err("Can only assign training focus to your own club's players.".to_string());
        }
        self.player_training_focus.insert(player_id.to_string(), focus);
        Ok(())
    }

    pub fn set_player_rested(&mut self, player_id: &str, rested: bool) -> Result<(), String> {
        let p = self.players.get(player_id).ok_or("Player not found")?;
        if p.club_id.as_deref() != Some(self.user_club_id.as_str()) {
            return Err("Can only rest players in your own squad.".to_string());
        }
        if rested {
            self.rested_players.insert(player_id.to_string());
        } else {
            self.rested_players.remove(player_id);
        }
        Ok(())
    }

    pub fn user_medical_reports(&self) -> Vec<PlayerMedicalReport> {
        let Some(club) = self.clubs.get(&self.user_club_id) else {
            return Vec::new();
        };
        let year = self.current_year();
        let mut reports: Vec<PlayerMedicalReport> = self
            .club_squad(&self.user_club_id)
            .iter()
            .map(|p| {
                assess_player_medical(
                    p,
                    club,
                    &self.training_schedule,
                    self.rested_players.contains(&p.id),
                    year,
                )
            })
            .collect();
        reports.sort_by(|a, b| {
            b.injury_days_remaining
                .cmp(&a.injury_days_remaining)
                .then_with(|| b.injury_risk_pct.cmp(&a.injury_risk_pct))
                .then_with(|| a.player_name.cmp(&b.player_name))
        });
        reports
    }

    pub fn user_dynamics_report(&self) -> ClubDynamicsReport {
        let Some(club) = self.clubs.get(&self.user_club_id).or_else(|| self.clubs.values().next()) else {
            return ClubDynamicsReport {
                dressing_room_atmosphere_pct: 70,
                manager_support_pct: 70,
                cohesion_pct: 70,
                team_leaders: Vec::new(),
                unhappy_count: 0,
                meeting_available: false,
                next_meeting_matchday: 1,
                summary: "No club data available.".to_string(),
                players: Vec::new(),
            };
        };
        let squad = self.club_squad(&club.id);
        let table = self.league_table();
        let row = table.iter().find(|r| r.club_id == club.id);
        compute_club_dynamics(
            club,
            &squad,
            row,
            table.len(),
            self.current_matchday,
            self.current_year(),
            self.last_team_meeting_matchday,
        )
    }

    pub fn hold_team_meeting(&mut self, tone: TeamMeetingTone) -> Result<String, String> {
        let report = self.user_dynamics_report();
        if !report.meeting_available {
            return Err(format!(
                "Team meeting on cooldown — available again on Matchday {}.",
                report.next_meeting_matchday
            ));
        }

        let matches_played = self
            .league_table()
            .iter()
            .find(|r| r.club_id == self.user_club_id)
            .map(|r| r.played)
            .unwrap_or(0);
        let doing_well = report.manager_support_pct >= 68;
        let (morale_delta, reaction) = match tone {
            TeamMeetingTone::Praise => {
                if matches_played == 0 {
                    (0.05, "The squad appreciated your warm welcome and optimistic tone ahead of the opening matchday.")
                } else if doing_well {
                    (0.08, "The dressing room beamed with pride — Team Leaders praised the positive atmosphere.")
                } else {
                    (-0.02, "Several senior players felt praise was premature given recent league results.")
                }
            }
            TeamMeetingTone::Rally => {
                if matches_played == 0 {
                    (0.06, "Your pre-season rallying speech united the dressing room behind a clear shared ambition for the campaign ahead.")
                } else if !doing_well {
                    (0.09, "Your rallying speech struck a chord — the squad vowed to turn results around together.")
                } else {
                    (0.04, "The squad responded warmly and reaffirmed their commitment to the campaign push.")
                }
            }
            TeamMeetingTone::DemandStandards => {
                if !doing_well && matches_played > 0 {
                    (0.07, "The players accepted the blunt feedback and looked fired up to prove a point.")
                } else {
                    (0.03, "High-professionalism players appreciated the relentless standards, keeping complacency at bay.")
                }
            }
        };

        let uid = self.user_club_id.clone();
        for p in self.players.values_mut() {
            if p.club_id.as_deref() == Some(uid.as_str()) {
                let prof_mod = if tone == TeamMeetingTone::DemandStandards && p.personality.professionalism >= 14 {
                    0.02
                } else {
                    0.0
                };
                p.morale = (p.morale + morale_delta + prof_mod).clamp(0.20, 1.0);
            }
        }

        self.last_team_meeting_matchday = self.current_matchday;
        self.news.insert(
            0,
            NewsItem {
                date: self.current_date.clone(),
                headline: "Team Meeting Held at Training Ground".to_string(),
                body: reaction.to_string(),
            },
        );
        Ok(reaction.to_string())
    }

    pub fn ensure_manager_profile_initialized(&mut self) {
        if self.manager_profile.club_history.is_empty() {
            if let Some(club) = self.clubs.get(&self.user_club_id) {
                self.manager_profile =
                    ManagerProfile::for_starting_club(club, self.competition.current_season);
            }
        }
    }

    pub fn user_tactical_identity(&self) -> String {
        self.club_tactics
            .get(&self.user_club_id)
            .map(derive_tactical_identity)
            .unwrap_or_else(|| "Structured Balanced Transitions (4-3-3)".to_string())
    }

    pub fn update_manager_name(&mut self, name: String) -> Result<(), String> {
        let trimmed = name.trim();
        let char_count = trimmed.chars().count();
        if !(2..=48).contains(&char_count) {
            return Err("Manager name must be between 2 and 48 characters.".to_string());
        }
        self.manager_profile.name = trimmed.to_string();
        Ok(())
    }

    pub fn user_board_confidence(&self) -> BoardConfidenceReport {
        let Some(club) = self.clubs.get(&self.user_club_id).or_else(|| self.clubs.values().next()) else {
            return BoardConfidenceReport {
                overall_score: 65,
                grade: "B".to_string(),
                job_security: "Stable".to_string(),
                competition_score: 65,
                finance_score: 65,
                dynamics_score: 65,
                league_position: 1,
                expected_max_position: 8,
                board_summary: "No board data available.".to_string(),
                can_make_request: false,
                request_cooldown_remaining: 0,
            };
        };
        let table = self.league_table();
        let ffp = self.user_ffp_report();
        let ffp_str = match ffp.status {
            crate::finances::FfpStatus::Compliant => "Compliant",
            crate::finances::FfpStatus::Watchlist => "Watchlist",
            crate::finances::FfpStatus::Breach => "Breach",
        };
        let dyn_rep = self.user_dynamics_report();
        compute_board_confidence(
            club,
            &table,
            ffp_str,
            dyn_rep.dressing_room_atmosphere_pct as f32 / 100.0,
            self.current_matchday,
            self.last_board_request_matchday,
            self.user_competition().tier,
        )
    }

    pub fn make_board_request(&mut self, kind: BoardRequestKind) -> Result<String, String> {
        let conf = self.user_board_confidence();
        if !conf.can_make_request {
            return Err(format!(
                "The board will not entertain another request for {} more matchday(s).",
                conf.request_cooldown_remaining
            ));
        }

        let uid = self.user_club_id.clone();
        let user_tier = self.user_competition().tier;
        let train_cost: i64 = if user_tier == 1 { FACILITY_UPGRADE_COST } else { 1_400_000 };
        let youth_cost: i64 = if user_tier == 1 { 3_000_000 } else { 1_200_000 };
        let reserve_buf: i64 = if user_tier == 1 { 1_500_000 } else { 600_000 };
        let (headline, msg, spent_amt) = match kind {
            BoardRequestKind::UpgradeTrainingFacilities => {
                let club = self.clubs.get(&uid).ok_or("Club missing")?;
                if club.training_facilities >= 20 {
                    return Err("Training facilities are already state-of-the-art (20/20).".to_string());
                }
                if conf.overall_score < 56 {
                    return Err("The board rejected your training upgrade request — improve board confidence first.".to_string());
                }
                let cost = train_cost;
                if club.finances.balance < cost + reserve_buf {
                    return Err(format!(
                        "Club cash reserves are too low to safely fund a ${:.2}M training ground upgrade.",
                        cost as f64 / 1_000_000.0
                    ));
                }
                let c = self.clubs.get_mut(&uid).unwrap();
                c.finances.balance -= cost;
                c.training_facilities = (c.training_facilities + 1).min(20);
                let new_lvl = c.training_facilities;
                (
                    "Board Approves Training Ground Expansion".to_string(),
                    format!(
                        "The board authorized ${:.2}M to upgrade training facilities to level {}/20, accelerating player development.",
                        cost as f64 / 1_000_000.0,
                        new_lvl
                    ),
                    cost,
                )
            }
            BoardRequestKind::UpgradeYouthFacilities => {
                let club = self.clubs.get(&uid).ok_or("Club missing")?;
                if club.youth_facilities >= 20 {
                    return Err("Youth academy facilities are already at maximum level (20/20).".to_string());
                }
                if conf.overall_score < 54 {
                    return Err("The board turned down the academy investment request given current confidence.".to_string());
                }
                let cost = youth_cost;
                if club.finances.balance < cost + reserve_buf {
                    return Err(format!(
                        "Club cash reserves are too low to fund a ${:.2}M youth academy upgrade.",
                        cost as f64 / 1_000_000.0
                    ));
                }
                let c = self.clubs.get_mut(&uid).unwrap();
                c.finances.balance -= cost;
                c.youth_facilities = (c.youth_facilities + 1).min(20);
                let new_lvl = c.youth_facilities;
                (
                    "Board Backs Youth Academy Investment".to_string(),
                    format!(
                        "The board approved ${:.2}M to upgrade youth facilities to level {}/20, strengthening future youth intakes.",
                        cost as f64 / 1_000_000.0,
                        new_lvl
                    ),
                    cost,
                )
            }
            BoardRequestKind::IncreaseTransferBudget => {
                let club = self.clubs.get(&uid).ok_or("Club missing")?;
                if conf.overall_score < 60 {
                    return Err("The board refused to inject extra transfer funds while confidence is below 60%.".to_string());
                }
                let surplus = club.finances.balance - 6_000_000;
                if surplus < 2_000_000 {
                    return Err("Club cash balance must exceed $8.00M to release additional transfer funds safely.".to_string());
                }
                let boost = ((surplus as f64 * 0.22) / 100_000.0).round() as i64 * 100_000;
                let boost = boost.clamp(1_000_000, 12_000_000);
                let c = self.clubs.get_mut(&uid).unwrap();
                c.finances.transfer_budget += boost;
                (
                    "Board Increases Transfer Budget".to_string(),
                    format!(
                        "Impressed with your stewardship, the board added ${:.2}M to the transfer budget.",
                        boost as f64 / 1_000_000.0
                    ),
                    0,
                )
            }
            BoardRequestKind::FundCoachingBadge => {
                let Some(next_badge) = self.manager_profile.coaching_badge.next() else {
                    return Err("You already hold the highest qualification: Continental Pro Licence.".to_string());
                };
                let cost = next_badge.course_cost();
                let club = self.clubs.get(&uid).ok_or("Club missing")?;
                if conf.overall_score < 50 {
                    return Err("The board is unwilling to sponsor a coaching licence course right now.".to_string());
                }
                if club.finances.balance < cost + 500_000 {
                    return Err("Insufficient club balance to sponsor this coaching course.".to_string());
                }
                let c = self.clubs.get_mut(&uid).unwrap();
                c.finances.balance -= cost;
                c.staff.head_coach_rating = (c.staff.head_coach_rating + 1).min(20);
                self.manager_profile.coaching_badge = next_badge;
                self.manager_profile.reputation =
                    (self.manager_profile.reputation + next_badge.reputation_bonus() / 3).min(10_000);
                (
                    format!("Coaching Badge Completed: {}", next_badge.label()),
                    format!(
                        "The board funded your {} (${:.0}K). Your managerial reputation and coaching rating have improved.",
                        next_badge.label(),
                        cost as f64 / 1000.0
                    ),
                    cost,
                )
            }
        };

        if spent_amt > 0 {
            self.record_user_finance(FinanceCategory::Facilities, -spent_amt, headline.clone());
        }
        self.last_board_request_matchday = self.current_matchday;
        self.news.insert(
            0,
            NewsItem {
                date: self.current_date.clone(),
                headline,
                body: msg.clone(),
            },
        );
        Ok(msg)
    }

    /// Matchday value passed to `run_ai_managerial_market_tick` at season rollover: large enough
    /// that every open vacancy is filled, and not `2 mod 4`, so no new sackings are evaluated.
    const SEASON_END_VACANCY_TICK: u32 = 1_000;

    /// Autonomous AI managerial merry-go-round executed periodically across all leagues.
    /// Fills open vacancies after 2 matchdays and sacks severely underperforming AI managers.
    pub fn run_ai_managerial_market_tick(&mut self, completed_matchday: u32) {
        let mut rng = DeterministicRng::from_seed(
            self.seed
                ^ ((self.competition.current_season as u64).wrapping_mul(0xD1B5_4A32_D192_ED03))
                ^ ((completed_matchday as u64).wrapping_mul(0x94D0_49BB_1331_11EB)),
        );

        // 1. Fill AI vacancies that have been open for >= 2 matchdays
        let mut filled_club_ids = Vec::new();
        for vac in &self.job_vacancies {
            if vac.club_id == self.user_club_id {
                filled_club_ids.push(vac.club_id.clone());
                continue;
            }
            if completed_matchday >= vac.opened_matchday + 2 {
                filled_club_ids.push(vac.club_id.clone());
            }
        }
        for cid in &filled_club_ids {
            if cid == &self.user_club_id {
                continue;
            }
            if let Some(club) = self.clubs.get_mut(cid) {
                let mut new_mgr = generate_replacement_ai_manager(club, &mut rng);
                new_mgr.appointed_matchday = if completed_matchday == Self::SEASON_END_VACANCY_TICK {
                    0
                } else {
                    completed_matchday
                };
                let new_name = new_mgr.name.clone();
                let new_form = new_mgr.preferred_formation.clone();
                let cname = club.name.clone();
                club.manager = new_mgr;
                let club_clone = club.clone();
                let squad = self.club_squad(cid);
                let new_tac = build_ai_tactics(&club_clone, &squad, club_clone.reputation, true);
                self.club_tactics.insert(cid.clone(), new_tac);

                self.manager_movements.insert(
                    0,
                    ManagerMovement {
                        date: self.current_date.clone(),
                        club_id: cid.clone(),
                        club_name: cname.clone(),
                        manager_name: new_name.clone(),
                        action: "Appointed".to_string(),
                        detail: format!("Appointed head coach on a {} tactical blueprint.", new_form),
                    },
                );
                self.news.insert(
                    0,
                    NewsItem {
                        date: self.current_date.clone(),
                        headline: format!("{} Appoint {} as Head Coach", cname, new_name),
                        body: format!(
                            "{} have hired {} to lead the club forward with a {} system.",
                            cname, new_name, new_form
                        ),
                    },
                );
            }
        }
        self.job_vacancies
            .retain(|v| !filled_club_ids.contains(&v.club_id));

        // 2. Every 4 matchdays from MD 10 onward, evaluate AI club manager security
        if completed_matchday < 10 || completed_matchday % 4 != 2 {
            return;
        }
        if self.job_vacancies.len() >= 3 {
            return;
        }

        let comps = self.all_competitions();
        let mut sacking_candidates: Vec<(u8, String, String, u8, u32)> = Vec::new();
        for comp in &comps {
            let table = compute_league_table(comp, &self.clubs, &self.fixtures);
            for row in &table {
                if row.club_id == self.user_club_id
                    || self.job_vacancies.iter().any(|v| v.club_id == row.club_id)
                {
                    continue;
                }
                if let Some(club) = self.clubs.get(&row.club_id) {
                    let sec = evaluate_ai_manager_security(club, row, table.len());
                    if sec <= 34 {
                        sacking_candidates.push((
                            sec,
                            club.id.clone(),
                            comp.name.clone(),
                            comp.tier,
                            row.position,
                        ));
                    }
                }
            }
        }
        sacking_candidates.sort_by_key(|c| (c.0, c.1.clone()));

        for (sec, cid, comp_name, tier, pos) in sacking_candidates.into_iter().take(1) {
            if let Some(club) = self.clubs.get(&cid).cloned() {
                let sacked_name = club.manager.name.clone();
                let reason = format!(
                    "Dismissed after falling to #{} in {} (board security {}%).",
                    pos, comp_name, sec
                );
                self.job_vacancies.insert(
                    0,
                    JobVacancy {
                        club_id: club.id.clone(),
                        club_name: club.name.clone(),
                        league_name: comp_name.clone(),
                        tier,
                        club_reputation: club.reputation,
                        league_position: pos,
                        board_expectation: club.board_expectation.label_for_tier(tier).to_string(),
                        transfer_budget: club.finances.transfer_budget,
                        opened_date: self.current_date.clone(),
                        opened_matchday: completed_matchday,
                        reason: reason.clone(),
                    },
                );
                self.manager_movements.insert(
                    0,
                    ManagerMovement {
                        date: self.current_date.clone(),
                        club_id: club.id.clone(),
                        club_name: club.name.clone(),
                        manager_name: sacked_name.clone(),
                        action: "Sacked".to_string(),
                        detail: reason.clone(),
                    },
                );
                self.news.insert(
                    0,
                    NewsItem {
                        date: self.current_date.clone(),
                        headline: format!("{} Part Ways with {}", club.name, sacked_name),
                        body: format!(
                            "{} The board have opened applications for a new manager in the Job Centre.",
                            reason
                        ),
                    },
                );
            }
        }
        if self.manager_movements.len() > 60 {
            self.manager_movements.truncate(60);
        }
    }

    pub fn league_manager_statuses(&self) -> Vec<LeagueManagerStatusRow> {
        let mut rows = Vec::new();
        let user_conf = self.user_board_confidence();
        for comp in self.all_competitions() {
            let table = compute_league_table(&comp, &self.clubs, &self.fixtures);
            for trow in &table {
                let Some(club) = self.clubs.get(&trow.club_id) else {
                    continue;
                };
                let is_user = club.id == self.user_club_id;
                let is_vacant = self.job_vacancies.iter().any(|v| v.club_id == club.id);
                let sec = if is_user {
                    user_conf.overall_score
                } else if is_vacant {
                    0
                } else {
                    evaluate_ai_manager_security(club, trow, table.len())
                };
                let sec_label = if is_vacant {
                    "Vacant"
                } else if sec >= 80 {
                    "Very Secure"
                } else if sec >= 64 {
                    "Secure"
                } else if sec >= 50 {
                    "Stable"
                } else if sec >= 38 {
                    "Under Pressure"
                } else {
                    "Insecure"
                };
                rows.push(LeagueManagerStatusRow {
                    club_id: club.id.clone(),
                    club_name: club.name.clone(),
                    short_name: club.short_name.clone(),
                    league_name: comp.name.clone(),
                    tier: comp.tier,
                    manager_name: if is_user {
                        self.manager_profile.name.clone()
                    } else if is_vacant {
                        "Caretaker (Vacant)".to_string()
                    } else {
                        club.manager.name.clone()
                    },
                    is_user,
                    is_vacant,
                    league_position: trow.position,
                    expectation: club.board_expectation.label_for_tier(comp.tier).to_string(),
                    security_score: sec,
                    security_label: sec_label.to_string(),
                    club_reputation: club.reputation,
                    preferred_formation: if is_user {
                        self.club_tactics
                            .get(&club.id)
                            .map(|t| t.formation_name.clone())
                            .unwrap_or_else(|| "4-3-3".to_string())
                    } else {
                        club.manager.preferred_formation.clone()
                    },
                });
            }
        }
        rows
    }

    /// Evaluates a user's job application against an open vacancy or insecure club based on
    /// manager reputation, coaching badge, and career record. If accepted, seamlessly switches
    /// the user's managed club and installs an AI replacement at their former club.
    pub fn apply_for_job(&mut self, target_club_id: &str) -> Result<String, String> {
        if target_club_id == self.user_club_id {
            return Err("You are already managing this club.".to_string());
        }
        if self.last_job_switch_matchday > 0
            && self.current_matchday < self.last_job_switch_matchday.saturating_add(4)
        {
            return Err(format!(
                "You recently took charge of your current club — manage until at least Matchday {} before applying elsewhere.",
                self.last_job_switch_matchday + 4
            ));
        }
        let target_club = self
            .clubs
            .get(target_club_id)
            .ok_or("Target club not found.")?
            .clone();

        let is_vacant = self.job_vacancies.iter().any(|v| v.club_id == target_club_id);
        let statuses = self.league_manager_statuses();
        let target_sec = statuses
            .iter()
            .find(|s| s.club_id == target_club_id)
            .map(|s| s.security_score)
            .unwrap_or(70);

        // Align strictly with "Under Pressure" (< 50%) / "Insecure" (< 38%) UI labels
        if !is_vacant && target_sec >= 50 {
            return Err(format!(
                "{} are satisfied with their current manager ({}% security) and are not taking applications.",
                target_club.name, target_sec
            ));
        }

        // Genuine board interview score: reputation + badge + win rate + trophies vs club reputation
        let badge_bonus = self.manager_profile.coaching_badge.reputation_bonus() as f32;
        let win_bonus = if self.manager_profile.matches_managed >= 5 {
            (self.manager_profile.win_rate_pct() - 40.0) * 18.0
        } else {
            0.0
        };
        let trophy_bonus = (self.manager_profile.trophies.len() as f32) * 350.0;
        let candidate_score =
            self.manager_profile.reputation as f32 + badge_bonus + win_bonus + trophy_bonus;
        let required_score = target_club.reputation as f32 - if is_vacant { 700.0 } else { 300.0 };

        if candidate_score < required_score {
            return Err(format!(
                "{} board declined your application — they are seeking a higher-profile manager (your standing {:.0} vs required {:.0}). Earn coaching badges or trophies first.",
                target_club.name, candidate_score, required_score
            ));
        }

        // Accepted! Close current club spell, assign AI replacement to old club, move user to target club
        let old_club_id = self.user_club_id.clone();
        let old_club_name = self
            .clubs
            .get(&old_club_id)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| old_club_id.clone());
        let current_season = self.competition.current_season;

        if let Some(spell) = self
            .manager_profile
            .club_history
            .iter_mut()
            .rev()
            .find(|s| s.club_id == old_club_id && s.end_season.is_none())
        {
            spell.end_season = Some(current_season);
        }

        // S11: Mix current_season into job replacement RNG seed
        let mut rng = DeterministicRng::from_seed(
            self.seed
                ^ ((current_season as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
                ^ ((self.current_matchday as u64 + 17).wrapping_mul(0x517C_C1B7_2722_0A95)),
        );
        if let Some(old_club) = self.clubs.get_mut(&old_club_id) {
            let mut repl = generate_replacement_ai_manager(old_club, &mut rng);
            repl.appointed_matchday = self.current_matchday;
            old_club.manager = repl;
        }

        self.user_club_id = target_club_id.to_string();
        self.last_job_switch_matchday = self.current_matchday;
        // Carry the human manager's earned coaching rating to their new club
        let mgr_rating = self.manager_profile.personal_coaching_rating();
        if let Some(new_club) = self.clubs.get_mut(target_club_id) {
            new_club.staff.head_coach_rating = new_club.staff.head_coach_rating.max(mgr_rating);
        }
        self.job_vacancies.retain(|v| v.club_id != target_club_id);
        self.rested_players.clear();
        self.player_training_focus.clear();
        self.incoming_bids.clear();
        self.financial_ledger.clear();
        self.training_log.clear();
        self.last_board_request_matchday = 0;
        self.last_team_meeting_matchday = 0;
        self.last_press_conference_matchday = 0;
        // Remove scouting assignments for players now in your own squad
        let new_squad = self.club_squad(target_club_id);
        let new_squad_ids: BTreeSet<&str> = new_squad.iter().map(|p| p.id.as_str()).collect();
        self.scouting_assignments
            .retain(|a| !new_squad_ids.contains(a.player_id.as_str()));
        // Refresh new club's tactics with current healthy squad
        let fresh_tac = build_ai_tactics(&target_club, &new_squad, 7000, true);
        self.club_tactics.insert(target_club.id.clone(), fresh_tac);

        self.manager_profile.club_history.push(ManagerClubSpell {
            club_id: target_club.id.clone(),
            club_name: target_club.name.clone(),
            start_season: current_season,
            end_season: None,
            matches: 0,
            wins: 0,
            draws: 0,
            losses: 0,
            best_finish: None,
        });

        let msg = format!(
            "{} appointed {} as Head Coach, departing {}.",
            target_club.name, self.manager_profile.name, old_club_name
        );
        self.manager_movements.insert(
            0,
            ManagerMovement {
                date: self.current_date.clone(),
                club_id: target_club.id.clone(),
                club_name: target_club.name.clone(),
                manager_name: self.manager_profile.name.clone(),
                action: "Appointed".to_string(),
                detail: format!("Joined from {} via Job Centre application.", old_club_name),
            },
        );
        self.news.insert(
            0,
            NewsItem {
                date: self.current_date.clone(),
                headline: format!("New Chapter: {} Takes Charge at {}", self.manager_profile.name, target_club.name),
                body: msg.clone(),
            },
        );
        Ok(msg)
    }

    pub fn live_season_awards(&self, competition_id: Option<&str>) -> SeasonAwards {
        let comp = competition_id
            .and_then(|cid| self.all_competitions().into_iter().find(|c| c.id == cid))
            .unwrap_or_else(|| self.user_competition());
        let table = compute_league_table(&comp, &self.clubs, &self.fixtures);
        compute_season_awards(
            comp.current_season,
            &comp,
            &self.clubs,
            &self.players,
            &table,
            &self.user_club_id,
            &self.manager_profile.name,
        )
    }

    pub fn assistant_briefing(&self) -> AssistantBriefing {
        let Some(user_club) = self.clubs.get(&self.user_club_id).or_else(|| self.clubs.values().next()) else {
            return AssistantBriefing {
                fixture_label: "Unavailable".to_string(),
                opponent_name: "—".to_string(),
                opponent_formation: "—".to_string(),
                opponent_style_summary: String::new(),
                danger_man: "—".to_string(),
                tactical_advice: Vec::new(),
                fitness_warnings: Vec::new(),
            };
        };
        let user_squad = self.club_squad(&user_club.id);
        let user_tactics = self
            .club_tactics
            .get(&user_club.id)
            .cloned()
            .unwrap_or_else(|| TeamTactics::from_formation("4-3-3"));
        let next_fx = self.next_user_fixture();
        let (opp_id, opp_is_home) = match next_fx {
            Some(fx) if fx.home_club_id == user_club.id => (Some(fx.away_club_id.as_str()), false),
            Some(fx) => (Some(fx.home_club_id.as_str()), true),
            None => (None, false),
        };
        let opp_club = opp_id.and_then(|id| self.clubs.get(id));
        let opp_squad = opp_id.map(|id| self.club_squad(id)).unwrap_or_default();
        // Predict live matchday AI tactics (matching build_live_match_for_fixture!) rather than stale season-start snapshot
        let opp_tactics_owned = opp_club.map(|oc| {
            build_ai_tactics(oc, &opp_squad, user_club.reputation, opp_is_home)
        });
        let table = self.league_table();

        build_assistant_briefing(
            user_club,
            &user_squad,
            &user_tactics,
            next_fx,
            opp_club,
            &opp_squad,
            opp_tactics_owned.as_ref(),
            &table,
        )
    }

    pub fn press_conference_pack(&self) -> PressConferencePack {
        let Some(user_club) = self.clubs.get(&self.user_club_id).or_else(|| self.clubs.values().next()) else {
            return PressConferencePack {
                matchday: self.current_matchday,
                already_completed: true,
                context_banner: "Press Room Unavailable".to_string(),
                questions: Vec::new(),
            };
        };
        let user_squad = self.club_squad(&self.user_club_id);
        let next_fx = self.next_user_fixture();
        let opp_club = next_fx.and_then(|fx| {
            let oid = if fx.home_club_id == self.user_club_id {
                &fx.away_club_id
            } else {
                &fx.home_club_id
            };
            self.clubs.get(oid)
        });
        let table = self.league_table();
        let conf = self.user_board_confidence();
        let already = self.last_press_conference_matchday == self.current_matchday;

        build_press_conference(
            self.current_matchday,
            already,
            user_club,
            &user_squad,
            next_fx,
            opp_club,
            &table,
            conf.overall_score,
            self.user_competition().tier,
        )
    }

    pub fn answer_press_conference(
        &mut self,
        tones: &[PressTone],
    ) -> Result<PressConferenceOutcome, String> {
        if self.last_press_conference_matchday == self.current_matchday {
            return Err("You have already completed the media briefing for this matchday.".to_string());
        }
        if tones.is_empty() {
            return Err("Select responses to the press questions first.".to_string());
        }
        let club_name = self
            .clubs
            .get(&self.user_club_id)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "Club".to_string());
        let board_score = self.user_board_confidence().overall_score;
        let outcome =
            resolve_press_conference(tones, &club_name, &self.manager_profile.name, board_score);

        let uid = self.user_club_id.clone();
        for p in self.players.values_mut() {
            if p.club_id.as_deref() == Some(uid.as_str()) {
                p.morale = (p.morale + outcome.morale_delta).clamp(0.20, 1.0);
            }
        }
        self.manager_profile.media_standing =
            (self.manager_profile.media_standing + outcome.media_delta).clamp(0.10, 1.0);
        self.manager_profile.reputation = ((self.manager_profile.reputation as i64
            + outcome.reputation_delta as i64)
            .clamp(2000, 10_000)) as u32;
        self.last_press_conference_matchday = self.current_matchday;

        self.news.insert(
            0,
            NewsItem {
                date: self.current_date.clone(),
                headline: outcome.headline.clone(),
                body: outcome.summary.clone(),
            },
        );
        Ok(outcome)
    }

    pub fn record_user_finance(&mut self, category: FinanceCategory, amount: i64, description: String) {
        let cur_date = self.current_date.clone();
        self.record_user_finance_on(&cur_date, category, amount, description);
    }

    pub fn record_user_finance_on(
        &mut self,
        date: &str,
        category: FinanceCategory,
        amount: i64,
        description: String,
    ) {
        if amount == 0 {
            return;
        }
        self.financial_ledger.insert(
            0,
            FinancialTransaction {
                date: date.to_string(),
                category,
                amount,
                description,
            },
        );
        if self.financial_ledger.len() > 250 {
            self.financial_ledger.truncate(250);
        }
    }

    pub fn transfer_window(&self) -> TransferWindowStatus {
        transfer_window_status(&self.current_date)
    }

    pub fn user_ffp_report(&self) -> FfpReport {
        let Some(club) = self.clubs.get(&self.user_club_id).or_else(|| self.clubs.values().next()) else {
            return FfpReport {
                status: crate::finances::FfpStatus::Compliant,
                season_income: 0,
                season_expenses: 0,
                net_result: 0,
                max_allowed_loss: 0,
                annualized_wage_bill: 0,
                wage_to_revenue_pct: 0.0,
                balance: 0,
                transfer_budget: 0,
                wage_budget_weekly: 0,
                weekly_wage_bill: 0,
                summary: "No financial data.".to_string(),
            };
        };
        let tier = self.user_competition().tier;
        let wage_bill = self.club_weekly_wage_bill(&club.id);
        compute_ffp_report(club, tier, wage_bill, &self.financial_ledger)
    }

    /// Reallocates budget between Transfer Budget and Weekly Wage Budget (52 weeks = 1 year).
    /// Quantizes `transfer_delta` cleanly to exact multiples of 52 to prevent rounding money creation.
    pub fn adjust_budget_allocation(&mut self, transfer_delta: i64) -> Result<FfpReport, String> {
        let current_wages = self.club_weekly_wage_bill(&self.user_club_id);
        let club = self
            .clubs
            .get_mut(&self.user_club_id)
            .ok_or("User club not found")?;

        let weekly_wage_delta = -(transfer_delta / 52);
        let exact_transfer_delta = -weekly_wage_delta
            .checked_mul(52)
            .ok_or("Budget reallocation amount out of range.")?;
        if exact_transfer_delta == 0 {
            return Err("Reallocation must be at least $52 in transfer budget ($1/wk).".to_string());
        }
        let new_transfer = club
            .finances
            .transfer_budget
            .checked_add(exact_transfer_delta)
            .ok_or("Transfer budget overflow.")?;
        let new_wage_cap = club
            .finances
            .wage_budget_weekly
            .checked_add(weekly_wage_delta)
            .ok_or("Wage budget overflow.")?;

        if new_transfer < 0 {
            return Err("Transfer budget cannot go below $0.".to_string());
        }
        if new_wage_cap < current_wages {
            return Err(format!(
                "Wage budget cannot be reduced below current weekly wage bill (${}/wk).",
                current_wages
            ));
        }

        club.finances.transfer_budget = new_transfer;
        club.finances.wage_budget_weekly = new_wage_cap;
        Ok(self.user_ffp_report())
    }

    pub fn player_scout_knowledge(&self, player_id: &str) -> f32 {
        if let Some(p) = self.players.get(player_id) {
            if p.club_id.as_deref() == Some(self.user_club_id.as_str()) {
                return 1.0;
            }
        }
        if let Some(&k) = self.player_knowledge.get(player_id) {
            return k.clamp(0.15, 1.0);
        }
        let chief_scout = self
            .clubs
            .get(&self.user_club_id)
            .map(|c| c.staff.chief_scout)
            .unwrap_or(12);
        (0.22 + (chief_scout as f32 / 20.0) * 0.16).clamp(0.20, 0.42)
    }

    pub fn scout_report_for_player(&self, player_id: &str) -> Option<ScoutReportSummary> {
        let player = self.players.get(player_id)?;
        let user_club = self.clubs.get(&self.user_club_id)?;
        let knowledge = self.player_scout_knowledge(player_id);
        Some(build_scout_report(
            player,
            user_club.staff.chief_scout,
            knowledge,
            user_club.reputation,
        ))
    }

    pub fn effective_scout_skill_for(&self, player_id: &str) -> u8 {
        let chief_scout = self
            .clubs
            .get(&self.user_club_id)
            .map(|c| c.staff.chief_scout)
            .unwrap_or(12);
        effective_scout_skill(chief_scout, self.player_scout_knowledge(player_id))
    }

    pub fn assign_scout(&mut self, player_id: &str) -> Result<ScoutingAssignment, String> {
        let player = self
            .players
            .get(player_id)
            .ok_or("Player not found")?
            .clone();
        if player.club_id.as_deref() == Some(self.user_club_id.as_str()) {
            return Err("You already have full scouting knowledge of your own squad players.".to_string());
        }
        if self
            .scouting_assignments
            .iter()
            .any(|a| a.player_id == player_id && !a.completed)
        {
            return Err(format!("Scouts are already compiling a report on {}.", player.name));
        }
        let active_count = self
            .scouting_assignments
            .iter()
            .filter(|a| !a.completed)
            .count();
        if active_count >= MAX_ACTIVE_SCOUT_ASSIGNMENTS {
            return Err(format!(
                "Maximum of {} concurrent scouting assignments reached. Cancel or complete one first.",
                MAX_ACTIVE_SCOUT_ASSIGNMENTS
            ));
        }

        let club_name = player
            .club_id
            .as_deref()
            .and_then(|cid| self.clubs.get(cid))
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "Free Agent".to_string());
        let current_k = self.player_scout_knowledge(player_id);

        let next_sct_num = self
            .scouting_assignments
            .iter()
            .filter_map(|a| a.id.strip_prefix("sct_")?.parse::<usize>().ok())
            .max()
            .unwrap_or(0)
            + 1;
        let assignment = ScoutingAssignment {
            id: format!("sct_{:04}", next_sct_num),
            player_id: player.id.clone(),
            player_name: player.name.clone(),
            player_position: player.position.short_label().to_string(),
            club_name,
            started_date: self.current_date.clone(),
            progress: current_k,
            weeks_completed: 0,
            completed: current_k >= 0.99,
        };
        self.player_knowledge
            .insert(player.id, assignment.progress.max(current_k));
        self.scouting_assignments.insert(0, assignment.clone());
        Ok(assignment)
    }

    pub fn cancel_scout_assignment(&mut self, assignment_id: &str) -> bool {
        let before = self.scouting_assignments.len();
        self.scouting_assignments.retain(|a| a.id != assignment_id);
        self.scouting_assignments.len() < before
    }

    pub fn advance_scouting_assignments(&mut self) {
        let chief_scout = self
            .clubs
            .get(&self.user_club_id)
            .map(|c| c.staff.chief_scout)
            .unwrap_or(12);
        let weekly_step = 0.24 + (chief_scout as f32 / 20.0) * 0.22;
        let mut completed_names = Vec::new();

        for a in &mut self.scouting_assignments {
            if a.completed {
                continue;
            }
            a.weeks_completed += 1;
            a.progress = (a.progress + weekly_step).min(1.0);
            self.player_knowledge.insert(a.player_id.clone(), a.progress);
            if a.progress >= 1.0 {
                a.completed = true;
                completed_names.push((a.player_name.clone(), a.player_position.clone()));
            }
        }

        for (pname, ppos) in completed_names {
            self.news.insert(
                0,
                NewsItem {
                    date: self.current_date.clone(),
                    headline: format!("Scout Report Complete: {} ({})", pname, ppos),
                    body: format!(
                        "Your scouting team has reached 100% knowledge on {}. Review their narrowed CA/PA range and strengths in the Transfers & Scouting hub.",
                        pname
                    ),
                },
            );
        }
    }

    /// Autonomous AI transfer market tick executed during open transfer windows (August & January).
    /// AI clubs evaluate squad depth/quality needs, score realistic targets matching their recruitment
    /// philosophy, execute AI-to-AI / free agent deals, and submit genuine incoming bids for user players.
    pub fn run_ai_transfer_window_tick(&mut self, matchday: u32) {
        let year = self.current_year();
        let mut rng = DeterministicRng::from_seed(
            self.seed ^ ((year as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)) ^ ((matchday as u64) * 3571),
        );

        let mut ai_club_ids: Vec<String> = self
            .clubs
            .keys()
            .filter(|cid| cid.as_str() != self.user_club_id.as_str())
            .cloned()
            .collect();
        // Deterministic shuffle so different clubs act each matchday
        for i in (1..ai_club_ids.len()).rev() {
            let j = rng.range_usize(0, i + 1);
            ai_club_ids.swap(i, j);
        }

        let mut actions_taken = 0_u32;
        for buyer_id in ai_club_ids {
            if actions_taken >= 5 {
                break;
            }
            let Some(buyer) = self.clubs.get(&buyer_id).cloned() else {
                continue;
            };
            let buyer_squad = self.club_squad(&buyer_id);
            let Some(needed_pos) = identify_ai_transfer_need(&buyer, &buyer_squad) else {
                continue;
            };

            // Pick best suitable target across all other clubs & free agents
            let mut best: Option<(f32, Player, i64, bool)> = None;
            for cand in self.players.values() {
                // S6: Never bid for own players or players currently on loan
                if cand.club_id.as_deref() == Some(buyer_id.as_str()) || cand.contract.is_loan {
                    continue;
                }
                let seller_club = cand
                    .club_id
                    .as_deref()
                    .and_then(|sid| self.clubs.get(sid));
                let seller_rep = seller_club.map(|c| c.reputation).unwrap_or(5500);
                let try_loan = cand.loan_listed && !cand.transfer_listed && cand.club_id.is_some();
                let fee = if cand.club_id.is_none() {
                    0
                } else if try_loan {
                    let mv = cand.market_value(year, seller_rep);
                    (((mv / 12) / 25_000) * 25_000).max(50_000)
                } else {
                    let mv = cand.market_value(year, seller_rep);
                    // S7: Cash-strapped or transfer-listed sellers accept closer to market value
                    let mult = if cand.transfer_listed
                        || seller_club.map(|c| c.finances.balance < 0).unwrap_or(false)
                    {
                        0.95
                    } else {
                        1.08
                    };
                    ((mv as f64 * mult) / 50_000.0).round() as i64 * 50_000
                };
                if let Some(sc) = score_ai_transfer_target(&buyer, needed_pos, cand, fee, year) {
                    let distress_bonus = if seller_club.map(|c| c.finances.balance < 0).unwrap_or(false) {
                        4.0
                    } else {
                        0.0
                    };
                    let listed_bonus = if cand.transfer_listed || try_loan { 8.5 } else { 0.0 };
                    let jittered = sc + distress_bonus + listed_bonus + rng.range_f32(-5.0, 5.0);
                    if best.as_ref().map(|(s, _, _, _)| jittered > *s).unwrap_or(true) {
                        best = Some((jittered, cand.clone(), fee, try_loan));
                    }
                }
            }

            let Some((_, target, fee, is_loan_deal)) = best else {
                continue;
            };

            let desired_wage = ((target.current_ability() as f64 / 100.0).powf(3.0) * 16_000.0)
                .max(3_500.0) as i64;
            let proposed_wage = (desired_wage * 105 / 100).max(4_000);
            let buyer_wages = self.club_weekly_wage_bill(&buyer_id);
            if buyer_wages + proposed_wage > buyer.finances.wage_budget_weekly + 40_000 {
                continue;
            }

            // If target belongs to the User's club, send an interactive IncomingTransferBid!
            if target.club_id.as_deref() == Some(self.user_club_id.as_str()) {
                let already_pending = self.incoming_bids.iter().any(|b| {
                    b.player_id == target.id && b.status == IncomingBidStatus::Pending
                });
                if !already_pending && (fee >= 150_000 || is_loan_deal) {
                    let next_bid_num = self
                        .incoming_bids
                        .iter()
                        .filter_map(|b| b.id.strip_prefix("bid_")?.parse::<usize>().ok())
                        .max()
                        .unwrap_or(0)
                        + 1;
                    let bid = IncomingTransferBid {
                        id: format!("bid_{:04}", next_bid_num),
                        date: self.current_date.clone(),
                        buyer_club_id: buyer.id.clone(),
                        buyer_club_name: buyer.name.clone(),
                        player_id: target.id.clone(),
                        player_name: target.name.clone(),
                        player_position: target.position.short_label().to_string(),
                        offered_fee: fee,
                        proposed_wage,
                        is_loan: is_loan_deal,
                        status: IncomingBidStatus::Pending,
                    };
                    self.incoming_bids.insert(0, bid);
                    self.news.insert(
                        0,
                        NewsItem {
                            date: self.current_date.clone(),
                            headline: if is_loan_deal {
                                format!("Incoming Loan Offer: {} want {} on loan", buyer.name, target.name)
                            } else {
                                format!(
                                    "Incoming Bid: {} bid ${:.2}M for {}",
                                    buyer.name,
                                    fee as f64 / 1_000_000.0,
                                    target.name
                                )
                            },
                            body: format!(
                                "{} have submitted an official {} of ${:.2}M for {} ({}). Review and respond in the Transfers hub.",
                                buyer.name,
                                if is_loan_deal { "loan offer" } else { "transfer bid" },
                                fee as f64 / 1_000_000.0,
                                target.name,
                                target.position.short_label()
                            ),
                        },
                    );
                    actions_taken += 1;
                }
                continue;
            }

            // Otherwise execute AI-to-AI / AI-free-agent transfer through the real transfer engine
            let resp = self.submit_transfer_offer(TransferOfferRequest {
                buyer_club_id: buyer_id,
                player_id: target.id,
                fee,
                weekly_wage: proposed_wage,
                contract_years: if is_loan_deal { 1 } else { 3 },
                is_loan: is_loan_deal,
            });
            if resp.accepted {
                actions_taken += 1;
            }
        }
    }

    pub fn respond_to_incoming_bid(&mut self, bid_id: &str, accept: bool) -> Result<String, String> {
        let idx = self
            .incoming_bids
            .iter()
            .position(|b| b.id == bid_id && b.status == IncomingBidStatus::Pending)
            .ok_or("Pending incoming bid not found.")?;
        let bid = self.incoming_bids[idx].clone();

        if !accept {
            self.incoming_bids[idx].status = IncomingBidStatus::Rejected;
            return Ok(format!(
                "Rejected {}'s ${:.2}M bid for {}.",
                bid.buyer_club_name,
                bid.offered_fee as f64 / 1_000_000.0,
                bid.player_name
            ));
        }

        if !self.transfer_window().is_open {
            self.incoming_bids[idx].status = IncomingBidStatus::Rejected;
            return Err(format!(
                "Transfer window is closed ({}) — incoming bid expired.",
                self.transfer_window().label
            ));
        }
        // Verify player still belongs to user club, is not on loan, squad stays playable, and buyer can pay
        let player = self
            .players
            .get(&bid.player_id)
            .ok_or("Player not found")?
            .clone();
        if player.club_id.as_deref() != Some(self.user_club_id.as_str()) || player.contract.is_loan {
            self.incoming_bids[idx].status = IncomingBidStatus::Rejected;
            return Err("Player is no longer available for permanent sale from your club.".to_string());
        }
        let user_sq = self.club_squad(&self.user_club_id);
        if user_sq.len() <= 15 {
            return Err("Cannot sell — you must retain at least 15 players in your first-team squad.".to_string());
        }
        if player.position == ofm_core::Position::GK
            && user_sq.iter().filter(|p| p.position == ofm_core::Position::GK).count() <= 1
        {
            return Err("Cannot sell your only goalkeeper.".to_string());
        }
        let buyer_club = self
            .clubs
            .get(&bid.buyer_club_id)
            .cloned()
            .ok_or("Buying club not found.")?;
        let buyer_tier = self
            .all_competitions()
            .into_iter()
            .find(|c| c.id == buyer_club.league_id)
            .map(|c| c.tier)
            .unwrap_or(1);
        if buyer_club.finances.transfer_budget < bid.offered_fee
            || is_club_in_ffp_breach(
                &buyer_club,
                buyer_tier,
                self.club_weekly_wage_bill(&buyer_club.id),
                None,
            )
        {
            self.incoming_bids[idx].status = IncomingBidStatus::Rejected;
            return Err(format!("{} can no longer finance this deal under FFP.", bid.buyer_club_name));
        }
        if self.club_squad(&bid.buyer_club_id).len() >= MAX_SQUAD_SIZE {
            self.incoming_bids[idx].status = IncomingBidStatus::Rejected;
            return Err(format!("{} no longer have room in their squad for this deal.", bid.buyer_club_name));
        }

        let year = self.current_year();
        let user_club_name = self
            .clubs
            .get(&self.user_club_id)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| self.user_club_id.clone());

        // Settle finances
        if let Some(buyer) = self.clubs.get_mut(&bid.buyer_club_id) {
            buyer.finances.transfer_budget -= bid.offered_fee;
            buyer.finances.balance -= bid.offered_fee;
            buyer.finances.total_transfer_spent += bid.offered_fee;
        }
        if let Some(seller) = self.clubs.get_mut(&self.user_club_id) {
            seller.finances.transfer_budget += bid.offered_fee * 75 / 100;
            seller.finances.balance += bid.offered_fee;
            seller.finances.total_transfer_received += bid.offered_fee;
        }
        self.record_user_finance(
            FinanceCategory::TransferFee,
            bid.offered_fee,
            format!(
                "{} of {} to {}",
                if bid.is_loan { "Loan fee" } else { "Sale" },
                bid.player_name,
                bid.buyer_club_name
            ),
        );

        let used_nums: Vec<u8> = self
            .players
            .values()
            .filter(|p| p.club_id.as_deref() == Some(bid.buyer_club_id.as_str()))
            .map(|p| p.shirt_number)
            .collect();
        let next_shirt = (1..=99).find(|n| !used_nums.contains(n)).unwrap_or(99);

        if let Some(p) = self.players.get_mut(&bid.player_id) {
            if bid.is_loan {
                p.contract.loan_original_wage = Some(p.contract.weekly_wage);
                p.contract.loan_original_expiry = Some(p.contract.expiry_year);
                p.contract.is_loan = true;
                p.contract.loan_from_club_id = Some(self.user_club_id.clone());
                p.contract.expiry_year = year + 1;
            } else {
                p.contract.is_loan = false;
                p.contract.loan_from_club_id = None;
                p.contract.loan_original_wage = None;
                p.contract.loan_original_expiry = None;
                p.contract.expiry_year = year + 3;
            }
            p.club_id = Some(bid.buyer_club_id.clone());
            p.shirt_number = next_shirt;
            p.contract.weekly_wage = bid.proposed_wage;
            p.transfer_listed = false;
            p.loan_listed = false;
        }

        // Mark this bid accepted and auto-reject competing pending bids for the same player
        for b in &mut self.incoming_bids {
            if b.id == bid.id {
                b.status = IncomingBidStatus::Accepted;
            } else if b.player_id == bid.player_id && b.status == IncomingBidStatus::Pending {
                b.status = IncomingBidStatus::Rejected;
            }
        }

        self.transfers.push(TransferRecord {
            id: format!("tr_{:04}", self.transfers.len() + 1),
            date: self.current_date.clone(),
            player_id: bid.player_id.clone(),
            player_name: bid.player_name.clone(),
            from_club_id: Some(self.user_club_id.clone()),
            from_club_name: user_club_name,
            to_club_id: bid.buyer_club_id.clone(),
            to_club_name: bid.buyer_club_name.clone(),
            fee: bid.offered_fee,
            weekly_wage: bid.proposed_wage,
            is_loan: bid.is_loan,
        });

        // Re-pick user tactics cleanly if sold player was in starting XI
        let user_squad = self.club_squad(&self.user_club_id);
        if let Some(tac) = self.club_tactics.get_mut(&self.user_club_id) {
            if tac
                .slots
                .iter()
                .any(|s| s.player_id.as_deref() == Some(bid.player_id.as_str()))
            {
                tac.auto_pick_lineup(&user_squad);
            }
        }

        let msg = if bid.is_loan {
            format!(
                "{} loaned to {} until the end of the season for a ${:.2}M fee (75% added to transfer budget); they cover the wages.",
                bid.player_name,
                bid.buyer_club_name,
                bid.offered_fee as f64 / 1_000_000.0
            )
        } else {
            format!(
                "{} sold to {} for ${:.2}M (75% added to transfer budget).",
                bid.player_name,
                bid.buyer_club_name,
                bid.offered_fee as f64 / 1_000_000.0
            )
        };
        self.news.insert(
            0,
            NewsItem {
                date: self.current_date.clone(),
                headline: format!(
                    "Player {}: {}",
                    if bid.is_loan { "Loaned Out" } else { "Sold" },
                    bid.player_name
                ),
                body: msg.clone(),
            },
        );
        Ok(msg)
    }

    /// Toggles Transfer List and/or Loan List status for one of the user's contracted players.
    pub fn set_player_transfer_status(
        &mut self,
        player_id: &str,
        transfer_listed: Option<bool>,
        loan_listed: Option<bool>,
    ) -> Result<(bool, bool, String), String> {
        let uid = self.user_club_id.clone();
        let p = self.players.get_mut(player_id).ok_or("Player not found.")?;
        if p.club_id.as_deref() != Some(uid.as_str()) {
            return Err("You can only set transfer/loan status for your own squad players.".to_string());
        }
        if p.contract.is_loan {
            return Err("Cannot list a player who is only at your club on loan.".to_string());
        }
        if let Some(tl) = transfer_listed {
            if tl && !p.transfer_listed {
                p.morale = (p.morale - 0.05).max(0.20);
            }
            p.transfer_listed = tl;
        }
        if let Some(ll) = loan_listed {
            p.loan_listed = ll;
        }
        let status_label = match (p.transfer_listed, p.loan_listed) {
            (true, true) => format!("{} is now Transfer Listed & Loan Listed.", p.name),
            (true, false) => format!("{} has been placed on the Transfer List.", p.name),
            (false, true) => format!("{} has been made available for Loan.", p.name),
            (false, false) => format!("{} removed from the Transfer & Loan lists.", p.name),
        };
        Ok((p.transfer_listed, p.loan_listed, status_label))
    }

    /// Actively offers a user player to AI clubs, generating realistic incoming transfer or loan
    /// bids during open transfer windows when interested clubs can afford the deal.
    pub fn offer_player_to_clubs(&mut self, player_id: &str, for_loan: bool) -> Result<String, String> {
        let uid = self.user_club_id.clone();
        let user_sq = self.club_squad(&uid);
        if user_sq.len() <= 15 {
            return Err("You must retain at least 15 players in your first-team squad.".to_string());
        }
        let mut player = self
            .players
            .get(player_id)
            .ok_or("Player not found.")?
            .clone();
        if player.club_id.as_deref() != Some(uid.as_str()) || player.contract.is_loan {
            return Err("Only your own permanently contracted players can be offered to clubs.".to_string());
        }
        if player.position == ofm_core::Position::GK
            && user_sq.iter().filter(|p| p.position == ofm_core::Position::GK).count() <= 1
        {
            return Err("Cannot offload your only goalkeeper.".to_string());
        }

        if let Some(pm) = self.players.get_mut(player_id) {
            if for_loan {
                pm.loan_listed = true;
            } else {
                pm.transfer_listed = true;
            }
            player = pm.clone();
        }

        let win = self.transfer_window();
        if !win.is_open {
            return Ok(format!(
                "{} has been {} — AI sporting directors will evaluate bids when the next window opens ({}).",
                player.name,
                if for_loan { "loan-listed" } else { "transfer-listed" },
                win.next_window_hint
            ));
        }

        let already = self
            .incoming_bids
            .iter()
            .any(|b| b.player_id == player.id && b.status == IncomingBidStatus::Pending);
        if already {
            return Ok(format!(
                "There is already an active incoming offer for {} in your Transfers hub.",
                player.name
            ));
        }

        let year = self.current_year();
        let user_rep = self.clubs.get(&uid).map(|c| c.reputation).unwrap_or(6500);
        let mv = player.market_value(year, user_rep);
        let asking_fee = if for_loan {
            (((mv / 14) / 25_000) * 25_000).max(25_000)
        } else {
            (((mv as f64 * 0.90) / 50_000.0).round() as i64 * 50_000).max(50_000)
        };
        let desired_wage = if for_loan {
            (player.contract.weekly_wage * 75 / 100).max(2_500)
        } else {
            player.market_wage(year).max(player.contract.weekly_wage * 90 / 100)
        };

        let mut candidates: Vec<(i64, Club)> = Vec::new();
        for club in self.clubs.values() {
            if club.id == uid {
                continue;
            }
            let tier = self
                .competitions
                .iter()
                .find(|c| c.id == club.league_id)
                .map(|c| c.tier)
                .unwrap_or(1);
            let wb = self.club_weekly_wage_bill(&club.id);
            if club.finances.transfer_budget < asking_fee
                || wb + desired_wage > club.finances.wage_budget_weekly + 35_000
                || (!for_loan && is_club_in_ffp_breach(club, tier, wb, None))
            {
                continue;
            }
            let sq = self.club_squad(&club.id);
            let pos_peers: Vec<u8> = sq
                .iter()
                .filter(|p| p.position == player.position)
                .map(|p| p.current_ability())
                .collect();
            let best_peer = pos_peers.iter().copied().max().unwrap_or(0);
            let ca = player.current_ability();
            let wants = pos_peers.len() <= 2 || ca + 4 >= best_peer;
            if wants {
                let score = (ca as i64 - best_peer as i64) * 100_000 + club.finances.transfer_budget / 20;
                candidates.push((score, club.clone()));
            }
        }
        candidates.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.id.cmp(&b.1.id)));

        if let Some((_, buyer)) = candidates.into_iter().next() {
            let next_bid_num = self
                .incoming_bids
                .iter()
                .filter_map(|b| b.id.strip_prefix("bid_")?.parse::<usize>().ok())
                .max()
                .unwrap_or(0)
                + 1;
            let bid = IncomingTransferBid {
                id: format!("bid_{:04}", next_bid_num),
                date: self.current_date.clone(),
                buyer_club_id: buyer.id.clone(),
                buyer_club_name: buyer.name.clone(),
                player_id: player.id.clone(),
                player_name: player.name.clone(),
                player_position: player.position.short_label().to_string(),
                offered_fee: asking_fee,
                proposed_wage: desired_wage,
                is_loan: for_loan,
                status: IncomingBidStatus::Pending,
            };
            self.incoming_bids.insert(0, bid);
            self.news.insert(
                0,
                NewsItem {
                    date: self.current_date.clone(),
                    headline: format!(
                        "{} Respond with ${:.2}M {} for {}",
                        buyer.name,
                        asking_fee as f64 / 1_000_000.0,
                        if for_loan { "Loan Offer" } else { "Transfer Bid" },
                        player.name
                    ),
                    body: format!(
                        "Following your intermediary approach, {} submitted an official offer for {}. Review and accept/reject in Transfers.",
                        buyer.name, player.name
                    ),
                },
            );
            Ok(format!(
                "{} submitted a ${:.2}M {} for {}! Review it in Transfers -> Incoming Bids.",
                buyer.name,
                asking_fee as f64 / 1_000_000.0,
                if for_loan { "loan offer" } else { "bid" },
                player.name
            ))
        } else {
            Ok(format!(
                "No clubs made an immediate offer for {} today, but they remain on the {} list for upcoming market ticks.",
                player.name,
                if for_loan { "loan" } else { "transfer" }
            ))
        }
    }

    /// Terminates a contracted user player's deal with realistic severance compensation,
    /// releasing them into the free-agent pool while enforcing minimum squad & goalkeeper depth.
    pub fn release_player(&mut self, player_id: &str) -> Result<String, String> {
        let uid = self.user_club_id.clone();
        let user_sq = self.club_squad(&uid);
        if user_sq.len() <= 15 {
            return Err("Cannot release — you must retain at least 15 players in your first-team squad.".to_string());
        }
        let player = self
            .players
            .get(player_id)
            .ok_or("Player not found.")?
            .clone();
        if player.club_id.as_deref() != Some(uid.as_str()) {
            return Err("Player does not belong to your club.".to_string());
        }
        if player.contract.is_loan {
            return Err("Cannot terminate the contract of a loaned-in player.".to_string());
        }
        if player.position == ofm_core::Position::GK
            && user_sq.iter().filter(|p| p.position == ofm_core::Position::GK).count() <= 1
        {
            return Err("Cannot release your only goalkeeper.".to_string());
        }

        let year = self.current_year();
        let years_rem = player.contract.expiry_year.saturating_sub(year).clamp(1, 3) as i64;
        let severance = (player.contract.weekly_wage * (10 + years_rem * 6)).max(20_000);
        let cur_bal = self
            .clubs
            .get(&uid)
            .map(|c| c.finances.balance)
            .unwrap_or(0);
        if cur_bal - severance < -4_500_000 {
            return Err(format!(
                "Cannot afford the ${:.2}M contract termination buyout under FFP cash limits.",
                severance as f64 / 1_000_000.0
            ));
        }

        if let Some(club) = self.clubs.get_mut(&uid) {
            club.finances.balance -= severance;
        }
        self.record_user_finance(
            FinanceCategory::Wages,
            -severance,
            format!("Contract termination buyout for {}", player.name),
        );

        if let Some(p) = self.players.get_mut(player_id) {
            p.club_id = None;
            p.shirt_number = 0;
            p.transfer_listed = false;
            p.loan_listed = false;
            p.contract.weekly_wage = 0;
            p.contract.expiry_year = year;
        }
        for b in &mut self.incoming_bids {
            if b.player_id == player.id && b.status == IncomingBidStatus::Pending {
                b.status = IncomingBidStatus::Rejected;
            }
        }
        let refreshed_sq = self.club_squad(&uid);
        if let Some(tac) = self.club_tactics.get_mut(&uid) {
            if tac.slots.iter().any(|s| s.player_id.as_deref() == Some(player_id)) {
                tac.auto_pick_lineup(&refreshed_sq);
            }
        }
        let msg = format!(
            "Released {} as a free agent (${:.2}M severance paid; ${:.1}K/wk saved).",
            player.name,
            severance as f64 / 1_000_000.0,
            player.contract.weekly_wage as f64 / 1_000.0
        );
        self.news.insert(
            0,
            NewsItem {
                date: self.current_date.clone(),
                headline: format!("Contract Terminated: {}", player.name),
                body: msg.clone(),
            },
        );
        Ok(msg)
    }

    /// Simulates any remaining scheduled fixtures (including the user's) and advances into
    /// `current_season + 1`. Used by automated CLI soak tests.
    pub fn simulate_entire_season_and_advance(&mut self) -> Result<SeasonHistoryEntry, String> {
        self.simulate_rest_of_season();
        self.advance_to_next_season()
    }

    /// Plays every remaining fixture of the season, the user's included, without rolling over,
    /// so automated soak tests can read the final tables first.
    pub fn simulate_rest_of_season(&mut self) {
        if !self.season_complete {
            self.finish_remaining_ai_season_fixtures();
            self.refresh_season_complete_flag();
        }
    }

    /// Season-start board review for every club (S4, S7, S15):
    /// - the wage budget is set from expected revenue (about two thirds of income), never below
    ///   the current wage bill plus a little room, so renewals and signings stay possible;
    /// - the transfer budget is set from cash in the bank, so it recovers after a good season
    ///   and disappears when the club is in debt;
    /// - the board expectation comes from the club's reputation rank in its (possibly new) league.
    fn review_club_budgets_and_expectations(&mut self) {
        let comps = self.all_competitions();
        let tier_of: BTreeMap<String, u8> = comps.iter().map(|c| (c.id.clone(), c.tier)).collect();
        let club_ids: Vec<String> = self.clubs.keys().cloned().collect();

        for cid in &club_ids {
            let wage_bill = self.club_weekly_wage_bill(cid);
            let home_games = self
                .fixtures
                .iter()
                .filter(|f| !f.is_knockout && &f.home_club_id == cid)
                .count()
                .max(1) as i64;
            let Some(club) = self.clubs.get_mut(cid) else { continue };
            let tier = *tier_of.get(&club.league_id).unwrap_or(&1);
            let ticket_price: i64 = if tier == 1 { 28 } else { 16 };
            let est_gate = club.stadium_capacity as i64 * 80 / 100 * ticket_price * home_games;
            let annual_revenue = club.finances.broadcast_revenue
                + club.finances.commercial_revenue
                + club.finances.season_ticket_revenue
                + est_gate;
            let wage_share = if tier == 1 { 0.66 } else { 0.70 };
            let affordable = (annual_revenue as f64 * wage_share / 52.0) as i64;
            // Clubs in debt must trim ~8% of their wage bill a season (renewal cuts and releases);
            // clubs with a thin cash cushion get no headroom above their current bill.
            let floor = if club.finances.balance < 0 {
                wage_bill * 92 / 100
            } else if club.finances.balance < annual_revenue / 4 {
                wage_bill
            } else {
                wage_bill * 105 / 100
            };
            let wage_budget = affordable.max(floor);
            club.finances.wage_budget_weekly = (wage_budget + 4_999) / 5_000 * 5_000;

            // AI boards reinvest cash beyond a reserve of ~9 months' revenue: facility upgrades
            // first, the rest into stadium and infrastructure. This keeps money in the world from
            // piling up season after season. The user's club is left to the user.
            let reserve = annual_revenue * 3 / 4;
            if cid != &self.user_club_id && club.finances.balance > reserve {
                let mut invest = (club.finances.balance - reserve) * 30 / 100;
                club.finances.balance -= invest;
                while invest >= FACILITY_UPGRADE_COST
                    && (club.training_facilities < 20 || club.youth_facilities < 20)
                {
                    if club.training_facilities <= club.youth_facilities && club.training_facilities < 20 {
                        club.training_facilities += 1;
                    } else {
                        club.youth_facilities += 1;
                    }
                    invest -= FACILITY_UPGRADE_COST;
                }
            }

            let cash = club.finances.balance.max(0);
            club.finances.transfer_budget = (cash * 40 / 100) / 100_000 * 100_000;
        }

        // Board expectation from reputation rank within each league
        for comp in &comps {
            let mut league: Vec<(u32, String)> = self
                .clubs
                .values()
                .filter(|c| c.league_id == comp.id)
                .map(|c| (c.reputation, c.id.clone()))
                .collect();
            league.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
            let n = league.len().max(1);
            for (rank, (_, cid)) in league.iter().enumerate() {
                if let Some(club) = self.clubs.get_mut(cid) {
                    club.board_expectation = expectation_for_rank(rank, n);
                }
            }
        }
    }

    /// Executes full end-of-season rollover into `current_season + 1`:
    /// 1. Archives season champions, cup winner, golden boot, promoted/relegated clubs.
    /// 2. Applies active promotion & relegation between Tier 1 and Tier 2 with financial adjustments.
    /// 3. Archives every player's season stats into `career_history` and resets season counters.
    /// 4. Returns loaned players and processes expiring contracts (AI renews key players).
    /// 5. Generates 2 deterministic Youth Academy graduates per club.
    /// 6. Generates fresh multi-tier league schedules and a fresh Valoria FA Cup Round of 32.
    pub fn advance_to_next_season(&mut self) -> Result<SeasonHistoryEntry, String> {
        // P9: Refuse mid-season rollover while the user still has unplayed fixtures
        if self.next_user_fixture().is_some() {
            return Err(
                "Cannot advance to the next season until all your fixtures for the current season are completed."
                    .to_string(),
            );
        }
        if !self.season_complete {
            self.finish_remaining_ai_season_fixtures();
            self.refresh_season_complete_flag();
            if !self.season_complete {
                return Err("Season is not complete yet.".to_string());
            }
        }

        let finished_season = self.competition.current_season;
        let comps = self.all_competitions();
        let tier1_comp = comps.first().cloned().ok_or("Missing Tier 1 competition")?;
        let tier2_comp = comps.get(1).cloned();

        let t1_table = compute_league_table(&tier1_comp, &self.clubs, &self.fixtures);
        let t2_table = tier2_comp
            .as_ref()
            .map(|c| compute_league_table(c, &self.clubs, &self.fixtures))
            .unwrap_or_default();

        let tier1_champion = t1_table
            .first()
            .map(|r| r.club_name.clone())
            .unwrap_or_else(|| "Unknown".to_string());
        let tier2_champion = t2_table
            .first()
            .map(|r| r.club_name.clone())
            .unwrap_or_else(|| "N/A".to_string());
        let cup_winner = self
            .cup_winner_name()
            .unwrap_or_else(|| "N/A".to_string());

        // Identify Golden Boot winner
        let (top_scorer_name, top_scorer_goals) = self
            .players
            .values()
            .max_by(|a, b| {
                a.season_stats
                    .goals
                    .cmp(&b.season_stats.goals)
                    .then_with(|| a.season_stats.assists.cmp(&b.season_stats.assists))
                    .then_with(|| b.name.cmp(&a.name))
            })
            .map(|p| (p.name.clone(), p.season_stats.goals))
            .unwrap_or_else(|| ("N/A".to_string(), 0));

        // Compute & archive evidence-based Season Awards BEFORE promotion/relegation mutates club.league_id
        let t1_awards = compute_season_awards(
            finished_season,
            &tier1_comp,
            &self.clubs,
            &self.players,
            &t1_table,
            &self.user_club_id,
            &self.manager_profile.name,
        );
        self.season_awards.push(t1_awards);
        if let Some(ref t2) = tier2_comp {
            let t2_awards = compute_season_awards(
                finished_season,
                t2,
                &self.clubs,
                &self.players,
                &t2_table,
                &self.user_club_id,
                &self.manager_profile.name,
            );
            self.season_awards.push(t2_awards);
        }

        // Active Promotion & Relegation swap between Tier 1 and Tier 2
        let mut promoted_ids = Vec::new();
        let mut promoted_names = Vec::new();
        let mut relegated_ids = Vec::new();
        let mut relegated_names = Vec::new();

        if let Some(ref t2) = tier2_comp {
            let swap_count = (tier1_comp.relegation_spots as usize)
                .min(t2.promotion_spots as usize)
                .min(t1_table.len())
                .min(t2_table.len());

            if swap_count > 0 {
                for row in t1_table.iter().rev().take(swap_count) {
                    relegated_ids.push(row.club_id.clone());
                    relegated_names.push(row.club_name.clone());
                }
                for row in t2_table.iter().take(swap_count) {
                    promoted_ids.push(row.club_id.clone());
                    promoted_names.push(row.club_name.clone());
                }

                for cid in &relegated_ids {
                    if let Some(club) = self.clubs.get_mut(cid) {
                        club.league_id = t2.id.clone();
                        club.reputation = club.reputation.saturating_sub(350).max(4000);
                        club.finances.broadcast_revenue =
                            (club.finances.broadcast_revenue as f64 * 0.45) as i64;
                    }
                }
                for cid in &promoted_ids {
                    if let Some(club) = self.clubs.get_mut(cid) {
                        club.league_id = tier1_comp.id.clone();
                        club.reputation = (club.reputation + 450).min(9500);
                        club.finances.broadcast_revenue =
                            (club.finances.broadcast_revenue + 22_000_000).max(34_000_000);
                        club.finances.balance += 15_000_000;
                    }
                }
            }
        }

        // Record user manager's best finish & league title trophies
        let user_t1_row = t1_table.iter().find(|r| r.club_id == self.user_club_id);
        let user_t2_row = t2_table.iter().find(|r| r.club_id == self.user_club_id);
        if let Some(row) = user_t1_row.or(user_t2_row) {
            if let Some(spell) = self
                .manager_profile
                .club_history
                .iter_mut()
                .rev()
                .find(|s| s.club_id == self.user_club_id && s.end_season.is_none())
            {
                spell.best_finish = Some(match spell.best_finish {
                    Some(prev) => prev.min(row.position),
                    None => row.position,
                });
            }
            if row.position == 1 {
                let comp_name = if user_t1_row.is_some() {
                    tier1_comp.name.clone()
                } else {
                    tier2_comp
                        .as_ref()
                        .map(|c| c.name.clone())
                        .unwrap_or_else(|| "Championship".to_string())
                };
                self.manager_profile.trophies.push(TrophyRecord {
                    season: finished_season,
                    competition_name: comp_name,
                    club_name: row.club_name.clone(),
                });
                self.manager_profile.reputation =
                    (self.manager_profile.reputation + if user_t1_row.is_some() { 650 } else { 380 })
                        .min(10_000);
            }
        }

        let summary = SeasonHistoryEntry {
            season: finished_season,
            tier1_champion: tier1_champion.clone(),
            tier2_champion: tier2_champion.clone(),
            cup_winner: cup_winner.clone(),
            promoted_clubs: promoted_names.clone(),
            relegated_clubs: relegated_names.clone(),
            top_scorer_name,
            top_scorer_goals,
        };
        self.season_history.push(summary.clone());

        let new_season = finished_season + 1;
        let new_start_date = format!("{}-08-08", new_season);

        // Archive player season stats into career_history, reset season counters, return loans, handle contracts
        let club_names: BTreeMap<String, String> = self
            .clubs
            .iter()
            .map(|(id, c)| (id.clone(), c.name.clone()))
            .collect();
        let club_avg_ca: BTreeMap<String, f32> = self
            .clubs
            .keys()
            .map(|cid| {
                let squad: Vec<u8> = self
                    .players
                    .values()
                    .filter(|p| p.club_id.as_deref() == Some(cid.as_str()))
                    .map(|p| p.current_ability())
                    .collect();
                let avg = if squad.is_empty() {
                    100.0
                } else {
                    squad.iter().map(|&v| v as f32).sum::<f32>() / squad.len() as f32
                };
                (cid.clone(), avg)
            })
            .collect();

        let mut user_released: Vec<String> = Vec::new();
        // First pass: archive season stats, recover condition, and return all loans cleanly
        for player in self.players.values_mut() {
            if player.season_stats.appearances > 0 {
                let club_label = player
                    .club_id
                    .as_deref()
                    .and_then(|cid| club_names.get(cid))
                    .cloned()
                    .unwrap_or_else(|| "Free Agent".to_string());
                player.career_history.push(CareerHistoryEntry {
                    season: finished_season,
                    club_name: club_label,
                    appearances: player.season_stats.appearances,
                    goals: player.season_stats.goals,
                    assists: player.season_stats.assists,
                    average_rating: player.season_stats.average_rating(),
                });
            }
            player.season_stats = PlayerSeasonStats::default();
            player.condition = 0.96;
            player.sharpness = 0.72;
            player.injury_days_remaining = 0;
            player.active_injury = None;

            // Return loans to parent clubs and restore parent contract terms
            if player.contract.is_loan {
                player.club_id = player.contract.loan_from_club_id.take();
                player.contract.is_loan = false;
                if let Some(orig_wage) = player.contract.loan_original_wage.take() {
                    player.contract.weekly_wage = orig_wage;
                }
                if let Some(orig_exp) = player.contract.loan_original_expiry.take() {
                    player.contract.expiry_year = orig_exp;
                }
            }
        }

        // Track squad depth & GK counts before contract expiry releases so no club becomes unplayable
        let mut squad_depth: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        // S4: and each club's wage bill, so AI renewals stay within the wage budget
        let mut wage_room: BTreeMap<String, i64> = self
            .clubs
            .values()
            .map(|c| (c.id.clone(), c.finances.wage_budget_weekly))
            .collect();
        for p in self.players.values() {
            if let Some(ref cid) = p.club_id {
                let e = squad_depth.entry(cid.clone()).or_insert((0, 0));
                e.0 += 1;
                if p.position == ofm_core::Position::GK {
                    e.1 += 1;
                }
                if let Some(room) = wage_room.get_mut(cid) {
                    *room -= p.contract.weekly_wage;
                }
            }
        }

        // Second pass: handle contracts expiring at the end of this season
        for player in self.players.values_mut() {
            if let Some(cid) = player.club_id.clone() {
                if player.contract.expiry_year <= finished_season {
                    let age = player.age_in_year(new_season);
                    let ca = player.current_ability() as f32;
                    let avg = *club_avg_ca.get(&cid).unwrap_or(&100.0);
                    let (total, gks) = squad_depth.get(&cid).copied().unwrap_or((0, 0));
                    let is_gk = player.position == ofm_core::Position::GK;
                    let min_keep = if cid == self.user_club_id { 11 } else { 15 };
                    let must_protect = total <= min_keep || (is_gk && gks <= 1);

                    // S4: Renewals pay the market rate for the player's current ability, so an
                    // academy graduate who becomes a star earns like one. Declining veterans
                    // accept a cut, but not below 75% of their old wage.
                    let new_wage = player
                        .market_wage(new_season)
                        .max(player.contract.weekly_wage * 75 / 100)
                        .max(2_500);
                    let raise = new_wage - player.contract.weekly_wage;
                    let affordable = wage_room.get(&cid).is_some_and(|room| raise <= *room);
                    let ai_wants = cid != self.user_club_id && age <= 34 && ca >= avg - 8.0;
                    if must_protect || (ai_wants && affordable) {
                        // Renew valuable squad member or protect club minimum depth
                        player.contract.expiry_year = new_season + if must_protect { 1 } else if age <= 27 { 3 } else { 2 };
                        player.contract.weekly_wage = new_wage;
                        if let Some(room) = wage_room.get_mut(&cid) {
                            *room -= raise;
                        }
                    } else {
                        if cid == self.user_club_id {
                            user_released.push(player.name.clone());
                        }
                        if let Some(e) = squad_depth.get_mut(&cid) {
                            e.0 = e.0.saturating_sub(1);
                            if is_gk {
                                e.1 = e.1.saturating_sub(1);
                            }
                        }
                        if let Some(room) = wage_room.get_mut(&cid) {
                            *room += player.contract.weekly_wage;
                        }
                        player.club_id = None;
                    }
                }
            }
        }

        // Youth Academy Intake: 2 deterministic 17–18 y/o graduates per club!
        let mut youth_rng = DeterministicRng::from_seed(
            self.seed ^ ((new_season as u64).wrapping_mul(0xA076_1D64_78BD_642F)),
        );
        let clubs_list: Vec<Club> = self.clubs.values().cloned().collect();
        let mut user_youth_names = Vec::new();
        for club in &clubs_list {
            let used_shirts: Vec<u8> = self
                .players
                .values()
                .filter(|p| p.club_id.as_deref() == Some(club.id.as_str()))
                .map(|p| p.shirt_number)
                .collect();
            let grads = generate_youth_intake_for_club(club, new_season, 2, &used_shirts, &mut youth_rng);
            for g in grads {
                if club.id == self.user_club_id {
                    user_youth_names.push(format!("{} ({})", g.name, g.position.short_label()));
                }
                self.players.insert(g.id.clone(), g);
            }
        }

        // Advance competition season counters
        self.competition.current_season = new_season;
        for c in &mut self.competitions {
            c.current_season = new_season;
        }
        if self.competitions.is_empty() {
            self.competitions = vec![self.competition.clone()];
        }

        // Fresh schedules and fresh Valoria FA Cup Round of 32
        self.fixtures =
            Self::build_league_schedules(&self.competitions, &self.clubs, &new_start_date);
        let (cup_fixtures, cup_bye_clubs) =
            Self::build_opening_cup_round(new_season, &new_start_date, &self.clubs, self.seed);
        self.cup_fixtures = cup_fixtures;
        self.cup_bye_clubs = cup_bye_clubs;
        self.completed_matches.clear();
        self.financial_ledger.clear();
        self.training_log.clear();
        self.rested_players.clear();
        self.last_team_meeting_matchday = 0;
        self.last_board_request_matchday = 0;
        self.last_press_conference_matchday = 0;
        // S14: Appoint new coaches to every AI vacancy still open at season end. Clearing the
        // list alone would leave the sacked manager silently in charge for the new season.
        self.run_ai_managerial_market_tick(Self::SEASON_END_VACANCY_TICK);
        self.job_vacancies.clear();
        self.incoming_bids.retain(|b| b.status != IncomingBidStatus::Pending);
        for club in self.clubs.values_mut() {
            club.finances.total_transfer_spent = 0;
            club.finances.total_transfer_received = 0;
        }
        self.current_date = new_start_date.clone();
        self.season_start_date = new_start_date;
        self.current_matchday = 1;
        self.season_complete = false;

        // Retire veteran players (age >= 37, or uncontracted free agents age >= 35) while protecting
        // minimum club depth (>= 15 players and >= 1 GK) so multi-season saves never brick a squad.
        let mut post_intake_depth: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        for p in self.players.values() {
            if let Some(ref cid) = p.club_id {
                let e = post_intake_depth.entry(cid.clone()).or_insert((0, 0));
                e.0 += 1;
                if p.position == ofm_core::Position::GK {
                    e.1 += 1;
                }
            }
        }
        // S13: Free agents still unsigned after a full season leave the game, so the pool
        // doesn't grow by dozens of players every year. Players released at this rollover
        // get one season on the market first.
        let mut stale_free_agents = Vec::new();
        for p in self.players.values_mut() {
            if p.club_id.is_some() {
                p.seasons_unattached = 0;
            } else if p.seasons_unattached >= 1 {
                stale_free_agents.push(p.id.clone());
            } else {
                p.seasons_unattached = 1;
            }
        }
        for pid in stale_free_agents {
            self.players.remove(&pid);
        }

        let retire_candidates: Vec<(String, Option<String>, bool)> = self
            .players
            .values()
            .filter(|p| {
                let age = p.age_in_year(new_season);
                age >= 37 || (p.club_id.is_none() && age >= 35)
            })
            .map(|p| (p.id.clone(), p.club_id.clone(), p.position == ofm_core::Position::GK))
            .collect();
        for (pid, cid_opt, is_gk) in retire_candidates {
            if let Some(cid) = cid_opt {
                let (total, gks) = post_intake_depth.get(&cid).copied().unwrap_or((0, 0));
                if total <= 15 || (is_gk && gks <= 1) {
                    continue;
                }
                if let Some(e) = post_intake_depth.get_mut(&cid) {
                    e.0 = e.0.saturating_sub(1);
                    if is_gk {
                        e.1 = e.1.saturating_sub(1);
                    }
                }
            }
            self.players.remove(&pid);
        }

        // Prune scouting & focus references to retired/removed players
        let existing_players = &self.players;
        self.scouting_assignments
            .retain(|a| existing_players.contains_key(&a.player_id));
        self.player_knowledge
            .retain(|pid, _| existing_players.contains_key(pid));
        self.player_training_focus
            .retain(|pid, _| existing_players.contains_key(pid));

        // S4, S7 & S15: The board reviews every club's budgets and target for the new season.
        self.review_club_budgets_and_expectations();

        // Refresh tactics for every AI club and repair user club's XI if any starter departed/retired
        let club_ids: Vec<String> = self.clubs.keys().cloned().collect();
        for cid in club_ids {
            if cid == self.user_club_id {
                let squad = self.club_squad(&cid);
                let squad_ids: std::collections::BTreeSet<String> =
                    squad.iter().map(|p| p.id.clone()).collect();
                if let Some(tac) = self.club_tactics.get_mut(&cid) {
                    let invalid_starter = tac.slots.iter().any(|s| {
                        s.player_id
                            .as_ref()
                            .map(|pid| !squad_ids.contains(pid))
                            .unwrap_or(true)
                    });
                    if invalid_starter {
                        tac.auto_pick_lineup(&squad);
                    }
                }
                continue;
            }
            if let Some(club) = self.clubs.get(&cid) {
                let squad = self.club_squad(&cid);
                let tac = build_ai_tactics(club, &squad, 7000, true);
                self.club_tactics.insert(cid, tac);
            }
        }

        // News notifications for the new season
        if !user_youth_names.is_empty() {
            self.news.insert(
                0,
                NewsItem {
                    date: self.current_date.clone(),
                    headline: format!("Season {} Youth Academy Intake", new_season),
                    body: format!(
                        "Two academy graduates have been promoted to your senior squad: {}.",
                        user_youth_names.join(", ")
                    ),
                },
            );
        }
        if !user_released.is_empty() {
            self.news.insert(
                0,
                NewsItem {
                    date: self.current_date.clone(),
                    headline: "Expired Contracts Released".to_string(),
                    body: format!(
                        "The following players departed on free transfers after their contracts expired: {}.",
                        user_released.join(", ")
                    ),
                },
            );
        }
        let promo_text = if !promoted_names.is_empty() {
            format!(
                " Promoted to {}: {}. Relegated: {}.",
                tier1_comp.name,
                promoted_names.join(", "),
                relegated_names.join(", ")
            )
        } else {
            String::new()
        };
        self.news.insert(
            0,
            NewsItem {
                date: self.current_date.clone(),
                headline: format!("Welcome to the {} Season!", new_season),
                body: format!(
                    "Fixtures for the {} pyramid and {} Round of 32 are now live.{}",
                    new_season, self.cup_name, promo_text
                ),
            },
        );
        if self.news.len() > 40 {
            self.news.truncate(40);
        }

        Ok(summary)
    }

    /// Evaluates and executes a transfer or loan offer (supports contracted players & free agents).
    pub fn submit_transfer_offer(&mut self, req: TransferOfferRequest) -> TransferOfferResponse {
        let year = self.current_year();
        let Some(buyer) = self.clubs.get(&req.buyer_club_id).cloned() else {
            return TransferOfferResponse {
                accepted: false,
                message: "Buyer club not found.".to_string(),
                record: None,
            };
        };
        let Some(player) = self.players.get(&req.player_id).cloned() else {
            return TransferOfferResponse {
                accepted: false,
                message: "Player not found.".to_string(),
                record: None,
            };
        };

        if req.fee < 0 {
            return TransferOfferResponse {
                accepted: false,
                message: "Transfer fee cannot be negative.".to_string(),
                record: None,
            };
        }
        if req.weekly_wage <= 0 {
            return TransferOfferResponse {
                accepted: false,
                message: "Proposed weekly wage must be positive.".to_string(),
                record: None,
            };
        }
        if req.contract_years == 0 || req.contract_years > 5 {
            return TransferOfferResponse {
                accepted: false,
                message: "Contract length must be between 1 and 5 years.".to_string(),
                record: None,
            };
        }

        if player.club_id.as_deref() == Some(buyer.id.as_str()) {
            return TransferOfferResponse {
                accepted: false,
                message: "Player already belongs to your club.".to_string(),
                record: None,
            };
        }
        if player.contract.is_loan {
            return TransferOfferResponse {
                accepted: false,
                message: "This player is currently on loan and cannot be transferred until they return to their parent club.".to_string(),
                record: None,
            };
        }
        if req.is_loan && player.club_id.is_none() {
            return TransferOfferResponse {
                accepted: false,
                message: "Free agents cannot be signed on loan — sign them on a permanent free transfer.".to_string(),
                record: None,
            };
        }

        // Squad registration limit: no club can grow beyond MAX_SQUAD_SIZE senior players
        let buyer_squad_size = self.club_squad(&buyer.id).len();
        if buyer_squad_size >= MAX_SQUAD_SIZE {
            return TransferOfferResponse {
                accepted: false,
                message: format!(
                    "Squad is full ({}/{} registered players). Sell, loan out or release a player first.",
                    buyer_squad_size, MAX_SQUAD_SIZE
                ),
                record: None,
            };
        }

        // Enforce transfer windows for club-to-club deals (free agents remain signable year-round)
        let window = self.transfer_window();
        if player.club_id.is_some() && !window.is_open {
            return TransferOfferResponse {
                accepted: false,
                message: format!(
                    "Transfer window is closed ({}). Only free agents can be registered outside open windows.",
                    window.next_window_hint
                ),
                record: None,
            };
        }

        // Enforce symmetric FFP spending restriction for BOTH User and AI buying clubs
        if req.fee > 0 {
            let buyer_tier = self
                .competitions
                .iter()
                .find(|c| c.id == buyer.league_id)
                .map(|c| c.tier)
                .unwrap_or(1);
            let buyer_wages = self.club_weekly_wage_bill(&buyer.id);
            let ledger_opt = if buyer.id == self.user_club_id {
                Some(self.financial_ledger.as_slice())
            } else {
                None
            };
            if is_club_in_ffp_breach(&buyer, buyer_tier, buyer_wages, ledger_opt) {
                return TransferOfferResponse {
                    accepted: false,
                    message: "Transfer blocked by Financial Fair Play (FFP Breach). Sell players or trim wages before paying transfer fees.".to_string(),
                    record: None,
                };
            }
        }

        // Enforce meaningful financial constraints
        if req.fee > buyer.finances.transfer_budget {
            return TransferOfferResponse {
                accepted: false,
                message: format!(
                    "Insufficient transfer budget (${:.2}M available).",
                    buyer.finances.transfer_budget as f64 / 1_000_000.0
                ),
                record: None,
            };
        }

        let current_wages = self.club_weekly_wage_bill(&buyer.id);
        if current_wages + req.weekly_wage > buyer.finances.wage_budget_weekly + 50_000 {
            return TransferOfferResponse {
                accepted: false,
                message: "Proposed salary exceeds the club's weekly wage budget!".to_string(),
                record: None,
            };
        }

        // Player contract expectation check
        let desired_wage = ((player.current_ability() as f64 / 100.0).powf(3.0) * 16_000.0)
            .max(3_000.0) as i64;
        if req.weekly_wage < (desired_wage * 78 / 100) {
            return TransferOfferResponse {
                accepted: false,
                message: format!(
                    "{} rejected personal terms — they expect around ${}/week.",
                    player.name, desired_wage
                ),
                record: None,
            };
        }

        // Seller evaluation (if player is currently contracted to another club)
        let (from_club_id, from_club_name) = if let Some(seller_id) = &player.club_id {
            if let Some(seller) = self.clubs.get(seller_id).cloned() {
                let seller_squad = self.club_squad(seller_id);
                let (ok, reason) = evaluate_transfer_offer_for_seller(
                    &seller,
                    &seller_squad,
                    &player,
                    req.fee,
                    req.is_loan,
                    year,
                );
                if !ok {
                    return TransferOfferResponse {
                        accepted: false,
                        message: reason,
                        record: None,
                    };
                }
                (Some(seller.id), seller.name)
            } else {
                (None, "Free Agent".to_string())
            }
        } else {
            (None, "Free Agent".to_string())
        };

        // Complete transfer financially and update player club + contract!
        if let Some(b) = self.clubs.get_mut(&buyer.id) {
            b.finances.transfer_budget -= req.fee;
            b.finances.balance -= req.fee;
            b.finances.total_transfer_spent += req.fee;
        }
        if buyer.id == self.user_club_id && req.fee > 0 {
            self.record_user_finance(
                FinanceCategory::TransferFee,
                -req.fee,
                format!(
                    "{} for {} from {}",
                    if req.is_loan { "Loan fee" } else { "Transfer fee" },
                    player.name,
                    from_club_name
                ),
            );
        }
        if let Some(sid) = &from_club_id {
            if let Some(s) = self.clubs.get_mut(sid) {
                s.finances.transfer_budget += req.fee * 75 / 100;
                s.finances.balance += req.fee;
                s.finances.total_transfer_received += req.fee;
            }
            if sid == &self.user_club_id && req.fee > 0 {
                self.record_user_finance(
                    FinanceCategory::TransferFee,
                    req.fee,
                    format!("Sale of {} to {}", player.name, buyer.name),
                );
            }
        }

        // Pick unused shirt number at destination club
        let used_nums: Vec<u8> = self
            .players
            .values()
            .filter(|p| p.club_id.as_deref() == Some(buyer.id.as_str()))
            .map(|p| p.shirt_number)
            .collect();
        let next_shirt = (1..=99).find(|n| !used_nums.contains(n)).unwrap_or(99);

        if let Some(p) = self.players.get_mut(&req.player_id) {
            if req.is_loan {
                p.contract.loan_original_wage = Some(p.contract.weekly_wage);
                p.contract.loan_original_expiry = Some(p.contract.expiry_year);
            } else {
                p.contract.loan_original_wage = None;
                p.contract.loan_original_expiry = None;
            }
            p.club_id = Some(buyer.id.clone());
            p.shirt_number = next_shirt;
            p.seasons_unattached = 0;
            p.transfer_listed = false;
            p.loan_listed = false;
            p.contract.weekly_wage = req.weekly_wage;
            p.contract.expiry_year = year + req.contract_years.clamp(1, 5);
            p.contract.is_loan = req.is_loan;
            p.contract.loan_from_club_id = if req.is_loan { from_club_id.clone() } else { None };
            p.morale = (p.morale + 0.12).min(1.0);
        }

        let record = TransferRecord {
            id: format!("tr_{:04}", self.transfers.len() + 1),
            date: self.current_date.clone(),
            player_id: player.id.clone(),
            player_name: player.name.clone(),
            from_club_id,
            from_club_name: from_club_name.clone(),
            to_club_id: buyer.id.clone(),
            to_club_name: buyer.name.clone(),
            fee: req.fee,
            weekly_wage: req.weekly_wage,
            is_loan: req.is_loan,
        };
        self.transfers.push(record.clone());

        let msg = if req.is_loan {
            format!(
                "{} has joined {} on loan from {}!",
                player.name, buyer.name, from_club_name
            )
        } else if req.fee == 0 {
            format!(
                "{} has signed for {} on a free transfer!",
                player.name, buyer.name
            )
        } else {
            format!(
                "{} has joined {} from {} for ${:.2}M!",
                player.name,
                buyer.name,
                from_club_name,
                req.fee as f64 / 1_000_000.0
            )
        };
        self.news.insert(
            0,
            NewsItem {
                date: self.current_date.clone(),
                headline: format!("Transfer Completed: {}", player.name),
                body: msg.clone(),
            },
        );

        TransferOfferResponse {
            accepted: true,
            message: msg,
            record: Some(record),
        }
    }

    pub fn renew_player_contract(
        &mut self,
        club_id: &str,
        player_id: &str,
        new_weekly_wage: i64,
        contract_years: u32,
    ) -> ContractRenewalResponse {
        let year = self.current_year();
        let Some(club) = self.clubs.get(club_id) else {
            return ContractRenewalResponse {
                accepted: false,
                message: "Club not found.".to_string(),
            };
        };
        let Some(player) = self.players.get(player_id) else {
            return ContractRenewalResponse {
                accepted: false,
                message: "Player not found.".to_string(),
            };
        };
        if player.club_id.as_deref() != Some(club_id) {
            return ContractRenewalResponse {
                accepted: false,
                message: "Player does not belong to this club.".to_string(),
            };
        }
        if player.contract.is_loan {
            return ContractRenewalResponse {
                accepted: false,
                message: "Cannot renew the contract of a player who is currently on loan.".to_string(),
            };
        }
        if new_weekly_wage <= 0 {
            return ContractRenewalResponse {
                accepted: false,
                message: "Proposed weekly wage must be positive.".to_string(),
            };
        }
        if contract_years == 0 || contract_years > 5 {
            return ContractRenewalResponse {
                accepted: false,
                message: "Contract length must be between 1 and 5 years.".to_string(),
            };
        }

        let wage_delta = new_weekly_wage - player.contract.weekly_wage;
        if self.club_weekly_wage_bill(club_id) + wage_delta
            > club.finances.wage_budget_weekly + 50_000
        {
            return ContractRenewalResponse {
                accepted: false,
                message: "Renewal exceeds weekly wage budget.".to_string(),
            };
        }

        // A player wants the market rate for his ability, but accepts a modest cut from his
        // current wage if that is higher (e.g. an ageing player past his peak).
        let market = player.market_wage(year);
        let min_wage = (market * 95 / 100)
            .max(player.contract.weekly_wage * 85 / 100)
            .max(2_500);
        if new_weekly_wage < min_wage {
            return ContractRenewalResponse {
                accepted: false,
                message: format!(
                    "{} declined — demands at least ${}/week.",
                    player.name, min_wage
                ),
            };
        }

        let p_mut = self.players.get_mut(player_id).unwrap();
        p_mut.contract.weekly_wage = new_weekly_wage;
        p_mut.contract.expiry_year = year + contract_years.clamp(1, 5);
        p_mut.morale = (p_mut.morale + 0.10).min(1.0);

        ContractRenewalResponse {
            accepted: true,
            message: format!(
                "{} signed a new contract until {} (${}/week).",
                p_mut.name, p_mut.contract.expiry_year, new_weekly_wage
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ofm_core::{
        AiManagerProfile, ClubFinances, CoachingStaff, RecruitmentPhilosophy, TieBreaker,
    };

    fn make_test_club(id: &str, name: &str, league_id: &str, rep: u32) -> Club {
        Club {
            id: id.to_string(),
            name: name.to_string(),
            short_name: id.chars().take(3).collect::<String>().to_uppercase(),
            country: "Valoria".to_string(),
            league_id: league_id.to_string(),
            primary_color: "#1B4F72".to_string(),
            secondary_color: "#FFFFFF".to_string(),
            stadium_name: format!("{} Park", name),
            stadium_capacity: 25_000,
            supporter_base: 50_000,
            reputation: rep,
            training_facilities: 14,
            youth_facilities: 14,
            finances: ClubFinances {
                balance: 20_000_000,
                wage_budget_weekly: 400_000,
                transfer_budget: 10_000_000,
                season_ticket_revenue: 8_000_000,
                broadcast_revenue: 30_000_000,
                commercial_revenue: 10_000_000,
                total_transfer_spent: 0,
                total_transfer_received: 0,
            },
            board_expectation: BoardExpectation::MidTable,
            staff: CoachingStaff {
                head_coach_rating: 14,
                attacking_coach: 14,
                defensive_coach: 14,
                fitness_coach: 14,
                goalkeeping_coach: 14,
                chief_scout: 14,
                head_of_youth: 14,
            },
            recruitment: RecruitmentPhilosophy {
                target_age_min: 19,
                target_age_max: 29,
                prefer_domestic: false,
                youth_focus: 0.5,
                buy_low_sell_high: false,
            },
            manager: AiManagerProfile {
                name: "Test Boss".to_string(),
                nationality: "Valoria".to_string(),
                age: 45,
                preferred_formation: "4-3-3".to_string(),
                secondary_formation: "4-2-3-1".to_string(),
                mentality_bias: 0,
                pressing_bias: 0,
                directness_bias: 0,
                risk_tolerance: 0.5,
                youth_preference: 0.5,
                adaptability: 0.5,
                tactical_knowledge: 14,
                man_management: 14,
                appointed_matchday: 0,
            },
        }
    }

    #[test]
    fn multi_tier_rollover_promotes_relegates_and_generates_youth() {
        let comp_t1 = Competition {
            id: "t1".to_string(),
            name: "Tier 1".to_string(),
            country: "Valoria".to_string(),
            tier: 1,
            promotion_spots: 0,
            continental_spots: 2,
            relegation_spots: 1,
            tie_breakers: vec![TieBreaker::GoalDifference, TieBreaker::GoalsFor],
            current_season: 2026,
        };
        let comp_t2 = Competition {
            id: "t2".to_string(),
            name: "Tier 2".to_string(),
            country: "Valoria".to_string(),
            tier: 2,
            promotion_spots: 1,
            continental_spots: 0,
            relegation_spots: 0,
            tie_breakers: vec![TieBreaker::GoalDifference, TieBreaker::GoalsFor],
            current_season: 2026,
        };

        let clubs = vec![
            make_test_club("t1_a", "Alpha FC", "t1", 8000),
            make_test_club("t1_b", "Beta FC", "t1", 7200),
            make_test_club("t2_a", "Gamma United", "t2", 6200),
            make_test_club("t2_b", "Delta City", "t2", 5500),
        ];

        // Seed 14 youth players per club so tactics & squads are valid
        let mut rng = DeterministicRng::from_seed(123);
        let mut players = Vec::new();
        for c in &clubs {
            let mut grads = generate_youth_intake_for_club(c, 2026, 14, &[], &mut rng);
            players.append(&mut grads);
        }
        let initial_player_count = players.len();

        let mut world = WorldState::new_with_competitions(
            "Test Pyramid".to_string(),
            "2026-08-08".to_string(),
            vec![comp_t1, comp_t2],
            clubs,
            players,
            "t1_a".to_string(),
            42,
        );

        assert_eq!(world.fixtures.len(), 4); // 2 clubs per tier => 2 matches each
        assert_eq!(world.cup_fixtures.len(), 2); // 4 clubs => Semi-Finals (2 ties)

        // Complete league fixtures deterministically so t1_a wins T1, t1_b is relegated, t2_a wins T2
        for fx in &mut world.fixtures {
            fx.status = FixtureStatus::Completed;
            if fx.home_club_id == "t1_a" || fx.home_club_id == "t2_a" {
                fx.home_goals = Some(2);
                fx.away_goals = Some(0);
            } else {
                fx.home_goals = Some(0);
                fx.away_goals = Some(2);
            }
        }
        // Complete Cup Semi-Finals -> advance to Final -> complete Final
        for fx in &mut world.cup_fixtures {
            fx.status = FixtureStatus::Completed;
            fx.home_goals = Some(2);
            fx.away_goals = Some(1);
        }
        world.progress_cup_if_round_complete();
        assert_eq!(world.cup_fixtures.len(), 3); // 2 Semis + 1 Final
        world.cup_fixtures.last_mut().unwrap().status = FixtureStatus::Completed;
        world.cup_fixtures.last_mut().unwrap().home_goals = Some(1);
        world.cup_fixtures.last_mut().unwrap().away_goals = Some(0);
        world.progress_cup_if_round_complete();
        world.refresh_season_complete_flag();
        assert!(world.season_complete);

        let entry = world.advance_to_next_season().expect("rollover succeeds");
        assert_eq!(entry.season, 2026);
        assert_eq!(entry.tier1_champion, "Alpha FC");
        assert_eq!(entry.tier2_champion, "Gamma United");
        assert_eq!(entry.promoted_clubs, vec!["Gamma United".to_string()]);
        assert_eq!(entry.relegated_clubs, vec!["Beta FC".to_string()]);

        // Verify promotion & relegation took effect in clubs map
        assert_eq!(world.clubs["t2_a"].league_id, "t1");
        assert_eq!(world.clubs["t1_b"].league_id, "t2");
        assert_eq!(world.competition.current_season, 2027);
        assert_eq!(world.season_history.len(), 1);
        assert!(!world.season_complete);
        // 4 clubs * 2 youth graduates = +8 players
        assert_eq!(world.players.len(), initial_player_count + 8);
    }

    /// Plays out a whole season with fixed results: t1_a wins tier 1, t1_b goes down, t2_a goes up.
    fn complete_season_with_fixed_results(world: &mut WorldState) {
        for fx in &mut world.fixtures {
            fx.status = FixtureStatus::Completed;
            let home_wins = fx.home_club_id == "t1_a" || fx.home_club_id == "t2_a";
            fx.home_goals = Some(if home_wins { 2 } else { 0 });
            fx.away_goals = Some(if home_wins { 0 } else { 2 });
        }
        while !world.season_complete {
            for fx in &mut world.cup_fixtures {
                if fx.status != FixtureStatus::Completed {
                    fx.status = FixtureStatus::Completed;
                    fx.home_goals = Some(1);
                    fx.away_goals = Some(0);
                }
            }
            world.progress_cup_if_round_complete();
            world.refresh_season_complete_flag();
        }
    }

    fn two_tier_world() -> WorldState {
        let comp = |id: &str, tier: u8, promotion: u8, relegation: u8| Competition {
            id: id.to_string(),
            name: format!("Tier {tier}"),
            country: "Valoria".to_string(),
            tier,
            promotion_spots: promotion,
            continental_spots: 0,
            relegation_spots: relegation,
            tie_breakers: vec![TieBreaker::GoalDifference, TieBreaker::GoalsFor],
            current_season: 2026,
        };
        let clubs = vec![
            make_test_club("t1_a", "Alpha FC", "t1", 8000),
            make_test_club("t1_b", "Beta FC", "t1", 7200),
            make_test_club("t2_a", "Gamma United", "t2", 6200),
            make_test_club("t2_b", "Delta City", "t2", 5500),
        ];
        let mut rng = DeterministicRng::from_seed(123);
        let mut players = Vec::new();
        for c in &clubs {
            players.append(&mut generate_youth_intake_for_club(c, 2026, 16, &[], &mut rng));
        }
        WorldState::new_with_competitions(
            "Test Pyramid".to_string(),
            "2026-08-08".to_string(),
            vec![comp("t1", 1, 0, 1), comp("t2", 2, 1, 0)],
            clubs,
            players,
            "t1_a".to_string(),
            42,
        )
    }

    #[test]
    fn rollover_fills_vacancies_retires_stale_free_agents_and_reviews_boards() {
        let mut world = two_tier_world();

        // S14: an AI club whose manager was sacked late in the season
        world.job_vacancies.push(JobVacancy {
            club_id: "t2_b".to_string(),
            club_name: "Delta City".to_string(),
            league_name: "Tier 2".to_string(),
            tier: 2,
            club_reputation: 5500,
            league_position: 2,
            board_expectation: "Mid-Table".to_string(),
            transfer_budget: 0,
            opened_date: world.current_date.clone(),
            opened_matchday: 30,
            reason: "Sacked".to_string(),
        });

        // S13: one free agent released this summer, one already unsigned for a season
        let mut ids = world.players.keys().cloned();
        let fresh_fa = ids.next().unwrap();
        let stale_fa = ids.next().unwrap();
        for (pid, seasons) in [(&fresh_fa, 0), (&stale_fa, 1)] {
            let p = world.players.get_mut(pid).unwrap();
            p.club_id = None;
            p.seasons_unattached = seasons;
        }

        // S4: a club in debt and a club with a large cash pile
        world.clubs.get_mut("t1_b").unwrap().finances.balance = -5_000_000;
        world.clubs.get_mut("t2_a").unwrap().finances.balance = 200_000_000;

        complete_season_with_fixed_results(&mut world);
        world.advance_to_next_season().expect("rollover succeeds");

        // S14: the sacked manager is replaced, not silently reinstated
        assert!(world.job_vacancies.is_empty());
        assert_ne!(world.clubs["t2_b"].manager.name, "Test Boss");

        // S13
        assert_eq!(world.players[&fresh_fa].seasons_unattached, 1);
        assert!(!world.players.contains_key(&stale_fa));

        // S15: expectations follow reputation rank in the new leagues
        // t1: Alpha (8000) and promoted Gamma (6650); t2: relegated Beta (6850) and Delta (5500)
        assert_eq!(world.clubs["t2_a"].league_id, "t1");
        assert_eq!(world.clubs["t1_b"].league_id, "t2");
        assert_eq!(world.clubs["t1_a"].board_expectation, BoardExpectation::WinTitle);
        assert_eq!(world.clubs["t2_a"].board_expectation, BoardExpectation::TopHalf);
        assert_eq!(world.clubs["t1_b"].board_expectation, BoardExpectation::WinTitle);
        assert_eq!(world.clubs["t2_b"].board_expectation, BoardExpectation::TopHalf);

        // S4: every club can afford its squad; transfer budgets follow cash
        for cid in ["t1_a", "t1_b", "t2_a", "t2_b"] {
            let c = &world.clubs[cid];
            assert!(c.finances.wage_budget_weekly >= world.club_weekly_wage_bill(cid), "{cid}");
        }
        assert_eq!(world.clubs["t1_b"].finances.transfer_budget, 0);
        assert!(world.clubs["t2_a"].finances.transfer_budget > 10_000_000);
        // ...and the cash-rich AI club reinvested part of its surplus
        assert!(world.clubs["t2_a"].finances.balance < 200_000_000);
    }

    #[test]
    fn expectation_follows_reputation_rank() {
        let labels: Vec<BoardExpectation> = (0..16).map(|r| expectation_for_rank(r, 16)).collect();
        assert_eq!(labels[0], BoardExpectation::WinTitle);
        assert_eq!(labels[3], BoardExpectation::QualifyContinental);
        assert_eq!(labels[6], BoardExpectation::TopHalf);
        assert_eq!(labels[9], BoardExpectation::MidTable);
        assert_eq!(labels[15], BoardExpectation::AvoidRelegation);
        assert_eq!(expectation_for_rank(0, 1), BoardExpectation::WinTitle);
    }

    #[test]
    fn scouting_assignments_and_ffp_budget_reallocation_work() {
        let comp_t1 = Competition {
            id: "t1".to_string(),
            name: "Tier 1".to_string(),
            country: "Valoria".to_string(),
            tier: 1,
            promotion_spots: 0,
            continental_spots: 2,
            relegation_spots: 1,
            tie_breakers: vec![TieBreaker::GoalDifference],
            current_season: 2026,
        };
        let clubs = vec![
            make_test_club("c_user", "User FC", "t1", 7800),
            make_test_club("c_ai", "Rival FC", "t1", 7500),
        ];
        let mut rng = DeterministicRng::from_seed(55);
        let mut players = generate_youth_intake_for_club(&clubs[0], 2026, 15, &[], &mut rng);
        let rival_players = generate_youth_intake_for_club(&clubs[1], 2026, 15, &[], &mut rng);
        let target_id = rival_players[0].id.clone();
        players.extend(rival_players);

        let mut world = WorldState::new_with_competitions(
            "Scouting & FFP Test".to_string(),
            "2026-08-08".to_string(),
            vec![comp_t1],
            clubs,
            players,
            "c_user".to_string(),
            77,
        );

        // 1. Progressive scouting knowledge reaches 100% over weekly ticks
        let initial_k = world.player_scout_knowledge(&target_id);
        assert!(initial_k < 0.5);
        let asg = world.assign_scout(&target_id).expect("assign scout");
        assert!(!asg.completed);
        for _ in 0..4 {
            world.advance_scouting_assignments();
        }
        assert!((world.player_scout_knowledge(&target_id) - 1.0).abs() < 1e-4);
        assert!(world.scouting_assignments[0].completed);

        // 2. Budget reallocation slider shifts funds accurately
        let before = world.user_ffp_report();
        let after = world
            .adjust_budget_allocation(-2_600_000)
            .expect("shift $2.6M to wage budget");
        assert_eq!(after.transfer_budget, before.transfer_budget - 2_600_000);
        assert_eq!(after.wage_budget_weekly, before.wage_budget_weekly + 50_000);
    }

    #[test]
    fn training_medical_and_dynamics_work_deterministically() {
        let comp_t1 = Competition {
            id: "t1".to_string(),
            name: "Tier 1".to_string(),
            country: "Valoria".to_string(),
            tier: 1,
            promotion_spots: 0,
            continental_spots: 2,
            relegation_spots: 1,
            tie_breakers: vec![TieBreaker::GoalDifference],
            current_season: 2026,
        };
        let clubs = vec![
            make_test_club("c_user", "User FC", "t1", 7800),
            make_test_club("c_ai", "Rival FC", "t1", 7500),
        ];
        let mut rng = DeterministicRng::from_seed(88);
        let mut players = generate_youth_intake_for_club(&clubs[0], 2026, 16, &[], &mut rng);
        let first_pid = players[0].id.clone();
        players[0].condition = 0.55; // Fatigued player
        players.extend(generate_youth_intake_for_club(&clubs[1], 2026, 16, &[], &mut rng));

        let mut world = WorldState::new_with_competitions(
            "Training Medical Dynamics Test".to_string(),
            "2026-08-08".to_string(),
            vec![comp_t1],
            clubs,
            players,
            "c_user".to_string(),
            99,
        );

        // 1. High intensity elevates injury risk for fatigued player; resting reduces risk sharply
        world.set_training_schedule(TrainingSchedule {
            team_focus: TeamTrainingFocus::Physical,
            intensity: crate::training::TrainingIntensity::DoubleIntensity,
        });
        let risk_before = world
            .user_medical_reports()
            .into_iter()
            .find(|r| r.player_id == first_pid)
            .unwrap()
            .injury_risk_pct;
        world.set_player_rested(&first_pid, true).unwrap();
        let risk_after = world
            .user_medical_reports()
            .into_iter()
            .find(|r| r.player_id == first_pid)
            .unwrap()
            .injury_risk_pct;
        assert!(risk_after < risk_before, "Resting a fatigued player must cut injury risk");

        // 2. Individual training focus assignment works
        world
            .set_player_training_focus(&first_pid, IndividualFocus::Finishing)
            .unwrap();
        assert_eq!(
            world.player_training_focus.get(&first_pid),
            Some(&IndividualFocus::Finishing)
        );

        // 3. Team meeting lifts morale and activates 4-matchday cooldown
        let dyn_before = world.user_dynamics_report();
        assert!(dyn_before.meeting_available);
        assert_eq!(dyn_before.team_leaders.len(), 3);
        let msg = world.hold_team_meeting(TeamMeetingTone::Rally).unwrap();
        assert!(!msg.is_empty());
        assert!(!world.user_dynamics_report().meeting_available);
        assert!(world.hold_team_meeting(TeamMeetingTone::Praise).is_err());
    }

    #[test]
    fn career_board_awards_jobs_and_media_work_deterministically() {
        let comp_t1 = Competition {
            id: "t1".to_string(),
            name: "Valoria Premier League".to_string(),
            country: "Valoria".to_string(),
            tier: 1,
            promotion_spots: 0,
            continental_spots: 2,
            relegation_spots: 1,
            tie_breakers: vec![TieBreaker::GoalDifference],
            current_season: 2026,
        };
        let mut c_user = make_test_club("c_user", "User FC", "t1", 7800);
        c_user.finances.balance = 12_000_000;
        let c_rival = make_test_club("c_rival", "Rival FC", "t1", 7200);
        let clubs = vec![c_user, c_rival];

        let mut rng = DeterministicRng::from_seed(142);
        let mut players = generate_youth_intake_for_club(&clubs[0], 2026, 16, &[], &mut rng);
        let top_scorer_id = players[0].id.clone();
        players[0].season_stats.appearances = 10;
        players[0].season_stats.goals = 9;
        players[0].season_stats.rating_sum = 78.0;
        players[0].season_stats.rating_count = 10;
        let mut rival_players = generate_youth_intake_for_club(&clubs[1], 2026, 16, &[], &mut rng);
        rival_players[0].season_stats.appearances = 10;
        rival_players[0].season_stats.assists = 7;
        rival_players[0].season_stats.rating_sum = 74.0;
        rival_players[0].season_stats.rating_count = 10;
        players.extend(rival_players);

        let mut world = WorldState::new_with_competitions(
            "Career Test".to_string(),
            "2026-08-08".to_string(),
            vec![comp_t1],
            clubs,
            players,
            "c_user".to_string(),
            777,
        );

        // 1. Board confidence & Board Request (training facilities upgrade)
        let conf = world.user_board_confidence();
        assert!(conf.overall_score >= 55);
        assert!(conf.can_make_request);
        let fac_before = world.clubs["c_user"].training_facilities;
        let req_msg = world
            .make_board_request(BoardRequestKind::UpgradeTrainingFacilities)
            .expect("training upgrade approved");
        assert!(!req_msg.is_empty());
        assert_eq!(world.clubs["c_user"].training_facilities, fac_before + 1);
        assert!(!world.user_board_confidence().can_make_request);

        // 2. Live Season Awards strictly reflect simulated stats
        let live_awards = world.live_season_awards(None);
        assert_eq!(
            live_awards.golden_boot.as_ref().map(|a| a.recipient_id.as_str()),
            Some(top_scorer_id.as_str())
        );
        assert!(!live_awards.team_of_the_season.is_empty());

        // 3. Grounded Press Conference & Assistant Briefing
        let briefing = world.assistant_briefing();
        assert_eq!(briefing.opponent_name, "Rival FC");
        let pack = world.press_conference_pack();
        assert_eq!(pack.questions.len(), 3);
        assert!(!pack.already_completed);
        let outcome = world
            .answer_press_conference(&[PressTone::Assertive, PressTone::Measured, PressTone::Assertive])
            .expect("press conference answered");
        assert!(outcome.morale_delta > 0.0);
        assert!(world.press_conference_pack().already_completed);

        // 4. Job Application to an open vacancy switches active club cleanly
        world.job_vacancies.push(JobVacancy {
            club_id: "c_rival".to_string(),
            club_name: "Rival FC".to_string(),
            league_name: "Valoria Premier League".to_string(),
            tier: 1,
            club_reputation: 7200,
            league_position: 2,
            board_expectation: "Respectable Mid-Table Finish".to_string(),
            transfer_budget: 12_000_000,
            opened_date: "2026-10-01".to_string(),
            opened_matchday: 1,
            reason: "Manager dismissed after poor start".to_string(),
        });
        let hired = world.apply_for_job("c_rival").expect("hired by Rival FC");
        assert!(hired.contains("Rival FC"));
        assert_eq!(world.user_club_id, "c_rival");
        assert_eq!(world.manager_profile.club_history.len(), 2);
    }

    #[test]
    fn transfer_guards_and_budget_precision_prevent_exploits() {
        let comp_t1 = Competition {
            id: "t1".to_string(),
            name: "Tier 1".to_string(),
            country: "Valoria".to_string(),
            tier: 1,
            promotion_spots: 0,
            continental_spots: 2,
            relegation_spots: 1,
            tie_breakers: vec![TieBreaker::GoalDifference],
            current_season: 2026,
        };
        let clubs = vec![
            make_test_club("c_user", "User FC", "t1", 8000),
            make_test_club("c_ai", "Rival FC", "t1", 7200),
        ];
        let mut rng = DeterministicRng::from_seed(321);
        let mut players = generate_youth_intake_for_club(&clubs[0], 2026, 17, &[], &mut rng);
        let rival_players = generate_youth_intake_for_club(&clubs[1], 2026, 17, &[], &mut rng);
        let target_id = rival_players[0].id.clone();
        players.extend(rival_players);

        let mut world = WorldState::new_with_competitions(
            "Guards Test".to_string(),
            "2026-08-08".to_string(),
            vec![comp_t1],
            clubs,
            players,
            "c_user".to_string(),
            321,
        );

        // 1. Negative transfer fee must be rejected
        let neg = world.submit_transfer_offer(TransferOfferRequest {
            buyer_club_id: "c_user".to_string(),
            player_id: target_id.clone(),
            fee: -5_000_000,
            weekly_wage: 20_000,
            contract_years: 3,
            is_loan: false,
        });
        assert!(!neg.accepted, "negative fee must be rejected");

        // 2. Non-multiple-of-52 budget reallocation must preserve exact total annualized money
        let tb_before = world.clubs["c_user"].finances.transfer_budget;
        let wb_before = world.clubs["c_user"].finances.wage_budget_weekly;
        let total_before = tb_before + wb_before * 52;
        world.adjust_budget_allocation(100_000).expect("valid shift");
        let total_after = world.clubs["c_user"].finances.transfer_budget
            + world.clubs["c_user"].finances.wage_budget_weekly * 52;
        assert_eq!(total_before, total_after, "budget shift must be strictly zero-sum");

        // 3. Loaned-in player cannot be renewed by borrowing club or poached by another club
        {
            let p = world.players.get_mut(&target_id).unwrap();
            p.contract.is_loan = true;
            p.contract.loan_from_club_id = Some("c_ai".to_string());
            p.club_id = Some("c_user".to_string());
        }
        let ren = world.renew_player_contract("c_user", &target_id, 25_000, 3);
        assert!(!ren.accepted, "cannot renew contract of a loaned-in player");

        // P7: Manager names are checked by Unicode character count (2..=48), not UTF-8 byte length
        let cyrillic_name = "Александр Владимирович Соколов"; // 30 chars, 58 UTF-8 bytes
        assert!(cyrillic_name.len() > 48 && cyrillic_name.chars().count() <= 48);
        world
            .update_manager_name(cyrillic_name.to_string())
            .expect("30-char Cyrillic manager name must be accepted");
        assert_eq!(world.manager_profile.name, cyrillic_name);
        let too_long: String = "А".repeat(49);
        assert!(world.update_manager_name(too_long).is_err());

        // P9: advance_to_next_season must reject mid-season rollover while user fixtures remain
        assert!(world.next_user_fixture().is_some());
        let mid_err = world.advance_to_next_season();
        assert!(
            mid_err.is_err(),
            "mid-season advance_to_next_season must be rejected"
        );
    }
}
