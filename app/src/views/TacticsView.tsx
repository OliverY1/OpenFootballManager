import React, { useState } from 'react';
import { Check, Wand2, SlidersHorizontal } from 'lucide-react';
import { posBadgeClass, rpc } from '../api';
import type { SquadPlayerRow, TeamTactics } from '../types';

interface TacticsViewProps {
  tactics: TeamTactics;
  formations: string[];
  roles: { id: string; label: string }[];
  squad: SquadPlayerRow[];
  clubColors: { primary: string; secondary: string };
  onTacticsUpdated: (t: TeamTactics) => void;
  onToast: (msg: string) => void;
}

const ROLE_HINTS: Record<string, string> = {
  Goalkeeper: 'Holds line, prioritizes shot-stopping and safe distribution.',
  SweeperKeeper: 'Advances off line behind high defensive lines to sweep through balls.',
  CentralDefender: 'Holds compact defensive shape and clears danger cleanly.',
  BallPlayingDefender: 'Steps into midfield in possession to play progressive line-breaking passes.',
  FullBack: 'Balances wide defensive solidity with supportive overlapping runs.',
  WingBack: 'Surges high down the touchline in possession to deliver whipped crosses.',
  InvertedFullBack: 'Tucks sharply into central midfield during possession to form a box midfield.',
  DefensiveMidfielder: 'Shields the backline, screens central lanes, and recycles possession.',
  DeepLyingPlaymaker: 'Drops deep between lines to dictate tempo and launch diagonal switches.',
  CentralMidfielder: 'All-round midfield link supporting both defensive and attacking phases.',
  BoxToBox: 'Covers both penalty areas with relentless stamina and late runs into the box.',
  Mezzala: 'Drifts into wide half-spaces to combine with wingers and create overloads.',
  AttackingMidfielder: 'Operates in pockets between lines to thread through balls.',
  Winger: 'Hugs the touchline to stretch play and deliver crosses into the box.',
  InsideForward: 'Cuts diagonally inside onto their stronger foot to attack central scoring lanes.',
  AdvancedForward: 'Plays on the shoulder of the last defender, timing sprint runs in behind.',
  TargetForward: 'Focal aerial point holding up lofted passes and contesting box headers.',
  DeepLyingForward: 'Drops into midfield pockets to link play and drag center-backs out of position.',
};

const MENTALITIES = ['VeryDefensive', 'Defensive', 'Balanced', 'Attacking', 'VeryAttacking'];
const DEF_LINES = ['VeryLow', 'Low', 'Standard', 'High', 'VeryHigh'];
const PRESSINGS = ['LowBlock', 'MidBlock', 'Balanced', 'HighPress', 'Gegenpress'];
const WIDTHS = ['Narrow', 'Standard', 'Wide'];
const DIRECTNESS = ['Short', 'Balanced', 'Direct'];
const TEMPOS = ['Slow', 'Standard', 'High'];

function prettyEnum(s: string): string {
  return s.replace(/([A-Z])/g, ' $1').trim();
}

export const TacticsView: React.FC<TacticsViewProps> = ({
  tactics,
  formations,
  roles,
  squad,
  clubColors,
  onTacticsUpdated,
  onToast,
}) => {
  const [local, setLocal] = useState<TeamTactics>(tactics);
  const [selectedSlot, setSelectedSlot] = useState<number>(0);
  const [pitchPhase, setPitchPhase] = useState<'in' | 'out'>('in');
  const [dragPlayerId, setDragPlayerId] = useState<string | null>(null);
  const [dragFromSlot, setDragFromSlot] = useState<number | null>(null);

  React.useEffect(() => {
    setLocal(tactics);
  }, [tactics]);

  const squadMap = React.useMemo(() => {
    const m: Record<string, SquadPlayerRow> = {};
    for (const p of squad) m[p.id] = p;
    return m;
  }, [squad]);

  const assignedIds = new Set(local.slots.map((s) => s.player_id).filter(Boolean) as string[]);

  const saveTactics = async (next: TeamTactics, autoPick = false, msg = 'Tactical setup saved') => {
    setLocal(next);
    try {
      const res = await rpc<{ tactics: TeamTactics }>('set_tactics', {
        tactics: next,
        auto_pick: autoPick,
      });
      setLocal(res.tactics);
      onTacticsUpdated(res.tactics);
      onToast(msg);
    } catch (e: any) {
      onToast(`Error: ${e?.message || 'Failed to save tactics'}`);
    }
  };

  const handleFormationChange = async (name: string) => {
    try {
      const res = await rpc<{ tactics: TeamTactics }>('change_formation', { formation_name: name });
      setLocal(res.tactics);
      onTacticsUpdated(res.tactics);
      onToast(`In-Possession formation switched to ${name}`);
    } catch (e: any) {
      onToast(`Error: ${e?.message}`);
    }
  };

  const handleOopFormationChange = async (name: string) => {
    try {
      const oopVal = name === 'SAME' ? null : name;
      const res = await rpc<{ tactics: TeamTactics }>('change_oop_formation', { oop_formation_name: oopVal });
      setLocal(res.tactics);
      onTacticsUpdated(res.tactics);
      if (oopVal) setPitchPhase('out');
      onToast(oopVal ? `Defensive shape set to ${oopVal}` : 'Defensive shape mirrors attacking formation');
    } catch (e: any) {
      onToast(`Error: ${e?.message}`);
    }
  };

  const oppIns = local.opposition_instructions ?? {
    tight_mark_strikers: false,
    press_playmakers: false,
    show_onto_weaker_foot: false,
  };
  const setPieces = local.set_pieces ?? {
    attacking_corners: 'Mixed' as const,
    attacking_free_kicks: 'DirectOrCross' as const,
  };

  const updateOppInstruction = (key: keyof typeof oppIns, val: boolean) => {
    saveTactics(
      { ...local, opposition_instructions: { ...oppIns, [key]: val } },
      false,
      `Opposition instruction updated`
    );
  };

  const updateSetPiece = (key: keyof typeof setPieces, val: string) => {
    saveTactics(
      { ...local, set_pieces: { ...setPieces, [key]: val } as TeamTactics['set_pieces'] },
      false,
      `Set-piece routine: ${prettyEnum(val)}`
    );
  };

  const assignPlayerToSlot = (slotIdx: number, pid: string, sourceSlot: number | null) => {
    const nextSlots = local.slots.map((s) => ({ ...s }));
    const existingTargetPid = nextSlots[slotIdx].player_id;
    // If dragged from another slot or already assigned elsewhere, swap cleanly
    const prevIdx = sourceSlot ?? nextSlots.findIndex((s) => s.player_id === pid);
    if (prevIdx >= 0 && prevIdx !== slotIdx) {
      nextSlots[prevIdx].player_id = existingTargetPid;
    }
    nextSlots[slotIdx].player_id = pid;
    const next = { ...local, slots: nextSlots };
    saveTactics(next, false, 'Lineup updated');
  };

  const updateSlotRole = (slotIdx: number, roleId: string) => {
    const nextSlots = local.slots.map((s, i) => (i === slotIdx ? { ...s, role: roleId } : s));
    saveTactics({ ...local, slots: nextSlots }, false, `Role updated to ${prettyEnum(roleId)}`);
  };

  const updateInstruction = <K extends keyof TeamTactics['instructions']>(
    key: K,
    val: TeamTactics['instructions'][K]
  ) => {
    const next = {
      ...local,
      instructions: { ...local.instructions, [key]: val },
    };
    saveTactics(next, false, `${prettyEnum(String(key))}: ${prettyEnum(String(val))}`);
  };

  const curSlot = local.slots[selectedSlot] || local.slots[0];

  const renderSegmented = (
    label: string,
    options: string[],
    value: string,
    onChange: (v: string) => void
  ) => (
    <div className="space-y-1.5">
      <div className="flex items-center justify-between text-[11px]">
        <span className="font-semibold uppercase tracking-wider text-slate-400">{label}</span>
        <span className="font-bold text-sky-300">{prettyEnum(value)}</span>
      </div>
      <div className="grid gap-1" style={{ gridTemplateColumns: `repeat(${options.length}, minmax(0, 1fr))` }}>
        {options.map((opt) => {
          const active = value === opt;
          return (
            <button
              key={opt}
              type="button"
              onClick={() => onChange(opt)}
              title={prettyEnum(opt)}
              className={`py-1.5 px-1 rounded text-[10px] font-bold truncate transition-all cursor-pointer border ${
                active
                  ? 'bg-sky-500/25 text-sky-200 border-sky-400/70 shadow-inner'
                  : 'bg-slate-900/90 text-slate-400 border-slate-800 hover:text-slate-200 hover:border-slate-700'
              }`}
            >
              {prettyEnum(opt).replace('Very ', 'V.')}
            </button>
          );
        })}
      </div>
    </div>
  );

  return (
    <div className="h-full grid grid-cols-12 gap-4 min-h-0">
      {/* Left: Interactive Drag-and-Drop Tactical Pitch */}
      <section className="col-span-5 fm-card flex flex-col min-h-0 overflow-hidden">
        <div className="fm-card-header flex-wrap gap-2">
          <div className="flex items-center gap-2">
            <span className="text-slate-200">Attack</span>
            <select
              value={local.formation_name}
              onChange={(e) => handleFormationChange(e.target.value)}
              className="px-2 py-1 rounded-md bg-slate-900 border border-slate-700 text-xs font-bold text-white"
            >
              {formations.map((f) => (
                <option key={f} value={f}>
                  {f}
                </option>
              ))}
            </select>
            <span className="text-slate-400">Defend</span>
            <select
              value={local.oop_formation_name || 'SAME'}
              onChange={(e) => handleOopFormationChange(e.target.value)}
              className="px-2 py-1 rounded-md bg-slate-900 border border-slate-700 text-xs font-bold text-amber-300"
            >
              <option value="SAME">Same</option>
              {formations.map((f) => (
                <option key={f} value={f}>
                  {f}
                </option>
              ))}
            </select>
          </div>
          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={() => setPitchPhase(pitchPhase === 'in' ? 'out' : 'in')}
              className={`px-2 py-1 rounded-md text-[10px] font-bold border normal-case tracking-normal cursor-pointer ${
                pitchPhase === 'in'
                  ? 'bg-sky-500/20 text-sky-300 border-sky-400/50'
                  : 'bg-amber-500/20 text-amber-300 border-amber-400/50'
              }`}
            >
              {pitchPhase === 'in' ? 'Viewing: In Poss.' : 'Viewing: Out of Poss.'}
            </button>
            <button
              type="button"
              onClick={() => saveTactics(local, true, 'Best XI auto-selected')}
              className="inline-flex items-center gap-1 px-2 py-1 rounded-md bg-emerald-500/15 hover:bg-emerald-500/25 text-emerald-300 border border-emerald-500/35 text-[10px] font-bold normal-case tracking-normal cursor-pointer"
            >
              <Wand2 className="w-3 h-3" />
              Best XI
            </button>
          </div>
        </div>

        {/* Visual Pitch Canvas */}
        <div className="flex-1 p-4 flex items-center justify-center bg-[#091b11] relative overflow-hidden">
          <div
            className="relative w-full h-full max-w-[420px] max-h-[580px] rounded-xl border-2 border-white/35 overflow-hidden shadow-2xl"
            style={{
              background:
                'repeating-linear-gradient(180deg, #1b5e32 0%, #1b5e32 10%, #206b3a 10%, #206b3a 20%)',
            }}
          >
            {/* FIFA Pitch SVG Markings */}
            <svg viewBox="0 0 100 140" preserveAspectRatio="none" className="absolute inset-0 w-full h-full pointer-events-none">
              <line x1="0" y1="70" x2="100" y2="70" stroke="rgba(255,255,255,0.45)" strokeWidth="0.8" />
              <circle cx="50" cy="70" r="13" fill="none" stroke="rgba(255,255,255,0.45)" strokeWidth="0.8" />
              <rect x="20" y="0" width="60" height="21" fill="none" stroke="rgba(255,255,255,0.45)" strokeWidth="0.8" />
              <rect x="36" y="0" width="28" height="8" fill="none" stroke="rgba(255,255,255,0.45)" strokeWidth="0.8" />
              <rect x="20" y="119" width="60" height="21" fill="none" stroke="rgba(255,255,255,0.45)" strokeWidth="0.8" />
              <rect x="36" y="132" width="28" height="8" fill="none" stroke="rgba(255,255,255,0.45)" strokeWidth="0.8" />
            </svg>

            {/* 11 Interactive Draggable Pitch Nodes (animates smoothly between In & Out of Possession shapes!) */}
            {local.slots.map((slot, idx) => {
              const p = slot.player_id ? squadMap[slot.player_id] : null;
              const surname = p ? p.name.split(' ').slice(-1)[0] : 'Empty';
              const isSel = idx === selectedSlot;
              const activeX =
                pitchPhase === 'out' && slot.oop_base_x !== undefined && slot.oop_base_x >= 0
                  ? slot.oop_base_x
                  : slot.base_x;
              const activeY =
                pitchPhase === 'out' && slot.oop_base_y !== undefined && slot.oop_base_y >= 0
                  ? slot.oop_base_y
                  : slot.base_y;
              const leftPct = 8 + activeY * 84;
              const topPct = 92 - activeX * 84;
              return (
                <div
                  key={slot.slot_index}
                  draggable={Boolean(slot.player_id)}
                  onDragStart={() => {
                    if (slot.player_id) {
                      setDragPlayerId(slot.player_id);
                      setDragFromSlot(idx);
                    }
                  }}
                  onDragOver={(e) => e.preventDefault()}
                  onDrop={(e) => {
                    e.preventDefault();
                    if (dragPlayerId) {
                      assignPlayerToSlot(idx, dragPlayerId, dragFromSlot);
                      setDragPlayerId(null);
                      setDragFromSlot(null);
                    }
                  }}
                  onClick={() => setSelectedSlot(idx)}
                  style={{ left: `${leftPct}%`, top: `${topPct}%` }}
                  className="absolute -translate-x-1/2 -translate-y-1/2 flex flex-col items-center cursor-pointer group select-none transition-all duration-300"
                >
                  <div
                    style={{
                      backgroundColor: idx === 0 ? '#d97706' : clubColors.primary,
                      color: idx === 0 ? '#ffffff' : clubColors.secondary,
                    }}
                    className={`w-10 h-10 rounded-full flex items-center justify-center font-black text-xs shadow-lg border-2 transition-transform ${
                      isSel
                        ? 'border-amber-300 scale-110 ring-4 ring-amber-400/30'
                        : 'border-white/90 group-hover:scale-105'
                    }`}
                  >
                    {p ? p.shirt_number : slot.label}
                  </div>
                  <div className="mt-1 px-2 py-0.5 rounded bg-slate-950/90 border border-slate-700/80 text-[10px] font-bold text-white whitespace-nowrap shadow">
                    {surname}
                  </div>
                  <div className="text-[9px] font-semibold text-emerald-200/90 bg-black/50 px-1.5 rounded mt-0.5 whitespace-nowrap">
                    {slot.label}
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      </section>

      {/* Center: Slot Role Inspector + Draggable Squad Selector */}
      <section className="col-span-4 flex flex-col gap-4 min-h-0">
        {curSlot && (
          <div className="fm-card overflow-hidden shrink-0">
            <div className="fm-card-header">
              <span className="text-sky-300">
                Selected Slot: {curSlot.label} ({curSlot.position})
              </span>
              <span className="text-slate-400 normal-case tracking-normal">
                {curSlot.player_id && squadMap[curSlot.player_id]
                  ? squadMap[curSlot.player_id].name
                  : 'Unassigned'}
              </span>
            </div>
            <div className="p-3.5 space-y-2.5">
              <label className="block text-[11px] font-semibold uppercase tracking-wider text-slate-400">
                Player Role (Active in Match Simulation)
              </label>
              <select
                value={curSlot.role}
                onChange={(e) => updateSlotRole(selectedSlot, e.target.value)}
                className="w-full px-3 py-2 rounded-lg bg-slate-950 border border-slate-700 text-xs font-semibold text-white"
              >
                {roles.map((r) => (
                  <option key={r.id} value={r.id}>
                    {r.label}
                  </option>
                ))}
              </select>
              <p className="text-xs text-slate-400 leading-relaxed bg-slate-900/70 p-2.5 rounded-lg border border-slate-800">
                {ROLE_HINTS[curSlot.role] || 'Tactical role modifier active during live spatial simulation.'}
              </p>
            </div>
          </div>
        )}

        <div className="fm-card flex-1 min-h-0 flex flex-col overflow-hidden">
          <div className="fm-card-header">
            <span>Drag Player onto Pitch Slot (or Click to Assign)</span>
          </div>
          <div className="flex-1 overflow-y-auto p-2.5 space-y-1.5">
            {squad.map((p) => {
              const inXI = assignedIds.has(p.id);
              return (
                <div
                  key={p.id}
                  draggable
                  onDragStart={() => {
                    setDragPlayerId(p.id);
                    setDragFromSlot(null);
                  }}
                  onClick={() => assignPlayerToSlot(selectedSlot, p.id, null)}
                  className={`px-3 py-2 rounded-lg border flex items-center justify-between text-xs cursor-grab active:cursor-grabbing transition-colors ${
                    inXI
                      ? 'bg-emerald-500/10 border-emerald-500/30 text-white'
                      : 'bg-slate-900/70 border-slate-800/80 text-slate-300 hover:bg-slate-800/70'
                  }`}
                >
                  <div className="flex items-center gap-2 min-w-0">
                    <span className={`px-1.5 py-0.5 rounded border text-[10px] font-bold ${posBadgeClass(p.position)}`}>
                      {p.position}
                    </span>
                    <span className="font-semibold truncate">{p.name}</span>
                  </div>
                  <div className="flex items-center gap-2.5 shrink-0 tabular-nums">
                    <span className="text-slate-400">CA {p.current_ability}</span>
                    <span className={p.condition >= 0.8 ? 'text-emerald-400' : 'text-amber-400'}>
                      {Math.round(p.condition * 100)}%
                    </span>
                    {inXI && <Check className="w-3.5 h-3.5 text-emerald-400" />}
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      </section>

      {/* Right: Team Tactical Instructions */}
      <section className="col-span-3 fm-card flex flex-col min-h-0 overflow-hidden">
        <div className="fm-card-header">
          <span className="flex items-center gap-2 text-slate-200">
            <SlidersHorizontal className="w-4 h-4 text-sky-400" />
            Team Instructions
          </span>
        </div>
        <div className="flex-1 overflow-y-auto p-4 space-y-4">
          {renderSegmented('Mentality', MENTALITIES, local.instructions.mentality, (v) =>
            updateInstruction('mentality', v)
          )}
          {renderSegmented('Defensive Line', DEF_LINES, local.instructions.defensive_line, (v) =>
            updateInstruction('defensive_line', v)
          )}
          {renderSegmented('Pressing', PRESSINGS, local.instructions.pressing_intensity, (v) =>
            updateInstruction('pressing_intensity', v)
          )}
          {renderSegmented('Playing Width', WIDTHS, local.instructions.playing_width, (v) =>
            updateInstruction('playing_width', v)
          )}
          {renderSegmented('Passing Style', DIRECTNESS, local.instructions.passing_directness, (v) =>
            updateInstruction('passing_directness', v)
          )}
          {renderSegmented('Tempo', TEMPOS, local.instructions.tempo, (v) => updateInstruction('tempo', v))}

          <div className="pt-2 border-t border-slate-800 space-y-2.5">
            {(
              [
                ['counter_attack', 'Counter-Attack on Transitions'],
                ['play_out_from_back', 'Play Out From the Back'],
                ['offside_trap', 'Use High Offside Trap'],
              ] as const
            ).map(([k, lbl]) => (
              <label key={k} className="flex items-center justify-between text-xs text-slate-200 cursor-pointer">
                <span>{lbl}</span>
                <input
                  type="checkbox"
                  checked={local.instructions[k]}
                  onChange={(e) => updateInstruction(k, e.target.checked)}
                  className="w-4 h-4 rounded"
                />
              </label>
            ))}
          </div>

          <div className="pt-3 border-t border-slate-800 space-y-2">
            <div className="text-[11px] font-bold uppercase tracking-wider text-amber-300">
              Opposition Instructions
            </div>
            {(
              [
                ['tight_mark_strikers', 'Tight-Mark Opposing Strikers'],
                ['press_playmakers', 'Trigger Press on Playmakers'],
                ['show_onto_weaker_foot', 'Show Wingers Onto Weaker Foot'],
              ] as const
            ).map(([k, lbl]) => (
              <label key={k} className="flex items-center justify-between text-xs text-slate-200 cursor-pointer">
                <span>{lbl}</span>
                <input
                  type="checkbox"
                  checked={oppIns[k]}
                  onChange={(e) => updateOppInstruction(k, e.target.checked)}
                  className="w-4 h-4 rounded"
                />
              </label>
            ))}
          </div>

          <div className="pt-3 border-t border-slate-800 space-y-2.5">
            <div className="text-[11px] font-bold uppercase tracking-wider text-emerald-300">
              Set-Piece Routines
            </div>
            <div>
              <label className="block text-[10px] uppercase tracking-wider text-slate-400 mb-1">
                Attacking Corners
              </label>
              <select
                value={setPieces.attacking_corners}
                onChange={(e) => updateSetPiece('attacking_corners', e.target.value)}
                className="w-full px-2.5 py-1.5 rounded-lg bg-slate-950 border border-slate-700 text-xs text-white"
              >
                <option value="Mixed">Mixed Delivery</option>
                <option value="NearPost">Whip to Near Post</option>
                <option value="FarPost">Loft to Far Post</option>
                <option value="ShortCorner">Short Corner Routine</option>
              </select>
            </div>
            <div>
              <label className="block text-[10px] uppercase tracking-wider text-slate-400 mb-1">
                Attacking Free Kicks
              </label>
              <select
                value={setPieces.attacking_free_kicks}
                onChange={(e) => updateSetPiece('attacking_free_kicks', e.target.value)}
                className="w-full px-2.5 py-1.5 rounded-lg bg-slate-950 border border-slate-700 text-xs text-white"
              >
                <option value="DirectOrCross">Direct Shot / Box Delivery</option>
                <option value="ShortBuildUp">Short Quick Restart</option>
              </select>
            </div>
          </div>
        </div>
      </section>
    </div>
  );
};
