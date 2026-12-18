import React, { useMemo, useState } from 'react';
import { Search } from 'lucide-react';
import { abilityToStars, formatMoney, posBadgeClass } from '../api';
import type { SquadPlayerRow } from '../types';

interface SquadViewProps {
  clubName: string;
  players: SquadPlayerRow[];
  onSelectPlayer: (playerId: string) => void;
}

type SortKey =
  | 'shirt_number'
  | 'name'
  | 'position'
  | 'age'
  | 'current_ability'
  | 'condition'
  | 'weekly_wage'
  | 'market_value'
  | 'appearances'
  | 'goals'
  | 'avg_rating';

const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' });
const POS_GROUPS: Record<string, string[]> = {
  ALL: [],
  GK: ['GK'],
  DEF: ['LB', 'CB', 'RB', 'LWB', 'RWB'],
  MID: ['DM', 'CM', 'LM', 'RM', 'AM'],
  FWD: ['LW', 'RW', 'ST'],
};

export const SquadView: React.FC<SquadViewProps> = ({ clubName, players, onSelectPlayer }) => {
  const [search, setSearch] = useState('');
  const [group, setGroup] = useState<string>('ALL');
  const [sortKey, setSortKey] = useState<SortKey>('current_ability');
  const [sortDir, setSortDir] = useState<'ascending' | 'descending'>('descending');
  const [statusMsg, setStatusMsg] = useState('');

  const handleSort = (key: SortKey, label: string) => {
    const nextDir = sortKey === key && sortDir === 'ascending' ? 'descending' : 'ascending';
    setSortKey(key);
    setSortDir(nextDir);
    setStatusMsg(`Sorted squad by ${label}, ${nextDir}`);
  };

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    const list = players.filter((p) => {
      if (group !== 'ALL' && !POS_GROUPS[group].includes(p.position)) return false;
      if (q && !p.name.toLowerCase().includes(q) && !p.position.toLowerCase().includes(q)) return false;
      return true;
    });

    const factor = sortDir === 'ascending' ? 1 : -1;
    return [...list].sort((a, b) => {
      if (sortKey === 'current_ability') {
        const aca = a.current_ability ?? Math.round((a.scout_estimate.ability_low + a.scout_estimate.ability_high) / 2);
        const bca = b.current_ability ?? Math.round((b.scout_estimate.ability_low + b.scout_estimate.ability_high) / 2);
        return factor * (aca - bca);
      }
      const av = a[sortKey];
      const bv = b[sortKey];
      if (typeof av === 'number' && typeof bv === 'number') {
        return factor * (av - bv);
      }
      return factor * collator.compare(String(av), String(bv));
    });
  }, [players, search, group, sortKey, sortDir]);

  const availableCount = useMemo(
    () => players.filter((p) => p.injured_days === 0 && (p.suspended_matches ?? 0) === 0).length,
    [players]
  );

  const sortHeader = (key: SortKey, label: string, alignRight = false) => (
    <th scope="col" className="sortable-th" aria-sort={sortKey === key ? sortDir : undefined}>
      <button
        type="button"
        aria-description="Sortable"
        onClick={() => handleSort(key, label)}
        className={alignRight ? 'justify-end' : 'justify-start'}
      >
        {label}
      </button>
    </th>
  );

  return (
    <div className="h-full flex flex-col gap-2.5">
      <div className="sr-only-status" role="status">
        {statusMsg}
      </div>

      {/* Filter Toolbar */}
      <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-2.5 ofm-panel">
        <div className="flex items-center gap-1.5">
          {Object.keys(POS_GROUPS).map((g) => (
            <button
              key={g}
              type="button"
              onClick={() => setGroup(g)}
              className={`px-3 py-1.5 text-xs font-bold uppercase tracking-[0.06em] border rounded-[3px] transition-colors cursor-pointer ${
                group === g
                  ? 'bg-[#252b37] text-white border-[#525c70]'
                  : 'bg-[#11141a] text-[#9aa3b2] border-[#292e3a] hover:text-white'
              }`}
            >
              {g}
            </button>
          ))}
          <span className="text-xs font-mono-num text-[#848d9e] ml-3">
            {filtered.length} OF {players.length} PLAYERS • {availableCount} AVAILABLE
          </span>
        </div>

        <div className="relative">
          <Search className="w-4 h-4 text-[#848d9e] absolute left-3 top-1/2 -translate-y-1/2" />
          <input
            type="text"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            placeholder="Filter player or position..."
            className="ofm-input pl-9 w-64"
          />
        </div>
      </div>

      {/* Dense Accessible Sortable Data Table */}
      <div
        role="region"
        aria-labelledby="squad-table-caption"
        tabIndex={0}
        className="flex-1 min-h-0 ofm-panel overflow-auto"
      >
        <table className="ofm-table min-w-[920px]">
          <caption id="squad-table-caption" className="sr-only">
            {clubName} First Team Squad
          </caption>
          <thead className="sticky top-0 z-10">
            <tr>
              {sortHeader('shirt_number', '#')}
              {sortHeader('name', 'Player')}
              {sortHeader('position', 'Pos')}
              {sortHeader('age', 'Age', true)}
              {sortHeader('current_ability', 'Ability', true)}
              <th scope="col" className="px-2.5 py-2 text-left">
                Pot. Est.
              </th>
              {sortHeader('condition', 'Cond', true)}
              {sortHeader('weekly_wage', 'Wage/wk', true)}
              {sortHeader('market_value', 'Value', true)}
              {sortHeader('appearances', 'Apps', true)}
              {sortHeader('goals', 'G / A', true)}
              {sortHeader('avg_rating', 'Rating', true)}
            </tr>
          </thead>
          <tbody>
            {filtered.map((p) => {
              const condPct = Math.round(p.condition * 100);
              const approxCa =
                p.current_ability ??
                Math.round((p.scout_estimate.ability_low + p.scout_estimate.ability_high) / 2);
              const stars = abilityToStars(approxCa);
              return (
                <tr key={p.id} onClick={() => onSelectPlayer(p.id)} className="cursor-pointer">
                  <td className="px-3.5 py-2.5 font-mono-num font-bold text-[#9aa3b2]">{p.shirt_number}</td>
                  <td className="px-3 py-2.5">
                    <span className="font-semibold text-white text-[13px]">{p.name}</span>
                    <span className="ml-2 text-xs text-[#848d9e]">{p.nationality}</span>
                    {p.injured_days > 0 && (
                      <span className="ml-2 px-1.5 py-0.5 bg-[#331a1c] border border-[#7a2e32] text-[#f09294] text-[10px] font-mono-num font-bold rounded-[2px]">
                        INJ {p.injured_days}d
                      </span>
                    )}
                    {(p.suspended_matches ?? 0) > 0 && (
                      <span className="ml-1.5 px-1.5 py-0.5 bg-[#2c2414] border border-[#7a6028] text-[#f0c766] text-[10px] font-mono-num font-bold rounded-[2px]">
                        SUS {p.suspended_matches}m
                      </span>
                    )}
                    {p.is_loan && (
                      <span className="ml-1.5 px-1.5 py-0.5 bg-[#192334] border border-[#36517d] text-[#8bc2fa] text-[10px] font-bold uppercase rounded-[2px]">
                        LOAN
                      </span>
                    )}
                    {p.transfer_listed && (
                      <span className="ml-1.5 px-1.5 py-0.5 bg-[#2b2029] border border-[#6e3b5c] text-[#f0a5d8] text-[10px] font-bold uppercase rounded-[2px]">
                        LST
                      </span>
                    )}
                    {!p.transfer_listed && p.loan_listed && (
                      <span className="ml-1.5 px-1.5 py-0.5 bg-[#1c2633] border border-[#3b5a7a] text-[#9ec7f0] text-[10px] font-bold uppercase rounded-[2px]">
                        LOAN LST
                      </span>
                    )}
                  </td>
                  <td className="px-3 py-2.5">
                    <span className={`px-2 py-0.5 border text-xs font-bold rounded-[2px] ${posBadgeClass(p.position)}`}>
                      {p.position}
                    </span>
                  </td>
                  <td className="px-3 py-2.5 text-right font-mono-num text-[#b4bcc9]">{p.age}</td>
                  <td className="px-3 py-2.5 text-right font-mono-num">
                    {p.current_ability !== null ? (
                      <>
                        <span className="font-bold text-white">{p.current_ability}</span>
                        <span className="ml-2 text-xs text-[#e0b248]">{stars.toFixed(1)}★</span>
                      </>
                    ) : (
                      <span className="font-semibold text-[#d8dce3]">
                        {p.scout_estimate.ability_low}–{p.scout_estimate.ability_high}
                      </span>
                    )}
                  </td>
                  <td className="px-3 py-2.5 font-mono-num text-[#9aa3b2]">
                    {p.scout_estimate.potential_low}–{p.scout_estimate.potential_high}
                  </td>
                  <td className="px-3 py-2.5 text-right">
                    <div className="inline-flex items-center gap-2">
                      <div className="w-12 h-2 bg-[#0e1014] border border-[#292e3a] rounded-[2px] overflow-hidden">
                        <div
                          className={`h-full ${
                            condPct >= 80 ? 'bg-[#24ad73]' : condPct >= 60 ? 'bg-[#e0b248]' : 'bg-[#d95355]'
                          }`}
                          style={{ width: `${condPct}%` }}
                        />
                      </div>
                      <span className="w-9 font-mono-num text-[#e2e7f0]">{condPct}%</span>
                    </div>
                  </td>
                  <td className="px-3 py-2.5 text-right font-mono-num text-[#b4bcc9]">{formatMoney(p.weekly_wage)}</td>
                  <td className="px-3 py-2.5 text-right font-mono-num font-bold text-[#5ce09e]">
                    {formatMoney(p.market_value)}
                  </td>
                  <td className="px-3 py-2.5 text-right font-mono-num text-[#b4bcc9]">{p.appearances}</td>
                  <td className="px-3 py-2.5 text-right font-mono-num text-[#b4bcc9]">
                    {p.goals} / {p.assists}
                  </td>
                  <td className="px-3.5 py-2.5 text-right font-mono-num">
                    <span
                      className={`px-2 py-0.5 rounded-[2px] font-bold ${
                        p.avg_rating >= 7.2
                          ? 'bg-[#1c362a] text-[#5ce09e]'
                          : p.avg_rating >= 6.6
                          ? 'bg-[#252b37] text-white'
                          : 'text-[#848d9e]'
                      }`}
                    >
                      {p.avg_rating > 0 ? p.avg_rating.toFixed(2) : '—'}
                    </span>
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
    </div>
  );
};
