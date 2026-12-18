import React from 'react';
import { Play, FastForward, ArrowUpRight, AlertCircle } from 'lucide-react';
import { contrastInkForHex, formatMoney, posBadgeClass, prettyEnum } from '../api';
import type { DashboardData } from '../types';
import { ClubCrest } from '../components/ClubCrest';

interface DashboardViewProps {
  data: DashboardData;
  clubsMap: Record<string, { short_name: string; primary_color: string; secondary_color: string }>;
  onPlayMatch: () => void;
  onAdvanceSeason: () => void;
  advancingSeason?: boolean;
  onNavigate: (tab: string) => void;
  onSelectPlayer?: (playerId: string) => void;
}

export const DashboardView: React.FC<DashboardViewProps> = ({
  data,
  clubsMap,
  onPlayMatch,
  onAdvanceSeason,
  advancingSeason = false,
  onNavigate,
  onSelectPlayer,
}) => {
  const uc = data.user_club;
  const nf = data.next_fixture;
  const pulse = data.squad_pulse;
  const tac = data.tactics_summary;
  const wageRatio = Math.round((uc.weekly_wage_bill / Math.max(1, uc.wage_budget_weekly)) * 100);
  const clubInk = contrastInkForHex(uc.primary_color);

  const homeVisual = nf ? clubsMap[nf.home_club_id] : null;
  const awayVisual = nf ? clubsMap[nf.away_club_id] : null;
  const homeCol = homeVisual?.primary_color || '#1b4d89';
  const awayCol = awayVisual?.primary_color || '#b91c1c';

  const recentForm = uc.recent_form || [];
  const moralePct = pulse?.avg_morale_pct ?? 78;
  const condPct = pulse?.avg_condition_pct ?? 92;

  return (
    <div className="h-full overflow-y-auto pr-1 flex flex-col gap-3.5">
      {/* 1. Compact Club Status Ribbon (zero duplication with the top header!) */}
      <section
        className="ofm-panel px-4 py-2.5 flex flex-wrap items-center justify-between gap-4 shrink-0"
        style={{
          borderLeft: `4px solid ${uc.primary_color}`,
          background: `linear-gradient(90deg, ${uc.primary_color}1e 0%, #171b23 28%, #151820 100%)`,
        }}
      >
        <div className="flex flex-wrap items-center gap-3 text-xs">
          <span className="text-[#9aa3b2]">
            Objective: <strong className="text-white">{uc.board_expectation}</strong>
          </span>
          {uc.stadium_name && (
            <>
              <span className="text-[#3b4252]">|</span>
              <span className="text-[#b4bcc9]">{uc.stadium_name}</span>
            </>
          )}
          {data.transfer_window && (
            <>
              <span className="text-[#3b4252]">|</span>
              <span
                className={`px-2 py-0.5 text-[11px] font-bold uppercase tracking-[0.05em] border rounded-[3px] ${
                  data.transfer_window.is_open
                    ? 'bg-[#162920] border-[#2b6347] text-[#5ce09e]'
                    : 'bg-[#1e222b] border-[#3b4252] text-[#b4bcc9]'
                }`}
              >
                {data.transfer_window.label}
              </span>
            </>
          )}
          {data.ffp_status && (
            <span
              className={`px-2 py-0.5 text-[11px] font-bold uppercase tracking-[0.05em] border rounded-[3px] ${
                data.ffp_status === 'Compliant'
                  ? 'bg-[#162920] border-[#2b6347] text-[#5ce09e]'
                  : data.ffp_status === 'Watchlist'
                  ? 'bg-[#2c2414] border-[#7a6028] text-[#f0c766]'
                  : 'bg-[#331a1c] border-[#7a2e32] text-[#f09294]'
              }`}
            >
              FFP: {data.ffp_status}
            </span>
          )}
        </div>

        {/* Right: Clean Inline Club Vitals */}
        <div className="flex items-center gap-5 text-xs">
          <div className="flex items-center gap-2">
            <span className="text-[11px] font-bold uppercase tracking-[0.06em] text-[#848d9e]">Form</span>
            <div className="flex items-center gap-1">
              {recentForm.length === 0 ? (
                <span className="font-mono-num text-[#848d9e]">—</span>
              ) : (
                recentForm.map((f, i) => (
                  <span
                    key={i}
                    className={`w-5 h-5 text-[11px] font-mono-num font-bold inline-flex items-center justify-center rounded-[2px] ${
                      f === 'W'
                        ? 'bg-[#1c362a] text-[#5ce09e]'
                        : f === 'D'
                        ? 'bg-[#262b36] text-[#c5ccd8]'
                        : 'bg-[#381d20] text-[#f09294]'
                    }`}
                  >
                    {f}
                  </span>
                ))
              )}
            </div>
          </div>

          <div className="h-4 w-px bg-[#292e3a]" />

          <div className="flex items-center gap-2">
            <span className="text-[11px] font-bold uppercase tracking-[0.06em] text-[#848d9e]">Morale</span>
            <div className="w-16 h-2 bg-[#0e1014] border border-[#292e3a] rounded-[2px] overflow-hidden">
              <div
                className={`h-full ${
                  moralePct >= 70 ? 'bg-[#24ad73]' : moralePct >= 50 ? 'bg-[#e0b248]' : 'bg-[#d95355]'
                }`}
                style={{ width: `${moralePct}%` }}
              />
            </div>
            <span className="font-mono-num font-bold text-white">{moralePct}%</span>
          </div>

          <div className="h-4 w-px bg-[#292e3a]" />

          <div className="flex items-center gap-2">
            <span className="text-[11px] font-bold uppercase tracking-[0.06em] text-[#848d9e]">Fitness</span>
            <div className="w-16 h-2 bg-[#0e1014] border border-[#292e3a] rounded-[2px] overflow-hidden">
              <div
                className={`h-full ${
                  condPct >= 80 ? 'bg-[#5ba0de]' : condPct >= 65 ? 'bg-[#e0b248]' : 'bg-[#d95355]'
                }`}
                style={{ width: `${condPct}%` }}
              />
            </div>
            <span className="font-mono-num font-bold text-white">{condPct}%</span>
          </div>
        </div>
      </section>

      {/* Pending Incoming AI Transfer Bid Banner (only shown when action needed) */}
      {(data.pending_bids_count ?? 0) > 0 && (
        <button
          type="button"
          onClick={() => onNavigate('transfers')}
          className="w-full px-4 py-2.5 bg-[#2c2414] hover:bg-[#362c18] border border-[#7a6028] rounded-[4px] flex items-center justify-between text-xs shrink-0 cursor-pointer transition-colors"
        >
          <span className="inline-flex items-center gap-2 font-bold text-[#f0c766]">
            <AlertCircle className="w-4 h-4" />
            Action Required: {data.pending_bids_count} Pending Incoming Transfer Bid
            {(data.pending_bids_count ?? 0) > 1 ? 's' : ''} From AI Clubs
          </span>
          <span className="font-bold text-white">Review Bids →</span>
        </button>
      )}

      {/* 2. Primary Row (Equal Height): Matchday & Tactical Shape (7 cols) | League Standings (5 cols) */}
      <div className="grid grid-cols-12 gap-3.5 items-stretch">
        {/* Left: Unified Matchday Preparation & Starting XI Mini-Pitch */}
        <section className="col-span-12 lg:col-span-7 ofm-panel overflow-hidden flex flex-col">
          <div className="ofm-panel-head">
            <span className={nf?.is_knockout ? 'text-[#e0b248]' : 'text-white'}>
              {nf?.is_knockout
                ? `${nf.competition_name || data.cup_name || 'Domestic Cup'} — ${nf.round_label || 'Knockout'}`
                : 'Matchday Preparation & Active Shape'}
            </span>
            {nf && (
              <span className="font-mono-num text-[#d5dce6]">
                {nf.is_knockout ? nf.date : `MD ${nf.matchday} • ${nf.date}`}
              </span>
            )}
          </div>

          <div className="flex-1 grid grid-cols-12 divide-x divide-[#292e3a]">
            {/* Matchup Half (7/12) */}
            <div className="col-span-7 flex flex-col justify-between">
              {nf ? (
                <>
                  <div
                    className="flex-1 px-5 py-6 grid grid-cols-11 items-center gap-2"
                    style={{
                      background: `linear-gradient(90deg, ${homeCol}26 0%, #151921 40%, #151921 60%, ${awayCol}26 100%)`,
                    }}
                  >
                    <div className="col-span-4 flex flex-col items-center text-center gap-2">
                      <ClubCrest
                        clubId={nf.home_club_id}
                        shortName={homeVisual?.short_name || nf.home_name.slice(0, 3).toUpperCase()}
                        primary={homeCol}
                        secondary={homeVisual?.secondary_color || '#e2e8f0'}
                        size={60}
                      />
                      <div className="font-display text-xl font-bold uppercase text-white leading-tight">
                        {nf.home_name}
                      </div>
                      <div className="font-mono-num text-xs text-[#9aa3b2]">
                        HOME{nf.home_position ? ` • #${nf.home_position}` : ''}
                      </div>
                    </div>

                    <div className="col-span-3 flex flex-col items-center text-center">
                      <span
                        className={`px-2 py-0.5 text-[11px] font-bold uppercase tracking-[0.06em] border rounded-[3px] ${
                          nf.is_knockout
                            ? 'bg-[#2c2414] border-[#7a6028] text-[#f0c766]'
                            : 'bg-[#1d222c] border-[#3b4252] text-[#d5dce6]'
                        }`}
                      >
                        {nf.is_knockout ? 'Cup Tie' : nf.is_home ? 'Home' : 'Away'}
                      </span>
                      <div className="font-display text-3xl font-bold text-[#5a6374] my-2">VS</div>
                      <div className="text-xs text-[#9aa3b2] leading-tight">
                        {nf.competition_name || data.competition_name}
                      </div>
                    </div>

                    <div className="col-span-4 flex flex-col items-center text-center gap-2">
                      <ClubCrest
                        clubId={nf.away_club_id}
                        shortName={awayVisual?.short_name || nf.away_name.slice(0, 3).toUpperCase()}
                        primary={awayCol}
                        secondary={awayVisual?.secondary_color || '#fef08a'}
                        size={60}
                      />
                      <div className="font-display text-xl font-bold uppercase text-white leading-tight">
                        {nf.away_name}
                      </div>
                      <div className="font-mono-num text-xs text-[#9aa3b2]">
                        AWAY{nf.away_position ? ` • #${nf.away_position}` : ''}
                      </div>
                    </div>
                  </div>

                  <div className="px-4 py-3 bg-[#12151c] border-t border-[#292e3a] flex items-center justify-between gap-2.5">
                    <button type="button" onClick={() => onNavigate('tactics')} className="ofm-btn">
                      Edit Tactics
                    </button>
                    <button type="button" onClick={onPlayMatch} className="ofm-btn-primary flex-1">
                      <Play className="w-4 h-4 fill-current" />
                      {nf.is_knockout ? `Play ${nf.round_label || 'Cup Tie'}` : 'Proceed To Match'}
                    </button>
                  </div>
                </>
              ) : (
                <div className="p-5 flex-1 flex flex-col justify-between gap-4">
                  <div className="space-y-2">
                    <div className="text-xs font-bold uppercase tracking-[0.09em] text-[#e0b248]">
                      Season {data.season} Concluded
                    </div>
                    <p className="text-xs text-[#c5ccd8] leading-relaxed">
                      All league tiers and the {data.cup_name || 'Domestic Cup'} are complete
                      {data.cup_winner_name ? ` (Cup Winners: ${data.cup_winner_name})` : ''}. Advance to{' '}
                      {data.season + 1} for Promotion &amp; Relegation, career stat archival, and Youth Intake.
                    </p>
                  </div>
                  <div className="flex items-center gap-2">
                    <button type="button" onClick={() => onNavigate('cup')} className="ofm-btn">
                      FA Cup
                    </button>
                    <button
                      type="button"
                      disabled={advancingSeason}
                      onClick={onAdvanceSeason}
                      className="ofm-btn-primary flex-1"
                    >
                      <FastForward className="w-4 h-4" />
                      {advancingSeason ? 'Processing...' : `Advance to ${data.season + 1}`}
                    </button>
                  </div>
                </div>
              )}
            </div>

            {/* Clean Starting XI Mini-Pitch Half (5/12) */}
            <div className="col-span-5 p-3.5 bg-[#12161d] flex flex-col justify-between gap-2.5">
              <div className="flex items-center justify-between text-xs">
                <span className="font-bold text-white font-mono-num">
                  {tac ? tac.formation_name : '4-3-3'}
                  {tac?.oop_formation_name ? ` / ${tac.oop_formation_name}` : ''}
                </span>
                <button
                  type="button"
                  onClick={() => onNavigate('tactics')}
                  className="text-xs text-[#9aa3b2] hover:text-white inline-flex items-center gap-0.5 cursor-pointer"
                >
                  Board <ArrowUpRight className="w-3.5 h-3.5" />
                </button>
              </div>

              <div
                onClick={() => onNavigate('tactics')}
                role="button"
                tabIndex={0}
                onKeyDown={(e) => e.key === 'Enter' && onNavigate('tactics')}
                className="relative flex-1 min-h-[190px] rounded-[4px] border border-white/25 overflow-hidden cursor-pointer"
                style={{
                  background:
                    'repeating-linear-gradient(180deg, #1a542f 0%, #1a542f 14.28%, #1f6036 14.28%, #1f6036 28.56%)',
                }}
              >
                <svg viewBox="0 0 100 140" preserveAspectRatio="none" className="absolute inset-0 w-full h-full pointer-events-none">
                  <line x1="0" y1="70" x2="100" y2="70" stroke="rgba(255,255,255,0.4)" strokeWidth="0.9" />
                  <circle cx="50" cy="70" r="14" fill="none" stroke="rgba(255,255,255,0.4)" strokeWidth="0.9" />
                  <rect x="20" y="0" width="60" height="20" fill="none" stroke="rgba(255,255,255,0.4)" strokeWidth="0.9" />
                  <rect x="20" y="120" width="60" height="20" fill="none" stroke="rgba(255,255,255,0.4)" strokeWidth="0.9" />
                </svg>

                {(tac?.slots || []).map((s) => {
                  const leftPct = 10 + s.base_y * 80;
                  const topPct = 91 - s.base_x * 82;
                  return (
                    <div
                      key={s.slot_index}
                      title={`${s.player_name || s.label} (${s.label})`}
                      style={{
                        left: `${leftPct}%`,
                        top: `${topPct}%`,
                        backgroundColor: s.slot_index === 0 ? '#c48b22' : uc.primary_color,
                        color: s.slot_index === 0 ? '#ffffff' : clubInk,
                      }}
                      className="absolute -translate-x-1/2 -translate-y-1/2 w-6 h-6 rounded-full border border-white/90 flex items-center justify-center font-display text-xs font-bold shadow"
                    >
                      {s.shirt_number || s.label}
                    </div>
                  );
                })}
              </div>

              {tac && (
                <div className="flex items-center justify-between text-[11px] text-[#9aa3b2] pt-0.5">
                  <span>{prettyEnum(tac.mentality)}</span>
                  <span className="text-[#3b4252]">•</span>
                  <span>{prettyEnum(tac.pressing_intensity)}</span>
                  <span className="text-[#3b4252]">•</span>
                  <span>{prettyEnum(tac.defensive_line)} Line</span>
                </div>
              )}
            </div>
          </div>
        </section>

        {/* Right: Clean League Standings Snapshot (Top 8) */}
        <section className="col-span-12 lg:col-span-5 ofm-panel overflow-hidden flex flex-col">
          <div className="ofm-panel-head">
            <span className="text-white">{data.competition_name} — Top 8</span>
            <button
              type="button"
              onClick={() => onNavigate('table')}
              className="text-xs font-semibold text-[#b4bcc9] hover:text-white normal-case tracking-normal inline-flex items-center gap-1 cursor-pointer"
            >
              Full Table <ArrowUpRight className="w-3.5 h-3.5" />
            </button>
          </div>
          <div className="flex-1 overflow-x-auto">
            <table className="ofm-table">
              <caption className="sr-only">Top 8 standings snapshot</caption>
              <thead>
                <tr>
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
                  const zoneColor =
                    r.zone === 'Champion'
                      ? '#e0b248'
                      : r.zone === 'Promotion'
                      ? '#24ad73'
                      : r.zone === 'Continental'
                      ? '#5ba0de'
                      : 'transparent';
                  return (
                    <tr
                      key={r.club_id}
                      style={{
                        boxShadow: `inset 3px 0 0 0 ${isUser ? uc.primary_color : zoneColor}`,
                        backgroundColor: isUser ? '#212633' : undefined,
                      }}
                    >
                      <td className="py-2 px-3 font-mono-num font-bold text-[#c5ccd8]">{r.position}</td>
                      <td className={`py-2 px-2 truncate max-w-[165px] ${isUser ? 'font-bold text-white' : 'text-[#e2e7f0]'}`}>
                        {r.club_name}
                      </td>
                      <td className="py-2 px-2 text-right font-mono-num text-[#9aa3b2]">{r.played}</td>
                      <td className="py-2 px-2 text-right font-mono-num text-[#b4bcc9]">
                        {r.goal_difference >= 0 ? `+${r.goal_difference}` : r.goal_difference}
                      </td>
                      <td className="py-2 px-3 text-right font-mono-num font-bold text-white">{r.points}</td>
                      <td className="py-2 px-3 text-right">
                        <div className="inline-flex gap-0.5">
                          {r.recent_form.map((f, idx) => (
                            <span
                              key={idx}
                              className={`w-4 h-4 text-[10px] font-mono-num font-bold inline-flex items-center justify-center rounded-[2px] ${
                                f === 'W'
                                  ? 'bg-[#1c362a] text-[#5ce09e]'
                                  : f === 'D'
                                  ? 'bg-[#262b36] text-[#c5ccd8]'
                                  : 'bg-[#381d20] text-[#f09294]'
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
      </div>

      {/* 3. Secondary Row (Equal Height): Squad Leaders & Finances (6 cols) | Manager Inbox (6 cols) */}
      <div className="grid grid-cols-12 gap-3.5 items-stretch flex-1 min-h-[260px]">
        {/* Left: Key Performers + Clean Financial Summary Footer */}
        <section className="col-span-12 lg:col-span-6 ofm-panel overflow-hidden flex flex-col justify-between">
          <div>
            <div className="ofm-panel-head">
              <span className="text-white">Key Performers</span>
              <button
                type="button"
                onClick={() => onNavigate('squad')}
                className="text-xs font-semibold text-[#b4bcc9] hover:text-white normal-case tracking-normal inline-flex items-center gap-1 cursor-pointer"
              >
                Full Squad ({pulse?.squad_size ?? 0}) <ArrowUpRight className="w-3.5 h-3.5" />
              </button>
            </div>
            <div className="divide-y divide-[#222731]">
              {pulse?.top_scorer && (
                <button
                  type="button"
                  onClick={() => onSelectPlayer?.(pulse.top_scorer!.id)}
                  className="w-full px-4 py-3 flex items-center justify-between gap-3 hover:bg-[#1e232e] transition-colors text-left cursor-pointer"
                >
                  <div className="flex items-center gap-3 min-w-0">
                    <div
                      className="w-9 h-9 rounded-[4px] flex items-center justify-center font-display text-lg font-bold shrink-0"
                      style={{ backgroundColor: uc.primary_color, color: clubInk }}
                    >
                      {pulse.top_scorer.shirt_number}
                    </div>
                    <div className="min-w-0">
                      <div className="flex items-center gap-2">
                        <span className="font-bold text-sm text-white truncate">{pulse.top_scorer.name}</span>
                        <span className={`px-1.5 py-0.5 border text-[10px] font-bold rounded-[2px] ${posBadgeClass(pulse.top_scorer.position)}`}>
                          {pulse.top_scorer.position}
                        </span>
                      </div>
                      <div className="text-xs text-[#9aa3b2] mt-0.5">
                        Top Scorer • {pulse.top_scorer.appearances} Apps •{' '}
                        <span className="font-mono-num">{pulse.top_scorer.xg.toFixed(2)} xG</span>
                      </div>
                    </div>
                  </div>
                  <div className="text-right font-mono-num shrink-0">
                    <span className="font-display text-2xl font-bold text-[#5ce09e]">{pulse.top_scorer.goals}</span>
                    <span className="ml-1.5 text-[11px] uppercase text-[#848d9e]">Goals</span>
                  </div>
                </button>
              )}

              {pulse?.top_assister && (
                <button
                  type="button"
                  onClick={() => onSelectPlayer?.(pulse.top_assister!.id)}
                  className="w-full px-4 py-3 flex items-center justify-between gap-3 hover:bg-[#1e232e] transition-colors text-left cursor-pointer"
                >
                  <div className="flex items-center gap-3 min-w-0">
                    <div className="w-9 h-9 rounded-[4px] bg-[#1e232e] border border-[#3b4252] flex items-center justify-center font-display text-lg font-bold text-white shrink-0">
                      {pulse.top_assister.shirt_number}
                    </div>
                    <div className="min-w-0">
                      <div className="flex items-center gap-2">
                        <span className="font-bold text-sm text-white truncate">{pulse.top_assister.name}</span>
                        <span className={`px-1.5 py-0.5 border text-[10px] font-bold rounded-[2px] ${posBadgeClass(pulse.top_assister.position)}`}>
                          {pulse.top_assister.position}
                        </span>
                      </div>
                      <div className="text-xs text-[#9aa3b2] mt-0.5">
                        Playmaker • {pulse.top_assister.key_passes} Key Passes •{' '}
                        <span className="font-mono-num">{pulse.top_assister.xa.toFixed(2)} xA</span>
                      </div>
                    </div>
                  </div>
                  <div className="text-right font-mono-num shrink-0">
                    <span className="font-display text-2xl font-bold text-[#6baee8]">{pulse.top_assister.assists}</span>
                    <span className="ml-1.5 text-[11px] uppercase text-[#848d9e]">Assists</span>
                  </div>
                </button>
              )}

              {pulse?.top_rated && (
                <button
                  type="button"
                  onClick={() => onSelectPlayer?.(pulse.top_rated!.id)}
                  className="w-full px-4 py-3 flex items-center justify-between gap-3 hover:bg-[#1e232e] transition-colors text-left cursor-pointer"
                >
                  <div className="flex items-center gap-3 min-w-0">
                    <div className="w-9 h-9 rounded-[4px] bg-[#1e232e] border border-[#3b4252] flex items-center justify-center font-display text-lg font-bold text-[#e0b248] shrink-0">
                      {pulse.top_rated.shirt_number}
                    </div>
                    <div className="min-w-0">
                      <div className="flex items-center gap-2">
                        <span className="font-bold text-sm text-white truncate">{pulse.top_rated.name}</span>
                        <span className={`px-1.5 py-0.5 border text-[10px] font-bold rounded-[2px] ${posBadgeClass(pulse.top_rated.position)}`}>
                          {pulse.top_rated.position}
                        </span>
                      </div>
                      <div className="text-xs text-[#9aa3b2] mt-0.5">
                        {pulse.top_rated.avg_rating > 0 ? 'Highest Rated' : 'Star Player'} • CA {pulse.top_rated.ca} •{' '}
                        {Math.round(pulse.top_rated.condition * 100)}% Fit
                      </div>
                    </div>
                  </div>
                  <div className="text-right font-mono-num shrink-0">
                    <span className="font-display text-2xl font-bold text-[#e0b248]">
                      {pulse.top_rated.avg_rating > 0 ? pulse.top_rated.avg_rating.toFixed(2) : pulse.top_rated.ca}
                    </span>
                    <span className="ml-1.5 text-[11px] uppercase text-[#848d9e]">
                      {pulse.top_rated.avg_rating > 0 ? 'Rating' : 'CA'}
                    </span>
                  </div>
                </button>
              )}
            </div>
          </div>

          {/* Clean Integrated Financial Bar */}
          <div className="px-4 py-3 bg-[#12151c] border-t border-[#292e3a] flex flex-wrap items-center justify-between gap-4 text-xs">
            <div className="flex items-center gap-5 font-mono-num">
              <div>
                <div className="text-[10px] font-sans font-bold uppercase tracking-[0.06em] text-[#848d9e]">Balance</div>
                <div className="font-bold text-sm text-white">{formatMoney(uc.balance)}</div>
              </div>
              <div>
                <div className="text-[10px] font-sans font-bold uppercase tracking-[0.06em] text-[#848d9e]">Wage Use</div>
                <div
                  className={`font-bold text-sm ${
                    wageRatio > 100 ? 'text-[#f09294]' : wageRatio > 90 ? 'text-[#e0b248]' : 'text-[#c5ccd8]'
                  }`}
                >
                  {wageRatio}%
                </div>
              </div>
            </div>
            <div className="flex items-center gap-2">
              <button type="button" onClick={() => onNavigate('transfers')} className="ofm-btn py-1.5 px-3 text-xs">
                Transfers
              </button>
              <button type="button" onClick={() => onNavigate('club_info')} className="ofm-btn py-1.5 px-3 text-xs">
                Club &amp; FFP
              </button>
            </div>
          </div>
        </section>

        {/* Right: Clean Manager Inbox */}
        <section className="col-span-12 lg:col-span-6 ofm-panel overflow-hidden flex flex-col">
          <div className="ofm-panel-head">
            <span className="text-white">Manager Inbox &amp; Club Wire</span>
            <span className="font-mono-num text-[#848d9e]">{data.news.length} ITEMS</span>
          </div>
          <div className="divide-y divide-[#222731] flex-1 overflow-y-auto max-h-[300px]">
            {data.news.map((item, idx) => {
              const h = item.headline.toLowerCase();
              const accent =
                h.includes('bid') || h.includes('cup') || h.includes('season')
                  ? '#e0b248'
                  : h.includes('scout')
                  ? '#5ba0de'
                  : h.includes('matchday') || h.includes('transfer')
                  ? '#24ad73'
                  : '#3b4252';
              return (
                <article
                  key={idx}
                  className="px-4 py-3 hover:bg-[#1d222c] transition-colors"
                  style={{ boxShadow: `inset 3px 0 0 0 ${accent}` }}
                >
                  <div className="flex items-baseline justify-between gap-3">
                    <h3 className="text-[13px] font-bold text-white leading-snug">{item.headline}</h3>
                    <span className="text-xs font-mono-num text-[#848d9e] shrink-0">{item.date}</span>
                  </div>
                  <p className="text-xs text-[#b4bcc9] mt-1 leading-relaxed">{item.body}</p>
                </article>
              );
            })}
          </div>
        </section>
      </div>

      {/* 4. Past Seasons & Honors Archive (only after Season 1 finishes) */}
      {data.season_history && data.season_history.length > 0 && (
        <section className="ofm-panel overflow-hidden shrink-0">
          <div className="ofm-panel-head">
            <span className="text-white">Past Seasons &amp; Honors Archive</span>
            <span className="font-mono-num text-[#848d9e]">{data.season_history.length} SEASONS</span>
          </div>
          <div className="overflow-x-auto">
            <table className="ofm-table">
              <thead>
                <tr>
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
                  <tr key={h.season}>
                    <td className="py-2 px-3 font-mono-num font-bold text-white">{h.season}</td>
                    <td className="py-2 px-3 text-[#e0b248] font-semibold">{h.tier1_champion}</td>
                    <td className="py-2 px-3 text-[#5ce09e]">{h.tier2_champion}</td>
                    <td className="py-2 px-3 text-white font-semibold">{h.cup_winner}</td>
                    <td className="py-2 px-3 text-[#c5ccd8]">
                      {h.top_scorer_name} ({h.top_scorer_goals})
                    </td>
                    <td className="py-2 px-3 text-[#9aa3b2]">{h.promoted_clubs.join(', ') || '—'}</td>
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
