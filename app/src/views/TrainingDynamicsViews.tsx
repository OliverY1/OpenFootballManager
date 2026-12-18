import React, { useEffect, useState } from 'react';
import { rpc, posBadgeClass } from '../api';
import type {
  ClubDynamicsReport,
  PlayerMedicalReport,
  TrainingData,
  TrainingIntensity,
  TeamTrainingFocus,
  IndividualFocus,
} from '../types';

const TEAM_FOCUSES: { id: TeamTrainingFocus; label: string; hint: string }[] = [
  { id: 'Balanced', label: 'Balanced', hint: 'All-round technical, tactical & physical work' },
  { id: 'Attacking', label: 'Attacking', hint: 'Finishing, crossing & off-the-ball movement' },
  { id: 'Defending', label: 'Defending', hint: 'Tackling, positioning & aerial structure' },
  { id: 'Tactical', label: 'Tactical', hint: 'Decisions, passing & team cohesion' },
  { id: 'Physical', label: 'Physical', hint: 'Stamina, strength & speed (+25% injury load)' },
  { id: 'Recovery', label: 'Recovery', hint: 'Extra fitness recovery & -45% injury risk' },
];

const INTENSITIES: { id: TrainingIntensity; label: string; growth: string; risk: string }[] = [
  { id: 'Light', label: 'Light', growth: '0.72x', risk: '0.55x' },
  { id: 'Normal', label: 'Normal', growth: '1.00x', risk: '1.00x' },
  { id: 'High', label: 'High', growth: '1.24x', risk: '1.55x' },
  { id: 'DoubleIntensity', label: 'Double', growth: '1.44x', risk: '2.35x' },
];

const INDIVIDUAL_FOCUSES: { id: IndividualFocus; label: string }[] = [
  { id: 'Balanced', label: 'Balanced (Position)' },
  { id: 'Finishing', label: 'Finishing & Composure' },
  { id: 'Playmaking', label: 'Playmaking & Vision' },
  { id: 'Defending', label: 'Defending & Positioning' },
  { id: 'AerialAndStrength', label: 'Aerial & Strength' },
  { id: 'PaceAndStamina', label: 'Pace & Stamina' },
  { id: 'Goalkeeping', label: 'Goalkeeping' },
];

/* ========================= TRAINING & MEDICAL CENTER ========================= */
export const TrainingMedicalView: React.FC<{
  onSelectPlayer: (pid: string) => void;
  onToast: (msg: string) => void;
}> = ({ onSelectPlayer, onToast }) => {
  const [subTab, setSubTab] = useState<'training' | 'medical'>('training');
  const [training, setTraining] = useState<TrainingData | null>(null);
  const [medical, setMedical] = useState<{
    reports: PlayerMedicalReport[];
    fitness_coach: number;
  } | null>(null);
  const [loadError, setLoadError] = useState<string>('');

  const loadAll = async () => {
    setLoadError('');
    try {
      const [tr, med] = await Promise.all([
        rpc<TrainingData>('get_training'),
        rpc<{ reports: PlayerMedicalReport[]; fitness_coach: number }>('get_medical_center'),
      ]);
      setTraining(tr);
      setMedical(med);
    } catch (e: any) {
      setLoadError(e?.message || 'Unable to load training and medical data');
    }
  };

  useEffect(() => {
    loadAll();
  }, []);

  const scheduleChainRef = React.useRef<Promise<void>>(Promise.resolve());

  const updateSchedulePatch = (patch: Partial<TrainingData['schedule']>) => {
    setTraining((prev) => (prev ? { ...prev, schedule: { ...prev.schedule, ...patch } } : prev));
    scheduleChainRef.current = scheduleChainRef.current.then(async () => {
      try {
        const res = await rpc<{ schedule: TrainingData['schedule']; reports: PlayerMedicalReport[] }>(
          'set_training_schedule',
          patch
        );
        setTraining((prev) => (prev ? { ...prev, schedule: res.schedule } : prev));
        setMedical((prev) => (prev ? { ...prev, reports: res.reports } : prev));
        onToast(
          `Training updated: ${res.schedule.team_focus} (${
            res.schedule.intensity === 'DoubleIntensity' ? 'Double' : res.schedule.intensity
          })`
        );
      } catch (e: any) {
        onToast(e?.message || 'Failed to update schedule');
      }
    });
  };

  const updatePlayerFocus = async (playerId: string, focus: IndividualFocus) => {
    try {
      await rpc('set_player_training_focus', { player_id: playerId, focus });
      setTraining((prev) =>
        prev
          ? {
              ...prev,
              players: prev.players.map((p) => (p.id === playerId ? { ...p, focus } : p)),
            }
          : prev
      );
      onToast('Individual development focus updated');
    } catch (e: any) {
      onToast(e?.message || 'Unable to set focus');
    }
  };

  const toggleRest = async (playerId: string, rested: boolean) => {
    try {
      const res = await rpc<{ reports: PlayerMedicalReport[] }>('set_player_rested', {
        player_id: playerId,
        rested,
      });
      setMedical((prev) => (prev ? { ...prev, reports: res.reports } : prev));
      setTraining((prev) =>
        prev
          ? {
              ...prev,
              players: prev.players.map((p) => (p.id === playerId ? { ...p, is_rested: rested } : p)),
            }
          : prev
      );
      onToast(rested ? 'Player placed on light medical rest' : 'Player returned to full training');
    } catch (e: any) {
      onToast(e?.message || 'Unable to update rest status');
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
  if (!training || !medical) {
    return <div className="p-4 text-sm text-[#848d9e]">Loading training ground &amp; medical data...</div>;
  }

  const injuredCount = medical.reports.filter((r) => r.injury_days_remaining > 0).length;
  const highRiskCount = medical.reports.filter(
    (r) => r.risk_level === 'Elevated' || r.risk_level === 'Critical'
  ).length;
  const restedCount = medical.reports.filter((r) => r.is_rested).length;
  const activeInt = INTENSITIES.find((i) => i.id === training.schedule.intensity) || INTENSITIES[1];

  return (
    <div className="h-full flex flex-col gap-3.5 min-h-0">
      {/* Top Sub-Navigation & Key Telemetry Strip */}
      <div className="ofm-panel px-4 py-2.5 flex flex-wrap items-center justify-between gap-3 shrink-0">
        <div className="flex items-center gap-3">
          <div className="inline-flex border border-[#353b4a] bg-[#11141a] rounded-[4px] overflow-hidden">
            <button
              type="button"
              onClick={() => setSubTab('training')}
              className={`px-4 py-1.5 text-xs font-bold uppercase tracking-[0.05em] cursor-pointer ${
                subTab === 'training' ? 'bg-[#252b37] text-white' : 'text-[#8e97a8] hover:text-white'
              }`}
            >
              Training &amp; Development
            </button>
            <button
              type="button"
              onClick={() => setSubTab('medical')}
              className={`px-4 py-1.5 text-xs font-bold uppercase tracking-[0.05em] cursor-pointer ${
                subTab === 'medical' ? 'bg-[#252b37] text-white' : 'text-[#8e97a8] hover:text-white'
              }`}
            >
              Medical Center ({injuredCount} Inj / {highRiskCount} Risk)
            </button>
          </div>
        </div>

        <div className="flex items-center gap-5 text-xs font-mono-num">
          <div>
            <span className="font-sans text-[#848d9e] uppercase tracking-wider mr-1.5 font-bold">Growth</span>
            <span className="font-bold text-[#5ce09e]">{activeInt.growth}</span>
          </div>
          <div className="h-4 w-px bg-[#292e3a]" />
          <div>
            <span className="font-sans text-[#848d9e] uppercase tracking-wider mr-1.5 font-bold">Injury Load</span>
            <span className="font-bold text-[#e0b248]">{activeInt.risk}</span>
          </div>
          <div className="h-4 w-px bg-[#292e3a]" />
          <div>
            <span className="font-sans text-[#848d9e] uppercase tracking-wider mr-1.5 font-bold">Facilities</span>
            <span className="font-bold text-white">{training.training_facilities}/20</span>
          </div>
        </div>
      </div>

      {subTab === 'training' && (
        <>
          {/* Team Weekly Focus & Intensity Strip */}
          <div className="grid grid-cols-12 gap-3.5 shrink-0">
            <section className="col-span-8 ofm-panel p-3.5 space-y-2">
              <div className="flex items-center justify-between text-xs">
                <span className="font-bold uppercase tracking-[0.07em] text-[#9aa3b2]">Weekly Team Focus</span>
                <span className="text-[#b4bcc9]">
                  {TEAM_FOCUSES.find((f) => f.id === training.schedule.team_focus)?.hint}
                </span>
              </div>
              <div className="grid grid-cols-6 gap-1.5">
                {TEAM_FOCUSES.map((f) => {
                  const active = training.schedule.team_focus === f.id;
                  return (
                    <button
                      key={f.id}
                      type="button"
                      onClick={() => updateSchedulePatch({ team_focus: f.id })}
                      className={`py-2 px-2 text-xs font-bold border rounded-[3px] cursor-pointer transition-colors ${
                        active
                          ? 'bg-[#252c3a] border-[#5ba0de] text-white'
                          : 'bg-[#11141a] border-[#292e3a] text-[#8e97a8] hover:text-white'
                      }`}
                    >
                      {f.label}
                    </button>
                  );
                })}
              </div>
            </section>

            <section className="col-span-4 ofm-panel p-3.5 space-y-2">
              <div className="flex items-center justify-between text-xs">
                <span className="font-bold uppercase tracking-[0.07em] text-[#9aa3b2]">Workload Intensity</span>
                <span className="font-mono-num text-[#e0b248]">{activeInt.label}</span>
              </div>
              <div className="grid grid-cols-4 gap-1.5">
                {INTENSITIES.map((int) => {
                  const active = training.schedule.intensity === int.id;
                  return (
                    <button
                      key={int.id}
                      type="button"
                      onClick={() => updateSchedulePatch({ intensity: int.id })}
                      className={`py-2 px-1.5 text-xs font-bold border rounded-[3px] cursor-pointer transition-colors ${
                        active
                          ? int.id === 'DoubleIntensity'
                            ? 'bg-[#331d1f] border-[#d95355] text-white'
                            : 'bg-[#193025] border-[#24ad73] text-white'
                          : 'bg-[#11141a] border-[#292e3a] text-[#8e97a8] hover:text-white'
                      }`}
                    >
                      {int.label}
                    </button>
                  );
                })}
              </div>
            </section>
          </div>

          {/* Individual Training Assignment Table + Recent Attribute Gains Log */}
          <div className="flex-1 min-h-0 grid grid-cols-12 gap-3.5">
            <section className="col-span-8 ofm-panel flex flex-col min-h-0 overflow-hidden">
              <div className="ofm-panel-head">
                <span className="text-white">Individual Development Focuses</span>
                <span className="font-mono-num text-[#848d9e]">{training.players.length} PLAYERS</span>
              </div>
              <div className="flex-1 overflow-auto">
                <table className="ofm-table">
                  <thead className="sticky top-0 z-10">
                    <tr>
                      <th scope="col" className="py-2 px-3 text-left">Player</th>
                      <th scope="col" className="py-2 px-2 text-left">Pos</th>
                      <th scope="col" className="py-2 px-2 text-right">Age</th>
                      <th scope="col" className="py-2 px-2 text-right">CA</th>
                      <th scope="col" className="py-2 px-2 text-right">Fit / Shp</th>
                      <th scope="col" className="py-2 px-3 text-left">Next Gain</th>
                      <th scope="col" className="py-2 px-3 text-left">Individual Focus</th>
                    </tr>
                  </thead>
                  <tbody>
                    {training.players.map((p) => (
                      <tr key={p.id}>
                        <td className="py-2 px-3">
                          <button
                            type="button"
                            onClick={() => onSelectPlayer(p.id)}
                            className="font-semibold text-white hover:text-[#5ce09e] cursor-pointer text-left"
                          >
                            {p.name}
                          </button>
                          {p.injured_days > 0 && (
                            <span className="ml-2 text-[11px] font-mono-num text-[#f09294]">
                              INJ {p.injured_days}d
                            </span>
                          )}
                          {p.is_rested && p.injured_days === 0 && (
                            <span className="ml-2 text-[11px] font-mono-num text-[#6baee8]">REST</span>
                          )}
                        </td>
                        <td className="py-2 px-2">
                          <span className={`px-1.5 py-0.5 border text-[11px] font-bold rounded-[2px] ${posBadgeClass(p.position)}`}>
                            {p.position}
                          </span>
                        </td>
                        <td className="py-2 px-2 text-right font-mono-num text-[#b4bcc9]">{p.age}</td>
                        <td className="py-2 px-2 text-right font-mono-num font-bold text-white">{p.ca}</td>
                        <td className="py-2 px-2 text-right font-mono-num text-xs text-[#b4bcc9]">
                          {p.condition_pct}% / {p.sharpness_pct}%
                        </td>
                        <td className="py-2 px-3">
                          <div className="flex items-center gap-2">
                            <div className="w-14 h-2 bg-[#0e1014] border border-[#292e3a] rounded-[2px] overflow-hidden">
                              <div className="h-full bg-[#24ad73]" style={{ width: `${p.growth_pct}%` }} />
                            </div>
                            <span className="font-mono-num text-xs text-[#9aa3b2]">{p.growth_pct}%</span>
                          </div>
                        </td>
                        <td className="py-2 px-3">
                          <select
                            value={p.focus}
                            onChange={(e) => updatePlayerFocus(p.id, e.target.value as IndividualFocus)}
                            className="ofm-select py-1 px-2 text-xs w-44"
                          >
                            {INDIVIDUAL_FOCUSES.map((opt) => (
                              <option key={opt.id} value={opt.id}>
                                {opt.label}
                              </option>
                            ))}
                          </select>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </section>

            <section className="col-span-4 ofm-panel flex flex-col min-h-0 overflow-hidden">
              <div className="ofm-panel-head">
                <span className="text-white">Attribute Progress Log</span>
                <span className="font-mono-num text-[#848d9e]">{training.training_log.length} GAINS</span>
              </div>
              <div className="flex-1 overflow-y-auto divide-y divide-[#222731]">
                {training.training_log.length === 0 ? (
                  <div className="p-5 text-xs text-[#848d9e] leading-relaxed">
                    Monthly attribute gains (+1) will appear here as players progress under your training schedule and
                    individual focuses. Younger players with strong professionalism develop fastest.
                  </div>
                ) : (
                  training.training_log.map((g, idx) => (
                    <div key={idx} className="px-4 py-2.5 flex items-center justify-between text-xs">
                      <div>
                        <button
                          type="button"
                          onClick={() => onSelectPlayer(g.player_id)}
                          className="font-bold text-white hover:text-[#5ce09e] cursor-pointer"
                        >
                          {g.player_name}
                        </button>
                        <div className="text-[#9aa3b2] mt-0.5">
                          {g.attribute} improved to <strong className="text-[#5ce09e] font-mono-num">{g.new_value}</strong>
                        </div>
                      </div>
                      <span className="font-mono-num text-[11px] text-[#848d9e]">{g.date}</span>
                    </div>
                  ))
                )}
              </div>
            </section>
          </div>
        </>
      )}

      {subTab === 'medical' && (
        <>
          {/* Medical Summary Counters */}
          <div className="grid grid-cols-4 gap-3.5 shrink-0 font-mono-num">
            <div className="ofm-panel p-3.5">
              <div className="text-[11px] font-sans font-bold uppercase tracking-[0.06em] text-[#848d9e]">
                Active Injuries
              </div>
              <div className={`text-2xl font-bold mt-1 ${injuredCount > 0 ? 'text-[#f09294]' : 'text-[#5ce09e]'}`}>
                {injuredCount}
              </div>
            </div>
            <div className="ofm-panel p-3.5">
              <div className="text-[11px] font-sans font-bold uppercase tracking-[0.06em] text-[#848d9e]">
                Elevated / Critical Risk
              </div>
              <div className={`text-2xl font-bold mt-1 ${highRiskCount > 0 ? 'text-[#e0b248]' : 'text-white'}`}>
                {highRiskCount}
              </div>
            </div>
            <div className="ofm-panel p-3.5">
              <div className="text-[11px] font-sans font-bold uppercase tracking-[0.06em] text-[#848d9e]">
                On Medical Rest
              </div>
              <div className="text-2xl font-bold text-[#6baee8] mt-1">{restedCount}</div>
            </div>
            <div className="ofm-panel p-3.5">
              <div className="text-[11px] font-sans font-bold uppercase tracking-[0.06em] text-[#848d9e]">
                Fitness Coach Quality
              </div>
              <div className="text-2xl font-bold text-white mt-1">{medical.fitness_coach} / 20</div>
            </div>
          </div>

          <section className="flex-1 min-h-0 ofm-panel overflow-auto">
            <table className="ofm-table">
              <thead className="sticky top-0 z-10">
                <tr>
                  <th scope="col" className="py-2.5 px-3.5 text-left">Player</th>
                  <th scope="col" className="py-2.5 px-2 text-left">Pos</th>
                  <th scope="col" className="py-2.5 px-2 text-right">Cond</th>
                  <th scope="col" className="py-2.5 px-3 text-left">Injury Risk / Status</th>
                  <th scope="col" className="py-2.5 px-3 text-left">Medical Recommendation</th>
                  <th scope="col" className="py-2.5 px-3.5 text-right">Workload Action</th>
                </tr>
              </thead>
              <tbody>
                {medical.reports.map((r) => (
                  <tr key={r.player_id}>
                    <td className="py-2.5 px-3.5">
                      <button
                        type="button"
                        onClick={() => onSelectPlayer(r.player_id)}
                        className="font-semibold text-white hover:text-[#5ce09e] cursor-pointer"
                      >
                        {r.player_name}
                      </button>
                      <span className="ml-2 font-mono-num text-xs text-[#848d9e]">Age {r.age}</span>
                    </td>
                    <td className="py-2.5 px-2">
                      <span className={`px-1.5 py-0.5 border text-[11px] font-bold rounded-[2px] ${posBadgeClass(r.position)}`}>
                        {r.position}
                      </span>
                    </td>
                    <td className="py-2.5 px-2 text-right font-mono-num font-bold text-white">{r.condition_pct}%</td>
                    <td className="py-2.5 px-3 font-mono-num">
                      {r.injury_days_remaining > 0 ? (
                        <span className="px-2 py-0.5 bg-[#331a1c] border border-[#7a2e32] text-[#f09294] text-xs font-bold rounded-[2px]">
                          {r.active_injury || 'Injured'} ({r.injury_days_remaining}d)
                        </span>
                      ) : (
                        <span
                          className={`px-2 py-0.5 border text-xs font-bold rounded-[2px] ${
                            r.risk_level === 'Critical'
                              ? 'bg-[#331a1c] border-[#7a2e32] text-[#f09294]'
                              : r.risk_level === 'Elevated'
                              ? 'bg-[#2c2414] border-[#7a6028] text-[#f0c766]'
                              : r.risk_level === 'Moderate'
                              ? 'bg-[#1e2430] border-[#3b4252] text-[#c5ccd8]'
                              : 'bg-[#162920] border-[#2b6347] text-[#5ce09e]'
                          }`}
                        >
                          {r.risk_level.toUpperCase()} ({r.injury_risk_pct}%)
                        </span>
                      )}
                      {(r.suspended_matches ?? 0) > 0 && (
                        <span className="ml-1.5 px-2 py-0.5 bg-[#2c2414] border border-[#7a6028] text-[#f0c766] text-xs font-bold rounded-[2px]">
                          SUS {r.suspended_matches}m
                        </span>
                      )}
                    </td>
                    <td className="py-2.5 px-3 text-xs text-[#b4bcc9]">{r.recommendation}</td>
                    <td className="py-2.5 px-3.5 text-right">
                      {r.injury_days_remaining === 0 ? (
                        <button
                          type="button"
                          onClick={() => toggleRest(r.player_id, !r.is_rested)}
                          className={`ofm-btn py-1 px-2.5 text-xs ${
                            r.is_rested ? 'text-[#5ce09e]' : 'text-[#e0b248]'
                          }`}
                        >
                          {r.is_rested ? 'Resume Full' : 'Rest Player'}
                        </button>
                      ) : (
                        <span className="text-xs font-mono-num text-[#848d9e]">REHAB</span>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </section>
        </>
      )}
    </div>
  );
};

/* ========================= DRESSING ROOM DYNAMICS ========================= */
export const DynamicsView: React.FC<{
  onSelectPlayer: (pid: string) => void;
  onRefreshDashboard: () => void;
  onToast: (msg: string) => void;
}> = ({ onSelectPlayer, onRefreshDashboard, onToast }) => {
  const [dyn, setDyn] = useState<ClubDynamicsReport | null>(null);
  const [meetingResult, setMeetingResult] = useState<string>('');
  const [loadError, setLoadError] = useState<string>('');

  const loadDyn = async () => {
    setLoadError('');
    try {
      const res = await rpc<ClubDynamicsReport>('get_dynamics');
      setDyn(res);
    } catch (e: any) {
      setLoadError(e?.message || 'Unable to load dressing room dynamics');
    }
  };

  useEffect(() => {
    loadDyn();
  }, []);

  const holdMeeting = async (tone: 'Praise' | 'Rally' | 'DemandStandards') => {
    try {
      const res = await rpc<{ message: string; dynamics: ClubDynamicsReport }>('hold_team_meeting', { tone });
      setDyn(res.dynamics);
      setMeetingResult(res.message);
      onRefreshDashboard();
      onToast('Team meeting concluded');
    } catch (e: any) {
      onToast(e?.message || 'Team meeting unavailable');
    }
  };

  if (loadError) {
    return (
      <div className="p-4 flex items-center gap-3 text-xs text-[#f09294]">
        <span>{loadError}</span>
        <button type="button" onClick={loadDyn} className="ofm-btn py-1 px-2.5">
          Retry
        </button>
      </div>
    );
  }
  if (!dyn) {
    return <div className="p-4 text-sm text-[#848d9e]">Loading dressing room dynamics...</div>;
  }

  const tierLabel = (h: string) =>
    h === 'TeamLeader'
      ? 'Team Leader'
      : h === 'HighlyInfluential'
      ? 'Highly Influential'
      : h === 'Regular'
      ? 'Regular Squad'
      : 'Fringe / Youth';

  return (
    <div className="h-full flex flex-col gap-3.5 min-h-0">
      {/* Top Row: 3 Core Dynamics Gauges + Team Meeting Desk */}
      <div className="grid grid-cols-12 gap-3.5 shrink-0">
        <div className="col-span-7 grid grid-cols-3 gap-3.5">
          {[
            ['Atmosphere', dyn.dressing_room_atmosphere_pct, '#24ad73'],
            ['Manager Support', dyn.manager_support_pct, '#e0b248'],
            ['Tactical Cohesion', dyn.cohesion_pct, '#5ba0de'],
          ].map(([label, pct, color]) => (
            <div key={String(label)} className="ofm-panel p-4 flex flex-col justify-between gap-2">
              <div className="flex items-center justify-between text-xs font-bold uppercase tracking-[0.06em] text-[#9aa3b2]">
                <span>{label}</span>
                <span className="font-mono-num text-lg text-white">{pct}%</span>
              </div>
              <div className="h-2 bg-[#0e1014] border border-[#292e3a] rounded-[2px] overflow-hidden">
                <div className="h-full" style={{ width: `${pct}%`, backgroundColor: String(color) }} />
              </div>
            </div>
          ))}
        </div>

        <section className="col-span-5 ofm-panel p-4 flex flex-col justify-between gap-2.5">
          <div className="flex items-center justify-between text-xs">
            <span className="font-bold uppercase tracking-[0.07em] text-white">Hold Team Meeting</span>
            <span className="font-mono-num text-[#848d9e]">
              {dyn.meeting_available ? 'AVAILABLE NOW' : `NEXT: MD ${dyn.next_meeting_matchday}`}
            </span>
          </div>
          <div className="grid grid-cols-3 gap-2">
            <button
              type="button"
              disabled={!dyn.meeting_available}
              onClick={() => holdMeeting('Praise')}
              className="ofm-btn py-2 text-xs text-[#5ce09e]"
            >
              Praise Form
            </button>
            <button
              type="button"
              disabled={!dyn.meeting_available}
              onClick={() => holdMeeting('Rally')}
              className="ofm-btn py-2 text-xs text-[#e0b248]"
            >
              Rally Squad
            </button>
            <button
              type="button"
              disabled={!dyn.meeting_available}
              onClick={() => holdMeeting('DemandStandards')}
              className="ofm-btn py-2 text-xs text-[#f3f5f8]"
            >
              Demand More
            </button>
          </div>
        </section>
      </div>

      {/* Dressing Room Summary + Leaders Bar */}
      <div className="ofm-panel px-4 py-2.5 flex flex-wrap items-center justify-between gap-3 text-xs shrink-0">
        <span className="text-[#d5dce6]">{meetingResult || dyn.summary}</span>
        <span className="text-[#9aa3b2]">
          Team Leaders: <strong className="text-[#e0b248]">{dyn.team_leaders.join(', ')}</strong>
        </span>
      </div>

      {/* Squad Hierarchy & Playing-Time Happiness Ledger */}
      <section className="flex-1 min-h-0 ofm-panel overflow-auto">
        <table className="ofm-table">
          <thead className="sticky top-0 z-10">
            <tr>
              <th scope="col" className="py-2.5 px-3.5 text-left">Player</th>
              <th scope="col" className="py-2.5 px-2 text-left">Pos</th>
              <th scope="col" className="py-2.5 px-3 text-left">Hierarchy Tier</th>
              <th scope="col" className="py-2.5 px-2 text-right">Minutes</th>
              <th scope="col" className="py-2.5 px-3 text-left">Morale</th>
              <th scope="col" className="py-2.5 px-3.5 text-left">Dressing Room Status</th>
            </tr>
          </thead>
          <tbody>
            {dyn.players.map((p) => (
              <tr key={p.player_id}>
                <td className="py-2.5 px-3.5">
                  <button
                    type="button"
                    onClick={() => onSelectPlayer(p.player_id)}
                    className="font-semibold text-white hover:text-[#5ce09e] cursor-pointer"
                  >
                    {p.player_name}
                  </button>
                  <span className="ml-2 font-mono-num text-xs text-[#848d9e]">Age {p.age}</span>
                </td>
                <td className="py-2.5 px-2">
                  <span className={`px-1.5 py-0.5 border text-[11px] font-bold rounded-[2px] ${posBadgeClass(p.position)}`}>
                    {p.position}
                  </span>
                </td>
                <td className="py-2.5 px-3">
                  <span
                    className={`px-2 py-0.5 border text-xs font-bold rounded-[2px] ${
                      p.hierarchy === 'TeamLeader'
                        ? 'bg-[#2c2414] border-[#7a6028] text-[#f0c766]'
                        : p.hierarchy === 'HighlyInfluential'
                        ? 'bg-[#1e2636] border-[#3d5070] text-[#8bc2f5]'
                        : 'bg-[#1a1e26] border-[#292e3a] text-[#b4bcc9]'
                    }`}
                  >
                    {tierLabel(p.hierarchy)}
                  </span>
                </td>
                <td className="py-2.5 px-2 text-right font-mono-num text-[#b4bcc9]">{p.minutes_played}'</td>
                <td className="py-2.5 px-3">
                  <div className="flex items-center gap-2">
                    <div className="w-16 h-2 bg-[#0e1014] border border-[#292e3a] rounded-[2px] overflow-hidden">
                      <div
                        className={`h-full ${
                          p.morale_pct >= 70 ? 'bg-[#24ad73]' : p.morale_pct >= 50 ? 'bg-[#e0b248]' : 'bg-[#d95355]'
                        }`}
                        style={{ width: `${p.morale_pct}%` }}
                      />
                    </div>
                    <span className="font-mono-num text-xs text-white">{p.morale_pct}%</span>
                  </div>
                </td>
                <td className="py-2.5 px-3.5 text-xs text-[#c5ccd8]">{p.status_note}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>
    </div>
  );
};
