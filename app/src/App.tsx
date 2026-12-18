import React, { useEffect, useState } from 'react';
import {
  LayoutDashboard,
  Users,
  ClipboardList,
  Trophy,
  Award,
  CalendarDays,
  ArrowRightLeft,
  Building2,
  Save,
  Play,
  LogOut,
} from 'lucide-react';
import { formatMoney, rpc } from './api';
import type {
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

type Tab = 'dashboard' | 'squad' | 'profile' | 'tactics' | 'table' | 'cup' | 'fixtures' | 'transfers' | 'club_info' | 'match';

export default function App() {
  const [dashboard, setDashboard] = useState<DashboardData | null>(null);
  const [clubsMap, setClubsMap] = useState<
    Record<string, { short_name: string; primary_color: string; secondary_color: string }>
  >({});
  const [tab, setTab] = useState<Tab>('dashboard');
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

  const showToast = (msg: string) => {
    setToast(msg);
    window.setTimeout(() => setToast((cur) => (cur === msg ? '' : cur)), 3200);
  };

  useEffect(() => {
    rpc<{ clubs: ClubSummary[] }>('list_clubs_in_pack', { pack_id: 'default_world' })
      .then((res) => {
        const m: Record<string, { short_name: string; primary_color: string; secondary_color: string }> = {};
        for (const c of res.clubs) {
          m[c.id] = { short_name: c.short_name, primary_color: c.primary_color, secondary_color: c.secondary_color };
        }
        setClubsMap(m);
      })
      .catch(() => {});
  }, []);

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
      setDashboard(res.dashboard);
      showToast(
        `Welcome to Season ${res.dashboard.season}! ${res.summary.tier1_champion} won the title & youth intake arrived.`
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
    const data = await rpc<PlayerProfileData>('get_player_profile', { player_id: pid });
    setProfile(data);
    setTab('profile');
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

  const handleSave = async () => {
    if (!dashboard) return;
    const slot = `${dashboard.user_club.short_name.toLowerCase()}_career`;
    try {
      await rpc('save_career', { slot_name: slot });
      showToast(`Career saved to saves/${slot}.db`);
    } catch (e: any) {
      showToast(`Save failed: ${e?.message}`);
    }
  };

  if (!dashboard) {
    return (
      <StartScreen
        onEnterCareer={(d) => {
          setDashboard(d);
          setTab('dashboard');
        }}
      />
    );
  }

  const uc = dashboard.user_club;

  const navItems: { id: Tab; label: string; Icon: React.FC<{ className?: string }> }[] = [
    { id: 'dashboard', label: 'Manager Hub', Icon: LayoutDashboard },
    { id: 'squad', label: 'Squad', Icon: Users },
    { id: 'tactics', label: 'Tactics', Icon: ClipboardList },
    { id: 'table', label: 'League Tables', Icon: Trophy },
    { id: 'cup', label: 'Valoria FA Cup', Icon: Award },
    { id: 'fixtures', label: 'Schedule', Icon: CalendarDays },
    { id: 'transfers', label: 'Transfers', Icon: ArrowRightLeft },
    { id: 'club_info', label: 'Club Info', Icon: Building2 },
  ];

  return (
    <div
      className="h-full w-full flex flex-col bg-[#080c14] text-slate-100 overflow-hidden"
      style={
        {
          '--club-primary': uc.primary_color,
          '--club-secondary': uc.secondary_color,
        } as React.CSSProperties
      }
    >
      {/* Top Broadcast Header */}
      <header
        className="h-16 px-5 flex items-center justify-between gap-4 border-b border-slate-800/90 shrink-0"
        style={{
          background: `linear-gradient(90deg, ${uc.primary_color}2e 0%, rgba(12,18,32,0.98) 38%, rgba(12,18,32,0.98) 100%)`,
        }}
      >
        <div className="flex items-center gap-3.5 min-w-0">
          <ClubCrest
            clubId={uc.id}
            shortName={uc.short_name}
            primary={uc.primary_color}
            secondary={uc.secondary_color}
            size={40}
          />
          <div className="min-w-0">
            <div className="flex items-center gap-2.5">
              <h1 className="text-base font-extrabold text-white truncate">{uc.name}</h1>
              <span className="px-2 py-0.5 rounded bg-slate-800/90 border border-slate-700 text-[11px] font-bold text-emerald-300 tabular-nums">
                #{uc.league_position}
              </span>
            </div>
            <div className="text-xs text-slate-400 tabular-nums truncate">
              {dashboard.competition_name} ({dashboard.season}) • Matchday {dashboard.current_matchday} •{' '}
              {dashboard.current_date}
            </div>
          </div>
        </div>

        <div className="flex items-center gap-3 shrink-0">
          {toast && (
            <span className="px-3 py-1 rounded-lg bg-emerald-500/15 border border-emerald-500/35 text-emerald-200 text-xs font-semibold">
              {toast}
            </span>
          )}

          <div className="hidden lg:flex items-center gap-3 px-3.5 py-1.5 rounded-lg bg-slate-900/90 border border-slate-800 text-xs tabular-nums">
            <span className="text-slate-400">
              Budget <strong className="text-emerald-400">{formatMoney(uc.transfer_budget)}</strong>
            </span>
            <span className="text-slate-700">|</span>
            <span className="text-slate-400">
              Wages <strong className="text-sky-300">{formatMoney(uc.weekly_wage_bill)}</strong>/wk
            </span>
          </div>

          <button
            type="button"
            onClick={handleSave}
            className="inline-flex items-center gap-1.5 px-3 py-2 rounded-lg bg-slate-800 hover:bg-slate-700 border border-slate-700 text-xs font-semibold text-slate-200 cursor-pointer"
          >
            <Save className="w-3.5 h-3.5" />
            Save
          </button>

          <button
            type="button"
            onClick={() => {
              setDashboard(null);
              setMatchInit(null);
            }}
            title="Return to Main Menu"
            className="p-2 rounded-lg bg-slate-900 hover:bg-slate-800 border border-slate-800 text-slate-400 hover:text-white cursor-pointer"
          >
            <LogOut className="w-4 h-4" />
          </button>

          {tab !== 'match' && (
            <button
              type="button"
              disabled={!dashboard.next_fixture}
              onClick={startNextMatch}
              className="inline-flex items-center gap-2 px-4 py-2 rounded-xl bg-emerald-600 hover:bg-emerald-500 disabled:opacity-40 text-white font-bold text-xs shadow-lg shadow-emerald-950/60 cursor-pointer"
            >
              <Play className="w-3.5 h-3.5 fill-current" />
              {dashboard.next_fixture?.is_knockout
                ? `Play FA Cup (${dashboard.next_fixture.round_label || 'KO'})`
                : `Play Matchday ${dashboard.next_fixture?.matchday ?? ''}`}
            </button>
          )}
        </div>
      </header>

      {/* Body: Left Sidebar + Main Content */}
      <div className="flex-1 min-h-0 flex overflow-hidden">
        {tab !== 'match' && (
          <nav
            aria-label="Primary club navigation"
            className="w-52 shrink-0 bg-[#0b111e] border-r border-slate-800/80 p-3 flex flex-col gap-1"
          >
            {navItems.map(({ id, label, Icon }) => {
              const active = tab === id || (tab === 'profile' && id === 'squad');
              return (
                <button
                  key={id}
                  type="button"
                  onClick={() => navigate(id)}
                  className={`w-full px-3.5 py-2.5 rounded-xl flex items-center gap-3 text-xs font-bold transition-all cursor-pointer ${
                    active
                      ? 'bg-sky-500/18 text-sky-200 border border-sky-400/40 shadow-sm'
                      : 'text-slate-400 hover:text-slate-100 hover:bg-slate-800/50 border border-transparent'
                  }`}
                >
                  <Icon className={`w-4 h-4 ${active ? 'text-sky-300' : 'text-slate-500'}`} />
                  {label}
                </button>
              );
            })}

            <div className="mt-auto p-3 rounded-xl bg-slate-900/70 border border-slate-800/80 text-[11px] text-slate-500">
              <div className="font-bold text-slate-300">Open Football Manager</div>
              <div className="mt-0.5">v0.4.0 • Seed #{dashboard.seed}</div>
            </div>
          </nav>
        )}

        <main className="flex-1 min-w-0 min-h-0 p-4 overflow-hidden">
          {tab === 'dashboard' && (
            <DashboardView
              data={dashboard}
              clubsMap={clubsMap}
              onPlayMatch={startNextMatch}
              onAdvanceSeason={handleAdvanceSeason}
              advancingSeason={advancingSeason}
              onNavigate={navigate}
            />
          )}
          {tab === 'squad' && (
            <SquadView clubName={uc.name} players={squad} onSelectPlayer={openProfile} />
          )}
          {tab === 'profile' && profile && (
            <PlayerProfileView
              profile={profile}
              onBack={() => navigate('squad')}
              onRefreshProfile={openProfile}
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
          {tab === 'club_info' && <ClubInfoView />}
          {tab === 'match' && matchInit && (
            <MatchView
              initData={matchInit}
              onFinished={(nextDash) => {
                setDashboard(nextDash);
                setMatchInit(null);
                setTab('dashboard');
                showToast('Matchday completed & standings updated!');
              }}
            />
          )}
        </main>
      </div>
    </div>
  );
}
