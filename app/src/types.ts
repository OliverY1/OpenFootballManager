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

export interface UserPrefs {
  setupCompleted: boolean;
  managerName: string;
  managerNationality: string;
  preferredFormation: string;
  defaultSaveStorage: 'local' | 'gdrive';
}

export interface CloudStatus {
  configured: boolean;
  connected: boolean;
  mode: 'oauth' | 'folder' | null;
  email: string | null;
  displayName: string | null;
  folderPath: string | null;
  /** A linked synced folder that can't be found right now. */
  folderUnavailable: string | null;
  detectedFolder: string | null;
  /** Where the Google OAuth client comes from: bundled with the build, pasted by the player, or env vars. */
  clientSource: 'bundled' | 'custom' | 'env' | null;
  clientIdHint: string;
  authInProgress?: boolean;
}

export interface CloudSaveSlot {
  id: string;
  slot_name: string;
  name: string;
  user_club_name: string;
  season: number;
  current_matchday: number;
  current_date: string;
  modified_time: string;
  size: number;
}

export interface OfmCloudApi {
  getPrefs: () => Promise<UserPrefs>;
  savePrefs: (prefs: Partial<UserPrefs>) => Promise<UserPrefs>;
  getStatus: () => Promise<CloudStatus>;
  saveConfig: (cfg: { clientId: string; clientSecret?: string }) => Promise<CloudStatus>;
  connect: () => Promise<CloudStatus>;
  cancelConnect: () => Promise<boolean>;
  disconnect: () => Promise<CloudStatus>;
  chooseFolder: () => Promise<{ cancelled: boolean; status: CloudStatus }>;
  useDetectedFolder: (folderPath: string) => Promise<CloudStatus>;
  clearConfig: () => Promise<CloudStatus>;
  openCloudConsole: (page?: 'credentials' | 'drive-api' | 'audience') => Promise<void>;
  uploadSave: (payload: {
    slotName: string;
    meta: {
      user_club_name: string;
      season: number;
      current_matchday: number;
      current_date: string;
    };
  }) => Promise<{ fileId: string; slot_name: string; name: string; modified_time: string; size: number }>;
  listSaves: () => Promise<CloudSaveSlot[]>;
  downloadSave: (payload: {
    fileId: string;
    slotName: string;
    cloudModified?: string;
    overwrite?: boolean;
  }) => Promise<
    | { conflict: false; slot_name: string; path: string }
    | { conflict: true; slot_name: string; local_modified: string; cloud_modified: string }
  >;
}

export interface OfmBridgeApi {
  setCareerState: (state: { slotName: string | null; inMatch: boolean }) => Promise<{ ok: boolean }>;
  getConnection: () => Promise<{ port: number | null; token: string | null }>;
  onEngineRestarted: (
    callback: (info: { port: number; token: string; slotName: string | null }) => void
  ) => () => void;
}

declare global {
  interface Window {
    ofmCloud?: OfmCloudApi;
    ofmBridge?: OfmBridgeApi;
  }
}

export interface ScoutEstimate {
  ability_low: number;
  ability_high: number;
  potential_low: number;
  potential_high: number;
  confidence: number;
}

export interface TransferWindowStatus {
  is_open: boolean;
  label: string;
  next_window_hint: string;
}

export interface IncomingTransferBid {
  id: string;
  date: string;
  buyer_club_id: string;
  buyer_club_name: string;
  player_id: string;
  player_name: string;
  player_position: string;
  offered_fee: number;
  proposed_wage: number;
  is_loan: boolean;
  status: 'Pending' | 'Accepted' | 'Rejected';
}

export interface ScoutingAssignment {
  id: string;
  player_id: string;
  player_name: string;
  player_position: string;
  club_name: string;
  started_date: string;
  progress: number;
  weeks_completed: number;
  completed: boolean;
}

export interface FinancialTransaction {
  date: string;
  category: 'GateReceipts' | 'Broadcast' | 'Commercial' | 'Wages' | 'TransferFee' | 'PrizeMoney' | 'Facilities';
  amount: number;
  description: string;
}

export interface FfpReport {
  status: 'Compliant' | 'Watchlist' | 'Breach';
  season_income: number;
  season_expenses: number;
  net_result: number;
  max_allowed_loss: number;
  annualized_wage_bill: number;
  wage_to_revenue_pct: number;
  balance: number;
  transfer_budget: number;
  wage_budget_weekly: number;
  weekly_wage_bill: number;
  summary: string;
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
  transfer_window?: TransferWindowStatus;
  pending_bids_count?: number;
  ffp_status?: 'Compliant' | 'Watchlist' | 'Breach';
  user_club: {
    id: string;
    name: string;
    short_name: string;
    primary_color: string;
    secondary_color: string;
    stadium_name?: string;
    stadium_capacity?: number;
    reputation?: number;
    league_position: number;
    played?: number;
    points?: number;
    goal_difference?: number;
    recent_form?: string[];
    balance: number;
    transfer_budget: number;
    wage_budget_weekly: number;
    weekly_wage_bill: number;
    board_expectation: string;
  };
  squad_pulse?: {
    avg_morale_pct: number;
    avg_condition_pct: number;
    injured_count: number;
    squad_size: number;
    top_scorer: {
      id: string;
      name: string;
      position: string;
      shirt_number: number;
      goals: number;
      xg: number;
      appearances: number;
    } | null;
    top_assister: {
      id: string;
      name: string;
      position: string;
      shirt_number: number;
      assists: number;
      xa: number;
      key_passes: number;
    } | null;
    top_rated: {
      id: string;
      name: string;
      position: string;
      shirt_number: number;
      avg_rating: number;
      ca: number;
      condition: number;
    } | null;
  };
  tactics_summary?: {
    formation_name: string;
    oop_formation_name?: string | null;
    mentality: string;
    pressing_intensity: string;
    defensive_line: string;
    slots: {
      slot_index: number;
      label: string;
      base_x: number;
      base_y: number;
      player_name: string;
      shirt_number: number;
    }[];
  };
  next_fixture: {
    id: string;
    matchday: number;
    date: string;
    home_club_id: string;
    away_club_id: string;
    home_name: string;
    away_name: string;
    home_position?: number | null;
    away_position?: number | null;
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
  current_ability: number | null;
  scout_estimate: ScoutEstimate;
  knowledge_pct?: number;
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
  suspended_matches?: number;
  transfer_listed?: boolean;
  loan_listed?: boolean;
  is_loan?: boolean;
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
    injury_days_remaining?: number;
    active_injury?: string | null;
    suspended_matches?: number;
    transfer_listed?: boolean;
    loan_listed?: boolean;
    injury_history?: {
      date: string;
      description: string;
      days: number;
    }[];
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
  current_ability: number | null;
  attribute_ranges?: Record<string, string>;
  is_fully_scouted?: boolean;
  knowledge_pct?: number;
  market_value: number;
  severance_estimate?: number;
  scout_estimate: ScoutEstimate;
  scout_report?: {
    knowledge_pct: number;
    grade: string;
    strengths: string[];
    weaknesses: string[];
  } | null;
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
  pass_network?: {
    team: 'Home' | 'Away';
    from_id: string;
    to_id: string;
    count: number;
  }[];
  home_heatmap?: number[];
  away_heatmap?: number[];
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

export type TrainingIntensity = 'Light' | 'Normal' | 'High' | 'DoubleIntensity';
export type TeamTrainingFocus = 'Balanced' | 'Attacking' | 'Defending' | 'Tactical' | 'Physical' | 'Recovery';
export type IndividualFocus =
  | 'Balanced'
  | 'Finishing'
  | 'Playmaking'
  | 'Defending'
  | 'AerialAndStrength'
  | 'PaceAndStamina'
  | 'Goalkeeping';

export interface TrainingData {
  schedule: {
    team_focus: TeamTrainingFocus;
    intensity: TrainingIntensity;
  };
  players: {
    id: string;
    name: string;
    position: string;
    age: number;
    ca: number;
    condition_pct: number;
    sharpness_pct: number;
    growth_pct: number;
    focus: IndividualFocus;
    is_rested: boolean;
    injured_days: number;
  }[];
  training_log: {
    date: string;
    player_id: string;
    player_name: string;
    attribute: string;
    new_value: number;
  }[];
  training_facilities: number;
}

export interface PlayerMedicalReport {
  player_id: string;
  player_name: string;
  position: string;
  age: number;
  condition_pct: number;
  sharpness_pct: number;
  injury_risk_pct: number;
  risk_level: 'Low' | 'Moderate' | 'Elevated' | 'Critical';
  active_injury: string | null;
  injury_days_remaining: number;
  suspended_matches?: number;
  is_rested: boolean;
  past_injuries_count: number;
  recommendation: string;
}

export interface ClubDynamicsReport {
  dressing_room_atmosphere_pct: number;
  manager_support_pct: number;
  cohesion_pct: number;
  team_leaders: string[];
  unhappy_count: number;
  meeting_available: boolean;
  next_meeting_matchday: number;
  summary: string;
  players: {
    player_id: string;
    player_name: string;
    position: string;
    age: number;
    hierarchy: 'TeamLeader' | 'HighlyInfluential' | 'Regular' | 'Fringe';
    morale_pct: number;
    minutes_played: number;
    status_note: string;
  }[];
}

export interface TrophyRecord {
  season: number;
  competition_name: string;
  club_name: string;
}

export interface ManagerClubSpell {
  club_id: string;
  club_name: string;
  start_season: number;
  end_season: number | null;
  matches: number;
  wins: number;
  draws: number;
  losses: number;
  best_finish: number | null;
}

export interface BoardConfidenceReport {
  overall_score: number;
  grade: string;
  job_security: string;
  competition_score: number;
  finance_score: number;
  dynamics_score: number;
  league_position: number;
  expected_max_position: number;
  board_summary: string;
  can_make_request: boolean;
  request_cooldown_remaining: number;
}

export interface CareerOverviewData {
  manager: {
    name: string;
    nationality: string;
    coaching_badge: string;
    reputation: number;
    matches_managed: number;
    wins: number;
    draws: number;
    losses: number;
    goals_for: number;
    goals_against: number;
    trophies: TrophyRecord[];
    club_history: ManagerClubSpell[];
    media_standing: number;
  };
  win_rate_pct: number;
  badge_label: string;
  personal_coaching_rating?: number;
  next_badge_label: string | null;
  next_badge_cost: number | null;
  tactical_identity: string;
  board_confidence: BoardConfidenceReport;
  club_facilities: {
    club_name: string;
    training_facilities: number;
    youth_facilities: number;
    balance: number;
    transfer_budget: number;
    head_coach_rating: number;
    training_upgrade_cost?: number;
    youth_upgrade_cost?: number;
  };
  season_history: SeasonHistoryEntry[];
}

export interface JobVacancy {
  club_id: string;
  club_name: string;
  league_name: string;
  tier: number;
  club_reputation: number;
  league_position: number;
  board_expectation: string;
  transfer_budget: number;
  opened_date: string;
  opened_matchday: number;
  reason: string;
}

export interface LeagueManagerStatusRow {
  club_id: string;
  club_name: string;
  short_name: string;
  league_name: string;
  tier: number;
  manager_name: string;
  is_user: boolean;
  is_vacant: boolean;
  league_position: number;
  expectation: string;
  security_score: number;
  security_label: string;
  club_reputation: number;
  preferred_formation: string;
}

export interface ManagerMovement {
  date: string;
  club_id: string;
  club_name: string;
  manager_name: string;
  action: string;
  detail: string;
}

export interface JobCentreData {
  vacancies: JobVacancy[];
  league_managers: LeagueManagerStatusRow[];
  movements: ManagerMovement[];
  manager_reputation: number;
  badge_label: string;
  user_club_id: string;
}

export interface AwardWinner {
  award_name: string;
  recipient_id: string;
  recipient_name: string;
  club_name: string;
  position: string;
  metric_label: string;
}

export interface BestXiPlayer {
  slot: string;
  player_id: string;
  player_name: string;
  club_name: string;
  position: string;
  appearances: number;
  goals: number;
  assists: number;
  average_rating: number;
}

export interface SeasonAwards {
  season: number;
  league_name: string;
  golden_boot: AwardWinner | null;
  playmaker: AwardWinner | null;
  player_of_the_season: AwardWinner | null;
  young_player: AwardWinner | null;
  golden_glove: AwardWinner | null;
  manager_of_the_season: AwardWinner | null;
  team_of_the_season: BestXiPlayer[];
}

export interface AwardsHubData {
  live_awards: SeasonAwards;
  archived_awards: SeasonAwards[];
  competitions: CompetitionInfo[];
  active_competition_id: string;
}

export interface AssistantBriefing {
  fixture_label: string;
  opponent_name: string;
  opponent_formation: string;
  opponent_style_summary: string;
  danger_man: string;
  tactical_advice: string[];
  fitness_warnings: string[];
}

export interface PressOption {
  tone: 'Assertive' | 'Measured' | 'Cautious';
  tone_label: string;
  quote: string;
  projected_effect: string;
}

export interface PressQuestion {
  id: string;
  journalist: string;
  outlet: string;
  topic: string;
  question: string;
  options: PressOption[];
}

export interface PressConferencePack {
  matchday: number;
  already_completed: boolean;
  context_banner: string;
  questions: PressQuestion[];
}

export interface PressConferenceOutcome {
  headline: string;
  summary: string;
  morale_delta: number;
  media_delta: number;
  reputation_delta: number;
}

export interface MediaDeskData {
  briefing: AssistantBriefing;
  press_conference: PressConferencePack;
  media_standing_pct: number;
}

export interface ClubAnalyticsRow {
  club_id: string;
  club_name: string;
  short_name: string;
  primary_color: string;
  is_user: boolean;
  matches_played: number;
  xg_for_per_match: number;
  xg_against_per_match: number;
  goals_for_per_match: number;
  goals_against_per_match: number;
  possession_pct: number;
  ppda: number;
  pass_accuracy_pct: number;
  field_tilt_pct: number;
  avg_def_line_x: number;
  shots_per_match: number;
}

export interface CompletedMatchSummary {
  fixture_id: string;
  matchday: number;
  date: string;
  home_club_id: string;
  away_club_id: string;
  home_name: string;
  away_name: string;
  home_goals: number;
  away_goals: number;
  home_xg: number;
  away_xg: number;
  home_possession_pct: number;
  away_possession_pct: number;
  is_user_home: boolean;
  is_knockout?: boolean;
}

export interface CompletedMatchRecord {
  fixture_id: string;
  is_knockout?: boolean;
  matchday: number;
  date: string;
  home_club_id: string;
  away_club_id: string;
  home_goals: number;
  away_goals: number;
  stats: MatchStatsReport;
}

export interface DataHubResponse {
  hub: {
    competition_id: string;
    competition_name: string;
    club_analytics: ClubAnalyticsRow[];
    user_matches: CompletedMatchSummary[];
    latest_match: CompletedMatchRecord | null;
    latest_home_name: string;
    latest_away_name: string;
    latest_home_color: string;
    latest_away_color: string;
  };
  competitions: CompetitionInfo[];
}
