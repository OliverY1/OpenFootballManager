const BRIDGE_URL = 'http://127.0.0.1:47890/rpc';
let reqCounter = 1;

export async function rpc<T = any>(method: string, params: Record<string, unknown> = {}): Promise<T> {
  const id = reqCounter++;
  const res = await fetch(BRIDGE_URL, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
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

/** Flat positional tag with solid left color accent — no translucent neon pills. */
export function posBadgeClass(pos: string): string {
  if (pos === 'GK') return 'bg-[#1c1a14] text-[#e0b85c] border-l-2 border-l-[#d4a238] border-[#2c2920]';
  if (['LB', 'CB', 'RB', 'LWB', 'RWB'].includes(pos))
    return 'bg-[#151c24] text-[#83b5e3] border-l-2 border-l-[#4c88c4] border-[#25303d]';
  if (['DM', 'CM', 'LM', 'RM', 'AM'].includes(pos))
    return 'bg-[#14201a] text-[#6dc999] border-l-2 border-l-[#289c66] border-[#23362c]';
  return 'bg-[#221617] text-[#e38688] border-l-2 border-l-[#c94648] border-[#382325]';
}

export function abilityToStars(ca: number): number {
  return Math.max(1, Math.min(5, Math.round(((ca - 75) / 90) * 8) / 2));
}
