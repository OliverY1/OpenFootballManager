import React, { useEffect, useState } from 'react';
import { Search, Building2, Users, ArrowRightLeft, Award } from 'lucide-react';
import { formatMoney, posBadgeClass, rpc } from '../api';
import type { CompetitionInfo, CupBracketData, FixtureRow, LeagueTableRow } from '../types';
import { ClubCrest } from '../components/ClubCrest';

/* ========================= LEAGUE TABLE ========================= */
export const LeagueTableView: React.FC<{
  rows: LeagueTableRow[];
  userClubId: string;
  competition: CompetitionInfo | null;
  competitions: CompetitionInfo[];
  onSelectCompetition: (compId: string) => void;
  clubsMap: Record<string, { short_name: string; primary_color: string; secondary_color: string }>;
}> = ({ rows, userClubId, competition, competitions, onSelectCompetition, clubsMap }) => (
  <div className="h-full flex flex-col gap-3">
    <div className="flex flex-wrap items-center justify-between gap-3">
      <div className="flex items-center gap-3">
        <h2 className="text-lg font-extrabold text-white">
          {competition?.name || 'League'} — Standings
        </h2>
        {competitions.length > 1 && (
          <div className="inline-flex items-center gap-1 p-1 rounded-xl bg-slate-900 border border-slate-800">
            {competitions.map((comp) => (
              <button
                key={comp.id}
                type="button"
                onClick={() => onSelectCompetition(comp.id)}
                className={`px-3 py-1 rounded-lg text-xs font-bold transition-colors cursor-pointer ${
                  competition?.id === comp.id
                    ? 'bg-sky-500/20 text-sky-200 border border-sky-400/40'
                    : 'text-slate-400 hover:text-slate-200 border border-transparent'
                }`}
              >
                Tier {comp.tier}: {comp.name.replace('Valoria ', '')}
              </button>
            ))}
          </div>
        )}
      </div>
      <div className="flex items-center gap-4 text-[11px] text-slate-400">
        <span className="inline-flex items-center gap-1.5">
          <span className="w-2.5 h-2.5 rounded-sm bg-amber-400" /> Champion
        </span>
        {(competition?.promotion_spots ?? 0) > 0 && (
          <span className="inline-flex items-center gap-1.5">
            <span className="w-2.5 h-2.5 rounded-sm bg-emerald-400" /> Promotion (Top {competition?.promotion_spots})
          </span>
        )}
        {(competition?.continental_spots ?? 0) > 0 && (
          <span className="inline-flex items-center gap-1.5">
            <span className="w-2.5 h-2.5 rounded-sm bg-sky-400" /> Continental (Top {competition?.continental_spots})
          </span>
        )}
        {(competition?.relegation_spots ?? 0) > 0 && (
          <span className="inline-flex items-center gap-1.5">
            <span className="w-2.5 h-2.5 rounded-sm bg-rose-500" /> Relegation (Bottom {competition?.relegation_spots})
          </span>
        )}
      </div>
    </div>

    <div className="flex-1 min-h-0 fm-card overflow-auto">
      <table className="w-full text-xs tabular-nums border-collapse">
        <caption className="sr-only">{competition?.name || 'League'} standings</caption>
        <thead className="sticky top-0 bg-[#0d1422] border-b border-slate-800 text-[10px] uppercase tracking-wider text-slate-400">
          <tr>
            <th scope="col" className="py-2.5 px-3 text-left">Pos</th>
            <th scope="col" className="py-2.5 px-3 text-left">Club</th>
            <th scope="col" className="py-2.5 px-2 text-right">P</th>
            <th scope="col" className="py-2.5 px-2 text-right">W</th>
            <th scope="col" className="py-2.5 px-2 text-right">D</th>
            <th scope="col" className="py-2.5 px-2 text-right">L</th>
            <th scope="col" className="py-2.5 px-2 text-right">GF</th>
            <th scope="col" className="py-2.5 px-2 text-right">GA</th>
            <th scope="col" className="py-2.5 px-2 text-right">GD</th>
            <th scope="col" className="py-2.5 px-3 text-right">Pts</th>
            <th scope="col" className="py-2.5 px-3 text-right">Last 5</th>
          </tr>
        </thead>
        <tbody>
          {rows.map((r) => {
            const isUser = r.club_id === userClubId;
            const vis = clubsMap[r.club_id];
            const borderCol =
              r.zone === 'Champion'
                ? 'border-l-amber-400'
                : r.zone === 'Promotion'
                ? 'border-l-emerald-400'
                : r.zone === 'Continental'
                ? 'border-l-sky-400'
                : r.zone === 'Relegation'
                ? 'border-l-rose-500'
                : 'border-l-transparent';
            return (
              <tr
                key={r.club_id}
                className={`border-b border-slate-800/60 border-l-4 ${borderCol} ${
                  isUser ? 'bg-sky-500/12 text-white font-semibold' : 'text-slate-300 hover:bg-slate-800/40'
                }`}
              >
                <td className="py-2.5 px-3 font-bold text-slate-200">{r.position}</td>
                <td className="py-2.5 px-3">
                  <div className="flex items-center gap-2.5">
                    <ClubCrest
                      clubId={r.club_id}
                      shortName={vis?.short_name || r.short_name}
                      primary={vis?.primary_color || '#334155'}
                      secondary={vis?.secondary_color || '#f8fafc'}
                      size={24}
                    />
                    <span className={isUser ? 'text-sky-300 font-bold' : 'text-slate-100 font-medium'}>
                      {r.club_name}
                    </span>
                  </div>
                </td>
                <td className="py-2.5 px-2 text-right">{r.played}</td>
                <td className="py-2.5 px-2 text-right text-emerald-300/90">{r.won}</td>
                <td className="py-2.5 px-2 text-right text-slate-400">{r.drawn}</td>
                <td className="py-2.5 px-2 text-right text-rose-300/90">{r.lost}</td>
                <td className="py-2.5 px-2 text-right">{r.goals_for}</td>
                <td className="py-2.5 px-2 text-right">{r.goals_against}</td>
                <td className="py-2.5 px-2 text-right font-semibold">
                  {r.goal_difference >= 0 ? `+${r.goal_difference}` : r.goal_difference}
                </td>
                <td className="py-2.5 px-3 text-right text-sm font-extrabold text-white">{r.points}</td>
                <td className="py-2.5 px-3 text-right">
                  <div className="inline-flex gap-1">
                    {r.recent_form.map((f, idx) => (
                      <span
                        key={idx}
                        className={`w-4 h-4 rounded text-[9px] font-bold inline-flex items-center justify-center ${
                          f === 'W'
                            ? 'bg-emerald-500/25 text-emerald-300'
                            : f === 'D'
                            ? 'bg-slate-600/40 text-slate-300'
                            : 'bg-rose-500/25 text-rose-300'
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
  </div>
);

/* ========================= VALORIA FA CUP BRACKET ========================= */
export const CupBracketView: React.FC<{
  clubsMap: Record<string, { short_name: string; primary_color: string; secondary_color: string }>;
}> = ({ clubsMap }) => {
  const [bracket, setBracket] = useState<CupBracketData | null>(null);

  useEffect(() => {
    rpc<CupBracketData>('get_cup_bracket')
      .then(setBracket)
      .catch(() => {});
  }, []);

  if (!bracket) {
    return <div className="text-slate-400 text-sm">Loading domestic knockout cup bracket...</div>;
  }

  return (
    <div className="h-full flex flex-col gap-3 min-h-0">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-2.5">
          <Award className="w-5 h-5 text-amber-400" />
          <h2 className="text-lg font-extrabold text-white">
            {bracket.cup_name} — {bracket.season} Knockout Bracket
          </h2>
        </div>
        {bracket.winner_name ? (
          <span className="px-3 py-1 rounded-full bg-amber-500/20 border border-amber-400/40 text-amber-200 text-xs font-bold">
            🏆 Champions: {bracket.winner_name}
          </span>
        ) : (
          <span className="text-xs text-slate-400">
            Single-elimination • Extra Time & Penalties decide level ties • $4.0M Winner Prize
          </span>
        )}
      </div>

      <div className="flex-1 min-h-0 overflow-x-auto overflow-y-auto pb-2">
        <div className="flex gap-4 min-w-max h-full items-start">
          {bracket.rounds.map((round) => (
            <section key={round.round_label} className="w-72 shrink-0 fm-card flex flex-col max-h-full">
              <div className="fm-card-header">
                <span className="text-amber-300 font-extrabold">{round.round_label}</span>
                <span className="tabular-nums text-slate-400">{round.date}</span>
              </div>
              <div className="p-2.5 space-y-2 overflow-y-auto">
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
                      className={`p-2.5 rounded-xl border text-xs tabular-nums ${
                        tie.is_user_match
                          ? 'bg-sky-500/12 border-sky-400/50 shadow-sm'
                          : 'bg-slate-900/75 border-slate-800/90'
                      }`}
                    >
                      <div className="flex items-center justify-between gap-2 py-1">
                        <div className="flex items-center gap-2 min-w-0">
                          <ClubCrest
                            clubId={tie.home_club_id}
                            shortName={hVis?.short_name || tie.home_short}
                            primary={hVis?.primary_color || tie.home_color}
                            secondary={hVis?.secondary_color || '#f8fafc'}
                            size={18}
                          />
                          <span
                            className={`truncate ${
                              homeWon ? 'text-white font-bold' : done ? 'text-slate-500' : 'text-slate-200 font-medium'
                            }`}
                          >
                            {tie.home_name}
                          </span>
                        </div>
                        <span className={`font-extrabold ${homeWon ? 'text-emerald-300' : 'text-slate-400'}`}>
                          {done ? tie.home_goals : '–'}
                        </span>
                      </div>

                      <div className="flex items-center justify-between gap-2 py-1 border-t border-slate-800/60">
                        <div className="flex items-center gap-2 min-w-0">
                          <ClubCrest
                            clubId={tie.away_club_id}
                            shortName={aVis?.short_name || tie.away_short}
                            primary={aVis?.primary_color || tie.away_color}
                            secondary={aVis?.secondary_color || '#f8fafc'}
                            size={18}
                          />
                          <span
                            className={`truncate ${
                              awayWon ? 'text-white font-bold' : done ? 'text-slate-500' : 'text-slate-200 font-medium'
                            }`}
                          >
                            {tie.away_name}
                          </span>
                        </div>
                        <span className={`font-extrabold ${awayWon ? 'text-emerald-300' : 'text-slate-400'}`}>
                          {done ? tie.away_goals : '–'}
                        </span>
                      </div>

                      {done && (tie.went_to_extra_time || tie.penalties_home !== null) && (
                        <div className="mt-1 pt-1 border-t border-slate-800/50 text-[10px] font-bold text-amber-300 text-right">
                          {tie.penalties_home !== null && tie.penalties_away !== null
                            ? `PENS ${tie.penalties_home} – ${tie.penalties_away}`
                            : 'After Extra Time (AET)'}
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
  const [cupName, setCupName] = useState<string>('Valoria FA Cup');
  const [fixtures, setFixtures] = useState<FixtureRow[]>([]);

  useEffect(() => {
    rpc<{ fixtures: FixtureRow[]; competitions?: CompetitionInfo[]; cup_name?: string }>('get_fixtures', {
      only_user: onlyUser,
      competition_id: onlyUser ? undefined : compFilter,
    })
      .then((res) => {
        setFixtures(res.fixtures);
        if (res.competitions) setCompetitions(res.competitions);
        if (res.cup_name) setCupName(res.cup_name);
      })
      .catch(() => {});
  }, [onlyUser, compFilter]);

  return (
    <div className="h-full flex flex-col gap-3">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h2 className="text-lg font-extrabold text-white">Season Schedule & Results</h2>
        <div className="flex items-center gap-3">
          {!onlyUser && competitions.length > 0 && (
            <select
              value={compFilter}
              onChange={(e) => setCompFilter(e.target.value)}
              className="px-2.5 py-1 rounded-lg bg-slate-900 border border-slate-700 text-xs text-slate-200"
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
          <label className="inline-flex items-center gap-2 text-xs text-slate-300 cursor-pointer">
            <input
              type="checkbox"
              checked={onlyUser}
              onChange={(e) => setOnlyUser(e.target.checked)}
              className="w-4 h-4"
            />
            Show only my club
          </label>
        </div>
      </div>
      <div className="flex-1 min-h-0 fm-card overflow-auto">
        <table className="w-full text-xs tabular-nums border-collapse">
          <thead className="sticky top-0 bg-[#0d1422] border-b border-slate-800 text-[10px] uppercase tracking-wider text-slate-400">
            <tr>
              <th scope="col" className="py-2.5 px-3 text-left">Competition / Round</th>
              <th scope="col" className="py-2.5 px-3 text-left">Date</th>
              <th scope="col" className="py-2.5 px-3 text-right">Home</th>
              <th scope="col" className="py-2.5 px-3 text-center">Score</th>
              <th scope="col" className="py-2.5 px-3 text-left">Away</th>
              <th scope="col" className="py-2.5 px-3 text-right">xG</th>
            </tr>
          </thead>
          <tbody>
            {fixtures.map((f) => (
              <tr
                key={f.id}
                className={`border-b border-slate-800/55 ${
                  f.is_user_match ? 'bg-sky-500/8' : 'hover:bg-slate-800/35'
                }`}
              >
                <td className="py-2.5 px-3 font-semibold">
                  {f.is_knockout ? (
                    <span className="px-2 py-0.5 rounded bg-amber-500/15 border border-amber-400/35 text-amber-300 text-[10px] font-bold">
                      FA Cup • {f.round_label || 'KO'}
                    </span>
                  ) : (
                    <span className="text-slate-400">
                      MD {f.matchday}
                      {!onlyUser && f.competition_name ? ` • ${f.competition_name.replace('Valoria ', '')}` : ''}
                    </span>
                  )}
                </td>
                <td className="py-2.5 px-3 text-slate-400">{f.date}</td>
                <td className="py-2.5 px-3 text-right font-semibold text-slate-100">{f.home_name}</td>
                <td className="py-2.5 px-3 text-center">
                  {f.status === 'Completed' ? (
                    <span className="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded bg-slate-800 border border-slate-700 font-extrabold text-white">
                      {f.home_goals} – {f.away_goals}
                      {f.penalties_home !== null && f.penalties_home !== undefined && f.penalties_away !== null && f.penalties_away !== undefined ? (
                        <span className="text-[10px] text-amber-300 font-bold">
                          (P {f.penalties_home}-{f.penalties_away})
                        </span>
                      ) : f.went_to_extra_time ? (
                        <span className="text-[10px] text-amber-300 font-bold">AET</span>
                      ) : null}
                    </span>
                  ) : (
                    <span className="text-slate-500">vs</span>
                  )}
                </td>
                <td className="py-2.5 px-3 text-left font-semibold text-slate-100">{f.away_name}</td>
                <td className="py-2.5 px-3 text-right text-sky-300">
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

/* ========================= TRANSFER MARKET ========================= */
export const TransfersView: React.FC<{
  onSelectPlayer: (pid: string) => void;
  onRefreshDashboard: () => void;
}> = ({ onSelectPlayer, onRefreshDashboard }) => {
  const [query, setQuery] = useState('');
  const [pos, setPos] = useState('ALL');
  const [freeOnly, setFreeOnly] = useState(false);
  const [market, setMarket] = useState<any>(null);
  const [selected, setSelected] = useState<any>(null);
  const [fee, setFee] = useState('0');
  const [wage, setWage] = useState('25000');
  const [isLoan, setIsLoan] = useState(false);
  const [msg, setMsg] = useState<{ ok: boolean; text: string } | null>(null);

  const loadMarket = async () => {
    const res = await rpc('get_transfer_market', {
      query,
      position: pos,
      free_agents_only: freeOnly,
    });
    setMarket(res);
  };

  useEffect(() => {
    loadMarket();
  }, [pos, freeOnly]);

  const chooseTarget = (p: any) => {
    setSelected(p);
    setIsLoan(false);
    setFee(p.is_free_agent ? '0' : String(Math.round((p.market_value * 1.1) / 50000) * 50000));
    setWage(String(Math.max(15000, p.weekly_wage + 5000)));
    setMsg(null);
  };

  const submitOffer = async () => {
    if (!selected) return;
    const res = await rpc<{ accepted: boolean; message: string }>('make_transfer_offer', {
      player_id: selected.id,
      fee: parseInt(fee, 10) || 0,
      weekly_wage: parseInt(wage, 10) || 15000,
      contract_years: 3,
      is_loan: isLoan,
    });
    setMsg({ ok: res.accepted, text: res.message });
    if (res.accepted) {
      setSelected(null);
      onRefreshDashboard();
      loadMarket();
    }
  };

  return (
    <div className="h-full flex flex-col gap-3 min-h-0">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-3 text-xs tabular-nums">
          <span className="px-3 py-1.5 rounded-lg bg-emerald-500/12 border border-emerald-500/30 text-emerald-300 font-bold">
            Transfer Budget: {market ? formatMoney(market.transfer_budget) : '—'}
          </span>
          <span className="px-3 py-1.5 rounded-lg bg-sky-500/12 border border-sky-500/30 text-sky-300 font-bold">
            Wage Room:{' '}
            {market ? formatMoney(market.wage_budget_weekly - market.current_wage_bill) + '/wk' : '—'}
          </span>
        </div>

        <div className="flex items-center gap-2">
          <div className="relative">
            <Search className="w-3.5 h-3.5 text-slate-500 absolute left-2.5 top-1/2 -translate-y-1/2" />
            <input
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              onKeyDown={(e) => e.key === 'Enter' && loadMarket()}
              placeholder="Scout player name..."
              className="pl-8 pr-3 py-1.5 w-48 rounded-lg bg-slate-900 border border-slate-700 text-xs text-white"
            />
          </div>
          <select
            value={pos}
            onChange={(e) => setPos(e.target.value)}
            className="px-2.5 py-1.5 rounded-lg bg-slate-900 border border-slate-700 text-xs text-white"
          >
            {['ALL', 'GK', 'LB', 'CB', 'RB', 'DM', 'CM', 'AM', 'LW', 'RW', 'ST'].map((p) => (
              <option key={p} value={p}>{p}</option>
            ))}
          </select>
          <label className="inline-flex items-center gap-1.5 text-xs text-slate-300 cursor-pointer px-2">
            <input type="checkbox" checked={freeOnly} onChange={(e) => setFreeOnly(e.target.checked)} />
            Free Agents
          </label>
          <button
            type="button"
            onClick={loadMarket}
            className="px-3 py-1.5 rounded-lg bg-slate-800 hover:bg-slate-700 text-xs font-bold text-white cursor-pointer"
          >
            Search
          </button>
        </div>
      </div>

      <div className="flex-1 min-h-0 grid grid-cols-12 gap-4">
        <div className="col-span-8 fm-card overflow-auto">
          <table className="w-full text-xs tabular-nums border-collapse">
            <thead className="sticky top-0 bg-[#0d1422] border-b border-slate-800 text-[10px] uppercase tracking-wider text-slate-400">
              <tr>
                <th scope="col" className="py-2.5 px-3 text-left">Player</th>
                <th scope="col" className="py-2.5 px-2 text-left">Pos</th>
                <th scope="col" className="py-2.5 px-2 text-right">Age</th>
                <th scope="col" className="py-2.5 px-2 text-left">Club</th>
                <th scope="col" className="py-2.5 px-2 text-right">Scouted CA</th>
                <th scope="col" className="py-2.5 px-2 text-right">Scouted PA</th>
                <th scope="col" className="py-2.5 px-3 text-right">Est. Value</th>
              </tr>
            </thead>
            <tbody>
              {(market?.players || []).map((p: any) => (
                <tr
                  key={p.id}
                  onClick={() => chooseTarget(p)}
                  className={`border-b border-slate-800/55 cursor-pointer ${
                    selected?.id === p.id ? 'bg-sky-500/15' : 'hover:bg-slate-800/45'
                  }`}
                >
                  <td className="py-2.5 px-3 font-semibold text-white">{p.name}</td>
                  <td className="py-2.5 px-2">
                    <span className={`px-2 py-0.5 rounded border text-[10px] font-bold ${posBadgeClass(p.position)}`}>
                      {p.position}
                    </span>
                  </td>
                  <td className="py-2.5 px-2 text-right text-slate-300">{p.age}</td>
                  <td className="py-2.5 px-2 text-slate-300">{p.club_name}</td>
                  <td className="py-2.5 px-2 text-right text-sky-300">
                    {p.scout_estimate.ability_low}–{p.scout_estimate.ability_high}
                  </td>
                  <td className="py-2.5 px-2 text-right text-slate-400">
                    {p.scout_estimate.potential_low}–{p.scout_estimate.potential_high}
                  </td>
                  <td className="py-2.5 px-3 text-right font-bold text-emerald-400">
                    {p.is_free_agent ? 'FREE' : formatMoney(p.market_value)}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>

        <div className="col-span-4 fm-card flex flex-col overflow-hidden">
          <div className="fm-card-header">
            <span className="flex items-center gap-2 text-slate-200">
              <ArrowRightLeft className="w-4 h-4 text-emerald-400" />
              Transfer Negotiation
            </span>
          </div>
          <div className="p-4 space-y-3 text-xs flex-1 overflow-y-auto">
            {selected ? (
              <>
                <div className="p-3 rounded-lg bg-slate-900 border border-slate-800">
                  <div className="font-bold text-sm text-white">{selected.name}</div>
                  <div className="text-slate-400 mt-0.5">
                    {selected.position} • Age {selected.age} • {selected.club_name}
                  </div>
                </div>
                <div>
                  <label className="block text-slate-400 mb-1">Transfer / Loan Fee ($)</label>
                  <input
                    type="number"
                    value={fee}
                    onChange={(e) => setFee(e.target.value)}
                    className="w-full px-3 py-2 rounded-lg bg-slate-950 border border-slate-700 text-white tabular-nums"
                  />
                </div>
                <div>
                  <label className="block text-slate-400 mb-1">Weekly Salary Offer ($)</label>
                  <input
                    type="number"
                    value={wage}
                    onChange={(e) => setWage(e.target.value)}
                    className="w-full px-3 py-2 rounded-lg bg-slate-950 border border-slate-700 text-white tabular-nums"
                  />
                </div>
                {!selected.is_free_agent && (
                  <label className="inline-flex items-center gap-2 text-slate-300 cursor-pointer">
                    <input type="checkbox" checked={isLoan} onChange={(e) => setIsLoan(e.target.checked)} />
                    Propose Season Loan Instead
                  </label>
                )}
                <button
                  type="button"
                  onClick={submitOffer}
                  className="w-full py-2.5 rounded-xl bg-emerald-600 hover:bg-emerald-500 text-white font-bold cursor-pointer"
                >
                  Submit Official Offer
                </button>
                <button
                  type="button"
                  onClick={() => onSelectPlayer(selected.id)}
                  className="w-full py-2 rounded-lg bg-slate-800 hover:bg-slate-700 text-slate-200 font-semibold cursor-pointer"
                >
                  Inspect Full Scout Dossier
                </button>
                {msg && (
                  <div
                    className={`p-3 rounded-lg border ${
                      msg.ok
                        ? 'bg-emerald-500/15 border-emerald-500/35 text-emerald-200'
                        : 'bg-rose-500/15 border-rose-500/35 text-rose-200'
                    }`}
                  >
                    {msg.text}
                  </div>
                )}
              </>
            ) : (
              <p className="text-slate-400">
                Select any player from the scouting database to negotiate a permanent transfer, loan, or free-agent contract.
              </p>
            )}
          </div>
        </div>
      </div>
    </div>
  );
};

/* ========================= CLUB INFO ========================= */
export const ClubInfoView: React.FC = () => {
  const [info, setInfo] = useState<any>(null);

  useEffect(() => {
    rpc('get_club_info').then(setInfo).catch(() => {});
  }, []);

  if (!info) return <div className="text-slate-400 text-sm">Loading club details...</div>;
  const { club } = info;
  const { finances: fin, staff, recruitment: rec } = club;

  return (
    <div className="h-full overflow-y-auto pr-1 grid grid-cols-12 gap-4">
      <section className="col-span-6 fm-card overflow-hidden">
        <div className="fm-card-header">
          <span className="flex items-center gap-2 text-slate-200">
            <Building2 className="w-4 h-4 text-sky-400" />
            Club Identity & Infrastructure
          </span>
        </div>
        <div className="p-5 space-y-4 text-sm">
          <div className="flex items-center gap-4">
            <ClubCrest
              clubId={club.id}
              shortName={club.short_name}
              primary={club.primary_color}
              secondary={club.secondary_color}
              size={60}
            />
            <div>
              <h2 className="text-xl font-extrabold text-white">{club.name}</h2>
              <p className="text-xs text-slate-400">
                {club.stadium_name} ({club.stadium_capacity.toLocaleString()} capacity) • {club.country}
              </p>
              <p className="text-xs text-emerald-400 mt-0.5">Board Objective: {info.board_expectation_label}</p>
            </div>
          </div>

          <div className="space-y-3 pt-2">
            {[
              ['Training Facilities', club.training_facilities, 20],
              ['Youth Academy', club.youth_facilities, 20],
              ['Club Reputation', Math.round(club.reputation / 100), 100],
            ].map(([label, val, max]) => (
              <div key={String(label)} className="text-xs">
                <div className="flex justify-between mb-1">
                  <span className="text-slate-400">{label}</span>
                  <span className="font-bold text-white tabular-nums">
                    {val} / {max}
                  </span>
                </div>
                <div className="h-2 rounded-full bg-slate-900 overflow-hidden">
                  <div
                    className="h-full bg-gradient-to-r from-sky-500 to-emerald-400"
                    style={{ width: `${(Number(val) / Number(max)) * 100}%` }}
                  />
                </div>
              </div>
            ))}
          </div>
        </div>
      </section>

      <section className="col-span-6 fm-card overflow-hidden">
        <div className="fm-card-header">
          <span className="flex items-center gap-2 text-slate-200">
            <Users className="w-4 h-4 text-emerald-400" />
            Coaching Staff & Recruitment
          </span>
        </div>
        <div className="p-5 grid grid-cols-2 gap-3 text-xs tabular-nums">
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
            <div key={String(k)} className="p-3 rounded-lg bg-slate-900/75 border border-slate-800 flex justify-between">
              <span className="text-slate-400">{k}</span>
              <span className="font-bold text-sky-300">{typeof v === 'number' ? `${v} / 20` : v}</span>
            </div>
          ))}
        </div>
      </section>

      <section className="col-span-12 fm-card overflow-hidden">
        <div className="fm-card-header">Financial Ledger Overview</div>
        <div className="p-5 grid grid-cols-5 gap-4 text-xs tabular-nums">
          {[
            ['Club Balance', formatMoney(fin.balance), 'text-white'],
            ['Transfer Budget', formatMoney(fin.transfer_budget), 'text-emerald-400'],
            ['Weekly Wages', `${formatMoney(info.weekly_wage_bill)} / ${formatMoney(fin.wage_budget_weekly)}`, 'text-sky-300'],
            ['Broadcast Revenue', formatMoney(fin.broadcast_revenue), 'text-slate-200'],
            ['Commercial Revenue', formatMoney(fin.commercial_revenue), 'text-slate-200'],
          ].map(([k, v, cls]) => (
            <div key={String(k)} className="p-3.5 rounded-xl bg-slate-900/80 border border-slate-800">
              <div className="text-[10px] uppercase tracking-wider text-slate-500">{k}</div>
              <div className={`text-base font-extrabold mt-1 ${cls}`}>{v}</div>
            </div>
          ))}
        </div>
      </section>
    </div>
  );
};
