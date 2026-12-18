use ofm_ai::{build_ai_tactics, run_ai_in_match_management};
use ofm_core::{TeamSide};
use ofm_match::{MatchEngine, TeamMatchSetup};
use ofm_persistence::load_data_pack;
use ofm_tactics::{DefensiveLine, Mentality, PassingDirectness, PressingIntensity, TeamTactics};
use serde::Serialize;
use std::env;
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Serialize)]
struct MatchSummaryRow {
    seed: u64,
    home_club: String,
    away_club: String,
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
}

#[derive(Serialize)]
struct BenchmarkOutput {
    matches_simulated: usize,
    elapsed_ms: u128,
    matches: Vec<MatchSummaryRow>,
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

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage:");
        eprintln!("  ofm-cli benchmark [--matches N] [--pack PATH] [--seed SEED]");
        eprintln!("  ofm-cli tactics-check [--matches N] [--pack PATH]");
        std::process::exit(1);
    }

    let mut matches_n: usize = 60;
    let mut pack_path = PathBuf::from("data/default_world");
    let mut base_seed: u64 = 10001;

    let mut i = 2;
    while i < args.len() {
        match args[i].as_str() {
            "--matches" if i + 1 < args.len() => {
                matches_n = args[i + 1].parse().unwrap_or(60);
                i += 2;
            }
            "--pack" if i + 1 < args.len() => {
                pack_path = PathBuf::from(&args[i + 1]);
                i += 2;
            }
            "--seed" if i + 1 < args.len() => {
                base_seed = args[i + 1].parse().unwrap_or(10001);
                i += 2;
            }
            _ => i += 1,
        }
    }

    match args[1].as_str() {
        "benchmark" => run_benchmark(matches_n, &pack_path, base_seed),
        "tactics-check" => run_tactics_check(matches_n, &pack_path, base_seed),
        other => {
            eprintln!("Unknown subcommand: {other}");
            std::process::exit(1);
        }
    }
}

fn run_benchmark(matches_n: usize, pack_path: &Path, base_seed: u64) {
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
    let start = Instant::now();
    let mut rows = Vec::with_capacity(matches_n);

    for m in 0..matches_n {
        let h_idx = (m * 3) % club_count;
        let mut a_idx = (m * 5 + 1 + (m / club_count)) % club_count;
        if a_idx == h_idx {
            a_idx = (a_idx + 1) % club_count;
        }
        let hc = bench_clubs[h_idx];
        let ac = bench_clubs[a_idx];
        let h_squad: Vec<_> = pack
            .players
            .iter()
            .filter(|p| p.club_id.as_deref() == Some(hc.id.as_str()))
            .cloned()
            .collect();
        let a_squad: Vec<_> = pack
            .players
            .iter()
            .filter(|p| p.club_id.as_deref() == Some(ac.id.as_str()))
            .cloned()
            .collect();

        let h_tactics = build_ai_tactics(hc, &h_squad, ac.reputation, true);
        let a_tactics = build_ai_tactics(ac, &a_squad, hc.reputation, false);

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

        rows.push(MatchSummaryRow {
            seed,
            home_club: hc.short_name.clone(),
            away_club: ac.short_name.clone(),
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
            home_avg_end_stamina: h_stams.iter().sum::<f32>() / h_stams.len().max(1) as f32,
            away_avg_end_stamina: a_stams.iter().sum::<f32>() / a_stams.len().max(1) as f32,
        });
    }

    let output = BenchmarkOutput {
        matches_simulated: rows.len(),
        elapsed_ms: start.elapsed().as_millis(),
        matches: rows,
    };
    println!("{}", serde_json::to_string(&output).unwrap());
}

fn run_tactics_check(matches_n: usize, pack_path: &Path, base_seed: u64) {
    let pack = load_data_pack(pack_path).expect("Failed to load pack");
    let strong = &pack.clubs[0]; // FC Nordhaven (top tier)
    let mid_a = &pack.clubs[6];
    let mid_b = &pack.clubs[7];
    let weak = &pack.clubs[15]; // Kestrel Thistle (bottom tier)

    let squad_of = |cid: &str| -> Vec<_> {
        pack.players
            .iter()
            .filter(|p| p.club_id.as_deref() == Some(cid))
            .cloned()
            .collect()
    };

    let n = matches_n.max(10);

    // Experiment 1: High Press + High Line + Short Passing vs Low Block + Low Line + Direct Passing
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

    // Experiment 2: Attribute impact — Strong club vs Weak club (neutral tactics, alternating venues)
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
