import React, { useState } from 'react';
import { ArrowLeft, FileSignature } from 'lucide-react';
import { attrColorClass, formatMoney, posBadgeClass, rpc } from '../api';
import type { PlayerProfileData } from '../types';
import { AttributeRadar } from '../components/AttributeRadar';

interface PlayerProfileViewProps {
  profile: PlayerProfileData;
  onBack: () => void;
  onRefreshProfile: (pid: string) => void;
}

const POS_COORDS: Record<string, [number, number]> = {
  GK: [50, 90],
  LB: [18, 72],
  CB: [50, 74],
  RB: [82, 72],
  LWB: [16, 58],
  RWB: [84, 58],
  DM: [50, 58],
  LM: [18, 45],
  CM: [50, 45],
  RM: [82, 45],
  AM: [50, 31],
  LW: [20, 22],
  RW: [80, 22],
  ST: [50, 14],
};

export const PlayerProfileView: React.FC<PlayerProfileViewProps> = ({
  profile,
  onBack,
  onRefreshProfile,
}) => {
  const { player: p, scout_estimate: est } = profile;
  const [wageOffer, setWageOffer] = useState<string>(String(p.contract.weekly_wage + 2500));
  const [yearsOffer, setYearsOffer] = useState<number>(3);
  const [renewalMsg, setRenewalMsg] = useState<{ ok: boolean; text: string } | null>(null);

  const handleRenew = async () => {
    try {
      const res = await rpc<{ accepted: boolean; message: string }>('renew_contract', {
        player_id: p.id,
        weekly_wage: parseInt(wageOffer, 10) || p.contract.weekly_wage,
        contract_years: yearsOffer,
      });
      setRenewalMsg({ ok: res.accepted, text: res.message });
      if (res.accepted) onRefreshProfile(p.id);
    } catch (e: any) {
      setRenewalMsg({ ok: false, text: e?.message || 'Renewal failed' });
    }
  };

  const renderAttrGroup = (title: string, attrs: [string, string][], source: Record<string, number>) => (
    <div className="fm-card overflow-hidden">
      <div className="fm-card-header">{title}</div>
      <div className="p-3 space-y-1.5">
        {attrs.map(([label, key]) => {
          const v = source[key] ?? 10;
          return (
            <div key={key} className="flex items-center justify-between text-xs">
              <span className="text-slate-300">{label}</span>
              <span
                className={`w-7 h-5 inline-flex items-center justify-center rounded border font-bold tabular-nums text-[11px] ${attrColorClass(
                  v
                )}`}
              >
                {v}
              </span>
            </div>
          );
        })}
      </div>
    </div>
  );

  const st = p.season_stats;
  const passAcc = st.passes_attempted > 0 ? Math.round((st.passes_completed / st.passes_attempted) * 100) : 0;

  return (
    <div className="h-full overflow-y-auto pr-1 space-y-4">
      {/* Top Player Banner */}
      <div className="fm-card p-5 flex flex-wrap items-center justify-between gap-4">
        <div className="flex items-center gap-4">
          <button
            type="button"
            onClick={onBack}
            className="p-2 rounded-lg bg-slate-800 hover:bg-slate-700 text-slate-200 border border-slate-700 cursor-pointer"
            title="Back"
          >
            <ArrowLeft className="w-4 h-4" />
          </button>
          <div className="w-14 h-14 rounded-2xl bg-gradient-to-br from-slate-800 to-slate-900 border border-slate-700 flex items-center justify-center text-2xl font-black text-sky-300 tabular-nums">
            {p.shirt_number || '—'}
          </div>
          <div>
            <div className="flex items-center gap-2.5">
              <h2 className="text-2xl font-extrabold text-white">{p.name}</h2>
              <span className={`px-2.5 py-0.5 rounded border text-xs font-bold ${posBadgeClass(p.position)}`}>
                {p.position}
              </span>
              {p.secondary_positions.map((sp) => (
                <span key={sp} className="px-2 py-0.5 rounded bg-slate-800 text-slate-400 text-[11px] font-semibold">
                  {sp}
                </span>
              ))}
            </div>
            <div className="text-xs text-slate-400 mt-1 flex flex-wrap items-center gap-3 tabular-nums">
              <span className="text-slate-200 font-semibold">{profile.club_name}</span>
              <span>•</span>
              <span>Age {profile.age} ({p.date_of_birth})</span>
              <span>•</span>
              <span>{p.nationality}</span>
              <span>•</span>
              <span>{p.height_cm} cm / {p.weight_kg} kg</span>
              <span>•</span>
              <span>{p.preferred_foot} Foot</span>
            </div>
          </div>
        </div>

        <div className="flex items-center gap-5 tabular-nums">
          <div className="text-right">
            <div className="text-[10px] uppercase tracking-wider text-slate-500">Current Ability</div>
            <div className="text-xl font-black text-white">{profile.current_ability}</div>
            <div className="text-[11px] text-sky-400">
              Pot. {est.potential_low}–{est.potential_high} ({Math.round(est.confidence * 100)}%)
            </div>
          </div>
          <div className="h-10 w-px bg-slate-800" />
          <div className="text-right">
            <div className="text-[10px] uppercase tracking-wider text-slate-500">Market Value</div>
            <div className="text-xl font-black text-emerald-400">{formatMoney(profile.market_value)}</div>
            <div className="text-[11px] text-slate-400">
              {formatMoney(p.contract.weekly_wage)}/wk • Exp {p.contract.expiry_year}
            </div>
          </div>
        </div>
      </div>

      {/* Main Content: 3-Column Attributes + Right Analytical Column (Radar, Position Map, Contract) */}
      <div className="grid grid-cols-12 gap-4">
        <div className="col-span-3">
          {renderAttrGroup(
            'Technical',
            [
              ['Finishing', 'finishing'],
              ['Passing', 'passing'],
              ['First Touch', 'first_touch'],
              ['Dribbling', 'dribbling'],
              ['Crossing', 'crossing'],
              ['Tackling', 'tackling'],
              ['Heading', 'heading'],
              ['Long Shots', 'long_shots'],
              ['Technique', 'technique'],
              ['GK Reflexes', 'gk_reflexes'],
              ['GK Handling', 'gk_handling'],
              ['GK Positioning', 'gk_positioning'],
            ],
            p.technical
          )}
        </div>

        <div className="col-span-3">
          {renderAttrGroup(
            'Mental',
            [
              ['Decisions', 'decisions'],
              ['Anticipation', 'anticipation'],
              ['Vision', 'vision'],
              ['Composure', 'composure'],
              ['Positioning', 'positioning'],
              ['Concentration', 'concentration'],
              ['Teamwork', 'teamwork'],
              ['Work Rate', 'work_rate'],
              ['Off The Ball', 'off_the_ball'],
            ],
            p.mental
          )}
        </div>

        <div className="col-span-3 space-y-4">
          {renderAttrGroup(
            'Physical',
            [
              ['Acceleration', 'acceleration'],
              ['Pace', 'pace'],
              ['Stamina', 'stamina'],
              ['Strength', 'strength'],
              ['Agility', 'agility'],
              ['Balance', 'balance'],
              ['Jumping', 'jumping'],
            ],
            p.physical
          )}

          {renderAttrGroup(
            'Personality',
            [
              ['Professionalism', 'professionalism'],
              ['Ambition', 'ambition'],
              ['Determination', 'determination'],
              ['Consistency', 'consistency'],
              ['Temperament', 'temperament'],
            ],
            p.personality
          )}
        </div>

        {/* Right Analytical Column */}
        <div className="col-span-3 space-y-4">
          <div className="fm-card overflow-hidden">
            <div className="fm-card-header">Attribute Profile</div>
            <div className="p-3">
              <AttributeRadar
                technical={p.technical}
                physical={p.physical}
                mental={p.mental}
                isGoalkeeper={p.position === 'GK'}
              />
            </div>
          </div>

          {/* Position Map */}
          <div className="fm-card overflow-hidden">
            <div className="fm-card-header">Positional Familiarity</div>
            <div className="p-3 flex justify-center">
              <svg viewBox="0 0 100 105" className="w-36 h-40 rounded-lg border border-emerald-800/60 bg-[#144324]">
                <rect x="4" y="4" width="92" height="97" fill="none" stroke="rgba(255,255,255,0.45)" strokeWidth="1" />
                <line x1="4" y1="52.5" x2="96" y2="52.5" stroke="rgba(255,255,255,0.4)" strokeWidth="1" />
                <circle cx="50" cy="52.5" r="11" fill="none" stroke="rgba(255,255,255,0.4)" strokeWidth="1" />
                <rect x="24" y="4" width="52" height="16" fill="none" stroke="rgba(255,255,255,0.4)" strokeWidth="1" />
                <rect x="24" y="85" width="52" height="16" fill="none" stroke="rgba(255,255,255,0.4)" strokeWidth="1" />
                {Object.entries(POS_COORDS).map(([pos, [x, y]]) => {
                  const isNatural = p.position === pos;
                  const isSec = p.secondary_positions.includes(pos);
                  if (!isNatural && !isSec) return null;
                  return (
                    <g key={pos}>
                      <circle
                        cx={x}
                        cy={y}
                        r={isNatural ? 6.5 : 4.8}
                        fill={isNatural ? '#22c55e' : '#eab308'}
                        stroke="#080c14"
                        strokeWidth="1.2"
                      />
                    </g>
                  );
                })}
              </svg>
            </div>
          </div>

          {/* Contract Renewal */}
          {profile.is_user_player && (
            <div className="fm-card overflow-hidden">
              <div className="fm-card-header">
                <span className="flex items-center gap-1.5">
                  <FileSignature className="w-3.5 h-3.5 text-emerald-400" />
                  Contract Renewal
                </span>
              </div>
              <div className="p-3 space-y-2.5 text-xs">
                <div className="flex items-center gap-2">
                  <input
                    type="number"
                    value={wageOffer}
                    onChange={(e) => setWageOffer(e.target.value)}
                    className="w-full px-2.5 py-1.5 rounded bg-slate-950 border border-slate-700 tabular-nums text-white"
                  />
                  <select
                    value={yearsOffer}
                    onChange={(e) => setYearsOffer(Number(e.target.value))}
                    className="px-2 py-1.5 rounded bg-slate-950 border border-slate-700 text-white"
                  >
                    {[2, 3, 4, 5].map((y) => (
                      <option key={y} value={y}>
                        {y} yrs
                      </option>
                    ))}
                  </select>
                </div>
                <button
                  type="button"
                  onClick={handleRenew}
                  className="w-full py-2 rounded-lg bg-emerald-600 hover:bg-emerald-500 text-white font-bold cursor-pointer"
                >
                  Offer New Contract
                </button>
                {renewalMsg && (
                  <p className={renewalMsg.ok ? 'text-emerald-300' : 'text-rose-300'}>{renewalMsg.text}</p>
                )}
              </div>
            </div>
          )}
        </div>
      </div>

      {/* Season Performance Strip */}
      <div className="fm-card p-4 grid grid-cols-6 gap-3 text-center tabular-nums">
        {[
          ['Appearances', st.appearances ?? 0],
          ['Minutes', st.minutes_played ?? 0],
          ['Goals (xG)', `${st.goals ?? 0} (${(st.xg ?? 0).toFixed(2)})`],
          ['Assists (xA)', `${st.assists ?? 0} (${(st.xa ?? 0).toFixed(2)})`],
          ['Pass Acc', `${passAcc}%`],
          ['Tackles / Int', `${st.tackles_won ?? 0} / ${st.interceptions ?? 0}`],
        ].map(([k, v]) => (
          <div key={String(k)} className="p-2.5 rounded-lg bg-slate-900/75 border border-slate-800/80">
            <div className="text-[10px] uppercase tracking-wider text-slate-500">{k}</div>
            <div className="text-base font-extrabold text-white mt-0.5">{v}</div>
          </div>
        ))}
      </div>
    </div>
  );
};
