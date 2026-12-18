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
  Cloud,
  CloudRain,
  Snowflake,
  Wind,
  Sun,
  Volume2,
  VolumeX,
} from 'lucide-react';
import { contrastInkForHex, prettyEnum, rpc } from '../api';
import { StadiumAudioEngine } from '../audio/stadiumAudio';
import type { MatchEvent, MatchInitData, MatchSnapshot, MatchStatsReport, TeamTactics } from '../types';
import { ClubCrest } from '../components/ClubCrest';

interface MatchViewProps {
  initData: MatchInitData;
  onFinished: (dashboard: any) => void;
}

const PITCH_L = 105;
const PITCH_W = 68;
const GOAL_W = 7.32;
// Engine clock: 150 physics ticks = 1 match minute (15 real-life seconds at 1x true normal player speed)
// Full 90-min match: 1x = 22.5m | 2x = 11.2m | 4x = 5.6m | 8x = 2.8m | 16x = 1m 24s | 32x = 42s
const REALTIME_BASE = 1;

const MENTALITIES = ['VeryDefensive', 'Defensive', 'Balanced', 'Attacking', 'VeryAttacking'];
const DEF_LINES = ['VeryLow', 'Low', 'Standard', 'High', 'VeryHigh'];
const PRESSINGS = ['LowBlock', 'MidBlock', 'Balanced', 'HighPress', 'Gegenpress'];
const WIDTHS = ['Narrow', 'Standard', 'Wide'];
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
  const liveSnapRef = useRef<MatchSnapshot>(initData.snapshot);
  const replayTimerRef = useRef<number | null>(null);
  const goalBannerTimerRef = useRef<number | null>(null);
  const audioRef = useRef<StadiumAudioEngine | null>(null);

  const [snap, setSnap] = useState<MatchSnapshot>(initData.snapshot);
  const [isPlaying, setIsPlaying] = useState<boolean>(false); // Start paused briefly for optional Pre-Match Team Talk or instant Kickoff!
  const [speed, setSpeed] = useState<number>(4);
  const [highlightMode, setHighlightMode] = useState<'full' | 'extended' | 'key'>('full');
  const [isReplaying, setIsReplaying] = useState<boolean>(false);
  const [hasGoalReplay, setHasGoalReplay] = useState<boolean>(false);
  const [zoom, setZoom] = useState<number>(1.0);
  const [broadcast25d, setBroadcast25d] = useState<boolean>(true);
  const [audioEnabled, setAudioEnabled] = useState<boolean>(false);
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
  const [subMsg, setSubMsg] = useState<{ ok: boolean; text: string } | null>(null);
  const [tacMsg, setTacMsg] = useState<{ ok: boolean; text: string } | null>(null);
  const [talkMsg, setTalkMsg] = useState<string>('Deliver a Pre-Match Team Talk or press Play to kick off.');
  const [goalBanner, setGoalBanner] = useState<string | null>(null);
  const [htPrompted, setHtPrompted] = useState<boolean>(false);
  const [finishing, setFinishing] = useState<boolean>(false);

  const hc = initData.home_club;
  const ac = initData.away_club;
  const homeKitText =
    colorDistHex(hc.primary_color, hc.secondary_color) < 0.35
      ? contrastInkForHex(hc.primary_color)
      : hc.secondary_color;
  const awayKitPrimary =
    colorDistHex(hc.primary_color, ac.primary_color) < 0.35 ? ac.secondary_color : ac.primary_color;
  const awayKitText =
    colorDistHex(awayKitPrimary, ac.secondary_color) < 0.35
      ? contrastInkForHex(awayKitPrimary)
      : ac.secondary_color;

  const optsRef = useRef({ zoom, broadcast25d, showNames, showStamina, showLines });
  optsRef.current = { zoom, broadcast25d, showNames, showStamina, showLines };

  // Lifecycle for procedural Web Audio stadium engine & pending timers
  useEffect(() => {
    const engine = new StadiumAudioEngine();
    audioRef.current = engine;
    return () => {
      if (replayTimerRef.current !== null) window.clearTimeout(replayTimerRef.current);
      if (goalBannerTimerRef.current !== null) window.clearTimeout(goalBannerTimerRef.current);
      engine.dispose();
      audioRef.current = null;
    };
  }, []);

  useEffect(() => {
    audioRef.current?.setEnabled(audioEnabled);
  }, [audioEnabled]);

  useEffect(() => {
    audioRef.current?.setMatchActive(isPlaying && !snap.is_finished && !isReplaying);
  }, [isPlaying, snap.is_finished, isReplaying]);

  useEffect(() => {
    audioRef.current?.setPlaybackSpeed(speed);
  }, [speed]);

  // Spacebar toggles Play / Pause cleanly during live match
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.code !== 'Space') return;
      const target = e.target as HTMLElement | null;
      if (target && (target.tagName === 'INPUT' || target.tagName === 'SELECT' || target.tagName === 'TEXTAREA')) {
        return;
      }
      e.preventDefault();
      if (snap.is_finished || isReplaying) return;
      setIsPlaying((prev) => {
        if (!prev) {
          audioRef.current?.ensureStarted();
          if (currSnapRef.current.tick === 0) audioRef.current?.playWhistle('short');
          setTalkMsg('');
        }
        return !prev;
      });
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [snap.is_finished, isReplaying]);

  const stopReplay = () => {
    if (replayTimerRef.current !== null) {
      window.clearTimeout(replayTimerRef.current);
      replayTimerRef.current = null;
    }
    prevSnapRef.current = liveSnapRef.current;
    currSnapRef.current = liveSnapRef.current;
    setIsReplaying(false);
  };

  const startReplay = (clip: MatchSnapshot[]) => {
    if (clip.length < 3) return;
    if (replayTimerRef.current !== null) {
      window.clearTimeout(replayTimerRef.current);
      replayTimerRef.current = null;
    }
    liveSnapRef.current = currSnapRef.current;
    setIsReplaying(true);
    let idx = 0;
    const playNext = () => {
      if (idx >= clip.length) {
        replayTimerRef.current = null;
        prevSnapRef.current = liveSnapRef.current;
        currSnapRef.current = liveSnapRef.current;
        setIsReplaying(false);
        return;
      }
      prevSnapRef.current = clip[Math.max(0, idx - 1)];
      currSnapRef.current = clip[idx];
      interpStartRef.current = performance.now();
      interpDurRef.current = 115; // 0.65x broadcast slow-motion
      idx += 1;
      replayTimerRef.current = window.setTimeout(playNext, 115);
    };
    playNext();
  };

  const ingestSnapshot = (next: MatchSnapshot, durMs: number) => {
    prevSnapRef.current = currSnapRef.current;
    currSnapRef.current = next;
    liveSnapRef.current = next;
    interpStartRef.current = performance.now();
    interpDurRef.current = Math.max(40, durMs);
    setSnap(next);

    ringBufferRef.current.push(next);
    if (ringBufferRef.current.length > 42) ringBufferRef.current.shift();

    trailRef.current.push({ x: next.ball.x, y: next.ball.y });
    if (trailRef.current.length > 16) trailRef.current.shift();

    // Update dynamic stadium crowd tension from real ball threat proximity
    const distToGoal = Math.min(next.ball.x, PITCH_L - next.ball.x);
    const threat = Math.max(0, Math.min(1, (36 - distToGoal) / 30));
    audioRef.current?.setThreatLevel(next.is_finished ? 0.1 : threat);

    if (next.new_events && next.new_events.length > 0) {
      const meaningful = next.new_events.filter((e) => e.commentary && e.commentary.trim() !== '');
      if (meaningful.length > 0) {
        setCommentary((prev) => [...meaningful.reverse(), ...prev].slice(0, 120));
      }
      let playedKick = false;
      for (const ev of next.new_events) {
        const k = ev.kind;
        if (typeof k === 'object' && k !== null) {
          if ('Goal' in k) {
            audioRef.current?.playGoalRoar();
            setGoalBanner(ev.commentary.replace(/^GOAL!\s*/i, ''));
            lastGoalClipRef.current = [...ringBufferRef.current];
            setHasGoalReplay(true);
            if (goalBannerTimerRef.current !== null) window.clearTimeout(goalBannerTimerRef.current);
            goalBannerTimerRef.current = window.setTimeout(() => {
              goalBannerTimerRef.current = null;
              setGoalBanner(null);
            }, 3400);
            if (highlightMode !== 'full' && speed <= 8) {
              startReplay(lastGoalClipRef.current);
            }
          } else if ('Shot' in k && !playedKick) {
            audioRef.current?.playKick(1.0);
            playedKick = true;
          } else if ('Save' in k) {
            audioRef.current?.playCrowdGasp();
          } else if ('Foul' in k || 'RedCard' in k) {
            audioRef.current?.playWhistle('short');
          }
        } else if (typeof k === 'string') {
          if (k === 'PostHit') audioRef.current?.playPostHit();
          else if (k === 'Kickoff' || k === 'Offside' || k === 'PenaltyAwarded' || k === 'RedCard') {
            audioRef.current?.playWhistle('short');
          } else if (k === 'HalfTime') audioRef.current?.playWhistle('double');
          else if (k === 'FullTime') audioRef.current?.playWhistle('fulltime');
        }
      }
    }
    const isHtPhase = next.phase === 'HalfTime';
    if (!htPrompted && (isHtPhase || (next.half === 2 && next.minute >= 45))) {
      setHtPrompted(true);
      setIsPlaying(false);
      setTalkMsg('Half-Time! Deliver a Half-Time Team Talk or adjust tactics before resuming the 2nd half.');
    }
    if (next.is_finished) {
      setIsPlaying(false);
      rpc<MatchStatsReport>('match_get_stats').then(setStats).catch(() => {});
    }
  };

  // Simulation step ticker calling Rust `ofm-bridge` with exact 100ms integer tick pacing
  // (1x=1, 2x=2, 4x=4, 8x=8, 16x=16, 32x=32 ticks per 100ms => true 10Hz physics at 1x)
  useEffect(() => {
    if (!isPlaying || snap.is_finished || isReplaying) return;
    let cancelled = false;
    let timerId: number;

    const tickLoop = async () => {
      if (cancelled) return;
      const startedAt = performance.now();
      const stepMs = 100;
      const curHighlight = Boolean(currSnapRef.current.is_highlight_moment);
      let effectiveSpeed = speed * REALTIME_BASE;
      if (highlightMode === 'extended') {
        effectiveSpeed = curHighlight
          ? Math.min(effectiveSpeed, 2)
          : Math.max(effectiveSpeed, 28);
      } else if (highlightMode === 'key') {
        const bx = currSnapRef.current.ball.x;
        const nearBox = bx < 22 || bx > PITCH_L - 22;
        effectiveSpeed = curHighlight && nearBox
          ? Math.min(effectiveSpeed, 2)
          : Math.max(effectiveSpeed, 42);
      }
      const ticks = Math.max(1, Math.min(300, Math.round((stepMs / 1000) * 10 * effectiveSpeed)));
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
        const elapsed = performance.now() - startedAt;
        timerId = window.setTimeout(tickLoop, Math.max(12, stepMs - elapsed));
      }
    };
    timerId = window.setTimeout(tickLoop, 50);
    return () => {
      cancelled = true;
      window.clearTimeout(timerId);
    };
  }, [isPlaying, speed, highlightMode, isReplaying, snap.is_finished]);

  // Refresh live stats on mount, when entering the Data tab, and periodically while playing
  useEffect(() => {
    const refresh = () => {
      rpc<MatchStatsReport>('match_get_stats').then(setStats).catch(() => {});
    };
    refresh();
    if (!isPlaying || snap.is_finished) return;
    const id = window.setInterval(refresh, 1400);
    return () => window.clearInterval(id);
  }, [isPlaying, snap.is_finished, activeTab]);

  // Keep subOut synced whenever the selected player is subbed off, sent off, or unset
  useEffect(() => {
    const allUserOnPitch = snap.players
      .filter((p) => p.team === initData.user_side && !p.sent_off)
      .sort((a, b) => a.stamina - b.stamina);
    const outfieldOnPitch = allUserOnPitch.filter((p) => p.slot_index !== 0);
    const stillValid = allUserOnPitch.some((p) => p.id === subOut);
    if (!stillValid) {
      const next = outfieldOnPitch[0] || allUserOnPitch[0];
      setSubOut(next ? next.id : '');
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
          const {
            zoom: z,
            broadcast25d: is25d,
            showNames: sNames,
            showStamina: sStam,
            showLines: sLines,
          } = optsRef.current;

          const bx = prev.ball.x + (curr.ball.x - prev.ball.x) * t;
          const by = prev.ball.y + (curr.ball.y - prev.ball.y) * t;
          const bz = prev.ball.z + (curr.ball.z - prev.ball.z) * t;

          // Smooth camera target
          const targetCamX = z > 1.05 ? bx : PITCH_L / 2;
          const targetCamY = z > 1.05 ? by : PITCH_W / 2;
          camRef.current.x += (targetCamX - camRef.current.x) * 0.1;
          camRef.current.y += (targetCamY - camRef.current.y) * 0.1;

          const pad = is25d ? 34 : 24;
          const yForeshorten = is25d ? 0.86 : 1.0;
          const baseScale = Math.min(
            (w - pad * 2) / (PITCH_L + 7),
            (h - pad * 2) / ((PITCH_W + 10) * yForeshorten)
          );
          const scale = baseScale * z;
          const ox = w / 2 - camRef.current.x * scale;
          const oy = h / 2 - camRef.current.y * scale * yForeshorten;
          const w2s = (wx: number, wy: number) => ({
            x: ox + wx * scale,
            y: oy + wy * scale * yForeshorten,
          });

          // 1. Broadcast Stadium Surround & Architectural Tiered Stands
          ctx.fillStyle = is25d ? '#0b1015' : '#091911';
          ctx.fillRect(0, 0, w, h);

          const tl = w2s(0, 0);
          const br = w2s(PITCH_L, PITCH_W);
          const pw = br.x - tl.x;
          const ph = br.y - tl.y;

          if (is25d) {
            // Subtle stadium stand concourse tiers (top & bottom touchlines)
            ctx.fillStyle = '#121720';
            ctx.fillRect(tl.x - scale * 5.2, tl.y - scale * 6.5, pw + scale * 10.4, scale * 3.4);
            ctx.fillRect(tl.x - scale * 5.2, br.y + scale * 3.1, pw + scale * 10.4, scale * 3.4);
            ctx.strokeStyle = 'rgba(255,255,255,0.06)';
            ctx.lineWidth = 1;
            for (let r = 0; r < 4; r++) {
              const rowYTop = tl.y - scale * (3.5 + r * 0.72);
              ctx.beginPath();
              ctx.moveTo(tl.x - scale * 5.0, rowYTop);
              ctx.lineTo(br.x + scale * 5.0, rowYTop);
              ctx.stroke();
              const rowYBot = br.y + scale * (3.6 + r * 0.72);
              ctx.beginPath();
              ctx.moveTo(tl.x - scale * 5.0, rowYBot);
              ctx.lineTo(br.x + scale * 5.0, rowYBot);
              ctx.stroke();
            }
          }

          // Pitch turf apron
          ctx.fillStyle = '#134224';
          ctx.fillRect(tl.x - scale * 3.0, tl.y - scale * 2.5, pw + scale * 6.0, ph + scale * 5.0);

          // 2. Lush mown emerald grass stripes
          const stripes = 14;
          const sw = pw / stripes;
          for (let i = 0; i < stripes; i++) {
            ctx.fillStyle = i % 2 === 0 ? '#1b6333' : '#21713b';
            ctx.fillRect(tl.x + i * sw, tl.y, sw + 0.6, ph);
          }

          // Far-touchline LED Advertising Hoardings & Near-touchline Technical Dugouts (2.5D)
          if (is25d) {
            const adY = tl.y - scale * 1.95;
            const adH = Math.max(4, scale * 0.75);
            const segs = 6;
            const segW = pw / segs;
            const labels = [
              hc.short_name,
              'OPEN FOOTBALL MANAGER',
              (initData.competition_name || 'VALORIA LEAGUE').toUpperCase(),
              `${hc.short_name} vs ${ac.short_name}`,
              'MATCH ENGINE 1.0',
              ac.short_name,
            ];
            for (let i = 0; i < segs; i++) {
              ctx.fillStyle = i % 2 === 0 ? '#11151d' : '#181e29';
              ctx.fillRect(tl.x + i * segW, adY, segW - 1, adH);
              ctx.fillStyle = i === 0 ? hc.primary_color : i === segs - 1 ? awayKitPrimary : '#24ad73';
              ctx.fillRect(tl.x + i * segW, adY, segW - 1, Math.max(1.2, adH * 0.22));
              if (scale > 5.5) {
                ctx.fillStyle = 'rgba(236,238,242,0.72)';
                ctx.font = `700 ${Math.max(6, Math.min(9, scale * 0.55))}px Inter, system-ui, sans-serif`;
                ctx.textAlign = 'center';
                ctx.textBaseline = 'middle';
                ctx.fillText(labels[i], tl.x + (i + 0.5) * segW, adY + adH * 0.62);
              }
            }

            // Home & Away Technical Dugouts on near touchline
            const dugY = br.y + scale * 1.15;
            const dugW = scale * 9.5;
            const dugH = Math.max(4.5, scale * 1.0);
            const homeDugX = tl.x + pw * 0.36 - dugW / 2;
            const awayDugX = tl.x + pw * 0.64 - dugW / 2;
            for (const [dx, col] of [
              [homeDugX, hc.primary_color],
              [awayDugX, awayKitPrimary],
            ] as const) {
              ctx.fillStyle = '#181d26';
              ctx.fillRect(dx, dugY, dugW, dugH);
              ctx.strokeStyle = col;
              ctx.lineWidth = 1.4;
              ctx.strokeRect(dx, dugY, dugW, dugH);
            }
          }

          // Stadium corner floodlight glow cones + subtle vignette
          if (is25d) {
            const corners = [
              [tl.x, tl.y],
              [br.x, tl.y],
              [tl.x, br.y],
              [br.x, br.y],
            ];
            for (const [cx, cy] of corners) {
              const fg = ctx.createRadialGradient(cx, cy, 4, cx, cy, pw * 0.36);
              fg.addColorStop(0, 'rgba(255,253,235,0.09)');
              fg.addColorStop(1, 'rgba(255,255,255,0)');
              ctx.fillStyle = fg;
              ctx.fillRect(tl.x, tl.y, pw, ph);
            }
          }
          const grad = ctx.createRadialGradient(w / 2, h / 2, ph * 0.1, w / 2, h / 2, Math.max(w, h) * 0.72);
          grad.addColorStop(0, 'rgba(255,255,255,0.04)');
          grad.addColorStop(1, 'rgba(0,0,0,0.32)');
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

          // Center circle (perspective-correct ellipse in 2.5D)
          ctx.beginPath();
          ctx.ellipse(center.x, center.y, 9.15 * scale, 9.15 * scale * yForeshorten, 0, 0, Math.PI * 2);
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
          ctx.strokeRect(lPen.x, lPen.y, 16.5 * scale, 40.32 * scale * yForeshorten);
          ctx.strokeRect(rPen.x, rPen.y, 16.5 * scale, 40.32 * scale * yForeshorten);
          ctx.strokeRect(lSix.x, lSix.y, 5.5 * scale, 18.32 * scale * yForeshorten);
          ctx.strokeRect(rSix.x, rSix.y, 5.5 * scale, 18.32 * scale * yForeshorten);

          const lpSpot = w2s(11, PITCH_W / 2);
          const rpSpot = w2s(PITCH_L - 11, PITCH_W / 2);
          for (const sp of [lpSpot, rpSpot]) {
            ctx.beginPath();
            ctx.arc(sp.x, sp.y, Math.max(2, scale * 0.25), 0, Math.PI * 2);
            ctx.fill();
          }
          ctx.beginPath();
          ctx.ellipse(lpSpot.x, lpSpot.y, 9.15 * scale, 9.15 * scale * yForeshorten, 0, -0.92, 0.92);
          ctx.stroke();
          ctx.beginPath();
          ctx.ellipse(
            rpSpot.x,
            rpSpot.y,
            9.15 * scale,
            9.15 * scale * yForeshorten,
            0,
            Math.PI - 0.92,
            Math.PI + 0.92
          );
          ctx.stroke();

          // Goals, net mesh & 2.5D corner flags
          const gY = (PITCH_W - GOAL_W) / 2;
          const lg = w2s(-2.4, gY);
          const rg = w2s(PITCH_L, gY);
          const gw = 2.4 * scale;
          const gh = GOAL_W * scale * yForeshorten;
          ctx.fillStyle = 'rgba(255,255,255,0.14)';
          ctx.fillRect(lg.x, lg.y, gw, gh);
          ctx.fillRect(rg.x, rg.y, gw, gh);
          // Subtle net mesh lines
          ctx.strokeStyle = 'rgba(255,255,255,0.22)';
          ctx.lineWidth = 0.8;
          for (const gRect of [lg, rg]) {
            for (let m = 1; m < 6; m++) {
              const my = gRect.y + (gh * m) / 6;
              ctx.beginPath();
              ctx.moveTo(gRect.x, my);
              ctx.lineTo(gRect.x + gw, my);
              ctx.stroke();
            }
          }
          ctx.strokeStyle = '#ffffff';
          ctx.lineWidth = Math.max(1.8, scale * 0.22);
          ctx.strokeRect(lg.x, lg.y, gw, gh);
          ctx.strokeRect(rg.x, rg.y, gw, gh);

          if (is25d) {
            const flagWave = Math.sin(now * 0.008) * 2.2;
            for (const [fx, fy] of [
              [tl.x, tl.y],
              [br.x, tl.y],
              [tl.x, br.y],
              [br.x, br.y],
            ]) {
              ctx.strokeStyle = '#f8fafc';
              ctx.lineWidth = 1.4;
              ctx.beginPath();
              ctx.moveTo(fx, fy);
              ctx.lineTo(fx, fy - 9);
              ctx.stroke();
              ctx.fillStyle = '#e0b248';
              ctx.beginPath();
              ctx.moveTo(fx, fy - 9);
              ctx.lineTo(fx + 5.5, fy - 7 + flagWave * 0.3);
              ctx.lineTo(fx, fy - 5);
              ctx.closePath();
              ctx.fill();
            }
          }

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

          // 4. Optional Tactical Shape Lines (dynamically derives backline & midfield unit for any formation)
          if (sLines) {
            ctx.save();
            ctx.setLineDash([6, 5]);
            ctx.lineWidth = 1.8;
            const secondHalf = curr.half === 2 || curr.half === 4;
            for (const team of ['Home', 'Away'] as const) {
              ctx.strokeStyle = team === 'Home' ? 'rgba(56,189,248,0.65)' : 'rgba(251,146,60,0.65)';
              const defendingRight = (team === 'Home' && secondHalf) || (team === 'Away' && !secondHalf);
              const outfield = players
                .filter((p) => p.team === team && !p.sent_off && p.slot_index !== 0)
                .sort((a, b) => (defendingRight ? b.x - a.x : a.x - b.x));
              const defs = outfield.slice(0, Math.min(4, outfield.length)).sort((a, b) => a.y - b.y);
              const mids = outfield.slice(Math.min(4, outfield.length), Math.min(8, outfield.length)).sort((a, b) => a.y - b.y);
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

          // 6. Draw 22 Players (sorted back-to-front in 2.5D with velocity-driven running stride kinematics)
          const pRadius = Math.max(8, Math.min(16, scale * 1.35));
          const sortedPlayers = [...players].sort((a, b) => a.y - b.y);
          for (const p of sortedPlayers) {
            if (p.sent_off) continue;
            const pt = w2s(p.x, p.y);
            const isHome = p.team === 'Home';
            const fill = isHome ? hc.primary_color : awayKitPrimary;
            const fg = isHome ? homeKitText : awayKitText;
            const isGk = p.slot_index === 0;
            const speedMag = Math.hypot(p.vx || 0, p.vy || 0);

            // Grounded 2.5D elliptical shadow
            ctx.fillStyle = 'rgba(0,0,0,0.40)';
            ctx.beginPath();
            ctx.ellipse(
              pt.x + (is25d ? 2.2 : 1.5),
              pt.y + (is25d ? pRadius * 0.55 : 2.5),
              pRadius * 0.98,
              pRadius * (is25d ? 0.62 : 0.98),
              0,
              0,
              Math.PI * 2
            );
            ctx.fill();

            // Animated running stride boots when moving (kinematic frequency scaled by speed)
            if (is25d && speedMag > 0.6) {
              const stride = Math.sin(now * 0.018 * Math.min(2.2, 0.7 + speedMag * 0.22) + p.shirt_number) * (pRadius * 0.58);
              const cosF = Math.cos(p.facing);
              const sinF = Math.sin(p.facing);
              const perpX = -sinF * (pRadius * 0.32);
              const perpY = cosF * (pRadius * 0.32);
              ctx.fillStyle = '#0f131a';
              ctx.beginPath();
              ctx.arc(pt.x + perpX + cosF * stride, pt.y + pRadius * 0.25 + perpY + sinF * stride, pRadius * 0.27, 0, Math.PI * 2);
              ctx.arc(pt.x - perpX - cosF * stride, pt.y + pRadius * 0.25 - perpY - sinF * stride, pRadius * 0.27, 0, Math.PI * 2);
              ctx.fill();
            }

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

            // Kit body (with subtle 2.5D top highlight & GK glove cuffs)
            ctx.fillStyle = fill;
            ctx.beginPath();
            ctx.arc(pt.x, pt.y, pRadius, 0, Math.PI * 2);
            ctx.fill();
            if (is25d) {
              const kg = ctx.createRadialGradient(pt.x - pRadius * 0.3, pt.y - pRadius * 0.35, 1, pt.x, pt.y, pRadius);
              kg.addColorStop(0, 'rgba(255,255,255,0.22)');
              kg.addColorStop(1, 'rgba(0,0,0,0.18)');
              ctx.fillStyle = kg;
              ctx.beginPath();
              ctx.arc(pt.x, pt.y, pRadius, 0, Math.PI * 2);
              ctx.fill();
            }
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
  }, [hc, homeKitText, awayKitPrimary, awayKitText]);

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
      <div className="p-2.5 bg-[#0f1115] border border-[#262a33]">
        <div className="flex items-center justify-between text-[10px] font-bold uppercase tracking-[0.08em] text-[#7c8494] mb-1.5">
          <span>Shot Map</span>
          <span className="font-mono-num text-[#9da4b0]">{shots.length} SHOTS</span>
        </div>
        <svg viewBox="0 0 210 136" className="w-full h-32 bg-[#163d23] border border-[#2d4a36]">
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

  const liveTacticsRef = useRef<TeamTactics>(initData.user_tactics);
  const liveTacChainRef = useRef<Promise<void>>(Promise.resolve());
  useEffect(() => {
    liveTacticsRef.current = tactics;
  }, [tactics]);

  const applyLiveTactics = (key: keyof TeamTactics['instructions'], val: string) => {
    const prev = liveTacticsRef.current;
    const next: TeamTactics = { ...prev, instructions: { ...prev.instructions, [key]: val } };
    liveTacticsRef.current = next;
    setTactics(next);
    liveTacChainRef.current = liveTacChainRef.current.then(async () => {
      try {
        const res = await rpc<{ ok: boolean; tactics?: TeamTactics }>('match_set_tactics', { tactics: next });
        if (res.tactics && liveTacticsRef.current === next) {
          liveTacticsRef.current = res.tactics;
          setTactics(res.tactics);
        }
        setTacMsg({ ok: true, text: `Touchline change: ${prettyEnum(key)} → ${prettyEnum(val)}` });
      } catch (e: any) {
        liveTacticsRef.current = prev;
        setTactics(prev);
        setTacMsg({ ok: false, text: e?.message || 'Unable to apply tactical change' });
      }
    });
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
      setSubMsg({ ok: true, text: 'Substitution completed!' });
    } catch (e: any) {
      setSubMsg({ ok: false, text: e?.message || 'Substitution failed' });
    }
  };

  const finishMatch = async () => {
    if (finishing) return;
    setFinishing(true);
    setIsPlaying(false);
    stopReplay();
    try {
      const res = await rpc<{ dashboard: any }>('match_finish');
      onFinished(res.dashboard);
    } catch (e: any) {
      setTalkMsg(e?.message || 'Failed to finalize match — try again.');
      setFinishing(false);
    }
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
    // Only stretch the axis to 120' when the tie actually went to extra time; long stoppage time just extends it a little
    const isExtraTime = !!snap.went_to_extra_time;
    const maxMin = isExtraTime ? 125 : Math.max(95, snap.minute);
    const toX = (m: number) => 24 + (Math.min(maxMin, m) / maxMin) * 260;
    const toY = (v: number) => 96 - (v / maxXg) * 80;
    const pathOf = (pts: { m: number; xg: number }[]) =>
      pts.map((p, i) => `${i === 0 ? 'M' : 'L'}${toX(p.m).toFixed(1)},${toY(p.xg).toFixed(1)}`).join(' ');

    return (
      <div className="p-2.5 bg-[#0f1115] border border-[#262a33]">
        <div className="flex items-center justify-between text-[10px] font-bold uppercase tracking-[0.08em] text-[#7c8494] mb-1.5">
          <span>xG Timeline</span>
          <span className="font-mono-num">
            <span className="text-[#eceef2] font-bold">{hc.short_name} {hS.total.toFixed(2)}</span>
            {' • '}
            <span className="text-[#d4a238] font-bold">{ac.short_name} {aS.total.toFixed(2)}</span>
          </span>
        </div>
        <svg viewBox="0 0 295 110" className="w-full h-28">
          <line x1="24" y1="96" x2="284" y2="96" stroke="#2f3440" strokeWidth="1" />
          <line x1={toX(45)} y1="12" x2={toX(45)} y2="96" stroke="#262a33" strokeDasharray="3 3" />
          {isExtraTime && (
            <line x1={toX(90)} y1="12" x2={toX(90)} y2="96" stroke="#262a33" strokeDasharray="3 3" />
          )}
          <path d={pathOf(hS.pts)} fill="none" stroke="#eceef2" strokeWidth="2" />
          <path d={pathOf(aS.pts)} fill="none" stroke="#d4a238" strokeWidth="2" />
          {hS.pts.filter((p) => p.goal).map((p, i) => (
            <circle key={`hg-${i}`} cx={toX(p.m)} cy={toY(p.xg)} r="3.4" fill="#eceef2" stroke="#0d0e11" strokeWidth="1.2" />
          ))}
          {aS.pts.filter((p) => p.goal).map((p, i) => (
            <circle key={`ag-${i}`} cx={toX(p.m)} cy={toY(p.xg)} r="3.4" fill="#d4a238" stroke="#0d0e11" strokeWidth="1.2" />
          ))}
          <text x="24" y="107" fill="#666e7d" fontSize="8">0'</text>
          <text x={toX(45) - 6} y="107" fill="#666e7d" fontSize="8">45'</text>
          <text x={toX(90) - 8} y="107" fill="#666e7d" fontSize="8">90'</text>
          {isExtraTime && (
            <text x={toX(120) - 10} y="107" fill="#666e7d" fontSize="8">120'</text>
          )}
        </svg>
      </div>
    );
  };

  return (
    <div className="h-full flex flex-col gap-2.5 min-h-0">
      {/* Broadcast Scorebug Bar */}
      <div
        className="ofm-panel px-5 py-2.5 flex items-center justify-between gap-4 shrink-0 bg-[#13161b]"
        style={{
          borderLeft: `4px solid ${hc.primary_color}`,
          borderRight: `4px solid ${awayKitPrimary}`,
        }}
      >
        <div className="flex items-center gap-3.5 flex-1 justify-end">
          <span className="font-display text-2xl font-bold uppercase text-white tracking-[0.03em]">{hc.name}</span>
          <ClubCrest clubId={hc.id} shortName={hc.short_name} primary={hc.primary_color} secondary={hc.secondary_color} size={38} />
        </div>

        <div className="flex flex-col items-center px-6 py-1.5 bg-[#0d1015] border border-[#3b4252] rounded-[4px] min-w-[250px]">
          {(initData.competition_name || initData.round_label) && (
            <div className="text-[11px] font-bold uppercase tracking-[0.09em] text-[#e0b248] mb-0.5">
              {initData.competition_name}
              {initData.round_label ? ` • ${initData.round_label}` : ''}
            </div>
          )}
          <div className="font-display text-4xl font-bold tracking-wider text-white tabular-nums leading-none">
            {snap.home_score} <span className="text-[#5a6374]">–</span> {snap.away_score}
          </div>
          <div className="text-xs font-mono-num font-bold text-[#5ce09e] mt-1">
            {snap.phase === 'HalfTime'
              ? '45:00 • HALF TIME'
              : `${String(snap.minute).padStart(2, '0')}:${String(snap.second).padStart(2, '0')} • ${
                  snap.is_finished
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
                    ? 'ET 1ST'
                    : 'ET 2ND'
                }`}
          </div>
        </div>

        <div className="flex items-center gap-3.5 flex-1">
          <ClubCrest clubId={ac.id} shortName={ac.short_name} primary={ac.primary_color} secondary={ac.secondary_color} size={38} />
          <span className="font-display text-2xl font-bold uppercase text-white tracking-[0.03em]">{ac.name}</span>
        </div>

        {/* Live Possession & xG + Weather/Referee Strip */}
        {(() => {
          const homePoss = snap.tick === 0 ? 50 : Math.round(snap.home_possession_pct);
          const awayPoss = snap.tick === 0 ? 50 : Math.round(snap.away_possession_pct);
          return (
            <div className="hidden lg:flex flex-col w-56 xl:w-64 gap-1.5 text-xs font-mono-num">
              <div className="flex justify-between text-[#e2e7f0] font-bold">
                <span>{homePoss}%</span>
                <span className="text-[#b4bcc9]">xG {snap.home_xg.toFixed(2)} – {snap.away_xg.toFixed(2)}</span>
                <span>{awayPoss}%</span>
              </div>
              <div className="h-1.5 bg-[#292e3a] rounded-[2px] overflow-hidden flex">
                <div className="h-full" style={{ width: `${homePoss}%`, backgroundColor: hc.primary_color }} />
                <div className="h-full flex-1" style={{ backgroundColor: awayKitPrimary }} />
              </div>
              {snap.conditions && snap.referee && (
                <div className="flex items-center justify-between text-[11px] text-[#9aa3b2]">
                  <span className="inline-flex items-center gap-1">
                    {snap.conditions.weather.includes('Rain') ? (
                      <CloudRain className="w-3.5 h-3.5 text-[#83b5e3]" />
                    ) : snap.conditions.weather === 'Snow' ? (
                      <Snowflake className="w-3.5 h-3.5 text-[#dbeafe]" />
                    ) : snap.conditions.weather === 'Windy' ? (
                      <Wind className="w-3.5 h-3.5 text-[#b4bcc9]" />
                    ) : snap.conditions.weather === 'Cloudy' || snap.conditions.weather === 'Overcast' ? (
                      <Cloud className="w-3.5 h-3.5 text-[#9aa3b2]" />
                    ) : (
                      <Sun className="w-3.5 h-3.5 text-[#e0b248]" />
                    )}
                    {snap.conditions.weather_label} ({snap.conditions.temperature_c}°C)
                  </span>
                  <span className="truncate max-w-[125px]" title={`Strictness ${(snap.referee.strictness * 100).toFixed(0)}%`}>
                    Ref: {snap.referee.name.split(' ').slice(-1)[0]}
                  </span>
                </div>
              )}
            </div>
          );
        })()}
      </div>

      {/* Main Split: Live 2D Pitch + Right Telemetry Desk */}
      <div className="flex-1 min-h-0 grid grid-cols-12 gap-2.5">
        {/* Left: Pitch + Touchline Shouts + Playback Toolbar */}
        <div className="col-span-8 flex flex-col gap-2 min-h-0">
          <div className="flex-1 min-h-0 ofm-panel overflow-hidden relative bg-[#091911]">
            <canvas ref={canvasRef} className="w-full h-full block" />
            {isReplaying && (
              <button
                type="button"
                onClick={stopReplay}
                className="absolute top-3 left-3 px-3 py-1 bg-[#a82428] border border-[#e36b6e] text-white font-display font-bold text-sm uppercase tracking-[0.1em] flex items-center gap-2 cursor-pointer"
                title="Click to skip slow-motion replay"
              >
                <span className="w-2 h-2 bg-white" />
                REPLAY • SKIP
              </button>
            )}
            {goalBanner && (
              <div className="absolute top-4 left-1/2 -translate-x-1/2 px-5 py-2 bg-[#0d0e11]/95 border-y-2 border-[#229963] text-white font-display text-lg font-bold uppercase tracking-[0.08em]">
                GOAL — {goalBanner}
              </div>
            )}
          </div>

          {/* Touchline Shouts Strip */}
          <div className="ofm-panel px-3 py-1.5 flex flex-wrap items-center justify-between gap-2 shrink-0 text-xs">
            <div className="flex items-center gap-1 flex-wrap">
              <span className="inline-flex items-center gap-1 text-[10px] font-bold uppercase tracking-[0.09em] text-[#d4a238] mr-1.5">
                <Megaphone className="w-3 h-3" />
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
                  className="ofm-btn py-1 px-2 text-[11px]"
                >
                  {label}
                </button>
              ))}
            </div>
            <span className="text-[11px] text-[#9da4b0] truncate max-w-[340px]" title={talkMsg}>
              {talkMsg}
            </span>
          </div>

          {/* Match Controls Toolbar */}
          <div className="ofm-panel px-3 py-1.5 flex flex-wrap items-center justify-between gap-2 shrink-0">
            <div className="flex items-center gap-1.5">
              <button
                type="button"
                disabled={snap.is_finished || isReplaying}
                onClick={() => {
                  if (!isPlaying) {
                    audioRef.current?.ensureStarted();
                    if (snap.tick === 0) audioRef.current?.playWhistle('short');
                    setTalkMsg('');
                  }
                  setIsPlaying((p) => !p);
                }}
                className="ofm-btn-primary py-1.5 px-3"
              >
                {isPlaying ? <Pause className="w-3.5 h-3.5" /> : <Play className="w-3.5 h-3.5" />}
                {isPlaying ? 'Pause' : snap.tick === 0 ? 'Kick Off' : 'Resume'}
              </button>

              <select
                value={highlightMode}
                onChange={(e) => setHighlightMode(e.target.value as 'full' | 'extended' | 'key')}
                className="ofm-select font-semibold"
                title="Highlight Mode"
              >
                <option value="full">Full Match</option>
                <option value="extended">Extended Highlights</option>
                <option value="key">Key Highlights</option>
              </select>

              <div
                className="inline-flex border border-[#2c313d] bg-[#0f1115]"
                title="1x = true normal speed (15s real = 1 game min) • 4x ≈ 5.6m • 8x ≈ 2.8m • 16x ≈ 1m 24s • 32x ≈ 42s"
              >
                {[1, 2, 4, 8, 16, 32].map((sp) => (
                  <button
                    key={sp}
                    type="button"
                    onClick={() => setSpeed(sp)}
                    className={`px-2 py-1 text-[11px] font-mono-num font-bold cursor-pointer ${
                      speed === sp ? 'bg-[#282e3b] text-white' : 'text-[#7c8494] hover:text-white'
                    }`}
                  >
                    {sp}x
                  </button>
                ))}
              </div>

              {hasGoalReplay && (
                <button
                  type="button"
                  disabled={isReplaying}
                  onClick={() => startReplay(lastGoalClipRef.current)}
                  className="ofm-btn py-1 px-2.5 text-[#d4a238]"
                >
                  <RotateCcw className="w-3 h-3" />
                  Replay
                </button>
              )}
            </div>

            <div className="flex items-center gap-2.5 text-xs text-[#9da4b0]">
              <button
                type="button"
                onClick={() => setBroadcast25d((v) => !v)}
                className="ofm-btn py-1 px-2 text-[11px]"
                title="Toggle Broadcast 2.5D Stadium Perspective vs Top-Down 2D"
              >
                {broadcast25d ? '2.5D Stadium' : '2D Top-Down'}
              </button>
              <button
                type="button"
                onClick={() => {
                  const next = !audioEnabled;
                  setAudioEnabled(next);
                  if (next) {
                    audioRef.current?.setEnabled(true);
                    audioRef.current?.setMatchActive(isPlaying && !snap.is_finished && !isReplaying);
                  }
                }}
                className="ofm-btn py-1 px-2 text-[11px]"
                title={audioEnabled ? 'Mute Stadium Audio' : 'Enable Stadium Audio (Off by default)'}
              >
                {audioEnabled ? <Volume2 className="w-3.5 h-3.5 text-[#5ce09e]" /> : <VolumeX className="w-3.5 h-3.5 text-[#848d9e]" />}
                <span>{audioEnabled ? 'Sound On' : 'Sound Off'}</span>
              </button>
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
                className="ofm-select py-1"
              >
                <option value={1}>Full Pitch</option>
                <option value={1.4}>Tactical 1.4x</option>
                <option value={1.9}>Action 1.9x</option>
              </select>

              <button
                type="button"
                disabled={finishing}
                onClick={finishMatch}
                className={snap.is_finished ? 'ofm-btn-primary py-1.5 px-3' : 'ofm-btn py-1.5 px-3'}
              >
                <FastForward className="w-3.5 h-3.5" />
                {finishing ? 'Finishing...' : snap.is_finished ? 'Continue & Save' : 'Sim to FT'}
              </button>
            </div>
          </div>
        </div>

        {/* Right: Match Telemetry / Commentary / Live Tactics / Subs */}
        <div className="col-span-4 ofm-panel flex flex-col min-h-0 overflow-hidden">
          <div className="grid grid-cols-4 border-b border-[#262a33] bg-[#171a20] shrink-0">
            {(
              [
                ['commentary', 'Feed', Eye],
                ['stats', 'Data', Activity],
                ['tactics', 'Tactics', SlidersHorizontal],
                ['subs', `Subs ${subsUsed}/5`, ArrowLeftRight],
              ] as const
            ).map(([id, label, Icon]) => (
              <button
                key={id}
                type="button"
                onClick={() => setActiveTab(id)}
                className={`py-2.5 text-xs font-bold uppercase tracking-[0.05em] flex items-center justify-center gap-1.5 border-b-2 transition-colors cursor-pointer ${
                  activeTab === id
                    ? 'border-[#24ad73] text-white bg-[#232833]'
                    : 'border-transparent text-[#8e97a8] hover:text-white'
                }`}
              >
                <Icon className="w-3.5 h-3.5" />
                {label}
              </button>
            ))}
          </div>

          <div className="flex-1 overflow-y-auto p-3">
            {activeTab === 'commentary' && (
              <div className="divide-y divide-[#212630] text-[13px]">
                {commentary.map((ev, idx) => {
                  const isGoal = typeof ev.kind === 'object' && ev.kind !== null && 'Goal' in ev.kind;
                  const isRed =
                    ev.kind === 'RedCard' ||
                    (typeof ev.kind === 'object' && ev.kind !== null && 'RedCard' in ev.kind);
                  const isCard =
                    ev.kind === 'YellowCard' ||
                    (typeof ev.kind === 'object' && ev.kind !== null && 'YellowCard' in ev.kind);
                  return (
                    <div
                      key={`${ev.tick}-${idx}`}
                      className={`py-2 px-2.5 my-0.5 rounded-[2px] ${
                        isGoal
                          ? 'bg-[#162920] border border-[#2b6347] text-[#8be3b5] font-bold'
                          : isRed
                          ? 'bg-[#331a1c] border border-[#7a2e32] text-[#f09294] font-bold'
                          : isCard
                          ? 'bg-[#292214] border border-[#6e5623] text-[#f0c766]'
                          : 'text-[#d5dce6]'
                      }`}
                    >
                      <span className="font-mono-num text-xs text-[#848d9e] mr-2.5">{ev.minute}'</span>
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
                  <div className="divide-y divide-[#1e222a] text-xs font-mono-num">
                    {[
                      [
                        'Possession',
                        `${snap.tick === 0 ? 50 : Math.round(stats.home.possession_pct ?? 50)}%`,
                        `${snap.tick === 0 ? 50 : Math.round(stats.away.possession_pct ?? 50)}%`,
                      ],
                      ['Expected Goals (xG)', (stats.home.xg ?? 0).toFixed(2), (stats.away.xg ?? 0).toFixed(2)],
                      ['Total Shots', String(stats.home.shots ?? 0), String(stats.away.shots ?? 0)],
                      ['Shots on Target', String(stats.home.shots_on_target ?? 0), String(stats.away.shots_on_target ?? 0)],
                      ['Pass Accuracy', `${Math.round(stats.home.pass_accuracy_pct ?? 0)}%`, `${Math.round(stats.away.pass_accuracy_pct ?? 0)}%`],
                      ['Progressive Passes', String(stats.home.progressive_passes ?? 0), String(stats.away.progressive_passes ?? 0)],
                      ['Key Passes', String(stats.home.key_passes ?? 0), String(stats.away.key_passes ?? 0)],
                      ['Tackles / Int', `${stats.home.tackles_won ?? 0}/${stats.home.interceptions ?? 0}`, `${stats.away.tackles_won ?? 0}/${stats.away.interceptions ?? 0}`],
                      ['Saves', String(stats.home.saves ?? 0), String(stats.away.saves ?? 0)],
                      ['Corners', String(stats.home.corners ?? 0), String(stats.away.corners ?? 0)],
                      ['Fouls / Offsides', `${stats.home.fouls ?? 0}/${stats.home.offsides ?? 0}`, `${stats.away.fouls ?? 0}/${stats.away.offsides ?? 0}`],
                      ['PPDA', (stats.home.ppda ?? 0).toFixed(1), (stats.away.ppda ?? 0).toFixed(1)],
                      ['Avg Def Line', `${(stats.home.avg_defensive_line_x ?? 0).toFixed(1)}m`, `${(stats.away.avg_defensive_line_x ?? 0).toFixed(1)}m`],
                    ].map(([label, hv, av]) => (
                      <div key={label} className="flex items-center justify-between py-1.5">
                        <span className="font-bold text-white w-16">{hv}</span>
                        <span className="font-sans text-[#7c8494] text-center flex-1">{label}</span>
                        <span className="font-bold text-[#d4a238] w-16 text-right">{av}</span>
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
                    ['playing_width', 'Playing Width', WIDTHS],
                    ['passing_directness', 'Passing Directness', DIRECTNESS],
                    ['tempo', 'Tempo', TEMPOS],
                  ] as const
                ).map(([key, lbl, opts]) => (
                  <div key={key}>
                    <label className="block text-[10px] font-bold uppercase tracking-[0.08em] text-[#7c8494] mb-1">
                      {lbl}
                    </label>
                    <select
                      value={String(tactics.instructions[key])}
                      onChange={(e) => applyLiveTactics(key, e.target.value)}
                      className="ofm-select w-full"
                    >
                      {opts.map((o) => (
                        <option key={o} value={o}>{prettyEnum(o)}</option>
                      ))}
                    </select>
                  </div>
                ))}
                {tacMsg && (
                  <p className={`font-semibold ${tacMsg.ok ? 'text-[#5ce09e]' : 'text-[#e38688]'}`}>{tacMsg.text}</p>
                )}
              </div>
            )}

            {activeTab === 'subs' && (
              <div className="space-y-3 text-xs">
                <div>
                  <label className="block text-[10px] font-bold uppercase tracking-[0.08em] text-[#7c8494] mb-1">
                    Player Going Off
                  </label>
                  <select value={subOut} onChange={(e) => setSubOut(e.target.value)} className="ofm-select w-full">
                    {userOnPitch.map((p) => (
                      <option key={p.id} value={p.id}>
                        #{p.shirt_number} {p.name} ({Math.round(p.stamina * 100)}% stam)
                      </option>
                    ))}
                  </select>
                </div>
                <div>
                  <label className="block text-[10px] font-bold uppercase tracking-[0.08em] text-[#7c8494] mb-1">
                    Substitute Coming On
                  </label>
                  <select value={subIn} onChange={(e) => setSubIn(e.target.value)} className="ofm-select w-full">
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
                  className="ofm-btn-primary w-full py-2"
                >
                  Confirm Substitution ({subsUsed}/5)
                </button>
                {subMsg && (
                  <p className={`font-semibold ${subMsg.ok ? 'text-[#5ce09e]' : 'text-[#e38688]'}`}>{subMsg.text}</p>
                )}
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
};
