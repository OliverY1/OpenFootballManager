import React, { useEffect, useState } from 'react';
import { BarChart3, GitBranch } from 'lucide-react';
import { rpc } from '../api';
import type {
  ClubAnalyticsRow,
  CompletedMatchRecord,
  DataHubResponse,
} from '../types';

const PITCH_L = 105;
const PITCH_W = 68;

export const DataHubView: React.FC<{
  onSelectPlayer: (pid: string) => void;
}> = ({ onSelectPlayer }) => {
  const [subTab, setSubTab] = useState<'match' | 'league'>('match');
  const [data, setData] = useState<DataHubResponse | null>(null);
  const [selectedMatch, setSelectedMatch] = useState<{
    record: CompletedMatchRecord;
    homeName: string;
    awayName: string;
    homeColor: string;
    awayColor: string;
  } | null>(null);
  const [focusSide, setFocusSide] = useState<'Home' | 'Away'>('Home');
  const [loadError, setLoadError] = useState<string>('');

  const loadHub = async (compId?: string) => {
    setLoadError('');
    try {
      const res = await rpc<DataHubResponse>('get_data_hub', compId ? { competition_id: compId } : {});
      setData(res);
      if (res.hub.latest_match) {
        const latestSummary = res.hub.user_matches.find(
          (m) => m.fixture_id === res.hub.latest_match?.fixture_id
        );
        setFocusSide(latestSummary && !latestSummary.is_user_home ? 'Away' : 'Home');
        setSelectedMatch({
          record: res.hub.latest_match,
          homeName: res.hub.latest_home_name,
          awayName: res.hub.latest_away_name,
          homeColor: res.hub.latest_home_color,
          awayColor: res.hub.latest_away_color,
        });
      } else {
        setSelectedMatch(null);
      }
    } catch (e: any) {
      setLoadError(e?.message || 'Unable to load Data Hub telemetry');
    }
  };

  const selectMatchById = async (fixtureId: string) => {
    try {
      const res = await rpc<{
        match: CompletedMatchRecord;
        home_name: string;
        away_name: string;
        home_color: string;
        away_color: string;
      }>('get_match_analysis', { fixture_id: fixtureId });
      const summary = data?.hub.user_matches.find((m) => m.fixture_id === fixtureId);
      if (summary) {
        setFocusSide(summary.is_user_home ? 'Home' : 'Away');
      }
      setSelectedMatch({
        record: res.match,
        homeName: res.home_name,
        awayName: res.away_name,
        homeColor: res.home_color,
        awayColor: res.away_color,
      });
    } catch (e: any) {
      setLoadError(e?.message || 'Unable to load match analysis');
    }
  };

  useEffect(() => {
    loadHub();
  }, []);

  if (loadError && !data) {
    return (
      <div className="h-full flex items-center justify-center gap-3 text-[#f09294] text-sm">
        <span>{loadError}</span>
        <button type="button" onClick={() => loadHub()} className="ofm-btn py-1 px-3 text-xs">
          Retry
        </button>
      </div>
    );
  }

  if (!data) {
    return (
      <div className="h-full flex items-center justify-center text-[#9aa3b2] text-sm">
        Compiling match &amp; league telemetry...
      </div>
    );
  }

  const { hub, competitions } = data;
  const playedClubs = hub.club_analytics.filter((c) => c.matches_played > 0);

  return (
    <div className="h-full flex flex-col gap-3 min-h-0 overflow-hidden">
      {/* Top Controls Bar */}
      <div className="flex items-center justify-between gap-3 shrink-0 flex-wrap">
        <div className="flex items-center gap-1.5">
          {[
            { id: 'match', label: 'Match Analysis (Pass Network & Heatmap)', Icon: GitBranch },
            { id: 'league', label: 'League Scatter Plots & Telemetry', Icon: BarChart3 },
          ].map(({ id, label, Icon }) => (
            <button
              key={id}
              type="button"
              onClick={() => setSubTab(id as 'match' | 'league')}
              className={`px-3.5 py-2 text-xs font-semibold uppercase tracking-[0.05em] flex items-center gap-2 rounded-[4px] border cursor-pointer transition-colors ${
                subTab === id
                  ? 'bg-[#222834] border-[#4b5568] text-white'
                  : 'bg-[#151820] border-[#262b36] text-[#9aa3b2] hover:text-white'
              }`}
            >
              <Icon className="w-3.5 h-3.5" />
              {label}
            </button>
          ))}
        </div>

        {subTab === 'league' && (
          <div className="flex items-center gap-1.5">
            {competitions.map((c) => (
              <button
                key={c.id}
                type="button"
                onClick={() => loadHub(c.id)}
                className={`px-2.5 py-1.5 text-xs font-semibold rounded-[4px] border cursor-pointer ${
                  hub.competition_id === c.id
                    ? 'bg-[#222834] border-[#4b5568] text-white'
                    : 'bg-[#14171f] border-[#262b36] text-[#9aa3b2] hover:text-white'
                }`}
              >
                {c.name}
              </button>
            ))}
          </div>
        )}
      </div>

      {/* ─── SUB-TAB 1: POST-MATCH PASS NETWORK, HEATMAP & SHOT MAP ─── */}
      {subTab === 'match' && (
        <div className="flex-1 min-h-0 flex flex-col gap-3 overflow-y-auto pr-1">
          {!selectedMatch ? (
            <div className="ofm-panel p-8 text-center text-sm text-[#8d96a6]">
              No completed matches yet this season. Play your opening fixture to inspect pass networks, 12×8 pitch
              heatmaps, field tilt, and shot maps.
            </div>
          ) : (
            <>
              {/* Match Selector Strip */}
              <div className="ofm-panel px-4 py-2.5 flex items-center justify-between gap-3 flex-wrap shrink-0">
                <div className="flex items-center gap-3">
                  <span className="text-[11px] uppercase tracking-[0.07em] text-[#848d9e] font-semibold">
                    Inspect Match
                  </span>
                  <select
                    value={selectedMatch.record.fixture_id}
                    onChange={(e) => selectMatchById(e.target.value)}
                    className="ofm-select text-xs font-mono-num"
                  >
                    {hub.user_matches.map((m) => (
                      <option key={m.fixture_id} value={m.fixture_id}>
                        {m.is_knockout || m.fixture_id.startsWith('cup_')
                          ? `Cup (${m.date})`
                          : `MD ${m.matchday} (${m.date})`}{' '}
                        — {m.home_name} {m.home_goals}-{m.away_goals} {m.away_name} (xG{' '}
                        {m.home_xg.toFixed(2)}–{m.away_xg.toFixed(2)})
                      </option>
                    ))}
                  </select>
                </div>

                <div className="flex items-center gap-1.5">
                  <button
                    type="button"
                    onClick={() => setFocusSide('Home')}
                    className={`px-3 py-1 text-xs font-semibold rounded-[3px] border cursor-pointer ${
                      focusSide === 'Home'
                        ? 'bg-[#222834] border-[#5ce09e] text-white'
                        : 'bg-[#13161d] border-[#292e3a] text-[#9aa3b2]'
                    }`}
                  >
                    {selectedMatch.homeName} (Home)
                  </button>
                  <button
                    type="button"
                    onClick={() => setFocusSide('Away')}
                    className={`px-3 py-1 text-xs font-semibold rounded-[3px] border cursor-pointer ${
                      focusSide === 'Away'
                        ? 'bg-[#222834] border-[#e0b248] text-white'
                        : 'bg-[#13161d] border-[#292e3a] text-[#9aa3b2]'
                    }`}
                  >
                    {selectedMatch.awayName} (Away)
                  </button>
                </div>
              </div>

              {/* Row 1: Pass Network + 12x8 Pitch Heatmap */}
              <div className="grid grid-cols-12 gap-3.5">
                <div className="col-span-12 xl:col-span-6 ofm-panel p-4 flex flex-col gap-2.5">
                  <div className="flex items-center justify-between">
                    <div>
                      <h3 className="text-sm font-bold text-white">
                        Pass Network — {focusSide === 'Home' ? selectedMatch.homeName : selectedMatch.awayName}
                      </h3>
                      <div className="text-xs text-[#848d9e]">
                        Nodes = average attacking position (size = touches) • Links = completed passes (attacking →)
                      </div>
                    </div>
                  </div>
                  <PassNetworkSvg
                    stats={selectedMatch.record.stats}
                    team={focusSide}
                    teamColor={focusSide === 'Home' ? selectedMatch.homeColor : selectedMatch.awayColor}
                    onSelectPlayer={onSelectPlayer}
                  />
                </div>

                <div className="col-span-12 xl:col-span-6 ofm-panel p-4 flex flex-col gap-2.5">
                  <div className="flex items-center justify-between">
                    <div>
                      <h3 className="text-sm font-bold text-white">
                        12×8 Possession Heatmap &amp; Territory Tilt
                      </h3>
                      <div className="text-xs text-[#848d9e]">
                        Simulated ball control zones normalized left-to-right attacking direction (→)
                      </div>
                    </div>
                  </div>
                  <HeatmapSvg
                    grid={
                      focusSide === 'Home'
                        ? selectedMatch.record.stats.home_heatmap || []
                        : selectedMatch.record.stats.away_heatmap || []
                    }
                  />
                  {/* Territory Tilt & Key Tactical Telemetry Strip */}
                  <div className="grid grid-cols-4 gap-2 pt-1 font-mono-num text-xs">
                    {(() => {
                      const ts =
                        focusSide === 'Home' ? selectedMatch.record.stats.home : selectedMatch.record.stats.away;
                      return (
                        <>
                          <div className="bg-[#111319] border border-[#232833] rounded-[4px] p-2">
                            <div className="text-[10px] font-sans uppercase text-[#848d9e]">Field Tilt</div>
                            <div className="text-sm font-bold text-[#5ce09e]">
                              {(ts.field_tilt_pct > 0 ? ts.field_tilt_pct : ts.possession_pct).toFixed(1)}%
                            </div>
                          </div>
                          <div className="bg-[#111319] border border-[#232833] rounded-[4px] p-2">
                            <div className="text-[10px] font-sans uppercase text-[#848d9e]">Possession</div>
                            <div className="text-sm font-bold text-white">{ts.possession_pct.toFixed(1)}%</div>
                          </div>
                          <div className="bg-[#111319] border border-[#232833] rounded-[4px] p-2">
                            <div className="text-[10px] font-sans uppercase text-[#848d9e]">PPDA (Press)</div>
                            <div className="text-sm font-bold text-[#e0b248]">{ts.ppda.toFixed(1)}</div>
                          </div>
                          <div className="bg-[#111319] border border-[#232833] rounded-[4px] p-2">
                            <div className="text-[10px] font-sans uppercase text-[#848d9e]">Def Line</div>
                            <div className="text-sm font-bold text-[#c5ccd8]">
                              {ts.avg_defensive_line_x.toFixed(1)}m
                            </div>
                          </div>
                        </>
                      );
                    })()}
                  </div>
                </div>
              </div>

              {/* Row 2: Match Shot Map + Top Match Performers */}
              <div className="grid grid-cols-12 gap-3.5">
                <div className="col-span-12 xl:col-span-5 ofm-panel p-4 flex flex-col gap-2.5">
                  <h3 className="text-sm font-bold text-white">
                    Match Shot Map ({selectedMatch.record.stats.shots_log?.length || 0} Shots)
                  </h3>
                  <MatchShotMapSvg
                    shots={selectedMatch.record.stats.shots_log || []}
                    homeName={selectedMatch.homeName}
                    awayName={selectedMatch.awayName}
                  />
                </div>

                <div className="col-span-12 xl:col-span-7 ofm-panel p-4 flex flex-col gap-2">
                  <h3 className="text-sm font-bold text-white">
                    Top Match Performers ({focusSide === 'Home' ? selectedMatch.homeName : selectedMatch.awayName})
                  </h3>
                  <div className="overflow-x-auto" tabIndex={0} role="region" aria-label="Top match performers">
                    <table className="ofm-table text-[13px] min-w-[540px]">
                      <thead>
                        <tr>
                          <th>Player</th>
                          <th className="text-right">Min</th>
                          <th className="text-right">G / A</th>
                          <th className="text-right">xG</th>
                          <th className="text-right">Pass</th>
                          <th className="text-right">Def</th>
                          <th className="text-right">Rating</th>
                        </tr>
                      </thead>
                      <tbody>
                        {Object.values(selectedMatch.record.stats.players || {})
                          .filter((p: any) => p.team === focusSide)
                          .sort((a: any, b: any) => (b.rating || 0) - (a.rating || 0))
                          .slice(0, 8)
                          .map((p: any) => (
                            <tr
                              key={p.player_id}
                              onClick={() => onSelectPlayer(p.player_id)}
                              className="cursor-pointer hover:bg-[#1c212c]"
                            >
                              <td className="font-semibold text-white">{p.player_name}</td>
                              <td className="text-right font-mono-num text-[#9aa3b2]">{p.minutes_played}'</td>
                              <td className="text-right font-mono-num">
                                {p.goals} / {p.assists}
                              </td>
                              <td className="text-right font-mono-num text-[#c5ccd8]">{(p.xg || 0).toFixed(2)}</td>
                              <td className="text-right font-mono-num text-[#9aa3b2]">
                                {p.passes_completed}/{p.passes_attempted}
                              </td>
                              <td className="text-right font-mono-num text-[#9aa3b2]">
                                {(p.tackles_won || 0) + (p.interceptions || 0)}
                              </td>
                              <td className="text-right font-mono-num font-bold text-[#5ce09e]">
                                {(p.rating || 0).toFixed(1)}
                              </td>
                            </tr>
                          ))}
                      </tbody>
                    </table>
                  </div>
                </div>
              </div>
            </>
          )}
        </div>
      )}

      {/* ─── SUB-TAB 2: LEAGUE SCATTER PLOTS & EFFICIENCY LEDGER ─── */}
      {subTab === 'league' && (
        <div className="flex-1 min-h-0 flex flex-col gap-3.5 overflow-y-auto pr-1">
          {playedClubs.length === 0 ? (
            <div className="ofm-panel p-8 text-center text-sm text-[#9aa3b2]">
              Complete at least 1 matchday to generate League xG Efficiency and Pressing Style scatter plots.
            </div>
          ) : (
            <>
              <div className="grid grid-cols-12 gap-3.5">
                <div className="col-span-12 xl:col-span-6 ofm-panel p-4 flex flex-col gap-2">
                  <h3 className="text-sm font-bold text-white">
                    Attacking xG vs Defensive xGA (Per Match)
                  </h3>
                  <div className="text-xs text-[#848d9e]">
                    Top-Right = Elite Attack & Tight Defense • Your club highlighted in emerald
                  </div>
                  <LeagueScatterPlot
                    rows={playedClubs}
                    xAccessor={(r) => r.xg_for_per_match}
                    yAccessor={(r) => r.xg_against_per_match}
                    xLabel="xG Created / Match →"
                    yLabel="← Lower xG Conceded / Match"
                    invertY
                    topRightTag="ELITE CONTENDERS"
                    bottomLeftTag="STRUGGLING"
                  />
                </div>

                <div className="col-span-12 xl:col-span-6 ofm-panel p-4 flex flex-col gap-2">
                  <h3 className="text-sm font-bold text-white">
                    Possession % vs Pressing Intensity (PPDA)
                  </h3>
                  <div className="text-xs text-[#848d9e]">
                    Lower PPDA = More aggressive high press • Top-Right = High-Pressing Dominators
                  </div>
                  <LeagueScatterPlot
                    rows={playedClubs}
                    xAccessor={(r) => r.possession_pct}
                    yAccessor={(r) => r.ppda}
                    xLabel="Possession % →"
                    yLabel="← Intense Press (Lower PPDA)"
                    invertY
                    topRightTag="HIGH-PRESS DOMINATORS"
                    bottomLeftTag="LOW-BLOCK COUNTERS"
                  />
                </div>
              </div>

              <section className="ofm-panel p-4">
                <h3 className="text-sm font-bold text-white mb-2.5">
                  {hub.competition_name} — Season Analytics Ledger
                </h3>
                <div className="overflow-x-auto" tabIndex={0} role="region" aria-label="Season analytics ledger">
                  <table className="ofm-table text-[13px] min-w-[780px]">
                    <thead>
                      <tr>
                        <th>Club</th>
                        <th className="text-right">MP</th>
                        <th className="text-right">xG / M</th>
                        <th className="text-right">xGA / M</th>
                        <th className="text-right">xGD / M</th>
                        <th className="text-right">Poss %</th>
                        <th className="text-right">Tilt %</th>
                        <th className="text-right">PPDA</th>
                        <th className="text-right">Pass %</th>
                        <th className="text-right">Def Line</th>
                      </tr>
                    </thead>
                    <tbody>
                      {hub.club_analytics.map((r) => {
                        const xgd = r.xg_for_per_match - r.xg_against_per_match;
                        return (
                          <tr key={r.club_id} className={r.is_user ? 'bg-[#17231e]' : ''}>
                            <td className="font-semibold text-white">
                              {r.club_name}
                              {r.is_user && (
                                <span className="ml-2 text-[10px] uppercase text-[#5ce09e] font-bold">YOU</span>
                              )}
                            </td>
                            <td className="text-right font-mono-num text-[#9aa3b2]">{r.matches_played}</td>
                            <td className="text-right font-mono-num text-white">{r.xg_for_per_match.toFixed(2)}</td>
                            <td className="text-right font-mono-num text-[#c5ccd8]">
                              {r.xg_against_per_match.toFixed(2)}
                            </td>
                            <td
                              className={`text-right font-mono-num font-bold ${
                                xgd >= 0 ? 'text-[#5ce09e]' : 'text-[#ee6e6e]'
                              }`}
                            >
                              {xgd >= 0 ? '+' : ''}
                              {xgd.toFixed(2)}
                            </td>
                            <td className="text-right font-mono-num">{r.possession_pct.toFixed(1)}%</td>
                            <td className="text-right font-mono-num text-[#c5ccd8]">{r.field_tilt_pct.toFixed(1)}%</td>
                            <td className="text-right font-mono-num text-[#e0b248]">{r.ppda.toFixed(1)}</td>
                            <td className="text-right font-mono-num">{r.pass_accuracy_pct.toFixed(1)}%</td>
                            <td className="text-right font-mono-num text-[#9aa3b2]">{r.avg_def_line_x.toFixed(1)}m</td>
                          </tr>
                        );
                      })}
                    </tbody>
                  </table>
                </div>
              </section>
            </>
          )}
        </div>
      )}
    </div>
  );
};

/* ═══════════════════════════════════════════════════════════════════════════
   SVG VISUALIZATION COMPONENTS (100% DATA-DRIVEN)
   ═══════════════════════════════════════════════════════════════════════════ */

const PassNetworkSvg: React.FC<{
  stats: CompletedMatchRecord['stats'];
  team: 'Home' | 'Away';
  teamColor: string;
  onSelectPlayer: (pid: string) => void;
}> = ({ stats, team, teamColor, onSelectPlayer }) => {
  const teamPlayers = Object.values(stats.players || {})
    .filter((p: any) => p.team === team && (p.avg_x || 0) > 0)
    .sort((a: any, b: any) => (b.minutes_played || 0) - (a.minutes_played || 0))
    .slice(0, 11);

  const byId = new Map<string, any>();
  for (const p of teamPlayers) byId.set(String(p.player_id), p);

  const links = (stats.pass_network || []).filter(
    (l) => l.team === team && byId.has(l.from_id) && byId.has(l.to_id)
  );
  const maxLink = Math.max(4, ...links.map((l) => l.count));
  const maxTouches = Math.max(12, ...teamPlayers.map((p: any) => p.touches || 10));

  const toX = (mx: number) => 16 + (Math.max(2, Math.min(PITCH_L - 2, mx)) / PITCH_L) * 388;
  const toY = (my: number) => 14 + (Math.max(2, Math.min(PITCH_W - 2, my)) / PITCH_W) * 242;

  return (
    <svg viewBox="0 0 420 270" className="w-full h-64 bg-[#143721] border border-[#2a4936] rounded-[4px]">
      {/* Pitch lines */}
      <rect x="16" y="14" width="388" height="242" fill="none" stroke="rgba(255,255,255,0.34)" strokeWidth="1.2" />
      <line x1="210" y1="14" x2="210" y2="256" stroke="rgba(255,255,255,0.28)" strokeWidth="1" />
      <circle cx="210" cy="135" r="32" fill="none" stroke="rgba(255,255,255,0.28)" strokeWidth="1" />
      <rect x="16" y="64" width="60" height="142" fill="none" stroke="rgba(255,255,255,0.28)" strokeWidth="1" />
      <rect x="344" y="64" width="60" height="142" fill="none" stroke="rgba(255,255,255,0.28)" strokeWidth="1" />

      {/* Pass links */}
      {links.map((l, idx) => {
        const a = byId.get(l.from_id);
        const b = byId.get(l.to_id);
        const ratio = l.count / maxLink;
        return (
          <line
            key={idx}
            x1={toX(a.avg_x)}
            y1={toY(a.avg_y)}
            x2={toX(b.avg_x)}
            y2={toY(b.avg_y)}
            stroke="#e2e8f0"
            strokeOpacity={0.18 + ratio * 0.65}
            strokeWidth={1.1 + ratio * 5.2}
            strokeLinecap="round"
          >
            <title>
              {a.player_name} ↔ {b.player_name}: {l.count} completed passes
            </title>
          </line>
        );
      })}

      {/* Player nodes */}
      {teamPlayers.map((p: any) => {
        const cx = toX(p.avg_x);
        const cy = toY(p.avg_y);
        const r = 7 + ((p.touches || 8) / maxTouches) * 7;
        const surname = String(p.player_name || '').split(' ').slice(-1)[0];
        return (
          <g key={p.player_id} className="cursor-pointer" onClick={() => onSelectPlayer(p.player_id)}>
            <circle cx={cx} cy={cy} r={r} fill={teamColor} stroke="#f8fafc" strokeWidth="1.6">
              <title>
                {p.player_name}: {p.passes_completed}/{p.passes_attempted} passes, {p.touches || 0} touches, rating{' '}
                {(p.rating || 0).toFixed(1)}
              </title>
            </circle>
            <text
              x={cx}
              y={cy + r + 10}
              textAnchor="middle"
              fill="#f3f5f8"
              fontSize="9"
              fontWeight="600"
              style={{ textShadow: '0 1px 2px #000' }}
            >
              {surname}
            </text>
          </g>
        );
      })}

      {teamPlayers.length === 0 && (
        <text x="210" y="138" textAnchor="middle" fill="#cbd5e1" fontSize="11">
          No spatial pass network recorded for this match.
        </text>
      )}
    </svg>
  );
};

const HeatmapSvg: React.FC<{ grid: number[] }> = ({ grid }) => {
  const cells = grid.length === 96 ? grid : new Array(96).fill(0);
  const maxVal = Math.max(1, ...cells);
  const cellW = 388 / 12;
  const cellH = 242 / 8;

  return (
    <svg viewBox="0 0 420 270" className="w-full h-52 bg-[#143721] border border-[#2a4936] rounded-[4px]">
      {/* 12x8 heatmap bins */}
      {cells.map((val, idx) => {
        if (val <= 0) return null;
        const col = idx % 12;
        const row = Math.floor(idx / 12);
        const norm = val / maxVal;
        const fill =
          norm > 0.72
            ? `rgba(239, 68, 68, ${0.35 + norm * 0.45})`
            : norm > 0.4
            ? `rgba(245, 158, 11, ${0.25 + norm * 0.42})`
            : `rgba(34, 197, 94, ${0.15 + norm * 0.35})`;
        return (
          <rect
            key={idx}
            x={16 + col * cellW}
            y={14 + row * cellH}
            width={cellW + 0.5}
            height={cellH + 0.5}
            fill={fill}
          >
            <title>Zone ({col + 1}, {row + 1}): {val} possession samples</title>
          </rect>
        );
      })}

      {/* Pitch overlay lines */}
      <rect x="16" y="14" width="388" height="242" fill="none" stroke="rgba(255,255,255,0.42)" strokeWidth="1.2" />
      <line x1="210" y1="14" x2="210" y2="256" stroke="rgba(255,255,255,0.34)" strokeWidth="1" />
      <circle cx="210" cy="135" r="32" fill="none" stroke="rgba(255,255,255,0.34)" strokeWidth="1" />
      <rect x="16" y="64" width="60" height="142" fill="none" stroke="rgba(255,255,255,0.34)" strokeWidth="1" />
      <rect x="344" y="64" width="60" height="142" fill="none" stroke="rgba(255,255,255,0.34)" strokeWidth="1" />
    </svg>
  );
};

const MatchShotMapSvg: React.FC<{
  shots: NonNullable<CompletedMatchRecord['stats']['shots_log']>;
  homeName: string;
  awayName: string;
}> = ({ shots, homeName, awayName }) => (
  <div>
    <svg viewBox="0 0 420 260" className="w-full h-56 bg-[#143721] border border-[#2a4936] rounded-[4px]">
      <rect x="16" y="12" width="388" height="236" fill="none" stroke="rgba(255,255,255,0.4)" strokeWidth="1.2" />
      <line x1="210" y1="12" x2="210" y2="248" stroke="rgba(255,255,255,0.34)" strokeWidth="1" />
      <circle cx="210" cy="130" r="30" fill="none" stroke="rgba(255,255,255,0.34)" strokeWidth="1" />
      <rect x="16" y="62" width="58" height="136" fill="none" stroke="rgba(255,255,255,0.34)" strokeWidth="1" />
      <rect x="346" y="62" width="58" height="136" fill="none" stroke="rgba(255,255,255,0.34)" strokeWidth="1" />
      {shots.map((s, idx) => {
        const sx = 16 + (s.x / PITCH_L) * 388;
        const sy = 12 + (s.y / PITCH_W) * 236;
        const r = 3.5 + Math.min(8, s.xg * 18);
        const col = s.team === 'Home' ? '#38bdf8' : '#e0b248';
        return (
          <circle
            key={idx}
            cx={sx}
            cy={sy}
            r={r}
            fill={s.is_goal ? '#24ad73' : col}
            fillOpacity={s.is_goal ? 0.95 : s.on_target ? 0.65 : 0.28}
            stroke={s.is_goal ? '#ffffff' : col}
            strokeWidth={s.is_goal ? 1.8 : 1.1}
          >
            <title>
              {s.minute}' {s.player_name} — xG {s.xg.toFixed(2)} ({s.is_goal ? 'GOAL' : s.on_target ? 'On Target' : 'Off Target'})
            </title>
          </circle>
        );
      })}
    </svg>
    <div className="flex items-center justify-between text-[11px] text-[#9aa3b2] mt-1.5">
      <span className="flex items-center gap-1.5">
        <span className="w-2.5 h-2.5 rounded-full bg-[#38bdf8] inline-block" /> {homeName}
      </span>
      <span className="flex items-center gap-1.5">
        <span className="w-2.5 h-2.5 rounded-full bg-[#24ad73] border border-white inline-block" /> Goal
      </span>
      <span className="flex items-center gap-1.5">
        <span className="w-2.5 h-2.5 rounded-full bg-[#e0b248] inline-block" /> {awayName}
      </span>
    </div>
  </div>
);

const LeagueScatterPlot: React.FC<{
  rows: ClubAnalyticsRow[];
  xAccessor: (r: ClubAnalyticsRow) => number;
  yAccessor: (r: ClubAnalyticsRow) => number;
  xLabel: string;
  yLabel: string;
  invertY?: boolean;
  topRightTag: string;
  bottomLeftTag: string;
}> = ({ rows, xAccessor, yAccessor, xLabel, yLabel, invertY, topRightTag, bottomLeftTag }) => {
  const xs = rows.map(xAccessor);
  const ys = rows.map(yAccessor);
  const minX = Math.min(...xs) * 0.92;
  const maxX = Math.max(...xs) * 1.08 + 0.05;
  const minY = Math.min(...ys) * 0.92;
  const maxY = Math.max(...ys) * 1.08 + 0.05;
  const avgX = xs.reduce((a, b) => a + b, 0) / Math.max(1, xs.length);
  const avgY = ys.reduce((a, b) => a + b, 0) / Math.max(1, ys.length);

  const px = (v: number) => 46 + ((v - minX) / Math.max(0.01, maxX - minX)) * 345;
  const py = (v: number) => {
    const norm = (v - minY) / Math.max(0.01, maxY - minY);
    return invertY ? 20 + norm * 195 : 215 - norm * 195;
  };

  return (
    <svg viewBox="0 0 420 245" className="w-full h-60 bg-[#101319] border border-[#242a36] rounded-[4px]">
      {/* Plot box */}
      <rect x="46" y="20" width="345" height="195" fill="none" stroke="#2a303d" strokeWidth="1" />
      {/* League average crosshairs */}
      <line x1={px(avgX)} y1="20" x2={px(avgX)} y2="215" stroke="#394152" strokeDasharray="4 4" />
      <line x1="46" y1={py(avgY)} x2="391" y2={py(avgY)} stroke="#394152" strokeDasharray="4 4" />

      <text x="386" y="33" textAnchor="end" fill="#4f6c61" fontSize="8.5" fontWeight="700">
        {topRightTag}
      </text>
      <text x="52" y="208" textAnchor="start" fill="#6b5050" fontSize="8.5" fontWeight="700">
        {bottomLeftTag}
      </text>

      {(() => {
        const placed: { x: number; y: number }[] = [];
        return rows.map((r) => {
          const cx = px(xAccessor(r));
          const cy = py(yAccessor(r));
          const baseY = cy - (r.is_user ? 9 : 7);
          let labelY = baseY;
          let labelX = cx;
          for (const prev of placed) {
            if (Math.abs(prev.x - labelX) < 22 && Math.abs(prev.y - labelY) < 10) {
              labelY = cy + (r.is_user ? 14 : 12);
              if (Math.abs(prev.x - labelX) < 16 && Math.abs(prev.y - labelY) < 10) {
                labelX = cx + (cx > 220 ? -14 : 14);
              }
            }
          }
          placed.push({ x: labelX, y: labelY });
          return (
            <g key={r.club_id}>
              <circle
                cx={cx}
                cy={cy}
                r={r.is_user ? 6.5 : 4.6}
                fill={r.is_user ? '#24ad73' : '#94a3b8'}
                stroke={r.is_user ? '#ffffff' : '#111319'}
                strokeWidth={r.is_user ? 1.8 : 1}
              >
                <title>
                  {r.club_name}: X={xAccessor(r).toFixed(2)}, Y={yAccessor(r).toFixed(2)}
                </title>
              </circle>
              <text
                x={labelX}
                y={labelY}
                textAnchor="middle"
                fill={r.is_user ? '#5ce09e' : '#c5ccd8'}
                fontSize={r.is_user ? '9.5' : '8'}
                fontWeight={r.is_user ? '700' : '500'}
              >
                {r.short_name}
              </text>
            </g>
          );
        });
      })()}

      {/* Axis labels */}
      <text x="218" y="236" textAnchor="middle" fill="#848d9e" fontSize="9.5">
        {xLabel}
      </text>
      <text
        x="15"
        y="118"
        textAnchor="middle"
        fill="#848d9e"
        fontSize="9.5"
        transform="rotate(-90 15 118)"
      >
        {yLabel}
      </text>
    </svg>
  );
};
