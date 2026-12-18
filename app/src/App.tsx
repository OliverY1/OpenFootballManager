import React, { useEffect, useRef, useState } from 'react';
import {
  LayoutDashboard,
  Users,
  ClipboardList,
  Trophy,
  Award,
  CalendarDays,
  ArrowRightLeft,
  Building2,
  Dumbbell,
  HeartHandshake,
  Briefcase,
  Mic,
  BarChart3,
  Keyboard,
  Save,
  HardDrive,
  Cloud,
  Settings,
  Play,
  LogOut,
} from 'lucide-react';
import { formatMoney, rpc, sanitizeSlotName, setBridgeConnection } from './api';
import type {
  CloudStatus,
  ClubSummary,
  CompetitionInfo,
  DashboardData,
  LeagueTableRow,
  MatchInitData,
  PlayerProfileData,
  SeasonHistoryEntry,
  SquadPlayerRow,
  TeamTactics,
  UserPrefs,
} from './types';
import { ClubCrest } from './components/ClubCrest';
import { GoogleDriveConnectCard } from './components/GoogleDriveConnectCard';
import { cloudErrorMessage, isSignedOutError } from './cloudErrors';
import { PreferencesDialog } from './components/PreferencesDialog';
import { FirstTimeSetupView } from './views/FirstTimeSetupView';
import { StartScreen } from './views/StartScreen';
import { DashboardView } from './views/DashboardView';
import { SquadView } from './views/SquadView';
import { PlayerProfileView } from './views/PlayerProfileView';
import { TacticsView } from './views/TacticsView';
import {
  ClubInfoView,
  CupBracketView,
  FixturesView,
  LeagueTableView,
  TransfersView,
} from './views/CompetitionViews';
import { MatchView } from './views/MatchView';
import { DynamicsView, TrainingMedicalView } from './views/TrainingDynamicsViews';
import { CareerHubView, MediaDeskView } from './views/CareerMediaViews';
import { DataHubView } from './views/DataHubView';

type Tab =
  | 'dashboard'
  | 'squad'
  | 'profile'
  | 'tactics'
  | 'training'
  | 'dynamics'
  | 'media'
  | 'data_hub'
  | 'table'
  | 'cup'
  | 'fixtures'
  | 'transfers'
  | 'career'
  | 'club_info'
  | 'match';

const DEFAULT_PREFS: UserPrefs = {
  setupCompleted: false,
  managerName: '',
  managerNationality: 'Valoria',
  preferredFormation: '4-3-3',
  defaultSaveStorage: 'local',
};

function readLocalFallbackPrefs(): UserPrefs {
  try {
    const raw = window.localStorage.getItem('ofm_user_prefs');
    if (!raw) return DEFAULT_PREFS;
    const parsed = JSON.parse(raw);
    return {
      setupCompleted: Boolean(parsed.setupCompleted),
      managerName: typeof parsed.managerName === 'string' ? parsed.managerName : '',
      managerNationality: typeof parsed.managerNationality === 'string' ? parsed.managerNationality : 'Valoria',
      preferredFormation: typeof parsed.preferredFormation === 'string' ? parsed.preferredFormation : '4-3-3',
      defaultSaveStorage: parsed.defaultSaveStorage === 'gdrive' ? 'gdrive' : 'local',
    };
  } catch {
    return DEFAULT_PREFS;
  }
}

export default function App() {
  const [prefs, setPrefs] = useState<UserPrefs>(DEFAULT_PREFS);
  const [prefsLoaded, setPrefsLoaded] = useState<boolean>(false);
  const [showPrefsModal, setShowPrefsModal] = useState<boolean>(false);
  const [dashboard, setDashboard] = useState<DashboardData | null>(null);
  const [activeSlot, setActiveSlot] = useState<string | null>(null);
  const [bridgeEpoch, setBridgeEpoch] = useState<number>(0);
  const [activePackId, setActivePackId] = useState<string>('default_world');
  const [engineVersion, setEngineVersion] = useState<string>('1.2.0');
  const [clubsMap, setClubsMap] = useState<
    Record<string, { short_name: string; primary_color: string; secondary_color: string }>
  >({});
  const [tab, setTab] = useState<Tab>('dashboard');
  const [previousTab, setPreviousTab] = useState<Tab>('squad');
  const [toast, setToast] = useState<string>('');

  const [squad, setSquad] = useState<SquadPlayerRow[]>([]);
  const [profile, setProfile] = useState<PlayerProfileData | null>(null);
  const [tacticsState, setTacticsState] = useState<{
    tactics: TeamTactics;
    formations: string[];
    roles: { id: string; label: string }[];
  } | null>(null);
  const [tableRows, setTableRows] = useState<LeagueTableRow[]>([]);
  const [tableComp, setTableComp] = useState<CompetitionInfo | null>(null);
  const [allComps, setAllComps] = useState<CompetitionInfo[]>([]);
  const [advancingSeason, setAdvancingSeason] = useState<boolean>(false);
  const [matchInit, setMatchInit] = useState<MatchInitData | null>(null);
  const [showShortcuts, setShowShortcuts] = useState<boolean>(false);
  const [confirmLeaveMatch, setConfirmLeaveMatch] = useState<boolean>(false);
  const [showSaveModal, setShowSaveModal] = useState<boolean>(false);
  const [saveTarget, setSaveTarget] = useState<'local' | 'gdrive'>('local');
  const [rememberTarget, setRememberTarget] = useState<boolean>(false);
  const [saveSlotName, setSaveSlotName] = useState<string>('');
  const [savingCareer, setSavingCareer] = useState<boolean>(false);
  const [saveModalError, setSaveModalError] = useState<string>('');
  const [cloudStatus, setCloudStatus] = useState<CloudStatus | null>(null);

  const shortcutsDialogRef = useRef<HTMLDialogElement | null>(null);
  const leaveDialogRef = useRef<HTMLDialogElement | null>(null);
  const saveDialogRef = useRef<HTMLDialogElement | null>(null);
  const activeSlotRef = useRef<string | null>(null);
  activeSlotRef.current = activeSlot;

  const defaultSlotForDash = (d: DashboardData): string =>
    sanitizeSlotName(`${d.user_club.short_name.toLowerCase()}_career`);

  const autosaveCareer = async (slotOverride?: string, dashFallback?: DashboardData): Promise<string | null> => {
    const targetDash = dashFallback || dashboard;
    const rawSlot =
      slotOverride || activeSlotRef.current || (targetDash ? defaultSlotForDash(targetDash) : null);
    if (!rawSlot) return null;
    try {
      const res = await rpc<{ saved: boolean; slot_name?: string }>('save_career', { slot_name: rawSlot });
      const canonical = res?.slot_name || sanitizeSlotName(rawSlot);
      setActiveSlot(canonical);
      activeSlotRef.current = canonical;
      return canonical;
    } catch {
      return null;
    }
  };

  // Sync active career slot & match status to Electron main process for save-on-quit & crash recovery
  useEffect(() => {
    window.ofmBridge
      ?.setCareerState({
        slotName: dashboard ? activeSlot : null,
        inMatch: tab === 'match',
      })
      .catch(() => {});
  }, [dashboard, activeSlot, tab]);

  // Listen for supervised bridge restarts (P4) and seamlessly restore the last autosave
  useEffect(() => {
    if (!window.ofmBridge?.onEngineRestarted) return;
    return window.ofmBridge.onEngineRestarted(async ({ port, token, slotName }) => {
      setBridgeConnection(port, token);
      setBridgeEpoch((e) => e + 1);
      if (slotName) {
        try {
          const restored = await rpc<DashboardData>('load_career', { slot_name: slotName });
          resetCareerCaches();
          setDashboard(restored);
          setMatchInit(null);
          setActiveSlot(slotName);
          setTab('dashboard');
          showToast(`Engine restarted — restored autosave "${slotName}".`);
        } catch (err: any) {
          setDashboard(null);
          setMatchInit(null);
          setActiveSlot(null);
          setTab('dashboard');
          showToast(err?.message || 'Engine restarted; reload your career from the Start Screen.');
        }
      } else {
        showToast('Game engine restarted.');
      }
    });
  }, []);

  const persistPrefs = async (next: UserPrefs) => {
    let saved = next;
    if (window.ofmCloud) {
      saved = await window.ofmCloud.savePrefs(next);
    }
    try {
      window.localStorage.setItem('ofm_user_prefs', JSON.stringify(saved));
    } catch {
      // ignore storage quota errors
    }
    setPrefs(saved);
    if (dashboard && saved.managerName.trim().length >= 2) {
      try {
        await rpc('update_manager_name', { name: saved.managerName.trim() });
      } catch {
        // non-fatal if career not loaded
      }
    }
    showToast(
      `Preferences saved (${saved.managerName} • ${
        saved.defaultSaveStorage === 'gdrive' ? 'Google Drive' : 'Local Storage'
      })`
    );
  };

  useEffect(() => {
    const init = async () => {
      try {
        if (window.ofmCloud) {
          const [loadedPrefs, st] = await Promise.all([
            window.ofmCloud.getPrefs(),
            window.ofmCloud.getStatus(),
          ]);
          setPrefs(loadedPrefs);
          setSaveTarget(loadedPrefs.defaultSaveStorage);
          setCloudStatus(st);
        } else {
          const fallback = readLocalFallbackPrefs();
          setPrefs(fallback);
          setSaveTarget(fallback.defaultSaveStorage);
        }
      } catch {
        const fallback = readLocalFallbackPrefs();
        setPrefs(fallback);
        setSaveTarget(fallback.defaultSaveStorage);
      } finally {
        setPrefsLoaded(true);
      }
    };
    init();
  }, []);

  const resetCareerCaches = () => {
    setSquad([]);
    setProfile(null);
    setTacticsState(null);
    setTableRows([]);
    setTableComp(null);
    setAllComps([]);
    setShowShortcuts(false);
    setConfirmLeaveMatch(false);
    setShowSaveModal(false);
  };

  const showToast = (msg: string) => {
    setToast(msg);
    // Longer messages stay up a little longer so they can actually be read
    const ttl = Math.min(9000, Math.max(3200, msg.length * 55));
    window.setTimeout(() => setToast((cur) => (cur === msg ? '' : cur)), ttl);
  };

  const loadClubsVisuals = (packId: string) => {
    rpc<{ clubs: ClubSummary[] }>('list_clubs_in_pack', { pack_id: packId })
      .then((res) => {
        const m: Record<string, { short_name: string; primary_color: string; secondary_color: string }> = {};
        for (const c of res.clubs) {
          m[c.id] = { short_name: c.short_name, primary_color: c.primary_color, secondary_color: c.secondary_color };
        }
        setClubsMap(m);
      })
      .catch(() => {});
  };

  useEffect(() => {
    rpc<{ version: string }>('ping')
      .then((p) => {
        if (p?.version) setEngineVersion(p.version);
      })
      .catch(() => {});
    loadClubsVisuals(activePackId);
  }, [activePackId, bridgeEpoch]);

  // Synchronize native <dialog> modals cleanly via showModal() / close()
  useEffect(() => {
    const dlg = shortcutsDialogRef.current;
    if (!dlg) return;
    if (showShortcuts && !dlg.open) dlg.showModal();
    else if (!showShortcuts && dlg.open) dlg.close();
  }, [showShortcuts]);

  useEffect(() => {
    const dlg = leaveDialogRef.current;
    if (!dlg) return;
    if (confirmLeaveMatch && !dlg.open) dlg.showModal();
    else if (!confirmLeaveMatch && dlg.open) dlg.close();
  }, [confirmLeaveMatch]);

  useEffect(() => {
    const dlg = saveDialogRef.current;
    if (!dlg) return;
    if (showSaveModal && !dlg.open) dlg.showModal();
    else if (!showSaveModal && dlg.open) dlg.close();
  }, [showSaveModal]);

  const refreshDashboard = async () => {
    const d = await rpc<DashboardData>('get_dashboard');
    setDashboard(d);
  };

  const loadLeagueTable = async (competitionId?: string) => {
    const res = await rpc<{
      competition: CompetitionInfo;
      competitions?: CompetitionInfo[];
      table: LeagueTableRow[];
    }>('get_league_table', competitionId ? { competition_id: competitionId } : {});
    setTableRows(res.table);
    setTableComp(res.competition);
    if (res.competitions) setAllComps(res.competitions);
  };

  const handleAdvanceSeason = async () => {
    setAdvancingSeason(true);
    try {
      const res = await rpc<{ summary: SeasonHistoryEntry; dashboard: DashboardData }>('advance_season');
      resetCareerCaches();
      setDashboard(res.dashboard);
      const savedSlot = await autosaveCareer(undefined, res.dashboard);
      showToast(
        savedSlot
          ? `Season ${res.dashboard.season} underway (${res.summary.tier1_champion} champions) • saved ${savedSlot}.`
          : `Season ${res.dashboard.season} underway — ${res.summary.tier1_champion} won the title & youth intake arrived.`
      );
    } catch (e: any) {
      showToast(e?.message || 'Season rollover failed');
    } finally {
      setAdvancingSeason(false);
    }
  };

  const navigate = async (nextTab: string) => {
    const t = nextTab as Tab;
    setToast('');
    setTab(t);
    try {
      if (t === 'dashboard') {
        await refreshDashboard();
      } else if (t === 'squad') {
        const res = await rpc<{ players: SquadPlayerRow[] }>('get_squad');
        setSquad(res.players);
      } else if (t === 'tactics') {
        const [sq, tac] = await Promise.all([
          rpc<{ players: SquadPlayerRow[] }>('get_squad'),
          rpc<{ tactics: TeamTactics; formations: string[]; roles: { id: string; label: string }[] }>('get_tactics'),
        ]);
        setSquad(sq.players);
        setTacticsState(tac);
      } else if (t === 'table') {
        await loadLeagueTable();
      }
    } catch (e: any) {
      showToast(e?.message || 'Engine sync failed');
    }
  };

  const openProfile = async (pid: string) => {
    try {
      const data = await rpc<PlayerProfileData>('get_player_profile', { player_id: pid });
      if (tab !== 'profile' && tab !== 'match') {
        setPreviousTab(tab);
      }
      setProfile(data);
      setTab('profile');
    } catch (e: any) {
      showToast(e?.message || 'Unable to load player profile');
    }
  };

  const refreshProfileAndDashboard = async (pid: string) => {
    try {
      const [data] = await Promise.all([
        rpc<PlayerProfileData>('get_player_profile', { player_id: pid }),
        refreshDashboard(),
      ]);
      setProfile(data);
    } catch (e: any) {
      showToast(e?.message || 'Unable to refresh profile');
    }
  };

  // Flags a goalkeeper played outfield or an outfielder in goal before kickoff (warning, not a block)
  const lineupKickoffWarning = async (): Promise<string | null> => {
    try {
      const [sq, tac] = await Promise.all([
        rpc<{ players: SquadPlayerRow[] }>('get_squad'),
        rpc<{ tactics: TeamTactics }>('get_tactics'),
      ]);
      const byId = new Map(sq.players.map((p) => [p.id, p]));
      const issues: string[] = [];
      for (const slot of tac.tactics.slots) {
        const pl = slot.player_id ? byId.get(slot.player_id) : undefined;
        if (!pl) continue;
        const slotIsGk = slot.slot_index === 0 || slot.position === 'GK';
        const playerIsGk = pl.position === 'GK';
        if (slotIsGk && !playerIsGk) {
          issues.push(`${pl.name} (${pl.position}) is selected in goal.`);
        } else if (!slotIsGk && playerIsGk) {
          issues.push(`Goalkeeper ${pl.name} is selected in an outfield slot (${slot.label || slot.position}).`);
        }
      }
      return issues.length > 0 ? issues.join('\n') : null;
    } catch {
      return null;
    }
  };

  const startNextMatch = async () => {
    const warning = await lineupKickoffWarning();
    if (
      warning &&
      !window.confirm(`${warning}\n\nKick off with this lineup anyway? Choose Cancel to fix it in Tactics.`)
    ) {
      return;
    }
    try {
      const init = await rpc<MatchInitData>('start_next_match');
      setMatchInit(init);
      setTab('match');
    } catch (e: any) {
      showToast(e?.message || 'Cannot start match');
    }
  };

  const refreshCloudStatus = async () => {
    if (!window.ofmCloud) return;
    try {
      const st = await window.ofmCloud.getStatus();
      setCloudStatus(st);
    } catch {
      setCloudStatus(null);
    }
  };

  const openSaveDialog = () => {
    if (!dashboard) return;
    if (tab === 'match') {
      showToast('Finish or Sim to FT before saving your career.');
      return;
    }
    setSaveSlotName(activeSlot || defaultSlotForDash(dashboard));
    setSaveTarget(prefs.defaultSaveStorage);
    setRememberTarget(false);
    setSaveModalError('');
    setShowSaveModal(true);
    refreshCloudStatus();
  };

  const executeSave = async () => {
    if (!dashboard || savingCareer) return;
    if (saveSlotName.length > 0 && saveSlotName.trim() === '') {
      setSaveModalError('Save slot name cannot be blank. Enter a name or clear the field to use the default.');
      return;
    }
    const rawSlot = saveSlotName.trim() || activeSlot || defaultSlotForDash(dashboard);
    setSavingCareer(true);
    setSaveModalError('');
    try {
      const saveRes = await rpc<{ saved: boolean; slot_name?: string }>('save_career', { slot_name: rawSlot });
      const slot = saveRes?.slot_name || sanitizeSlotName(rawSlot);
      setActiveSlot(slot);
      activeSlotRef.current = slot;
      if (rememberTarget && saveTarget !== prefs.defaultSaveStorage) {
        const updated = { ...prefs, defaultSaveStorage: saveTarget };
        if (window.ofmCloud) await window.ofmCloud.savePrefs(updated);
        try {
          window.localStorage.setItem('ofm_user_prefs', JSON.stringify(updated));
        } catch {
          // ignore
        }
        setPrefs(updated);
      }
      if (saveTarget === 'gdrive') {
        if (!window.ofmCloud) {
          throw new Error('Google Drive sync is available in the Electron desktop app.');
        }
        try {
          await window.ofmCloud.uploadSave({
            slotName: slot,
            meta: {
              user_club_name: dashboard.user_club.name,
              season: dashboard.season,
              current_matchday: dashboard.current_matchday,
              current_date: dashboard.current_date,
            },
          });
        } catch (uploadErr) {
          if (isSignedOutError(uploadErr)) refreshCloudStatus();
          setSaveModalError(
            `Your career was saved on this computer (${slot}.db), but the Google Drive upload failed: ${cloudErrorMessage(
              uploadErr
            )}`
          );
          return;
        }
        setShowSaveModal(false);
        showToast(`Saved locally & synced ${slot}.db to Google Drive`);
      } else {
        setShowSaveModal(false);
        showToast(`Saved career locally to saves/${slot}.db`);
      }
    } catch (e: any) {
      setSaveModalError(e?.message || 'Save failed');
    } finally {
      setSavingCareer(false);
    }
  };

  const returnToMainMenu = async () => {
    if (dashboard && tab !== 'match') {
      await autosaveCareer();
    }
    resetCareerCaches();
    setDashboard(null);
    setActiveSlot(null);
    activeSlotRef.current = null;
    setMatchInit(null);
    setTab('dashboard');
  };

  // Global desktop keyboard shortcuts (1-9 tabs, Ctrl+S quick-save, ? help)
  useEffect(() => {
    if (!dashboard) return;
    const keyMap: Record<string, Tab> = {
      '1': 'dashboard',
      '2': 'squad',
      '3': 'tactics',
      '4': 'training',
      '5': 'dynamics',
      '6': 'media',
      '7': 'data_hub',
      '8': 'table',
      '9': 'transfers',
    };
    const onKeyDown = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      const inInput =
        target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.tagName === 'SELECT');
      if (confirmLeaveMatch || showSaveModal || showPrefsModal) return;
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') {
        e.preventDefault();
        openSaveDialog();
        return;
      }
      if (inInput || tab === 'match') return;
      if (e.key === '?') {
        e.preventDefault();
        setShowShortcuts((v) => !v);
        return;
      }
      if (showShortcuts) return;
      if (!e.ctrlKey && !e.metaKey && !e.altKey && keyMap[e.key]) {
        navigate(keyMap[e.key]);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [dashboard, tab, showShortcuts, confirmLeaveMatch, showSaveModal, showPrefsModal]);

  if (!prefsLoaded) {
    return (
      <div className="h-full w-full flex items-center justify-center bg-[#0e1014] text-[#848d9e] text-sm">
        Initializing Open Football Manager...
      </div>
    );
  }

  if (!prefs.setupCompleted) {
    return (
      <FirstTimeSetupView
        initialPrefs={prefs}
        cloudStatus={cloudStatus}
        onCloudStatusChange={setCloudStatus}
        onComplete={persistPrefs}
      />
    );
  }

  if (!dashboard) {
    return (
      <>
        <StartScreen
          prefs={prefs}
          cloudStatus={cloudStatus}
          bridgeEpoch={bridgeEpoch}
          onCloudStatusChange={setCloudStatus}
          onOpenPreferences={() => {
            refreshCloudStatus();
            setShowPrefsModal(true);
          }}
          onEnterCareer={(d, packId, loadedSlot) => {
            resetCareerCaches();
            if (packId) setActivePackId(packId);
            else if (Object.keys(clubsMap).length === 0) loadClubsVisuals(activePackId);
            const initialSlot = loadedSlot || defaultSlotForDash(d);
            setActiveSlot(initialSlot);
            activeSlotRef.current = initialSlot;
            setDashboard(d);
            setTab('dashboard');
            // Persist brand-new careers immediately so crash/quit recovery always has a save on disk
            if (!loadedSlot) {
              autosaveCareer(initialSlot, d);
            }
          }}
        />
        <PreferencesDialog
          open={showPrefsModal}
          prefs={prefs}
          cloudStatus={cloudStatus}
          onCloudStatusChange={setCloudStatus}
          onSavePrefs={persistPrefs}
          onClose={() => setShowPrefsModal(false)}
        />
      </>
    );
  }

  const uc = dashboard.user_club;

  const navItems: { id: Tab; label: string; Icon: React.FC<{ className?: string }> }[] = [
    { id: 'dashboard', label: 'Home', Icon: LayoutDashboard },
    { id: 'squad', label: 'Squad', Icon: Users },
    { id: 'tactics', label: 'Tactics', Icon: ClipboardList },
    { id: 'training', label: 'Training & Medical', Icon: Dumbbell },
    { id: 'dynamics', label: 'Dynamics', Icon: HeartHandshake },
    { id: 'media', label: 'Media & Briefing', Icon: Mic },
    { id: 'data_hub', label: 'Data Hub', Icon: BarChart3 },
    { id: 'table', label: 'Competitions', Icon: Trophy },
    { id: 'cup', label: dashboard.cup_name || 'Domestic Cup', Icon: Award },
    { id: 'fixtures', label: 'Schedule', Icon: CalendarDays },
    { id: 'transfers', label: 'Transfers', Icon: ArrowRightLeft },
    { id: 'career', label: 'Career & Board', Icon: Briefcase },
    { id: 'club_info', label: 'Club & FFP', Icon: Building2 },
  ];

  return (
    <div
      className="h-full w-full flex flex-col bg-[#0d0e11] text-[#eceef2] overflow-hidden"
      style={
        {
          '--club-primary': uc.primary_color,
          '--club-secondary': uc.secondary_color,
        } as React.CSSProperties
      }
    >
      {/* Top Club Identity Stripe */}
      <div className="h-1 w-full shrink-0" style={{ backgroundColor: uc.primary_color }} />

      {/* Top Command Bar */}
      <header className="h-[60px] flex items-stretch justify-between bg-[#13161b] border-b border-[#232830] shrink-0">
        {/* Club Identity Block */}
        <div className="flex items-center gap-3.5 px-5 min-w-0">
          <ClubCrest
            clubId={uc.id}
            shortName={uc.short_name}
            primary={uc.primary_color}
            secondary={uc.secondary_color}
            size={42}
          />
          <div className="min-w-0">
            <div className="flex items-baseline gap-3">
              <h1 className="font-display text-2xl font-bold uppercase tracking-[0.04em] text-white truncate leading-none">
                {uc.name}
              </h1>
              <span className="font-mono-num text-xs font-bold text-[#e0b248] px-1.5 py-0.5 bg-[#0e1014]/80 border border-[#3b4252] rounded-[3px]">
                #{uc.league_position}
              </span>
            </div>
            <div className="text-xs text-[#b4bcc9] font-mono-num truncate mt-1">
              {dashboard.competition_name} ({dashboard.season}) •{' '}
              {dashboard.next_fixture?.is_knockout
                ? `${dashboard.cup_name || 'Cup'}${
                    dashboard.next_fixture.round_label ? ` ${dashboard.next_fixture.round_label}` : ''
                  }`
                : `MD ${dashboard.current_matchday}`}{' '}
              •{' '}
              {dashboard.current_date}
              {activeSlot && <span className="text-[#848d9e]"> • {activeSlot}</span>}
            </div>
          </div>
        </div>

        {/* Right Telemetry + Anchored Continue / Matchday Trigger */}
        <div className="flex items-stretch shrink-0">

          <div className="hidden lg:flex items-center divide-x divide-[#292e3a] border-l border-[#292e3a] text-xs font-mono-num">
            <div className="px-4 flex flex-col justify-center">
              <span className="text-[11px] font-sans uppercase tracking-[0.06em] text-[#848d9e]">Transfer Budget</span>
              <span className="font-bold text-sm text-[#5ce09e]">{formatMoney(uc.transfer_budget)}</span>
            </div>
            <div className="px-4 flex flex-col justify-center">
              <span className="text-[11px] font-sans uppercase tracking-[0.06em] text-[#848d9e]">Weekly Wages</span>
              <span className="font-bold text-sm text-[#e2e7f0]">{formatMoney(uc.weekly_wage_bill)}/w</span>
            </div>
          </div>

          <div className="flex items-center gap-2 px-3.5 border-l border-[#292e3a]">
            <button
              type="button"
              onClick={() => {
                refreshCloudStatus();
                setShowPrefsModal(true);
              }}
              title="Manager Profile & Save Storage Settings"
              className="ofm-btn py-1.5 px-2.5"
            >
              <Settings className="w-4 h-4 text-[#b4bcc9]" />
            </button>
            <button
              type="button"
              onClick={() => setShowShortcuts((v) => !v)}
              title="Keyboard Shortcuts (?)"
              className="ofm-btn py-1.5 px-2.5"
            >
              <Keyboard className="w-4 h-4 text-[#b4bcc9]" />
            </button>
            <button
              type="button"
              disabled={tab === 'match'}
              onClick={openSaveDialog}
              title={tab === 'match' ? 'Complete match before saving' : 'Save Career — Local or Google Drive (Ctrl+S)'}
              className="ofm-btn py-1.5 px-3"
            >
              <Save className="w-4 h-4 text-[#b4bcc9]" />
              Save
            </button>
            <button
              type="button"
              onClick={() => {
                if (tab === 'match') {
                  setConfirmLeaveMatch(true);
                } else {
                  returnToMainMenu();
                }
              }}
              title="Return to Main Menu"
              className="ofm-btn py-1.5 px-2.5"
            >
              <LogOut className="w-4 h-4 text-[#b4bcc9]" />
            </button>
          </div>

          {tab !== 'match' && (
            <button
              type="button"
              disabled={!dashboard.next_fixture}
              onClick={startNextMatch}
              className="px-6 flex items-center gap-2.5 bg-[#1d8f5f] hover:bg-[#22a36c] disabled:opacity-35 text-white font-display text-lg font-bold uppercase tracking-[0.05em] border-l border-[#28a871] cursor-pointer transition-colors"
            >
              <Play className="w-4 h-4 fill-current" />
              {!dashboard.next_fixture
                ? 'Season Complete'
                : dashboard.next_fixture.is_knockout
                ? `${dashboard.cup_name || 'Cup'} • ${dashboard.next_fixture.round_label || 'KO'}`
                : `Matchday ${dashboard.next_fixture.matchday}`}
            </button>
          )}
        </div>
      </header>

      {toast && (
        <div
          role="status"
          aria-live="polite"
          className="fixed top-[72px] right-4 z-50 px-3.5 py-2 bg-[#1b2029] border border-[#323946] rounded-[3px] text-[#eef1f5] text-xs font-medium max-w-[420px] whitespace-pre-line break-words shadow-lg"
        >
          {toast}
        </div>
      )}

      {/* Body: Flush Left Navigation Rail + Main Viewport */}
      <div className="flex-1 min-h-0 flex overflow-hidden">
        {tab !== 'match' && (
          <nav
            aria-label="Primary club navigation"
            className="w-[210px] shrink-0 bg-[#13161d] border-r border-[#292e3a] flex flex-col min-h-0"
          >
            <div className="py-2.5 flex-1 min-h-0 overflow-y-auto flex flex-col gap-0.5">
              {navItems.map(({ id, label, Icon }) => {
                const active = tab === id || (tab === 'profile' && id === previousTab);
                return (
                  <button
                    key={id}
                    type="button"
                    onClick={() => navigate(id)}
                    style={
                      active
                        ? {
                            boxShadow: `inset 3px 0 0 0 ${uc.primary_color}`,
                            backgroundColor: '#1b2029',
                          }
                        : undefined
                    }
                    className={`w-full px-4 py-3 flex items-center gap-3 text-[13px] font-semibold tracking-[0.015em] text-left transition-colors cursor-pointer ${
                      active ? 'text-white' : 'text-[#9aa3b2] hover:text-white hover:bg-[#1a1e26]'
                    }`}
                  >
                    <Icon className={`w-4 h-4 shrink-0 ${active ? 'text-white' : 'text-[#757e8f]'}`} />
                    <span className="flex-1">{label}</span>
                    {id === 'transfers' && (dashboard.pending_bids_count ?? 0) > 0 && (
                      <span className="px-1.5 py-0.5 text-[11px] font-mono-num font-bold bg-[#2c2414] border border-[#7a6028] text-[#f0c766] rounded-[3px]">
                        {dashboard.pending_bids_count}
                      </span>
                    )}
                  </button>
                );
              })}
            </div>

            <div className="mt-auto px-4 py-3 border-t border-[#292e3a] text-xs font-mono-num text-[#848d9e] shrink-0 flex items-center gap-2.5">
              <img
                src="./logo.png"
                alt=""
                aria-hidden="true"
                className="w-7 h-7 rounded-[4px] border border-[#3b4252] shrink-0"
              />
              <div className="min-w-0">
                <div className="text-[#c5ccd8] font-semibold truncate">Open Football Manager</div>
                <div className="mt-0.5 text-[11px] truncate">v{engineVersion} • SEED {dashboard.seed}</div>
              </div>
            </div>
          </nav>
        )}

        <main className="flex-1 min-w-0 min-h-0 p-4 overflow-hidden bg-[#0e1014]">
          {tab === 'dashboard' && (
            <DashboardView
              data={dashboard}
              clubsMap={clubsMap}
              onPlayMatch={startNextMatch}
              onAdvanceSeason={handleAdvanceSeason}
              advancingSeason={advancingSeason}
              onNavigate={navigate}
              onSelectPlayer={openProfile}
            />
          )}
          {tab === 'squad' && (
            <SquadView clubName={uc.name} players={squad} onSelectPlayer={openProfile} />
          )}
          {tab === 'profile' && profile && (
            <PlayerProfileView
              profile={profile}
              currentSeason={dashboard.season}
              onBack={() => navigate(previousTab)}
              onRefreshProfile={refreshProfileAndDashboard}
              onPlayerReleased={async (message) => {
                await navigate(previousTab);
                await refreshDashboard().catch(() => {});
                showToast(message);
              }}
            />
          )}
          {tab === 'tactics' && tacticsState && (
            <TacticsView
              tactics={tacticsState.tactics}
              formations={tacticsState.formations}
              roles={tacticsState.roles}
              squad={squad}
              clubColors={{ primary: uc.primary_color, secondary: uc.secondary_color }}
              onTacticsUpdated={(next) => setTacticsState({ ...tacticsState, tactics: next })}
              onToast={showToast}
            />
          )}
          {tab === 'training' && (
            <TrainingMedicalView onSelectPlayer={openProfile} onToast={showToast} />
          )}
          {tab === 'dynamics' && (
            <DynamicsView
              onSelectPlayer={openProfile}
              onRefreshDashboard={refreshDashboard}
              onToast={showToast}
            />
          )}
          {tab === 'media' && (
            <MediaDeskView onRefreshDashboard={refreshDashboard} onToast={showToast} />
          )}
          {tab === 'data_hub' && <DataHubView onSelectPlayer={openProfile} />}
          {tab === 'career' && (
            <CareerHubView
              onSelectPlayer={openProfile}
              onSwitchedClub={(nextDash) => {
                resetCareerCaches();
                setDashboard(nextDash);
                setTab('dashboard');
                autosaveCareer(undefined, nextDash);
              }}
              onRefreshDashboard={refreshDashboard}
              onToast={showToast}
            />
          )}
          {tab === 'table' && (
            <LeagueTableView
              rows={tableRows}
              userClubId={uc.id}
              competition={tableComp}
              competitions={allComps.length > 0 ? allComps : dashboard.competitions || []}
              onSelectCompetition={(cid) => loadLeagueTable(cid)}
              onSelectPlayer={openProfile}
              clubsMap={clubsMap}
            />
          )}
          {tab === 'cup' && <CupBracketView clubsMap={clubsMap} />}
          {tab === 'fixtures' && <FixturesView />}
          {tab === 'transfers' && (
            <TransfersView onSelectPlayer={openProfile} onRefreshDashboard={refreshDashboard} />
          )}
          {tab === 'club_info' && <ClubInfoView onRefreshDashboard={refreshDashboard} />}
          {tab === 'match' && matchInit && (
            <MatchView
              initData={matchInit}
              onFinished={async (nextDash) => {
                setDashboard(nextDash);
                setMatchInit(null);
                setTab('dashboard');
                const savedSlot = await autosaveCareer(undefined, nextDash);
                showToast(
                  savedSlot
                    ? `Matchday completed & saved (${savedSlot}).`
                    : 'Matchday completed & standings updated.'
                );
              }}
            />
          )}
        </main>
      </div>

      {/* Native accessible Keyboard Shortcuts Modal */}
      <dialog
        ref={shortcutsDialogRef}
        aria-labelledby="shortcuts-dialog-title"
        {...({ closedby: 'any' } as Record<string, string>)}
        onClose={() => setShowShortcuts(false)}
        className="ofm-dialog"
      >
        <div className="ofm-panel p-5 bg-[#13161b] border border-[#323946]">
          <div className="flex items-center justify-between pb-2.5 border-b border-[#232830]">
            <h1 id="shortcuts-dialog-title" className="text-base font-bold text-white">
              Keyboard Shortcuts
            </h1>
            <button
              type="button"
              autoFocus
              onClick={() => setShowShortcuts(false)}
              className="ofm-btn py-1 px-2 text-xs"
            >
              Close (Esc)
            </button>
          </div>
          <div className="grid grid-cols-2 gap-2 mt-3 text-xs">
            {[
              ['1 – 8', 'Home, Squad, Tactics, Training, Dynamics, Media, Data Hub, Table'],
              ['9', 'Transfers & Scouting Hub'],
              ['Ctrl + S', 'Quick-save career (with backup)'],
              ['Space', 'Play / Pause live 2D match'],
              ['?', 'Toggle this shortcuts panel'],
            ].map(([k, desc]) => (
              <React.Fragment key={k}>
                <span className="font-mono-num font-bold text-[#5ce09e]">{k}</span>
                <span className="text-[#c5ccd8]">{desc}</span>
              </React.Fragment>
            ))}
          </div>
          <div className="mt-4 pt-3 border-t border-[#292e3a] text-[11px] text-[#848d9e]">
            Saves automatically maintain 3 rolling backups (.bak1–.bak3) in saves/.
          </div>
        </div>
      </dialog>

      {/* Native accessible Save Career Modal (Choose Local Disk or Google Drive) */}
      <dialog
        ref={saveDialogRef}
        aria-labelledby="save-career-dialog-title"
        {...({ closedby: 'any' } as Record<string, string>)}
        onClose={() => setShowSaveModal(false)}
        className="ofm-dialog"
      >
        <div className="ofm-panel p-5 bg-[#13161b] border border-[#323946] space-y-4">
          <div className="flex items-center justify-between pb-2.5 border-b border-[#232830]">
            <h1 id="save-career-dialog-title" className="text-base font-bold text-white">
              Save Career
            </h1>
            <button
              type="button"
              onClick={() => setShowSaveModal(false)}
              className="ofm-btn py-1 px-2 text-xs"
            >
              Close
            </button>
          </div>

          <div className="space-y-1.5">
            <label htmlFor="save-slot-name" className="block text-[11px] font-bold uppercase tracking-[0.07em] text-[#848d9e]">
              Save Slot Name
            </label>
            <input
              id="save-slot-name"
              type="text"
              value={saveSlotName}
              onChange={(e) => setSaveSlotName(e.target.value)}
              placeholder="e.g. nordhaven_career"
              className="ofm-input w-full font-mono-num"
            />
          </div>

          <div className="space-y-2">
            <div className="text-[11px] font-bold uppercase tracking-[0.07em] text-[#848d9e]">
              Storage Destination
            </div>
            <div className="grid grid-cols-2 gap-2.5">
              <button
                type="button"
                onClick={() => {
                  setSaveTarget('local');
                  setSaveModalError('');
                }}
                className={`p-3 rounded-[4px] border text-left cursor-pointer transition-colors ${
                  saveTarget === 'local'
                    ? 'bg-[#1a2922] border-[#24ad73] text-white'
                    : 'bg-[#11141a] border-[#292e3a] text-[#b4bcc9] hover:border-[#4b5568]'
                }`}
              >
                <div className="flex items-center gap-2 text-xs font-bold">
                  <HardDrive className="w-4 h-4 text-[#5ce09e]" />
                  Local Disk
                </div>
                <p className="text-[11px] text-[#848d9e] mt-1">
                  Offline SQLite in <span className="font-mono-num">saves/</span> with 3 rolling backups.
                </p>
              </button>

              <button
                type="button"
                onClick={() => {
                  setSaveTarget('gdrive');
                  setSaveModalError('');
                }}
                className={`p-3 rounded-[4px] border text-left cursor-pointer transition-colors ${
                  saveTarget === 'gdrive'
                    ? 'bg-[#172330] border-[#5ba0de] text-white'
                    : 'bg-[#11141a] border-[#292e3a] text-[#b4bcc9] hover:border-[#4b5568]'
                }`}
              >
                <div className="flex items-center gap-2 text-xs font-bold">
                  <Cloud className="w-4 h-4 text-[#6baee8]" />
                  Google Drive
                </div>
                <p className="text-[11px] text-[#848d9e] mt-1">
                  Saves locally &amp; syncs to <span className="font-mono-num">OpenFootballManager/</span>.
                </p>
              </button>
            </div>
          </div>

          {saveTarget === 'gdrive' && (
            <GoogleDriveConnectCard status={cloudStatus} onStatusChange={setCloudStatus} compact />
          )}

          {saveTarget !== prefs.defaultSaveStorage && (
            <label className="inline-flex items-center gap-2 text-xs text-[#b4bcc9] cursor-pointer">
              <input
                type="checkbox"
                checked={rememberTarget}
                onChange={(e) => setRememberTarget(e.target.checked)}
              />
              Set {saveTarget === 'gdrive' ? 'Google Drive' : 'Local Disk'} as my new default save location
            </label>
          )}

          {saveModalError && (
            <div className="p-2.5 bg-[#291517] border border-[#61272b] rounded-[3px] text-[#f0a5a8] text-xs">
              {saveModalError}
            </div>
          )}

          <div className="flex items-center justify-end gap-2 pt-1">
            <button
              type="button"
              onClick={() => setShowSaveModal(false)}
              className="ofm-btn py-1.5 px-3 text-xs"
            >
              Cancel
            </button>
            <button
              type="button"
              autoFocus
              disabled={savingCareer || (saveTarget === 'gdrive' && !cloudStatus?.connected)}
              onClick={executeSave}
              className="ofm-btn-primary py-1.5 px-4 text-xs"
            >
              {savingCareer
                ? saveTarget === 'gdrive'
                  ? 'Uploading to Drive...'
                  : 'Saving...'
                : saveTarget === 'gdrive'
                ? 'Save & Sync to Drive'
                : 'Save Locally'}
            </button>
          </div>
        </div>
      </dialog>

      <PreferencesDialog
        open={showPrefsModal}
        prefs={prefs}
        cloudStatus={cloudStatus}
        inCareer
        onCloudStatusChange={setCloudStatus}
        onSavePrefs={persistPrefs}
        onClose={() => setShowPrefsModal(false)}
      />

      {/* Native accessible Confirmation Modal before abandoning a live match */}
      <dialog
        ref={leaveDialogRef}
        aria-labelledby="leave-match-dialog-title"
        onClose={() => setConfirmLeaveMatch(false)}
        className="ofm-dialog"
      >
        <div className="ofm-panel p-5 bg-[#13161b] border border-[#61272b]">
          <h1 id="leave-match-dialog-title" className="text-base font-bold text-white">
            Abandon Live Match?
          </h1>
          <p className="text-xs text-[#b4bcc9] mt-2 leading-relaxed">
            Returning to the Main Menu now will discard this unfinished match and any unsaved progress since your last
            save.
          </p>
          <div className="mt-4 flex items-center justify-end gap-2">
            <button
              type="button"
              autoFocus
              onClick={() => setConfirmLeaveMatch(false)}
              className="ofm-btn py-1.5 px-3 text-xs"
            >
              Stay in Match
            </button>
            <button
              type="button"
              onClick={returnToMainMenu}
              className="px-3 py-1.5 rounded-[4px] bg-[#9c2a2e] hover:bg-[#b53338] border border-[#d95355] text-white text-xs font-bold cursor-pointer"
            >
              Leave to Main Menu
            </button>
          </div>
        </div>
      </dialog>
    </div>
  );
}
