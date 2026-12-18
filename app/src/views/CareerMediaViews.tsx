import React, { useEffect, useState } from 'react';
import {
  Award,
  Briefcase,
  Building2,
  CheckCircle2,
  ClipboardCheck,
  GraduationCap,
  Mic,
  ShieldAlert,
  Trophy,
  UserCheck,
} from 'lucide-react';
import { formatMoney, rpc } from '../api';
import type {
  AwardsHubData,
  CareerOverviewData,
  DashboardData,
  JobCentreData,
  MediaDeskData,
  PressConferenceOutcome,
  SeasonAwards,
} from '../types';

function scoreTone(score: number): string {
  if (score >= 75) return 'text-[#5ce09e]';
  if (score >= 55) return 'text-[#e0b248]';
  return 'text-[#ee6e6e]';
}

function barTone(score: number): string {
  if (score >= 75) return '#24ad73';
  if (score >= 55) return '#d8a63e';
  return '#d44c4c';
}

/* ═══════════════════════════════════════════════════════════════════════════
   1. CAREER, BOARDROOM, JOB CENTRE & SEASON AWARDS HUB
   ═══════════════════════════════════════════════════════════════════════════ */

export const CareerHubView: React.FC<{
  onSelectPlayer: (pid: string) => void;
  onSwitchedClub: (nextDash: DashboardData) => void;
  onRefreshDashboard: () => void;
  onToast: (msg: string) => void;
}> = ({ onSelectPlayer, onSwitchedClub, onRefreshDashboard, onToast }) => {
  const [subTab, setSubTab] = useState<'board' | 'jobs' | 'awards'>('board');
  const [career, setCareer] = useState<CareerOverviewData | null>(null);
  const [jobs, setJobs] = useState<JobCentreData | null>(null);
  const [awards, setAwards] = useState<AwardsHubData | null>(null);
  const [editingName, setEditingName] = useState(false);
  const [nameInput, setNameInput] = useState('');
  const [busy, setBusy] = useState(false);
  const [jobTierFilter, setJobTierFilter] = useState<number>(0);
  const [loadError, setLoadError] = useState<string>('');

  const loadCareer = async () => {
    const res = await rpc<CareerOverviewData>('get_career_overview');
    setCareer(res);
    setNameInput(res.manager.name);
  };

  const loadJobs = async () => {
    const res = await rpc<JobCentreData>('get_job_centre');
    setJobs(res);
  };

  const loadAwards = async (compId?: string) => {
    const res = await rpc<AwardsHubData>('get_awards', compId ? { competition_id: compId } : {});
    setAwards(res);
  };

  const loadAll = async () => {
    setLoadError('');
    try {
      await Promise.all([loadCareer(), loadJobs(), loadAwards()]);
    } catch (e: any) {
      setLoadError(e?.message || 'Unable to load career dossier');
    }
  };

  useEffect(() => {
    loadAll();
  }, []);

  const handleSaveName = async () => {
    try {
      await rpc('update_manager_name', { name: nameInput });
      setEditingName(false);
      await Promise.all([loadCareer(), loadJobs(), loadAwards()]);
      onToast('Manager profile name updated.');
    } catch (e: any) {
      onToast(e?.message || 'Unable to update name');
    }
  };

  const handleBoardRequest = async (kind: string) => {
    setBusy(true);
    try {
      const res = await rpc<{ message: string }>('make_board_request', { kind });
      onToast(res.message);
      await loadCareer();
      onRefreshDashboard();
    } catch (e: any) {
      onToast(e?.message || 'Board rejected request');
    } finally {
      setBusy(false);
    }
  };

  const handleApplyJob = async (clubId: string) => {
    setBusy(true);
    try {
      const res = await rpc<{ message: string; dashboard: DashboardData }>('apply_for_job', {
        club_id: clubId,
      });
      onToast(res.message);
      onSwitchedClub(res.dashboard);
    } catch (e: any) {
      onToast(e?.message || 'Application declined');
      setBusy(false);
    }
  };

  if (loadError) {
    return (
      <div className="h-full flex items-center justify-center gap-3 text-[#f09294] text-sm">
        <span>{loadError}</span>
        <button type="button" onClick={loadAll} className="ofm-btn py-1 px-3 text-xs">
          Retry
        </button>
      </div>
    );
  }
  if (!career) {
    return (
      <div className="h-full flex items-center justify-center text-[#9aa3b2] text-sm">
        Loading career &amp; boardroom dossier...
      </div>
    );
  }

  const bc = career.board_confidence;
  const mgr = career.manager;
  const fac = career.club_facilities;

  return (
    <div className="h-full flex flex-col gap-3 min-h-0 overflow-hidden">
      {/* Sub-navigation bar */}
      <div className="flex items-center justify-between gap-4 shrink-0">
        <div className="flex items-center gap-1.5">
          {[
            { id: 'board', label: 'Manager & Boardroom', Icon: Briefcase },
            {
              id: 'jobs',
              label: `Job Centre${jobs && jobs.vacancies.length > 0 ? ` (${jobs.vacancies.length} Open)` : ''}`,
              Icon: UserCheck,
            },
            { id: 'awards', label: 'Season Awards & Best XI', Icon: Trophy },
          ].map(({ id, label, Icon }) => (
            <button
              key={id}
              type="button"
              onClick={() => setSubTab(id as 'board' | 'jobs' | 'awards')}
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

        <div className="text-xs font-mono-num text-[#9aa3b2]">
          {career.badge_label} • Rep <span className="text-white font-semibold">{mgr.reputation}</span> •{' '}
          <span className="text-[#c8d0dc]">{career.tactical_identity}</span>
        </div>
      </div>

      {/* ─── SUB-TAB 1: MANAGER PROFILE & BOARDROOM ─── */}
      {subTab === 'board' && (
        <div className="flex-1 min-h-0 grid grid-cols-12 gap-3.5 overflow-y-auto pr-1">
          {/* Left 7 cols: Manager Dossier + Board Confidence + Requests */}
          <div className="col-span-12 lg:col-span-7 flex flex-col gap-3.5">
            {/* Manager Identity & Record */}
            <section className="ofm-panel p-4 flex flex-col gap-3">
              <div className="flex items-start justify-between gap-3">
                <div>
                  <div className="text-[11px] uppercase tracking-[0.07em] text-[#848d9e] font-semibold">
                    Head Coach Dossier
                  </div>
                  {editingName ? (
                    <div className="flex items-center gap-2 mt-1">
                      <input
                        value={nameInput}
                        onChange={(e) => setNameInput(e.target.value)}
                        className="ofm-input text-sm py-1 px-2 w-56"
                      />
                      <button type="button" onClick={handleSaveName} className="ofm-btn-primary py-1 px-2.5 text-xs">
                        Save
                      </button>
                      <button
                        type="button"
                        onClick={() => {
                          setEditingName(false);
                          setNameInput(mgr.name);
                        }}
                        className="ofm-btn py-1 px-2 text-xs"
                      >
                        Cancel
                      </button>
                    </div>
                  ) : (
                    <div className="flex items-center gap-2.5 mt-0.5">
                      <h2 className="font-display text-2xl font-bold uppercase tracking-[0.03em] text-white">
                        {mgr.name}
                      </h2>
                      <button
                        type="button"
                        onClick={() => setEditingName(true)}
                        className="text-[11px] text-[#8fa0b8] hover:text-white underline cursor-pointer"
                      >
                        Rename
                      </button>
                    </div>
                  )}
                  <div className="text-xs text-[#9aa3b2] mt-0.5">
                    {career.badge_label} • {career.tactical_identity}
                  </div>
                </div>
                <div className="text-right font-mono-num">
                  <div className="text-[11px] uppercase text-[#848d9e]">Career Win Rate</div>
                  <div className="text-2xl font-bold text-[#5ce09e]">{career.win_rate_pct.toFixed(1)}%</div>
                  <div className="text-xs text-[#9aa3b2]">
                    {mgr.wins}W – {mgr.draws}D – {mgr.losses}L ({mgr.matches_managed} MP)
                  </div>
                </div>
              </div>

              <div className="grid grid-cols-4 gap-2.5 pt-2 border-t border-[#262b36] font-mono-num text-xs">
                <div className="bg-[#111319] border border-[#232833] rounded-[4px] p-2.5">
                  <div className="text-[11px] font-sans uppercase text-[#848d9e]">Reputation</div>
                  <div className="text-base font-bold text-white mt-0.5">{mgr.reputation} / 10000</div>
                </div>
                <div className="bg-[#111319] border border-[#232833] rounded-[4px] p-2.5">
                  <div className="text-[11px] font-sans uppercase text-[#848d9e]">Goals F / A</div>
                  <div className="text-base font-bold text-white mt-0.5">
                    {mgr.goals_for} / {mgr.goals_against}
                  </div>
                </div>
                <div className="bg-[#111319] border border-[#232833] rounded-[4px] p-2.5">
                  <div className="text-[11px] font-sans uppercase text-[#848d9e]">Trophies</div>
                  <div className="text-base font-bold text-[#e0b248] mt-0.5">{mgr.trophies.length}</div>
                </div>
                <div className="bg-[#111319] border border-[#232833] rounded-[4px] p-2.5">
                  <div className="text-[11px] font-sans uppercase text-[#848d9e]">Media Standing</div>
                  <div className="text-base font-bold text-[#c8d0dc] mt-0.5">
                    {Math.round((mgr.media_standing ?? 0.58) * 100)}%
                  </div>
                </div>
              </div>
            </section>

            {/* Board Confidence Breakdown */}
            <section className="ofm-panel p-4 flex flex-col gap-3">
              <div className="flex items-center justify-between">
                <div>
                  <h3 className="font-display text-lg font-bold uppercase tracking-[0.04em] text-white">
                    Board Confidence & Security
                  </h3>
                  <p className="text-xs text-[#9aa3b2] mt-0.5">{bc.board_summary}</p>
                </div>
                <div className="flex items-center gap-3 shrink-0 font-mono-num">
                  <div className="text-right">
                    <div className="text-[11px] uppercase text-[#848d9e]">Job Security</div>
                    <div className={`text-sm font-bold ${scoreTone(bc.overall_score)}`}>{bc.job_security}</div>
                  </div>
                  <div className="w-12 h-12 rounded-[4px] bg-[#111319] border border-[#343b4a] flex flex-col items-center justify-center">
                    <span className={`font-display text-xl font-bold leading-none ${scoreTone(bc.overall_score)}`}>
                      {bc.grade}
                    </span>
                    <span className="text-[10px] text-[#848d9e] mt-0.5">{bc.overall_score}%</span>
                  </div>
                </div>
              </div>

              <div className="grid grid-cols-3 gap-3 pt-1">
                {[
                  { label: 'Competitions', score: bc.competition_score, note: `#${bc.league_position} vs top ${bc.expected_max_position}` },
                  { label: 'Finances & FFP', score: bc.finance_score, note: formatMoney(fac.balance) },
                  { label: 'Dressing Room', score: bc.dynamics_score, note: 'Squad backing' },
                ].map((m) => (
                  <div key={m.label} className="bg-[#111319] border border-[#232833] rounded-[4px] p-2.5">
                    <div className="flex justify-between text-xs">
                      <span className="text-[#c5ccd8] font-medium">{m.label}</span>
                      <span className={`font-mono-num font-bold ${scoreTone(m.score)}`}>{m.score}%</span>
                    </div>
                    <div className="h-1.5 bg-[#1e232e] rounded-full mt-2 overflow-hidden">
                      <div
                        className="h-full transition-all"
                        style={{ width: `${m.score}%`, backgroundColor: barTone(m.score) }}
                      />
                    </div>
                    <div className="text-[11px] text-[#848d9e] mt-1.5 font-mono-num">{m.note}</div>
                  </div>
                ))}
              </div>
            </section>

            {/* Boardroom Requests */}
            <section className="ofm-panel p-4 flex flex-col gap-3">
              <div className="flex items-center justify-between">
                <div>
                  <h3 className="font-display text-lg font-bold uppercase tracking-[0.04em] text-white">
                    Boardroom Requests
                  </h3>
                  <div className="text-xs text-[#9aa3b2]">
                    Training {fac.training_facilities}/20 • Youth Academy {fac.youth_facilities}/20 • Head Coach Rating{' '}
                    {fac.head_coach_rating}/20
                  </div>
                </div>
                <span className="text-xs font-mono-num text-[#9aa3b2]">
                  {bc.can_make_request
                    ? 'Request Available'
                    : `Cooldown: ${bc.request_cooldown_remaining} MD`}
                </span>
              </div>

              <div className="grid grid-cols-2 gap-2.5">
                {[
                  {
                    kind: 'UpgradeTrainingFacilities',
                    title: 'Upgrade Training Ground',
                    desc: `Cost $3.50M • Raises Training Facilities (${fac.training_facilities}/20 -> ${Math.min(20, fac.training_facilities + 1)}/20)`,
                    Icon: Building2,
                    disabled: !bc.can_make_request || busy || fac.training_facilities >= 20,
                  },
                  {
                    kind: 'UpgradeYouthFacilities',
                    title: 'Expand Youth Academy',
                    desc: `Cost $3.00M • Raises Youth Facilities (${fac.youth_facilities}/20 -> ${Math.min(20, fac.youth_facilities + 1)}/20)`,
                    Icon: Award,
                    disabled: !bc.can_make_request || busy || fac.youth_facilities >= 20,
                  },
                  {
                    kind: 'IncreaseTransferBudget',
                    title: 'Increase Transfer Budget',
                    desc: `Release surplus cash into transfer funds (Current: ${formatMoney(fac.transfer_budget)})`,
                    Icon: Briefcase,
                    disabled: !bc.can_make_request || busy,
                  },
                  {
                    kind: 'FundCoachingBadge',
                    title: career.next_badge_label ? `Study ${career.next_badge_label}` : 'Continental Pro Complete',
                    desc: career.next_badge_cost
                      ? `Cost ${formatMoney(career.next_badge_cost)} • Boosts reputation & Head Coach rating`
                      : 'Highest coaching qualification achieved.',
                    Icon: GraduationCap,
                    disabled: !bc.can_make_request || busy || !career.next_badge_label,
                  },
                ].map(({ kind, title, desc, Icon, disabled }) => (
                  <button
                    key={kind}
                    type="button"
                    disabled={disabled}
                    onClick={() => handleBoardRequest(kind)}
                    className="text-left p-3 rounded-[4px] bg-[#13161d] border border-[#2a303d] hover:border-[#4b5568] disabled:opacity-40 cursor-pointer transition-colors"
                  >
                    <div className="flex items-center gap-2 text-sm font-semibold text-white">
                      <Icon className="w-4 h-4 text-[#5ce09e] shrink-0" />
                      {title}
                    </div>
                    <p className="text-xs text-[#9aa3b2] mt-1 leading-snug">{desc}</p>
                  </button>
                ))}
              </div>
            </section>
          </div>

          {/* Right 5 cols: Club History + Trophy Cabinet */}
          <div className="col-span-12 lg:col-span-5 flex flex-col gap-3.5">
            <section className="ofm-panel p-4 flex flex-col gap-2.5">
              <h3 className="font-display text-lg font-bold uppercase tracking-[0.04em] text-white">
                Managerial History
              </h3>
              <div className="overflow-x-auto" tabIndex={0} role="region" aria-label="Managerial history">
                <table className="ofm-table text-[13px]">
                  <thead>
                    <tr>
                      <th>Club</th>
                      <th>Years</th>
                      <th className="text-right">W-D-L</th>
                      <th className="text-right">Best</th>
                    </tr>
                  </thead>
                  <tbody>
                    {mgr.club_history.map((s, idx) => (
                      <tr key={`${s.club_id}-${idx}`}>
                        <td className="font-semibold text-white">{s.club_name}</td>
                        <td className="font-mono-num text-[#9aa3b2]">
                          {s.start_season}–{s.end_season ?? 'Present'}
                        </td>
                        <td className="text-right font-mono-num">
                          {s.wins}-{s.draws}-{s.losses}
                        </td>
                        <td className="text-right font-mono-num text-[#e0b248]">
                          {s.best_finish ? `#${s.best_finish}` : '—'}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </section>

            <section className="ofm-panel p-4 flex flex-col gap-2.5 flex-1">
              <h3 className="font-display text-lg font-bold uppercase tracking-[0.04em] text-white">
                Trophy Cabinet
              </h3>
              {mgr.trophies.length === 0 ? (
                <div className="text-xs text-[#848d9e] py-4 border border-dashed border-[#292e3a] rounded-[4px] text-center">
                  No major trophies won yet. Win a league title or the domestic cup to etch your name into history.
                </div>
              ) : (
                <div className="flex flex-col gap-2">
                  {mgr.trophies.map((t, i) => (
                    <div
                      key={i}
                      className="flex items-center justify-between px-3 py-2 bg-[#14171f] border-l-2 border-l-[#e0b248] border border-[#2a303d] rounded-[4px]"
                    >
                      <div>
                        <div className="text-sm font-semibold text-white">{t.competition_name}</div>
                        <div className="text-xs text-[#9aa3b2]">{t.club_name}</div>
                      </div>
                      <span className="font-mono-num text-xs font-bold text-[#e0b248]">{t.season}</span>
                    </div>
                  ))}
                </div>
              )}
            </section>
          </div>
        </div>
      )}

      {/* ─── SUB-TAB 2: JOB CENTRE & MANAGERIAL MARKET ─── */}
      {subTab === 'jobs' && jobs && (
        <div className="flex-1 min-h-0 grid grid-cols-12 gap-3.5 overflow-hidden">
          <div className="col-span-12 lg:col-span-8 flex flex-col gap-3 min-h-0">
            {/* Open Vacancies */}
            <section className="ofm-panel p-3.5 shrink-0">
              <div className="flex items-center justify-between mb-2">
                <h3 className="font-display text-base font-bold uppercase tracking-[0.04em] text-white">
                  Open Managerial Vacancies ({jobs.vacancies.length})
                </h3>
                <span className="text-xs text-[#9aa3b2]">
                  Clubs sack underperforming managers during the season — apply directly to take over
                </span>
              </div>
              {jobs.vacancies.length === 0 ? (
                <div className="text-xs text-[#848d9e] py-3 px-3 bg-[#111319] border border-[#232833] rounded-[4px]">
                  No clubs have dismissed their manager right now. You can also approach any club marked{' '}
                  <span className="text-[#ee6e6e] font-semibold">Insecure</span> or{' '}
                  <span className="text-[#e0b248] font-semibold">Under Pressure</span> below.
                </div>
              ) : (
                <div className="grid grid-cols-1 md:grid-cols-2 gap-2.5">
                  {jobs.vacancies.map((v) => (
                    <div
                      key={v.club_id}
                      className="p-3 bg-[#13161d] border-l-2 border-l-[#e0b248] border border-[#2c3342] rounded-[4px] flex items-center justify-between gap-3"
                    >
                      <div className="min-w-0">
                        <div className="text-sm font-bold text-white truncate">{v.club_name}</div>
                        <div className="text-xs text-[#9aa3b2]">
                          {v.league_name} (#{v.league_position}) • Rep {v.club_reputation} • Budget{' '}
                          {formatMoney(v.transfer_budget)}
                        </div>
                        <div className="text-[11px] text-[#848d9e] mt-0.5 truncate">{v.reason}</div>
                      </div>
                      <button
                        type="button"
                        disabled={busy}
                        onClick={() => handleApplyJob(v.club_id)}
                        className="ofm-btn-primary py-1.5 px-3 text-xs shrink-0"
                      >
                        Apply
                      </button>
                    </div>
                  ))}
                </div>
              )}
            </section>

            {/* All League Managers Table */}
            <section className="ofm-panel flex-1 min-h-0 flex flex-col overflow-hidden">
              <div className="px-4 py-2.5 border-b border-[#262b36] flex items-center justify-between shrink-0">
                <h3 className="font-display text-base font-bold uppercase tracking-[0.04em] text-white">
                  League-Wide Job Security
                </h3>
                <div className="flex items-center gap-1.5 text-xs">
                  {[
                    { tier: 0, label: 'All Tiers' },
                    { tier: 1, label: 'Tier 1' },
                    { tier: 2, label: 'Tier 2' },
                  ].map((f) => (
                    <button
                      key={f.tier}
                      type="button"
                      onClick={() => setJobTierFilter(f.tier)}
                      className={`px-2.5 py-1 rounded-[3px] border cursor-pointer ${
                        jobTierFilter === f.tier
                          ? 'bg-[#232936] border-[#4b5568] text-white'
                          : 'bg-[#14171f] border-[#262b36] text-[#8f98a8]'
                      }`}
                    >
                      {f.label}
                    </button>
                  ))}
                </div>
              </div>
              <div className="flex-1 overflow-auto" tabIndex={0} role="region" aria-label="League-wide job security">
                <table className="ofm-table text-[13px] min-w-[600px]">
                  <thead className="sticky top-0 bg-[#151820] z-10">
                    <tr>
                      <th>Pos</th>
                      <th>Club</th>
                      <th>Manager</th>
                      <th>Shape</th>
                      <th>Security</th>
                      <th className="text-right">Action</th>
                    </tr>
                  </thead>
                  <tbody>
                    {jobs.league_managers
                      .filter((r) => jobTierFilter === 0 || r.tier === jobTierFilter)
                      .map((r) => {
                        const canApply = !r.is_user && (r.is_vacant || r.security_score <= 45);
                        return (
                          <tr key={r.club_id} className={r.is_user ? 'bg-[#1b222c]' : ''}>
                            <td className="font-mono-num text-[#9aa3b2]">
                              T{r.tier} #{r.league_position}
                            </td>
                            <td className="font-semibold text-white">
                              {r.club_name}
                              <span className="ml-1.5 text-[11px] font-mono-num text-[#848d9e]">
                                ({r.club_reputation})
                              </span>
                            </td>
                            <td className={r.is_vacant ? 'text-[#e0b248] font-semibold' : 'text-[#d5dce6]'}>
                              {r.manager_name}
                            </td>
                            <td className="font-mono-num text-xs text-[#9aa3b2]">{r.preferred_formation}</td>
                            <td>
                              <span
                                className={`font-mono-num text-xs font-semibold ${
                                  r.is_vacant ? 'text-[#e0b248]' : scoreTone(r.security_score)
                                }`}
                              >
                                {r.security_label} {!r.is_vacant && `(${r.security_score}%)`}
                              </span>
                            </td>
                            <td className="text-right">
                              {r.is_user ? (
                                <span className="text-[11px] uppercase text-[#5ce09e] font-semibold">Current</span>
                              ) : canApply ? (
                                <button
                                  type="button"
                                  disabled={busy}
                                  onClick={() => handleApplyJob(r.club_id)}
                                  className="ofm-btn py-1 px-2.5 text-xs"
                                >
                                  Apply
                                </button>
                              ) : (
                                <span className="text-[11px] text-[#666f80]">Safe</span>
                              )}
                            </td>
                          </tr>
                        );
                      })}
                  </tbody>
                </table>
              </div>
            </section>
          </div>

          {/* Right 4 cols: Managerial Movements Feed */}
          <section className="col-span-12 lg:col-span-4 ofm-panel p-4 flex flex-col min-h-0 overflow-hidden">
            <h3 className="font-display text-base font-bold uppercase tracking-[0.04em] text-white mb-2.5 shrink-0">
              Managerial Movements Log
            </h3>
            <div className="flex-1 overflow-y-auto flex flex-col gap-2 pr-1">
              {jobs.movements.length === 0 ? (
                <div className="text-xs text-[#848d9e] py-4 text-center border border-dashed border-[#292e3a] rounded-[4px]">
                  No AI sackings or managerial changes yet this career. Underperforming clubs begin dismissing
                  managers after Matchday 10.
                </div>
              ) : (
                jobs.movements.map((m, idx) => (
                  <div
                    key={idx}
                    className={`p-2.5 rounded-[4px] bg-[#12151c] border border-[#252a36] border-l-2 ${
                      m.action === 'Sacked' ? 'border-l-[#d44c4c]' : 'border-l-[#24ad73]'
                    }`}
                  >
                    <div className="flex justify-between text-xs">
                      <span className="font-semibold text-white">{m.club_name}</span>
                      <span className="font-mono-num text-[11px] text-[#848d9e]">{m.date}</span>
                    </div>
                    <div className="text-xs text-[#c5ccd8] mt-0.5">
                      <span
                        className={`font-semibold ${
                          m.action === 'Sacked' ? 'text-[#ee6e6e]' : 'text-[#5ce09e]'
                        }`}
                      >
                        {m.action}:
                      </span>{' '}
                      {m.manager_name}
                    </div>
                    <div className="text-[11px] text-[#8d96a6] mt-0.5">{m.detail}</div>
                  </div>
                ))
              )}
            </div>
          </section>
        </div>
      )}

      {/* ─── SUB-TAB 3: SEASON AWARDS & BEST XI ─── */}
      {subTab === 'awards' && awards && (
        <AwardsPanel
          awards={awards}
          onSelectCompetition={(cid) => loadAwards(cid)}
          onSelectPlayer={onSelectPlayer}
        />
      )}
    </div>
  );
};

const AwardsPanel: React.FC<{
  awards: AwardsHubData;
  onSelectCompetition: (cid: string) => void;
  onSelectPlayer: (pid: string) => void;
}> = ({ awards, onSelectCompetition, onSelectPlayer }) => {
  const [selectedArchiveIdx, setSelectedArchiveIdx] = useState<number>(-1); // -1 = live current season
  const active: SeasonAwards =
    selectedArchiveIdx >= 0 && awards.archived_awards[selectedArchiveIdx]
      ? awards.archived_awards[selectedArchiveIdx]
      : awards.live_awards;

  const cards = [
    active.player_of_the_season,
    active.golden_boot,
    active.playmaker,
    active.young_player,
    active.golden_glove,
    active.manager_of_the_season,
  ].filter(Boolean);

  return (
    <div className="flex-1 min-h-0 flex flex-col gap-3 overflow-y-auto pr-1">
      <div className="flex items-center justify-between gap-3 shrink-0">
        <div className="flex items-center gap-1.5 flex-wrap">
          {awards.competitions.map((c) => (
            <button
              key={c.id}
              type="button"
              onClick={() => {
                setSelectedArchiveIdx(-1);
                onSelectCompetition(c.id);
              }}
              className={`px-3 py-1.5 text-xs font-semibold rounded-[4px] border cursor-pointer ${
                selectedArchiveIdx === -1 && awards.active_competition_id === c.id
                  ? 'bg-[#222834] border-[#4b5568] text-white'
                  : 'bg-[#14171f] border-[#262b36] text-[#9aa3b2] hover:text-white'
              }`}
            >
              Live {c.current_season} — {c.name}
            </button>
          ))}
          {awards.archived_awards.map((arch, idx) => (
            <button
              key={`${arch.season}-${arch.league_name}`}
              type="button"
              onClick={() => setSelectedArchiveIdx(idx)}
              className={`px-3 py-1.5 text-xs font-semibold rounded-[4px] border cursor-pointer ${
                selectedArchiveIdx === idx
                  ? 'bg-[#2a2416] border-[#8c7032] text-[#f0c766]'
                  : 'bg-[#14171f] border-[#262b36] text-[#9aa3b2] hover:text-white'
              }`}
            >
              {arch.season} Archive ({arch.league_name})
            </button>
          ))}
        </div>
        <span className="text-xs text-[#848d9e] font-mono-num">
          Updated after every matchday
        </span>
      </div>

      {/* Award Winner Cards */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-3">
        {cards.map((w) => {
          if (!w) return null;
          const clickable = w.position !== 'MGR';
          return (
            <div
              key={w.award_name}
              onClick={() => clickable && onSelectPlayer(w.recipient_id)}
              className={`ofm-panel p-3.5 border-l-2 border-l-[#e0b248] ${
                clickable ? 'cursor-pointer hover:border-[#4b5568]' : ''
              }`}
            >
              <div className="flex items-center justify-between">
                <span className="text-[11px] uppercase tracking-[0.07em] text-[#e0b248] font-semibold">
                  {w.award_name}
                </span>
                <span className="text-[11px] font-mono-num px-1.5 py-0.5 bg-[#101318] border border-[#2b3140] rounded-[3px] text-[#c5ccd8]">
                  {w.position}
                </span>
              </div>
              <div className="text-base font-bold text-white mt-1.5">{w.recipient_name}</div>
              <div className="text-xs text-[#9aa3b2]">{w.club_name}</div>
              <div className="text-xs font-mono-num text-[#5ce09e] mt-2 pt-2 border-t border-[#242934]">
                {w.metric_label}
              </div>
            </div>
          );
        })}
      </div>

      {/* Team of the Season (4-3-3 Best XI) */}
      <section className="ofm-panel p-4">
        <div className="flex items-center justify-between mb-3">
          <h3 className="font-display text-lg font-bold uppercase tracking-[0.04em] text-white">
            {selectedArchiveIdx === -1 ? 'Live' : active.season} Team of the Season (4-3-3) — {active.league_name}
          </h3>
          <span className="text-xs text-[#848d9e]">Click any player to open their profile</span>
        </div>
        {active.team_of_the_season.length === 0 ? (
          <div className="text-xs text-[#848d9e] py-4 text-center">
            Play at least one matchday to populate the live Team of the Season.
          </div>
        ) : (
          <div className="overflow-x-auto" tabIndex={0} role="region" aria-label="Team of the Season">
            <table className="ofm-table text-[13px] min-w-[640px]">
              <thead>
                <tr>
                  <th>Unit</th>
                  <th>Player</th>
                  <th>Pos</th>
                  <th>Club</th>
                  <th className="text-right">Apps</th>
                  <th className="text-right">Goals</th>
                  <th className="text-right">Assists</th>
                  <th className="text-right">Avg Rating</th>
                </tr>
              </thead>
              <tbody>
                {active.team_of_the_season.map((p) => (
                  <tr
                    key={p.player_id}
                    onClick={() => onSelectPlayer(p.player_id)}
                    className="cursor-pointer hover:bg-[#1c212c]"
                  >
                    <td className="font-mono-num text-xs text-[#848d9e]">{p.slot}</td>
                    <td className="font-semibold text-white">{p.player_name}</td>
                    <td className="font-mono-num text-xs text-[#c5ccd8]">{p.position}</td>
                    <td className="text-[#b4bcc9]">{p.club_name}</td>
                    <td className="text-right font-mono-num">{p.appearances}</td>
                    <td className="text-right font-mono-num">{p.goals}</td>
                    <td className="text-right font-mono-num">{p.assists}</td>
                    <td className="text-right font-mono-num font-bold text-[#5ce09e]">
                      {p.average_rating.toFixed(2)}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </section>
    </div>
  );
};

/* ═══════════════════════════════════════════════════════════════════════════
   2. MEDIA ROOM & ASSISTANT MANAGER TACTICAL BRIEFING
   ═══════════════════════════════════════════════════════════════════════════ */

export const MediaDeskView: React.FC<{
  onRefreshDashboard: () => void;
  onToast: (msg: string) => void;
}> = ({ onRefreshDashboard, onToast }) => {
  const [data, setData] = useState<MediaDeskData | null>(null);
  const [answers, setAnswers] = useState<Record<string, 'Assertive' | 'Measured' | 'Cautious'>>({});
  const [outcome, setOutcome] = useState<PressConferenceOutcome | null>(null);
  const [submitting, setSubmitting] = useState(false);
  const [loadError, setLoadError] = useState<string>('');

  const load = async () => {
    setLoadError('');
    try {
      const res = await rpc<MediaDeskData>('get_media_desk');
      setData(res);
    } catch (e: any) {
      setLoadError(e?.message || 'Unable to load press room');
    }
  };

  useEffect(() => {
    load();
  }, []);

  const handleSubmitPress = async () => {
    if (!data) return;
    const tones = data.press_conference.questions.map((q) => answers[q.id]).filter(Boolean);
    if (tones.length < data.press_conference.questions.length) {
      onToast('Answer all 3 journalist questions before concluding the briefing.');
      return;
    }
    setSubmitting(true);
    try {
      const res = await rpc<{
        outcome: PressConferenceOutcome;
        press_conference: MediaDeskData['press_conference'];
        media_standing_pct: number;
      }>('answer_press_conference', { tones });
      setOutcome(res.outcome);
      setData((prev) =>
        prev
          ? {
              ...prev,
              press_conference: res.press_conference,
              media_standing_pct: res.media_standing_pct,
            }
          : prev
      );
      onRefreshDashboard();
      onToast('Press conference published to club news feed.');
    } catch (e: any) {
      onToast(e?.message || 'Unable to submit press conference');
    } finally {
      setSubmitting(false);
    }
  };

  if (loadError) {
    return (
      <div className="h-full flex items-center justify-center gap-3 text-[#f09294] text-sm">
        <span>{loadError}</span>
        <button type="button" onClick={load} className="ofm-btn py-1 px-3 text-xs">
          Retry
        </button>
      </div>
    );
  }
  if (!data) {
    return (
      <div className="h-full flex items-center justify-center text-[#9aa3b2] text-sm">
        Preparing tactical dossier &amp; press room...
      </div>
    );
  }

  const { briefing, press_conference: pc } = data;

  return (
    <div className="h-full grid grid-cols-12 gap-4 min-h-0 overflow-hidden">
      {/* Left 5 cols: Assistant Manager Pre-Match Tactical Briefing */}
      <section className="col-span-12 lg:col-span-5 ofm-panel p-4 flex flex-col gap-3.5 overflow-y-auto">
        <div className="flex items-start justify-between gap-2 pb-2.5 border-b border-[#262b36]">
          <div>
            <div className="text-[11px] uppercase tracking-[0.07em] text-[#5ce09e] font-semibold flex items-center gap-1.5">
              <ClipboardCheck className="w-3.5 h-3.5" />
              Assistant Manager Briefing
            </div>
            <h2 className="font-display text-xl font-bold uppercase tracking-[0.03em] text-white mt-0.5">
              {briefing.opponent_name}
            </h2>
            <div className="text-xs text-[#9aa3b2] font-mono-num mt-0.5">{briefing.fixture_label}</div>
          </div>
          <span className="font-mono-num text-xs px-2 py-1 bg-[#111319] border border-[#2c3342] rounded-[4px] text-[#e0b248] shrink-0">
            {briefing.opponent_formation}
          </span>
        </div>

        <div className="bg-[#12151c] border border-[#242934] rounded-[4px] p-3">
          <div className="text-[11px] uppercase tracking-[0.06em] text-[#848d9e] font-semibold">
            Opposition Tactical Profile
          </div>
          <p className="text-sm text-[#e1e6ef] mt-1 leading-relaxed">{briefing.opponent_style_summary}</p>
        </div>

        <div className="bg-[#12151c] border-l-2 border-l-[#e0b248] border border-[#242934] rounded-[4px] p-3">
          <div className="text-[11px] uppercase tracking-[0.06em] text-[#e0b248] font-semibold">
            Primary Danger Man
          </div>
          <div className="text-sm font-semibold text-white mt-1">{briefing.danger_man}</div>
        </div>

        <div>
          <div className="text-[11px] uppercase tracking-[0.06em] text-[#848d9e] font-semibold mb-2">
            Tactical Recommendations
          </div>
          <ul className="flex flex-col gap-2">
            {briefing.tactical_advice.map((tip, i) => (
              <li
                key={i}
                className="text-xs text-[#d3dae6] bg-[#13161d] border border-[#252a36] rounded-[4px] p-2.5 leading-relaxed"
              >
                {tip}
              </li>
            ))}
          </ul>
        </div>

        <div>
          <div className="text-[11px] uppercase tracking-[0.06em] text-[#848d9e] font-semibold mb-2 flex items-center gap-1.5">
            <ShieldAlert className="w-3.5 h-3.5 text-[#ee6e6e]" />
            Squad Availability & Fatigue Check
          </div>
          {briefing.fitness_warnings.length === 0 ? (
            <div className="text-xs text-[#5ce09e] bg-[#101c18] border border-[#1f4234] rounded-[4px] p-2.5 flex items-center gap-2">
              <CheckCircle2 className="w-4 h-4 shrink-0" />
              All 11 selected starters are fit and above 78% match condition.
            </div>
          ) : (
            <ul className="flex flex-col gap-1.5">
              {briefing.fitness_warnings.map((w, i) => (
                <li
                  key={i}
                  className="text-xs text-[#f0b4b4] bg-[#211518] border border-[#4a262c] rounded-[4px] p-2.5"
                >
                  {w}
                </li>
              ))}
            </ul>
          )}
        </div>
      </section>

      {/* Right 7 cols: Grounded Pre-Match Press Conference */}
      <section className="col-span-12 lg:col-span-7 ofm-panel p-4 flex flex-col gap-3 min-h-0 overflow-y-auto">
        <div className="flex items-center justify-between pb-2.5 border-b border-[#262b36] shrink-0">
          <div>
            <div className="text-[11px] uppercase tracking-[0.07em] text-[#848d9e] font-semibold flex items-center gap-1.5">
              <Mic className="w-3.5 h-3.5 text-[#e0b248]" />
              Press Conference Room
            </div>
            <h2 className="font-display text-xl font-bold uppercase tracking-[0.03em] text-white mt-0.5">
              {pc.context_banner}
            </h2>
          </div>
          <div className="text-right font-mono-num">
            <div className="text-[11px] uppercase text-[#848d9e]">Media Standing</div>
            <div className="text-base font-bold text-[#c8d0dc]">{data.media_standing_pct}%</div>
          </div>
        </div>

        {outcome && (
          <div className="p-3.5 rounded-[4px] bg-[#131d19] border-l-3 border-l-[#24ad73] border border-[#26473a]">
            <div className="text-[11px] uppercase tracking-[0.06em] text-[#5ce09e] font-semibold">
              Published Headline
            </div>
            <div className="text-base font-bold text-white mt-0.5">{outcome.headline}</div>
            <p className="text-xs text-[#c7d3cc] mt-1">{outcome.summary}</p>
            <div className="flex gap-4 mt-2 text-xs font-mono-num text-[#9aa3b2]">
              <span>Squad Morale: +{(outcome.morale_delta * 100).toFixed(1)}%</span>
              <span>Media Standing: +{(outcome.media_delta * 100).toFixed(1)}%</span>
              <span>Reputation: +{outcome.reputation_delta}</span>
            </div>
          </div>
        )}

        {pc.already_completed ? (
          <div className="p-5 bg-[#12151c] border border-[#252b38] rounded-[4px] text-center">
            <div className="text-sm font-semibold text-white">Matchday {pc.matchday} Press Conference Completed</div>
            <p className="text-xs text-[#9aa3b2] mt-1">
              Reporters will convene again ahead of your next matchday with updated questions grounded in your latest
              results and squad form.
            </p>
          </div>
        ) : (
          <>
            <div className="flex flex-col gap-3.5">
              {pc.questions.map((q, qIdx) => (
                <div key={q.id} className="bg-[#12151c] border border-[#262b36] rounded-[4px] p-3.5">
                  <div className="flex items-center justify-between text-xs mb-1.5">
                    <span className="font-semibold text-[#e0b248]">
                      Q{qIdx + 1} • {q.journalist} ({q.outlet})
                    </span>
                    <span className="text-[11px] uppercase tracking-[0.05em] text-[#848d9e]">{q.topic}</span>
                  </div>
                  <p className="text-sm text-white font-medium leading-snug mb-3">“{q.question}”</p>
                  <div className="grid grid-cols-1 gap-2">
                    {q.options.map((opt) => {
                      const selected = answers[q.id] === opt.tone;
                      return (
                        <button
                          key={opt.tone}
                          type="button"
                          onClick={() => setAnswers((prev) => ({ ...prev, [q.id]: opt.tone }))}
                          className={`text-left p-2.5 rounded-[4px] border cursor-pointer transition-colors ${
                            selected
                              ? 'bg-[#1c2620] border-[#29b87a] text-white'
                              : 'bg-[#151922] border-[#282e3b] text-[#cdd4df] hover:border-[#444e62]'
                          }`}
                        >
                          <div className="flex items-center justify-between text-xs mb-0.5">
                            <span className="font-bold uppercase tracking-[0.04em] text-[#5ce09e]">
                              {opt.tone_label}
                            </span>
                            <span className="text-[11px] text-[#848d9e]">{opt.projected_effect}</span>
                          </div>
                          <div className="text-xs leading-snug">“{opt.quote}”</div>
                        </button>
                      );
                    })}
                  </div>
                </div>
              ))}
            </div>

            <div className="flex justify-end pt-1">
              <button
                type="button"
                disabled={submitting}
                onClick={handleSubmitPress}
                className="ofm-btn-primary py-2 px-5 text-xs uppercase tracking-[0.06em]"
              >
                {submitting ? 'Publishing...' : 'Conclude Press Conference'}
              </button>
            </div>
          </>
        )}
      </section>
    </div>
  );
};
