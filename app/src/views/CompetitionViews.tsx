import React, { useEffect, useState } from 'react';
import { Search } from 'lucide-react';
import { formatMoney, posBadgeClass, prettyEnum, rpc } from '../api';
import type {
  CompetitionInfo,
  CupBracketData,
  FfpReport,
  FinancialTransaction,
  FixtureRow,
  IncomingTransferBid,
  LeagueTableRow,
  ScoutingAssignment,
  SquadPlayerRow,
  TransferWindowStatus,
} from '../types';
import { ClubCrest } from '../components/ClubCrest';

interface InspectedClubSquad {
  club_id: string;
  club_name: string;
  is_own_club: boolean;
  league_name: string;
  manager_name: string;
  stadium_name: string;
  stadium_capacity: number;
  reputation: number;
  board_expectation_label: string;
  players: SquadPlayerRow[];
}

/* ========================= LEAGUE TABLE ========================= */
export const LeagueTableView: React.FC<{
  rows: LeagueTableRow[];
  userClubId: string;
  competition: CompetitionInfo | null;
  competitions: CompetitionInfo[];
  onSelectCompetition: (compId: string) => void;
  onSelectPlayer?: (playerId: string) => void;
  clubsMap: Record<string, { short_name: string; primary_color: string; secondary_color: string }>;
}> = ({ rows, userClubId, competition, competitions, onSelectCompetition, onSelectPlayer, clubsMap }) => {
  const [inspectedClub, setInspectedClub] = useState<InspectedClubSquad | null>(null);
  const [loadingClubId, setLoadingClubId] = useState<string | null>(null);

  const inspectClub = async (clubId: string) => {
    if (inspectedClub?.club_id === clubId) {
      setInspectedClub(null);
      return;
    }
    setLoadingClubId(clubId);
    try {
      const res = await rpc<InspectedClubSquad>('get_squad', { club_id: clubId });
      setInspectedClub(res);
    } catch {
      setInspectedClub(null);
    } finally {
      setLoadingClubId(null);
    }
  };

  return (
  <div className="h-full flex flex-col gap-2.5 min-h-0">
    <div className="ofm-panel px-4 py-2.5 flex flex-wrap items-center justify-between gap-3">
      <div className="flex items-center gap-3.5">
        <h2 className="font-display text-2xl font-bold uppercase text-white tracking-[0.04em]">
          {competition?.name || 'League'} Standings
        </h2>
        {competitions.length > 1 && (
          <div className="inline-flex border border-[#353b4a] bg-[#11141a] rounded-[4px] overflow-hidden">
            {competitions.map((comp) => (
              <button
                key={comp.id}
                type="button"
                onClick={() => {
                  setInspectedClub(null);
                  onSelectCompetition(comp.id);
                }}
                className={`px-3.5 py-1.5 text-xs font-bold uppercase tracking-[0.05em] transition-colors cursor-pointer ${
                  competition?.id === comp.id
                    ? 'bg-[#252b37] text-white'
                    : 'text-[#8e97a8] hover:text-white'
                }`}
              >
                Tier {comp.tier}: {comp.name}
              </button>
            ))}
          </div>
        )}
      </div>

      <div className="flex items-center gap-4 text-xs text-[#b4bcc9]">
        <span className="text-[11px] text-[#7c8494]">Click any club to inspect squad</span>
        <span className="inline-flex items-center gap-1.5">
          <span className="w-2.5 h-2.5 rounded-[2px] bg-[#e0b248]" /> Champion
        </span>
        {(competition?.promotion_spots ?? 0) > 0 && (
          <span className="inline-flex items-center gap-1.5">
            <span className="w-2.5 h-2.5 rounded-[2px] bg-[#24ad73]" /> Promotion (Top {competition?.promotion_spots})
          </span>
        )}
        {(competition?.continental_spots ?? 0) > 0 && (
          <span className="inline-flex items-center gap-1.5">
            <span className="w-2.5 h-2.5 rounded-[2px] bg-[#5ba0de]" /> Continental (Top {competition?.continental_spots})
          </span>
        )}
        {(competition?.relegation_spots ?? 0) > 0 && (
          <span className="inline-flex items-center gap-1.5">
            <span className="w-2.5 h-2.5 rounded-[2px] bg-[#d95355]" /> Relegation (Bottom {competition?.relegation_spots})
          </span>
        )}
      </div>
    </div>

    <div className={`flex-1 min-h-0 grid gap-3 ${inspectedClub ? 'grid-cols-12' : 'grid-cols-1'}`}>
    <div className={`${inspectedClub ? 'col-span-7' : ''} min-h-0 ofm-panel overflow-auto`}>
      <table className="ofm-table">
        <caption className="sr-only">{competition?.name || 'League'} standings</caption>
        <thead className="sticky top-0 z-10">
          <tr>
            <th scope="col" className="py-2 px-3 text-left">Pos</th>
            <th scope="col" className="py-2 px-3 text-left">Club</th>
            <th scope="col" className="py-2 px-2 text-right">P</th>
            <th scope="col" className="py-2 px-2 text-right">W</th>
            <th scope="col" className="py-2 px-2 text-right">D</th>
            <th scope="col" className="py-2 px-2 text-right">L</th>
            <th scope="col" className="py-2 px-2 text-right">GF</th>
            <th scope="col" className="py-2 px-2 text-right">GA</th>
            <th scope="col" className="py-2 px-2 text-right">GD</th>
            <th scope="col" className="py-2 px-3 text-right">Pts</th>
            <th scope="col" className="py-2 px-3 text-right">Form</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((r) => {
            const isUser = r.club_id === userClubId;
            const isSelected = inspectedClub?.club_id === r.club_id;
            const vis = clubsMap[r.club_id];
            const zoneColor =
              r.zone === 'Champion'
                ? '#d4a238'
                : r.zone === 'Promotion'
                ? '#229963'
                : r.zone === 'Continental'
                ? '#5294cf'
                : r.zone === 'Relegation'
                ? '#c94648'
                : 'transparent';
            return (
              <tr
                key={r.club_id}
                onClick={() => inspectClub(r.club_id)}
                className="cursor-pointer"
                style={{
                  boxShadow: `inset 3px 0 0 0 ${zoneColor}`,
                  backgroundColor: isSelected ? '#232a36' : isUser ? '#1d222b' : undefined,
                }}
              >
                <td className="py-2 px-3 font-mono-num font-bold text-[#d8dce3]">{r.position}</td>
                <td className="py-2 px-3">
                  <div className="flex items-center gap-2.5">
                    <ClubCrest
                      clubId={r.club_id}
                      shortName={vis?.short_name || r.short_name}
                      primary={vis?.primary_color || '#334155'}
                      secondary={vis?.secondary_color || '#f8fafc'}
                      size={22}
                    />
                    <span className={isUser ? 'text-white font-bold' : 'text-[#d8dce3] font-medium'}>
                      {r.club_name}
                    </span>
                    {loadingClubId === r.club_id && (
                      <span className="text-[10px] font-mono-num text-[#7c8494]">…</span>
                    )}
                  </div>
                </td>
                <td className="py-2 px-2 text-right font-mono-num text-[#9da4b0]">{r.played}</td>
                <td className="py-2 px-2 text-right font-mono-num text-[#5ce09e]">{r.won}</td>
                <td className="py-2 px-2 text-right font-mono-num text-[#7c8494]">{r.drawn}</td>
                <td className="py-2 px-2 text-right font-mono-num text-[#e38688]">{r.lost}</td>
                <td className="py-2 px-2 text-right font-mono-num text-[#9da4b0]">{r.goals_for}</td>
                <td className="py-2 px-2 text-right font-mono-num text-[#9da4b0]">{r.goals_against}</td>
                <td className="py-2 px-2 text-right font-mono-num font-semibold text-[#d8dce3]">
                  {r.goal_difference >= 0 ? `+${r.goal_difference}` : r.goal_difference}
                </td>
                <td className="py-2 px-3 text-right font-mono-num text-sm font-bold text-white">{r.points}</td>
                <td className="py-2 px-3 text-right">
                  <div className="inline-flex gap-0.5">
                    {r.recent_form.map((f, idx) => (
                      <span
                        key={idx}
                        className={`w-4 h-4 text-[9px] font-mono-num font-bold inline-flex items-center justify-center ${
                          f === 'W'
                            ? 'bg-[#1c3329] text-[#5ce09e]'
                            : f === 'D'
                            ? 'bg-[#232730] text-[#9da4b0]'
                            : 'bg-[#331a1c] text-[#e38688]'
                        }`}
                      >
                        {f}
                      </span>
                    ))}
                  </div>
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>

    {inspectedClub && (
      <aside className="col-span-5 min-h-0 ofm-panel flex flex-col overflow-hidden">
        <div className="ofm-panel-head">
          <span>{inspectedClub.club_name} — Squad Roster</span>
          <button
            type="button"
            onClick={() => setInspectedClub(null)}
            className="text-[11px] text-[#9aa3b2] hover:text-white cursor-pointer"
          >
            Close
          </button>
        </div>
        <div className="px-3.5 py-2.5 bg-[#101319] border-b border-[#232830] text-xs space-y-1">
          <div className="flex items-center justify-between text-[#d8dce3]">
            <span>Manager: <strong className="text-white">{inspectedClub.manager_name}</strong></span>
            <span className="font-mono-num text-[#9aa3b2]">REP {Math.round(inspectedClub.reputation / 100)}/100</span>
          </div>
          <div className="flex items-center justify-between text-[#8e97a8]">
            <span>{inspectedClub.stadium_name} ({inspectedClub.stadium_capacity.toLocaleString()})</span>
            <span className="text-[#e0b248]">{inspectedClub.board_expectation_label}</span>
          </div>
        </div>
        <div className="flex-1 min-h-0 overflow-auto">
          <table className="ofm-table">
            <caption className="sr-only">{inspectedClub.club_name} squad</caption>
            <thead className="sticky top-0 z-10">
              <tr>
                <th scope="col" className="py-1.5 px-2.5 text-left">Player</th>
                <th scope="col" className="py-1.5 px-1.5 text-left">Pos</th>
                <th scope="col" className="py-1.5 px-1.5 text-right">Age</th>
                <th scope="col" className="py-1.5 px-2 text-right">
                  {inspectedClub.is_own_club ? 'CA' : 'CA Est.'}
                </th>
                <th scope="col" className="py-1.5 px-2.5 text-right">Value</th>
              </tr>
            </thead>
            <tbody>
              {inspectedClub.players.map((p) => (
                <tr
                  key={p.id}
                  onClick={() => onSelectPlayer?.(p.id)}
                  className={onSelectPlayer ? 'cursor-pointer' : undefined}
                >
                  <td className="py-1.5 px-2.5 font-semibold text-white">
                    {p.name}
                    {p.injured_days > 0 && (
                      <span className="ml-1.5 text-[10px] font-mono-num text-[#f09294]">INJ</span>
                    )}
                    {(p.suspended_matches ?? 0) > 0 && (
                      <span className="ml-1.5 text-[10px] font-mono-num text-[#f0c766]">SUS</span>
                    )}
                  </td>
                  <td className="py-1.5 px-1.5">
                    <span className={`px-1.5 py-0.5 border text-[10px] font-bold ${posBadgeClass(p.position)}`}>
                      {p.position}
                    </span>
                  </td>
                  <td className="py-1.5 px-1.5 text-right font-mono-num text-[#9da4b0]">{p.age}</td>
                  <td className="py-1.5 px-2 text-right font-mono-num text-[#eceef2]">
                    {p.current_ability !== null
                      ? p.current_ability
                      : `${p.scout_estimate.ability_low}–${p.scout_estimate.ability_high}`}
                  </td>
                  <td className="py-1.5 px-2.5 text-right font-mono-num text-[#5ce09e]">
                    {formatMoney(p.market_value)}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </aside>
    )}
    </div>
  </div>
  );
};

/* ========================= VALORIA FA CUP BRACKET ========================= */
export const CupBracketView: React.FC<{
  clubsMap: Record<string, { short_name: string; primary_color: string; secondary_color: string }>;
}> = ({ clubsMap }) => {
  const [bracket, setBracket] = useState<CupBracketData | null>(null);
  const [loadError, setLoadError] = useState<string>('');

  const loadBracket = () => {
    setLoadError('');
    rpc<CupBracketData>('get_cup_bracket')
      .then(setBracket)
      .catch((e) => setLoadError(e?.message || 'Unable to load cup bracket'));
  };

  useEffect(() => {
    loadBracket();
  }, []);

  if (loadError) {
    return (
      <div className="p-4 flex items-center gap-3 text-xs text-[#f09294]">
        <span>{loadError}</span>
        <button type="button" onClick={loadBracket} className="ofm-btn py-1 px-2.5">
          Retry
        </button>
      </div>
    );
  }
  if (!bracket) {
    return <div className="text-[#666e7d] text-xs p-4">Loading domestic knockout cup bracket...</div>;
  }

  return (
    <div className="h-full flex flex-col gap-2.5 min-h-0">
      <div className="ofm-panel px-3.5 py-2 flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-baseline gap-3">
          <h2 className="font-display text-xl font-bold uppercase text-white tracking-[0.04em]">
            {bracket.cup_name} — {bracket.season}
          </h2>
          <span className="text-[11px] text-[#7c8494]">
            Single-Elimination Knockout • Extra Time &amp; Penalties • $4.0M Winner Prize
          </span>
        </div>
        {bracket.winner_name && (
          <span className="px-2.5 py-1 bg-[#262013] border border-[#665022] text-[#e8c664] text-[11px] font-bold uppercase tracking-wider">
            Champions: {bracket.winner_name}
          </span>
        )}
      </div>

      <div className="flex-1 min-h-0 overflow-x-auto overflow-y-auto pb-1">
        <div className="flex gap-3 min-w-max h-full items-start">
          {bracket.rounds.map((round) => (
            <section key={round.round_label} className="w-72 shrink-0 ofm-panel flex flex-col max-h-full">
              <div className="ofm-panel-head">
                <span className="text-white">{round.round_label}</span>
                <span className="font-mono-num text-[#666e7d]">{round.date}</span>
              </div>
              <div className="divide-y divide-[#1f232b] overflow-y-auto">
                {round.ties.map((tie) => {
                  const done = tie.status === 'Completed';
                  const homeWon =
                    done &&
                    ((tie.home_goals ?? 0) > (tie.away_goals ?? 0) ||
                      ((tie.home_goals ?? 0) === (tie.away_goals ?? 0) &&
                        (tie.penalties_home ?? 0) > (tie.penalties_away ?? 0)));
                  const awayWon = done && !homeWon;
                  const hVis = clubsMap[tie.home_club_id];
                  const aVis = clubsMap[tie.away_club_id];

                  return (
                    <div
                      key={tie.id}
                      className={`px-3.5 py-2.5 text-[13px] font-mono-num ${
                        tie.is_user_match ? 'bg-[#1e2430] ring-1 ring-inset ring-[#4a566e]' : 'bg-[#14171f]'
                      }`}
                    >
                      <div className="flex items-center justify-between gap-2 py-1">
                        <div className="flex items-center gap-2.5 min-w-0 font-sans">
                          <ClubCrest
                            clubId={tie.home_club_id}
                            shortName={hVis?.short_name || tie.home_short}
                            primary={hVis?.primary_color || tie.home_color}
                            secondary={hVis?.secondary_color || '#f8fafc'}
                            size={22}
                          />
                          <span
                            className={`truncate ${
                              homeWon ? 'text-white font-bold' : done ? 'text-[#848d9e]' : 'text-[#e2e7f0]'
                            }`}
                          >
                            {tie.home_name}
                          </span>
                        </div>
                        <span className={`font-bold ${homeWon ? 'text-[#5ce09e]' : 'text-[#9aa3b2]'}`}>
                          {done ? tie.home_goals : '–'}
                        </span>
                      </div>

                      <div className="flex items-center justify-between gap-2 py-1">
                        <div className="flex items-center gap-2.5 min-w-0 font-sans">
                          <ClubCrest
                            clubId={tie.away_club_id}
                            shortName={aVis?.short_name || tie.away_short}
                            primary={aVis?.primary_color || tie.away_color}
                            secondary={aVis?.secondary_color || '#f8fafc'}
                            size={22}
                          />
                          <span
                            className={`truncate ${
                              awayWon ? 'text-white font-bold' : done ? 'text-[#848d9e]' : 'text-[#e2e7f0]'
                            }`}
                          >
                            {tie.away_name}
                          </span>
                        </div>
                        <span className={`font-bold ${awayWon ? 'text-[#5ce09e]' : 'text-[#9aa3b2]'}`}>
                          {done ? tie.away_goals : '–'}
                        </span>
                      </div>

                      {done && (tie.went_to_extra_time || tie.penalties_home !== null) && (
                        <div className="mt-1 text-xs font-bold text-[#e0b248] text-right">
                          {tie.penalties_home !== null && tie.penalties_away !== null
                            ? `PENS ${tie.penalties_home} – ${tie.penalties_away}`
                            : 'AET'}
                        </div>
                      )}
                    </div>
                  );
                })}
              </div>
            </section>
          ))}
        </div>
      </div>
    </div>
  );
};

/* ========================= FIXTURES ========================= */
export const FixturesView: React.FC = () => {
  const [onlyUser, setOnlyUser] = useState(true);
  const [compFilter, setCompFilter] = useState<string>('ALL');
  const [competitions, setCompetitions] = useState<CompetitionInfo[]>([]);
  const [cupName, setCupName] = useState<string>('Domestic Cup');
  const [fixtures, setFixtures] = useState<FixtureRow[]>([]);
  const [loadError, setLoadError] = useState<string>('');

  const loadFixtures = () => {
    setLoadError('');
    rpc<{ fixtures: FixtureRow[]; competitions?: CompetitionInfo[]; cup_name?: string }>('get_fixtures', {
      only_user: onlyUser,
      competition_id: onlyUser ? undefined : compFilter,
    })
      .then((res) => {
        setFixtures(res.fixtures);
        if (res.competitions) setCompetitions(res.competitions);
        if (res.cup_name) setCupName(res.cup_name);
      })
      .catch((e) => setLoadError(e?.message || 'Failed to load schedule'));
  };

  useEffect(() => {
    loadFixtures();
  }, [onlyUser, compFilter]);

  return (
    <div className="h-full flex flex-col gap-2.5">
      <div className="ofm-panel px-3.5 py-2 flex flex-wrap items-center justify-between gap-3">
        <h2 className="font-display text-xl font-bold uppercase text-white tracking-[0.04em]">
          Schedule &amp; Results
        </h2>
        <div className="flex items-center gap-3">
          {!onlyUser && competitions.length > 0 && (
            <select
              value={compFilter}
              onChange={(e) => setCompFilter(e.target.value)}
              className="ofm-select"
            >
              <option value="ALL">All Competitions</option>
              {competitions.map((c) => (
                <option key={c.id} value={c.id}>
                  Tier {c.tier}: {c.name}
                </option>
              ))}
              <option value="comp_valoria_cup">{cupName}</option>
            </select>
          )}
          <label className="inline-flex items-center gap-2 text-xs text-[#d8dce3] cursor-pointer">
            <input
              type="checkbox"
              checked={onlyUser}
              onChange={(e) => setOnlyUser(e.target.checked)}
              className="w-3.5 h-3.5"
            />
            My Club Only
          </label>
        </div>
      </div>

      {loadError && (
        <div className="px-3.5 py-2 bg-[#291517] border border-[#61272b] text-[#f0a5a8] text-xs flex items-center justify-between">
          <span>{loadError}</span>
          <button type="button" onClick={loadFixtures} className="ofm-btn py-1 px-2 text-xs">
            Retry
          </button>
        </div>
      )}

      <div className="flex-1 min-h-0 ofm-panel overflow-auto">
        <table className="ofm-table">
          <thead className="sticky top-0 z-10">
            <tr>
              <th scope="col" className="py-2 px-3 text-left">Competition / Round</th>
              <th scope="col" className="py-2 px-3 text-left">Date</th>
              <th scope="col" className="py-2 px-3 text-right">Home</th>
              <th scope="col" className="py-2 px-3 text-center">Score</th>
              <th scope="col" className="py-2 px-3 text-left">Away</th>
              <th scope="col" className="py-2 px-3 text-right">xG</th>
            </tr>
          </thead>
          <tbody>
            {fixtures.map((f) => (
              <tr
                key={f.id}
                style={f.is_user_match ? { backgroundColor: '#1a1e26' } : undefined}
              >
                <td className="py-2 px-3 font-semibold">
                  {f.is_knockout ? (
                    <span className="px-1.5 py-0.5 bg-[#262013] border border-[#665022] text-[#e8c664] text-[10px] font-bold uppercase">
                      FA Cup • {f.round_label || 'KO'}
                    </span>
                  ) : (
                    <span className="text-[#9da4b0] font-mono-num">
                      MD {f.matchday}
                      {!onlyUser && f.competition_name ? ` • ${f.competition_name}` : ''}
                    </span>
                  )}
                </td>
                <td className="py-2 px-3 font-mono-num text-[#7c8494]">{f.date}</td>
                <td className="py-2 px-3 text-right font-semibold text-[#eceef2]">{f.home_name}</td>
                <td className="py-2 px-3 text-center font-mono-num">
                  {f.status === 'Completed' ? (
                    <span className="inline-flex items-center gap-1.5 px-2 py-0.5 bg-[#0f1115] border border-[#303542] font-bold text-white">
                      {f.home_goals} – {f.away_goals}
                      {f.penalties_home !== null &&
                      f.penalties_home !== undefined &&
                      f.penalties_away !== null &&
                      f.penalties_away !== undefined ? (
                        <span className="text-[10px] text-[#d4a238]">
                          P {f.penalties_home}-{f.penalties_away}
                        </span>
                      ) : f.went_to_extra_time ? (
                        <span className="text-[10px] text-[#d4a238]">AET</span>
                      ) : null}
                    </span>
                  ) : (
                    <span className="text-[#666e7d]">vs</span>
                  )}
                </td>
                <td className="py-2 px-3 text-left font-semibold text-[#eceef2]">{f.away_name}</td>
                <td className="py-2 px-3 text-right font-mono-num text-[#9da4b0]">
                  {f.home_xg !== null && f.away_xg !== null
                    ? `${f.home_xg.toFixed(2)} – ${f.away_xg.toFixed(2)}`
                    : '—'}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
};

/* ========================= TRANSFER MARKET & SCOUTING ========================= */
export const TransfersView: React.FC<{
  onSelectPlayer: (pid: string) => void;
  onRefreshDashboard: () => void;
}> = ({ onSelectPlayer, onRefreshDashboard }) => {
  const [subTab, setSubTab] = useState<'market' | 'bids' | 'scouts'>('market');
  const [query, setQuery] = useState('');
  const [pos, setPos] = useState('ALL');
  const [leagueFilter, setLeagueFilter] = useState('ALL');
  const [maxValue, setMaxValue] = useState<string>('0');
  const [maxAge, setMaxAge] = useState<string>('0');
  const [listedOnly, setListedOnly] = useState(false);
  const [sortBy, setSortBy] = useState<'ca' | 'pa' | 'value' | 'age' | 'knowledge' | 'name' | 'club'>('ca');
  const [sortDir, setSortDir] = useState<'asc' | 'desc'>('desc');
  const [page, setPage] = useState<number>(1);
  const [market, setMarket] = useState<any>(null);
  const [selected, setSelected] = useState<any>(null);
  const [fee, setFee] = useState('0');
  const [wage, setWage] = useState('25000');
  const [isLoan, setIsLoan] = useState(false);
  const [msg, setMsg] = useState<{ ok: boolean; text: string } | null>(null);

  const loadMarket = async (overridePage?: number) => {
    try {
      const parsedMaxVal = Number.parseInt(maxValue, 10);
      const parsedMaxAge = Number.parseInt(maxAge, 10);
      const res = await rpc<any>('get_transfer_market', {
        query,
        position: pos,
        league_id: leagueFilter,
        free_agents_only: leagueFilter === 'FREE',
        max_value: parsedMaxVal > 0 ? parsedMaxVal : undefined,
        max_age: parsedMaxAge > 0 ? parsedMaxAge : undefined,
        listed_only: listedOnly,
        sort_by: sortBy,
        sort_dir: sortDir,
        page: overridePage ?? page,
        page_size: 50,
      });
      setMarket(res);
      if (typeof res?.page === 'number') setPage(res.page);
    } catch (e: any) {
      setMsg({ ok: false, text: e?.message || 'Unable to load transfer market' });
    }
  };

  useEffect(() => {
    loadMarket(1);
  }, [pos, leagueFilter, maxValue, maxAge, listedOnly, sortBy, sortDir]);

  const toggleSort = (col: 'ca' | 'pa' | 'value' | 'age' | 'knowledge' | 'name' | 'club') => {
    if (sortBy === col) {
      setSortDir((d) => (d === 'desc' ? 'asc' : 'desc'));
    } else {
      setSortBy(col);
      setSortDir(col === 'name' || col === 'age' || col === 'club' ? 'asc' : 'desc');
    }
  };

  const renderSortTh = (
    col: 'ca' | 'pa' | 'value' | 'age' | 'knowledge' | 'name' | 'club',
    label: string,
    alignRight = false
  ) => (
    <th
      scope="col"
      className="sortable-th"
      aria-sort={sortBy === col ? (sortDir === 'asc' ? 'ascending' : 'descending') : undefined}
    >
      <button
        type="button"
        aria-description="Sortable"
        onClick={() => toggleSort(col)}
        className={alignRight ? 'justify-end' : 'justify-start'}
      >
        {label}
      </button>
    </th>
  );

  const chooseTarget = (p: any) => {
    setSelected(p);
    setIsLoan(false);
    setFee(p.is_free_agent ? '0' : String(Math.round((p.market_value * 1.1) / 50000) * 50000));
    setWage(String(Math.max(15000, p.weekly_wage + 5000)));
    setMsg(null);
  };

  const submitOffer = async () => {
    if (!selected) return;
    const parsedFee = selected.is_free_agent ? 0 : Number.parseInt(fee, 10);
    const parsedWage = Number.parseInt(wage, 10);
    if (!Number.isFinite(parsedFee) || parsedFee < 0) {
      setMsg({ ok: false, text: 'Transfer fee must be 0 or greater.' });
      return;
    }
    if (!Number.isFinite(parsedWage) || parsedWage <= 0) {
      setMsg({ ok: false, text: 'Weekly salary offer must be positive.' });
      return;
    }
    try {
      const res = await rpc<{ accepted: boolean; message: string }>('make_transfer_offer', {
        player_id: selected.id,
        fee: parsedFee,
        weekly_wage: parsedWage,
        contract_years: 3,
        is_loan: selected.is_free_agent ? false : isLoan,
      });
      setMsg({ ok: res.accepted, text: res.message });
      if (res.accepted) {
        setSelected(null);
        onRefreshDashboard();
        loadMarket();
      }
    } catch (e: any) {
      setMsg({ ok: false, text: e?.message || 'Unable to submit offer' });
    }
  };

  const handleAssignScout = async (playerId: string) => {
    try {
      await rpc('assign_scout', { player_id: playerId });
      setMsg({ ok: true, text: 'Scout assigned — report will progress each matchday.' });
      await loadMarket();
    } catch (e: any) {
      setMsg({ ok: false, text: e?.message || 'Unable to assign scout' });
    }
  };

  const handleCancelScout = async (assignmentId: string) => {
    try {
      await rpc('cancel_scout_assignment', { assignment_id: assignmentId });
      await loadMarket();
    } catch (e: any) {
      setMsg({ ok: false, text: e?.message || 'Unable to cancel scouting assignment' });
    }
  };

  const handleRespondBid = async (bidId: string, accept: boolean) => {
    try {
      const res = await rpc<{ message: string }>('respond_incoming_bid', { bid_id: bidId, accept });
      setMsg({ ok: true, text: res.message });
      onRefreshDashboard();
      await loadMarket();
    } catch (e: any) {
      setMsg({ ok: false, text: e?.message || 'Unable to process bid' });
    }
  };

  const windowStatus: TransferWindowStatus | undefined = market?.transfer_window;
  const incomingBids: IncomingTransferBid[] = market?.incoming_bids || [];
  const pendingBids = incomingBids.filter((b) => b.status === 'Pending');
  const assignments: ScoutingAssignment[] = market?.scouting_assignments || [];
  const activeScouts = assignments.filter((a) => !a.completed).length;

  return (
    <div className="h-full flex flex-col gap-2.5 min-h-0">
      {/* Top Sub-Navigation & Transfer Window Status */}
      <div className="ofm-panel px-4 py-2.5 flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-3">
          <div className="inline-flex border border-[#353b4a] bg-[#11141a] rounded-[4px] overflow-hidden">
            <button
              type="button"
              onClick={() => setSubTab('market')}
              className={`px-3.5 py-1.5 text-xs font-bold uppercase tracking-[0.05em] cursor-pointer ${
                subTab === 'market' ? 'bg-[#252b37] text-white' : 'text-[#8e97a8] hover:text-white'
              }`}
            >
              Scouting Database
            </button>
            <button
              type="button"
              onClick={() => setSubTab('bids')}
              className={`px-3.5 py-1.5 text-xs font-bold uppercase tracking-[0.05em] cursor-pointer ${
                subTab === 'bids' ? 'bg-[#252b37] text-white' : 'text-[#8e97a8] hover:text-white'
              }`}
            >
              Incoming Bids &amp; Feed ({pendingBids.length})
            </button>
            <button
              type="button"
              onClick={() => setSubTab('scouts')}
              className={`px-3.5 py-1.5 text-xs font-bold uppercase tracking-[0.05em] cursor-pointer ${
                subTab === 'scouts' ? 'bg-[#252b37] text-white' : 'text-[#8e97a8] hover:text-white'
              }`}
            >
              Scout Assignments ({activeScouts}/5)
            </button>
          </div>

          {windowStatus && (
            <span
              className={`px-2.5 py-1 text-xs font-bold uppercase tracking-[0.06em] border rounded-[3px] ${
                windowStatus.is_open
                  ? 'bg-[#162920] border-[#2b6347] text-[#5ce09e]'
                  : 'bg-[#2c2414] border-[#7a6028] text-[#f0c766]'
              }`}
              title={windowStatus.next_window_hint}
            >
              {windowStatus.label}
            </span>
          )}
        </div>

        <div className="flex items-center gap-4 text-[13px] font-mono-num">
          <div>
            <span className="text-xs uppercase tracking-[0.06em] text-[#848d9e] mr-2 font-sans font-bold">
              Transfer
            </span>
            <span className="font-bold text-[#5ce09e]">
              {market ? formatMoney(market.transfer_budget) : '—'}
            </span>
          </div>
          <div className="h-4 w-px bg-[#292e3a]" />
          <div>
            <span className="text-xs uppercase tracking-[0.06em] text-[#848d9e] mr-2 font-sans font-bold">
              Wage Room
            </span>
            <span className="font-bold text-white">
              {market ? `${formatMoney(market.wage_budget_weekly - market.current_wage_bill)}/wk` : '—'}
            </span>
          </div>
        </div>
      </div>

      {msg && (
        <div
          className={`px-3.5 py-2 text-xs border ${
            msg.ok
              ? 'bg-[#14241c] border-[#26573f] text-[#8be3b5]'
              : 'bg-[#291517] border-[#61272b] text-[#f0a5a8]'
          }`}
        >
          {msg.text}
        </div>
      )}

      {subTab === 'market' && (
        <>
          <div className="ofm-panel px-3.5 py-2 flex flex-wrap items-center justify-between gap-2">
            <div className="flex flex-wrap items-center gap-2">
              <div className="relative">
                <Search className="w-3.5 h-3.5 text-[#666e7d] absolute left-2.5 top-1/2 -translate-y-1/2" />
                <input
                  value={query}
                  onChange={(e) => setQuery(e.target.value)}
                  onKeyDown={(e) => e.key === 'Enter' && loadMarket(1)}
                  placeholder="Search player, club or nation..."
                  className="ofm-input pl-8 w-52"
                />
              </div>
              <select
                aria-label="Position filter"
                value={pos}
                onChange={(e) => setPos(e.target.value)}
                className="ofm-select"
              >
                {['ALL', 'GK', 'LB', 'CB', 'RB', 'LWB', 'RWB', 'DM', 'CM', 'LM', 'RM', 'AM', 'LW', 'RW', 'ST'].map((p) => (
                  <option key={p} value={p}>{p === 'ALL' ? 'All Pos' : p}</option>
                ))}
              </select>
              <select
                aria-label="Competition or Free Agents filter"
                value={leagueFilter}
                onChange={(e) => setLeagueFilter(e.target.value)}
                className="ofm-select"
              >
                <option value="ALL">All Leagues &amp; Free Agents</option>
                {(market?.competitions || []).map((c: CompetitionInfo) => (
                  <option key={c.id} value={c.id}>
                    Tier {c.tier}: {c.name}
                  </option>
                ))}
                <option value="FREE">Free Agents Only</option>
              </select>
              <select
                aria-label="Maximum valuation filter"
                value={maxValue}
                onChange={(e) => setMaxValue(e.target.value)}
                className="ofm-select"
              >
                <option value="0">Any Value</option>
                <option value="1000000">Max $1.0M</option>
                <option value="2500000">Max $2.5M</option>
                <option value="5000000">Max $5.0M</option>
                <option value="10000000">Max $10M</option>
                <option value="25000000">Max $25M</option>
              </select>
              <select
                aria-label="Maximum age filter"
                value={maxAge}
                onChange={(e) => setMaxAge(e.target.value)}
                className="ofm-select"
              >
                <option value="0">Any Age</option>
                {[18, 21, 23, 25, 28, 30, 33].map((a) => (
                  <option key={a} value={String(a)}>
                    Max Age {a}
                  </option>
                ))}
              </select>
              <label className="inline-flex items-center gap-1.5 text-xs text-[#d8dce3] cursor-pointer px-1">
                <input
                  type="checkbox"
                  checked={listedOnly}
                  onChange={(e) => setListedOnly(e.target.checked)}
                />
                Listed / Free
              </label>
              <button type="button" onClick={() => loadMarket(1)} className="ofm-btn py-1.5 px-3">
                Search
              </button>
            </div>
            <div className="flex items-center gap-2 text-[11px] font-mono-num text-[#8e97a8]">
              <span>
                {market?.total_matching ?? (market?.players?.length || 0)} MATCHING
              </span>
              {(market?.total_pages ?? 1) > 1 && (
                <div className="inline-flex items-center gap-1">
                  <button
                    type="button"
                    disabled={page <= 1}
                    onClick={() => loadMarket(page - 1)}
                    className="ofm-btn py-0.5 px-2 text-[11px]"
                  >
                    Prev
                  </button>
                  <span className="px-1.5 text-[#d8dce3]">
                    {market.page} / {market.total_pages}
                  </span>
                  <button
                    type="button"
                    disabled={page >= (market?.total_pages ?? 1)}
                    onClick={() => loadMarket(page + 1)}
                    className="ofm-btn py-0.5 px-2 text-[11px]"
                  >
                    Next
                  </button>
                </div>
              )}
            </div>
          </div>

          <div className="flex-1 min-h-0 grid grid-cols-12 gap-3">
            <div className="col-span-8 ofm-panel overflow-auto">
              <table className="ofm-table">
                <caption className="sr-only">Scouting and transfer targets database</caption>
                <thead className="sticky top-0 z-10">
                  <tr>
                    {renderSortTh('name', 'Player')}
                    <th scope="col" className="py-2 px-2 text-left">Pos</th>
                    {renderSortTh('age', 'Age', true)}
                    {renderSortTh('club', 'Club')}
                    <th scope="col" className="py-2 px-2 text-center">Rec</th>
                    {renderSortTh('knowledge', 'Know', true)}
                    {renderSortTh('ca', 'CA Est.', true)}
                    {renderSortTh('pa', 'PA Est.', true)}
                    {renderSortTh('value', 'Value', true)}
                  </tr>
                </thead>
                <tbody>
                  {(market?.players || []).map((p: any) => (
                    <tr
                      key={p.id}
                      onClick={() => chooseTarget(p)}
                      className="cursor-pointer"
                      style={selected?.id === p.id ? { backgroundColor: '#1f242e' } : undefined}
                    >
                      <td className="py-2 px-3 font-semibold text-white">
                        <span>{p.name}</span>
                        {p.transfer_listed && (
                          <span className="ml-1.5 px-1 py-0.5 bg-[#2b2029] border border-[#6e3b5c] text-[#f0a5d8] text-[9px] font-bold uppercase rounded-[2px]">
                            LST
                          </span>
                        )}
                        {!p.transfer_listed && p.loan_listed && (
                          <span className="ml-1.5 px-1 py-0.5 bg-[#1c2633] border border-[#3b5a7a] text-[#9ec7f0] text-[9px] font-bold uppercase rounded-[2px]">
                            LOAN
                          </span>
                        )}
                      </td>
                      <td className="py-2 px-2">
                        <span className={`px-1.5 py-0.5 border text-[10px] font-bold ${posBadgeClass(p.position)}`}>
                          {p.position}
                        </span>
                      </td>
                      <td className="py-2 px-2 text-right font-mono-num text-[#9da4b0]">{p.age}</td>
                      <td className="py-2 px-2 text-[#9da4b0] truncate max-w-[130px]">{p.club_name}</td>
                      <td className="py-2 px-2 text-center font-mono-num font-bold">
                        <span
                          className={
                            p.scout_grade?.startsWith('A')
                              ? 'text-[#5ce09e]'
                              : p.scout_grade === 'B'
                              ? 'text-[#d4a238]'
                              : 'text-[#7c8494]'
                          }
                        >
                          {p.scout_grade || 'B'}
                        </span>
                      </td>
                      <td className="py-2 px-2 text-right font-mono-num text-[#7c8494]">
                        {p.knowledge_pct ?? 30}%
                      </td>
                      <td className="py-2 px-2 text-right font-mono-num text-[#eceef2]">
                        {p.exact_ca !== null && p.exact_ca !== undefined
                          ? p.exact_ca
                          : `${p.scout_estimate.ability_low}–${p.scout_estimate.ability_high}`}
                      </td>
                      <td className="py-2 px-2 text-right font-mono-num text-[#7c8494]">
                        {p.scout_estimate.potential_low}–{p.scout_estimate.potential_high}
                      </td>
                      <td className="py-2 px-3 text-right font-mono-num font-bold text-[#5ce09e]">
                        {p.is_free_agent ? 'FREE' : formatMoney(p.market_value)}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>

            <div className="col-span-4 ofm-panel flex flex-col overflow-hidden">
              <div className="ofm-panel-head">
                <span>Negotiation &amp; Scouting Desk</span>
              </div>
              <div className="p-3.5 space-y-3 text-xs flex-1 overflow-y-auto">
                {selected ? (
                  <>
                    <div className="p-3 bg-[#0f1115] border border-[#262a33]">
                      <div className="flex items-center justify-between">
                        <div className="font-display text-lg font-bold uppercase text-white">{selected.name}</div>
                        <span className="font-mono-num text-xs font-bold text-[#5ce09e]">
                          GRADE {selected.scout_grade} ({selected.knowledge_pct}%)
                        </span>
                      </div>
                      <div className="text-[#9da4b0] mt-0.5">
                        {selected.position} • Age {selected.age} • {selected.club_name}
                      </div>
                      {selected.scout_strengths?.length > 0 && (
                        <div className="mt-2 pt-2 border-t border-[#1f232b] text-[11px]">
                          <span className="text-[#5ce09e] font-semibold">Strengths: </span>
                          <span className="text-[#c5cbd6]">{selected.scout_strengths.join(', ')}</span>
                        </div>
                      )}
                      {selected.scout_weaknesses?.length > 0 && (
                        <div className="mt-1 text-[11px]">
                          <span className="text-[#e38688] font-semibold">Weaknesses: </span>
                          <span className="text-[#9da4b0]">{selected.scout_weaknesses.join(', ')}</span>
                        </div>
                      )}
                    </div>

                    {selected.knowledge_pct < 100 && (() => {
                      const alreadyAssigned = assignments.some(
                        (a) => a.player_id === selected.id && !a.completed
                      );
                      return (
                        <button
                          type="button"
                          disabled={alreadyAssigned}
                          onClick={() => handleAssignScout(selected.id)}
                          className="ofm-btn w-full text-[#d4a238]"
                        >
                          {alreadyAssigned ? 'Scout Assigned (In Progress)' : 'Assign Scout for Full 100% Report'}
                        </button>
                      );
                    })()}

                    <div>
                      <label className="block text-[10px] uppercase tracking-[0.08em] text-[#7c8494] mb-1">
                        {selected.is_free_agent ? 'Transfer Fee (Free Agent)' : 'Transfer / Loan Fee ($)'}
                      </label>
                      <input
                        type="number"
                        min={0}
                        step={50000}
                        disabled={selected.is_free_agent}
                        value={selected.is_free_agent ? '0' : fee}
                        onChange={(e) => setFee(e.target.value)}
                        className="ofm-input w-full font-mono-num disabled:opacity-50"
                      />
                    </div>
                    <div>
                      <label className="block text-[10px] uppercase tracking-[0.08em] text-[#7c8494] mb-1">
                        Weekly Salary Offer ($)
                      </label>
                      <input
                        type="number"
                        min={1000}
                        step={500}
                        value={wage}
                        onChange={(e) => setWage(e.target.value)}
                        className="ofm-input w-full font-mono-num"
                      />
                    </div>
                    {!selected.is_free_agent && (
                      <label className="inline-flex items-center gap-2 text-[#d8dce3] cursor-pointer">
                        <input type="checkbox" checked={isLoan} onChange={(e) => setIsLoan(e.target.checked)} />
                        Propose Season Loan Instead
                      </label>
                    )}
                    <button type="button" onClick={submitOffer} className="ofm-btn-primary w-full py-2">
                      Submit Official Offer
                    </button>
                    <button type="button" onClick={() => onSelectPlayer(selected.id)} className="ofm-btn w-full">
                      Inspect Full Dossier
                    </button>
                  </>
                ) : (
                  <p className="text-[#7c8494] leading-relaxed">
                    Select any player to assign scouts (narrowing fog-of-war CA/PA ranges over weekly matchdays) or
                    negotiate a permanent transfer, loan, or free-agent signing.
                  </p>
                )}
              </div>
            </div>
          </div>
        </>
      )}

      {subTab === 'bids' && (
        <div className="flex-1 min-h-0 grid grid-cols-12 gap-3">
          <section className="col-span-6 ofm-panel flex flex-col min-h-0 overflow-hidden">
            <div className="ofm-panel-head">
              <span>Incoming AI Transfer Bids</span>
              <span className="font-mono-num text-[#666e7d]">{pendingBids.length} PENDING</span>
            </div>
            <div className="flex-1 overflow-y-auto divide-y divide-[#1f232b]">
              {incomingBids.length === 0 ? (
                <div className="p-6 text-xs text-[#666e7d]">
                  No incoming bids from AI clubs yet. Autonomous AI clubs actively submit offers during open Summer
                  (August) and Winter (January) windows.
                </div>
              ) : (
                incomingBids.map((b) => (
                  <div key={b.id} className="p-3.5 flex items-center justify-between gap-3">
                    <div>
                      <div className="text-xs font-bold text-white flex items-center gap-1.5">
                        {b.is_loan && (
                          <span className="px-1.5 py-0.5 text-[10px] font-bold uppercase tracking-wider bg-[#172330] border border-[#2f5a85] text-[#6baee8]">
                            Loan
                          </span>
                        )}
                        <span>
                          {b.buyer_club_name} → {b.player_name} ({b.player_position})
                        </span>
                      </div>
                      <div className="text-[11px] font-mono-num text-[#9da4b0] mt-0.5">
                        {b.is_loan ? 'Loan fee' : 'Offer'}:{' '}
                        <span className="text-[#5ce09e] font-bold">{formatMoney(b.offered_fee)}</span> • Wage:{' '}
                        <span className="text-[#e2e7f0] font-bold">{formatMoney(b.proposed_wage)}/w</span> •{' '}
                        {b.date}
                      </div>
                    </div>
                    {b.status === 'Pending' ? (
                      <div className="flex items-center gap-1.5 shrink-0">
                        <button
                          type="button"
                          onClick={() => handleRespondBid(b.id, true)}
                          className="ofm-btn-primary py-1 px-2.5 text-[11px]"
                        >
                          Accept
                        </button>
                        <button
                          type="button"
                          onClick={() => handleRespondBid(b.id, false)}
                          className="ofm-btn py-1 px-2.5 text-[11px] text-[#e38688]"
                        >
                          Reject
                        </button>
                      </div>
                    ) : (
                      <span
                        className={`text-[10px] font-bold uppercase tracking-wider px-2 py-0.5 border ${
                          b.status === 'Accepted'
                            ? 'bg-[#14241c] border-[#26573f] text-[#5ce09e]'
                            : 'bg-[#232730] border-[#373c48] text-[#7c8494]'
                        }`}
                      >
                        {b.status}
                      </span>
                    )}
                  </div>
                ))
              )}
            </div>
          </section>

          <section className="col-span-6 ofm-panel flex flex-col min-h-0 overflow-hidden">
            <div className="ofm-panel-head">
              <span>World Transfer Activity Feed</span>
              <span className="font-mono-num text-[#666e7d]">{market?.recent_transfers?.length || 0} DEALS</span>
            </div>
            <div className="flex-1 overflow-auto">
              <table className="ofm-table">
                <thead>
                  <tr>
                    <th scope="col" className="py-2 px-3 text-left">Date</th>
                    <th scope="col" className="py-2 px-2 text-left">Player</th>
                    <th scope="col" className="py-2 px-2 text-left">From → To</th>
                    <th scope="col" className="py-2 px-3 text-right">Fee</th>
                  </tr>
                </thead>
                <tbody>
                  {[...(market?.recent_transfers || [])].reverse().map((tr: any) => (
                    <tr key={tr.id}>
                      <td className="py-1.5 px-3 font-mono-num text-[#7c8494]">{tr.date}</td>
                      <td className="py-1.5 px-2 font-semibold text-white">{tr.player_name}</td>
                      <td className="py-1.5 px-2 text-[#9da4b0]">
                        {tr.from_club_name} → <span className="text-[#eceef2]">{tr.to_club_name}</span>
                      </td>
                      <td className="py-1.5 px-3 text-right font-mono-num font-bold text-[#5ce09e]">
                        {tr.is_loan ? 'LOAN' : tr.fee === 0 ? 'FREE' : formatMoney(tr.fee)}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </section>
        </div>
      )}

      {subTab === 'scouts' && (
        <div className="flex-1 min-h-0 ofm-panel overflow-auto">
          <table className="ofm-table">
            <thead>
              <tr>
                <th scope="col" className="py-2 px-3 text-left">Target Player</th>
                <th scope="col" className="py-2 px-2 text-left">Pos</th>
                <th scope="col" className="py-2 px-2 text-left">Club</th>
                <th scope="col" className="py-2 px-2 text-left">Started</th>
                <th scope="col" className="py-2 px-3 text-left">Knowledge Progress</th>
                <th scope="col" className="py-2 px-3 text-right">Actions</th>
              </tr>
            </thead>
            <tbody>
              {assignments.length === 0 ? (
                <tr>
                  <td colSpan={6} className="p-6 text-center text-[#666e7d]">
                    No scouting assignments active. Select any player in the Scouting Database and click Assign Scout.
                  </td>
                </tr>
              ) : (
                assignments.map((a) => {
                  const pct = Math.round(a.progress * 100);
                  return (
                    <tr key={a.id}>
                      <td className="py-2 px-3 font-semibold text-white">{a.player_name}</td>
                      <td className="py-2 px-2">
                        <span className={`px-1.5 py-0.5 border text-[10px] font-bold ${posBadgeClass(a.player_position)}`}>
                          {a.player_position}
                        </span>
                      </td>
                      <td className="py-2 px-2 text-[#9da4b0]">{a.club_name}</td>
                      <td className="py-2 px-2 font-mono-num text-[#7c8494]">{a.started_date}</td>
                      <td className="py-2 px-3">
                        <div className="flex items-center gap-2">
                          <div className="w-28 h-1.5 bg-[#0c0e11] border border-[#262a33] overflow-hidden">
                            <div
                              className={`h-full ${a.completed ? 'bg-[#229963]' : 'bg-[#d4a238]'}`}
                              style={{ width: `${pct}%` }}
                            />
                          </div>
                          <span className="font-mono-num text-[11px] text-[#eceef2]">
                            {pct}% {a.completed ? '(COMPLETE)' : ''}
                          </span>
                        </div>
                      </td>
                      <td className="py-2 px-3 text-right space-x-2">
                        <button
                          type="button"
                          onClick={() => onSelectPlayer(a.player_id)}
                          className="ofm-btn py-1 px-2 text-[11px]"
                        >
                          Dossier
                        </button>
                        <button
                          type="button"
                          onClick={() => handleCancelScout(a.id)}
                          className="ofm-btn py-1 px-2 text-[11px] text-[#e38688]"
                        >
                          Remove
                        </button>
                      </td>
                    </tr>
                  );
                })
              )}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
};

/* ========================= CLUB INFO & FINANCES / FFP ========================= */
export const ClubInfoView: React.FC<{ onRefreshDashboard?: () => void }> = ({ onRefreshDashboard }) => {
  const [info, setInfo] = useState<any>(null);
  const [finData, setFinData] = useState<{ ffp: FfpReport; ledger: FinancialTransaction[] } | null>(null);
  const [budgetMsg, setBudgetMsg] = useState<{ ok: boolean; text: string } | null>(null);
  const [loadError, setLoadError] = useState<string>('');

  const loadAll = async () => {
    setLoadError('');
    try {
      const [clubInfo, finances] = await Promise.all([
        rpc('get_club_info'),
        rpc<{ ffp: FfpReport; ledger: FinancialTransaction[] }>('get_finances'),
      ]);
      setInfo(clubInfo);
      setFinData(finances);
    } catch (e: any) {
      setLoadError(e?.message || 'Unable to load club information');
    }
  };

  useEffect(() => {
    loadAll();
  }, []);

  const shiftBudget = async (transferDelta: number) => {
    try {
      const res = await rpc<{ ffp: FfpReport }>('adjust_budget_allocation', { transfer_delta: transferDelta });
      setFinData((prev) => (prev ? { ...prev, ffp: res.ffp } : prev));
      setBudgetMsg({
        ok: true,
        text: `Budget reallocated: Transfer ${formatMoney(res.ffp.transfer_budget)} • Wage Cap ${formatMoney(
          res.ffp.wage_budget_weekly
        )}/wk`,
      });
      await loadAll();
      onRefreshDashboard?.();
    } catch (e: any) {
      setBudgetMsg({ ok: false, text: e?.message || 'Budget reallocation rejected' });
    }
  };

  if (loadError) {
    return (
      <div className="p-4 flex items-center gap-3 text-xs text-[#f09294]">
        <span>{loadError}</span>
        <button type="button" onClick={loadAll} className="ofm-btn py-1 px-2.5">
          Retry
        </button>
      </div>
    );
  }
  if (!info) return <div className="text-[#666e7d] text-xs p-4">Loading club details &amp; FFP ledger...</div>;
  const { club } = info;
  const { finances: fin, staff, recruitment: rec } = club;
  const ffp = finData?.ffp;
  const ledger = finData?.ledger || [];

  return (
    <div className="h-full overflow-y-auto pr-1 grid grid-cols-12 gap-3 content-start">
      <section className="col-span-6 ofm-panel overflow-hidden">
        <div className="ofm-panel-head">Club Identity &amp; Facilities</div>
        <div
          className="p-4 flex items-center gap-4 bg-[#171b22] border-b border-[#232830]"
          style={{
            borderTop: `3px solid ${club.primary_color}`,
          }}
        >
          <ClubCrest
            clubId={club.id}
            shortName={club.short_name}
            primary={club.primary_color}
            secondary={club.secondary_color}
            size={62}
          />
          <div>
            <h2 className="font-display text-3xl font-bold uppercase text-white leading-none">{club.name}</h2>
            <p className="text-xs text-[#c5ccd8] mt-1">
              {club.stadium_name} ({club.stadium_capacity.toLocaleString()} capacity) • {club.country}
            </p>
            <p className="text-xs text-[#e0b248] mt-1 font-bold">
              Board Objective: {info.board_expectation_label}
            </p>
          </div>
        </div>
        <div className="p-4 space-y-3.5">
          {[
            ['Training Facilities', club.training_facilities, 20],
            ['Youth Academy', club.youth_facilities, 20],
            ['Club Reputation', Math.round(club.reputation / 100), 100],
          ].map(([label, val, max]) => (
            <div key={String(label)} className="text-[13px]">
              <div className="flex justify-between mb-1.5">
                <span className="text-[#b4bcc9] font-medium">{label}</span>
                <span className="font-mono-num font-bold text-white">
                  {val} / {max}
                </span>
              </div>
              <div className="h-2 bg-[#0e1014] border border-[#292e3a] rounded-[2px] overflow-hidden">
                <div className="h-full bg-[#24ad73]" style={{ width: `${(Number(val) / Number(max)) * 100}%` }} />
              </div>
            </div>
          ))}
        </div>
      </section>

      <section className="col-span-6 ofm-panel overflow-hidden">
        <div className="ofm-panel-head">Coaching Staff &amp; Recruitment</div>
        <div className="grid grid-cols-2 gap-px bg-[#292e3a] font-mono-num text-[13px]">
          {[
            ['Head Coach', staff.head_coach_rating],
            ['Attacking Coach', staff.attacking_coach],
            ['Defensive Coach', staff.defensive_coach],
            ['Fitness Coach', staff.fitness_coach],
            ['Goalkeeping Coach', staff.goalkeeping_coach],
            ['Chief Scout', staff.chief_scout],
            ['Head of Youth', staff.head_of_youth],
            ['Target Age Range', `${rec.target_age_min}–${rec.target_age_max}`],
          ].map(([k, v]) => (
            <div key={String(k)} className="p-3.5 bg-[#14171f] flex justify-between items-center">
              <span className="font-sans text-[#b4bcc9]">{k}</span>
              <span className="font-bold text-white">{typeof v === 'number' ? `${v} / 20` : v}</span>
            </div>
          ))}
        </div>
      </section>

      {/* FFP Compliance & Budget Allocation Desk */}
      {ffp && (
        <section className="col-span-12 ofm-panel overflow-hidden">
          <div className="ofm-panel-head">
            <span>Financial Fair Play (FFP) &amp; Budget Allocation</span>
            <span
              className={`px-2 py-0.5 text-[10px] font-bold border ${
                ffp.status === 'Compliant'
                  ? 'bg-[#14241c] border-[#26573f] text-[#5ce09e]'
                  : ffp.status === 'Watchlist'
                  ? 'bg-[#262013] border-[#665022] text-[#e8c664]'
                  : 'bg-[#291517] border-[#61272b] text-[#e38688]'
              }`}
            >
              FFP: {ffp.status.toUpperCase()}
            </span>
          </div>
          <div className="grid grid-cols-5 gap-px bg-[#262a33] font-mono-num border-b border-[#262a33]">
            {[
              ['Club Balance', formatMoney(fin.balance), 'text-white'],
              ['Transfer Budget', formatMoney(fin.transfer_budget), 'text-[#5ce09e]'],
              ['Weekly Wages', `${formatMoney(info.weekly_wage_bill)} / ${formatMoney(fin.wage_budget_weekly)}`, 'text-[#eceef2]'],
              ['Season Net P/L', formatMoney(ffp.net_result), ffp.net_result >= 0 ? 'text-[#5ce09e]' : 'text-[#e38688]'],
              ['Wage / Rev Ratio', `${ffp.wage_to_revenue_pct.toFixed(1)}%`, ffp.wage_to_revenue_pct > 78 ? 'text-[#e8c664]' : 'text-[#eceef2]'],
            ].map(([k, v, cls]) => (
              <div key={String(k)} className="p-3 bg-[#111318]">
                <div className="text-[10px] font-sans font-bold uppercase tracking-[0.08em] text-[#666e7d]">{k}</div>
                <div className={`text-base font-bold mt-1 ${cls}`}>{v}</div>
              </div>
            ))}
          </div>

          <div className="p-3.5 flex flex-wrap items-center justify-between gap-3 bg-[#0f1115]">
            <p className="text-xs text-[#9da4b0]">{ffp.summary}</p>
            <div className="flex items-center gap-1.5">
              <span className="text-[10px] font-bold uppercase tracking-[0.08em] text-[#666e7d] mr-1">
                Reallocate (52w):
              </span>
              <button type="button" onClick={() => shiftBudget(-2_600_000)} className="ofm-btn py-1 px-2 text-[11px]">
                +$50K/w Wages
              </button>
              <button type="button" onClick={() => shiftBudget(-1_300_000)} className="ofm-btn py-1 px-2 text-[11px]">
                +$25K/w Wages
              </button>
              <button type="button" onClick={() => shiftBudget(1_300_000)} className="ofm-btn py-1 px-2 text-[11px]">
                +$1.3M Transfer
              </button>
              <button type="button" onClick={() => shiftBudget(2_600_000)} className="ofm-btn py-1 px-2 text-[11px]">
                +$2.6M Transfer
              </button>
            </div>
          </div>
          {budgetMsg && (
            <div
              className={`px-3.5 py-2 text-xs border-t border-[#262a33] ${
                budgetMsg.ok ? 'text-[#5ce09e]' : 'text-[#e38688]'
              }`}
            >
              {budgetMsg.text}
            </div>
          )}
        </section>
      )}

      {/* Real Transaction Ledger */}
      <section className="col-span-12 ofm-panel overflow-hidden">
        <div className="ofm-panel-head">
          <span>Season Financial Ledger</span>
          <span className="font-mono-num text-[#666e7d]">{ledger.length} ENTRIES</span>
        </div>
        <div className="max-h-56 overflow-y-auto">
          <table className="ofm-table">
            <thead>
              <tr>
                <th scope="col" className="py-1.5 px-3 text-left">Date</th>
                <th scope="col" className="py-1.5 px-3 text-left">Category</th>
                <th scope="col" className="py-1.5 px-3 text-left">Description</th>
                <th scope="col" className="py-1.5 px-3 text-right">Amount</th>
              </tr>
            </thead>
            <tbody>
              {ledger.length === 0 ? (
                <tr>
                  <td colSpan={4} className="p-4 text-center text-[#666e7d]">
                    Financial transactions will appear here as matches, wages, broadcast payouts, and transfers occur.
                  </td>
                </tr>
              ) : (
                ledger.slice(0, 40).map((tx, idx) => (
                  <tr key={idx}>
                    <td className="py-1.5 px-3 font-mono-num text-[#7c8494]">{tx.date}</td>
                    <td className="py-1.5 px-3 text-[11px] uppercase tracking-wider text-[#9da4b0]">
                      {prettyEnum(tx.category)}
                    </td>
                    <td className="py-1.5 px-3 text-[#d8dce3]">{tx.description}</td>
                    <td
                      className={`py-1.5 px-3 text-right font-mono-num font-bold ${
                        tx.amount >= 0 ? 'text-[#5ce09e]' : 'text-[#e38688]'
                      }`}
                    >
                      {tx.amount >= 0 ? `+${formatMoney(tx.amount)}` : formatMoney(tx.amount)}
                    </td>
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </div>
      </section>
    </div>
  );
};
