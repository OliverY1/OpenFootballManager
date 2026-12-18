import React, { useEffect, useRef, useState } from 'react';
import { Cloud, HardDrive } from 'lucide-react';
import type { CloudStatus, UserPrefs } from '../types';
import { GoogleDriveConnectCard } from './GoogleDriveConnectCard';

interface PreferencesDialogProps {
  open: boolean;
  prefs: UserPrefs;
  cloudStatus: CloudStatus | null;
  inCareer?: boolean;
  onCloudStatusChange: (next: CloudStatus) => void;
  onSavePrefs: (next: UserPrefs) => Promise<void>;
  onClose: () => void;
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

export const PreferencesDialog: React.FC<PreferencesDialogProps> = ({
  open,
  prefs,
  cloudStatus,
  inCareer = false,
  onCloudStatusChange,
  onSavePrefs,
  onClose,
}) => {
  const dlgRef = useRef<HTMLDialogElement | null>(null);
  const [name, setName] = useState(prefs.managerName);
  const [nationality, setNationality] = useState(prefs.managerNationality);
  const [formation, setFormation] = useState(prefs.preferredFormation);
  const [storage, setStorage] = useState<'local' | 'gdrive'>(prefs.defaultSaveStorage);
  const [saving, setSaving] = useState(false);
  const [err, setErr] = useState('');

  useEffect(() => {
    setName(prefs.managerName);
    setNationality(prefs.managerNationality);
    setFormation(prefs.preferredFormation);
    setStorage(prefs.defaultSaveStorage);
    setErr('');
  }, [prefs, open]);

  useEffect(() => {
    const dlg = dlgRef.current;
    if (!dlg) return;
    if (open && !dlg.open) dlg.showModal();
    else if (!open && dlg.open) dlg.close();
  }, [open]);

  // Explicit Escape handling: the native dialog cancel path is not reliable here (Escape was ignored in playtests)
  useEffect(() => {
    if (!open) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.preventDefault();
        onClose();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [open, onClose]);

  const handleSave = async () => {
    const clean = name.trim();
    if (clean.length < 2) {
      setErr('Manager name must be at least 2 characters.');
      return;
    }
    setSaving(true);
    setErr('');
    try {
      await onSavePrefs({
        setupCompleted: true,
        managerName: clean,
        managerNationality: nationality,
        preferredFormation: formation,
        defaultSaveStorage: storage,
      });
      onClose();
    } catch (e: any) {
      setErr(e?.message || 'Unable to save preferences');
    } finally {
      setSaving(false);
    }
  };

  return (
    <dialog
      ref={dlgRef}
      aria-labelledby="prefs-dialog-title"
      {...({ closedby: 'any' } as Record<string, string>)}
      onClose={onClose}
      className="ofm-dialog"
      style={{ maxWidth: 'min(94vw, 34rem)' }}
    >
      <div className="ofm-panel p-5 bg-[#13161b] border border-[#323946] space-y-4">
        <div className="flex items-center justify-between pb-2.5 border-b border-[#232830]">
          <h1 id="prefs-dialog-title" className="text-base font-bold text-white">
            Manager Profile &amp; Save Storage
          </h1>
          <button type="button" onClick={onClose} className="ofm-btn py-1 px-2 text-xs">
            Close
          </button>
        </div>

        {/* Manager Profile Section */}
        <div className="space-y-2.5">
          <div className="text-xs font-semibold text-[#adb5c2]">Manager Identity</div>
          <div className="grid grid-cols-12 gap-2.5">
            <div className="col-span-6">
              <label className="block text-[10px] uppercase tracking-[0.07em] text-[#848d9e] mb-1">
                Manager Name
              </label>
              <input
                type="text"
                maxLength={48}
                value={name}
                onChange={(e) => setName(e.target.value)}
                className="ofm-input w-full"
              />
            </div>
            <div className="col-span-3">
              <label className="block text-[10px] uppercase tracking-[0.07em] text-[#848d9e] mb-1">
                Nationality
              </label>
              <select value={nationality} onChange={(e) => setNationality(e.target.value)} className="ofm-select w-full">
                {NATIONALITIES.map((n) => (
                  <option key={n} value={n}>
                    {n}
                  </option>
                ))}
              </select>
            </div>
            <div className="col-span-3">
              <label className="block text-[10px] uppercase tracking-[0.07em] text-[#848d9e] mb-1">
                Formation
              </label>
              <select
                value={formation}
                onChange={(e) => setFormation(e.target.value)}
                className="ofm-select w-full font-mono-num font-bold"
              >
                {FORMATIONS.map((f) => (
                  <option key={f} value={f}>
                    {f}
                  </option>
                ))}
              </select>
            </div>
          </div>
          {inCareer && (
            <p className="text-[11px] text-[#848d9e]">
              Updating your name here also updates your active career dossier immediately.
            </p>
          )}
        </div>

        {/* Default Save Storage Section */}
        <div className="space-y-2.5 pt-3 border-t border-[#232830]">
          <div className="text-xs font-semibold text-[#adb5c2]">Default Save Storage</div>
          <div className="grid grid-cols-2 gap-2.5">
            <button
              type="button"
              onClick={() => setStorage('local')}
              className={`p-3 rounded-[3px] border text-left cursor-pointer transition-colors ${
                storage === 'local'
                  ? 'bg-[#17221c] border-[#269162] text-white'
                  : 'bg-[#0f1216] border-[#232830] text-[#adb5c2] hover:border-[#3c4454]'
              }`}
            >
              <div className="flex items-center gap-2 text-xs font-bold">
                <HardDrive className="w-4 h-4 text-[#5ce09e]" />
                Local Disk
              </div>
              <p className="text-[11px] text-[#7c8594] mt-1">Offline SQLite with 3 rolling backups.</p>
            </button>
            <button
              type="button"
              onClick={() => setStorage('gdrive')}
              className={`p-3 rounded-[3px] border text-left cursor-pointer transition-colors ${
                storage === 'gdrive'
                  ? 'bg-[#141e29] border-[#4b89c4] text-white'
                  : 'bg-[#0f1216] border-[#232830] text-[#adb5c2] hover:border-[#3c4454]'
              }`}
            >
              <div className="flex items-center gap-2 text-xs font-bold">
                <Cloud className="w-4 h-4 text-[#6baee8]" />
                Google Drive
              </div>
              <p className="text-[11px] text-[#7c8594] mt-1">Local copy + automatic Drive cloud sync.</p>
            </button>
          </div>

          <GoogleDriveConnectCard status={cloudStatus} onStatusChange={onCloudStatusChange} compact />
        </div>

        {err && <div className="p-2 bg-[#291517] border border-[#61272b] rounded-[3px] text-[#f0a5a8] text-xs">{err}</div>}

        <div className="flex items-center justify-end gap-2 pt-1">
          <button type="button" onClick={onClose} className="ofm-btn py-1.5 px-3 text-xs">
            Cancel
          </button>
          <button type="button" autoFocus disabled={saving} onClick={handleSave} className="ofm-btn-primary py-1.5 px-4 text-xs">
            {saving ? 'Saving...' : 'Save Preferences'}
          </button>
        </div>
      </div>
    </dialog>
  );
};
