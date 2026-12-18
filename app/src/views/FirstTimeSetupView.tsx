import React, { useState } from 'react';
import { ArrowRight, Check, Cloud, HardDrive, Shield, User } from 'lucide-react';
import type { CloudStatus, UserPrefs } from '../types';
import { GoogleDriveConnectCard } from '../components/GoogleDriveConnectCard';

interface FirstTimeSetupViewProps {
  initialPrefs: UserPrefs;
  cloudStatus: CloudStatus | null;
  onCloudStatusChange: (next: CloudStatus) => void;
  onComplete: (prefs: UserPrefs) => Promise<void>;
}

const NATIONALITIES = [
  'Valoria',
  'England',
  'Sweden',
  'Spain',
  'Germany',
  'France',
  'Italy',
  'Netherlands',
  'Portugal',
  'Norway',
  'Denmark',
  'Brazil',
  'Argentina',
  'United States',
  'Scotland',
  'Ireland',
  'Belgium',
  'Croatia',
  'Japan',
];

const FORMATIONS = ['4-3-3', '4-2-3-1', '4-4-2', '3-5-2', '4-1-4-1', '5-3-2', '3-4-3'];

export const FirstTimeSetupView: React.FC<FirstTimeSetupViewProps> = ({
  initialPrefs,
  cloudStatus,
  onCloudStatusChange,
  onComplete,
}) => {
  const [managerName, setManagerName] = useState(initialPrefs.managerName || '');
  const [nationality, setNationality] = useState(initialPrefs.managerNationality || 'Valoria');
  const [formation, setFormation] = useState(initialPrefs.preferredFormation || '4-3-3');
  const [storage, setStorage] = useState<'local' | 'gdrive'>(initialPrefs.defaultSaveStorage || 'local');
  const [error, setError] = useState('');
  const [saving, setSaving] = useState(false);

  const trimmedName = managerName.trim();

  const handleContinue = async (e: React.FormEvent) => {
    e.preventDefault();
    if (trimmedName.length < 2) {
      setError('Enter your manager name (at least 2 characters) to register your coaching licence.');
      return;
    }
    setError('');
    setSaving(true);
    try {
      await onComplete({
        setupCompleted: true,
        managerName: trimmedName,
        managerNationality: nationality,
        preferredFormation: formation,
        defaultSaveStorage: storage,
      });
    } catch (err: any) {
      setError(err?.message || 'Unable to save setup preferences.');
      setSaving(false);
    }
  };

  return (
    <div className="h-full w-full flex flex-col bg-[#0e1014] text-[#f3f5f8] overflow-y-auto">
      {/* Subtle top emerald studio accent */}
      <div className="h-1 w-full bg-gradient-to-r from-[#1f9d68] via-[#28b87a] to-[#e0b248] shrink-0" />

      <div className="flex-1 flex items-center justify-center p-6">
        <form onSubmit={handleContinue} className="w-full max-w-5xl ofm-panel overflow-hidden">
          {/* Masthead */}
          <div className="px-7 py-5 bg-gradient-to-r from-[#17231e] via-[#171b23] to-[#151820] border-b border-[#292e3a] flex flex-wrap items-center justify-between gap-4">
            <div className="flex items-center gap-4">
              <img
                src="./logo.png"
                alt="Open Football Manager"
                className="w-14 h-14 rounded-[6px] border border-[#3b4252] shadow-md shrink-0"
              />
              <div>
                <div className="text-[11px] font-bold uppercase tracking-[0.12em] text-[#5ce09e]">
                  First-Time Career Setup
                </div>
                <h1 className="font-display text-4xl font-bold uppercase tracking-[0.04em] text-white leading-none mt-0.5">
                  Open Football Manager
                </h1>
                <p className="text-xs text-[#9aa3b2] mt-1">
                  Register your manager identity and choose where your career saves are stored.
                </p>
              </div>
            </div>
            <span className="font-mono-num text-xs font-bold text-[#c5ccd8] px-2.5 py-1 bg-[#11141a] border border-[#353b4a] rounded-[3px]">
              v1.0.0 GOLD
            </span>
          </div>

          {/* Two-Column Setup Desk */}
          <div className="grid grid-cols-12 divide-y lg:divide-y-0 lg:divide-x divide-[#292e3a]">
            {/* Left: Manager Identity */}
            <section className="col-span-12 lg:col-span-6 p-6 space-y-5">
              <div className="flex items-center gap-2 text-xs font-bold uppercase tracking-[0.09em] text-[#e0b248]">
                <User className="w-4 h-4" />
                1. Manager Profile
              </div>

              {/* Live Coaching Licence Preview Card */}
              <div className="p-4 bg-[#11141b] border border-[#2d3442] border-l-3 border-l-[#24ad73] rounded-[4px] flex items-center justify-between gap-4">
                <div className="min-w-0">
                  <div className="text-[10px] font-bold uppercase tracking-[0.1em] text-[#848d9e]">
                    Registered Head Coach
                  </div>
                  <div className="font-display text-2xl font-bold uppercase text-white truncate mt-0.5">
                    {trimmedName || 'Your Manager Name'}
                  </div>
                  <div className="text-xs text-[#9aa3b2] mt-0.5">
                    {nationality} • Preferred System <span className="font-mono-num text-[#5ce09e] font-bold">{formation}</span>
                  </div>
                </div>
                <div className="w-11 h-11 rounded-[4px] bg-[#18241f] border border-[#2b6347] flex items-center justify-center shrink-0">
                  <Shield className="w-5 h-5 text-[#5ce09e]" />
                </div>
              </div>

              <div className="space-y-4">
                <div>
                  <label
                    htmlFor="setup-manager-name"
                    className="block text-[11px] font-bold uppercase tracking-[0.07em] text-[#b4bcc9] mb-1.5"
                  >
                    Manager Full Name
                  </label>
                  <input
                    id="setup-manager-name"
                    type="text"
                    autoFocus
                    maxLength={48}
                    value={managerName}
                    onChange={(e) => {
                      setManagerName(e.target.value);
                      if (error) setError('');
                    }}
                    placeholder="e.g. Alex Vance"
                    className="ofm-input w-full text-sm py-2.5"
                  />
                  <p className="text-[11px] text-[#848d9e] mt-1">
                    Displayed in press conferences, boardroom reports, season awards, and job offers.
                  </p>
                </div>

                <div className="grid grid-cols-2 gap-3">
                  <div>
                    <label
                      htmlFor="setup-nationality"
                      className="block text-[11px] font-bold uppercase tracking-[0.07em] text-[#b4bcc9] mb-1.5"
                    >
                      Nationality
                    </label>
                    <select
                      id="setup-nationality"
                      value={nationality}
                      onChange={(e) => setNationality(e.target.value)}
                      className="ofm-select w-full py-2"
                    >
                      {NATIONALITIES.map((n) => (
                        <option key={n} value={n}>
                          {n}
                        </option>
                      ))}
                    </select>
                  </div>

                  <div>
                    <label
                      htmlFor="setup-formation"
                      className="block text-[11px] font-bold uppercase tracking-[0.07em] text-[#b4bcc9] mb-1.5"
                    >
                      Preferred Formation
                    </label>
                    <select
                      id="setup-formation"
                      value={formation}
                      onChange={(e) => setFormation(e.target.value)}
                      className="ofm-select w-full py-2 font-mono-num font-bold"
                    >
                      {FORMATIONS.map((f) => (
                        <option key={f} value={f}>
                          {f}
                        </option>
                      ))}
                    </select>
                  </div>
                </div>
              </div>
            </section>

            {/* Right: Save Storage Selection */}
            <section className="col-span-12 lg:col-span-6 p-6 space-y-4">
              <div className="flex items-center justify-between gap-2">
                <div className="flex items-center gap-2 text-xs font-bold uppercase tracking-[0.09em] text-[#6baee8]">
                  <HardDrive className="w-4 h-4" />
                  2. Save Storage Preference
                </div>
                <span className="text-[11px] text-[#848d9e]">Changeable anytime</span>
              </div>

              <div className="space-y-3">
                <button
                  type="button"
                  onClick={() => setStorage('local')}
                  className={`w-full p-4 rounded-[5px] border text-left transition-colors cursor-pointer ${
                    storage === 'local'
                      ? 'bg-[#17261f] border-[#24ad73] text-white'
                      : 'bg-[#12151c] border-[#292e3a] text-[#b4bcc9] hover:border-[#4b5568]'
                  }`}
                >
                  <div className="flex items-center justify-between">
                    <div className="flex items-center gap-2.5">
                      <HardDrive className="w-4 h-4 text-[#5ce09e]" />
                      <span className="font-bold text-sm">Local Storage</span>
                      <span className="text-[10px] font-bold uppercase tracking-wider px-1.5 py-0.5 bg-[#11141a] border border-[#2b6347] text-[#5ce09e] rounded-[2px]">
                        Offline
                      </span>
                    </div>
                    {storage === 'local' && <Check className="w-4 h-4 text-[#5ce09e]" />}
                  </div>
                  <p className="text-xs text-[#9aa3b2] mt-1.5 leading-relaxed">
                    Save careers directly on this computer in <span className="font-mono-num text-[#c5ccd8]">saves/</span>{' '}
                    with instant SQLite loading and 3 automatic rolling backups.
                  </p>
                </button>

                <button
                  type="button"
                  onClick={() => setStorage('gdrive')}
                  className={`w-full p-4 rounded-[5px] border text-left transition-colors cursor-pointer ${
                    storage === 'gdrive'
                      ? 'bg-[#15202e] border-[#5ba0de] text-white'
                      : 'bg-[#12151c] border-[#292e3a] text-[#b4bcc9] hover:border-[#4b5568]'
                  }`}
                >
                  <div className="flex items-center justify-between">
                    <div className="flex items-center gap-2.5">
                      <Cloud className="w-4 h-4 text-[#6baee8]" />
                      <span className="font-bold text-sm">Google Drive Cloud Sync</span>
                      <span className="text-[10px] font-bold uppercase tracking-wider px-1.5 py-0.5 bg-[#11141a] border border-[#3a5575] text-[#6baee8] rounded-[2px]">
                        Cloud
                      </span>
                    </div>
                    {storage === 'gdrive' && <Check className="w-4 h-4 text-[#6baee8]" />}
                  </div>
                  <p className="text-xs text-[#9aa3b2] mt-1.5 leading-relaxed">
                    Automatically back up your career saves to Google Drive (
                    <span className="font-mono-num text-[#c5ccd8]">OpenFootballManager/</span>) while keeping a fast
                    local copy on disk.
                  </p>
                </button>
              </div>

              {storage === 'gdrive' && (
                <GoogleDriveConnectCard status={cloudStatus} onStatusChange={onCloudStatusChange} />
              )}
            </section>
          </div>

          {error && (
            <div className="px-7 py-2.5 bg-[#2e1719] border-t border-[#7a2e32] text-[#f6b8ba] text-xs">{error}</div>
          )}

          {/* Footer Action Bar */}
          <div className="px-7 py-4 bg-[#12151c] border-t border-[#292e3a] flex flex-wrap items-center justify-between gap-4">
            <span className="text-xs text-[#848d9e]">
              You can update your manager profile or switch between Local and Google Drive anytime in Settings.
            </span>
            <button type="submit" disabled={saving} className="ofm-btn-primary py-2.5 px-6 text-sm">
              {saving ? 'Saving Profile...' : 'Continue to Club Selection'}
              <ArrowRight className="w-4 h-4" />
            </button>
          </div>
        </form>
      </div>
    </div>
  );
};
