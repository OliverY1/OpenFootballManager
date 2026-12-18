use chrono::{Duration, NaiveDate};
use ofm_core::{DeterministicRng, Fixture, FixtureStatus};

/// Generates a balanced double round-robin league schedule using the Berger circle method.
/// Guarantees every club plays every other club once at home and once away.
pub fn generate_double_round_robin(
    competition_id: &str,
    club_ids: &[String],
    start_date_str: &str,
) -> Vec<Fixture> {
    generate_double_round_robin_with_prefix(competition_id, "fx", club_ids, start_date_str)
}

const BYE_SLOT: &str = "__OFM_BYE__";

/// Same as `generate_double_round_robin`, with a custom fixture ID prefix so multiple tiers
/// in the same pyramid never collide on fixture IDs.
///
/// Uses a canonical Berger table so home/away venues properly alternate (no club ever plays
/// more than 2 consecutive home or away fixtures across the full season) and supports odd
/// club counts by assigning a bye slot each round.
/// The second half mirrors the first with its rounds rotated by one; see below.
pub fn generate_double_round_robin_with_prefix(
    competition_id: &str,
    id_prefix: &str,
    club_ids: &[String],
    start_date_str: &str,
) -> Vec<Fixture> {
    if club_ids.len() < 2 {
        return Vec::new();
    }
    let start_date = NaiveDate::parse_from_str(start_date_str, "%Y-%m-%d")
        .unwrap_or_else(|_| NaiveDate::from_ymd_opt(2026, 8, 8).unwrap());

    let mut teams: Vec<String> = club_ids.to_vec();
    if !teams.len().is_multiple_of(2) {
        teams.push(BYE_SLOT.to_string());
    }

    let n = teams.len();
    let half = n / 2;
    let first_leg_rounds = n - 1;
    let mut fixtures = Vec::with_capacity(club_ids.len() * (club_ids.len() - 1));
    let mut fx_counter = 1_u32;

    // First half of season using canonical Berger table pairings:
    // Pivot team (index n - 1) alternates home/away each round, and remaining pairs
    // shift by `half` mod (n - 1), guaranteeing <= 2 consecutive home or away games.
    for round in 0..first_leg_rounds {
        let matchday = (round + 1) as u32;
        let date = start_date + Duration::days((round as i64) * 7);
        let date_str = date.format("%Y-%m-%d").to_string();
        let s = (round * half) % first_leg_rounds;

        for k in 0..half {
            let (home, away) = if k == 0 {
                if round.is_multiple_of(2) {
                    (&teams[s], &teams[n - 1])
                } else {
                    (&teams[n - 1], &teams[s])
                }
            } else {
                let a = (s + k) % first_leg_rounds;
                let b = (s + first_leg_rounds - k) % first_leg_rounds;
                (&teams[a], &teams[b])
            };

            if home == BYE_SLOT || away == BYE_SLOT {
                continue;
            }

            fixtures.push(Fixture {
                id: format!("{}_{:04}", id_prefix, fx_counter),
                competition_id: competition_id.to_string(),
                matchday,
                date: date_str.clone(),
                home_club_id: home.clone(),
                away_club_id: away.clone(),
                status: FixtureStatus::Scheduled,
                home_goals: None,
                away_goals: None,
                home_xg: None,
                away_xg: None,
                attendance: None,
                is_knockout: false,
                round_label: None,
                went_to_extra_time: false,
                penalties_home: None,
                penalties_away: None,
            });
            fx_counter += 1;
        }
    }

    // Second half of season: mirrored home/away venues, with the rounds rotated by one
    // (first-leg round 2 opens the second half and round 1 closes it). A straight mirror
    // puts three home or away games in a row around the halfway point for clubs whose
    // first-leg venues start and end differently; the rotation avoids that for every size.
    let first_leg_count = fixtures.len();
    let m = first_leg_rounds as u32;
    let mut second_leg_order: Vec<usize> = (0..first_leg_count).collect();
    let second_leg_slot = |first_leg_md: u32| (first_leg_md + m - 2) % m;
    second_leg_order.sort_by_key(|&i| (second_leg_slot(fixtures[i].matchday), i));
    for idx in second_leg_order {
        let orig = fixtures[idx].clone();
        let matchday = m + 1 + second_leg_slot(orig.matchday);
        let date = start_date + Duration::days(((matchday - 1) as i64) * 7);
        fixtures.push(Fixture {
            id: format!("{}_{:04}", id_prefix, fx_counter),
            competition_id: competition_id.to_string(),
            matchday,
            date: date.format("%Y-%m-%d").to_string(),
            home_club_id: orig.away_club_id,
            away_club_id: orig.home_club_id,
            status: FixtureStatus::Scheduled,
            home_goals: None,
            away_goals: None,
            home_xg: None,
            away_xg: None,
            attendance: None,
            is_knockout: false,
            round_label: None,
            went_to_extra_time: false,
            penalties_home: None,
            penalties_away: None,
        });
        fx_counter += 1;
    }

    fixtures
}

/// Returns `(round_label, matchday_slot, date_str)` for a domestic knockout cup round
/// given the remaining number of clubs in the round (32, 16, 8, 4, 2).
pub fn cup_round_schedule(season_start_date: &str, num_clubs: usize) -> (&'static str, u32, String) {
    let start_date = NaiveDate::parse_from_str(season_start_date, "%Y-%m-%d")
        .unwrap_or_else(|_| NaiveDate::from_ymd_opt(2026, 8, 8).unwrap());
    let (label, md, offset_days): (&'static str, u32, i64) = match num_clubs {
        n if n > 64 => ("Round of 128", 1, 3),
        n if n > 32 => ("Round of 64", 3, 2 * 7 + 3),
        n if n > 16 => ("Round of 32", 5, 4 * 7 + 3),
        n if n > 8 => ("Round of 16", 11, 10 * 7 + 3),
        n if n > 4 => ("Quarter-Finals", 17, 16 * 7 + 3),
        n if n > 2 => ("Semi-Finals", 23, 22 * 7 + 3),
        _ => ("Final", 30, 29 * 7 + 4),
    };
    let date_str = (start_date + Duration::days(offset_days))
        .format("%Y-%m-%d")
        .to_string();
    (label, md, date_str)
}

/// Deterministically draws single-elimination knockout ties for a domestic cup round.
#[allow(clippy::too_many_arguments)]
pub fn generate_cup_round(
    competition_id: &str,
    season: u32,
    round_num: u32,
    round_label: &str,
    matchday_slot: u32,
    date_str: &str,
    club_ids: &[String],
    rng: &mut DeterministicRng,
) -> Vec<Fixture> {
    if club_ids.len() < 2 {
        return Vec::new();
    }
    let mut pool: Vec<String> = club_ids.to_vec();
    // Deterministic Fisher-Yates shuffle
    for i in (1..pool.len()).rev() {
        let j = rng.range_usize(0, i + 1);
        pool.swap(i, j);
    }

    let pairs = pool.len() / 2;
    let mut ties = Vec::with_capacity(pairs);
    for idx in 0..pairs {
        let home = pool[idx * 2].clone();
        let away = pool[idx * 2 + 1].clone();
        ties.push(Fixture {
            id: format!("cup_s{}_r{}_{:02}", season, round_num, idx + 1),
            competition_id: competition_id.to_string(),
            matchday: matchday_slot,
            date: date_str.to_string(),
            home_club_id: home,
            away_club_id: away,
            status: FixtureStatus::Scheduled,
            home_goals: None,
            away_goals: None,
            home_xg: None,
            away_xg: None,
            attendance: None,
            is_knockout: true,
            round_label: Some(round_label.to_string()),
            went_to_extra_time: false,
            penalties_home: None,
            penalties_away: None,
        });
    }
    ties
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_double_round_robin_for_16_clubs() {
        for n in [4usize, 6, 8, 12, 16, 20] {
            let clubs: Vec<String> = (1..=n).map(|i| format!("c{i}")).collect();
            let fixtures = generate_double_round_robin("comp", &clubs, "2026-08-08");
            assert_eq!(fixtures.len(), n * (n - 1));
            assert_eq!(fixtures.iter().map(|f| f.matchday).max(), Some((2 * (n - 1)) as u32));

            // Every pair plays once home and once away
            let mut pairs = std::collections::BTreeSet::new();
            for f in &fixtures {
                assert!(
                    pairs.insert((f.home_club_id.clone(), f.away_club_id.clone())),
                    "duplicate pairing for n={n}"
                );
            }
            assert_eq!(pairs.len(), n * (n - 1));

            // Nobody plays twice in any round
            for md in 1..=(2 * (n - 1)) as u32 {
                let mut seen = std::collections::BTreeSet::new();
                for f in fixtures.iter().filter(|f| f.matchday == md) {
                    assert!(seen.insert(f.home_club_id.clone()));
                    assert!(seen.insert(f.away_club_id.clone()));
                }
                assert_eq!(seen.len(), n);
            }

            // S1: No club ever has more than 2 consecutive home or away games
            for c in &clubs {
                let mut club_fx: Vec<&Fixture> = fixtures
                    .iter()
                    .filter(|f| &f.home_club_id == c || &f.away_club_id == c)
                    .collect();
                club_fx.sort_by_key(|f| f.matchday);
                assert_eq!(club_fx.len(), 2 * (n - 1));
                let home_cnt = club_fx.iter().filter(|f| &f.home_club_id == c).count();
                assert_eq!(home_cnt, n - 1);

                let mut streak = 0usize;
                let mut prev_home: Option<bool> = None;
                for f in club_fx {
                    let is_home = &f.home_club_id == c;
                    if prev_home == Some(is_home) {
                        streak += 1;
                    } else {
                        streak = 1;
                        prev_home = Some(is_home);
                    }
                    assert!(
                        streak <= 2,
                        "club {c} (n={n}) had {streak} consecutive {} games at MD {}",
                        if is_home { "home" } else { "away" },
                        f.matchday
                    );
                }
            }
        }
    }

    #[test]
    fn generates_valid_double_round_robin_with_byes_for_odd_club_counts() {
        for n in [5usize, 7, 15] {
            let clubs: Vec<String> = (1..=n).map(|i| format!("c{i}")).collect();
            let fixtures = generate_double_round_robin("comp", &clubs, "2026-08-08");
            assert_eq!(fixtures.len(), n * (n - 1));
            let mut pairs = std::collections::BTreeSet::new();
            for f in &fixtures {
                assert_ne!(f.home_club_id, BYE_SLOT);
                assert_ne!(f.away_club_id, BYE_SLOT);
                assert!(pairs.insert((f.home_club_id.clone(), f.away_club_id.clone())));
            }
            for c in &clubs {
                let home_cnt = fixtures.iter().filter(|f| &f.home_club_id == c).count();
                let away_cnt = fixtures.iter().filter(|f| &f.away_club_id == c).count();
                assert_eq!(home_cnt, n - 1);
                assert_eq!(away_cnt, n - 1);
            }
        }
    }

    #[test]
    fn generates_deterministic_cup_round_of_32() {
        let clubs: Vec<String> = (1..=32).map(|i| format!("c{i:02}")).collect();
        let mut r1 = DeterministicRng::from_seed(42);
        let mut r2 = DeterministicRng::from_seed(42);
        let t1 = generate_cup_round("cup", 2026, 1, "Round of 32", 5, "2026-09-08", &clubs, &mut r1);
        let t2 = generate_cup_round("cup", 2026, 1, "Round of 32", 5, "2026-09-08", &clubs, &mut r2);
        assert_eq!(t1.len(), 16);
        assert!(t1.iter().all(|f| f.is_knockout));
        assert_eq!(t1[0].home_club_id, t2[0].home_club_id);
        assert_eq!(t1[0].away_club_id, t2[0].away_club_id);
    }
}
