import React, { useEffect, useState } from 'react';
import { Play, FolderOpen, Shield, Sparkles, RefreshCw } from 'lucide-react';
import { rpc, formatMoney } from '../api';
import type { ClubSummary, CompetitionInfo, DashboardData, SaveSlot } from '../types';
import { ClubCrest } from '../components/ClubCrest';

interface StartScreenProps {
  onEnterCareer: (dash: DashboardData) => void;
}

export const StartScreen: React.FC<StartScreenProps> = ({ onEnterCareer }) => {
  const [clubs, setClubs] = useState<ClubSummary[]>([]);
  const [competitions, setCompetitions] = useState<CompetitionInfo[]>([]);
  const [selectedLeague, setSelectedLeague] = useState<string>('');
  const [saves, setSaves] = useState<SaveSlot[]>([]);
  const [selectedClub, setSelectedClub] = useState<string>('');
  const [seed, setSeed] = useState<string>('20260808');
  const [engineVersion, setEngineVersion] = useState<string>('');
  const [error, setError] = useState<string>('');
  const [loading, setLoading] = useState<boolean>(true);

  const loadData = async () => {
    setLoading(true);
    setError('');
    try {
      const ping = await rpc<{ status: string; version: string }>('ping');
      setEngineVersion(ping.version);
      const pack = await rpc<{ clubs: ClubSummary[]; competitions?: CompetitionInfo[] }>('list_clubs_in_pack', {
        pack_id: 'default_world',
      });
      setClubs(pack.clubs);
      const comps = pack.competitions || [];
      setCompetitions(comps);
      const firstLeague = comps[0]?.id || pack.clubs[0]?.league_id || '';
      setSelectedLeague((prev) => prev || firstLeague);
      if (pack.clubs.length > 0 && !selectedClub) {
        const firstInLeague = pack.clubs.find((c) => !firstLeague || c.league_id === firstLeague) || pack.clubs[0];
        setSelectedClub(firstInLeague.id);
      }
      const sv = await rpc<{ saves: SaveSlot[] }>('list_saves');
      setSaves(sv.saves);
    } catch (e: any) {
      setError(e?.message || 'Unable to connect to Rust ofm-bridge on 127.0.0.1:47890');
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    loadData();
  }, []);

  const handleStart = async () => {
    if (!selectedClub) return;
    setError('');
    try {
      const numSeed = parseInt(seed, 10) || 20260808;
      const dash = await rpc<DashboardData>('new_career', {
        pack_id: 'default_world',
        club_id: selectedClub,
        seed: numSeed,
      });
      onEnterCareer(dash);
    } catch (e: any) {
      setError(e?.message || 'Failed to start career');
    }
  };

  const handleLoadSave = async (slot: string) => {
    setError('');
    try {
      const dash = await rpc<DashboardData>('load_career', { slot_name: slot });
      onEnterCareer(dash);
    } catch (e: any) {
      setError(e?.message || 'Failed to load save');
    }
  };

  const visibleClubs = selectedLeague
    ? clubs.filter((c) => c.league_id === selectedLeague)
    : clubs;
  const activeClub = clubs.find((c) => c.id === selectedClub);
  const activeComp = competitions.find((c) => c.id === selectedLeague);

  return (
    <div className="h-full w-full flex flex-col bg-[radial-gradient(ellipse_at_top,_rgba(16,185,129,0.12),_transparent_55%),radial-gradient(ellipse_at_bottom_right,_rgba(56,189,248,0.10),_transparent_50%),#080c14] overflow-hidden">
      {/* Top Hero Header */}
      <header className="px-8 pt-6 pb-4 flex items-center justify-between border-b border-slate-800/80 bg-[#0a101c]/80 backdrop-blur">
        <div className="flex items-center gap-4">
          <div className="w-11 h-11 rounded-xl bg-gradient-to-br from-emerald-500 to-sky-600 flex items-center justify-center shadow-lg shadow-emerald-950/60">
            <Shield className="w-6 h-6 text-white" />
          </div>
          <div>
            <div className="flex items-center gap-3">
              <h1 className="text-2xl font-extrabold tracking-tight text-white">
                OPEN FOOTBALL MANAGER
              </h1>
              <span className="px-2 py-0.5 text-[11px] font-bold uppercase tracking-wider rounded-md bg-emerald-500/15 text-emerald-300 border border-emerald-500/30">
                v{engineVersion || '0.4.0'}
              </span>
            </div>
            <p className="text-xs text-slate-400 mt-0.5">
              2-Tier Football Pyramid • Valoria FA Cup • Deterministic Rust Spatial Simulation & Multi-Season Rollover
            </p>
          </div>
        </div>

        <div className="flex items-center gap-3">
          {engineVersion ? (
            <span className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full text-xs font-medium bg-emerald-500/10 text-emerald-300 border border-emerald-500/25">
              <span className="w-2 h-2 rounded-full bg-emerald-400 animate-pulse" />
              Rust Engine Online
            </span>
          ) : (
            <button
              type="button"
              onClick={loadData}
              className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-semibold bg-amber-500/15 text-amber-300 border border-amber-500/30 hover:bg-amber-500/25 cursor-pointer"
            >
              <RefreshCw className="w-3.5 h-3.5" />
              Retry Engine Connection
            </button>
          )}
        </div>
      </header>

      {error && (
        <div className="mx-8 mt-4 px-4 py-3 rounded-lg bg-rose-500/15 border border-rose-500/35 text-rose-200 text-sm">
          {error}
        </div>
      )}

      {/* Main Split Content */}
      <div className="flex-1 min-h-0 px-8 py-6 grid grid-cols-12 gap-6">
        {/* Left: Club Selection Grid */}
        <section className="col-span-8 fm-card flex flex-col min-h-0 overflow-hidden">
          <div className="fm-card-header flex-wrap gap-2">
            <span className="flex items-center gap-2 text-slate-200">
              <Sparkles className="w-4 h-4 text-emerald-400" />
              New Career — {activeComp?.name || 'Valoria Pyramid'} ({visibleClubs.length} Clubs)
            </span>
            {competitions.length > 1 ? (
              <div className="flex items-center gap-1.5 normal-case tracking-normal">
                {competitions.map((comp) => (
                  <button
                    key={comp.id}
                    type="button"
                    onClick={() => {
                      setSelectedLeague(comp.id);
                      const first = clubs.find((c) => c.league_id === comp.id);
                      if (first) setSelectedClub(first.id);
                    }}
                    className={`px-2.5 py-1 rounded-lg text-[11px] font-bold transition-colors cursor-pointer ${
                      selectedLeague === comp.id
                        ? 'bg-emerald-500/20 text-emerald-300 border border-emerald-500/40'
                        : 'bg-slate-900 text-slate-400 border border-slate-800 hover:text-slate-200'
                    }`}
                  >
                    Tier {comp.tier}: {comp.name.replace('Valoria ', '')}
                  </button>
                ))}
              </div>
            ) : (
              <span className="text-slate-400 font-normal normal-case tracking-normal">
                Select a club to take charge
              </span>
            )}
          </div>

          <div className="flex-1 overflow-y-auto p-4 grid grid-cols-2 gap-3">
            {loading && clubs.length === 0 ? (
              <div className="col-span-2 text-center py-12 text-slate-400 text-sm">
                Connecting to Rust simulation engine...
              </div>
            ) : (
              visibleClubs.map((c) => {
                const isSel = c.id === selectedClub;
                return (
                  <button
                    key={c.id}
                    type="button"
                    onClick={() => setSelectedClub(c.id)}
                    className={`text-left p-3.5 rounded-xl border transition-all flex items-center gap-3.5 cursor-pointer ${
                      isSel
                        ? 'bg-slate-800/90 border-sky-400/80 ring-1 ring-sky-400/40 shadow-lg shadow-sky-950/50'
                        : 'bg-slate-900/60 border-slate-800/80 hover:bg-slate-800/60 hover:border-slate-700'
                    }`}
                  >
                    <ClubCrest
                      clubId={c.id}
                      shortName={c.short_name}
                      primary={c.primary_color}
                      secondary={c.secondary_color}
                      size={44}
                    />
                    <div className="min-w-0 flex-1">
                      <div className="flex items-center justify-between gap-2">
                        <span className="font-bold text-sm text-white truncate">{c.name}</span>
                        <span className="text-[11px] font-semibold tabular-nums text-sky-300">
                          {formatMoney(c.transfer_budget)}
                        </span>
                      </div>
                      <div className="text-xs text-slate-400 truncate mt-0.5">
                        {c.board_expectation}
                      </div>
                      <div className="flex items-center gap-3 mt-1.5 text-[11px] text-slate-500 tabular-nums">
                        <span>{c.stadium_name} ({(c.stadium_capacity / 1000).toFixed(1)}k)</span>
                        <span>•</span>
                        <span>Rep {(c.reputation / 100).toFixed(0)}</span>
                      </div>
                    </div>
                  </button>
                );
              })
            )}
          </div>

          {/* Launch Bar */}
          <div className="p-4 border-t border-slate-800/80 bg-[#0b1220] flex items-center justify-between gap-4">
            <div className="flex items-center gap-3">
              <label htmlFor="world-seed" className="text-xs font-semibold uppercase tracking-wider text-slate-400">
                World Seed
              </label>
              <input
                id="world-seed"
                type="text"
                value={seed}
                onChange={(e) => setSeed(e.target.value)}
                className="w-32 px-3 py-1.5 rounded-lg bg-slate-950 border border-slate-700 text-sm tabular-nums text-slate-100 focus:outline-none focus:border-sky-400"
              />
              {activeClub && (
                <span className="text-xs text-slate-400 hidden xl:inline">
                  Selected: <strong className="text-white">{activeClub.name}</strong> ({activeClub.squad_count} players)
                </span>
              )}
            </div>

            <button
              type="button"
              disabled={!selectedClub || !engineVersion}
              onClick={handleStart}
              className="inline-flex items-center gap-2 px-5 py-2.5 rounded-xl bg-emerald-600 hover:bg-emerald-500 disabled:opacity-40 text-white font-bold text-sm shadow-lg shadow-emerald-950/70 transition-colors cursor-pointer"
            >
              <Play className="w-4 h-4 fill-current" />
              Take Charge of Club
            </button>
          </div>
        </section>

        {/* Right: Load Saved Career (SQLite) */}
        <section className="col-span-4 fm-card flex flex-col min-h-0 overflow-hidden">
          <div className="fm-card-header">
            <span className="flex items-center gap-2 text-slate-200">
              <FolderOpen className="w-4 h-4 text-sky-400" />
              Saved Careers (SQLite)
            </span>
            <span className="tabular-nums text-slate-500">{saves.length}</span>
          </div>

          <div className="flex-1 overflow-y-auto p-4 space-y-2.5">
            {saves.length === 0 ? (
              <div className="h-full flex flex-col items-center justify-center text-center px-6 text-slate-500">
                <FolderOpen className="w-10 h-10 mb-3 opacity-30" />
                <p className="text-sm font-medium text-slate-400">No saved careers yet</p>
                <p className="text-xs mt-1">
                  Start a new career on the left and save anytime to your local SQLite database.
                </p>
              </div>
            ) : (
              saves.map((s) => (
                <button
                  key={s.slot_name}
                  type="button"
                  onClick={() => handleLoadSave(s.slot_name)}
                  className="w-full text-left p-3.5 rounded-xl bg-slate-900/70 hover:bg-slate-800/80 border border-slate-800 hover:border-sky-500/50 transition-all cursor-pointer"
                >
                  <div className="flex items-center justify-between">
                    <span className="font-bold text-sm text-white">{s.user_club_name}</span>
                    <span className="text-[11px] font-semibold px-2 py-0.5 rounded bg-sky-500/15 text-sky-300 tabular-nums">
                      MD {s.current_matchday}
                    </span>
                  </div>
                  <div className="text-xs text-slate-400 mt-1 flex items-center justify-between tabular-nums">
                    <span>Slot: {s.slot_name}</span>
                    <span>{s.current_date}</span>
                  </div>
                </button>
              ))
            )}
          </div>
        </section>
      </div>
    </div>
  );
};
