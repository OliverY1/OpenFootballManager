use crate::development::apply_monthly_development;
use crate::fixtures::{
    cup_round_schedule, generate_cup_round, generate_double_round_robin_with_prefix,
};
use crate::table::compute_league_table;
use crate::transfers::{
    ContractRenewalResponse, TransferOfferRequest, TransferOfferResponse, TransferRecord,
};
use crate::youth::generate_youth_intake_for_club;
use chrono::{Datelike, Duration, NaiveDate};
use ofm_ai::{build_ai_tactics, evaluate_transfer_offer_for_seller, run_ai_in_match_management};
use ofm_analytics::MatchStatsReport;
use ofm_core::{
    BoardExpectation, CareerHistoryEntry, Club, Competition, DeterministicRng, Fixture,
    FixtureStatus, LeagueTableRow, Player, PlayerSeasonStats, SeasonHistoryEntry, TeamSide,
};
use ofm_match::{MatchEngine, MatchResult, TeamMatchSetup};
use ofm_tactics::TeamTactics;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const CUP_COMPETITION_ID: &str = "comp_valoria_cup";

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

        // Generate Valoria FA Cup opening round across all clubs in the pyramid
        let cup_fixtures = Self::build_opening_cup_round(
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

    fn build_opening_cup_round(
        season: u32,
        start_date: &str,
        clubs: &BTreeMap<String, Club>,
        seed: u64,
    ) -> Vec<Fixture> {
        let mut all_club_ids: Vec<String> = clubs.keys().cloned().collect();
        all_club_ids.sort();
        if all_club_ids.len() < 2 {
            return Vec::new();
        }
        // Trim to largest power of two (32, 16, 8, 4, 2) for a clean single-elimination bracket
        let mut bracket_size = 2;
        while bracket_size * 2 <= all_club_ids.len() {
            bracket_size *= 2;
        }
        all_club_ids.truncate(bracket_size);

        let (label, md_slot, date_str) = cup_round_schedule(start_date, bracket_size);
        let mut cup_rng = DeterministicRng::from_seed(
            seed ^ ((season as u64).wrapping_mul(0x517C_C1B7_2722_0A95)) ^ 0xFAC0_0001,
        );
        generate_cup_round(
            CUP_COMPETITION_ID,
            season,
            1,
            label,
            md_slot,
            &date_str,
            &all_club_ids,
            &mut cup_rng,
        )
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

    pub fn current_year(&self) -> u32 {
        self.current_date
            .split('-')
            .next()
            .and_then(|s| s.parse().ok())
            .unwrap_or(self.competition.current_season)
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
                            engine.step_ticks(600);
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
        for _guard in 0..16 {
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
            let batch: Vec<String> = self
                .fixtures
                .iter()
                .chain(self.cup_fixtures.iter())
                .filter(|f| f.status == FixtureStatus::Scheduled && f.date == date)
                .map(|f| f.id.clone())
                .collect();
            if batch.is_empty() {
                break;
            }
            let results = self.simulate_fixtures_parallel(&batch);
            for (fid, res) in results {
                self.apply_match_result(&fid, &res);
            }
            self.progress_cup_if_round_complete();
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

        if latest_ties.len() == 1 {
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
                    if let Some(ru) = self.clubs.get_mut(&runner_up_id) {
                        ru.finances.balance += 1_800_000;
                    }
                    let w_name = self
                        .clubs
                        .get(&winner_id)
                        .map(|c| c.name.clone())
                        .unwrap_or(winner_id);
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

        // Extract advancing winners from the completed round
        let mut winners: Vec<String> = Vec::with_capacity(latest_ties.len());
        for tie in &latest_ties {
            if let Some(wid) = Self::fixture_winner_club_id(tie) {
                winners.push(wid);
            }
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

        let home_att = self.find_fixture(fixture_id).and_then(|fx| {
            self.clubs.get(&fx.home_club_id).map(|hc| {
                let fill = (0.72 + (hc.reputation as f32 / 10_000.0) * 0.25).clamp(0.65, 0.99);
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
        }

        // Gate receipts for home club
        if let Some(hc) = self.clubs.get_mut(&result.home_club_id) {
            let ticket_income = (hc.stadium_capacity as i64) * 32;
            hc.finances.balance += ticket_income;
        }

        // Update individual player season stats and post-match condition/morale
        for (pid, pstats) in &result.stats.players {
            if let Some(player) = self.players.get_mut(pid) {
                player.season_stats.appearances += 1;
                if pstats.minutes_played >= 45 {
                    player.season_stats.starts += 1;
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
                }
                if pstats.red_card {
                    player.season_stats.red_cards += 1;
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
        }

        self.completed_matches.insert(
            fixture_id.to_string(),
            CompletedMatchRecord {
                fixture_id: fixture_id.to_string(),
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
        let cur = NaiveDate::parse_from_str(match_date, "%Y-%m-%d")
            .unwrap_or_else(|_| NaiveDate::from_ymd_opt(2026, 8, 8).unwrap());
        let step_days = if is_cup { 3 } else { 7 };
        let next = cur + Duration::days(step_days);
        let month_changed = next.month() != cur.month();
        self.current_date = next.format("%Y-%m-%d").to_string();
        if !is_cup {
            self.current_matchday = completed_matchday + 1;
        }

        // Weekly finances: pay wages + amortized broadcast/commercial income on league matchdays
        if !is_cup {
            let club_ids: Vec<String> = self.clubs.keys().cloned().collect();
            for cid in &club_ids {
                let wage_bill = self.club_weekly_wage_bill(cid);
                if let Some(club) = self.clubs.get_mut(cid) {
                    let weekly_rev =
                        (club.finances.broadcast_revenue + club.finances.commercial_revenue) / 42;
                    club.finances.balance += weekly_rev - wage_bill;
                }
            }
        }

        // Between-match physical recovery, injury healing, and monthly player development
        let year = self.current_year();
        let mut dev_rng = DeterministicRng::from_seed(
            self.seed ^ ((completed_matchday as u64 + if is_cup { 997 } else { 0 }) * 7919),
        );
        let clubs_snapshot = self.clubs.clone();
        let recovery = if is_cup { 0.16 } else { 0.28 };

        for player in self.players.values_mut() {
            player.condition = (player.condition + recovery).min(1.0);
            if player.injury_days_remaining > 0 {
                player.injury_days_remaining =
                    player.injury_days_remaining.saturating_sub(step_days as u32);
                if player.injury_days_remaining == 0 {
                    player.active_injury = None;
                }
            }
            if month_changed {
                let club_ref = player
                    .club_id
                    .as_deref()
                    .and_then(|id| clubs_snapshot.get(id));
                apply_monthly_development(player, club_ref, year, &mut dev_rng);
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
        if !self.season_complete {
            self.finish_remaining_ai_season_fixtures();
            self.refresh_season_complete_flag();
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
                        club.finances.transfer_budget =
                            (club.finances.transfer_budget as f64 * 0.65).max(3_000_000.0) as i64;
                        club.board_expectation = BoardExpectation::WinTitle;
                    }
                }
                for cid in &promoted_ids {
                    if let Some(club) = self.clubs.get_mut(cid) {
                        club.league_id = tier1_comp.id.clone();
                        club.reputation = (club.reputation + 450).min(9500);
                        club.finances.broadcast_revenue =
                            (club.finances.broadcast_revenue + 22_000_000).max(34_000_000);
                        club.finances.transfer_budget += 12_000_000;
                        club.finances.balance += 15_000_000;
                        club.finances.wage_budget_weekly =
                            (club.finances.wage_budget_weekly as f64 * 1.35) as i64;
                        club.board_expectation = BoardExpectation::AvoidRelegation;
                    }
                }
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

            // Return loans to parent clubs
            if player.contract.is_loan {
                player.club_id = player.contract.loan_from_club_id.take();
                player.contract.is_loan = false;
            }

            // Handle contracts expiring at the end of this season
            if let Some(cid) = player.club_id.clone() {
                if player.contract.expiry_year <= finished_season {
                    let age = player.age_in_year(new_season);
                    let ca = player.current_ability() as f32;
                    let avg = *club_avg_ca.get(&cid).unwrap_or(&100.0);
                    if cid != self.user_club_id && age <= 34 && ca >= avg - 8.0 {
                        // AI club renews valuable squad member
                        player.contract.expiry_year = new_season + if age <= 27 { 3 } else { 2 };
                        player.contract.weekly_wage = (player.contract.weekly_wage * 104 / 100).max(3_000);
                    } else {
                        if cid == self.user_club_id {
                            user_released.push(player.name.clone());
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
        self.cup_fixtures =
            Self::build_opening_cup_round(new_season, &new_start_date, &self.clubs, self.seed);
        self.completed_matches.clear();
        self.current_date = new_start_date.clone();
        self.season_start_date = new_start_date;
        self.current_matchday = 1;
        self.season_complete = false;

        // Refresh AI tactics for every AI club with updated squads
        let club_ids: Vec<String> = self.clubs.keys().cloned().collect();
        for cid in club_ids {
            if cid == self.user_club_id {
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

        if player.club_id.as_deref() == Some(buyer.id.as_str()) {
            return TransferOfferResponse {
                accepted: false,
                message: "Player already belongs to your club.".to_string(),
                record: None,
            };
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
        if let Some(sid) = &from_club_id {
            if let Some(s) = self.clubs.get_mut(sid) {
                s.finances.transfer_budget += req.fee * 75 / 100;
                s.finances.balance += req.fee;
                s.finances.total_transfer_received += req.fee;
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
            p.club_id = Some(buyer.id.clone());
            p.shirt_number = next_shirt;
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

        let wage_delta = new_weekly_wage - player.contract.weekly_wage;
        if self.club_weekly_wage_bill(club_id) + wage_delta
            > club.finances.wage_budget_weekly + 50_000
        {
            return ContractRenewalResponse {
                accepted: false,
                message: "Renewal exceeds weekly wage budget.".to_string(),
            };
        }

        let min_wage = (player.contract.weekly_wage * 95 / 100).max(2_500);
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
}
