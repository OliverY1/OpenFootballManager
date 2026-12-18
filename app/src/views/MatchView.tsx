import React, { useEffect, useRef, useState } from 'react';
import {
  Play,
  Pause,
  FastForward,
  Eye,
  Activity,
  SlidersHorizontal,
  ArrowLeftRight,
  RotateCcw,
  Megaphone,
  CloudRain,
  Wind,
  Sun,
} from 'lucide-react';
import { rpc } from '../api';
import type { MatchEvent, MatchInitData, MatchSnapshot, MatchStatsReport, TeamTactics } from '../types';
import { ClubCrest } from '../components/ClubCrest';

interface MatchViewProps {
  initData: MatchInitData;
  onFinished: (dashboard: any) => void;
}

const PITCH_L = 105;
const PITCH_W = 68;
const GOAL_W = 7.32;

const MENTALITIES = ['VeryDefensive', 'Defensive', 'Balanced', 'Attacking', 'VeryAttacking'];
const DEF_LINES = ['VeryLow', 'Low', 'Standard', 'High', 'VeryHigh'];
const PRESSINGS = ['LowBlock', 'MidBlock', 'Balanced', 'HighPress', 'Gegenpress'];
const DIRECTNESS = ['Short', 'Balanced', 'Direct'];
const TEMPOS = ['Slow', 'Standard', 'High'];

function colorDistHex(a: string, b: string): number {
  const parse = (hex: string) => {
    const h = hex.replace('#', '');
    return [parseInt(h.slice(0, 2), 16) || 0, parseInt(h.slice(2, 4), 16) || 0, parseInt(h.slice(4, 6), 16) || 0];
  };
  const [r1, g1, b1] = parse(a);
  const [r2, g2, b2] = parse(b);
  return Math.hypot(r1 - r2, g1 - g2, b1 - b2) / 255;
}

export const MatchView: React.FC<MatchViewProps> = ({ initData, onFinished }) => {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const prevSnapRef = useRef<MatchSnapshot>(initData.snapshot);
  const currSnapRef = useRef<MatchSnapshot>(initData.snapshot);
  const interpStartRef = useRef<number>(performance.now());
  const interpDurRef = useRef<number>(100);
  const camRef = useRef<{ x: number; y: number }>({ x: PITCH_L / 2, y: PITCH_W / 2 });
  const trailRef = useRef<{ x: number; y: number }[]>([]);
  const ringBufferRef = useRef<MatchSnapshot[]>([initData.snapshot]);
  const lastGoalClipRef = useRef<MatchSnapshot[]>([]);

  const [snap, setSnap] = useState<MatchSnapshot>(initData.snapshot);
  const [isPlaying, setIsPlaying] = useState<boolean>(false); // Start paused briefly for optional Pre-Match Team Talk or instant Kickoff!
  const [speed, setSpeed] = useState<number>(4);
  const [highlightMode, setHighlightMode] = useState<'full' | 'extended' | 'key'>('extended');
  const [isReplaying, setIsReplaying] = useState<boolean>(false);
  const [hasGoalReplay, setHasGoalReplay] = useState<boolean>(false);
  const [zoom, setZoom] = useState<number>(1.0);
  const [showNames, setShowNames] = useState<boolean>(true);
  const [showStamina, setShowStamina] = useState<boolean>(true);
  const [showLines, setShowLines] = useState<boolean>(false);
  const [activeTab, setActiveTab] = useState<'commentary' | 'stats' | 'tactics' | 'subs'>('commentary');
  const [commentary, setCommentary] = useState<MatchEvent[]>(initData.snapshot.new_events || []);
  const [stats, setStats] = useState<MatchStatsReport | null>(null);
  const [bench, setBench] = useState(initData.user_bench);
  const [tactics, setTactics] = useState<TeamTactics>(initData.user_tactics);
  const [subOut, setSubOut] = useState<string>('');
  const [subIn, setSubIn] = useState<string>(initData.user_bench[0]?.id || '');
  const [subMsg, setSubMsg] = useState<string>('');
  const [tacMsg, setTacMsg] = useState<string>('');
  const [talkMsg, setTalkMsg] = useState<string>('Deliver a Pre-Match Team Talk or press Play to kick off.');
  const [goalBanner, setGoalBanner] = useState<string | null>(null);
  const [htPrompted, setHtPrompted] = useState<boolean>(false);

  const hc = initData.home_club;
  const ac = initData.away_club;
  const awayKitPrimary = colorDistHex(hc.primary_color, ac.primary_color) < 0.35 ? ac.secondary_color : ac.primary_color;
  const awayKitText = colorDistHex(hc.primary_color, ac.primary_color) < 0.35 ? '#0f172a' : ac.secondary_color;

  const optsRef = useRef({ zoom, showNames, showStamina, showLines });
  optsRef.current = { zoom, showNames, showStamina, showLines };

  const startReplay = (clip: MatchSnapshot[]) => {
    if (clip.length < 3) return;
    setIsReplaying(true);
    let idx = 0;
    const playNext = () => {
      if (idx >= clip.length) {
        setIsReplaying(false);
        return;
      }
      prevSnapRef.current = clip[Math.max(0, idx - 1)];
      currSnapRef.current = clip[idx];
      interpStartRef.current = performance.now();
      interpDurRef.current = 115; // 0.65x broadcast slow-motion
      idx += 1;
      window.setTimeout(playNext, 115);
    };
    playNext();
  };

  const ingestSnapshot = (next: MatchSnapshot, durMs: number) => {
    prevSnapRef.current = currSnapRef.current;
    currSnapRef.current = next;
    interpStartRef.current = performance.now();
    interpDurRef.current = Math.max(40, durMs);
    setSnap(next);

    ringBufferRef.current.push(next);
    if (ringBufferRef.current.length > 42) ringBufferRef.current.shift();

    trailRef.current.push({ x: next.ball.x, y: next.ball.y });
    if (trailRef.current.length > 16) trailRef.current.shift();

    if (next.new_events && next.new_events.length > 0) {
      const meaningful = next.new_events.filter((e) => e.commentary && e.commentary.trim() !== '');
      if (meaningful.length > 0) {
        setCommentary((prev) => [...meaningful.reverse(), ...prev].slice(0, 120));
      }
      for (const ev of next.new_events) {
        if (typeof ev.kind === 'object' && ev.kind !== null && 'Goal' in ev.kind) {
          setGoalBanner(ev.commentary);
          lastGoalClipRef.current = [...ringBufferRef.current];
          setHasGoalReplay(true);
          window.setTimeout(() => setGoalBanner(null), 3400);
          if (highlightMode !== 'full') {
            startReplay(lastGoalClipRef.current);
          }
        }
      }
    }
    if (!htPrompted && next.half === 2 && next.minute === 45) {
      setHtPrompted(true);
      setIsPlaying(false);
      setTalkMsg('Half-Time! Deliver a Half-Time Team Talk or adjust tactics before the 2nd half.');
    }
    if (next.is_finished) {
      setIsPlaying(false);
      rpc<MatchStatsReport>('match_get_stats').then(setStats).catch(() => {});
    }
  };

  // Simulation step ticker calling Rust `ofm-bridge` with Broadcast Highlight Mode pacing
  useEffect(() => {
    if (!isPlaying || snap.is_finished || isReplaying) return;
    let cancelled = false;
    let timerId: number;

    const tickLoop = async () => {
      if (cancelled) return;
      const stepMs = 70;
      const curHighlight = Boolean(currSnapRef.current.is_highlight_moment);
      let effectiveSpeed = speed;
      if (highlightMode === 'extended') {
        effectiveSpeed = curHighlight ? Math.min(speed, 2.5) : Math.max(speed, 18);
      } else if (highlightMode === 'key') {
        const bx = currSnapRef.current.ball.x;
        const nearBox = bx < 22 || bx > PITCH_L - 22;
        effectiveSpeed = curHighlight && nearBox ? Math.min(speed, 2.0) : Math.max(speed, 28);
      }
      const ticks = Math.max(1, Math.min(240, Math.round((stepMs / 1000) * 10 * effectiveSpeed)));
      try {
        const next = await rpc<MatchSnapshot>('match_step', { ticks });
        if (!cancelled) {
          ingestSnapshot(next, stepMs);
        }
      } catch {
        setIsPlaying(false);
        return;
      }
      if (!cancelled) {
        timerId = window.setTimeout(tickLoop, stepMs);
      }
    };
    timerId = window.setTimeout(tickLoop, 50);
    return () => {
      cancelled = true;
      window.clearTimeout(timerId);
    };
  }, [isPlaying, speed, highlightMode, isReplaying, snap.is_finished]);

  // Periodic live stats refresh
  useEffect(() => {
    const refresh = () => {
      rpc<MatchStatsReport>('match_get_stats').then(setStats).catch(() => {});
    };
    refresh();
    const id = window.setInterval(refresh, 1400);
    return () => window.clearInterval(id);
  }, []);

  // Keep default subOut synced to most fatigued outfield user player
  useEffect(() => {
    const userOnPitch = snap.players
      .filter((p) => p.team === initData.user_side && !p.sent_off && p.slot_index !== 0)
      .sort((a, b) => a.stamina - b.stamina);
    if (!subOut && userOnPitch.length > 0) {
      setSubOut(userOnPitch[0].id);
    }
  }, [snap.players, initData.user_side, subOut]);

  // 60 FPS High-DPI Canvas 2D Broadcast Pitch Renderer
  useEffect(() => {
    let rafId = 0;

    const drawFrame = (now: number) => {
      const canvas = canvasRef.current;
      if (canvas) {
        const rect = canvas.getBoundingClientRect();
        const dpr = window.devicePixelRatio || 1;
        const targetW = Math.max(1, Math.floor(rect.width * dpr));
        const targetH = Math.max(1, Math.floor(rect.height * dpr));
        if (canvas.width !== targetW || canvas.height !== targetH) {
          canvas.width = targetW;
          canvas.height = targetH;
        }
        const ctx = canvas.getContext('2d');
        if (ctx) {
          ctx.save();
          ctx.scale(dpr, dpr);
          const w = rect.width;
          const h = rect.height;

          const prev = prevSnapRef.current;
          const curr = currSnapRef.current;
          const t = Math.max(0, Math.min(1, (now - interpStartRef.current) / interpDurRef.current));
          const { zoom: z, showNames: sNames, showStamina: sStam, showLines: sLines } = optsRef.current;

          const bx = prev.ball.x + (curr.ball.x - prev.ball.x) * t;
          const by = prev.ball.y + (curr.ball.y - prev.ball.y) * t;
          const bz = prev.ball.z + (curr.ball.z - prev.ball.z) * t;

          // Smooth camera target
          const targetCamX = z > 1.05 ? bx : PITCH_L / 2;
          const targetCamY = z > 1.05 ? by : PITCH_W / 2;
          camRef.current.x += (targetCamX - camRef.current.x) * 0.1;
          camRef.current.y += (targetCamY - camRef.current.y) * 0.1;

          const pad = 24;
          const baseScale = Math.min((w - pad * 2) / (PITCH_L + 5), (h - pad * 2) / (PITCH_W + 5));
          const scale = baseScale * z;
          const ox = w / 2 - camRef.current.x * scale;
          const oy = h / 2 - camRef.current.y * scale;
          const w2s = (wx: number, wy: number) => ({ x: ox + wx * scale, y: oy + wy * scale });

          // 1. Stadium apron & subtle broadcast vignette
          ctx.fillStyle = '#091911';
          ctx.fillRect(0, 0, w, h);

          const tl = w2s(0, 0);
          const br = w2s(PITCH_L, PITCH_W);
          const pw = br.x - tl.x;
          const ph = br.y - tl.y;

          ctx.fillStyle = '#144425';
          ctx.fillRect(tl.x - scale * 2.4, tl.y - scale * 2.4, pw + scale * 4.8, ph + scale * 4.8);

          // 2. Lush mown emerald grass stripes
          const stripes = 14;
          const sw = pw / stripes;
          for (let i = 0; i < stripes; i++) {
            ctx.fillStyle = i % 2 === 0 ? '#1b6333' : '#21713b';
            ctx.fillRect(tl.x + i * sw, tl.y, sw + 0.6, ph);
          }

          // Stadium floodlight subtle glow
          const grad = ctx.createRadialGradient(w / 2, h / 2, ph * 0.1, w / 2, h / 2, Math.max(w, h) * 0.72);
          grad.addColorStop(0, 'rgba(255,255,255,0.05)');
          grad.addColorStop(1, 'rgba(0,0,0,0.28)');
          ctx.fillStyle = grad;
          ctx.fillRect(0, 0, w, h);

          // 3. Crisp FIFA markings
          ctx.strokeStyle = 'rgba(248,250,252,0.86)';
          ctx.lineWidth = Math.max(1.3, scale * 0.16);
          ctx.strokeRect(tl.x, tl.y, pw, ph);

          // Halfway line & center circle
          const midTop = w2s(PITCH_L / 2, 0);
          const midBot = w2s(PITCH_L / 2, PITCH_W);
          const center = w2s(PITCH_L / 2, PITCH_W / 2);
          ctx.beginPath();
          ctx.moveTo(midTop.x, midTop.y);
          ctx.lineTo(midBot.x, midBot.y);
          ctx.stroke();

          ctx.beginPath();
          ctx.arc(center.x, center.y, 9.15 * scale, 0, Math.PI * 2);
          ctx.stroke();

          ctx.fillStyle = 'rgba(248,250,252,0.9)';
          ctx.beginPath();
          ctx.arc(center.x, center.y, Math.max(2.2, scale * 0.3), 0, Math.PI * 2);
          ctx.fill();

          // Penalty areas, 6-yard boxes, penalty spots & arcs
          const penY = (PITCH_W - 40.32) / 2;
          const sixY = (PITCH_W - 18.32) / 2;
          const lPen = w2s(0, penY);
          const rPen = w2s(PITCH_L - 16.5, penY);
          const lSix = w2s(0, sixY);
          const rSix = w2s(PITCH_L - 5.5, sixY);
          ctx.strokeRect(lPen.x, lPen.y, 16.5 * scale, 40.32 * scale);
          ctx.strokeRect(rPen.x, rPen.y, 16.5 * scale, 40.32 * scale);
          ctx.strokeRect(lSix.x, lSix.y, 5.5 * scale, 18.32 * scale);
          ctx.strokeRect(rSix.x, rSix.y, 5.5 * scale, 18.32 * scale);

          const lpSpot = w2s(11, PITCH_W / 2);
          const rpSpot = w2s(PITCH_L - 11, PITCH_W / 2);
          for (const sp of [lpSpot, rpSpot]) {
            ctx.beginPath();
            ctx.arc(sp.x, sp.y, Math.max(2, scale * 0.25), 0, Math.PI * 2);
            ctx.fill();
          }
          ctx.beginPath();
          ctx.arc(lpSpot.x, lpSpot.y, 9.15 * scale, -0.92, 0.92);
          ctx.stroke();
          ctx.beginPath();
          ctx.arc(rpSpot.x, rpSpot.y, 9.15 * scale, Math.PI - 0.92, Math.PI + 0.92);
          ctx.stroke();

          // Goals & net shading
          const gY = (PITCH_W - GOAL_W) / 2;
          const lg = w2s(-2.3, gY);
          const rg = w2s(PITCH_L, gY);
          ctx.fillStyle = 'rgba(255,255,255,0.16)';
          ctx.fillRect(lg.x, lg.y, 2.3 * scale, GOAL_W * scale);
          ctx.fillRect(rg.x, rg.y, 2.3 * scale, GOAL_W * scale);
          ctx.strokeStyle = '#ffffff';
          ctx.lineWidth = Math.max(1.8, scale * 0.22);
          ctx.strokeRect(lg.x, lg.y, 2.3 * scale, GOAL_W * scale);
          ctx.strokeRect(rg.x, rg.y, 2.3 * scale, GOAL_W * scale);

          // Build interpolated player map
          const prevMap = new Map(prev.players.map((p) => [p.id, p]));
          const players = curr.players.map((cp) => {
            const pp = prevMap.get(cp.id) || cp;
            let da = cp.facing - pp.facing;
            while (da > Math.PI) da -= Math.PI * 2;
            while (da < -Math.PI) da += Math.PI * 2;
            return {
              ...cp,
              x: pp.x + (cp.x - pp.x) * t,
              y: pp.y + (cp.y - pp.y) * t,
              facing: pp.facing + da * t,
            };
          });

          // 4. Optional Tactical Shape Lines
          if (sLines) {
            ctx.save();
            ctx.setLineDash([6, 5]);
            ctx.lineWidth = 1.8;
            for (const team of ['Home', 'Away'] as const) {
              ctx.strokeStyle = team === 'Home' ? 'rgba(56,189,248,0.65)' : 'rgba(251,146,60,0.65)';
              const defs = players
                .filter((p) => p.team === team && !p.sent_off && p.slot_index >= 1 && p.slot_index <= 4)
                .sort((a, b) => a.y - b.y);
              const mids = players
                .filter((p) => p.team === team && !p.sent_off && p.slot_index >= 5 && p.slot_index <= 7)
                .sort((a, b) => a.y - b.y);
              for (const grp of [defs, mids]) {
                if (grp.length >= 2) {
                  ctx.beginPath();
                  grp.forEach((p, idx) => {
                    const pt = w2s(p.x, p.y);
                    if (idx === 0) ctx.moveTo(pt.x, pt.y);
                    else ctx.lineTo(pt.x, pt.y);
                  });
                  ctx.stroke();
                }
              }
            }
            ctx.restore();
          }

          // 5. Ball motion trail
          const trail = trailRef.current;
          for (let i = 1; i < trail.length; i++) {
            const p0 = w2s(trail[i - 1].x, trail[i - 1].y);
            const p1 = w2s(trail[i].x, trail[i].y);
            const alpha = (i / trail.length) * 0.4;
            ctx.strokeStyle =
              Math.abs(curr.ball.spin || 0) > 1.5
                ? `rgba(56, 189, 248, ${alpha})`
                : `rgba(255, 255, 255, ${alpha})`;
            ctx.lineWidth = Math.max(1.5, scale * 0.25);
            ctx.beginPath();
            ctx.moveTo(p0.x, p0.y);
            ctx.lineTo(p1.x, p1.y);
            ctx.stroke();
          }

          // 6. Draw 22 Players
          const pRadius = Math.max(8, Math.min(16, scale * 1.35));
          for (const p of players) {
            if (p.sent_off) continue;
            const pt = w2s(p.x, p.y);
            const isHome = p.team === 'Home';
            const fill = isHome ? hc.primary_color : awayKitPrimary;
            const fg = isHome ? hc.secondary_color : awayKitText;
            const isGk = p.slot_index === 0;

            // Shadow
            ctx.fillStyle = 'rgba(0,0,0,0.38)';
            ctx.beginPath();
            ctx.arc(pt.x + 1.5, pt.y + 2.5, pRadius, 0, Math.PI * 2);
            ctx.fill();

            // Ball carrier golden halo
            if (p.has_ball) {
              ctx.strokeStyle = '#fde047';
              ctx.lineWidth = 2.6;
              ctx.beginPath();
              ctx.arc(pt.x, pt.y, pRadius + 4.5, 0, Math.PI * 2);
              ctx.stroke();
            }

            // Facing chevron
            const tipX = pt.x + Math.cos(p.facing) * (pRadius + 4.5);
            const tipY = pt.y + Math.sin(p.facing) * (pRadius + 4.5);
            const lX = pt.x + Math.cos(p.facing + 2.35) * (pRadius * 0.7);
            const lY = pt.y + Math.sin(p.facing + 2.35) * (pRadius * 0.7);
            const rX = pt.x + Math.cos(p.facing - 2.35) * (pRadius * 0.7);
            const rY = pt.y + Math.sin(p.facing - 2.35) * (pRadius * 0.7);
            ctx.fillStyle = fg;
            ctx.beginPath();
            ctx.moveTo(tipX, tipY);
            ctx.lineTo(lX, lY);
            ctx.lineTo(rX, rY);
            ctx.closePath();
            ctx.fill();

            // Kit circle
            ctx.fillStyle = fill;
            ctx.beginPath();
            ctx.arc(pt.x, pt.y, pRadius, 0, Math.PI * 2);
            ctx.fill();
            ctx.strokeStyle = isGk ? '#facc15' : 'rgba(255,255,255,0.92)';
            ctx.lineWidth = isGk ? 2.2 : 1.6;
            ctx.stroke();

            // Stamina arc
            if (sStam) {
              const stam = Math.max(0, Math.min(1, p.stamina));
              ctx.strokeStyle = stam > 0.65 ? '#22c55e' : stam > 0.42 ? '#f59e0b' : '#ef4444';
              ctx.lineWidth = 2;
              ctx.beginPath();
              ctx.arc(pt.x, pt.y, pRadius + 2.4, -Math.PI / 2, -Math.PI / 2 + Math.PI * 2 * stam);
              ctx.stroke();
            }

            // Yellow card badge
            if (p.yellow_cards > 0) {
              ctx.fillStyle = '#facc15';
              ctx.fillRect(pt.x + pRadius * 0.55, pt.y - pRadius * 1.05, 5, 7);
            }

            // Shirt number
            ctx.fillStyle = fg;
            ctx.font = `800 ${Math.round(pRadius * 0.92)}px Inter, system-ui, sans-serif`;
            ctx.textAlign = 'center';
            ctx.textBaseline = 'middle';
            ctx.fillText(String(p.shirt_number), pt.x, pt.y + 0.5);

            // Surname pill
            if (sNames) {
              const surname = p.name.split(' ').slice(-1)[0];
              ctx.font = '600 10px Inter, system-ui, sans-serif';
              const tw = ctx.measureText(surname).width;
              ctx.fillStyle = 'rgba(8,12,20,0.78)';
              ctx.beginPath();
              ctx.roundRect(pt.x - tw / 2 - 4, pt.y + pRadius + 4, tw + 8, 13, 3);
              ctx.fill();
              ctx.fillStyle = '#f8fafc';
              ctx.fillText(surname, pt.x, pt.y + pRadius + 10.5);
            }
          }

          // 7. 3D Ball with ground shadow & height lift
          const bGround = w2s(bx, by);
          const baseBr = Math.max(4.4, Math.min(7.8, scale * 0.58));
          const lift = bz * scale * 0.55;
          const brRad = baseBr * (1 + Math.min(0.75, bz * 0.085));

          ctx.fillStyle = 'rgba(0,0,0,0.42)';
          ctx.beginPath();
          ctx.arc(bGround.x + bz * 1.4, bGround.y + bz * 1.4 + 1.5, baseBr, 0, Math.PI * 2);
          ctx.fill();

          ctx.fillStyle = '#ffffff';
          ctx.beginPath();
          ctx.arc(bGround.x, bGround.y - lift, brRad, 0, Math.PI * 2);
          ctx.fill();
          ctx.strokeStyle = '#0f172a';
          ctx.lineWidth = 1.6;
          ctx.stroke();

          ctx.fillStyle = '#1e293b';
          ctx.beginPath();
          ctx.arc(bGround.x, bGround.y - lift, brRad * 0.34, 0, Math.PI * 2);
          ctx.fill();

          // 8. Atmospheric Weather Particle Overlay (Rain / Snow)
          const weather = curr.conditions?.weather;
          if (weather === 'LightRain' || weather === 'HeavyRain' || weather === 'Snow') {
            const count = weather === 'HeavyRain' ? 85 : weather === 'LightRain' ? 42 : 48;
            ctx.save();
            ctx.strokeStyle = weather === 'Snow' ? 'rgba(241,245,249,0.55)' : 'rgba(186,230,253,0.28)';
            ctx.fillStyle = 'rgba(241,245,249,0.55)';
            ctx.lineWidth = weather === 'HeavyRain' ? 1.3 : 1.0;
            const tSec = now * 0.001;
            for (let i = 0; i < count; i++) {
              const rx = ((i * 97.3 + tSec * (weather === 'Snow' ? 35 : 180)) % w);
              const ry = ((i * 53.7 + tSec * (weather === 'Snow' ? 65 : 420)) % h);
              if (weather === 'Snow') {
                ctx.beginPath();
                ctx.arc(rx, ry, 1.8, 0, Math.PI * 2);
                ctx.fill();
              } else {
                ctx.beginPath();
                ctx.moveTo(rx, ry);
                ctx.lineTo(rx - 4, ry + 11);
                ctx.stroke();
              }
            }
            ctx.restore();
          }

          ctx.restore();
        }
      }
      rafId = requestAnimationFrame(drawFrame);
    };

    rafId = requestAnimationFrame(drawFrame);
    return () => cancelAnimationFrame(rafId);
  }, [hc, awayKitPrimary, awayKitText]);

  const sendTeamTalk = async (kind: string) => {
    try {
      const res = await rpc<{ ok: boolean; message: string }>('match_team_talk', { kind });
      setTalkMsg(res.message);
    } catch (e: any) {
      setTalkMsg(e?.message || 'Team talk unavailable right now');
    }
  };

  const renderShotMap = () => {
    const shots = stats?.shots_log || [];
    return (
      <div className="p-3 rounded-xl bg-slate-950/70 border border-slate-800">
        <div className="flex items-center justify-between text-[10px] uppercase tracking-wider text-slate-400 mb-1.5">
          <span>Interactive Shot Map</span>
          <span className="tabular-nums">{shots.length} shots</span>
        </div>
        <svg viewBox="0 0 210 136" className="w-full h-32 rounded-lg bg-[#144525] border border-emerald-800/60">
          <rect x="4" y="4" width="202" height="128" fill="none" stroke="rgba(255,255,255,0.4)" strokeWidth="1" />
          <line x1="105" y1="4" x2="105" y2="132" stroke="rgba(255,255,255,0.35)" strokeWidth="1" />
          <circle cx="105" cy="68" r="16" fill="none" stroke="rgba(255,255,255,0.35)" strokeWidth="1" />
          <rect x="4" y="30" width="32" height="76" fill="none" stroke="rgba(255,255,255,0.35)" strokeWidth="1" />
          <rect x="174" y="30" width="32" height="76" fill="none" stroke="rgba(255,255,255,0.35)" strokeWidth="1" />
          {shots.map((s, idx) => {
            const sx = 4 + (s.x / PITCH_L) * 202;
            const sy = 4 + (s.y / PITCH_W) * 128;
            const rad = 2.6 + Math.min(5.5, s.xg * 14);
            const col = s.team === 'Home' ? '#38bdf8' : '#f59e0b';
            return (
              <circle
                key={idx}
                cx={sx}
                cy={sy}
                r={rad}
                fill={s.is_goal ? '#22c55e' : col}
                fillOpacity={s.is_goal ? 0.95 : s.on_target ? 0.65 : 0.25}
                stroke={s.is_goal ? '#ffffff' : col}
                strokeWidth={s.is_goal ? 1.5 : 1}
              >
                <title>
                  {s.minute}' {s.player_name} — xG {s.xg.toFixed(2)} ({s.is_goal ? 'GOAL' : s.on_target ? 'On Target' : 'Off Target'})
                </title>
              </circle>
            );
          })}
        </svg>
      </div>
    );
  };

  const applyLiveTactics = async (key: keyof TeamTactics['instructions'], val: string) => {
    const next: TeamTactics = { ...tactics, instructions: { ...tactics.instructions, [key]: val } };
    setTactics(next);
    try {
      await rpc('match_set_tactics', { tactics: next });
      setTacMsg(`Shouted touchline change: ${val}`);
    } catch (e: any) {
      setTacMsg(`Error: ${e?.message}`);
    }
  };

  const makeSub = async () => {
    if (!subOut || !subIn) return;
    try {
      const res = await rpc<{ ok: boolean; user_bench: typeof bench; snapshot: MatchSnapshot }>(
        'match_make_substitution',
        { player_out_id: subOut, player_in_id: subIn }
      );
      setBench(res.user_bench);
      setSubIn(res.user_bench[0]?.id || '');
      ingestSnapshot(res.snapshot, 60);
      setSubMsg('Substitution completed!');
    } catch (e: any) {
      setSubMsg(e?.message || 'Substitution failed');
    }
  };

  const finishMatch = async () => {
    setIsPlaying(false);
    const res = await rpc<{ dashboard: any }>('match_finish');
    onFinished(res.dashboard);
  };

  const userOnPitch = snap.players
    .filter((p) => p.team === initData.user_side && !p.sent_off)
    .sort((a, b) => a.stamina - b.stamina);
  const subsUsed = initData.user_side === 'Home' ? snap.home_subs_used : snap.away_subs_used;

  // Build cumulative xG timeline points for SVG chart
  const renderXgChart = () => {
    const shots = stats?.shots_log || [];
    const buildSeries = (team: 'Home' | 'Away') => {
      let acc = 0;
      const pts: { m: number; xg: number; goal: boolean }[] = [{ m: 0, xg: 0, goal: false }];
      for (const s of shots) {
        if (s.team === team) {
          pts.push({ m: s.minute, xg: acc, goal: false });
          acc += s.xg;
          pts.push({ m: s.minute, xg: acc, goal: s.is_goal });
        }
      }
      pts.push({ m: Math.max(snap.minute, 1), xg: acc, goal: false });
      return { pts, total: acc };
    };
    const hS = buildSeries('Home');
    const aS = buildSeries('Away');
    const maxXg = Math.max(1.5, hS.total, aS.total) * 1.15;
    const toX = (m: number) => 24 + (Math.min(95, m) / 95) * 260;
    const toY = (v: number) => 96 - (v / maxXg) * 80;
    const pathOf = (pts: { m: number; xg: number }[]) =>
      pts.map((p, i) => `${i === 0 ? 'M' : 'L'}${toX(p.m).toFixed(1)},${toY(p.xg).toFixed(1)}`).join(' ');

    return (
      <div className="p-3 rounded-xl bg-slate-950/70 border border-slate-800">
        <div className="flex items-center justify-between text-[10px] uppercase tracking-wider text-slate-400 mb-1.5">
          <span>Live xG Timeline</span>
          <span className="tabular-nums">
            <span className="text-sky-400 font-bold">{hc.short_name} {hS.total.toFixed(2)}</span>
            {' • '}
            <span className="text-amber-400 font-bold">{ac.short_name} {aS.total.toFixed(2)}</span>
          </span>
        </div>
        <svg viewBox="0 0 295 110" className="w-full h-28">
          <line x1="24" y1="96" x2="284" y2="96" stroke="rgba(148,163,184,0.25)" strokeWidth="1" />
          <line x1={toX(45)} y1="12" x2={toX(45)} y2="96" stroke="rgba(148,163,184,0.18)" strokeDasharray="3 3" />
          <path d={pathOf(hS.pts)} fill="none" stroke="#38bdf8" strokeWidth="2.2" />
          <path d={pathOf(aS.pts)} fill="none" stroke="#f59e0b" strokeWidth="2.2" />
          {hS.pts.filter((p) => p.goal).map((p, i) => (
            <circle key={`hg-${i}`} cx={toX(p.m)} cy={toY(p.xg)} r="3.6" fill="#38bdf8" stroke="#fff" strokeWidth="1.2" />
          ))}
          {aS.pts.filter((p) => p.goal).map((p, i) => (
            <circle key={`ag-${i}`} cx={toX(p.m)} cy={toY(p.xg)} r="3.6" fill="#f59e0b" stroke="#fff" strokeWidth="1.2" />
          ))}
          <text x="24" y="107" fill="#64748b" fontSize="8">0'</text>
          <text x={toX(45) - 6} y="107" fill="#64748b" fontSize="8">45'</text>
          <text x={toX(90) - 8} y="107" fill="#64748b" fontSize="8">90'</text>
        </svg>
      </div>
    );
  };

  return (
    <div className="h-full flex flex-col gap-3 min-h-0">
      {/* Broadcast Scorebug */}
      <div className="fm-card px-5 py-3 flex items-center justify-between gap-4 shrink-0">
        <div className="flex items-center gap-3 flex-1 justify-end">
          <span className="text-base font-extrabold text-white">{hc.name}</span>
          <ClubCrest clubId={hc.id} shortName={hc.short_name} primary={hc.primary_color} secondary={hc.secondary_color} size={36} />
        </div>

        <div className="flex flex-col items-center px-5 py-1.5 rounded-xl bg-slate-950 border border-slate-700/80 min-w-[225px]">
          {(initData.competition_name || initData.round_label) && (
            <div className="text-[9px] font-bold uppercase tracking-widest text-amber-300/90 mb-0.5">
              {initData.competition_name}
              {initData.round_label ? ` • ${initData.round_label}` : ''}
            </div>
          )}
          <div className="text-2xl font-black tracking-wider text-white tabular-nums leading-none">
            {snap.home_score} <span className="text-slate-600">–</span> {snap.away_score}
          </div>
          <div className="text-[11px] font-bold text-emerald-400 tabular-nums mt-1">
            {String(snap.minute).padStart(2, '0')}:{String(snap.second).padStart(2, '0')} •{' '}
            {snap.is_finished
              ? snap.penalties_home !== null &&
                snap.penalties_home !== undefined &&
                snap.penalties_away !== null &&
                snap.penalties_away !== undefined
                ? `PENS ${snap.penalties_home} – ${snap.penalties_away}`
                : snap.went_to_extra_time
                ? 'FULL TIME (AET)'
                : 'FULL TIME'
              : snap.half === 1
              ? '1ST HALF'
              : snap.half === 2
              ? '2ND HALF'
              : snap.half === 3
              ? 'ET 1ST HALF'
              : 'ET 2ND HALF'}
          </div>
        </div>

        <div className="flex items-center gap-3 flex-1">
          <ClubCrest clubId={ac.id} shortName={ac.short_name} primary={ac.primary_color} secondary={ac.secondary_color} size={36} />
          <span className="text-base font-extrabold text-white">{ac.name}</span>
        </div>

        {/* Live Possession & xG + Weather/Referee Pill */}
        <div className="hidden xl:flex flex-col w-60 gap-1 text-[10px] tabular-nums">
          <div className="flex justify-between text-slate-300 font-bold">
            <span>{Math.round(snap.home_possession_pct)}% POSS</span>
            <span>xG {snap.home_xg.toFixed(2)} – {snap.away_xg.toFixed(2)}</span>
            <span>{Math.round(snap.away_possession_pct)}%</span>
          </div>
          <div className="h-1.5 rounded-full bg-slate-800 overflow-hidden flex">
            <div className="bg-sky-400 h-full transition-all" style={{ width: `${snap.home_possession_pct}%` }} />
            <div className="bg-amber-400 h-full flex-1" />
          </div>
          {snap.conditions && snap.referee && (
            <div className="flex items-center justify-between text-[10px] text-slate-400 pt-0.5">
              <span className="inline-flex items-center gap-1">
                {snap.conditions.weather.includes('Rain') ? (
                  <CloudRain className="w-3 h-3 text-sky-400" />
                ) : snap.conditions.weather === 'Windy' ? (
                  <Wind className="w-3 h-3 text-slate-300" />
                ) : (
                  <Sun className="w-3 h-3 text-amber-300" />
                )}
                {snap.conditions.weather_label} ({snap.conditions.temperature_c}°C)
              </span>
              <span className="truncate max-w-[115px]" title={`Strictness ${(snap.referee.strictness * 100).toFixed(0)}%`}>
                Ref: {snap.referee.name.split(' ').slice(-1)[0]}
              </span>
            </div>
          )}
        </div>
      </div>

      {/* Main Split: Live 2D Pitch + Right Broadcast Panel */}
      <div className="flex-1 min-h-0 grid grid-cols-12 gap-3.5">
        {/* Left: Pitch + Touchline Shouts + Playback Toolbar */}
        <div className="col-span-8 flex flex-col gap-2 min-h-0">
          <div className="flex-1 min-h-0 fm-card overflow-hidden relative bg-[#091911]">
            <canvas ref={canvasRef} className="w-full h-full block" />
            {isReplaying && (
              <div className="absolute top-4 left-4 px-3.5 py-1.5 rounded-lg bg-rose-600/95 border border-rose-300 text-white font-black text-xs tracking-wider shadow-xl flex items-center gap-2">
                <span className="w-2 h-2 rounded-full bg-white animate-ping" />
                INSTANT REPLAY • 0.65x
              </div>
            )}
            {goalBanner && (
              <div className="absolute top-5 left-1/2 -translate-x-1/2 px-6 py-3 rounded-xl bg-emerald-600/95 border-2 border-emerald-300 shadow-2xl text-white font-black text-base tracking-wide animate-bounce">
                ⚽ {goalBanner}
              </div>
            )}
          </div>

          {/* Touchline Team Talks & Shouts Strip */}
          <div className="fm-card px-3.5 py-2 flex flex-wrap items-center justify-between gap-2 shrink-0 text-xs">
            <div className="flex items-center gap-1.5 flex-wrap">
              <span className="inline-flex items-center gap-1 text-[10px] font-bold uppercase tracking-wider text-amber-300 mr-1">
                <Megaphone className="w-3.5 h-3.5" />
                Touchline
              </span>
              {(
                [
                  ['Encourage', 'Encourage'],
                  ['DemandMore', 'Demand More'],
                  ['Focus', 'Focus'],
                  ['CalmDown', 'Calm Down'],
                  ['Praise', 'Praise'],
                  ['FireUp', 'Fire Up'],
                ] as const
              ).map(([id, label]) => (
                <button
                  key={id}
                  type="button"
                  disabled={snap.is_finished}
                  onClick={() => sendTeamTalk(id)}
                  className="px-2.5 py-1 rounded-md bg-slate-900 hover:bg-slate-800 border border-slate-700/80 text-[11px] font-semibold text-slate-200 cursor-pointer disabled:opacity-40"
                >
                  {label}
                </button>
              ))}
            </div>
            <span className="text-[11px] text-sky-300 truncate max-w-[340px]" title={talkMsg}>
              {talkMsg}
            </span>
          </div>

          {/* Match Controls Toolbar */}
          <div className="fm-card px-4 py-2 flex flex-wrap items-center justify-between gap-2 shrink-0">
            <div className="flex items-center gap-1.5">
              <button
                type="button"
                disabled={snap.is_finished || isReplaying}
                onClick={() => setIsPlaying((p) => !p)}
                className="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-lg bg-emerald-600 hover:bg-emerald-500 disabled:opacity-40 text-white font-bold text-xs cursor-pointer"
              >
                {isPlaying ? <Pause className="w-3.5 h-3.5" /> : <Play className="w-3.5 h-3.5" />}
                {isPlaying ? 'Pause' : snap.minute === 0 ? 'Kick Off' : 'Resume'}
              </button>

              <select
                value={highlightMode}
                onChange={(e) => setHighlightMode(e.target.value as 'full' | 'extended' | 'key')}
                className="px-2 py-1.5 rounded-lg bg-slate-900 border border-sky-500/40 text-xs font-bold text-sky-300"
                title="Broadcast Highlight Mode"
              >
                <option value="key">Key Highlights</option>
                <option value="extended">Extended Highlights</option>
                <option value="full">Full Match</option>
              </select>

              {[1, 2, 4, 8, 16].map((sp) => (
                <button
                  key={sp}
                  type="button"
                  onClick={() => setSpeed(sp)}
                  className={`px-2 py-1.5 rounded-lg text-xs font-bold tabular-nums cursor-pointer border ${
                    speed === sp
                      ? 'bg-sky-500/25 text-sky-200 border-sky-400/60'
                      : 'bg-slate-900 text-slate-400 border-slate-800 hover:text-white'
                  }`}
                >
                  {sp}x
                </button>
              ))}

              {hasGoalReplay && (
                <button
                  type="button"
                  disabled={isReplaying}
                  onClick={() => startReplay(lastGoalClipRef.current)}
                  className="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-lg bg-amber-500/15 hover:bg-amber-500/25 border border-amber-500/40 text-amber-300 text-xs font-bold cursor-pointer"
                >
                  <RotateCcw className="w-3.5 h-3.5" />
                  Replay Goal
                </button>
              )}
            </div>

            <div className="flex items-center gap-3 text-xs text-slate-300">
              <label className="inline-flex items-center gap-1 cursor-pointer">
                <input type="checkbox" checked={showNames} onChange={(e) => setShowNames(e.target.checked)} />
                Names
              </label>
              <label className="inline-flex items-center gap-1 cursor-pointer">
                <input type="checkbox" checked={showStamina} onChange={(e) => setShowStamina(e.target.checked)} />
                Stamina
              </label>
              <label className="inline-flex items-center gap-1 cursor-pointer">
                <input type="checkbox" checked={showLines} onChange={(e) => setShowLines(e.target.checked)} />
                Shape
              </label>
              <select
                value={zoom}
                onChange={(e) => setZoom(Number(e.target.value))}
                className="px-2 py-1 rounded bg-slate-900 border border-slate-700 text-xs text-white"
              >
                <option value={1}>Full Pitch</option>
                <option value={1.4}>Tactical 1.4x</option>
                <option value={1.9}>Action 1.9x</option>
              </select>

              <button
                type="button"
                onClick={finishMatch}
                className={`inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-lg font-bold text-xs cursor-pointer ${
                  snap.is_finished
                    ? 'bg-emerald-600 hover:bg-emerald-500 text-white'
                    : 'bg-slate-800 hover:bg-slate-700 text-slate-200 border border-slate-700'
                }`}
              >
                <FastForward className="w-3.5 h-3.5" />
                {snap.is_finished ? 'Continue & Save Result' : 'Sim to Full Time'}
              </button>
            </div>
          </div>
        </div>

        {/* Right: Broadcast Analytics / Commentary / Touchline Tactics / Subs */}
        <div className="col-span-4 fm-card flex flex-col min-h-0 overflow-hidden">
          <div className="grid grid-cols-4 border-b border-slate-800 bg-[#0c1322] shrink-0">
            {(
              [
                ['commentary', 'Feed', Eye],
                ['stats', 'Data', Activity],
                ['tactics', 'Tactics', SlidersHorizontal],
                ['subs', `Subs (${subsUsed}/5)`, ArrowLeftRight],
              ] as const
            ).map(([id, label, Icon]) => (
              <button
                key={id}
                type="button"
                onClick={() => setActiveTab(id)}
                className={`py-2.5 text-[11px] font-bold flex items-center justify-center gap-1 border-b-2 transition-colors cursor-pointer ${
                  activeTab === id
                    ? 'border-sky-400 text-sky-300 bg-slate-900/60'
                    : 'border-transparent text-slate-400 hover:text-slate-200'
                }`}
              >
                <Icon className="w-3.5 h-3.5" />
                {label}
              </button>
            ))}
          </div>

          <div className="flex-1 overflow-y-auto p-3.5">
            {activeTab === 'commentary' && (
              <div className="space-y-2 text-xs">
                {commentary.map((ev, idx) => {
                  const isGoal = typeof ev.kind === 'object' && ev.kind !== null && 'Goal' in ev.kind;
                  const isCard =
                    typeof ev.kind === 'object' &&
                    ev.kind !== null &&
                    ('YellowCard' in ev.kind || 'RedCard' in ev.kind);
                  return (
                    <div
                      key={`${ev.tick}-${idx}`}
                      className={`p-2.5 rounded-lg border ${
                        isGoal
                          ? 'bg-emerald-500/15 border-emerald-400/40 text-emerald-200 font-bold'
                          : isCard
                          ? 'bg-amber-500/12 border-amber-400/35 text-amber-200'
                          : 'bg-slate-900/70 border-slate-800/80 text-slate-200'
                      }`}
                    >
                      <span className="font-mono text-[11px] text-slate-400 mr-2">{ev.minute}'</span>
                      {ev.commentary}
                    </div>
                  );
                })}
              </div>
            )}

            {activeTab === 'stats' && (
              <div className="space-y-3">
                {renderXgChart()}
                {renderShotMap()}
                {stats && (
                  <div className="space-y-2 text-xs tabular-nums">
                    {[
                      ['Possession', `${Math.round(stats.home.possession_pct || 50)}%`, `${Math.round(stats.away.possession_pct || 50)}%`],
                      ['Expected Goals (xG)', (stats.home.xg || 0).toFixed(2), (stats.away.xg || 0).toFixed(2)],
                      ['Total Shots', String(stats.home.shots || 0), String(stats.away.shots || 0)],
                      ['Shots on Target', String(stats.home.shots_on_target || 0), String(stats.away.shots_on_target || 0)],
                      ['Pass Accuracy', `${Math.round(stats.home.pass_accuracy_pct || 0)}%`, `${Math.round(stats.away.pass_accuracy_pct || 0)}%`],
                      ['Progressive Passes', String(stats.home.progressive_passes || 0), String(stats.away.progressive_passes || 0)],
                      ['Key Passes', String(stats.home.key_passes || 0), String(stats.away.key_passes || 0)],
                      ['Tackles / Interceptions', `${stats.home.tackles_won || 0}/${stats.home.interceptions || 0}`, `${stats.away.tackles_won || 0}/${stats.away.interceptions || 0}`],
                      ['Saves', String(stats.home.saves || 0), String(stats.away.saves || 0)],
                      ['Corners', String(stats.home.corners || 0), String(stats.away.corners || 0)],
                      ['Fouls / Offsides', `${stats.home.fouls || 0}/${stats.home.offsides || 0}`, `${stats.away.fouls || 0}/${stats.away.offsides || 0}`],
                      ['PPDA (Pressing)', (stats.home.ppda || 0).toFixed(1), (stats.away.ppda || 0).toFixed(1)],
                      ['Avg Def Line', `${(stats.home.avg_defensive_line_x || 0).toFixed(1)}m`, `${(stats.away.avg_defensive_line_x || 0).toFixed(1)}m`],
                    ].map(([label, hv, av]) => (
                      <div key={label} className="flex items-center justify-between py-1 border-b border-slate-800/60">
                        <span className="font-bold text-sky-300 w-16">{hv}</span>
                        <span className="text-slate-400 text-center flex-1">{label}</span>
                        <span className="font-bold text-amber-300 w-16 text-right">{av}</span>
                      </div>
                    ))}
                  </div>
                )}
              </div>
            )}

            {activeTab === 'tactics' && (
              <div className="space-y-3 text-xs">
                {(
                  [
                    ['mentality', 'Mentality', MENTALITIES],
                    ['defensive_line', 'Defensive Line', DEF_LINES],
                    ['pressing_intensity', 'Pressing Intensity', PRESSINGS],
                    ['passing_directness', 'Passing Directness', DIRECTNESS],
                    ['tempo', 'Tempo', TEMPOS],
                  ] as const
                ).map(([key, lbl, opts]) => (
                  <div key={key}>
                    <label className="block text-[11px] uppercase tracking-wider text-slate-400 mb-1">{lbl}</label>
                    <select
                      value={String(tactics.instructions[key])}
                      onChange={(e) => applyLiveTactics(key, e.target.value)}
                      className="w-full px-3 py-2 rounded-lg bg-slate-950 border border-slate-700 text-white"
                    >
                      {opts.map((o) => (
                        <option key={o} value={o}>{o}</option>
                      ))}
                    </select>
                  </div>
                ))}
                {tacMsg && <p className="text-emerald-300 font-semibold">{tacMsg}</p>}
              </div>
            )}

            {activeTab === 'subs' && (
              <div className="space-y-3 text-xs">
                <div>
                  <label className="block text-slate-400 mb-1">Player Going Off (lowest stamina first)</label>
                  <select
                    value={subOut}
                    onChange={(e) => setSubOut(e.target.value)}
                    className="w-full px-3 py-2 rounded-lg bg-slate-950 border border-slate-700 text-white"
                  >
                    {userOnPitch.map((p) => (
                      <option key={p.id} value={p.id}>
                        #{p.shirt_number} {p.name} ({Math.round(p.stamina * 100)}% stam)
                      </option>
                    ))}
                  </select>
                </div>
                <div>
                  <label className="block text-slate-400 mb-1">Substitute Coming On</label>
                  <select
                    value={subIn}
                    onChange={(e) => setSubIn(e.target.value)}
                    className="w-full px-3 py-2 rounded-lg bg-slate-950 border border-slate-700 text-white"
                  >
                    {bench.map((b) => (
                      <option key={b.id} value={b.id}>
                        #{b.shirt_number} {b.name} [{b.position}] (CA {b.ca})
                      </option>
                    ))}
                  </select>
                </div>
                <button
                  type="button"
                  disabled={subsUsed >= 5 || bench.length === 0 || snap.is_finished}
                  onClick={makeSub}
                  className="w-full py-2.5 rounded-xl bg-emerald-600 hover:bg-emerald-500 disabled:opacity-40 text-white font-bold cursor-pointer"
                >
                  Make Tactical Substitution ({subsUsed}/5)
                </button>
                {subMsg && <p className="text-sky-300 font-semibold">{subMsg}</p>}
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
};
