import React, { useEffect, useState } from 'react';
import { ArrowLeft } from 'lucide-react';
import { attrColorClass, formatMoney, posBadgeClass, rpc } from '../api';
import type { PlayerProfileData } from '../types';
import { AttributeRadar } from '../components/AttributeRadar';

interface PlayerProfileViewProps {
  profile: PlayerProfileData;
  currentSeason?: number;
  onBack: () => void;
  onRefreshProfile: (pid: string) => void;
  onPlayerReleased?: (message: string) => void;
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
  currentSeason = 2026,
  onBack,
  onRefreshProfile,
  onPlayerReleased,
}) => {
  const { player: p, scout_estimate: est } = profile;
  const isFullyScouted = profile.is_fully_scouted ?? profile.is_user_player;
  const knowledgePct = profile.knowledge_pct ?? (isFullyScouted ? 100 : Math.round(est.confidence * 100));
  const computeDefaultYears = (expiryYear: number) =>
    Math.max(1, Math.min(5, Math.max(3, expiryYear - currentSeason + 1)));

  const [wageOffer, setWageOffer] = useState<string>(String(p.contract.weekly_wage + 2500));
  const [yearsOffer, setYearsOffer] = useState<number>(() => computeDefaultYears(p.contract.expiry_year));
  const [confirmShorten, setConfirmShorten] = useState<boolean>(false);
  const [renewalMsg, setRenewalMsg] = useState<{ ok: boolean; text: string } | null>(null);

  const [actionMsg, setActionMsg] = useState<{ ok: boolean; text: string } | null>(null);
  const [confirmRelease, setConfirmRelease] = useState<boolean>(false);
  const [scoutMsg, setScoutMsg] = useState<string>('');

  useEffect(() => {
    setWageOffer(String(p.contract.weekly_wage + 2500));
    setYearsOffer(computeDefaultYears(p.contract.expiry_year));
    setConfirmShorten(false);
    setRenewalMsg(null);
    setActionMsg(null);
    setConfirmRelease(false);
    setScoutMsg('');
  }, [p.id, p.contract.weekly_wage, p.contract.expiry_year, currentSeason]);

  const projectedExpiry = currentSeason + yearsOffer;
  const shortensDeal = projectedExpiry < p.contract.expiry_year;

  const handleRenew = async () => {
    const parsedWage = Number.parseInt(wageOffer, 10);
    if (!Number.isFinite(parsedWage) || parsedWage <= 0) {
      setRenewalMsg({ ok: false, text: 'Enter a valid positive weekly wage.' });
      return;
    }
    if (shortensDeal && !confirmShorten) {
      setConfirmShorten(true);
      setRenewalMsg({
        ok: false,
        text: `This offer ends in ${projectedExpiry} (earlier than ${p.contract.expiry_year}). Click Offer Contract again to confirm shortening.`,
      });
      return;
    }
    try {
      const res = await rpc<{ accepted: boolean; message: string }>('renew_contract', {
        player_id: p.id,
        weekly_wage: parsedWage,
        contract_years: yearsOffer,
      });
      setConfirmShorten(false);
      setRenewalMsg({ ok: res.accepted, text: res.message });
      if (res.accepted) onRefreshProfile(p.id);
    } catch (e: any) {
      setRenewalMsg({ ok: false, text: e?.message || 'Renewal failed' });
    }
  };

  const handleToggleTransferStatus = async (nextTransfer?: boolean, nextLoan?: boolean) => {
    try {
      const res = await rpc<{ message: string }>('set_player_transfer_status', {
        player_id: p.id,
        transfer_listed: nextTransfer,
        loan_listed: nextLoan,
      });
      setActionMsg({ ok: true, text: res.message });
      onRefreshProfile(p.id);
    } catch (e: any) {
      setActionMsg({ ok: false, text: e?.message || 'Unable to update transfer status' });
    }
  };

  const handleOfferToClubs = async (forLoan: boolean) => {
    try {
      const res = await rpc<{ message: string }>('offer_player_to_clubs', {
        player_id: p.id,
        for_loan: forLoan,
      });
      setActionMsg({ ok: true, text: res.message });
      onRefreshProfile(p.id);
    } catch (e: any) {
      setActionMsg({ ok: false, text: e?.message || 'Unable to offer player' });
    }
  };

  const handleReleasePlayer = async () => {
    try {
      const res = await rpc<{ released: boolean; message: string }>('release_player', {
        player_id: p.id,
      });
      if (onPlayerReleased) {
        onPlayerReleased(res.message);
      } else {
        onBack();
      }
    } catch (e: any) {
      setConfirmRelease(false);
      setActionMsg({ ok: false, text: e?.message || 'Unable to release player' });
    }
  };

  const handleAssignScout = async () => {
    try {
      await rpc('assign_scout', { player_id: p.id });
      setScoutMsg('Scout assigned — knowledge will narrow over upcoming matchdays.');
    } catch (e: any) {
      setScoutMsg(e?.message || 'Scout already assigned');
    }
  };

  const renderAttrGroup = (title: string, attrs: [string, string][], source: Record<string, number>) => (
    <div className="ofm-panel overflow-hidden">
      <div className="ofm-panel-head">
        <span>{title}</span>
        {!isFullyScouted && (
          <span className="text-[10px] font-mono-num text-[#8e97a8]">{knowledgePct}% KNOW</span>
        )}
      </div>
      <div className="divide-y divide-[#1c1f27]">
        {attrs.map(([label, key]) => {
          const v = source[key] ?? 10;
          const rangeLabel = !isFullyScouted ? profile.attribute_ranges?.[key] : undefined;
          const isHidden = rangeLabel === '?';
          return (
            <div key={key} className="px-3.5 py-2 flex items-center justify-between text-[13px] hover:bg-[#1e232d]">
              <span className="text-[#d5dce6]">{label}</span>
              <span
                className={`min-w-8 h-6 px-1.5 inline-flex items-center justify-center border rounded-[3px] font-mono-num font-bold text-xs ${
                  isHidden
                    ? 'bg-[#171b22] border-[#303644] text-[#7c8494]'
                    : attrColorClass(v)
                }`}
              >
                {rangeLabel ?? v}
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
              {(p.suspended_matches ?? 0) > 0 && (
                <span className="px-2 py-0.5 bg-[#2c2414] border border-[#7a6028] text-[#f0c766] text-xs font-mono-num font-bold rounded-[2px]">
                  SUSPENDED ({p.suspended_matches}m)
                </span>
              )}
              {p.contract.is_loan && (
                <span className="px-2 py-0.5 bg-[#2c2414] border border-[#7a6028] text-[#f0c766] text-xs font-bold uppercase rounded-[2px]">
                  On Loan
                </span>
              )}
              {p.transfer_listed && (
                <span className="px-2 py-0.5 bg-[#2b2029] border border-[#6e3b5c] text-[#f0a5d8] text-xs font-bold uppercase rounded-[2px]">
                  Transfer Listed
                </span>
              )}
              {p.loan_listed && (
                <span className="px-2 py-0.5 bg-[#1c2633] border border-[#3b5a7a] text-[#9ec7f0] text-xs font-bold uppercase rounded-[2px]">
                  Loan Listed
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

        <div className="flex items-center gap-5 font-mono-num flex-wrap">
          {!isFullyScouted && (
            <div className="flex flex-col items-end gap-1">
              <button
                type="button"
                onClick={handleAssignScout}
                className="ofm-btn py-1.5 px-2.5 text-xs text-[#e0b248]"
              >
                Assign Scout ({knowledgePct}% Knowledge)
              </button>
              {scoutMsg && <span className="text-[11px] font-sans text-[#8be3b5]">{scoutMsg}</span>}
            </div>
          )}
          <div className="text-right">
            <div className="text-[11px] font-sans font-bold uppercase tracking-[0.07em] text-[#848d9e]">
              {profile.current_ability !== null ? 'Current Ability' : 'Scouted CA Est.'}
            </div>
            <div className="text-2xl font-bold text-white">
              {profile.current_ability !== null
                ? profile.current_ability
                : `${est.ability_low}–${est.ability_high}`}
            </div>
            <div
              className="text-xs text-[#b4bcc9]"
              title={`Scouting report confidence: ${Math.round(est.confidence * 100)}% (${knowledgePct}% knowledge)`}
            >
              POT {est.potential_low}–{est.potential_high} • {Math.round(est.confidence * 100)}% CONF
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
            <div className="ofm-panel-head">
              <span>Attribute Profile</span>
              {!isFullyScouted && <span className="text-[10px] text-[#e0b248]">ESTIMATED</span>}
            </div>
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
            <>
              <div className="ofm-panel overflow-hidden">
                <div className="ofm-panel-head">Contract Renewal</div>
                {p.contract.is_loan ? (
                  <div className="p-3 text-xs text-[#9aa3b2]">
                    Currently on loan — returns to parent club at the end of the season.
                  </div>
                ) : (
                  <div className="p-3 space-y-2 text-xs">
                    <div className="flex items-center justify-between text-[11px] text-[#9aa3b2] font-mono-num">
                      <span>Current: {formatMoney(p.contract.weekly_wage)}/wk</span>
                      <span>Exp: {p.contract.expiry_year} → {projectedExpiry}</span>
                    </div>
                    <div className="flex items-center gap-1.5">
                      <div className="relative flex-1 min-w-0">
                        <input
                          type="number"
                          min={1000}
                          step={500}
                          aria-label="Weekly wage offer in dollars per week"
                          value={wageOffer}
                          onChange={(e) => {
                            setWageOffer(e.target.value);
                            setConfirmShorten(false);
                          }}
                          className="ofm-input w-full pr-11 font-mono-num"
                        />
                        <span className="pointer-events-none absolute right-2.5 top-1/2 -translate-y-1/2 text-[11px] font-mono-num text-[#7c8494]">
                          $/wk
                        </span>
                      </div>
                      <select
                        aria-label="Contract length in years"
                        value={yearsOffer}
                        onChange={(e) => {
                          setYearsOffer(Number(e.target.value));
                          setConfirmShorten(false);
                        }}
                        className="ofm-select shrink-0"
                      >
                        {[1, 2, 3, 4, 5].map((y) => (
                          <option key={y} value={y}>
                            {y} {y === 1 ? 'yr' : 'yrs'} ({currentSeason + y})
                          </option>
                        ))}
                      </select>
                    </div>
                    <button type="button" onClick={handleRenew} className="ofm-btn-primary w-full">
                      {shortensDeal && confirmShorten ? 'Confirm Shorter Contract' : 'Offer Contract'}
                    </button>
                    {renewalMsg && (
                      <p className={`text-[11px] ${renewalMsg.ok ? 'text-[#5ce09e]' : 'text-[#e38688]'}`}>
                        {renewalMsg.text}
                      </p>
                    )}
                  </div>
                )}
              </div>

              {!p.contract.is_loan && (
                <div className="ofm-panel overflow-hidden">
                  <div className="ofm-panel-head">Squad Status &amp; Transfer Actions</div>
                  <div className="p-3 space-y-2 text-xs">
                    <div className="grid grid-cols-2 gap-1.5">
                      <button
                        type="button"
                        onClick={() => handleToggleTransferStatus(!p.transfer_listed, undefined)}
                        className={`ofm-btn py-1.5 px-2 text-[11px] ${
                          p.transfer_listed ? 'border-[#6e3b5c] bg-[#2b2029] text-[#f0a5d8]' : ''
                        }`}
                      >
                        {p.transfer_listed ? 'Unlist Transfer' : 'Transfer List'}
                      </button>
                      <button
                        type="button"
                        onClick={() => handleToggleTransferStatus(undefined, !p.loan_listed)}
                        className={`ofm-btn py-1.5 px-2 text-[11px] ${
                          p.loan_listed ? 'border-[#3b5a7a] bg-[#1c2633] text-[#9ec7f0]' : ''
                        }`}
                      >
                        {p.loan_listed ? 'Unlist Loan' : 'Loan List'}
                      </button>
                      <button
                        type="button"
                        onClick={() => handleOfferToClubs(false)}
                        className="ofm-btn py-1.5 px-2 text-[11px] text-[#5ce09e]"
                      >
                        Offer to Clubs
                      </button>
                      <button
                        type="button"
                        onClick={() => handleOfferToClubs(true)}
                        className="ofm-btn py-1.5 px-2 text-[11px] text-[#8bc2fa]"
                      >
                        Offer for Loan
                      </button>
                    </div>

                    {!confirmRelease ? (
                      <button
                        type="button"
                        onClick={() => setConfirmRelease(true)}
                        className="ofm-btn w-full py-1.5 text-[11px] text-[#e38688]"
                      >
                        Release on Free ({formatMoney(profile.severance_estimate ?? 50000)} buyout)
                      </button>
                    ) : (
                      <div className="p-2 bg-[#231416] border border-[#61272b] rounded-[3px] space-y-2">
                        <p className="text-[11px] text-[#f0b4b4]">
                          Terminate {p.name}&apos;s contract for {formatMoney(profile.severance_estimate ?? 50000)} severance?
                        </p>
                        <div className="flex items-center gap-1.5">
                          <button
                            type="button"
                            onClick={() => setConfirmRelease(false)}
                            className="ofm-btn flex-1 py-1 text-[11px]"
                          >
                            Cancel
                          </button>
                          <button
                            type="button"
                            onClick={handleReleasePlayer}
                            className="ofm-btn flex-1 py-1 text-[11px] bg-[#521e22] border-[#8c353b] text-white"
                          >
                            Confirm Release
                          </button>
                        </div>
                      </div>
                    )}

                    {actionMsg && (
                      <p className={`text-[11px] ${actionMsg.ok ? 'text-[#5ce09e]' : 'text-[#e38688]'}`}>
                        {actionMsg.text}
                      </p>
                    )}
                  </div>
                </div>
              )}
            </>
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
