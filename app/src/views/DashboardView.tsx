import React from 'react';
import { Calendar, Play, TrendingUp, Wallet, Newspaper, Trophy, Award, FastForward } from 'lucide-react';
import { formatMoney } from '../api';
import type { DashboardData } from '../types';
import { ClubCrest } from '../components/ClubCrest';

interface DashboardViewProps {
  data: DashboardData;
  clubsMap: Record<string, { short_name: string; primary_color: string; secondary_color: string }>;
  onPlayMatch: () => void;
  onAdvanceSeason: () => void;
  advancingSeason?: boolean;
  onNavigate: (tab: string) => void;
}

export const DashboardView: React.FC<DashboardViewProps> = ({
  data,
  clubsMap,
  onPlayMatch,
  onAdvanceSeason,
  advancingSeason = false,
  onNavigate,
}) => {
  const uc = data.user_club;
  const nf = data.next_fixture;
  const wageRatio = Math.min(100, Math.round((uc.weekly_wage_bill / Math.max(1, uc.wage_budget_weekly)) * 100));

  const homeVisual = nf ? clubsMap[nf.home_club_id] : null;
  const awayVisual = nf ? clubsMap[nf.away_club_id] : null;

  return (
    <div className="h-full overflow-y-auto pr-1 space-y-5">
      {/* Top Broadcast Row: Next Match Hero + Financial & Board Health */}
      <div className="grid grid-cols-12 gap-5">
        {/* Next Fixture Broadcast Card */}
        <section className="col-span-7 fm-card overflow-hidden relative">
          <div className="fm-card-header">
            <span className="flex items-center gap-2 text-slate-200">
              {nf?.is_knockout ? (
                <Award className="w-4 h-4 text-amber-400" />
              ) : (
                <Calendar className="w-4 h-4 text-emerald-400" />
              )}
              {nf?.is_knockout ? `${nf.competition_name || 'FA Cup'} — Knockout Tie` : 'Next Matchday Fixture'}
            </span>
            {nf && (
              <span className={`tabular-nums ${nf.is_knockout ? 'text-amber-300 font-bold' : 'text-sky-300'}`}>
                {nf.is_knockout ? nf.round_label || 'Knockout' : `Matchday ${nf.matchday}`} • {nf.date}
              </span>
            )}
          </div>

          {nf ? (
            <div className="p-6 flex flex-col justify-between gap-5">
              <div className="flex items-center justify-around gap-4">
                <div className="flex flex-col items-center text-center gap-2 w-44">
                  <ClubCrest
                    clubId={nf.home_club_id}
                    shortName={homeVisual?.short_name || nf.home_name.slice(0, 3).toUpperCase()}
                    primary={homeVisual?.primary_color || '#1b4d89'}
                    secondary={homeVisual?.secondary_color || '#e2e8f0'}
                    size={58}
                  />
                  <span className="font-bold text-base text-white leading-tight">{nf.home_name}</span>
                  <span className="text-[10px] uppercase tracking-widest text-slate-400">Home</span>
                </div>

                <div className="flex flex-col items-center">
                  <span
                    className={`text-xs font-bold uppercase tracking-widest px-2.5 py-1 rounded-full border ${
                      nf.is_knockout
                        ? 'text-amber-300 bg-amber-500/15 border-amber-400/35'
                        : 'text-emerald-400 bg-emerald-500/10 border-emerald-500/25'
                    }`}
                  >
                    {nf.is_knockout ? nf.round_label || 'Knockout' : nf.is_home ? 'Home Fixture' : 'Away Trip'}
                  </span>
                  <span className="text-2xl font-black text-slate-500 my-2">VS</span>
                  <span className="text-xs text-slate-400">{nf.competition_name || data.competition_name}</span>
                </div>

                <div className="flex flex-col items-center text-center gap-2 w-44">
                  <ClubCrest
                    clubId={nf.away_club_id}
                    shortName={awayVisual?.short_name || nf.away_name.slice(0, 3).toUpperCase()}
                    primary={awayVisual?.primary_color || '#b91c1c'}
                    secondary={awayVisual?.secondary_color || '#fef08a'}
                    size={58}
                  />
                  <span className="font-bold text-base text-white leading-tight">{nf.away_name}</span>
                  <span className="text-[10px] uppercase tracking-widest text-slate-400">Away</span>
                </div>
              </div>

              <div className="flex items-center justify-between pt-4 border-t border-slate-800/80">
                <button
                  type="button"
                  onClick={() => onNavigate('tactics')}
                  className="px-4 py-2 rounded-lg text-xs font-semibold bg-slate-800 hover:bg-slate-700 text-slate-200 border border-slate-700 cursor-pointer"
                >
                  Prepare Tactics & XI
                </button>
                <button
                  type="button"
                  onClick={onPlayMatch}
                  className="inline-flex items-center gap-2 px-6 py-2.5 rounded-xl bg-emerald-600 hover:bg-emerald-500 text-white font-bold text-sm shadow-lg shadow-emerald-950/60 transition-colors cursor-pointer"
                >
                  <Play className="w-4 h-4 fill-current" />
                  {nf.is_knockout ? `Play ${nf.round_label || 'Cup Tie'}` : 'Proceed to Matchday'}
                </button>
              </div>
            </div>
          ) : (
            <div className="p-6 flex flex-col items-center text-center gap-4">
              <div className="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-amber-500/15 border border-amber-400/35 text-amber-300 text-xs font-bold uppercase tracking-wider">
                <Trophy className="w-3.5 h-3.5" />
                Season {data.season} Complete
              </div>
              <div className="text-sm text-slate-300 max-w-md">
                All {data.season} league tiers and the {data.cup_name || 'Valoria FA Cup'} have concluded
                {data.cup_winner_name ? ` (Cup Winner: ${data.cup_winner_name})` : ''}. Advance to Season{' '}
                {data.season + 1} to process Promotion &amp; Relegation, archive player career stats, handle expiring
                contracts, and welcome your Youth Academy intake.
              </div>
              <div className="flex items-center gap-3">
                <button
                  type="button"
                  onClick={() => onNavigate('cup')}
                  className="px-4 py-2 rounded-lg bg-slate-800 hover:bg-slate-700 border border-slate-700 text-xs font-semibold text-slate-200 cursor-pointer"
                >
                  Inspect FA Cup Bracket
                </button>
                <button
                  type="button"
                  disabled={advancingSeason}
                  onClick={onAdvanceSeason}
                  className="inline-flex items-center gap-2 px-6 py-2.5 rounded-xl bg-amber-500 hover:bg-amber-400 disabled:opacity-50 text-slate-950 font-black text-sm shadow-lg shadow-amber-950/60 transition-colors cursor-pointer"
                >
                  <FastForward className="w-4 h-4" />
                  {advancingSeason ? 'Processing Rollover...' : `Advance to Season ${data.season + 1}`}
                </button>
              </div>
            </div>
          )}
        </section>

        {/* Club Status & Financial Health */}
        <section className="col-span-5 fm-card flex flex-col">
          <div className="fm-card-header">
            <span className="flex items-center gap-2 text-slate-200">
              <Wallet className="w-4 h-4 text-sky-400" />
              Club Status & Finances
            </span>
            <span className="text-emerald-400">Pos #{uc.league_position}</span>
          </div>

          <div className="p-5 flex-1 flex flex-col justify-between gap-4">
            <div className="grid grid-cols-2 gap-3">
              <div className="p-3 rounded-lg bg-slate-900/80 border border-slate-800">
                <div className="text-[11px] uppercase tracking-wider text-slate-400">Club Balance</div>
                <div className="text-lg font-extrabold text-white tabular-nums mt-0.5">
                  {formatMoney(uc.balance)}
                </div>
              </div>
              <div className="p-3 rounded-lg bg-slate-900/80 border border-slate-800">
                <div className="text-[11px] uppercase tracking-wider text-slate-400">Transfer Budget</div>
                <div className="text-lg font-extrabold text-emerald-400 tabular-nums mt-0.5">
                  {formatMoney(uc.transfer_budget)}
                </div>
              </div>
            </div>

            <div>
              <div className="flex items-center justify-between text-xs mb-1.5">
                <span className="text-slate-400">Weekly Wage Utilization</span>
                <span className="tabular-nums text-slate-200 font-semibold">
                  {formatMoney(uc.weekly_wage_bill)} / {formatMoney(uc.wage_budget_weekly)} ({wageRatio}%)
                </span>
              </div>
              <div className="h-2 rounded-full bg-slate-900 overflow-hidden border border-slate-800">
                <div
                  className={`h-full rounded-full transition-all ${
                    wageRatio > 95 ? 'bg-rose-500' : wageRatio > 80 ? 'bg-amber-400' : 'bg-sky-400'
                  }`}
                  style={{ width: `${wageRatio}%` }}
                />
              </div>
            </div>

            <div className="p-3 rounded-lg bg-slate-900/70 border border-slate-800/90 flex items-center justify-between">
              <div>
                <div className="text-[10px] uppercase tracking-wider text-slate-500">Board Expectation</div>
                <div className="text-sm font-semibold text-slate-100 mt-0.5">{uc.board_expectation}</div>
              </div>
              <TrendingUp className="w-5 h-5 text-emerald-400" />
            </div>
          </div>
        </section>
      </div>

      {/* Bottom Row: Standings Snapshot + Manager Inbox */}
      <div className="grid grid-cols-12 gap-5">
        <section className="col-span-6 fm-card overflow-hidden">
          <div className="fm-card-header">
            <span className="flex items-center gap-2 text-slate-200">
              <Trophy className="w-4 h-4 text-amber-400" />
              {data.competition_name} — Top 8
            </span>
            <button
              type="button"
              onClick={() => onNavigate('table')}
              className="text-sky-400 hover:text-sky-300 normal-case tracking-normal font-semibold cursor-pointer"
            >
              Full Table →
            </button>
          </div>
          <div className="overflow-x-auto">
            <table className="w-full text-xs tabular-nums">
              <caption className="sr-only">Top 8 standings snapshot</caption>
              <thead>
                <tr className="border-b border-slate-800 text-[10px] uppercase tracking-wider text-slate-500">
                  <th scope="col" className="py-2 px-3 text-left">#</th>
                  <th scope="col" className="py-2 px-2 text-left">Club</th>
                  <th scope="col" className="py-2 px-2 text-right">P</th>
                  <th scope="col" className="py-2 px-2 text-right">GD</th>
                  <th scope="col" className="py-2 px-3 text-right">Pts</th>
                  <th scope="col" className="py-2 px-3 text-right">Form</th>
                </tr>
              </thead>
              <tbody>
                {data.top_table.map((r) => {
                  const isUser = r.club_id === uc.id;
                  return (
                    <tr
                      key={r.club_id}
                      className={`border-b border-slate-800/50 ${
                        isUser ? 'bg-sky-500/12 text-white font-semibold' : 'text-slate-300 hover:bg-slate-800/35'
                      }`}
                    >
                      <td className="py-2 px-3">
                        <span
                          className={`inline-block w-5 text-center font-bold ${
                            r.zone === 'Champion'
                              ? 'text-amber-400'
                              : r.zone === 'Promotion'
                              ? 'text-emerald-400'
                              : r.zone === 'Continental'
                              ? 'text-sky-400'
                              : 'text-slate-400'
                          }`}
                        >
                          {r.position}
                        </span>
                      </td>
                      <td className="py-2 px-2 font-medium">{r.club_name}</td>
                      <td className="py-2 px-2 text-right text-slate-400">{r.played}</td>
                      <td className="py-2 px-2 text-right text-slate-400">
                        {r.goal_difference >= 0 ? `+${r.goal_difference}` : r.goal_difference}
                      </td>
                      <td className="py-2 px-3 text-right font-bold text-white">{r.points}</td>
                      <td className="py-2 px-3 text-right">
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
        </section>

        <section className="col-span-6 fm-card overflow-hidden flex flex-col">
          <div className="fm-card-header">
            <span className="flex items-center gap-2 text-slate-200">
              <Newspaper className="w-4 h-4 text-sky-400" />
              Manager Inbox & Club Feed
            </span>
            <span className="tabular-nums text-slate-500">{data.news.length} items</span>
          </div>
          <div className="p-4 space-y-3 overflow-y-auto max-h-[340px]">
            {data.news.map((item, idx) => (
              <article
                key={idx}
                className="p-3.5 rounded-xl bg-slate-900/75 border border-slate-800/80 hover:border-slate-700 transition-colors"
              >
                <div className="flex items-center justify-between gap-2">
                  <h3 className="text-sm font-bold text-sky-300">{item.headline}</h3>
                  <span className="text-[11px] tabular-nums text-slate-500 shrink-0">{item.date}</span>
                </div>
                <p className="text-xs text-slate-300 mt-1 leading-relaxed">{item.body}</p>
              </article>
            ))}
          </div>
        </section>
      </div>

      {/* Career Honors & Past Seasons Archive */}
      {data.season_history && data.season_history.length > 0 && (
        <section className="fm-card overflow-hidden">
          <div className="fm-card-header">
            <span className="flex items-center gap-2 text-slate-200">
              <Award className="w-4 h-4 text-amber-400" />
              Past Seasons &amp; Honors Archive
            </span>
            <span className="tabular-nums text-slate-500">{data.season_history.length} seasons</span>
          </div>
          <div className="overflow-x-auto">
            <table className="w-full text-xs tabular-nums">
              <thead>
                <tr className="border-b border-slate-800 text-[10px] uppercase tracking-wider text-slate-500">
                  <th scope="col" className="py-2 px-3 text-left">Season</th>
                  <th scope="col" className="py-2 px-3 text-left">Premier Champion</th>
                  <th scope="col" className="py-2 px-3 text-left">Championship Winner</th>
                  <th scope="col" className="py-2 px-3 text-left">FA Cup Winner</th>
                  <th scope="col" className="py-2 px-3 text-left">Golden Boot</th>
                  <th scope="col" className="py-2 px-3 text-left">Promoted</th>
                </tr>
              </thead>
              <tbody>
                {[...data.season_history].reverse().map((h) => (
                  <tr key={h.season} className="border-b border-slate-800/50 text-slate-300">
                    <td className="py-2 px-3 font-bold text-white">{h.season}</td>
                    <td className="py-2 px-3 text-amber-300 font-semibold">{h.tier1_champion}</td>
                    <td className="py-2 px-3 text-emerald-300">{h.tier2_champion}</td>
                    <td className="py-2 px-3 text-sky-300 font-semibold">{h.cup_winner}</td>
                    <td className="py-2 px-3">
                      {h.top_scorer_name} ({h.top_scorer_goals})
                    </td>
                    <td className="py-2 px-3 text-slate-400">{h.promoted_clubs.join(', ') || '—'}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>
      )}
    </div>
  );
};
