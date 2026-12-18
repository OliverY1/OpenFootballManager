function resolveBridgePort(): number {
  if (typeof window !== 'undefined') {
    const raw = new URLSearchParams(window.location.search).get('bridgePort');
    const parsed = raw ? parseInt(raw, 10) : NaN;
    if (Number.isInteger(parsed) && parsed >= 1024 && parsed <= 65535) {
      return parsed;
    }
  }
  return 47890;
}

function resolveBridgeToken(): string {
  if (typeof window !== 'undefined') {
    return (new URLSearchParams(window.location.search).get('bridgeToken') || '').trim();
  }
  return '';
}

let currentBridgePort = resolveBridgePort();
let currentBridgeToken = resolveBridgeToken();
let reqCounter = 1;

export function getBridgePort(): number {
  return currentBridgePort;
}

export function setBridgeConnection(port: number, token: string): void {
  if (Number.isInteger(port) && port >= 1024 && port <= 65535) {
    currentBridgePort = port;
  }
  currentBridgeToken = (token || '').trim();
}

export function sanitizeSlotName(raw: string): string {
  const cleaned = (raw || '').replace(/[^a-zA-Z0-9_-]/g, '_');
  return cleaned.length > 0 ? cleaned : 'career_save';
}

export async function rpc<T = any>(method: string, params: Record<string, unknown> = {}): Promise<T> {
  const id = reqCounter++;
  const headers: Record<string, string> = { 'Content-Type': 'application/json' };
  if (currentBridgeToken) {
    headers['X-OFM-Token'] = currentBridgeToken;
  }
  const res = await fetch(`http://127.0.0.1:${currentBridgePort}/rpc`, {
    method: 'POST',
    headers,
    body: JSON.stringify({ id, method, params }),
  });
  if (!res.ok) {
    throw new Error(`Engine bridge HTTP ${res.status}`);
  }
  const data = await res.json();
  if (data.error) {
    throw new Error(String(data.error));
  }
  return data.result as T;
}

export function formatMoney(amount: number): string {
  const sign = amount < 0 ? '-' : '';
  const abs = Math.abs(amount);
  if (abs >= 1_000_000) return `${sign}$${(abs / 1_000_000).toFixed(2)}M`;
  if (abs >= 1_000) return `${sign}$${(abs / 1_000).toFixed(1)}K`;
  return `${sign}$${Math.round(abs)}`;
}

/** FM-style crisp color-coded 1-20 attribute cells (flat, scannable, high-contrast). */
export function attrColorClass(val: number): string {
  if (val >= 17) return 'bg-[#1c3329] text-[#5ce09e] border-[#295c44]';
  if (val >= 14) return 'bg-[#2a2818] text-[#e8c664] border-[#4e4622]';
  if (val >= 10) return 'bg-[#1b1f26] text-[#d4d8e0] border-[#2d323d]';
  return 'bg-[#13151a] text-[#6d7483] border-[#22252e]';
}

/** Crisp flat positional tag — disciplined muted palette without bright left stripes. */
export function posBadgeClass(pos: string): string {
  if (pos === 'GK') return 'bg-[#1e1b13] text-[#e0b85c] border-[#3a3320]';
  if (['LB', 'CB', 'RB', 'LWB', 'RWB'].includes(pos))
    return 'bg-[#141c24] text-[#83b5e3] border-[#263647]';
  if (['DM', 'CM', 'LM', 'RM', 'AM'].includes(pos))
    return 'bg-[#132019] text-[#6dc999] border-[#233d30]';
  return 'bg-[#231517] text-[#e38688] border-[#3f2528]';
}

export function abilityToStars(ca: number): number {
  return Math.max(1, Math.min(5, Math.round(((ca - 75) / 90) * 8) / 2));
}

/** Returns high-contrast ink (`#f8fafc` or `#0f172a`) for any 6-digit hex background color. */
export function contrastInkForHex(hex: string): string {
  const clean = (hex || '#1e293b').replace('#', '');
  if (clean.length !== 6) return '#f8fafc';
  const r = parseInt(clean.slice(0, 2), 16) || 0;
  const g = parseInt(clean.slice(2, 4), 16) || 0;
  const b = parseInt(clean.slice(4, 6), 16) || 0;
  const luma = 0.299 * r + 0.587 * g + 0.114 * b;
  return luma > 152 ? '#0f172a' : '#f8fafc';
}

/** Formats PascalCase, snake_case, or boolean tactical/domain identifiers cleanly for display. */
export function prettyEnum(val: string | boolean): string {
  if (typeof val === 'boolean') return val ? 'Enabled' : 'Disabled';
  if (val === 'true') return 'Enabled';
  if (val === 'false') return 'Disabled';
  return val
    .replace(/_/g, ' ')
    .replace(/([a-z])([A-Z])/g, '$1 $2')
    .replace(/\b\w/g, (c) => c.toUpperCase())
    .trim();
}
