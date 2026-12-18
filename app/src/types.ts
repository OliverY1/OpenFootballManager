export interface CompetitionInfo {
  id: string;
  name: string;
  country: string;
  tier: number;
  promotion_spots: number;
  continental_spots: number;
  relegation_spots: number;
  current_season: number;
}

export interface SeasonHistoryEntry {
  season: number;
  tier1_champion: string;
  tier2_champion: string;
  cup_winner: string;
  promoted_clubs: string[];
  relegated_clubs: string[];
  top_scorer_name: string;
  top_scorer_goals: number;
}

export interface CupTieRow {
  id: string;
  date: string;
  home_club_id: string;
  away_club_id: string;
  home_name: string;
  away_name: string;
  home_short: string;
  away_short: string;
  home_color: string;
  away_color: string;
  status: 'Scheduled' | 'Completed';
  home_goals: number | null;
  away_goals: number | null;
  went_to_extra_time: boolean;
  penalties_home: number | null;
  penalties_away: number | null;
  is_user_match: boolean;
}

export interface CupBracketData {
  cup_name: string;
  season: number;
  winner_club_id: string | null;
  winner_name: string | null;
  user_club_id: string;
  rounds: {
    round_label: string;
    date: string;
    ties: CupTieRow[];
  }[];
}

export interface ClubSummary {
  id: string;
  name: string;
  short_name: string;
  league_id?: string;
  primary_color: string;
  secondary_color: string;
  stadium_name: string;
  stadium_capacity: number;
  reputation: number;
  transfer_budget: number;
  wage_budget_weekly: number;
  board_expectation: string;
  manager_name: string;
  squad_count: number;
}

export interface SaveSlot {
  slot_name: string;
  path: string;
  user_club_name: string;
  current_date: string;
  current_matchday: number;
  season: number;
  updated_at: string;
}

export interface ScoutEstimate {
  ability_low: number;
  ability_high: number;
  potential_low: number;
  potential_high: number;
  confidence: number;
}

export interface DashboardData {
  world_name: string;
  competition_name: string;
  user_league_id?: string;
  user_tier?: number;
  competitions?: CompetitionInfo[];
  cup_name?: string;
  season: number;
  current_date: string;
  current_matchday: number;
  seed: number;
  season_complete?: boolean;
  season_history?: SeasonHistoryEntry[];
  cup_winner_name?: string | null;
  user_club: {
    id: string;
    name: string;
    short_name: string;
    primary_color: string;
    secondary_color: string;
    league_position: number;
    balance: number;
    transfer_budget: number;
    wage_budget_weekly: number;
    weekly_wage_bill: number;
    board_expectation: string;
  };
  next_fixture: {
    id: string;
    matchday: number;
    date: string;
    home_club_id: string;
    away_club_id: string;
    home_name: string;
    away_name: string;
    is_home: boolean;
    competition_name?: string;
    is_knockout?: boolean;
    round_label?: string | null;
  } | null;
  top_table: LeagueTableRow[];
  news: { date: string; headline: string; body: string }[];
}

export interface SquadPlayerRow {
  id: string;
  name: string;
  shirt_number: number;
  position: string;
  age: number;
  nationality: string;
  current_ability: number;
  scout_estimate: ScoutEstimate;
  condition: number;
  morale: number;
  weekly_wage: number;
  expiry_year: number;
  market_value: number;
  appearances: number;
  goals: number;
  assists: number;
  avg_rating: number;
  injured_days: number;
}

export interface PlayerProfileData {
  player: {
    id: string;
    name: string;
    date_of_birth: string;
    nationality: string;
    club_id: string | null;
    shirt_number: number;
    position: string;
    secondary_positions: string[];
    preferred_foot: string;
    height_cm: number;
    weight_kg: number;
    technical: Record<string, number>;
    physical: Record<string, number>;
    mental: Record<string, number>;
    personality: Record<string, number>;
    contract: {
      weekly_wage: number;
      expiry_year: number;
      is_loan: boolean;
    };
    condition: number;
    sharpness: number;
    morale: number;
    season_stats: Record<string, number>;
    career_history: {
      season: number;
      club_name: string;
      appearances: number;
      goals: number;
      assists: number;
      average_rating: number;
    }[];
  };
  club_name: string;
  age: number;
  current_ability: number;
  market_value: number;
  scout_estimate: ScoutEstimate;
  is_user_player: boolean;
}

export interface TacticalSlot {
  slot_index: number;
  label: string;
  position: string;
  role: string;
  base_x: number;
  base_y: number;
  oop_base_x?: number;
  oop_base_y?: number;
  player_id: string | null;
}

export interface OppositionInstructions {
  tight_mark_strikers: boolean;
  press_playmakers: boolean;
  show_onto_weaker_foot: boolean;
}

export interface SetPieceInstructions {
  attacking_corners: 'Mixed' | 'NearPost' | 'FarPost' | 'ShortCorner';
  attacking_free_kicks: 'DirectOrCross' | 'ShortBuildUp';
}

export interface TeamInstructions {
  mentality: string;
  defensive_line: string;
  pressing_intensity: string;
  playing_width: string;
  passing_directness: string;
  tempo: string;
  counter_attack: boolean;
  play_out_from_back: boolean;
  offside_trap: boolean;
}

export interface TeamTactics {
  formation_name: string;
  oop_formation_name?: string | null;
  slots: TacticalSlot[];
  substitutes: string[];
  instructions: TeamInstructions;
  opposition_instructions?: OppositionInstructions;
  set_pieces?: SetPieceInstructions;
}

export interface LeagueTableRow {
  position: number;
  club_id: string;
  club_name: string;
  short_name: string;
  played: number;
  won: number;
  drawn: number;
  lost: number;
  goals_for: number;
  goals_against: number;
  goal_difference: number;
  points: number;
  recent_form: string[];
  zone: 'Champion' | 'Promotion' | 'Continental' | 'Safe' | 'Relegation';
}

export interface FixtureRow {
  id: string;
  competition_id?: string;
  competition_name?: string;
  matchday: number;
  date: string;
  home_club_id: string;
  away_club_id: string;
  home_name: string;
  away_name: string;
  status: 'Scheduled' | 'Completed';
  home_goals: number | null;
  away_goals: number | null;
  home_xg: number | null;
  away_xg: number | null;
  is_knockout?: boolean;
  round_label?: string | null;
  went_to_extra_time?: boolean;
  penalties_home?: number | null;
  penalties_away?: number | null;
  is_user_match: boolean;
}

export interface PlayerSnapshot {
  id: string;
  name: string;
  shirt_number: number;
  team: 'Home' | 'Away';
  slot_index: number;
  role: string;
  x: number;
  y: number;
  vx: number;
  vy: number;
  facing: number;
  stamina: number;
  state: string;
  has_ball: boolean;
  yellow_cards: number;
  sent_off: boolean;
}

export interface MatchEvent {
  tick: number;
  minute: number;
  second: number;
  team: 'Home' | 'Away';
  player_id: string | null;
  player_name: string | null;
  position: { x: number; y: number };
  kind: Record<string, unknown> | string;
  commentary: string;
}

export interface MatchConditions {
  weather: string;
  weather_label: string;
  temperature_c: number;
  pitch_wetness: number;
  wind_x: number;
  wind_y: number;
  stamina_mult: number;
}

export interface RefereeProfile {
  name: string;
  strictness: number;
  card_strictness: number;
}

export interface MatchSnapshot {
  tick: number;
  minute: number;
  second: number;
  half: number;
  phase: unknown;
  home_score: number;
  away_score: number;
  home_xg: number;
  away_xg: number;
  home_possession_pct: number;
  away_possession_pct: number;
  home_subs_used: number;
  away_subs_used: number;
  ball: { x: number; y: number; z: number; vx: number; vy: number; spin?: number };
  players: PlayerSnapshot[];
  new_events: MatchEvent[];
  is_finished: boolean;
  is_knockout?: boolean;
  went_to_extra_time?: boolean;
  penalties_home?: number | null;
  penalties_away?: number | null;
  conditions?: MatchConditions;
  referee?: RefereeProfile;
  is_highlight_moment?: boolean;
}

export interface ShotLogEntry {
  minute: number;
  team: 'Home' | 'Away';
  player_name: string;
  x: number;
  y: number;
  xg: number;
  on_target: boolean;
  is_goal: boolean;
}

export interface MatchStatsReport {
  home: Record<string, number>;
  away: Record<string, number>;
  players: Record<string, Record<string, unknown>>;
  shots_log: ShotLogEntry[];
}

export interface MatchInitData {
  fixture_id: string;
  matchday: number;
  competition_name?: string;
  is_knockout?: boolean;
  round_label?: string | null;
  user_side: 'Home' | 'Away';
  home_club: { id: string; name: string; short_name: string; primary_color: string; secondary_color: string };
  away_club: { id: string; name: string; short_name: string; primary_color: string; secondary_color: string };
  user_bench: { id: string; name: string; shirt_number: number; position: string; condition: number; ca: number }[];
  user_tactics: TeamTactics;
  snapshot: MatchSnapshot;
}
