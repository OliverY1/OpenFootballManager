import React, { useEffect, useState } from 'react';
import { Play, FolderOpen, RefreshCw, Database, HardDrive, Cloud, Settings, User, Pencil, Trash2 } from 'lucide-react';
import { getBridgePort, rpc, formatMoney } from '../api';
import type { CloudSaveSlot, CloudStatus, ClubSummary, CompetitionInfo, DashboardData, SaveSlot, UserPrefs } from '../types';
import { cloudErrorMessage, isSignedOutError } from '../cloudErrors';
import { ClubCrest } from '../components/ClubCrest';
import { GoogleDriveConnectCard } from '../components/GoogleDriveConnectCard';

interface PackReport {
  dir_name: string;
  pack_id: string;
  pack_name: string;
  version: string;
  author: string;
  valid: boolean;
  clubs_count: number;
  players_count: number;
  errors: string[];
  warnings: string[];
}

interface StartScreenProps {
  prefs: UserPrefs;
  cloudStatus: CloudStatus | null;
  bridgeEpoch?: number;
  onCloudStatusChange: (next: CloudStatus) => void;
  onOpenPreferences: () => void;
  onEnterCareer: (dash: DashboardData, packId?: string, slotName?: string) => void;
}

export const StartScreen: React.FC<StartScreenProps> = ({
  prefs,
  cloudStatus,
  bridgeEpoch = 0,
  onCloudStatusChange,
  onOpenPreferences,
  onEnterCareer,
}) => {
  const [packs, setPacks] = useState<PackReport[]>([]);
  const [selectedPack, setSelectedPack] = useState<string>('default_world');
  const [clubs, setClubs] = useState<ClubSummary[]>([]);
  const [competitions, setCompetitions] = useState<CompetitionInfo[]>([]);
  const [selectedLeague, setSelectedLeague] = useState<string>('');
  const [saves, setSaves] = useState<SaveSlot[]>([]);
  const [renamingSlot, setRenamingSlot] = useState<string | null>(null);
  const [renameValue, setRenameValue] = useState<string>('');
  const [saveActionError, setSaveActionError] = useState<string>('');
  const [saveSource, setSaveSource] = useState<'local' | 'gdrive'>(prefs.defaultSaveStorage);
  const [cloudSaves, setCloudSaves] = useState<CloudSaveSlot[]>([]);
  const [cloudLoading, setCloudLoading] = useState<boolean>(false);
  const [cloudError, setCloudError] = useState<string>('');
  const [selectedClub, setSelectedClub] = useState<string>('');
  const [seed, setSeed] = useState<string>('20260808');
  const [engineVersion, setEngineVersion] = useState<string>('');
  const [error, setError] = useState<string>('');
  const [loading, setLoading] = useState<boolean>(true);
  const [launching, setLaunching] = useState<boolean>(false);

  const loadPackClubs = async (packId: string) => {
    const pack = await rpc<{ clubs: ClubSummary[]; competitions?: CompetitionInfo[] }>('list_clubs_in_pack', {
      pack_id: packId,
    });
    setClubs(pack.clubs);
    const comps = pack.competitions || [];
    setCompetitions(comps);
    const firstLeague = comps[0]?.id || pack.clubs[0]?.league_id || '';
    setSelectedLeague(firstLeague);
    if (pack.clubs.length > 0) {
      const firstInLeague = pack.clubs.find((c) => !firstLeague || c.league_id === firstLeague) || pack.clubs[0];
      setSelectedClub(firstInLeague.id);
    }
  };

  const loadData = async () => {
    setLoading(true);
    setError('');
    try {
      const ping = await rpc<{ status: string; version: string }>('ping');
      setEngineVersion(ping.version);
      const pk = await rpc<{ packs: PackReport[] }>('list_data_packs');
      setPacks(pk.packs || []);
      const validDefault = pk.packs?.find((p) => p.dir_name === selectedPack && p.valid)?.dir_name
        || pk.packs?.find((p) => p.valid)?.dir_name
        || 'default_world';
      setSelectedPack(validDefault);
      await loadPackClubs(validDefault);
      const sv = await rpc<{ saves: SaveSlot[] }>('list_saves');
      setSaves(sv.saves);
      if (window.ofmCloud) {
        window.ofmCloud
          .getStatus()
          .then((st) => {
            onCloudStatusChange(st);
          })
          .catch(() => {});
      }
    } catch (e: any) {
      setError(e?.message || `Unable to connect to Rust ofm-bridge on 127.0.0.1:${getBridgePort()}`);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    loadData();
  }, [bridgeEpoch]);

  useEffect(() => {
    setSaveSource(prefs.defaultSaveStorage);
  }, [prefs.defaultSaveStorage]);

  useEffect(() => {
    if (cloudStatus?.connected && window.ofmCloud) {
      fetchCloudSaves();
    } else {
      // Keep any error: it explains why the connection was dropped.
      setCloudSaves([]);
    }
  }, [cloudStatus?.connected, cloudStatus?.mode, cloudStatus?.folderPath, cloudStatus?.email]);

  const handleStart = async () => {
    if (!selectedClub || launching) return;
    setLaunching(true);
    setError('');
    try {
      const parsed = Number.parseInt(seed.trim(), 10);
      const numSeed = Number.isFinite(parsed) && parsed >= 0 ? parsed : 20260808;
      const dash = await rpc<DashboardData>('new_career', {
        pack_id: selectedPack,
        club_id: selectedClub,
        seed: numSeed,
        manager_name: prefs.managerName || 'Alex Vance',
        manager_nationality: prefs.managerNationality || 'Valoria',
        preferred_formation: prefs.preferredFormation || '4-3-3',
      });
      onEnterCareer(dash, selectedPack);
    } catch (e: any) {
      setError(e?.message || 'Failed to start career');
      setLaunching(false);
    }
  };

  const handleLoadSave = async (slot: string) => {
    if (launching) return;
    setLaunching(true);
    setError('');
    try {
      const dash = await rpc<DashboardData>('load_career', { slot_name: slot });
      onEnterCareer(dash, undefined, slot);
    } catch (e: any) {
      setError(e?.message || 'Failed to load save');
      setLaunching(false);
    }
  };

  const handleDeleteSave = async (slot: string) => {
    if (launching) return;
    if (!window.confirm(`Delete the local save "${slot}"? This cannot be undone.`)) return;
    setSaveActionError('');
    try {
      const res = await rpc<{ deleted: boolean; saves: SaveSlot[] }>('delete_save', { slot_name: slot });
      setSaves(res.saves);
      if (renamingSlot === slot) setRenamingSlot(null);
    } catch (e: any) {
      setSaveActionError(e?.message || 'Unable to delete save');
    }
  };

  const startRename = (slot: string) => {
    setRenamingSlot(slot);
    setRenameValue(slot);
    setSaveActionError('');
  };

  const submitRename = async () => {
    if (!renamingSlot) return;
    const next = renameValue.trim();
    if (!next) {
      setSaveActionError('Save name cannot be blank.');
      return;
    }
    if (next.length > 40) {
      setSaveActionError('Save name must be 40 characters or fewer.');
      return;
    }
    if (next === renamingSlot) {
      setRenamingSlot(null);
      return;
    }
    setSaveActionError('');
    try {
      const res = await rpc<{ renamed: boolean; slot_name: string; saves: SaveSlot[] }>('rename_save', {
        old_slot_name: renamingSlot,
        new_slot_name: next,
      });
      setSaves(res.saves);
      setRenamingSlot(null);
    } catch (e: any) {
      setSaveActionError(e?.message || 'Unable to rename save');
    }
  };

  /** Lists Drive saves; problems show inside the Google Drive panel instead of disappearing. */
  const fetchCloudSaves = async () => {
    if (!window.ofmCloud) return;
    setCloudLoading(true);
    setCloudError('');
    try {
      setCloudSaves(await window.ofmCloud.listSaves());
    } catch (e) {
      setCloudSaves([]);
      setCloudError(cloudErrorMessage(e, 'Could not list your Google Drive saves.'));
      if (isSignedOutError(e)) {
        try {
          onCloudStatusChange(await window.ofmCloud.getStatus());
        } catch {
          // keep the current status
        }
      }
    } finally {
      setCloudLoading(false);
    }
  };

  const refreshCloudSaves = async () => {
    if (!window.ofmCloud) return;
    try {
      const st = await window.ofmCloud.getStatus();
      onCloudStatusChange(st);
      if (!st.connected) {
        setCloudSaves([]);
        return;
      }
    } catch {
      // fall through and try listing anyway
    }
    await fetchCloudSaves();
  };

  const handleDisconnectDrive = async () => {
    if (!window.ofmCloud) return;
    const st = await window.ofmCloud.disconnect();
    onCloudStatusChange(st);
    setCloudSaves([]);
    setCloudError('');
  };

  const handleLoadCloudSave = async (cs: CloudSaveSlot) => {
    if (!window.ofmCloud || launching) return;
    setLaunching(true);
    setError('');
    setCloudError('');
    try {
      let dl = await window.ofmCloud.downloadSave({
        fileId: cs.id,
        slotName: cs.slot_name,
        cloudModified: cs.modified_time,
      });
      if (dl.conflict) {
        const fmt = (iso: string) => new Date(iso).toLocaleString();
        const replace = window.confirm(
          `Your local save "${dl.slot_name}" is newer than the Google Drive copy.\n\n` +
            `This computer: ${fmt(dl.local_modified)}\nGoogle Drive: ${fmt(dl.cloud_modified)}\n\n` +
            'Load the older Google Drive copy anyway? Your local save is kept as a backup (.bak1).\n\n' +
            'Choose Cancel to keep playing your local save (Local tab).'
        );
        if (!replace) {
          setLaunching(false);
          return;
        }
        dl = await window.ofmCloud.downloadSave({
          fileId: cs.id,
          slotName: cs.slot_name,
          cloudModified: cs.modified_time,
          overwrite: true,
        });
      }
      const dash = await rpc<DashboardData>('load_career', { slot_name: dl.slot_name });
      onEnterCareer(dash, undefined, dl.slot_name);
    } catch (e) {
      setCloudError(cloudErrorMessage(e, 'Could not download and load this Google Drive save.'));
      if (isSignedOutError(e)) {
        try {
          onCloudStatusChange(await window.ofmCloud.getStatus());
        } catch {
          // keep the current status
        }
      }
      setLaunching(false);
    }
  };

  const visibleClubs = selectedLeague
    ? clubs.filter((c) => c.league_id === selectedLeague)
    : clubs;
  const activeClub = clubs.find((c) => c.id === selectedClub);
  const activeComp = competitions.find((c) => c.id === selectedLeague);

  return (
    <div className="h-full w-full flex flex-col bg-[#0e1014] text-[#f3f5f8] overflow-hidden">
      {/* Top Masthead */}
      <header className="h-15 px-6 flex items-center justify-between border-b border-[#232830] bg-[#13161b] shrink-0">
        <div className="flex items-center gap-3.5">
          <img
            src="./logo.png"
            alt="Open Football Manager logo"
            className="w-10 h-10 rounded-[3px] border border-[#323946] shrink-0"
          />
          <div className="flex items-baseline gap-2.5">
            <h1 className="font-display text-2xl font-bold tracking-[0.04em] uppercase text-white leading-none">
              Open Football Manager
            </h1>
            <span className="font-mono-num text-xs text-[#7c8594]">v{engineVersion || '1.0.0'}</span>
          </div>
        </div>

        <div className="flex items-center gap-2.5">
          <button
            type="button"
            onClick={onOpenPreferences}
            title="Edit Manager Name & Default Save Storage"
            className="ofm-btn py-1.5 px-3 text-xs"
          >
            <User className="w-3.5 h-3.5 text-[#5ce09e]" />
            <span className="font-bold text-white max-w-[140px] truncate">{prefs.managerName || 'Manager'}</span>
            <span className="text-[#4b5568]">|</span>
            {prefs.defaultSaveStorage === 'gdrive' ? (
              <span className="inline-flex items-center gap-1 text-[#6baee8]">
                <Cloud className="w-3.5 h-3.5" />
                Drive
              </span>
            ) : (
              <span className="inline-flex items-center gap-1 text-[#b4bcc9]">
                <HardDrive className="w-3.5 h-3.5" />
                Local
              </span>
            )}
            <Settings className="w-3.5 h-3.5 text-[#848d9e] ml-0.5" />
          </button>

          {packs.length > 0 && (
            <div className="flex items-center gap-2 px-2.5 py-1 bg-[#181c24] border border-[#292e3a] rounded-[4px] text-xs">
              <Database className="w-3.5 h-3.5 text-[#5ce09e]" />
              <select
                value={selectedPack}
                onChange={(e) => {
                  const next = e.target.value;
                  setSelectedPack(next);
                  loadPackClubs(next).catch((err) => setError(err?.message || 'Pack load failed'));
                }}
                className="bg-transparent text-[#eceef2] font-semibold outline-none cursor-pointer"
                title="Select installed world database pack from data/"
              >
                {packs.map((p) => (
                  <option key={p.dir_name} value={p.dir_name} className="bg-[#14171f]" disabled={!p.valid}>
                    {p.pack_name} ({p.clubs_count} clubs, {p.players_count} players){p.valid ? '' : ' [INVALID]'}
                  </option>
                ))}
              </select>
            </div>
          )}
          {!engineVersion && (
            <button type="button" onClick={loadData} className="ofm-btn">
              <RefreshCw className="w-4 h-4" />
              Reconnect Engine
            </button>
          )}
        </div>
      </header>

      {error && (
        <div className="px-6 py-3 bg-[#2e1719] border-b border-[#7a2e32] text-[#f6b8ba] text-sm">
          {error}
        </div>
      )}

      {/* Main Split */}
      <div className="flex-1 min-h-0 grid grid-cols-12 gap-4 p-4">
        {/* Left: Division Selector + Readable Club Ledger */}
        <section className="col-span-7 ofm-panel flex flex-col min-h-0 overflow-hidden">
          <div className="flex items-center justify-between px-4 bg-[#1c2029] border-b border-[#292e3a] shrink-0">
            <div className="flex items-center gap-1">
              {competitions.length > 0 ? (
                competitions.map((comp) => {
                  const active = selectedLeague === comp.id;
                  return (
                    <button
                      key={comp.id}
                      type="button"
                      onClick={() => {
                        setSelectedLeague(comp.id);
                        const first = clubs.find((c) => c.league_id === comp.id);
                        if (first) setSelectedClub(first.id);
                      }}
                      className={`px-4 py-3 text-xs font-bold uppercase tracking-[0.06em] border-b-2 transition-colors cursor-pointer ${
                        active
                          ? 'border-[#24ad73] text-white bg-[#232833]'
                          : 'border-transparent text-[#848d9e] hover:text-[#e2e7f0]'
                      }`}
                    >
                      Tier {comp.tier}: {comp.name}
                    </button>
                  );
                })
              ) : (
                <div className="py-3 text-xs font-bold uppercase tracking-[0.06em] text-white">Club Selection</div>
              )}
            </div>
            <span className="font-mono-num text-xs text-[#848d9e]">{visibleClubs.length} CLUBS</span>
          </div>

          <div className="flex-1 min-h-0 overflow-y-auto">
            {loading && clubs.length === 0 ? (
              <div className="p-8 text-sm text-[#848d9e]">Connecting to local simulation engine...</div>
            ) : (
              <table className="ofm-table">
                <thead className="sticky top-0 z-10">
                  <tr>
                    <th scope="col" className="py-2.5 px-4 text-left">Club</th>
                    <th scope="col" className="py-2.5 px-3 text-left">Board Expectation</th>
                    <th scope="col" className="py-2.5 px-3 text-left">Stadium</th>
                    <th scope="col" className="py-2.5 px-3 text-right">Rep</th>
                    <th scope="col" className="py-2.5 px-4 text-right">Transfer Budget</th>
                  </tr>
                </thead>
                <tbody>
                  {visibleClubs.map((c) => {
                    const isSel = c.id === selectedClub;
                    return (
                      <tr
                        key={c.id}
                        onClick={() => setSelectedClub(c.id)}
                        className="cursor-pointer"
                        style={
                          isSel
                            ? {
                                backgroundColor: '#1d222b',
                                boxShadow: `inset 3px 0 0 0 ${c.primary_color}`,
                              }
                            : undefined
                        }
                      >
                        <td className="py-2.5 px-4">
                          <div className="flex items-center gap-3">
                            <ClubCrest
                              clubId={c.id}
                              shortName={c.short_name}
                              primary={c.primary_color}
                              secondary={c.secondary_color}
                              size={28}
                            />
                            <span className={`text-[13px] font-semibold ${isSel ? 'text-white' : 'text-[#e2e7f0]'}`}>
                              {c.name}
                            </span>
                          </div>
                        </td>
                        <td className="py-2.5 px-3 text-[#b4bcc9]">{c.board_expectation}</td>
                        <td className="py-2.5 px-3 text-[#9aa3b2]">
                          {c.stadium_name}{' '}
                          <span className="font-mono-num text-xs text-[#848d9e]">
                            ({(c.stadium_capacity / 1000).toFixed(1)}k)
                          </span>
                        </td>
                        <td className="py-2.5 px-3 text-right font-mono-num font-semibold text-[#d5dce6]">
                          {(c.reputation / 100).toFixed(0)}
                        </td>
                        <td className="py-2.5 px-4 text-right font-mono-num font-bold text-[#5ce09e]">
                          {formatMoney(c.transfer_budget)}
                        </td>
                      </tr>
                    );
                  })}
                </tbody>
              </table>
            )}
          </div>
        </section>

        {/* Right: Club Executive Dossier + Saved Careers */}
        <aside className="col-span-5 flex flex-col gap-4 min-h-0">
          <div className="ofm-panel flex-1 min-h-0 flex flex-col overflow-hidden">
            {activeClub ? (
              <>
                {/* Club Identity Header */}
                <div
                  className="p-5 bg-[#171b22] border-b border-[#232830] flex items-center gap-4 shrink-0"
                  style={{
                    borderTop: `3px solid ${activeClub.primary_color}`,
                  }}
                >
                  <ClubCrest
                    clubId={activeClub.id}
                    shortName={activeClub.short_name}
                    primary={activeClub.primary_color}
                    secondary={activeClub.secondary_color}
                    size={68}
                  />
                  <div className="min-w-0 flex-1">
                    <div className="text-xs font-bold uppercase tracking-[0.09em] text-[#b4bcc9]">
                      {activeComp?.name || 'Valoria Football Pyramid'}
                    </div>
                    <h2 className="font-display text-4xl font-bold uppercase text-white leading-tight mt-0.5 truncate">
                      {activeClub.name}
                    </h2>
                    <div className="text-xs text-[#d5dce6] mt-1">
                      {activeClub.stadium_name} •{' '}
                      <span className="font-mono-num">{activeClub.stadium_capacity.toLocaleString()} seats</span>
                    </div>
                  </div>
                </div>

                <div className="p-5 flex-1 flex flex-col justify-between gap-4 overflow-y-auto">
                  <div className="space-y-4">
                    <div className="grid grid-cols-2 gap-3">
                      <div className="ofm-well p-3.5">
                        <div className="text-[11px] font-bold uppercase tracking-[0.07em] text-[#848d9e]">
                          Transfer Budget
                        </div>
                        <div className="font-mono-num text-xl font-bold text-[#5ce09e] mt-1">
                          {formatMoney(activeClub.transfer_budget)}
                        </div>
                      </div>
                      <div className="ofm-well p-3.5">
                        <div className="text-[11px] font-bold uppercase tracking-[0.07em] text-[#848d9e]">
                          Weekly Wage Cap
                        </div>
                        <div className="font-mono-num text-xl font-bold text-white mt-1">
                          {formatMoney(activeClub.wage_budget_weekly)}
                        </div>
                      </div>
                      <div className="ofm-well p-3.5">
                        <div className="text-[11px] font-bold uppercase tracking-[0.07em] text-[#848d9e]">
                          Registered Squad
                        </div>
                        <div className="font-mono-num text-base font-bold text-[#e2e7f0] mt-1">
                          {activeClub.squad_count} Players
                        </div>
                      </div>
                      <div className="ofm-well p-3.5">
                        <div className="text-[11px] font-bold uppercase tracking-[0.07em] text-[#848d9e]">
                          Club Reputation
                        </div>
                        <div className="font-mono-num text-base font-bold text-[#e0b248] mt-1">
                          {(activeClub.reputation / 100).toFixed(0)} / 100
                        </div>
                      </div>
                    </div>

                    <div className="ofm-well px-4 py-3 flex items-center justify-between">
                      <span className="text-xs font-bold uppercase tracking-[0.07em] text-[#848d9e]">
                        Board Objective
                      </span>
                      <span className="text-sm font-bold text-white">{activeClub.board_expectation}</span>
                    </div>

                    <div className="ofm-well px-4 py-2.5 flex items-center justify-between gap-2 text-xs">
                      <div className="min-w-0">
                        <span className="text-[#848d9e] uppercase tracking-[0.06em] font-bold text-[11px] mr-2">
                          Incoming Boss
                        </span>
                        <span className="text-white font-bold">{prefs.managerName || 'Alex Vance'}</span>
                        <span className="text-[#848d9e] ml-1.5">
                          ({prefs.managerNationality} • {prefs.preferredFormation})
                        </span>
                      </div>
                      <button
                        type="button"
                        onClick={onOpenPreferences}
                        className="text-[11px] text-[#5ce09e] hover:underline cursor-pointer shrink-0 font-semibold"
                      >
                        Edit
                      </button>
                    </div>
                  </div>

                  {/* Seed & Launch */}
                  <div className="pt-4 border-t border-[#292e3a] flex items-center justify-between gap-3">
                    <div className="flex items-center gap-2.5">
                      <label
                        htmlFor="world-seed"
                        className="text-xs font-bold uppercase tracking-[0.07em] text-[#9aa3b2]"
                      >
                        Seed
                      </label>
                      <input
                        id="world-seed"
                        type="text"
                        value={seed}
                        onChange={(e) => setSeed(e.target.value)}
                        className="ofm-input w-32 font-mono-num"
                      />
                    </div>
                    <button
                      type="button"
                      disabled={!selectedClub || !engineVersion || launching}
                      onClick={handleStart}
                      className="ofm-btn-primary py-2.5 px-6 text-sm"
                    >
                      <Play className="w-4 h-4 fill-current" />
                      {launching ? 'Starting...' : 'Take Charge'}
                    </button>
                  </div>
                </div>
              </>
            ) : (
              <div className="p-6 text-sm text-[#848d9e]">Select a club from the list to begin.</div>
            )}
          </div>

          {/* Saved Careers (Local SQLite & Google Drive Cloud) */}
          <div className="ofm-panel h-60 shrink-0 flex flex-col overflow-hidden">
            <div className="ofm-panel-head">
              <span className="inline-flex items-center gap-2">
                <FolderOpen className="w-4 h-4 text-[#b4bcc9]" />
                Saved Careers
              </span>
              <div className="inline-flex border border-[#353b4a] bg-[#11141a] rounded-[3px] overflow-hidden normal-case tracking-normal">
                <button
                  type="button"
                  onClick={() => setSaveSource('local')}
                  className={`px-2.5 py-1 text-[11px] font-bold inline-flex items-center gap-1 cursor-pointer ${
                    saveSource === 'local' ? 'bg-[#252b37] text-white' : 'text-[#848d9e] hover:text-white'
                  }`}
                >
                  <HardDrive className="w-3 h-3" />
                  Local ({saves.length})
                </button>
                <button
                  type="button"
                  onClick={() => {
                    setSaveSource('gdrive');
                    refreshCloudSaves();
                  }}
                  className={`px-2.5 py-1 text-[11px] font-bold inline-flex items-center gap-1 cursor-pointer ${
                    saveSource === 'gdrive' ? 'bg-[#1c2b3d] text-[#6baee8]' : 'text-[#848d9e] hover:text-white'
                  }`}
                >
                  <Cloud className="w-3 h-3" />
                  Google Drive{cloudStatus?.connected ? ` (${cloudSaves.length})` : ''}
                </button>
              </div>
            </div>
            <div className="flex-1 min-h-0 overflow-y-auto">
              {saveSource === 'local' ? (
                saves.length === 0 ? (
                  <div className="h-full flex items-center justify-center px-6 text-center text-sm text-[#848d9e]">
                    No local saves yet. Start a career above and save anytime to local SQLite or Google Drive.
                  </div>
                ) : (
                  <>
                    {saveActionError && (
                      <div className="m-2 p-2 bg-[#291517] border border-[#61272b] rounded-[3px] text-[#f0a5a8] text-xs">
                        {saveActionError}
                      </div>
                    )}
                    <table className="ofm-table table-fixed">
                      <colgroup>
                        <col />
                        <col />
                        <col className="w-[96px]" />
                        <col className="w-[88px]" />
                        <col className="w-[60px]" />
                      </colgroup>
                      <tbody>
                        {saves.map((s) =>
                          renamingSlot === s.slot_name ? (
                            <tr key={s.slot_name}>
                              <td colSpan={5} className="py-2 px-3">
                                <form
                                  className="flex items-center gap-2"
                                  onSubmit={(e) => {
                                    e.preventDefault();
                                    submitRename();
                                  }}
                                >
                                  <input
                                    autoFocus
                                    aria-label={`New name for save ${s.slot_name}`}
                                    value={renameValue}
                                    maxLength={40}
                                    onChange={(e) => setRenameValue(e.target.value)}
                                    onKeyDown={(e) => {
                                      if (e.key === 'Escape') {
                                        e.preventDefault();
                                        setRenamingSlot(null);
                                        setSaveActionError('');
                                      }
                                    }}
                                    className="ofm-input flex-1 min-w-0 font-mono-num text-xs"
                                  />
                                  <button type="submit" className="ofm-btn-primary py-1 px-2.5 text-[11px]">
                                    Rename
                                  </button>
                                  <button
                                    type="button"
                                    onClick={() => {
                                      setRenamingSlot(null);
                                      setSaveActionError('');
                                    }}
                                    className="ofm-btn py-1 px-2.5 text-[11px]"
                                  >
                                    Cancel
                                  </button>
                                </form>
                              </td>
                            </tr>
                          ) : (
                            <tr
                              key={s.slot_name}
                              onClick={() => handleLoadSave(s.slot_name)}
                              className="cursor-pointer"
                            >
                              <td className="py-2.5 px-4 font-bold text-white truncate" title={s.user_club_name}>
                                {s.user_club_name}
                              </td>
                              <td
                                className="py-2.5 px-2 text-[#848d9e] font-mono-num text-xs truncate"
                                title={s.slot_name}
                              >
                                {s.slot_name}
                              </td>
                              <td className="py-2.5 px-2 text-right font-mono-num text-[#b4bcc9] whitespace-nowrap">
                                S{s.season} • MD {s.current_matchday}
                              </td>
                              <td className="py-2.5 px-2 text-right font-mono-num text-[#848d9e] whitespace-nowrap">
                                {s.current_date}
                              </td>
                              <td className="py-2.5 px-2 text-right whitespace-nowrap">
                                <button
                                  type="button"
                                  title={`Rename ${s.slot_name}`}
                                  aria-label={`Rename save ${s.slot_name}`}
                                  onClick={(e) => {
                                    e.stopPropagation();
                                    startRename(s.slot_name);
                                  }}
                                  className="p-1 text-[#848d9e] hover:text-white cursor-pointer"
                                >
                                  <Pencil className="w-3.5 h-3.5" />
                                </button>
                                <button
                                  type="button"
                                  title={`Delete ${s.slot_name}`}
                                  aria-label={`Delete save ${s.slot_name}`}
                                  onClick={(e) => {
                                    e.stopPropagation();
                                    handleDeleteSave(s.slot_name);
                                  }}
                                  className="p-1 text-[#848d9e] hover:text-[#e38688] cursor-pointer"
                                >
                                  <Trash2 className="w-3.5 h-3.5" />
                                </button>
                              </td>
                            </tr>
                          )
                        )}
                      </tbody>
                    </table>
                  </>
                )
              ) : !window.ofmCloud ? (
                <div className="h-full flex items-center justify-center px-6 text-center text-xs text-[#848d9e]">
                  Launch via the Electron desktop app (<span className="font-mono-num ml-1">./scripts/run_game.sh</span>)
                  to connect Google Drive.
                </div>
              ) : !cloudStatus?.connected ? (
                <div className="p-3 space-y-2">
                  {cloudError && (
                    <div className="p-2.5 bg-[#291517] border border-[#61272b] rounded-[3px] text-[#f0a5a8] text-xs leading-relaxed">
                      {cloudError}
                    </div>
                  )}
                  <GoogleDriveConnectCard
                    status={cloudStatus}
                    onStatusChange={(next) => {
                      onCloudStatusChange(next);
                      if (next.connected) setCloudError('');
                    }}
                    compact
                  />
                </div>
              ) : (
                <div className="flex flex-col h-full">
                  <div className="px-3.5 py-1.5 bg-[#11141b] border-b border-[#232833] flex items-center justify-between text-[11px]">
                    <span className="text-[#5ce09e] truncate">
                      {cloudStatus.mode === 'oauth'
                        ? `Drive: ${cloudStatus.email || 'Connected'}`
                        : `Drive Folder: ${cloudStatus.folderPath}`}
                    </span>
                    <div className="flex items-center gap-2 shrink-0">
                      <button
                        type="button"
                        disabled={cloudLoading}
                        onClick={refreshCloudSaves}
                        className="text-[#9aa3b2] hover:text-white cursor-pointer"
                      >
                        {cloudLoading ? 'Syncing...' : 'Refresh'}
                      </button>
                      <button
                        type="button"
                        onClick={handleDisconnectDrive}
                        className="text-[#e38688] hover:underline cursor-pointer"
                      >
                        Disconnect
                      </button>
                    </div>
                  </div>
                  {cloudError ? (
                    <div className="m-3 p-2.5 bg-[#291517] border border-[#61272b] rounded-[3px] text-[#f0a5a8] text-xs leading-relaxed">
                      {cloudError}
                    </div>
                  ) : cloudSaves.length === 0 ? (
                    <div className="flex-1 flex items-center justify-center px-6 text-center text-xs text-[#848d9e]">
                      No cloud saves in your Google Drive <span className="font-mono-num mx-1">OpenFootballManager/</span>{' '}
                      folder yet.
                    </div>
                  ) : (
                    <table className="ofm-table">
                      <tbody>
                        {cloudSaves.map((cs) => (
                          <tr key={cs.id} onClick={() => handleLoadCloudSave(cs)} className="cursor-pointer">
                            <td className="py-2 px-4 font-bold text-white">{cs.user_club_name}</td>
                            <td className="py-2 px-2 text-[#6baee8] font-mono-num text-xs">{cs.slot_name}</td>
                            <td className="py-2 px-2 text-right font-mono-num text-[#b4bcc9]">
                              S{cs.season} • MD {cs.current_matchday}
                            </td>
                            <td className="py-2 px-4 text-right font-mono-num text-[#848d9e]">
                              {cs.current_date || cs.modified_time.slice(0, 10)}
                            </td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  )}
                </div>
              )}
            </div>
          </div>
        </aside>
      </div>
    </div>
  );
};
