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
  Play,
  LogOut,
} from 'lucide-react';
import { formatMoney, rpc } from './api';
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
} from './types';
import { ClubCrest } from './components/ClubCrest';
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

export default function App() {
  const [dashboard, setDashboard] = useState<DashboardData | null>(null);
  const [activePackId, setActivePackId] = useState<string>('default_world');
  const [engineVersion, setEngineVersion] = useState<string>('1.0.0');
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
  const [saveSlotName, setSaveSlotName] = useState<string>('');
  const [savingCareer, setSavingCareer] = useState<boolean>(false);
  const [saveModalError, setSaveModalError] = useState<string>('');
  const [cloudStatus, setCloudStatus] = useState<CloudStatus | null>(null);
  const [showCloudSetup, setShowCloudSetup] = useState<boolean>(false);
  const [cloudClientId, setCloudClientId] = useState<string>('');
  const [cloudClientSecret, setCloudClientSecret] = useState<string>('');
  const [cloudBusy, setCloudBusy] = useState<boolean>(false);

  const shortcutsDialogRef = useRef<HTMLDialogElement | null>(null);
  const leaveDialogRef = useRef<HTMLDialogElement | null>(null);
  const saveDialogRef = useRef<HTMLDialogElement | null>(null);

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
    window.setTimeout(() => setToast((cur) => (cur === msg ? '' : cur)), 3200);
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
  }, [activePackId]);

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
      showToast(
        `Season ${res.dashboard.season} underway — ${res.summary.tier1_champion} won the title & youth intake arrived.`
      );
    } catch (e: any) {
      showToast(e?.message || 'Season rollover failed');
    } finally {
      setAdvancingSeason(false);
    }
  };

  const navigate = async (nextTab: string) => {
    const t = nextTab as Tab;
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

  const startNextMatch = async () => {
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
    setSaveSlotName(`${dashboard.user_club.short_name.toLowerCase()}_career`);
    setSaveModalError('');
    setShowSaveModal(true);
    refreshCloudStatus();
  };

  const executeSave = async () => {
    if (!dashboard || savingCareer) return;
    const slot = saveSlotName.trim() || `${dashboard.user_club.short_name.toLowerCase()}_career`;
    setSavingCareer(true);
    setSaveModalError('');
    try {
      await rpc('save_career', { slot_name: slot });
      if (saveTarget === 'gdrive') {
        if (!window.ofmCloud) {
          throw new Error('Google Drive sync is available in the Electron desktop app.');
        }
        await window.ofmCloud.uploadSave({
          slotName: slot,
          meta: {
            user_club_name: dashboard.user_club.name,
            season: dashboard.season,
            current_matchday: dashboard.current_matchday,
            current_date: dashboard.current_date,
          },
        });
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

  const handleCloudConfigSave = async () => {
    if (!window.ofmCloud || cloudBusy) return;
    setCloudBusy(true);
    setSaveModalError('');
    try {
      const st = await window.ofmCloud.saveConfig({
        clientId: cloudClientId,
        clientSecret: cloudClientSecret,
      });
      setCloudStatus(st);
      setShowCloudSetup(false);
      showToast('Google Drive OAuth client saved locally.');
    } catch (e: any) {
      setSaveModalError(e?.message || 'Invalid OAuth configuration');
    } finally {
      setCloudBusy(false);
    }
  };

  const handleCloudConnect = async () => {
    if (!window.ofmCloud || cloudBusy) return;
    setCloudBusy(true);
    setSaveModalError('');
    try {
      const st = await window.ofmCloud.connect();
      setCloudStatus(st);
      showToast(`Connected to Google Drive${st.email ? ` (${st.email})` : ''}`);
    } catch (e: any) {
      setSaveModalError(e?.message || 'Google Drive sign-in failed');
    } finally {
      setCloudBusy(false);
    }
  };

  const handleCloudDisconnect = async () => {
    if (!window.ofmCloud || cloudBusy) return;
    setCloudBusy(true);
    try {
      const st = await window.ofmCloud.disconnect();
      setCloudStatus(st);
      showToast('Disconnected from Google Drive.');
    } finally {
      setCloudBusy(false);
    }
  };

  const returnToMainMenu = () => {
    resetCareerCaches();
    setDashboard(null);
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
      if (confirmLeaveMatch || showSaveModal) return;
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
  }, [dashboard, tab, showShortcuts, confirmLeaveMatch, showSaveModal]);

  if (!dashboard) {
    return (
      <StartScreen
        onEnterCareer={(d, packId) => {
          resetCareerCaches();
          if (packId) setActivePackId(packId);
          else if (Object.keys(clubsMap).length === 0) loadClubsVisuals(activePackId);
          setDashboard(d);
          setTab('dashboard');
        }}
      />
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

      {/* Top Command Bar with Subtle Club Atmosphere Wash */}
      <header
        className="h-[62px] flex items-stretch justify-between border-b border-[#292e3a] shrink-0"
        style={{
          background: `linear-gradient(90deg, ${uc.primary_color}26 0%, #151820 34%, #13161d 100%)`,
        }}
      >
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
              {dashboard.competition_name} ({dashboard.season}) • MD {dashboard.current_matchday} •{' '}
              {dashboard.current_date}
            </div>
          </div>
        </div>

        {/* Right Telemetry + Anchored Continue / Matchday Trigger */}
        <div className="flex items-stretch shrink-0">
          {toast && (
            <div
              title={toast}
              className="self-center mr-3 px-3 py-1.5 bg-[#1e222b] border-l-3 border-l-[#24ad73] border border-[#3b4252] rounded-[3px] text-[#f3f5f8] text-xs font-medium max-w-[280px] truncate"
            >
              {toast}
            </div>
          )}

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
              className="px-6 flex items-center gap-2.5 bg-gradient-to-b from-[#24ad73] to-[#1a8a5b] hover:brightness-110 disabled:opacity-35 text-white font-display text-lg font-bold uppercase tracking-[0.06em] border-l border-[#32c484] cursor-pointer transition-all"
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

      {/* Body: Flush Left Navigation Rail + Main Viewport */}
      <div className="flex-1 min-h-0 flex overflow-hidden">
        {tab !== 'match' && (
          <nav
            aria-label="Primary club navigation"
            className="w-[210px] shrink-0 bg-[#13161d] border-r border-[#292e3a] flex flex-col min-h-0"
          >
            <div className="py-2.5 flex-1 min-h-0 overflow-y-auto flex flex-col gap-0.5">
              {navItems.map(({ id, label, Icon }) => {
                const active = tab === id || (tab === 'profile' && id === 'squad');
                return (
                  <button
                    key={id}
                    type="button"
                    onClick={() => navigate(id)}
                    style={
                      active
                        ? {
                            boxShadow: `inset 3px 0 0 0 ${uc.primary_color}`,
                            background: `linear-gradient(90deg, ${uc.primary_color}22 0%, #1e232d 45%)`,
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
              onBack={() => navigate(previousTab)}
              onRefreshProfile={refreshProfileAndDashboard}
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
              onFinished={(nextDash) => {
                setDashboard(nextDash);
                setMatchInit(null);
                setTab('dashboard');
                showToast('Matchday completed & standings updated.');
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
        <div className="ofm-panel p-5 bg-[#151820] border border-[#3a4252]">
          <div className="flex items-center justify-between pb-2.5 border-b border-[#292e3a]">
            <h1
              id="shortcuts-dialog-title"
              className="font-display text-xl font-bold uppercase tracking-[0.05em] text-white"
            >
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
        <div className="ofm-panel p-5 bg-[#151820] border border-[#3a4252] space-y-4">
          <div className="flex items-center justify-between pb-2.5 border-b border-[#292e3a]">
            <h1
              id="save-career-dialog-title"
              className="font-display text-xl font-bold uppercase tracking-[0.05em] text-white"
            >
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
            <div className="p-3 bg-[#101319] border border-[#262b36] rounded-[4px] space-y-2.5 text-xs">
              {!window.ofmCloud ? (
                <div className="text-[#e0b248]">
                  Run the Electron desktop app (<span className="font-mono-num">./scripts/run_game.sh</span>) to enable
                  Google Drive cloud sync.
                </div>
              ) : cloudStatus?.connected ? (
                <div className="flex items-center justify-between gap-2">
                  <div className="min-w-0">
                    <div className="text-[#5ce09e] font-bold">Google Drive Connected</div>
                    <div className="text-[11px] text-[#9aa3b2] truncate">
                      {cloudStatus.email || 'Signed in with Google'}
                    </div>
                  </div>
                  <button
                    type="button"
                    disabled={cloudBusy}
                    onClick={handleCloudDisconnect}
                    className="ofm-btn py-1 px-2 text-[11px]"
                  >
                    Disconnect
                  </button>
                </div>
              ) : (
                <div className="space-y-2">
                  <div className="flex items-center justify-between gap-2">
                    <span className="text-[#c5ccd8]">
                      {cloudStatus?.configured
                        ? 'Sign in with Google to sync saves to your Drive.'
                        : 'Configure a Google Desktop OAuth Client ID to connect.'}
                    </span>
                    <button
                      type="button"
                      onClick={() => setShowCloudSetup((v) => !v)}
                      className="text-[11px] text-[#6baee8] hover:underline cursor-pointer shrink-0"
                    >
                      {showCloudSetup ? 'Hide Setup' : 'OAuth Setup'}
                    </button>
                  </div>
                  {cloudStatus?.configured && (
                    <button
                      type="button"
                      disabled={cloudBusy}
                      onClick={handleCloudConnect}
                      className="ofm-btn w-full py-1.5 text-xs text-[#6baee8]"
                    >
                      <Cloud className="w-3.5 h-3.5" />
                      {cloudBusy ? 'Waiting for Google Sign-In...' : 'Connect Google Drive'}
                    </button>
                  )}
                </div>
              )}

              {showCloudSetup && window.ofmCloud && (
                <div className="pt-2 border-t border-[#232833] space-y-2">
                  <p className="text-[11px] text-[#848d9e] leading-relaxed">
                    Create a free <strong>Desktop App</strong> OAuth Client ID in Google Cloud Console (enable Google
                    Drive API) or set <span className="font-mono-num">OFM_GDRIVE_CLIENT_ID</span>.
                  </p>
                  <input
                    type="text"
                    value={cloudClientId}
                    onChange={(e) => setCloudClientId(e.target.value)}
                    placeholder="xxxxxx.apps.googleusercontent.com"
                    className="ofm-input w-full font-mono-num text-xs"
                  />
                  <input
                    type="password"
                    value={cloudClientSecret}
                    onChange={(e) => setCloudClientSecret(e.target.value)}
                    placeholder="Client Secret (optional for Desktop OAuth)"
                    className="ofm-input w-full font-mono-num text-xs"
                  />
                  <button
                    type="button"
                    disabled={cloudBusy}
                    onClick={handleCloudConfigSave}
                    className="ofm-btn py-1 px-3 text-xs"
                  >
                    Save OAuth Client
                  </button>
                </div>
              )}
            </div>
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

      {/* Native accessible Confirmation Modal before abandoning a live match */}
      <dialog
        ref={leaveDialogRef}
        aria-labelledby="leave-match-dialog-title"
        onClose={() => setConfirmLeaveMatch(false)}
        className="ofm-dialog"
      >
        <div className="ofm-panel p-5 bg-[#151820] border border-[#7a2e32]">
          <h1
            id="leave-match-dialog-title"
            className="font-display text-xl font-bold uppercase tracking-[0.05em] text-white"
          >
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
