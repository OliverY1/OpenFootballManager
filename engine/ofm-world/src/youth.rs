use ofm_core::{
    Club, Contract, DeterministicRng, DevelopmentProfile, MentalAttributes, Personality,
    PhysicalAttributes, Player, PlayerSeasonStats, Position, PreferredFoot, TechnicalAttributes,
};

const FIRST_NAMES: &[&str] = &[
    "Liam", "Noah", "Elias", "Lucas", "Mateo", "Hugo", "Oskar", "Leo", "Julian", "Theo",
    "Milo", "Soren", "Nils", "Arjen", "Bram", "Kieran", "Callum", "Rory", "Tomas", "Enzo",
    "Diego", "Marco", "Adrian", "Viktor", "Niklas", "Felix", "Jonas", "David", "Sam", "Owen",
];

const LAST_NAMES: &[&str] = &[
    "Vance", "Lindholm", "Kowalski", "Moreau", "Serrano", "De Vries", "Hagen", "Richter",
    "Bellini", "Nystrom", "Keller", "Bauer", "Mercer", "Thorne", "Vidal", "Costa",
    "Alvarez", "Ferreira", "Novak", "Horvat", "Janssen", "Meijer", "Bianchi", "Conti",
    "Solberg", "Dahl", "Mendes", "Ramos", "Kuhn", "Schaefer",
];

const YOUTH_POSITIONS: &[Position] = &[
    Position::GK,
    Position::CB,
    Position::LB,
    Position::RB,
    Position::DM,
    Position::CM,
    Position::AM,
    Position::LW,
    Position::RW,
    Position::ST,
];

/// Deterministically generates `count` realistic 17–18 year old youth academy graduates
/// for a club, calibrated to the club's `youth_facilities` and `head_of_youth`.
pub fn generate_youth_intake_for_club(
    club: &Club,
    season: u32,
    count: usize,
    used_shirts: &[u8],
    rng: &mut DeterministicRng,
) -> Vec<Player> {
    let mut graduates = Vec::with_capacity(count);
    let mut taken_shirts: Vec<u8> = used_shirts.to_vec();

    // Base quality scales from 6 to 12 on 1-20 attribute scale, with rare wonderkids at top academies
    let academy_quality =
        (club.youth_facilities as f32 * 0.55 + club.staff.head_of_youth as f32 * 0.45) / 20.0;

    for idx in 0..count {
        let pos = YOUTH_POSITIONS[rng.range_usize(0, YOUTH_POSITIONS.len())];
        let first = FIRST_NAMES[rng.range_usize(0, FIRST_NAMES.len())];
        let last = LAST_NAMES[rng.range_usize(0, LAST_NAMES.len())];
        let age = if rng.next_f32() < 0.55 { 17 } else { 18 };
        let birth_year = season.saturating_sub(age);
        let birth_month = rng.range_usize(1, 13);
        let birth_day = rng.range_usize(1, 29);

        let base_attr = (6.8 + academy_quality * 3.8 + rng.next_f32() * 1.8).clamp(5.0, 14.0);
        let a = |bonus: f32, r: &mut DeterministicRng| -> u8 {
            let jitter = (r.next_f32() - 0.5) * 3.6;
            (base_attr + bonus + jitter).round().clamp(3.0, 17.0) as u8
        };

        let is_gk = pos == Position::GK;
        let is_def = matches!(pos, Position::CB | Position::LB | Position::RB);
        let is_mid = matches!(pos, Position::DM | Position::CM | Position::AM);
        let is_fwd = matches!(pos, Position::LW | Position::RW | Position::ST);

        let technical = TechnicalAttributes {
            finishing: a(if is_fwd { 2.5 } else if is_gk { -4.0 } else { -0.5 }, rng),
            passing: a(if is_mid { 2.4 } else if is_gk { -1.5 } else { 0.5 }, rng),
            first_touch: a(if is_mid || is_fwd { 1.8 } else { 0.0 }, rng),
            dribbling: a(if is_fwd || pos == Position::AM { 2.2 } else if is_gk { -4.5 } else { 0.0 }, rng),
            crossing: a(if matches!(pos, Position::LB | Position::RB | Position::LW | Position::RW) { 2.2 } else { -0.5 }, rng),
            tackling: a(if is_def || pos == Position::DM { 2.5 } else if is_gk { -4.5 } else { -1.2 }, rng),
            heading: a(if pos == Position::CB || pos == Position::ST { 2.0 } else { -0.5 }, rng),
            long_shots: a(if is_mid || is_fwd { 0.8 } else { -2.0 }, rng),
            technique: a(if is_mid || is_fwd { 1.6 } else { 0.0 }, rng),
            gk_reflexes: if is_gk { a(3.2, rng) } else { 2 },
            gk_handling: if is_gk { a(2.8, rng) } else { 2 },
            gk_positioning: if is_gk { a(2.6, rng) } else { 2 },
        };

        let physical = PhysicalAttributes {
            acceleration: a(if matches!(pos, Position::LW | Position::RW | Position::LB | Position::RB | Position::ST) { 2.4 } else { 0.8 }, rng),
            pace: a(if matches!(pos, Position::LW | Position::RW | Position::LB | Position::RB | Position::ST) { 2.2 } else { 0.6 }, rng),
            stamina: a(1.2, rng),
            strength: a(if pos == Position::CB || pos == Position::ST { 1.4 } else { -0.6 }, rng),
            agility: a(1.4, rng),
            balance: a(0.8, rng),
            jumping: a(if is_gk || pos == Position::CB || pos == Position::ST { 1.8 } else { 0.0 }, rng),
        };

        let mental = MentalAttributes {
            decisions: a(0.6, rng),
            anticipation: a(0.5, rng),
            vision: a(if is_mid { 2.0 } else { 0.0 }, rng),
            composure: a(0.4, rng),
            positioning: a(if is_def || is_gk || pos == Position::DM { 2.0 } else { 0.0 }, rng),
            concentration: a(0.3, rng),
            teamwork: a(1.2, rng),
            work_rate: a(1.4, rng),
            off_the_ball: a(if is_fwd || pos == Position::AM { 2.0 } else { 0.2 }, rng),
        };

        let personality = Personality {
            professionalism: rng.range_usize(8, 19) as u8,
            ambition: rng.range_usize(9, 19) as u8,
            determination: rng.range_usize(9, 20) as u8,
            consistency: rng.range_usize(7, 17) as u8,
            temperament: rng.range_usize(9, 18) as u8,
        };

        // True hidden potential ceiling (105..=178, skewed higher for top academies)
        let wonderkid_bonus = if rng.next_f32() < 0.08 + academy_quality * 0.08 {
            24.0
        } else {
            0.0
        };
        let ceiling = (108.0 + academy_quality * 38.0 + rng.next_f32() * 24.0 + wonderkid_bonus)
            .round()
            .clamp(95.0, 185.0) as u8;

        let shirt = (30..=99)
            .chain(1..30)
            .find(|n| !taken_shirts.contains(n))
            .unwrap_or(99);
        taken_shirts.push(shirt);

        let preferred_foot = match rng.range_usize(0, 10) {
            0..=6 => PreferredFoot::Right,
            7..=8 => PreferredFoot::Left,
            _ => PreferredFoot::Either,
        };

        let height_cm = if is_gk || pos == Position::CB {
            rng.range_usize(182, 196) as u16
        } else {
            rng.range_usize(170, 186) as u16
        };
        let weight_kg = (height_cm as i32 - 106 + rng.range_usize(0, 9) as i32).clamp(62, 92) as u16;

        let id = format!("pl_yth_{}_{}_{}", season, club.id, idx + 1);
        graduates.push(Player {
            id,
            name: format!("{} {}", first, last),
            date_of_birth: format!("{:04}-{:02}-{:02}", birth_year, birth_month, birth_day),
            nationality: club.country.clone(),
            club_id: Some(club.id.clone()),
            shirt_number: shirt,
            position: pos,
            secondary_positions: Vec::new(),
            preferred_foot,
            height_cm,
            weight_kg,
            technical,
            physical,
            mental,
            personality,
            contract: Contract {
                weekly_wage: 2_500 + (academy_quality * 2_500.0) as i64,
                expiry_year: season + 3,
                release_clause: None,
                is_loan: false,
                loan_from_club_id: None,
                loan_original_wage: None,
                loan_original_expiry: None,
            },
            development: DevelopmentProfile {
                true_potential_ceiling: ceiling,
                peak_age: rng.range_usize(26, 30) as u8,
                development_rate: (0.85 + rng.next_f32() * 0.45),
                growth_accumulator: 0.0,
                scout_confidence: 0.55,
                scout_noise_seed: rng.range_u32(1, u32::MAX) as u64,
            },
            condition: 0.96,
            sharpness: 0.65,
            morale: 0.82,
            injury_days_remaining: 0,
            active_injury: None,
            injury_history: Vec::new(),
            suspended_matches: 0,
            seasons_unattached: 0,
            transfer_listed: false,
            loan_listed: false,
            season_stats: PlayerSeasonStats::default(),
            career_history: Vec::new(),
        });
    }

    graduates
}
