/**
 * Procedural Stadium Audio Engine (100% Web Audio API, zero external files).
 * Generates live threat-reactive crowd ambience, referee pea-whistles,
 * leather ball strikes, woodwork clangs, near-miss gasps, and stadium goal roars.
 */
export class StadiumAudioEngine {
  private ctx: AudioContext | null = null;
  private masterGain: GainNode | null = null;
  private crowdGain: GainNode | null = null;
  private crowdFilter: BiquadFilterNode | null = null;
  private noiseBuffer: AudioBuffer | null = null;
  private enabled = true;
  private started = false;

  public ensureStarted(): void {
    if (!this.enabled) return;
    if (this.ctx && this.ctx.state === 'suspended') {
      this.ctx.resume().catch(() => {});
      return;
    }
    if (this.started) return;

    const AudioCtx = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
    if (!AudioCtx) return;

    const ctx = new AudioCtx();
    this.ctx = ctx;

    const master = ctx.createGain();
    master.gain.value = 0.42;
    master.connect(ctx.destination);
    this.masterGain = master;

    // 4-second loopable warm pink-brown noise buffer for stadium crowd murmur
    const sampleRate = ctx.sampleRate;
    const len = sampleRate * 4;
    const buf = ctx.createBuffer(2, len, sampleRate);
    for (let ch = 0; ch < 2; ch++) {
      const data = buf.getChannelData(ch);
      let b0 = 0;
      let b1 = 0;
      let b2 = 0;
      for (let i = 0; i < len; i++) {
        const white = Math.random() * 2 - 1;
        b0 = 0.997 * b0 + white * 0.029;
        b1 = 0.985 * b1 + white * 0.032;
        b2 = 0.950 * b2 + white * 0.048;
        data[i] = Math.max(-1, Math.min(1, (b0 + b1 + b2 + white * 0.015) * 1.4));
      }
    }
    this.noiseBuffer = buf;

    const src = ctx.createBufferSource();
    src.buffer = buf;
    src.loop = true;

    const filter = ctx.createBiquadFilter();
    filter.type = 'bandpass';
    filter.frequency.value = 460;
    filter.Q.value = 0.7;

    const crowdGain = ctx.createGain();
    crowdGain.gain.value = 0.14;

    src.connect(filter);
    filter.connect(crowdGain);
    crowdGain.connect(master);
    src.start();

    this.crowdFilter = filter;
    this.crowdGain = crowdGain;
    this.started = true;
  }

  public setEnabled(on: boolean): void {
    this.enabled = on;
    if (!this.ctx || !this.masterGain) {
      if (on) this.ensureStarted();
      return;
    }
    const now = this.ctx.currentTime;
    this.masterGain.gain.cancelScheduledValues(now);
    this.masterGain.gain.setTargetAtTime(on ? 0.42 : 0.0, now, 0.08);
    if (on && this.ctx.state === 'suspended') {
      this.ctx.resume().catch(() => {});
    }
  }

  /** Smoothly adjusts stadium crowd tension based on real-time attacking threat [0..1]. */
  public setThreatLevel(threat: number): void {
    if (!this.enabled || !this.ctx || !this.crowdGain || !this.crowdFilter) return;
    const t = Math.max(0, Math.min(1, threat));
    const now = this.ctx.currentTime;
    this.crowdGain.gain.setTargetAtTime(0.12 + t * 0.24, now, 0.25);
    this.crowdFilter.frequency.setTargetAtTime(420 + t * 520, now, 0.25);
  }

  public playKick(power = 0.7): void {
    if (!this.enabled || !this.ctx || !this.masterGain) return;
    const now = this.ctx.currentTime;
    const osc = this.ctx.createOscillator();
    const gain = this.ctx.createGain();
    osc.type = 'sine';
    osc.frequency.setValueAtTime(115 + power * 45, now);
    osc.frequency.exponentialRampToValueAtTime(38, now + 0.09);

    gain.gain.setValueAtTime(0.22 * power, now);
    gain.gain.exponentialRampToValueAtTime(0.001, now + 0.11);

    osc.connect(gain);
    gain.connect(this.masterGain);
    osc.start(now);
    osc.stop(now + 0.12);
  }

  public playWhistle(style: 'short' | 'double' | 'fulltime' = 'short'): void {
    if (!this.enabled || !this.ctx || !this.masterGain) return;
    const pulses =
      style === 'fulltime'
        ? [
            { off: 0, dur: 0.24 },
            { off: 0.34, dur: 0.22 },
            { off: 0.66, dur: 0.52 },
          ]
        : style === 'double'
        ? [
            { off: 0, dur: 0.22 },
            { off: 0.30, dur: 0.35 },
          ]
        : [{ off: 0, dur: 0.28 }];

    const base = this.ctx.currentTime;
    for (const p of pulses) {
      const start = base + p.off;
      const carrier = this.ctx.createOscillator();
      const lfo = this.ctx.createOscillator();
      const lfoGain = this.ctx.createGain();
      const env = this.ctx.createGain();

      carrier.type = 'sine';
      carrier.frequency.setValueAtTime(2820, start);
      lfo.type = 'sine';
      lfo.frequency.setValueAtTime(38, start);
      lfoGain.gain.setValueAtTime(95, start);

      lfo.connect(lfoGain);
      lfoGain.connect(carrier.frequency);

      env.gain.setValueAtTime(0.001, start);
      env.gain.linearRampToValueAtTime(0.15, start + 0.025);
      env.gain.setValueAtTime(0.14, start + p.dur - 0.04);
      env.gain.exponentialRampToValueAtTime(0.001, start + p.dur);

      carrier.connect(env);
      env.connect(this.masterGain);
      carrier.start(start);
      lfo.start(start);
      carrier.stop(start + p.dur + 0.02);
      lfo.stop(start + p.dur + 0.02);
    }
  }

  public playPostHit(): void {
    if (!this.enabled || !this.ctx || !this.masterGain) return;
    const now = this.ctx.currentTime;
    for (const freq of [430, 885, 1340]) {
      const osc = this.ctx.createOscillator();
      const gain = this.ctx.createGain();
      osc.type = 'triangle';
      osc.frequency.setValueAtTime(freq, now);
      gain.gain.setValueAtTime(0.14, now);
      gain.gain.exponentialRampToValueAtTime(0.001, now + 0.42);
      osc.connect(gain);
      gain.connect(this.masterGain);
      osc.start(now);
      osc.stop(now + 0.45);
    }
  }

  public playCrowdGasp(): void {
    if (!this.enabled || !this.ctx || !this.masterGain || !this.noiseBuffer) return;
    const now = this.ctx.currentTime;
    const src = this.ctx.createBufferSource();
    src.buffer = this.noiseBuffer;
    const filt = this.ctx.createBiquadFilter();
    filt.type = 'bandpass';
    filt.frequency.setValueAtTime(620, now);
    filt.frequency.exponentialRampToValueAtTime(1250, now + 0.22);
    filt.frequency.exponentialRampToValueAtTime(480, now + 0.85);
    filt.Q.value = 1.1;

    const gain = this.ctx.createGain();
    gain.gain.setValueAtTime(0.01, now);
    gain.gain.linearRampToValueAtTime(0.32, now + 0.18);
    gain.gain.exponentialRampToValueAtTime(0.001, now + 0.95);

    src.connect(filt);
    filt.connect(gain);
    gain.connect(this.masterGain);
    src.start(now);
    src.stop(now + 1.0);
  }

  public playGoalRoar(): void {
    if (!this.enabled || !this.ctx || !this.masterGain || !this.noiseBuffer) return;
    const now = this.ctx.currentTime;
    const src = this.ctx.createBufferSource();
    src.buffer = this.noiseBuffer;

    const filt = this.ctx.createBiquadFilter();
    filt.type = 'bandpass';
    filt.frequency.setValueAtTime(520, now);
    filt.frequency.exponentialRampToValueAtTime(1450, now + 0.35);
    filt.frequency.exponentialRampToValueAtTime(760, now + 2.6);
    filt.Q.value = 0.65;

    const gain = this.ctx.createGain();
    gain.gain.setValueAtTime(0.02, now);
    gain.gain.linearRampToValueAtTime(0.62, now + 0.22);
    gain.gain.setValueAtTime(0.54, now + 1.35);
    gain.gain.exponentialRampToValueAtTime(0.001, now + 2.95);

    src.connect(filt);
    filt.connect(gain);
    gain.connect(this.masterGain);
    src.start(now);
    src.stop(now + 3.0);
  }

  public dispose(): void {
    if (this.ctx) {
      this.ctx.close().catch(() => {});
      this.ctx = null;
      this.masterGain = null;
      this.crowdGain = null;
      this.crowdFilter = null;
      this.started = false;
    }
  }
}
