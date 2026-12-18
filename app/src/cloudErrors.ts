/** Helpers for errors coming back from the Electron Google Drive bridge. */

const NEED_CLIENT = 'NEED_OAUTH_CLIENT_ID:';
const SIGNED_OUT = 'SIGNED_OUT:';

function rawMessage(e: unknown): string {
  if (e && typeof e === 'object' && 'message' in e) return String((e as { message: unknown }).message || '');
  return String(e || '');
}

/** True when the player must sign in to Google Drive again. */
export function isSignedOutError(e: unknown): boolean {
  return rawMessage(e).includes(SIGNED_OUT);
}

/** True when a Google OAuth Client ID/Secret has to be entered first. */
export function needsClientSetup(e: unknown): boolean {
  return rawMessage(e).includes(NEED_CLIENT);
}

/** The error text a player should see, without Electron's IPC prefix or internal markers. */
export function cloudErrorMessage(e: unknown, fallback = 'Something went wrong with Google Drive.'): string {
  const text = rawMessage(e)
    .replace(/^Error invoking remote method '[^']*':\s*/, '')
    .replace(/^(Error:\s*)+/, '')
    .replace(NEED_CLIENT, '')
    .replace(SIGNED_OUT, '')
    .trim();
  return text || fallback;
}
