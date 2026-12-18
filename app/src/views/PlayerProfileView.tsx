import React, { useEffect, useState } from 'react';
import { ArrowLeft } from 'lucide-react';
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

  useEffect(() => {
    setWageOffer(String(p.contract.weekly_wage + 2500));
    setRenewalMsg(null);
  }, [p.id, p.contract.weekly_wage]);

  const handleRenew = async () => {
    const parsedWage = Number.parseInt(wageOffer, 10);
    if (!Number.isFinite(parsedWage) || parsedWage <= 0) {
      setRenewalMsg({ ok: false, text: 'Enter a valid positive weekly wage.' });
      return;
    }
    try {
      const res = await rpc<{ accepted: boolean; message: string }>('renew_contract', {
        player_id: p.id,
        weekly_wage: parsedWage,
        contract_years: yearsOffer,
      });
      setRenewalMsg({ ok: res.accepted, text: res.message });
      if (res.accepted) onRefreshProfile(p.id);
    } catch (e: any) {
      setRenewalMsg({ ok: false, text: e?.message || 'Renewal failed' });
    }
  };

  const renderAttrGroup = (title: string, attrs: [string, string][], source: Record<string, number>) => (
    <div className="ofm-panel overflow-hidden">
      <div className="ofm-panel-head">{title}</div>
      <div className="divide-y divide-[#1c1f27]">
        {attrs.map(([label, key]) => {
          const v = source[key] ?? 10;
          return (
            <div key={key} className="px-3.5 py-2 flex items-center justify-between text-[13px] hover:bg-[#1e232d]">
              <span className="text-[#d5dce6]">{label}</span>
              <span
                className={`w-8 h-6 inline-flex items-center justify-center border rounded-[3px] font-mono-num font-bold text-xs ${attrColorClass(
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
    <div className="h-full overflow-y-auto pr-1 space-y-3">
      {/* Top Player Dossier Header */}
      <div className="ofm-panel px-4 py-3.5 flex flex-wrap items-center justify-between gap-4">
        <div className="flex items-center gap-3.5">
          <button type="button" onClick={onBack} className="ofm-btn py-2 px-2.5" title="Back">
            <ArrowLeft className="w-4 h-4" />
          </button>
          <div className="w-14 h-14 bg-[#11141a] border border-[#3b4252] rounded-[4px] flex items-center justify-center font-display text-3xl font-bold text-white">
            {p.club_id ? p.shirt_number || '—' : 'FA'}
          </div>
          <div>
            <div className="flex items-center gap-2.5 flex-wrap">
              <h2 className="font-display text-3xl font-bold uppercase text-white leading-none">{p.name}</h2>
              <span className={`px-2 py-0.5 border text-xs font-bold rounded-[2px] ${posBadgeClass(p.position)}`}>
                {p.position}
              </span>
              {p.secondary_positions.map((sp) => (
                <span
                  key={sp}
                  className="px-2 py-0.5 bg-[#1e222b] border border-[#353b4a] text-[#b4bcc9] text-xs font-semibold rounded-[2px]"
                >
                  {sp}
                </span>
              ))}
              {(p.injury_days_remaining ?? 0) > 0 && (
                <span className="px-2 py-0.5 bg-[#331a1c] border border-[#7a2e32] text-[#f09294] text-xs font-mono-num font-bold rounded-[2px]">
                  INJ {p.injury_days_remaining}d{p.active_injury ? ` • ${p.active_injury}` : ''}
                </span>
              )}
              {p.contract.is_loan && (
                <span className="px-2 py-0.5 bg-[#2c2414] border border-[#7a6028] text-[#f0c766] text-xs font-bold uppercase rounded-[2px]">
                  On Loan
                </span>
              )}
            </div>
            <div className="text-xs text-[#b4bcc9] mt-1.5 flex flex-wrap items-center gap-2.5 font-mono-num">
              <span className="text-white font-sans font-semibold">{profile.club_name}</span>
              <span>•</span>
              <span>AGE {profile.age} ({p.date_of_birth})</span>
              <span>•</span>
              <span className="font-sans">{p.nationality}</span>
              <span>•</span>
              <span>{p.height_cm}cm / {p.weight_kg}kg</span>
              <span>•</span>
              <span className="font-sans">{p.preferred_foot} Foot</span>
            </div>
          </div>
        </div>

        <div className="flex items-center gap-6 font-mono-num">
          <div className="text-right">
            <div className="text-[11px] font-sans font-bold uppercase tracking-[0.07em] text-[#848d9e]">
              Current Ability
            </div>
            <div className="text-2xl font-bold text-white">{profile.current_ability}</div>
            <div className="text-xs text-[#b4bcc9]">
              POT {est.potential_low}–{est.potential_high} ({Math.round(est.confidence * 100)}%)
            </div>
          </div>
          <div className="h-10 w-px bg-[#292e3a]" />
          <div className="text-right">
            <div className="text-[11px] font-sans font-bold uppercase tracking-[0.07em] text-[#848d9e]">
              {p.club_id ? 'Estimated Value' : 'Contract Status'}
            </div>
            <div className="text-2xl font-bold text-[#5ce09e]">
              {p.club_id ? formatMoney(profile.market_value) : 'FREE AGENT'}
            </div>
            <div className="text-xs text-[#b4bcc9]">
              {p.club_id
                ? `${formatMoney(p.contract.weekly_wage)}/wk • EXP ${p.contract.expiry_year}`
                : 'Unattached — available on a free transfer'}
            </div>
          </div>
        </div>
      </div>

      {/* Main 4-Column Attribute & Analytical Grid */}
      <div className="grid grid-cols-12 gap-3">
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

        <div className="col-span-3 space-y-3">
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

        <div className="col-span-3 space-y-3">
          <div className="ofm-panel overflow-hidden">
            <div className="ofm-panel-head">Attribute Profile</div>
            <div className="p-2.5 bg-[#0f1115]">
              <AttributeRadar
                technical={p.technical}
                physical={p.physical}
                mental={p.mental}
                isGoalkeeper={p.position === 'GK'}
              />
            </div>
          </div>

          <div className="ofm-panel overflow-hidden">
            <div className="ofm-panel-head">Positional Map</div>
            <div className="p-3 flex justify-center bg-[#0f1115]">
              <svg viewBox="0 0 100 105" className="w-32 h-36 border border-[#2d4a36] bg-[#163d23]">
                <rect x="4" y="4" width="92" height="97" fill="none" stroke="rgba(255,255,255,0.4)" strokeWidth="1" />
                <line x1="4" y1="52.5" x2="96" y2="52.5" stroke="rgba(255,255,255,0.35)" strokeWidth="1" />
                <circle cx="50" cy="52.5" r="11" fill="none" stroke="rgba(255,255,255,0.35)" strokeWidth="1" />
                <rect x="24" y="4" width="52" height="16" fill="none" stroke="rgba(255,255,255,0.35)" strokeWidth="1" />
                <rect x="24" y="85" width="52" height="16" fill="none" stroke="rgba(255,255,255,0.35)" strokeWidth="1" />
                {Object.entries(POS_COORDS).map(([pos, [x, y]]) => {
                  const isNatural = p.position === pos;
                  const isSec = p.secondary_positions.includes(pos);
                  if (!isNatural && !isSec) return null;
                  return (
                    <circle
                      key={pos}
                      cx={x}
                      cy={y}
                      r={isNatural ? 6 : 4.5}
                      fill={isNatural ? '#28b073' : '#d4a238'}
                      stroke="#0d0e11"
                      strokeWidth="1.2"
                    />
                  );
                })}
              </svg>
            </div>
          </div>

          {profile.is_user_player && (
            <div className="ofm-panel overflow-hidden">
              <div className="ofm-panel-head">Contract Renewal</div>
              {p.contract.is_loan ? (
                <div className="p-3 text-xs text-[#9aa3b2]">
                  Currently on loan — returns to parent club at the end of the season.
                </div>
              ) : (
                <div className="p-3 space-y-2 text-xs">
                  <div className="flex items-center gap-1.5">
                    <input
                      type="number"
                      min={1000}
                      step={500}
                      value={wageOffer}
                      onChange={(e) => setWageOffer(e.target.value)}
                      className="ofm-input w-full font-mono-num"
                    />
                    <select
                      value={yearsOffer}
                      onChange={(e) => setYearsOffer(Number(e.target.value))}
                      className="ofm-select shrink-0"
                    >
                      {[1, 2, 3, 4, 5].map((y) => (
                        <option key={y} value={y}>
                          {y} {y === 1 ? 'yr' : 'yrs'}
                        </option>
                      ))}
                    </select>
                  </div>
                  <button type="button" onClick={handleRenew} className="ofm-btn-primary w-full">
                    Offer Contract
                  </button>
                  {renewalMsg && (
                    <p className={`text-[11px] ${renewalMsg.ok ? 'text-[#5ce09e]' : 'text-[#e38688]'}`}>
                      {renewalMsg.text}
                    </p>
                  )}
                </div>
              )}
            </div>
          )}
        </div>
      </div>

      {/* Season Telemetry Strip */}
      <div className="grid grid-cols-6 gap-px bg-[#262a33] border border-[#262a33] text-center font-mono-num">
        {[
          ['Appearances', st.appearances ?? 0],
          ['Minutes', st.minutes_played ?? 0],
          ['Goals (xG)', `${st.goals ?? 0} (${(st.xg ?? 0).toFixed(2)})`],
          ['Assists (xA)', `${st.assists ?? 0} (${(st.xa ?? 0).toFixed(2)})`],
          ['Pass Acc', `${passAcc}%`],
          ['Tackles / Int', `${st.tackles_won ?? 0} / ${st.interceptions ?? 0}`],
        ].map(([k, v]) => (
          <div key={String(k)} className="p-3.5 bg-[#161920]">
            <div className="text-[11px] uppercase tracking-[0.07em] text-[#848d9e] font-sans font-bold">{k}</div>
            <div className="text-base font-bold text-white mt-1">{v}</div>
          </div>
        ))}
      </div>

      {/* Career History Ledger (when seasons archived) */}
      {p.career_history && p.career_history.length > 0 && (
        <section className="ofm-panel overflow-hidden">
          <div className="ofm-panel-head">Career History</div>
          <table className="ofm-table">
            <thead>
              <tr>
                <th scope="col" className="py-1.5 px-3 text-left">Season</th>
                <th scope="col" className="py-1.5 px-3 text-left">Club</th>
                <th scope="col" className="py-1.5 px-3 text-right">Apps</th>
                <th scope="col" className="py-1.5 px-3 text-right">Goals</th>
                <th scope="col" className="py-1.5 px-3 text-right">Assists</th>
                <th scope="col" className="py-1.5 px-3 text-right">Avg Rating</th>
              </tr>
            </thead>
            <tbody>
              {[...p.career_history].reverse().map((h, i) => (
                <tr key={i}>
                  <td className="py-1.5 px-3 font-mono-num text-white font-semibold">{h.season}</td>
                  <td className="py-1.5 px-3 text-[#d8dce3]">{h.club_name}</td>
                  <td className="py-1.5 px-3 text-right font-mono-num text-[#9da4b0]">{h.appearances}</td>
                  <td className="py-1.5 px-3 text-right font-mono-num text-[#eceef2]">{h.goals}</td>
                  <td className="py-1.5 px-3 text-right font-mono-num text-[#9da4b0]">{h.assists}</td>
                  <td className="py-1.5 px-3 text-right font-mono-num text-[#d4a238]">
                    {h.average_rating > 0 ? h.average_rating.toFixed(2) : '—'}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </section>
      )}

      {/* Injury History (when recorded) */}
      {p.injury_history && p.injury_history.length > 0 && (
        <section className="ofm-panel overflow-hidden">
          <div className="ofm-panel-head">Medical &amp; Injury History ({p.injury_history.length})</div>
          <div className="overflow-x-auto">
            <table className="ofm-table">
              <thead>
                <tr>
                  <th scope="col" className="py-1.5 px-3 text-left">Date</th>
                  <th scope="col" className="py-1.5 px-3 text-left">Injury</th>
                  <th scope="col" className="py-1.5 px-3 text-right">Duration</th>
                </tr>
              </thead>
              <tbody>
                {[...p.injury_history].reverse().map((inj, i) => (
                  <tr key={i}>
                    <td className="py-1.5 px-3 font-mono-num text-[#9aa3b2]">{inj.date}</td>
                    <td className="py-1.5 px-3 text-[#f0b4b4]">{inj.description}</td>
                    <td className="py-1.5 px-3 text-right font-mono-num text-[#d8dce3]">{inj.days} days</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>
      )}
    </div>
  );
};
