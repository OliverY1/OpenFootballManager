use ofm_ai::{build_ai_tactics, run_ai_in_match_management};
use ofm_core::{Player, TeamSide};
use ofm_match::{MatchEngine, TeamMatchSetup};
use ofm_persistence::{
    create_world_from_pack, load_career, load_data_pack, save_career, validate_data_pack,
};
use ofm_tactics::{DefensiveLine, Mentality, PassingDirectness, PressingIntensity, TeamTactics};
use serde::Serialize;
use std::collections::BTreeMap;
use std::env;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

#[derive(Serialize)]
struct MatchSummaryRow {
    seed: u64,
    home_club: String,
    away_club: String,
    home_formation: String,
    away_formation: String,
    home_rep: u32,
    away_rep: u32,
    home_goals: u8,
    away_goals: u8,
    home_xg: f32,
    away_xg: f32,
    home_shots: u32,
    away_shots: u32,
    home_sot: u32,
    away_sot: u32,
    home_poss: f32,
    home_pass_acc: f32,
    away_pass_acc: f32,
    home_avg_pass_len: f32,
    away_avg_pass_len: f32,
    home_corners: u32,
    away_corners: u32,
    home_fouls: u32,
    away_fouls: u32,
    home_yellows: u32,
    away_yellows: u32,
    home_reds: u32,
    away_reds: u32,
    home_offsides: u32,
    away_offsides: u32,
    home_ppda: f32,
    away_ppda: f32,
    home_def_line_x: f32,
    away_def_line_x: f32,
    home_avg_end_stamina: f32,
    away_avg_end_stamina: f32,
    home_detail: TeamDetailStats,
    away_detail: TeamDetailStats,
    home_possession_pct: f32,
    away_possession_pct: f32,
}

/// Per-team event counts that the calibration targets and invariant checks need.
#[derive(Serialize, Clone, Default)]
struct TeamDetailStats {
    passes_attempted: u32,
    interceptions: u32,
    clearances: u32,
    recoveries: u32,
    dribbles_attempted: u32,
    dribbles_won: u32,
    tackles_attempted: u32,
    saves: u32,
    blocks: u32,
}

impl TeamDetailStats {
    fn from_stats(t: &ofm_analytics::TeamMatchStats) -> Self {
        Self {
            passes_attempted: t.passes_attempted,
            interceptions: t.interceptions,
            clearances: t.clearances,
            recoveries: t.recoveries,
            dribbles_attempted: t.dribbles_attempted,
            dribbles_won: t.dribbles_won,
            tackles_attempted: t.tackles_attempted,
            saves: t.saves,
            blocks: t.blocks,
        }
    }
}

/// Averages per team per match, plus counts of matches that break a statistical invariant.
#[derive(Serialize)]
struct DetailSummary {
    passes_per_team: f32,
    interceptions_per_team: f32,
    clearances_per_team: f32,
    recoveries_per_team: f32,
    dribbles_per_team: f32,
    dribble_success_pct: f32,
    tackles_per_team: f32,
    saves_per_team: f32,
    blocks_per_team: f32,
    /// Team performances where saves exceed the opponent's shots on target.
    violations_saves_gt_opp_sot: usize,
    /// Team performances where goals exceed shots on target (possible only with own goals).
    violations_goals_gt_sot: usize,
    violations_dribbles_won_gt_attempted: usize,
    /// Matches whose possession does not add up to 100% (±0.5).
    violations_possession_sum: usize,
}

#[derive(Serialize)]
struct BenchmarkOutput {
    matches_simulated: usize,
    elapsed_ms: u128,
    matches: Vec<MatchSummaryRow>,
}

#[derive(Serialize)]
struct ScorelineEntry {
    scoreline: String,
    count: usize,
    pct: f32,
}

#[derive(Serialize)]
struct FormationFairnessRow {
    formation: String,
    appearances: usize,
    win_pct: f32,
    draw_pct: f32,
    loss_pct: f32,
    goals_for_per_match: f32,
    goals_against_per_match: f32,
}

#[derive(Serialize)]
struct MonteCarloSummary {
    matches_simulated: usize,
    threads_used: usize,
    elapsed_ms: u128,
    matches_per_sec: f32,
    goals_per_match: f32,
    home_goals_per_match: f32,
    away_goals_per_match: f32,
    shots_per_match: f32,
    sot_ratio_pct: f32,
    shot_conversion_pct: f32,
    pass_accuracy_pct: f32,
    corners_per_match: f32,
    fouls_per_match: f32,
    yellows_per_match: f32,
    reds_per_match: f32,
    offsides_per_match: f32,
    home_win_pct: f32,
    draw_rate_pct: f32,
    away_win_pct: f32,
    avg_end_stamina: f32,
    xg_per_match: f32,
    underdog_matches: usize,
    underdog_win_pct: f32,
    underdog_draw_pct: f32,
    top_scorelines: Vec<ScorelineEntry>,
    formation_fairness: Vec<FormationFairnessRow>,
    detail: DetailSummary,
}

#[derive(Serialize)]
struct TacticalExperimentOutput {
    high_press_avg_def_line_x: f32,
    low_block_avg_def_line_x: f32,
    high_press_avg_ppda: f32,
    low_block_avg_ppda: f32,
    high_press_avg_end_stamina: f32,
    low_block_avg_end_stamina: f32,
    short_pass_avg_len: f32,
    direct_pass_avg_len: f32,
    short_pass_acc: f32,
    direct_pass_acc: f32,
    strong_vs_weak_win_rate: f32,
    strong_vs_weak_gd: f32,
}

#[derive(Serialize)]
struct SoakSeasonSnapshot {
    season: u32,
    tier1_champion: String,
    tier2_champion: String,
    cup_winner: String,
    top_scorer: String,
    top_scorer_goals: u32,
    total_players: usize,
    avg_player_age: f32,
    avg_player_ca: f32,
    avg_club_balance: i64,
    clubs_in_negative_balance: usize,
    transfers_completed_cumulative: usize,
    total_club_balance: i64,
    clubs_over_wage_budget: usize,
    free_agents: usize,
    transfers_this_season: usize,
    transfer_fees_this_season: i64,
    total_weekly_wage_bill: i64,
    champion_points: u32,
    last_place_points: u32,
    /// Contracted wages of club players divided by their market wage (1.0 = paid at market rate).
    wage_to_market_ratio: f32,
}

#[derive(Serialize)]
struct SoakReport {
    seasons_simulated: u32,
    elapsed_ms: u128,
    save_ms: u128,
    load_ms: u128,
    persistence_under_500ms: bool,
    seasons: Vec<SoakSeasonSnapshot>,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage:");
        eprintln!("  ofm-cli benchmark [--matches N] [--pack PATH] [--seed SEED] [--summary-only]");
        eprintln!("  ofm-cli tactics-check [--matches N] [--pack PATH]");
        eprintln!("  ofm-cli soak [--seasons N] [--pack PATH] [--seed SEED]");
        eprintln!("  ofm-cli validate-pack [--pack PATH]");
        std::process::exit(1);
    }

    let mut matches_n: usize = 60;
    let mut seasons_n: u32 = 5;
    let mut pack_path = PathBuf::from("data/default_world");
    let mut base_seed: u64 = 10001;
    let mut summary_only = false;

    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--matches" if i + 1 < args.len() => {
                matches_n = args[i + 1].parse().unwrap_or(60);
                i += 2;
            }
            "--seasons" if i + 1 < args.len() => {
                seasons_n = args[i + 1].parse().unwrap_or(5);
                i += 2;
            }
            "--pack" | "--data-dir" if i + 1 < args.len() => {
                pack_path = PathBuf::from(&args[i + 1]);
                i += 2;
            }
            "--seed" if i + 1 < args.len() => {
                base_seed = args[i + 1].parse().unwrap_or(10001);
                i += 2;
            }
            "--summary-only" => {
                summary_only = true;
                i += 1;
            }
            _ => i += 1,
        }
    }

    match args[1].as_str() {
        "benchmark" => run_benchmark(matches_n, &pack_path, base_seed, summary_only),
        "tactics-check" => run_tactics_check(matches_n, &pack_path, base_seed),
        "soak" => run_soak(seasons_n, &pack_path, base_seed),
        "validate-pack" => {
            let report = validate_data_pack(&pack_path);
            println!("{}", serde_json::to_string_pretty(&report).unwrap());
            if !report.valid {
                std::process::exit(1);
            }
        }
        other => {
            eprintln!("Unknown subcommand: {other}");
            std::process::exit(1);
        }
    }
}

fn run_benchmark(matches_n: usize, pack_path: &Path, base_seed: u64, summary_only: bool) {
    let pack = load_data_pack(pack_path).expect("Failed to load world data pack");
    let top_tier_clubs: Vec<_> = pack
        .clubs
        .iter()
        .filter(|c| c.league_id == pack.manifest.competition.id)
        .collect();
    let bench_clubs: Vec<_> = if top_tier_clubs.len() >= 2 {
        top_tier_clubs
    } else {
        pack.clubs.iter().collect()
    };
    let club_count = bench_clubs.len();

    // Pre-index squads once so workers don't scan all players on every match
    let mut club_squads: BTreeMap<String, Vec<Player>> = BTreeMap::new();
    for p in &pack.players {
        if let Some(ref cid) = p.club_id {
            club_squads.entry(cid.clone()).or_default().push(p.clone());
        }
    }

    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .min(matches_n.max(1));
    let start = Instant::now();
    let completed = AtomicUsize::new(0);

    let chunk_size = matches_n.div_ceil(threads);
    let mut all_rows: Vec<(usize, MatchSummaryRow)> = std::thread::scope(|s| {
        let mut handles = Vec::with_capacity(threads);
        for t_idx in 0..threads {
            let begin = t_idx * chunk_size;
            let end = ((t_idx + 1) * chunk_size).min(matches_n);
            if begin >= end {
                continue;
            }
            let clubs_ref = &bench_clubs;
            let squads_ref = &club_squads;
            let done_ref = &completed;
            handles.push(s.spawn(move || {
                let mut local = Vec::with_capacity(end - begin);
                for m in begin..end {
                    let h_idx = (m * 3) % club_count;
                    let mut a_idx = (m * 5 + 1 + (m / club_count)) % club_count;
                    if a_idx == h_idx {
                        a_idx = (a_idx + 1) % club_count;
                    }
                    let hc = clubs_ref[h_idx];
                    let ac = clubs_ref[a_idx];
                    let h_squad = squads_ref.get(&hc.id).cloned().unwrap_or_default();
                    let a_squad = squads_ref.get(&ac.id).cloned().unwrap_or_default();

                    let h_tactics = build_ai_tactics(hc, &h_squad, ac.reputation, true);
                    let a_tactics = build_ai_tactics(ac, &a_squad, hc.reputation, false);
                    let h_form = h_tactics.formation_name.clone();
                    let a_form = a_tactics.formation_name.clone();

                    let seed = base_seed + m as u64;
                    let mut engine = MatchEngine::new(
                        TeamMatchSetup {
                            club_id: hc.id.clone(),
                            club_name: hc.name.clone(),
                            short_name: hc.short_name.clone(),
                            primary_color: hc.primary_color.clone(),
                            secondary_color: hc.secondary_color.clone(),
                            tactics: h_tactics,
                            squad: h_squad,
                        },
                        TeamMatchSetup {
                            club_id: ac.id.clone(),
                            club_name: ac.name.clone(),
                            short_name: ac.short_name.clone(),
                            primary_color: ac.primary_color.clone(),
                            secondary_color: ac.secondary_color.clone(),
                            tactics: a_tactics,
                            squad: a_squad,
                        },
                        seed,
                    );

                    while !engine.is_finished() {
                        engine.step_ticks(600);
                        run_ai_in_match_management(&mut engine, TeamSide::Home, hc);
                        run_ai_in_match_management(&mut engine, TeamSide::Away, ac);
                    }
                    let res = engine.build_result();

                    let h_stams: Vec<f32> = engine.players[0..11]
                        .iter()
                        .filter(|p| !p.is_gk())
                        .map(|p| p.stamina)
                        .collect();
                    let a_stams: Vec<f32> = engine.players[11..22]
                        .iter()
                        .filter(|p| !p.is_gk())
                        .map(|p| p.stamina)
                        .collect();

                    local.push((
                        m,
                        MatchSummaryRow {
                            seed,
                            home_club: hc.short_name.clone(),
                            away_club: ac.short_name.clone(),
                            home_formation: h_form,
                            away_formation: a_form,
                            home_rep: hc.reputation,
                            away_rep: ac.reputation,
                            home_goals: res.home_score,
                            away_goals: res.away_score,
                            home_xg: res.stats.home.xg,
                            away_xg: res.stats.away.xg,
                            home_shots: res.stats.home.shots,
                            away_shots: res.stats.away.shots,
                            home_sot: res.stats.home.shots_on_target,
                            away_sot: res.stats.away.shots_on_target,
                            home_poss: res.stats.home.possession_pct,
                            home_pass_acc: res.stats.home.pass_accuracy_pct,
                            away_pass_acc: res.stats.away.pass_accuracy_pct,
                            home_avg_pass_len: res.stats.home.avg_pass_length,
                            away_avg_pass_len: res.stats.away.avg_pass_length,
                            home_corners: res.stats.home.corners,
                            away_corners: res.stats.away.corners,
                            home_fouls: res.stats.home.fouls,
                            away_fouls: res.stats.away.fouls,
                            home_yellows: res.stats.home.yellow_cards,
                            away_yellows: res.stats.away.yellow_cards,
                            home_reds: res.stats.home.red_cards,
                            away_reds: res.stats.away.red_cards,
                            home_offsides: res.stats.home.offsides,
                            away_offsides: res.stats.away.offsides,
                            home_ppda: res.stats.home.ppda,
                            away_ppda: res.stats.away.ppda,
                            home_def_line_x: res.stats.home.avg_defensive_line_x,
                            away_def_line_x: res.stats.away.avg_defensive_line_x,
                            home_avg_end_stamina: h_stams.iter().sum::<f32>()
                                / h_stams.len().max(1) as f32,
                            away_avg_end_stamina: a_stams.iter().sum::<f32>()
                                / a_stams.len().max(1) as f32,
                            home_detail: TeamDetailStats::from_stats(&res.stats.home),
                            away_detail: TeamDetailStats::from_stats(&res.stats.away),
                            home_possession_pct: res.stats.home.possession_pct,
                            away_possession_pct: res.stats.away.possession_pct,
                        },
                    ));

                    let prev = done_ref.fetch_add(1, Ordering::Relaxed) + 1;
                    if matches_n >= 1000 && prev.is_multiple_of(1000) {
                        eprintln!(
                            "[ofm-cli] Simulated {}/{} matches ({:.1}s elapsed)...",
                            prev,
                            matches_n,
                            start.elapsed().as_secs_f32()
                        );
                    }
                }
                local
            }));
        }
        let mut combined = Vec::with_capacity(matches_n);
        for h in handles {
            combined.extend(h.join().expect("Benchmark worker panicked"));
        }
        combined
    });

    all_rows.sort_by_key(|(idx, _)| *idx);
    let rows: Vec<MatchSummaryRow> = all_rows.into_iter().map(|(_, r)| r).collect();
    let elapsed_ms = start.elapsed().as_millis();

    if !summary_only {
        let output = BenchmarkOutput {
            matches_simulated: rows.len(),
            elapsed_ms,
            matches: rows,
        };
        println!("{}", serde_json::to_string(&output).unwrap());
        return;
    }

    // Build rich Monte Carlo summary report
    let n = rows.len().max(1) as f64;
    let total_home_goals: u64 = rows.iter().map(|r| r.home_goals as u64).sum();
    let total_away_goals: u64 = rows.iter().map(|r| r.away_goals as u64).sum();
    let total_goals = total_home_goals + total_away_goals;
    let total_shots: u64 = rows.iter().map(|r| (r.home_shots + r.away_shots) as u64).sum();
    let total_sot: u64 = rows.iter().map(|r| (r.home_sot + r.away_sot) as u64).sum();
    let total_corners: u64 = rows.iter().map(|r| (r.home_corners + r.away_corners) as u64).sum();
    let total_fouls: u64 = rows.iter().map(|r| (r.home_fouls + r.away_fouls) as u64).sum();
    let total_yellows: u64 = rows.iter().map(|r| (r.home_yellows + r.away_yellows) as u64).sum();
    let total_reds: u64 = rows.iter().map(|r| (r.home_reds + r.away_reds) as u64).sum();
    let total_offsides: u64 = rows.iter().map(|r| (r.home_offsides + r.away_offsides) as u64).sum();
    let pass_acc_sum: f64 = rows
        .iter()
        .map(|r| (r.home_pass_acc as f64 + r.away_pass_acc as f64) * 0.5)
        .sum();
    let stam_sum: f64 = rows
        .iter()
        .map(|r| (r.home_avg_end_stamina as f64 + r.away_avg_end_stamina as f64) * 0.5)
        .sum();
    let xg_sum: f64 = rows.iter().map(|r| (r.home_xg + r.away_xg) as f64).sum();

    let home_wins = rows.iter().filter(|r| r.home_goals > r.away_goals).count();
    let draws = rows.iter().filter(|r| r.home_goals == r.away_goals).count();
    let away_wins = rows.iter().filter(|r| r.home_goals < r.away_goals).count();

    // Big underdog upset tracking (reputation gap >= 1200)
    let mut underdog_matches = 0_usize;
    let mut underdog_wins = 0_usize;
    let mut underdog_draws = 0_usize;
    for r in &rows {
        let rep_diff = r.home_rep as i64 - r.away_rep as i64;
        if rep_diff.abs() >= 1200 {
            underdog_matches += 1;
            let dog_is_home = rep_diff < 0;
            if r.home_goals == r.away_goals {
                underdog_draws += 1;
            } else if (dog_is_home && r.home_goals > r.away_goals)
                || (!dog_is_home && r.away_goals > r.home_goals)
            {
                underdog_wins += 1;
            }
        }
    }

    // Scoreline frequency histogram
    let mut score_counts: BTreeMap<String, usize> = BTreeMap::new();
    for r in &rows {
        let key = format!("{}-{}", r.home_goals, r.away_goals);
        *score_counts.entry(key).or_insert(0) += 1;
    }
    let mut score_vec: Vec<(String, usize)> = score_counts.into_iter().collect();
    score_vec.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let top_scorelines: Vec<ScorelineEntry> = score_vec
        .into_iter()
        .take(14)
        .map(|(scoreline, count)| ScorelineEntry {
            scoreline,
            count,
            pct: (count as f64 / n * 100.0) as f32,
        })
        .collect();

    // Formation fairness matrix
    let mut form_acc: BTreeMap<String, (usize, usize, usize, usize, u64, u64)> = BTreeMap::new();
    for r in &rows {
        let h_entry = form_acc.entry(r.home_formation.clone()).or_default();
        h_entry.0 += 1;
        if r.home_goals > r.away_goals {
            h_entry.1 += 1;
        } else if r.home_goals == r.away_goals {
            h_entry.2 += 1;
        } else {
            h_entry.3 += 1;
        }
        h_entry.4 += r.home_goals as u64;
        h_entry.5 += r.away_goals as u64;

        let a_entry = form_acc.entry(r.away_formation.clone()).or_default();
        a_entry.0 += 1;
        if r.away_goals > r.home_goals {
            a_entry.1 += 1;
        } else if r.away_goals == r.home_goals {
            a_entry.2 += 1;
        } else {
            a_entry.3 += 1;
        }
        a_entry.4 += r.away_goals as u64;
        a_entry.5 += r.home_goals as u64;
    }
    let formation_fairness: Vec<FormationFairnessRow> = form_acc
        .into_iter()
        .map(|(formation, (app, w, d, l, gf, ga))| {
            let af = app.max(1) as f64;
            FormationFairnessRow {
                formation,
                appearances: app,
                win_pct: (w as f64 / af * 100.0) as f32,
                draw_pct: (d as f64 / af * 100.0) as f32,
                loss_pct: (l as f64 / af * 100.0) as f32,
                goals_for_per_match: (gf as f64 / af) as f32,
                goals_against_per_match: (ga as f64 / af) as f32,
            }
        })
        .collect();

    let summary = MonteCarloSummary {
        matches_simulated: rows.len(),
        threads_used: threads,
        elapsed_ms,
        matches_per_sec: (rows.len() as f64 / (elapsed_ms.max(1) as f64 / 1000.0)) as f32,
        goals_per_match: (total_goals as f64 / n) as f32,
        home_goals_per_match: (total_home_goals as f64 / n) as f32,
        away_goals_per_match: (total_away_goals as f64 / n) as f32,
        shots_per_match: (total_shots as f64 / n) as f32,
        sot_ratio_pct: (total_sot as f64 / total_shots.max(1) as f64 * 100.0) as f32,
        shot_conversion_pct: (total_goals as f64 / total_shots.max(1) as f64 * 100.0) as f32,
        pass_accuracy_pct: (pass_acc_sum / n) as f32,
        corners_per_match: (total_corners as f64 / n) as f32,
        fouls_per_match: (total_fouls as f64 / n) as f32,
        yellows_per_match: (total_yellows as f64 / n) as f32,
        reds_per_match: (total_reds as f64 / n) as f32,
        offsides_per_match: (total_offsides as f64 / n) as f32,
        home_win_pct: (home_wins as f64 / n * 100.0) as f32,
        draw_rate_pct: (draws as f64 / n * 100.0) as f32,
        away_win_pct: (away_wins as f64 / n * 100.0) as f32,
        avg_end_stamina: (stam_sum / n) as f32,
        xg_per_match: (xg_sum / n) as f32,
        underdog_matches,
        underdog_win_pct: if underdog_matches > 0 {
            (underdog_wins as f64 / underdog_matches as f64 * 100.0) as f32
        } else {
            0.0
        },
        underdog_draw_pct: if underdog_matches > 0 {
            (underdog_draws as f64 / underdog_matches as f64 * 100.0) as f32
        } else {
            0.0
        },
        top_scorelines,
        formation_fairness,
        detail: summarize_detail(&rows),
    };
    println!("{}", serde_json::to_string_pretty(&summary).unwrap());
}

fn summarize_detail(rows: &[MatchSummaryRow]) -> DetailSummary {
    let teams = (rows.len() * 2).max(1) as f32;
    let sum = |f: &dyn Fn(&TeamDetailStats) -> u32| -> f32 {
        rows.iter().map(|r| (f(&r.home_detail) + f(&r.away_detail)) as f32).sum::<f32>()
    };
    let dribbles = sum(&|d| d.dribbles_attempted);
    let mut v_saves = 0;
    let mut v_goals = 0;
    let mut v_dribbles = 0;
    let mut v_poss = 0;
    for r in rows {
        let sides = [
            (&r.home_detail, r.home_goals as u32, r.home_sot, r.away_sot),
            (&r.away_detail, r.away_goals as u32, r.away_sot, r.home_sot),
        ];
        for (d, goals, sot, opp_sot) in sides {
            if d.saves > opp_sot {
                v_saves += 1;
            }
            if goals > sot {
                v_goals += 1;
            }
            if d.dribbles_won > d.dribbles_attempted {
                v_dribbles += 1;
            }
        }
        if (r.home_possession_pct + r.away_possession_pct - 100.0).abs() > 0.5 {
            v_poss += 1;
        }
    }
    DetailSummary {
        passes_per_team: sum(&|d| d.passes_attempted) / teams,
        interceptions_per_team: sum(&|d| d.interceptions) / teams,
        clearances_per_team: sum(&|d| d.clearances) / teams,
        recoveries_per_team: sum(&|d| d.recoveries) / teams,
        dribbles_per_team: dribbles / teams,
        dribble_success_pct: sum(&|d| d.dribbles_won) / dribbles.max(1.0) * 100.0,
        tackles_per_team: sum(&|d| d.tackles_attempted) / teams,
        saves_per_team: sum(&|d| d.saves) / teams,
        blocks_per_team: sum(&|d| d.blocks) / teams,
        violations_saves_gt_opp_sot: v_saves,
        violations_goals_gt_sot: v_goals,
        violations_dribbles_won_gt_attempted: v_dribbles,
        violations_possession_sum: v_poss,
    }
}

fn run_soak(seasons_n: u32, pack_path: &Path, base_seed: u64) {
    let start = Instant::now();
    let pack = load_data_pack(pack_path).expect("Failed to load world pack");
    let first_club = pack.clubs[0].id.clone();
    let mut world = create_world_from_pack(pack_path, &first_club, base_seed)
        .expect("Failed to create career world");

    let mut snapshots = Vec::new();
    let mut transfers_seen = 0usize;
    for s_idx in 0..seasons_n {
        let season_num = world.competition.current_season;
        eprintln!("[ofm-cli] Soak testing Season {} ({}/{})...", season_num, s_idx + 1, seasons_n);
        world.simulate_rest_of_season();
        let top_table = world.league_table();
        let champion_points = top_table.first().map(|r| r.points).unwrap_or(0);
        let last_place_points = top_table.last().map(|r| r.points).unwrap_or(0);
        let summary = world
            .advance_to_next_season()
            .expect("Season simulation & rollover failed during soak test");

        let year = world.current_year();
        let total_players = world.players.len();
        let avg_age = world
            .players
            .values()
            .map(|p| p.age_in_year(year) as f32)
            .sum::<f32>()
            / total_players.max(1) as f32;
        let avg_ca = world
            .players
            .values()
            .map(|p| p.current_ability() as f32)
            .sum::<f32>()
            / total_players.max(1) as f32;
        let avg_bal = world
            .clubs
            .values()
            .map(|c| c.finances.balance)
            .sum::<i64>()
            / world.clubs.len().max(1) as i64;
        let neg_clubs = world
            .clubs
            .values()
            .filter(|c| c.finances.balance < 0)
            .count();

        let new_transfers = &world.transfers[transfers_seen.min(world.transfers.len())..];
        let transfers_this_season = new_transfers.len();
        let transfer_fees_this_season: i64 = new_transfers.iter().map(|t| t.fee).sum();
        transfers_seen = world.transfers.len();
        let club_ids: Vec<String> = world.clubs.keys().cloned().collect();
        let clubs_over_wage_budget = club_ids
            .iter()
            .filter(|cid| {
                world.club_weekly_wage_bill(cid) > world.clubs[cid.as_str()].finances.wage_budget_weekly
            })
            .count();

        snapshots.push(SoakSeasonSnapshot {
            season: summary.season,
            tier1_champion: summary.tier1_champion,
            tier2_champion: summary.tier2_champion,
            cup_winner: summary.cup_winner,
            top_scorer: summary.top_scorer_name,
            top_scorer_goals: summary.top_scorer_goals,
            total_players,
            avg_player_age: avg_age,
            avg_player_ca: avg_ca,
            avg_club_balance: avg_bal,
            clubs_in_negative_balance: neg_clubs,
            transfers_completed_cumulative: world.transfers.len(),
            total_club_balance: world.clubs.values().map(|c| c.finances.balance).sum(),
            clubs_over_wage_budget,
            free_agents: world.players.values().filter(|p| p.club_id.is_none()).count(),
            transfers_this_season,
            transfer_fees_this_season,
            total_weekly_wage_bill: club_ids.iter().map(|c| world.club_weekly_wage_bill(c)).sum(),
            champion_points,
            last_place_points,
            wage_to_market_ratio: {
                let (paid, market) = world
                    .players
                    .values()
                    .filter(|p| p.club_id.is_some())
                    .fold((0i64, 0i64), |(a, b), p| (a + p.contract.weekly_wage, b + p.market_wage(year)));
                paid as f32 / market.max(1) as f32
            },
        });
    }

    if std::env::var("OFM_SOAK_DEBUG").is_ok() {
        let comps = world.all_competitions();
        for c in world.clubs.values() {
            let tier = comps.iter().find(|x| x.id == c.league_id).map(|x| x.tier).unwrap_or(0);
            let squad = world.club_squad(&c.id);
            let top = squad.iter().map(|p| p.current_ability()).max().unwrap_or(0);
            eprintln!("DBG {} t{} rep {} bal {:.1}M wage {:.2}M/wk wb {:.2}M rev {:.1}M fac {}/{} n {} top {}",
                c.id, tier, c.reputation, c.finances.balance as f64/1e6,
                world.club_weekly_wage_bill(&c.id) as f64/1e6, c.finances.wage_budget_weekly as f64/1e6,
                (c.finances.broadcast_revenue + c.finances.commercial_revenue + c.finances.season_ticket_revenue) as f64/1e6,
                c.training_facilities, c.youth_facilities, squad.len(), top);
        }
        let mut cas: Vec<u8> = world.players.values().map(|p| p.current_ability()).collect();
        cas.sort_unstable();
        let q = |f: f64| cas[((cas.len() - 1) as f64 * f) as usize];
        eprintln!("DBG CA p50 {} p90 {} p99 {} max {}", q(0.5), q(0.9), q(0.99), q(1.0));
    }

    // Verify fast SQLite persistence round-trip (< 500ms gate)
    let tmp_dir = std::env::temp_dir().join(format!("ofm_soak_{}", std::process::id()));
    let t_save = Instant::now();
    save_career(&tmp_dir, "soak_check", &world).expect("Soak SQLite save failed");
    let save_ms = t_save.elapsed().as_millis();

    let t_load = Instant::now();
    let reloaded = load_career(&tmp_dir, "soak_check").expect("Soak SQLite load failed");
    let load_ms = t_load.elapsed().as_millis();
    assert_eq!(reloaded.season_history.len(), seasons_n as usize);
    let _ = std::fs::remove_dir_all(&tmp_dir);

    let report = SoakReport {
        seasons_simulated: seasons_n,
        elapsed_ms: start.elapsed().as_millis(),
        save_ms,
        load_ms,
        persistence_under_500ms: save_ms < 500 && load_ms < 500,
        seasons: snapshots,
    };
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}

fn run_tactics_check(matches_n: usize, pack_path: &Path, base_seed: u64) {
    let pack = load_data_pack(pack_path).expect("Failed to load pack");
    let strong = &pack.clubs[0];
    let mid_a = &pack.clubs[6];
    let mid_b = &pack.clubs[7];
    let weak = &pack.clubs[15];

    let squad_of = |cid: &str| -> Vec<_> {
        pack.players
            .iter()
            .filter(|p| p.club_id.as_deref() == Some(cid))
            .cloned()
            .collect()
    };

    let n = matches_n.max(10);

    let mut hp_line = 0.0_f32;
    let mut lb_line = 0.0_f32;
    let mut hp_ppda = 0.0_f32;
    let mut lb_ppda = 0.0_f32;
    let mut hp_stam = 0.0_f32;
    let mut lb_stam = 0.0_f32;
    let mut short_len = 0.0_f32;
    let mut direct_len = 0.0_f32;
    let mut short_acc = 0.0_f32;
    let mut direct_acc = 0.0_f32;

    let sq_a = squad_of(&mid_a.id);
    let sq_b = squad_of(&mid_b.id);

    for m in 0..n {
        let mut t_high = TeamTactics::from_formation("4-3-3");
        t_high.instructions.mentality = Mentality::Attacking;
        t_high.instructions.defensive_line = DefensiveLine::VeryHigh;
        t_high.instructions.pressing_intensity = PressingIntensity::Gegenpress;
        t_high.instructions.passing_directness = PassingDirectness::Short;
        t_high.auto_pick_lineup(&sq_a);

        let mut t_low = TeamTactics::from_formation("5-3-2");
        t_low.instructions.mentality = Mentality::Defensive;
        t_low.instructions.defensive_line = DefensiveLine::VeryLow;
        t_low.instructions.pressing_intensity = PressingIntensity::LowBlock;
        t_low.instructions.passing_directness = PassingDirectness::Direct;
        t_low.instructions.counter_attack = true;
        t_low.auto_pick_lineup(&sq_b);

        let mut engine = MatchEngine::new(
            TeamMatchSetup {
                club_id: mid_a.id.clone(),
                club_name: mid_a.name.clone(),
                short_name: mid_a.short_name.clone(),
                primary_color: mid_a.primary_color.clone(),
                secondary_color: mid_a.secondary_color.clone(),
                tactics: t_high,
                squad: sq_a.clone(),
            },
            TeamMatchSetup {
                club_id: mid_b.id.clone(),
                club_name: mid_b.name.clone(),
                short_name: mid_b.short_name.clone(),
                primary_color: mid_b.primary_color.clone(),
                secondary_color: mid_b.secondary_color.clone(),
                tactics: t_low,
                squad: sq_b.clone(),
            },
            base_seed + m as u64,
        );
        let res = engine.run_to_completion();
        hp_line += res.stats.home.avg_defensive_line_x;
        lb_line += res.stats.away.avg_defensive_line_x;
        hp_ppda += res.stats.home.ppda;
        lb_ppda += res.stats.away.ppda;
        short_len += res.stats.home.avg_pass_length;
        direct_len += res.stats.away.avg_pass_length;
        short_acc += res.stats.home.pass_accuracy_pct;
        direct_acc += res.stats.away.pass_accuracy_pct;
        hp_stam += engine.players[1..11].iter().map(|p| p.stamina).sum::<f32>() / 10.0;
        lb_stam += engine.players[12..22].iter().map(|p| p.stamina).sum::<f32>() / 10.0;
    }

    let sq_strong = squad_of(&strong.id);
    let sq_weak = squad_of(&weak.id);
    let mut strong_wins = 0_u32;
    let mut strong_gd_sum = 0_i32;

    for m in 0..n {
        let mut t_s = TeamTactics::from_formation("4-3-3");
        t_s.auto_pick_lineup(&sq_strong);
        let mut t_w = TeamTactics::from_formation("4-3-3");
        t_w.auto_pick_lineup(&sq_weak);

        let strong_is_home = m % 2 == 0;
        let setup_s = TeamMatchSetup {
            club_id: strong.id.clone(),
            club_name: strong.name.clone(),
            short_name: strong.short_name.clone(),
            primary_color: strong.primary_color.clone(),
            secondary_color: strong.secondary_color.clone(),
            tactics: t_s,
            squad: sq_strong.clone(),
        };
        let setup_w = TeamMatchSetup {
            club_id: weak.id.clone(),
            club_name: weak.name.clone(),
            short_name: weak.short_name.clone(),
            primary_color: weak.primary_color.clone(),
            secondary_color: weak.secondary_color.clone(),
            tactics: t_w,
            squad: sq_weak.clone(),
        };

        let mut engine = if strong_is_home {
            MatchEngine::new(setup_s, setup_w, base_seed + 5000 + m as u64)
        } else {
            MatchEngine::new(setup_w, setup_s, base_seed + 5000 + m as u64)
        };
        let res = engine.run_to_completion();
        let (sg, wg) = if strong_is_home {
            (res.home_score, res.away_score)
        } else {
            (res.away_score, res.home_score)
        };
        if sg > wg {
            strong_wins += 1;
        }
        strong_gd_sum += sg as i32 - wg as i32;
    }

    let nf = n as f32;
    let out = TacticalExperimentOutput {
        high_press_avg_def_line_x: hp_line / nf,
        low_block_avg_def_line_x: lb_line / nf,
        high_press_avg_ppda: hp_ppda / nf,
        low_block_avg_ppda: lb_ppda / nf,
        high_press_avg_end_stamina: hp_stam / nf,
        low_block_avg_end_stamina: lb_stam / nf,
        short_pass_avg_len: short_len / nf,
        direct_pass_avg_len: direct_len / nf,
        short_pass_acc: short_acc / nf,
        direct_pass_acc: direct_acc / nf,
        strong_vs_weak_win_rate: strong_wins as f32 / nf,
        strong_vs_weak_gd: strong_gd_sum as f32 / nf,
    };
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
}
