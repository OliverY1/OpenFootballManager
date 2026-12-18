import React, { useState } from 'react';
import { Check } from 'lucide-react';
import { contrastInkForHex, posBadgeClass, prettyEnum, rpc } from '../api';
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

const SEG_SHORT: Record<string, string> = {
  VeryDefensive: 'V. Def',
  Defensive: 'Def',
  Balanced: 'Bal',
  Attacking: 'Atk',
  VeryAttacking: 'V. Atk',
  VeryLow: 'V. Low',
  Low: 'Low',
  Standard: 'Std',
  High: 'High',
  VeryHigh: 'V. High',
  LowBlock: 'Low',
  MidBlock: 'Mid',
  HighPress: 'High',
  Gegenpress: 'Gegen',
  Narrow: 'Nar',
  Wide: 'Wide',
  Short: 'Short',
  Direct: 'Dir',
  Slow: 'Slow',
};

const FORMATION_SLOT_LABELS: Record<string, string[]> = {
  '4-3-3': ['GK', 'LB', 'LCB', 'RCB', 'RB', 'DM', 'LCM', 'RCM', 'LW', 'ST', 'RW'],
  '4-2-3-1': ['GK', 'LB', 'LCB', 'RCB', 'RB', 'LDM', 'RDM', 'LW', 'CAM', 'RW', 'ST'],
  '4-4-2': ['GK', 'LB', 'LCB', 'RCB', 'RB', 'LM', 'LCM', 'RCM', 'RM', 'LST', 'RST'],
  '3-5-2': ['GK', 'LCB', 'CB', 'RCB', 'LWB', 'DM', 'LCM', 'RCM', 'RWB', 'LST', 'RST'],
  '4-1-4-1': ['GK', 'LB', 'LCB', 'RCB', 'RB', 'DM', 'LM', 'LCM', 'RCM', 'RM', 'ST'],
  '5-3-2': ['GK', 'LWB', 'LCB', 'CB', 'RCB', 'RWB', 'LCM', 'CM', 'RCM', 'LST', 'RST'],
  '3-4-3': ['GK', 'LCB', 'CB', 'RCB', 'LM', 'LCM', 'RCM', 'RM', 'LW', 'ST', 'RW'],
  '4-2-2-2': ['GK', 'LB', 'LCB', 'RCB', 'RB', 'LDM', 'RDM', 'LAM', 'RAM', 'LST', 'RST'],
};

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
  const latestRef = React.useRef<TeamTactics>(tactics);
  const rpcChainRef = React.useRef<Promise<void>>(Promise.resolve());
  // Formation changes are computed server-side; while one is queued, later edits must build on its result
  const pendingFormationRef = React.useRef<number>(0);
  const [selectedSlot, setSelectedSlot] = useState<number>(0);
  const [pitchPhase, setPitchPhase] = useState<'in' | 'out'>('in');
  const [dragPlayerId, setDragPlayerId] = useState<string | null>(null);
  const [dragFromSlot, setDragFromSlot] = useState<number | null>(null);

  React.useEffect(() => {
    latestRef.current = tactics;
    setLocal(tactics);
  }, [tactics]);

  const squadMap = React.useMemo(() => {
    const m: Record<string, SquadPlayerRow> = {};
    for (const p of squad) m[p.id] = p;
    return m;
  }, [squad]);

  const assignedIds = new Set(local.slots.map((s) => s.player_id).filter(Boolean) as string[]);

  const enqueueTacticsSave = (
    updater: (cur: TeamTactics) => TeamTactics,
    autoPick = false,
    msg = 'Tactical setup saved'
  ) => {
    const deferred = pendingFormationRef.current > 0;
    let prev = latestRef.current;
    let next = prev;
    if (!deferred) {
      next = updater(prev);
      latestRef.current = next;
      setLocal(next);
    }
    rpcChainRef.current = rpcChainRef.current.then(async () => {
      if (deferred) {
        prev = latestRef.current;
        next = updater(prev);
        latestRef.current = next;
        setLocal(next);
      }
      try {
        const res = await rpc<{ tactics: TeamTactics }>('set_tactics', {
          tactics: next,
          auto_pick: autoPick,
        });
        // Only overwrite local state if no newer optimistic update superseded `next`
        if (latestRef.current === next || autoPick) {
          latestRef.current = res.tactics;
          setLocal(res.tactics);
        }
        onTacticsUpdated(latestRef.current);
        onToast(msg);
      } catch (e: any) {
        latestRef.current = prev;
        setLocal(prev);
        onToast(`Error: ${e?.message || 'Failed to save tactics'}`);
      }
    });
  };

  // Runs a server-side formation change on the same queue as enqueueTacticsSave so edits never race it
  const enqueueFormationRpc = (run: () => Promise<{ tactics: TeamTactics }>, onDone: (t: TeamTactics) => void) => {
    pendingFormationRef.current += 1;
    rpcChainRef.current = rpcChainRef.current.then(async () => {
      try {
        const res = await run();
        latestRef.current = res.tactics;
        setLocal(res.tactics);
        onTacticsUpdated(res.tactics);
        onDone(res.tactics);
      } catch (e: any) {
        onToast(`Error: ${e?.message || 'Failed to change formation'}`);
      } finally {
        pendingFormationRef.current -= 1;
      }
    });
  };

  const handleFormationChange = (name: string) => {
    enqueueFormationRpc(
      () => rpc<{ tactics: TeamTactics }>('change_formation', { formation_name: name }),
      () => onToast(`In-possession shape switched to ${name}`)
    );
  };

  const handleOopFormationChange = (name: string) => {
    const oopVal = name === 'SAME' ? null : name;
    enqueueFormationRpc(
      () => rpc<{ tactics: TeamTactics }>('change_oop_formation', { oop_formation_name: oopVal }),
      () => {
        if (oopVal) setPitchPhase('out');
        onToast(oopVal ? `Out-of-possession shape set to ${oopVal}` : 'Defensive shape mirrors attacking formation');
      }
    );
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
    enqueueTacticsSave(
      (cur) => ({
        ...cur,
        opposition_instructions: {
          tight_mark_strikers: false,
          press_playmakers: false,
          show_onto_weaker_foot: false,
          ...cur.opposition_instructions,
          [key]: val,
        },
      }),
      false,
      `Opposition instruction updated`
    );
  };

  const updateSetPiece = (key: keyof typeof setPieces, val: string) => {
    enqueueTacticsSave(
      (cur) => ({
        ...cur,
        set_pieces: {
          attacking_corners: 'Mixed',
          attacking_free_kicks: 'DirectOrCross',
          ...cur.set_pieces,
          [key]: val,
        } as TeamTactics['set_pieces'],
      }),
      false,
      `Set-piece routine: ${prettyEnum(val)}`
    );
  };

  const assignPlayerToSlot = (slotIdx: number, pid: string, sourceSlot: number | null) => {
    const candidate = squadMap[pid];
    if (candidate && candidate.injured_days > 0) {
      onToast(`${candidate.name} is injured (${candidate.injured_days}d) and unavailable for match selection.`);
      return;
    }
    if (candidate && (candidate.suspended_matches ?? 0) > 0) {
      onToast(`${candidate.name} is suspended (${candidate.suspended_matches}m) and ineligible for match selection.`);
      return;
    }
    let msg = 'Lineup updated';
    if (candidate) {
      if (slotIdx === 0 && candidate.position !== 'GK') {
        msg = `Warning: ${candidate.name} (${candidate.position}) is an outfield player assigned to Goalkeeper!`;
      } else if (slotIdx !== 0 && candidate.position === 'GK') {
        msg = `Warning: Goalkeeper ${candidate.name} assigned to an outfield slot (${local.slots[slotIdx]?.label})!`;
      }
    }
    enqueueTacticsSave(
      (cur) => {
        const nextSlots = cur.slots.map((s) => ({ ...s }));
        const existingTargetPid = nextSlots[slotIdx].player_id;
        const prevIdx = sourceSlot ?? nextSlots.findIndex((s) => s.player_id === pid);
        if (prevIdx >= 0 && prevIdx !== slotIdx) {
          nextSlots[prevIdx].player_id = existingTargetPid;
        }
        nextSlots[slotIdx].player_id = pid;
        return { ...cur, slots: nextSlots };
      },
      false,
      msg
    );
  };

  const updateSlotRole = (slotIdx: number, roleId: string) => {
    enqueueTacticsSave(
      (cur) => ({
        ...cur,
        slots: cur.slots.map((s, i) => (i === slotIdx ? { ...s, role: roleId } : s)),
      }),
      false,
      `Role updated to ${prettyEnum(roleId)}`
    );
  };

  const updateInstruction = <K extends keyof TeamTactics['instructions']>(
    key: K,
    val: TeamTactics['instructions'][K]
  ) => {
    enqueueTacticsSave(
      (cur) => ({
        ...cur,
        instructions: { ...cur.instructions, [key]: val },
      }),
      false,
      `${prettyEnum(String(key))}: ${prettyEnum(val)}`
    );
  };

  const curSlot = local.slots[selectedSlot] || local.slots[0];

  const renderSegmented = (label: string, options: string[], value: string, onChange: (v: string) => void) => (
    <div className="space-y-1.5">
      <div className="flex items-center justify-between text-xs">
        <span className="font-bold uppercase tracking-[0.06em] text-[#9aa3b2]">{label}</span>
        <span className="font-bold text-white">{prettyEnum(value)}</span>
      </div>
      <div
        className="grid gap-px bg-[#292e3a] border border-[#292e3a] rounded-[3px] overflow-hidden"
        style={{ gridTemplateColumns: `repeat(${options.length}, minmax(0, 1fr))` }}
      >
        {options.map((opt) => {
          const active = value === opt;
          return (
            <button
              key={opt}
              type="button"
              onClick={() => onChange(opt)}
              title={prettyEnum(opt)}
              className={`py-2 px-0.5 text-[10.5px] font-semibold truncate transition-colors cursor-pointer ${
                active ? 'bg-[#2b3242] text-white' : 'bg-[#11141a] text-[#8e97a8] hover:text-white'
              }`}
            >
              {SEG_SHORT[opt] || prettyEnum(opt)}
            </button>
          );
        })}
      </div>
    </div>
  );

  return (
    <div className="h-full grid grid-cols-12 gap-3 min-h-0">
      {/* Left: Interactive Tactical Pitch */}
      <section className="col-span-5 ofm-panel flex flex-col min-h-0 overflow-hidden">
        <div className="ofm-panel-head flex-wrap gap-2">
          <div className="flex items-center gap-2 normal-case tracking-normal">
            <span className="text-[10px] uppercase tracking-[0.08em] text-[#7c8494]">ATK</span>
            <select
              value={local.formation_name}
              onChange={(e) => handleFormationChange(e.target.value)}
              className="ofm-select py-0.5 px-2 font-mono-num font-bold"
            >
              {formations.map((f) => (
                <option key={f} value={f}>{f}</option>
              ))}
            </select>
            <span className="text-[10px] uppercase tracking-[0.08em] text-[#7c8494]">DEF</span>
            <select
              value={local.oop_formation_name || 'SAME'}
              onChange={(e) => handleOopFormationChange(e.target.value)}
              className="ofm-select py-0.5 px-2 font-mono-num font-bold text-[#d4a238]"
            >
              <option value="SAME">Mirror</option>
              {formations.map((f) => (
                <option key={f} value={f}>{f}</option>
              ))}
            </select>
          </div>
          <div className="flex items-center gap-1.5 normal-case tracking-normal">
            <button
              type="button"
              onClick={() => setPitchPhase(pitchPhase === 'in' ? 'out' : 'in')}
              className="ofm-btn py-1 px-2 text-[10px] uppercase tracking-wider"
            >
              {pitchPhase === 'in' ? 'Phase: In Poss' : 'Phase: Out of Poss'}
            </button>
            <button
              type="button"
              onClick={() => enqueueTacticsSave((cur) => cur, true, 'Best XI auto-selected')}
              className="ofm-btn py-1 px-2 text-[10px] uppercase tracking-wider text-[#5ce09e]"
            >
              Auto XI
            </button>
          </div>
        </div>

        {/* Pitch Surface */}
        <div className="flex-1 p-3.5 flex items-center justify-center bg-[#0d1912] relative overflow-hidden">
          <div
            className="relative w-full h-full max-w-[420px] max-h-[580px] border border-white/40 overflow-hidden"
            style={{
              background:
                'repeating-linear-gradient(180deg, #1b5630 0%, #1b5630 10%, #1f6036 10%, #1f6036 20%)',
            }}
          >
            <svg viewBox="0 0 100 140" preserveAspectRatio="none" className="absolute inset-0 w-full h-full pointer-events-none">
              <line x1="0" y1="70" x2="100" y2="70" stroke="rgba(255,255,255,0.4)" strokeWidth="0.7" />
              <circle cx="50" cy="70" r="13" fill="none" stroke="rgba(255,255,255,0.4)" strokeWidth="0.7" />
              <rect x="20" y="0" width="60" height="21" fill="none" stroke="rgba(255,255,255,0.4)" strokeWidth="0.7" />
              <rect x="36" y="0" width="28" height="8" fill="none" stroke="rgba(255,255,255,0.4)" strokeWidth="0.7" />
              <rect x="20" y="119" width="60" height="21" fill="none" stroke="rgba(255,255,255,0.4)" strokeWidth="0.7" />
              <rect x="36" y="132" width="28" height="8" fill="none" stroke="rgba(255,255,255,0.4)" strokeWidth="0.7" />
            </svg>

            {local.slots.map((slot, idx) => {
              const p = slot.player_id ? squadMap[slot.player_id] : null;
              const surname = p ? p.name.split(' ').slice(-1)[0] : 'Empty';
              const isSel = idx === selectedSlot;
              const outOfPosGk =
                p && ((idx === 0 && p.position !== 'GK') || (idx !== 0 && p.position === 'GK'));
              const unavailable = p && (p.injured_days > 0 || (p.suspended_matches ?? 0) > 0);
              const oopLabels =
                pitchPhase === 'out' && local.oop_formation_name
                  ? FORMATION_SLOT_LABELS[local.oop_formation_name]
                  : undefined;
              const slotBadgeLabel = oopLabels?.[idx] || slot.label;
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
                  className="absolute -translate-x-1/2 -translate-y-1/2 flex flex-col items-center cursor-pointer group select-none transition-all duration-200"
                >
                  <div
                    style={{
                      backgroundColor: idx === 0 ? '#c48b22' : clubColors.primary,
                      color: idx === 0 ? '#ffffff' : contrastInkForHex(clubColors.primary),
                    }}
                    className={`w-10 h-10 rounded-full flex items-center justify-center font-display font-bold text-base border-2 shadow-md relative ${
                      unavailable
                        ? 'border-[#d95355]'
                        : outOfPosGk
                        ? 'border-[#f0c766]'
                        : isSel
                        ? 'border-[#e8c664] scale-110'
                        : 'border-white/95 group-hover:scale-105'
                    }`}
                  >
                    {p ? p.shirt_number : slotBadgeLabel}
                    {unavailable && (
                      <span
                        title={
                          p && p.injured_days > 0
                            ? `Injured (${p.injured_days}d) — will be auto-replaced on kickoff`
                            : `Suspended (${p?.suspended_matches}m) — will be auto-replaced on kickoff`
                        }
                        className="absolute -top-1 -right-1 w-4 h-4 rounded-full bg-[#d95355] text-white text-[9px] font-sans font-bold flex items-center justify-center border border-[#0e1014]"
                      >
                        !
                      </span>
                    )}
                    {!unavailable && outOfPosGk && (
                      <span
                        title="Out-of-position goalkeeper assignment!"
                        className="absolute -top-1 -right-1 w-4 h-4 rounded-full bg-[#d4a238] text-[#0e1014] text-[9px] font-sans font-bold flex items-center justify-center border border-[#0e1014]"
                      >
                        !
                      </span>
                    )}
                  </div>
                  <div className="mt-1 px-2 py-0.5 bg-[#0e1014]/92 border border-[#3b4252] rounded-[2px] text-[11px] font-bold text-white whitespace-nowrap leading-none">
                    {surname}
                  </div>
                  <div className="text-[10px] font-mono-num text-[#e2e7f0] bg-black/70 px-1.5 leading-tight mt-0.5 rounded-[2px]">
                    {slotBadgeLabel}
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      </section>

      {/* Center: Slot Role Inspector + Draggable Squad Selector */}
      <section className="col-span-4 flex flex-col gap-3 min-h-0">
        {curSlot && (
          <div className="ofm-panel overflow-hidden shrink-0">
            <div className="ofm-panel-head">
              <span className="text-white">
                Slot: {curSlot.label} ({curSlot.position})
              </span>
              <span className="normal-case tracking-normal text-[#9da4b0]">
                {curSlot.player_id && squadMap[curSlot.player_id]
                  ? squadMap[curSlot.player_id].name
                  : 'Unassigned'}
              </span>
            </div>
            <div className="p-3 space-y-2">
              <label className="block text-[10px] font-bold uppercase tracking-[0.08em] text-[#7c8494]">
                Assigned Role
              </label>
              <select
                value={curSlot.role}
                onChange={(e) => updateSlotRole(selectedSlot, e.target.value)}
                className="ofm-select w-full font-semibold"
              >
                {roles
                  .filter((r) => {
                    const isGkRole = r.id === 'Goalkeeper' || r.id === 'SweeperKeeper';
                    return curSlot.slot_index === 0 || curSlot.position === 'GK' ? isGkRole : !isGkRole;
                  })
                  .map((r) => (
                    <option key={r.id} value={r.id}>{r.label}</option>
                  ))}
              </select>
              <p className="text-[11px] text-[#9da4b0] leading-relaxed bg-[#0f1115] p-2.5 border border-[#262a33]">
                {ROLE_HINTS[curSlot.role] || 'Tactical role modifier active during live spatial simulation.'}
              </p>
            </div>
          </div>
        )}

        <div className="ofm-panel flex-1 min-h-0 flex flex-col overflow-hidden">
          <div className="ofm-panel-head">
            <span>Squad Pool (Drag or Click to Assign)</span>
            <span className="font-mono-num text-[#666e7d]">{squad.length}</span>
          </div>
          <div className="flex-1 overflow-y-auto divide-y divide-[#1d2028]">
            {squad.map((p) => {
              const inXI = assignedIds.has(p.id);
              const injured = p.injured_days > 0;
              const suspended = (p.suspended_matches ?? 0) > 0;
              const ineligible = injured || suspended;
              return (
                <div
                  key={p.id}
                  draggable={!ineligible}
                  onDragStart={() => {
                    if (ineligible) return;
                    setDragPlayerId(p.id);
                    setDragFromSlot(null);
                  }}
                  onClick={() => assignPlayerToSlot(selectedSlot, p.id, null)}
                  className={`px-3.5 py-2.5 flex items-center justify-between text-[13px] ${
                    ineligible
                      ? 'opacity-65 bg-[#1b1416] text-[#c5a8aa] cursor-not-allowed'
                      : inXI
                      ? 'bg-[#182720] text-white cursor-grab active:cursor-grabbing'
                      : 'hover:bg-[#1e232d] text-[#d5dce6] cursor-grab active:cursor-grabbing'
                  }`}
                >
                  <div className="flex items-center gap-2.5 min-w-0">
                    <span className={`px-2 py-0.5 border text-[11px] font-bold rounded-[2px] ${posBadgeClass(p.position)}`}>
                      {p.position}
                    </span>
                    <span className="font-semibold truncate">{p.name}</span>
                    {injured && (
                      <span className="px-1.5 py-0.5 bg-[#331a1c] border border-[#7a2e32] text-[#f09294] text-[10px] font-mono-num font-bold rounded-[2px] shrink-0">
                        INJ {p.injured_days}d
                      </span>
                    )}
                    {suspended && (
                      <span className="px-1.5 py-0.5 bg-[#2c2414] border border-[#7a6028] text-[#f0c766] text-[10px] font-mono-num font-bold rounded-[2px] shrink-0">
                        SUS {p.suspended_matches}m
                      </span>
                    )}
                  </div>
                  <div className="flex items-center gap-3 shrink-0 font-mono-num text-xs">
                    <span className="text-[#9aa3b2]">CA {p.current_ability}</span>
                    <span className={p.condition >= 0.8 ? 'text-[#5ce09e]' : 'text-[#e0b248]'}>
                      {Math.round(p.condition * 100)}%
                    </span>
                    {inXI && <Check className="w-4 h-4 text-[#5ce09e]" />}
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      </section>

      {/* Right: Team Instructions, Opposition & Set Pieces */}
      <section className="col-span-3 ofm-panel flex flex-col min-h-0 overflow-hidden">
        <div className="ofm-panel-head">
          <span>Tactical Instructions</span>
        </div>
        <div className="flex-1 overflow-y-auto p-3.5 space-y-3.5">
          {renderSegmented('Mentality', MENTALITIES, local.instructions.mentality, (v) =>
            updateInstruction('mentality', v)
          )}
          {renderSegmented('Defensive Line', DEF_LINES, local.instructions.defensive_line, (v) =>
            updateInstruction('defensive_line', v)
          )}
          {renderSegmented('Pressing', PRESSINGS, local.instructions.pressing_intensity, (v) =>
            updateInstruction('pressing_intensity', v)
          )}
          {renderSegmented('Width', WIDTHS, local.instructions.playing_width, (v) =>
            updateInstruction('playing_width', v)
          )}
          {renderSegmented('Directness', DIRECTNESS, local.instructions.passing_directness, (v) =>
            updateInstruction('passing_directness', v)
          )}
          {renderSegmented('Tempo', TEMPOS, local.instructions.tempo, (v) => updateInstruction('tempo', v))}

          <div className="pt-2.5 border-t border-[#262a33] space-y-2">
            {(
              [
                ['counter_attack', 'Counter-Attack on Transitions'],
                ['play_out_from_back', 'Play Out From the Back'],
                ['offside_trap', 'Use High Offside Trap'],
              ] as const
            ).map(([k, lbl]) => (
              <label key={k} className="flex items-center justify-between text-xs text-[#d8dce3] cursor-pointer">
                <span>{lbl}</span>
                <input
                  type="checkbox"
                  checked={local.instructions[k]}
                  onChange={(e) => updateInstruction(k, e.target.checked)}
                  className="w-3.5 h-3.5"
                />
              </label>
            ))}
          </div>

          <div className="pt-2.5 border-t border-[#262a33] space-y-2">
            <div className="text-[10px] font-bold uppercase tracking-[0.09em] text-[#d4a238]">
              Opposition Instructions
            </div>
            {(
              [
                ['tight_mark_strikers', 'Tight-Mark Opposing Strikers'],
                ['press_playmakers', 'Trigger Press on Playmakers'],
                ['show_onto_weaker_foot', 'Show Wingers Onto Weaker Foot'],
              ] as const
            ).map(([k, lbl]) => (
              <label key={k} className="flex items-center justify-between text-xs text-[#d8dce3] cursor-pointer">
                <span>{lbl}</span>
                <input
                  type="checkbox"
                  checked={oppIns[k]}
                  onChange={(e) => updateOppInstruction(k, e.target.checked)}
                  className="w-3.5 h-3.5"
                />
              </label>
            ))}
          </div>

          <div className="pt-2.5 border-t border-[#262a33] space-y-2">
            <div className="text-[10px] font-bold uppercase tracking-[0.09em] text-[#9da4b0]">
              Set-Piece Routines
            </div>
            <div>
              <label className="block text-[10px] uppercase tracking-[0.07em] text-[#666e7d] mb-1">
                Attacking Corners
              </label>
              <select
                value={setPieces.attacking_corners}
                onChange={(e) => updateSetPiece('attacking_corners', e.target.value)}
                className="ofm-select w-full"
              >
                <option value="Mixed">Mixed Delivery</option>
                <option value="NearPost">Whip to Near Post</option>
                <option value="FarPost">Loft to Far Post</option>
                <option value="ShortCorner">Short Corner Routine</option>
              </select>
            </div>
            <div>
              <label className="block text-[10px] uppercase tracking-[0.07em] text-[#666e7d] mb-1">
                Attacking Free Kicks
              </label>
              <select
                value={setPieces.attacking_free_kicks}
                onChange={(e) => updateSetPiece('attacking_free_kicks', e.target.value)}
                className="ofm-select w-full"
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
