import React, { useMemo, useState } from 'react';
import { Search, Star } from 'lucide-react';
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
      const av = a[sortKey];
      const bv = b[sortKey];
      if (typeof av === 'number' && typeof bv === 'number') {
        return factor * (av - bv);
      }
      return factor * collator.compare(String(av), String(bv));
    });
  }, [players, search, group, sortKey, sortDir]);

  const sortHeader = (key: SortKey, label: string, alignRight = false) => (
    <th
      scope="col"
      className="sortable-th"
      aria-sort={sortKey === key ? sortDir : undefined}
    >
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
    <div className="h-full flex flex-col gap-4">
      <div className="sr-only-status" role="status">
        {statusMsg}
      </div>

      {/* Filter Toolbar */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-2">
          {Object.keys(POS_GROUPS).map((g) => (
            <button
              key={g}
              type="button"
              onClick={() => setGroup(g)}
              className={`px-3 py-1.5 rounded-lg text-xs font-bold tracking-wider transition-colors cursor-pointer ${
                group === g
                  ? 'bg-sky-500/20 text-sky-300 border border-sky-400/50'
                  : 'bg-slate-900 text-slate-400 border border-slate-800 hover:text-slate-200'
              }`}
            >
              {g}
            </button>
          ))}
          <span className="text-xs text-slate-500 ml-2 tabular-nums">
            Showing {filtered.length} of {players.length} players
          </span>
        </div>

        <div className="relative">
          <Search className="w-4 h-4 text-slate-500 absolute left-3 top-1/2 -translate-y-1/2" />
          <input
            type="text"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            placeholder="Filter squad by name or position..."
            className="pl-9 pr-3 py-1.5 w-64 rounded-lg bg-slate-900 border border-slate-700/80 text-xs text-slate-100 placeholder:text-slate-500 focus:outline-none focus:border-sky-400"
          />
        </div>
      </div>

      {/* Semantic Accessible Sortable Data Table */}
      <div
        role="region"
        aria-labelledby="squad-table-caption"
        tabIndex={0}
        className="flex-1 min-h-0 fm-card overflow-auto"
      >
        <table className="w-full min-w-[920px] text-xs tabular-nums border-collapse">
          <caption id="squad-table-caption" className="sr-only">
            {clubName} First Team Squad
          </caption>
          <thead className="sticky top-0 z-10 bg-[#0d1422] border-b border-slate-800">
            <tr>
              {sortHeader('shirt_number', '#')}
              {sortHeader('name', 'Player')}
              {sortHeader('position', 'Pos')}
              {sortHeader('age', 'Age', true)}
              {sortHeader('current_ability', 'Ability', true)}
              <th scope="col" className="px-2.5 py-2 text-left text-[11px] font-semibold uppercase tracking-wider text-slate-400">
                Pot. Est.
              </th>
              {sortHeader('condition', 'Cond', true)}
              {sortHeader('weekly_wage', 'Wage/wk', true)}
              {sortHeader('market_value', 'Value', true)}
              {sortHeader('appearances', 'Apps', true)}
              {sortHeader('goals', 'G / A', true)}
              {sortHeader('avg_rating', 'Avg Rat', true)}
            </tr>
          </thead>
          <tbody>
            {filtered.map((p) => {
              const condPct = Math.round(p.condition * 100);
              const stars = abilityToStars(p.current_ability);
              return (
                <tr
                  key={p.id}
                  onClick={() => onSelectPlayer(p.id)}
                  className="border-b border-slate-800/60 hover:bg-slate-800/55 cursor-pointer transition-colors"
                >
                  <td className="px-3 py-2.5 font-bold text-slate-400">{p.shirt_number}</td>
                  <td className="px-2.5 py-2.5">
                    <div className="font-semibold text-slate-100">{p.name}</div>
                    <div className="text-[10px] text-slate-500">{p.nationality}</div>
                  </td>
                  <td className="px-2.5 py-2.5">
                    <span className={`px-2 py-0.5 rounded border text-[10px] font-bold ${posBadgeClass(p.position)}`}>
                      {p.position}
                    </span>
                  </td>
                  <td className="px-2.5 py-2.5 text-right text-slate-300">{p.age}</td>
                  <td className="px-2.5 py-2.5 text-right">
                    <div className="inline-flex items-center gap-1.5">
                      <span className="font-bold text-white">{p.current_ability}</span>
                      <span className="inline-flex items-center text-amber-400 text-[10px]">
                        <Star className="w-3 h-3 fill-amber-400 mr-0.5" />
                        {stars.toFixed(1)}
                      </span>
                    </div>
                  </td>
                  <td className="px-2.5 py-2.5 text-slate-400">
                    {p.scout_estimate.potential_low}–{p.scout_estimate.potential_high}
                  </td>
                  <td className="px-2.5 py-2.5 text-right">
                    <div className="inline-flex items-center gap-2">
                      <div className="w-12 h-1.5 rounded-full bg-slate-800 overflow-hidden">
                        <div
                          className={`h-full ${
                            condPct >= 80 ? 'bg-emerald-400' : condPct >= 60 ? 'bg-amber-400' : 'bg-rose-500'
                          }`}
                          style={{ width: `${condPct}%` }}
                        />
                      </div>
                      <span className="w-8 text-slate-200">{condPct}%</span>
                    </div>
                  </td>
                  <td className="px-2.5 py-2.5 text-right text-slate-300">{formatMoney(p.weekly_wage)}</td>
                  <td className="px-2.5 py-2.5 text-right font-semibold text-emerald-300">
                    {formatMoney(p.market_value)}
                  </td>
                  <td className="px-2.5 py-2.5 text-right text-slate-300">{p.appearances}</td>
                  <td className="px-2.5 py-2.5 text-right text-slate-300">
                    {p.goals} / {p.assists}
                  </td>
                  <td className="px-3 py-2.5 text-right">
                    <span
                      className={`px-2 py-0.5 rounded font-bold ${
                        p.avg_rating >= 7.2
                          ? 'bg-emerald-500/20 text-emerald-300'
                          : p.avg_rating >= 6.6
                          ? 'bg-sky-500/15 text-sky-300'
                          : 'text-slate-500'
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
