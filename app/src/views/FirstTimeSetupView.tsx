import React, { useState } from 'react';
import { ArrowRight, Check, Cloud, HardDrive } from 'lucide-react';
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
      setError('Enter your manager name (at least 2 characters) to continue.');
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
    <div className="h-full w-full flex flex-col bg-[#0c0e11] text-[#eef1f5] overflow-y-auto">
      <div className="flex-1 flex items-center justify-center p-6">
        <form onSubmit={handleContinue} className="w-full max-w-4xl ofm-panel overflow-hidden">
          {/* Calm, authoritative masthead */}
          <div className="px-7 py-5 bg-[#171b22] border-b border-[#232830] flex items-center justify-between gap-4">
            <div className="flex items-center gap-4">
              <img
                src="./logo.png"
                alt="Open Football Manager"
                className="w-12 h-12 rounded-[3px] border border-[#323946] shrink-0"
              />
              <div>
                <h1 className="font-display text-3xl font-bold uppercase tracking-[0.03em] text-white leading-none">
                  Open Football Manager
                </h1>
                <p className="text-xs text-[#8d96a6] mt-1">
                  Set up your manager profile and default save location.
                </p>
              </div>
            </div>
            <span className="font-mono-num text-xs text-[#7c8594]">v1.0.0</span>
          </div>

          {/* Two-Column Setup Form */}
          <div className="grid grid-cols-12 divide-y lg:divide-y-0 lg:divide-x divide-[#232830]">
            {/* Left: Manager Identity */}
            <section className="col-span-12 lg:col-span-6 p-6 space-y-5">
              <div>
                <h2 className="text-sm font-bold text-white">Manager Profile</h2>
                <p className="text-xs text-[#7c8594] mt-0.5">
                  Used in press conferences, boardroom reports, season awards, and job offers.
                </p>
              </div>

              <div className="space-y-4">
                <div>
                  <label
                    htmlFor="setup-manager-name"
                    className="block text-xs font-semibold text-[#adb5c2] mb-1.5"
                  >
                    Full Name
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
                    placeholder="Alex Vance"
                    className="ofm-input w-full text-sm py-2.5"
                  />
                </div>

                <div className="grid grid-cols-2 gap-3">
                  <div>
                    <label
                      htmlFor="setup-nationality"
                      className="block text-xs font-semibold text-[#adb5c2] mb-1.5"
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
                      className="block text-xs font-semibold text-[#adb5c2] mb-1.5"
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

              {/* Clean quiet summary line */}
              <div className="pt-3 border-t border-[#1e222b] flex items-center justify-between text-xs">
                <span className="text-[#7c8594]">Appointment Preview</span>
                <span className="text-[#eef1f5] font-semibold">
                  {trimmedName || '—'} <span className="text-[#7c8594] font-normal">• {nationality} • {formation}</span>
                </span>
              </div>
            </section>

            {/* Right: Save Storage Selection */}
            <section className="col-span-12 lg:col-span-6 p-6 space-y-4">
              <div className="flex items-baseline justify-between gap-2">
                <div>
                  <h2 className="text-sm font-bold text-white">Default Save Storage</h2>
                  <p className="text-xs text-[#7c8594] mt-0.5">You can switch anytime in Settings or when saving.</p>
                </div>
              </div>

              <div className="space-y-2.5">
                <button
                  type="button"
                  onClick={() => setStorage('local')}
                  className={`w-full p-3.5 rounded-[3px] border text-left transition-colors cursor-pointer ${
                    storage === 'local'
                      ? 'bg-[#17221c] border-[#269162] text-white'
                      : 'bg-[#0f1216] border-[#232830] text-[#adb5c2] hover:border-[#3c4454]'
                  }`}
                >
                  <div className="flex items-center justify-between">
                    <div className="flex items-center gap-2">
                      <HardDrive className="w-4 h-4 text-[#5ce09e]" />
                      <span className="font-semibold text-sm">Local Storage</span>
                    </div>
                    {storage === 'local' && <Check className="w-4 h-4 text-[#5ce09e]" />}
                  </div>
                  <p className="text-xs text-[#8d96a6] mt-1 leading-relaxed">
                    Store SQLite careers on this machine in <span className="font-mono-num text-[#c5ccd8]">saves/</span>{' '}
                    with 3 automatic rolling backups.
                  </p>
                </button>

                <button
                  type="button"
                  onClick={() => setStorage('gdrive')}
                  className={`w-full p-3.5 rounded-[3px] border text-left transition-colors cursor-pointer ${
                    storage === 'gdrive'
                      ? 'bg-[#141e29] border-[#4b89c4] text-white'
                      : 'bg-[#0f1216] border-[#232830] text-[#adb5c2] hover:border-[#3c4454]'
                  }`}
                >
                  <div className="flex items-center justify-between">
                    <div className="flex items-center gap-2">
                      <Cloud className="w-4 h-4 text-[#6baee8]" />
                      <span className="font-semibold text-sm">Google Drive</span>
                    </div>
                    {storage === 'gdrive' && <Check className="w-4 h-4 text-[#6baee8]" />}
                  </div>
                  <p className="text-xs text-[#8d96a6] mt-1 leading-relaxed">
                    Back up saves to <span className="font-mono-num text-[#c5ccd8]">OpenFootballManager/</span> in
                    Google Drive alongside a local copy.
                  </p>
                </button>
              </div>

              {storage === 'gdrive' && (
                <>
                  <GoogleDriveConnectCard status={cloudStatus} onStatusChange={onCloudStatusChange} />
                  {!cloudStatus?.connected && (
                    <p className="text-[11px] text-[#7c8594] leading-relaxed">
                      You can also connect later in Settings. Until you do, careers are saved on this computer only.
                    </p>
                  )}
                </>
              )}
            </section>
          </div>

          {error && (
            <div className="px-7 py-2.5 bg-[#291517] border-t border-[#61272b] text-[#f0a5a8] text-xs">{error}</div>
          )}

          {/* Footer Action Bar */}
          <div className="px-7 py-4 bg-[#101318] border-t border-[#232830] flex items-center justify-end gap-3">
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
