/**
 * Procedural Stadium Audio Engine (100% Web Audio API, zero external files).
 *
 * Acoustic design:
 * - Default OFF (never allocates an AudioContext until the user enables sound).
 * - Seamless 10-second stereo pink-brown crowd buffer with equal-power loop crossfade
 *   (no seam clicks, no harsh white hiss).
 * - Synthesized open-air stadium impulse response (ConvolverNode) + master lowpass
 *   ceiling and gentle DynamicsCompressor so audio always sits warmly in the mix.
 * - Playback-speed & pause aware: ducks smoothly when paused/finished and suppresses
 *   rapid-fire kicks/whistles at high sim speeds (8x–32x).
 */
export class StadiumAudioEngine {
  private ctx: AudioContext | null = null;
  private masterGain: GainNode | null = null;
  private dryBus: GainNode | null = null;
  private reverbBus: GainNode | null = null;
  private crowdBus: GainNode | null = null;
  private crowdMidFilter: BiquadFilterNode | null = null;
  private crowdBedGain: GainNode | null = null;
  private noiseBuffer: AudioBuffer | null = null;

  private enabled = false;
  private started = false;
  private matchActive = false;
  private threatLevel = 0.15;
  private playbackSpeed = 1;

  // Cooldown timestamps (ms) to prevent overlapping audio spam
  private lastKickMs = 0;
  private lastWhistleMs = 0;
  private lastPostMs = 0;
  private lastGaspMs = 0;
  private lastGoalMs = 0;

  public ensureStarted(): void {
    if (!this.enabled) return;
    if (this.ctx && this.ctx.state === 'suspended') {
      this.ctx.resume().catch(() => {});
      return;
    }
    if (this.started) return;

    const AudioCtx =
      window.AudioContext ||
      (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
    if (!AudioCtx) return;

    const ctx = new AudioCtx();
    this.ctx = ctx;

    // Master warmth ceiling -> gentle bus compressor -> master gain -> speakers
    const masterLowpass = ctx.createBiquadFilter();
    masterLowpass.type = 'lowpass';
    masterLowpass.frequency.value = 5000;
    masterLowpass.Q.value = 0.6;

    const compressor = ctx.createDynamicsCompressor();
    compressor.threshold.value = -16;
    compressor.knee.value = 18;
    compressor.ratio.value = 4;
    compressor.attack.value = 0.008;
    compressor.release.value = 0.2;

    const master = ctx.createGain();
    master.gain.value = 0.0001;
    master.gain.setTargetAtTime(0.36, ctx.currentTime, 0.08);

    masterLowpass.connect(compressor);
    compressor.connect(master);
    master.connect(ctx.destination);
    this.masterGain = master;

    // Dry bus + synthesized open-air stadium reverb bus
    const dryBus = ctx.createGain();
    dryBus.gain.value = 0.85;
    dryBus.connect(masterLowpass);
    this.dryBus = dryBus;

    const convolver = ctx.createConvolver();
    convolver.buffer = this.createStadiumImpulse(ctx);
    const reverbReturn = ctx.createGain();
    reverbReturn.gain.value = 0.28;
    const reverbSend = ctx.createGain();
    reverbSend.gain.value = 1.0;
    reverbSend.connect(convolver);
    convolver.connect(reverbReturn);
    reverbReturn.connect(masterLowpass);
    this.reverbBus = reverbSend;

    // 10-second clickless stereo pink-brown stadium crowd buffer
    const buf = this.createSeamlessCrowdBuffer(ctx, 10);
    this.noiseBuffer = buf;

    // Continuous crowd ambience: warm low rumble + softly breathing mid vocal murmur
    const crowdSrc = ctx.createBufferSource();
    crowdSrc.buffer = buf;
    crowdSrc.loop = true;

    const lowBed = ctx.createBiquadFilter();
    lowBed.type = 'lowpass';
    lowBed.frequency.value = 235;
    lowBed.Q.value = 0.5;
    const lowBedGain = ctx.createGain();
    lowBedGain.gain.value = 0.26;

    const midFormant = ctx.createBiquadFilter();
    midFormant.type = 'bandpass';
    midFormant.frequency.value = 460;
    midFormant.Q.value = 0.85;
    const midGain = ctx.createGain();
    midGain.gain.value = 0.16;

    // Subtle organic breathing modulation on the crowd formant so it never sounds static
    const breathLfo = ctx.createOscillator();
    breathLfo.type = 'sine';
    breathLfo.frequency.value = 0.13;
    const breathDepth = ctx.createGain();
    breathDepth.gain.value = 38;
    breathLfo.connect(breathDepth);
    breathDepth.connect(midFormant.frequency);
    breathLfo.start();

    const crowdBedGain = ctx.createGain();
    crowdBedGain.gain.value = 0.0001;

    const crowdBus = ctx.createGain();
    crowdBus.gain.value = 1.0;

    crowdSrc.connect(lowBed);
    lowBed.connect(lowBedGain);
    lowBedGain.connect(crowdBedGain);

    crowdSrc.connect(midFormant);
    midFormant.connect(midGain);
    midGain.connect(crowdBedGain);

    crowdBedGain.connect(crowdBus);
    crowdBus.connect(dryBus);
    crowdSrc.start();

    this.crowdMidFilter = midFormant;
    this.crowdBedGain = crowdBedGain;
    this.crowdBus = crowdBus;
    this.started = true;

    this.updateCrowdAmbience();
  }

  /** Creates a 10s stereo pink-brown noise buffer with a 1.5s equal-power loop crossfade. */
  private createSeamlessCrowdBuffer(ctx: AudioContext, seconds: number): AudioBuffer {
    const sr = ctx.sampleRate;
    const len = sr * seconds;
    const fadeSamples = Math.floor(sr * 1.5);
    const totalLen = len + fadeSamples;
    const buf = ctx.createBuffer(2, len, sr);

    for (let ch = 0; ch < 2; ch++) {
      const raw = new Float32Array(totalLen);
      // Paul Kellet pink filter + one-pole warm brown smoothing
      let b0 = 0;
      let b1 = 0;
      let b2 = 0;
      let b3 = 0;
      let b4 = 0;
      let b5 = 0;
      let b6 = 0;
      let lp = 0;
      for (let i = 0; i < totalLen; i++) {
        const white = Math.random() * 2 - 1;
        b0 = 0.99886 * b0 + white * 0.0555179;
        b1 = 0.99332 * b1 + white * 0.0750759;
        b2 = 0.96900 * b2 + white * 0.1538520;
        b3 = 0.86650 * b3 + white * 0.3104856;
        b4 = 0.55000 * b4 + white * 0.5329522;
        b5 = -0.7616 * b5 - white * 0.0168980;
        const pink = (b0 + b1 + b2 + b3 + b4 + b5 + b6 + white * 0.5362) * 0.09;
        b6 = white * 0.115926;
        // Soft lowpass smoothing eliminates crisp static grain
        lp = lp * 0.78 + pink * 0.22;
        raw[i] = Math.max(-0.95, Math.min(0.95, lp * 2.1));
      }

      const out = buf.getChannelData(ch);
      for (let i = 0; i < len; i++) {
        if (i < fadeSamples) {
          const t = i / fadeSamples;
          const fadeIn = Math.sin(t * Math.PI * 0.5);
          const fadeOut = Math.cos(t * Math.PI * 0.5);
          out[i] = raw[i] * fadeIn + raw[len + i] * fadeOut;
        } else {
          out[i] = raw[i];
        }
      }
    }
    return buf;
  }

  /** Synthesizes a 0.85s open-air stadium impulse response with progressive HF damping. */
  private createStadiumImpulse(ctx: AudioContext): AudioBuffer {
    const sr = ctx.sampleRate;
    const dur = 0.85;
    const len = Math.floor(sr * dur);
    const preDelay = Math.floor(sr * 0.018);
    const buf = ctx.createBuffer(2, len, sr);

    for (let ch = 0; ch < 2; ch++) {
      const data = buf.getChannelData(ch);
      let lp = 0;
      for (let i = preDelay; i < len; i++) {
        const t = (i - preDelay) / (len - preDelay);
        const env = Math.pow(1 - t, 2.7);
        const n = Math.random() * 2 - 1;
        // Progressive air absorption (warmer tail over time)
        const alpha = 0.35 * (1 - t * 0.65);
        lp = lp + alpha * (n - lp);
        data[i] = lp * env * 0.65;
      }
    }
    return buf;
  }

  private updateCrowdAmbience(): void {
    if (!this.ctx || !this.crowdBedGain || !this.crowdMidFilter) return;
    const now = this.ctx.currentTime;
    const t = Math.max(0, Math.min(1, this.threatLevel));
    const targetGain = this.enabled && this.matchActive ? 0.14 + t * 0.22 : 0.0001;
    const targetFreq = 410 + t * 280;
    this.crowdBedGain.gain.setTargetAtTime(targetGain, now, 0.28);
    this.crowdMidFilter.frequency.setTargetAtTime(targetFreq, now, 0.32);
  }

  public setEnabled(on: boolean): void {
    this.enabled = on;
    if (!this.ctx || !this.masterGain) {
      if (on) this.ensureStarted();
      return;
    }
    const now = this.ctx.currentTime;
    this.masterGain.gain.cancelScheduledValues(now);
    this.masterGain.gain.setTargetAtTime(on ? 0.36 : 0.0001, now, 0.07);
    if (on && this.ctx.state === 'suspended') {
      this.ctx.resume().catch(() => {});
    }
    this.updateCrowdAmbience();
  }

  /** Smoothly fades ambient crowd in when match is playing, and silences it while paused/finished. */
  public setMatchActive(active: boolean): void {
    this.matchActive = active;
    this.updateCrowdAmbience();
  }

  /** Informs the engine of the current match speed multiplier so fast-forward never spams SFX. */
  public setPlaybackSpeed(speed: number): void {
    this.playbackSpeed = Math.max(1, speed);
  }

  /** Smoothly adjusts stadium crowd tension based on real-time attacking threat [0..1]. */
  public setThreatLevel(threat: number): void {
    this.threatLevel = Math.max(0, Math.min(1, threat));
    if (!this.enabled || !this.started) return;
    this.updateCrowdAmbience();
  }

  public playKick(power = 0.7): void {
    if (!this.enabled || !this.ctx || !this.dryBus || !this.reverbBus || !this.noiseBuffer) return;
    if (this.playbackSpeed >= 8) return; // avoid kick spam at high speeds

    const nowMs = performance.now();
    if (nowMs - this.lastKickMs < 220) return;
    this.lastKickMs = nowMs;

    const p = Math.max(0.35, Math.min(1.0, power));
    const jitter = 0.93 + Math.random() * 0.14;
    const now = this.ctx.currentTime;

    // 1. Warm leather body thump
    const osc = this.ctx.createOscillator();
    const oscGain = this.ctx.createGain();
    osc.type = 'sine';
    osc.frequency.setValueAtTime((118 + p * 28) * jitter, now);
    osc.frequency.exponentialRampToValueAtTime(44, now + 0.055);

    oscGain.gain.setValueAtTime(0.001, now);
    oscGain.gain.linearRampToValueAtTime(0.18 * p, now + 0.004);
    oscGain.gain.exponentialRampToValueAtTime(0.001, now + 0.085);

    osc.connect(oscGain);
    oscGain.connect(this.dryBus);
    oscGain.connect(this.reverbBus);
    osc.start(now);
    osc.stop(now + 0.095);

    // 2. Short boot-on-leather transient snap
    const snap = this.ctx.createBufferSource();
    snap.buffer = this.noiseBuffer;
    const offset = Math.random() * 6;
    const snapFilter = this.ctx.createBiquadFilter();
    snapFilter.type = 'bandpass';
    snapFilter.frequency.value = 1050 * jitter;
    snapFilter.Q.value = 1.4;

    const snapGain = this.ctx.createGain();
    snapGain.gain.setValueAtTime(0.001, now);
    snapGain.gain.linearRampToValueAtTime(0.11 * p, now + 0.003);
    snapGain.gain.exponentialRampToValueAtTime(0.001, now + 0.026);

    snap.connect(snapFilter);
    snapFilter.connect(snapGain);
    snapGain.connect(this.dryBus);
    snap.start(now, offset, 0.035);
  }

  public playWhistle(style: 'short' | 'double' | 'fulltime' = 'short'): void {
    if (!this.enabled || !this.ctx || !this.dryBus || !this.reverbBus || !this.noiseBuffer) return;
    if (style === 'short' && this.playbackSpeed >= 16) return;

    const nowMs = performance.now();
    if (style === 'short' && nowMs - this.lastWhistleMs < 700) return;
    this.lastWhistleMs = nowMs;

    const pulses =
      style === 'fulltime'
        ? [
            { off: 0, dur: 0.2 },
            { off: 0.3, dur: 0.2 },
            { off: 0.62, dur: 0.46 },
          ]
        : style === 'double'
        ? [
            { off: 0, dur: 0.19 },
            { off: 0.28, dur: 0.32 },
          ]
        : [{ off: 0, dur: 0.22 }];

    const base = this.ctx.currentTime;
    for (const p of pulses) {
      const start = base + p.off;
      const jitter = 0.985 + Math.random() * 0.03;

      // Soft warm filter so the whistle sits naturally on the pitch, never piercing
      const outFilter = this.ctx.createBiquadFilter();
      outFilter.type = 'lowpass';
      outFilter.frequency.value = 3700;
      outFilter.Q.value = 0.5;

      const drySend = this.ctx.createGain();
      drySend.gain.value = 0.48;
      const wetSend = this.ctx.createGain();
      wetSend.gain.value = 0.58;
      outFilter.connect(drySend);
      outFilter.connect(wetSend);
      drySend.connect(this.dryBus);
      wetSend.connect(this.reverbBus);

      // Dual-chamber referee whistle tone (fundamental + subtle lower body resonance)
      const mainOsc = this.ctx.createOscillator();
      mainOsc.type = 'sine';
      mainOsc.frequency.setValueAtTime(2640 * jitter, start);
      mainOsc.frequency.linearRampToValueAtTime(2690 * jitter, start + 0.04);
      mainOsc.frequency.linearRampToValueAtTime(2610 * jitter, start + p.dur);

      const subOsc = this.ctx.createOscillator();
      subOsc.type = 'sine';
      subOsc.frequency.setValueAtTime(2390 * jitter, start);
      const subGain = this.ctx.createGain();
      subGain.gain.value = 0.24;

      // Gentle pea-trill FM & subtle AM
      const trillLfo = this.ctx.createOscillator();
      trillLfo.type = 'sine';
      trillLfo.frequency.value = 28;
      const fmDepth = this.ctx.createGain();
      fmDepth.gain.value = 24;
      trillLfo.connect(fmDepth);
      fmDepth.connect(mainOsc.frequency);

      const env = this.ctx.createGain();
      env.gain.setValueAtTime(0.0005, start);
      env.gain.linearRampToValueAtTime(0.068, start + 0.028);
      env.gain.setValueAtTime(0.062, start + Math.max(0.04, p.dur - 0.045));
      env.gain.exponentialRampToValueAtTime(0.0005, start + p.dur);

      // Subtle breath air layer
      const breath = this.ctx.createBufferSource();
      breath.buffer = this.noiseBuffer;
      const breathFilt = this.ctx.createBiquadFilter();
      breathFilt.type = 'bandpass';
      breathFilt.frequency.value = 3050;
      breathFilt.Q.value = 2.2;
      const breathGain = this.ctx.createGain();
      breathGain.gain.setValueAtTime(0.0005, start);
      breathGain.gain.linearRampToValueAtTime(0.025, start + 0.02);
      breathGain.gain.exponentialRampToValueAtTime(0.0005, start + p.dur);

      mainOsc.connect(env);
      subOsc.connect(subGain);
      subGain.connect(env);
      env.connect(outFilter);

      breath.connect(breathFilt);
      breathFilt.connect(breathGain);
      breathGain.connect(outFilter);

      mainOsc.start(start);
      subOsc.start(start);
      trillLfo.start(start);
      breath.start(start, Math.random() * 5, p.dur + 0.03);

      mainOsc.stop(start + p.dur + 0.03);
      subOsc.stop(start + p.dur + 0.03);
      trillLfo.stop(start + p.dur + 0.03);
    }
  }

  public playPostHit(): void {
    if (!this.enabled || !this.ctx || !this.dryBus || !this.reverbBus) return;
    const nowMs = performance.now();
    if (nowMs - this.lastPostMs < 500) return;
    this.lastPostMs = nowMs;

    const now = this.ctx.currentTime;
    const postFilter = this.ctx.createBiquadFilter();
    postFilter.type = 'lowpass';
    postFilter.frequency.value = 2100;
    postFilter.connect(this.dryBus);
    postFilter.connect(this.reverbBus);

    // Impact thud
    const thud = this.ctx.createOscillator();
    const thudGain = this.ctx.createGain();
    thud.type = 'sine';
    thud.frequency.setValueAtTime(112, now);
    thud.frequency.exponentialRampToValueAtTime(48, now + 0.05);
    thudGain.gain.setValueAtTime(0.18, now);
    thudGain.gain.exponentialRampToValueAtTime(0.001, now + 0.08);
    thud.connect(thudGain);
    thudGain.connect(postFilter);
    thud.start(now);
    thud.stop(now + 0.09);

    // Hollow damped aluminum resonance
    const modes = [
      { freq: 292, amp: 0.11, decay: 0.21 },
      { freq: 638, amp: 0.055, decay: 0.14 },
    ];
    for (const m of modes) {
      const osc = this.ctx.createOscillator();
      const g = this.ctx.createGain();
      osc.type = 'sine';
      osc.frequency.setValueAtTime(m.freq, now);
      g.gain.setValueAtTime(0.001, now);
      g.gain.linearRampToValueAtTime(m.amp, now + 0.004);
      g.gain.exponentialRampToValueAtTime(0.0008, now + m.decay);
      osc.connect(g);
      g.connect(postFilter);
      osc.start(now);
      osc.stop(now + m.decay + 0.02);
    }
  }

  public playCrowdGasp(): void {
    if (!this.enabled || !this.ctx || !this.dryBus || !this.reverbBus || !this.noiseBuffer) return;
    if (this.playbackSpeed >= 16) return;

    const nowMs = performance.now();
    if (nowMs - this.lastGaspMs < 1300) return;
    this.lastGaspMs = nowMs;

    const now = this.ctx.currentTime;
    const src = this.ctx.createBufferSource();
    src.buffer = this.noiseBuffer;

    // Warm dual vocal-formant "ooooh" swell
    const f1 = this.ctx.createBiquadFilter();
    f1.type = 'bandpass';
    f1.frequency.setValueAtTime(410, now);
    f1.frequency.exponentialRampToValueAtTime(620, now + 0.24);
    f1.frequency.exponentialRampToValueAtTime(360, now + 1.05);
    f1.Q.value = 1.25;

    const f2 = this.ctx.createBiquadFilter();
    f2.type = 'bandpass';
    f2.frequency.setValueAtTime(920, now);
    f2.frequency.exponentialRampToValueAtTime(1240, now + 0.22);
    f2.frequency.exponentialRampToValueAtTime(760, now + 1.0);
    f2.Q.value = 1.6;

    const g1 = this.ctx.createGain();
    g1.gain.setValueAtTime(0.001, now);
    g1.gain.linearRampToValueAtTime(0.24, now + 0.2);
    g1.gain.exponentialRampToValueAtTime(0.001, now + 1.15);

    const g2 = this.ctx.createGain();
    g2.gain.setValueAtTime(0.001, now);
    g2.gain.linearRampToValueAtTime(0.09, now + 0.2);
    g2.gain.exponentialRampToValueAtTime(0.001, now + 1.05);

    src.connect(f1);
    f1.connect(g1);
    g1.connect(this.dryBus);
    g1.connect(this.reverbBus);

    src.connect(f2);
    f2.connect(g2);
    g2.connect(this.reverbBus);

    src.start(now, Math.random() * 5, 1.25);
  }

  public playGoalRoar(): void {
    if (!this.enabled || !this.ctx || !this.dryBus || !this.reverbBus || !this.noiseBuffer) return;
    const nowMs = performance.now();
    if (nowMs - this.lastGoalMs < 2000) return;
    this.lastGoalMs = nowMs;

    const now = this.ctx.currentTime;

    // Layer 1: Full-bodied stadium cheer body (low-mid formant roar)
    const bodySrc = this.ctx.createBufferSource();
    bodySrc.buffer = this.noiseBuffer;
    const bodyFilt = this.ctx.createBiquadFilter();
    bodyFilt.type = 'bandpass';
    bodyFilt.frequency.setValueAtTime(420, now);
    bodyFilt.frequency.exponentialRampToValueAtTime(760, now + 0.35);
    bodyFilt.frequency.exponentialRampToValueAtTime(510, now + 2.9);
    bodyFilt.Q.value = 0.85;

    const bodyGain = this.ctx.createGain();
    bodyGain.gain.setValueAtTime(0.002, now);
    bodyGain.gain.linearRampToValueAtTime(0.46, now + 0.22);
    bodyGain.gain.setValueAtTime(0.41, now + 1.45);
    bodyGain.gain.exponentialRampToValueAtTime(0.001, now + 3.25);

    bodySrc.connect(bodyFilt);
    bodyFilt.connect(bodyGain);
    bodyGain.connect(this.dryBus);
    bodyGain.connect(this.reverbBus);
    bodySrc.start(now, Math.random() * 4, 3.4);

    // Layer 2: Delayed stand eruption (upper vocal harmonics in stadium air)
    const cheerSrc = this.ctx.createBufferSource();
    cheerSrc.buffer = this.noiseBuffer;
    const cheerFilt = this.ctx.createBiquadFilter();
    cheerFilt.type = 'bandpass';
    cheerFilt.frequency.setValueAtTime(880, now + 0.07);
    cheerFilt.frequency.exponentialRampToValueAtTime(1260, now + 0.42);
    cheerFilt.frequency.exponentialRampToValueAtTime(760, now + 2.7);
    cheerFilt.Q.value = 1.1;

    const cheerGain = this.ctx.createGain();
    cheerGain.gain.setValueAtTime(0.001, now + 0.07);
    cheerGain.gain.linearRampToValueAtTime(0.16, now + 0.35);
    cheerGain.gain.setValueAtTime(0.13, now + 1.3);
    cheerGain.gain.exponentialRampToValueAtTime(0.001, now + 2.9);

    cheerSrc.connect(cheerFilt);
    cheerFilt.connect(cheerGain);
    cheerGain.connect(this.reverbBus);
    cheerSrc.start(now + 0.07, Math.random() * 4, 3.0);
  }

  public dispose(): void {
    if (this.ctx) {
      this.ctx.close().catch(() => {});
      this.ctx = null;
      this.masterGain = null;
      this.dryBus = null;
      this.reverbBus = null;
      this.crowdBus = null;
      this.crowdMidFilter = null;
      this.crowdBedGain = null;
      this.noiseBuffer = null;
      this.started = false;
    }
  }
}
