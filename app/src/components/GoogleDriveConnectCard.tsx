import React, { useState } from 'react';
import { AlertTriangle, CheckCircle2, ExternalLink, FolderOpen, Loader2, LogOut, X } from 'lucide-react';
import type { CloudStatus } from '../types';
import { cloudErrorMessage, isSignedOutError, needsClientSetup } from '../cloudErrors';

interface GoogleDriveConnectCardProps {
  status: CloudStatus | null;
  onStatusChange: (next: CloudStatus) => void;
  compact?: boolean;
}

const GoogleMark: React.FC<{ className?: string }> = ({ className = 'w-4 h-4' }) => (
  <svg viewBox="0 0 24 24" className={className} aria-hidden="true">
    <path
      fill="#4285F4"
      d="M23.49 12.27c0-.79-.07-1.54-.19-2.27H12v4.51h6.47c-.29 1.48-1.14 2.73-2.4 3.58v3h3.86c2.26-2.09 3.56-5.17 3.56-8.82z"
    />
    <path
      fill="#34A853"
      d="M12 24c3.24 0 5.95-1.08 7.93-2.91l-3.86-3c-1.08.72-2.45 1.16-4.07 1.16-3.13 0-5.78-2.11-6.73-4.96H1.29v3.09C3.26 21.3 7.31 24 12 24z"
    />
    <path
      fill="#FBBC05"
      d="M5.27 14.29A7.12 7.12 0 0 1 4.9 12c0-.79.14-1.56.37-2.29V6.62H1.29A11.99 11.99 0 0 0 0 12c0 1.94.46 3.77 1.29 5.38l3.98-3.09z"
    />
    <path
      fill="#EA4335"
      d="M12 4.75c1.77 0 3.35.61 4.6 1.8l3.42-3.42C17.95 1.19 15.24 0 12 0 7.31 0 3.26 2.7 1.29 6.62l3.98 3.09c.95-2.85 3.6-4.96 6.73-4.96z"
    />
  </svg>
);

type ConsolePage = 'credentials' | 'drive-api' | 'audience';

const ConsoleLink: React.FC<{ page: ConsolePage; children: React.ReactNode }> = ({ page, children }) => (
  <button
    type="button"
    onClick={() => window.ofmCloud?.openCloudConsole(page)}
    className="text-[#6baee8] hover:underline inline-flex items-center gap-1 cursor-pointer"
  >
    {children}
    <ExternalLink className="w-3 h-3" />
  </button>
);

export const GoogleDriveConnectCard: React.FC<GoogleDriveConnectCardProps> = ({
  status,
  onStatusChange,
  compact = false,
}) => {
  const [signingIn, setSigningIn] = useState(false);
  const [busy, setBusy] = useState(false);
  const [showOAuthSetup, setShowOAuthSetup] = useState(false);
  const [clientId, setClientId] = useState('');
  const [clientSecret, setClientSecret] = useState('');
  const [err, setErr] = useState('');

  if (!window.ofmCloud) {
    return (
      <div className="p-3 bg-[#101319] border border-[#262b36] rounded-[4px] text-xs text-[#e0b248]">
        Launch the desktop app (<span className="font-mono-num">./scripts/run_game.sh</span>) to sign in with Google
        Drive.
      </div>
    );
  }
  const cloud = window.ofmCloud;
  const usesOwnKey = status?.clientSource === 'custom' || status?.clientSource === 'env';

  const refreshStatus = async () => {
    try {
      onStatusChange(await cloud.getStatus());
    } catch {
      // keep the current status
    }
  };

  const handleError = async (e: unknown, fallback: string) => {
    if (needsClientSetup(e)) setShowOAuthSetup(true);
    if (isSignedOutError(e)) await refreshStatus();
    setErr(cloudErrorMessage(e, fallback));
  };

  const runSignIn = async () => {
    setSigningIn(true);
    try {
      onStatusChange(await cloud.connect());
      setShowOAuthSetup(false);
      setErr('');
    } catch (e) {
      // Cancelling is not an error worth showing.
      if (!cloudErrorMessage(e).includes('sign-in cancelled.')) {
        await handleError(e, 'Google sign-in failed.');
      }
    } finally {
      setSigningIn(false);
    }
  };

  const handleBrowserSignIn = async () => {
    setErr('');
    if (!status?.configured) {
      setShowOAuthSetup(true);
      return;
    }
    await runSignIn();
  };

  const handleSaveAndSignIn = async () => {
    setErr('');
    setBusy(true);
    try {
      onStatusChange(await cloud.saveConfig({ clientId, clientSecret }));
    } catch (e) {
      await handleError(e, 'Could not save your Google key.');
      setBusy(false);
      return;
    }
    setBusy(false);
    setClientSecret('');
    await runSignIn();
  };

  const handleClearKey = async () => {
    setErr('');
    setBusy(true);
    try {
      onStatusChange(await cloud.clearConfig());
      setClientId('');
      setClientSecret('');
      setShowOAuthSetup(false);
    } catch (e) {
      await handleError(e, 'Could not remove your Google key.');
    } finally {
      setBusy(false);
    }
  };

  const handleCancelSignIn = async () => {
    await cloud.cancelConnect();
    setSigningIn(false);
  };

  const handlePickFolder = async () => {
    setErr('');
    setBusy(true);
    try {
      const res = await cloud.chooseFolder();
      if (!res.cancelled) onStatusChange(res.status);
    } catch (e) {
      await handleError(e, 'Could not select folder.');
    } finally {
      setBusy(false);
    }
  };

  const handleUseDetected = async () => {
    if (!status?.detectedFolder) return;
    setErr('');
    setBusy(true);
    try {
      onStatusChange(await cloud.useDetectedFolder(status.detectedFolder));
    } catch (e) {
      await handleError(e, 'Could not use the detected Google Drive folder.');
    } finally {
      setBusy(false);
    }
  };

  const handleDisconnect = async () => {
    setErr('');
    setBusy(true);
    try {
      onStatusChange(await cloud.disconnect());
    } catch (e) {
      await handleError(e, 'Could not disconnect Google Drive.');
    } finally {
      setBusy(false);
    }
  };

  if (status?.connected) {
    return (
      <div className="p-3 bg-[#111e19] border border-[#285e46] rounded-[4px] flex items-center justify-between gap-3 text-xs">
        <div className="flex items-center gap-2.5 min-w-0">
          <CheckCircle2 className="w-4 h-4 text-[#5ce09e] shrink-0" />
          <div className="min-w-0">
            <div className="font-bold text-white">
              {status.mode === 'oauth' ? 'Signed in to Google Drive' : 'Google Drive Folder Linked'}
            </div>
            <div className="text-[11px] text-[#9ec7b3] truncate font-mono-num" title={status.folderPath || undefined}>
              {status.mode === 'oauth' ? status.email || 'Google Account Active' : status.folderPath}
            </div>
          </div>
        </div>
        <button
          type="button"
          disabled={busy}
          onClick={handleDisconnect}
          className="ofm-btn py-1 px-2.5 text-[11px] shrink-0"
        >
          <LogOut className="w-3 h-3" />
          Disconnect
        </button>
      </div>
    );
  }

  return (
    <div className={`bg-[#101319] border border-[#262b36] rounded-[4px] space-y-2.5 text-xs ${compact ? 'p-3' : 'p-3.5'}`}>
      {status?.folderUnavailable && (
        <div className="p-2 bg-[#221d12] border border-[#5c4a1f] rounded-[3px] text-[11px] text-[#e7c879] flex gap-2">
          <AlertTriangle className="w-3.5 h-3.5 shrink-0 mt-px" />
          <span>
            Your linked Google Drive folder isn't available right now (
            <span className="font-mono-num break-all">{status.folderUnavailable}</span>). Start Google Drive for
            desktop, or choose a different folder below.
          </span>
        </div>
      )}

      {/* Primary Action: Sign in with Google in Browser */}
      {signingIn ? (
        <div className="p-2.5 bg-[#161c26] border border-[#3a4b63] rounded-[4px] space-y-2">
          <div className="flex items-center justify-between gap-3">
            <div className="flex items-center gap-2.5 text-[#c5d6ec]">
              <Loader2 className="w-4 h-4 animate-spin text-[#6baee8] shrink-0" />
              <span>Finish signing in to Google in your browser...</span>
            </div>
            <button type="button" onClick={handleCancelSignIn} className="ofm-btn py-1 px-2.5 text-[11px] shrink-0">
              <X className="w-3 h-3" />
              Cancel
            </button>
          </div>
          {usesOwnKey && (
            <p className="text-[11px] text-[#8d96a6] leading-relaxed">
              If Google shows <strong>"Access blocked"</strong>, add your Google account as a test user in{' '}
              <ConsoleLink page="audience">Google Auth Platform → Audience</ConsoleLink>, then cancel and try again.
            </p>
          )}
        </div>
      ) : (
        <button
          type="button"
          disabled={busy}
          onClick={handleBrowserSignIn}
          className="w-full py-2.5 px-4 rounded-[4px] bg-[#f8fafc] hover:bg-white text-[#11141a] font-bold text-xs flex items-center justify-center gap-2.5 border border-[#cbd5e1] cursor-pointer transition-colors"
        >
          <GoogleMark className="w-4 h-4 shrink-0" />
          <span>Sign in with Google</span>
          <span className="text-[10px] font-semibold uppercase tracking-wider text-[#475569] inline-flex items-center gap-1">
            <ExternalLink className="w-3 h-3" />
            Browser
          </span>
        </button>
      )}

      {/* One-time setup of the player's own Google Cloud OAuth client */}
      {showOAuthSetup && !signingIn && (
        <div className="p-3 bg-[#141821] border border-[#2f394a] rounded-[4px] space-y-2.5">
          <div className="text-[11px] font-bold uppercase tracking-[0.06em] text-[#e0b248]">
            {status?.clientSource === 'custom' ? 'Change Your Google Key' : 'One-Time Google Setup (about 5 minutes)'}
          </div>
          <p className="text-[11px] text-[#9aa3b2] leading-relaxed">
            {status?.clientSource === 'bundled'
              ? 'Use your own free Google Cloud key instead of the built-in one:'
              : 'This build has no built-in Google key, so sign-in uses your own free Google Cloud key:'}
          </p>
          <ol className="list-decimal pl-4 space-y-1 text-[11px] text-[#b4bcc9] leading-relaxed">
            <li>
              Turn on the <ConsoleLink page="drive-api">Google Drive API</ConsoleLink> (create a project if asked).
            </li>
            <li>
              In <ConsoleLink page="audience">Google Auth Platform → Audience</ConsoleLink>, add your Google account
              under <strong>Test users</strong>.
            </li>
            <li>
              In <ConsoleLink page="credentials">Credentials</ConsoleLink>, create an <strong>OAuth client ID</strong>{' '}
              with application type <strong>Desktop app</strong>.
            </li>
            <li>
              Paste its <strong>Client ID</strong> and <strong>Client Secret</strong> here:
            </li>
          </ol>
          <input
            type="text"
            value={clientId}
            onChange={(e) => setClientId(e.target.value)}
            placeholder={
              status?.clientSource === 'custom' && status.clientIdHint
                ? `Current: ${status.clientIdHint}`
                : 'Client ID (xxxx.apps.googleusercontent.com)'
            }
            spellCheck={false}
            className="ofm-input w-full font-mono-num text-xs"
          />
          <input
            type="password"
            value={clientSecret}
            onChange={(e) => setClientSecret(e.target.value)}
            placeholder="Client Secret (GOCSPX-…)"
            spellCheck={false}
            className="ofm-input w-full font-mono-num text-xs"
          />
          <div className="flex items-center justify-between gap-2 pt-0.5">
            <div>
              {status?.clientSource === 'custom' && (
                <button
                  type="button"
                  disabled={busy}
                  onClick={handleClearKey}
                  className="text-[11px] text-[#e38688] hover:underline cursor-pointer"
                >
                  Remove my key
                </button>
              )}
            </div>
            <div className="flex items-center gap-2">
              <button type="button" onClick={() => setShowOAuthSetup(false)} className="ofm-btn py-1 px-2.5 text-[11px]">
                Close
              </button>
              <button
                type="button"
                disabled={busy || !clientId.trim() || !clientSecret.trim()}
                onClick={handleSaveAndSignIn}
                className="ofm-btn-primary py-1.5 px-3 text-[11px]"
              >
                Save &amp; Sign In
              </button>
            </div>
          </div>
        </div>
      )}

      {!showOAuthSetup && !signingIn && status?.clientSource && status.clientSource !== 'env' && (
        <div className="text-right">
          <button
            type="button"
            onClick={() => {
              setErr('');
              setShowOAuthSetup(true);
            }}
            className="text-[11px] text-[#848d9e] hover:text-white hover:underline cursor-pointer"
          >
            {status.clientSource === 'custom' ? 'Change Google key' : 'Use my own Google Cloud key'}
          </button>
        </div>
      )}

      {/* Zero-setup alternative: Google Drive for desktop / synced OS folder */}
      <div className="pt-2 border-t border-[#1e232e] flex flex-wrap items-center justify-between gap-2">
        <span className="text-[11px] text-[#848d9e]">Or use a Google Drive for desktop folder:</span>
        <div className="flex items-center gap-1.5">
          {status?.detectedFolder && (
            <button
              type="button"
              disabled={busy || signingIn}
              onClick={handleUseDetected}
              title={status.detectedFolder}
              className="ofm-btn py-1 px-2.5 text-[11px] text-[#5ce09e]"
            >
              <FolderOpen className="w-3 h-3" />
              Use Detected Drive
            </button>
          )}
          <button
            type="button"
            disabled={busy || signingIn}
            onClick={handlePickFolder}
            className="ofm-btn py-1 px-2.5 text-[11px]"
          >
            <FolderOpen className="w-3 h-3" />
            Choose Folder...
          </button>
        </div>
      </div>

      {err && (
        <div className="p-2 bg-[#291517] border border-[#61272b] rounded-[3px] text-[#f0a5a8] text-[11px] leading-relaxed">
          {err}
        </div>
      )}
    </div>
  );
};
