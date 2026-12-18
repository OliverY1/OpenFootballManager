const crypto = require('crypto');
const fs = require('fs');
const http = require('http');
const os = require('os');
const path = require('path');

const DRIVE_SCOPE = 'https://www.googleapis.com/auth/drive.file';
const FOLDER_NAME = 'OpenFootballManager';
// Optional Google OAuth client shipped with release builds (written by
// app/scripts/write-gdrive-client.cjs from OFM_GDRIVE_CLIENT_ID/SECRET).
const BUNDLED_CLIENT_PATH = path.join(__dirname, 'gdrive-client.json');
const SIGN_IN_TIMEOUT_MS = 5 * 60_000;
const REQUEST_TIMEOUT_MS = 60_000;
const UPLOAD_TIMEOUT_MS = 10 * 60_000;

// Error markers the renderer understands. Electron drops custom error
// properties over IPC, so they travel at the start of the message.
const NEED_CLIENT = 'NEED_OAUTH_CLIENT_ID:';
const SIGNED_OUT = 'SIGNED_OUT:';

let activeAuthCancel = null;

function sanitizeSlotName(name) {
  const cleaned = String(name || '')
    .replace(/[^a-zA-Z0-9_-]/g, '_')
    .trim();
  return cleaned || 'career_save';
}

function prefsPath(savesDir) {
  return path.join(savesDir, '.ofm_prefs.json');
}

function configPath(savesDir) {
  return path.join(savesDir, '.gdrive_config.json');
}

function authPath(savesDir) {
  return path.join(savesDir, '.gdrive_auth.json');
}

function readJsonSafe(filePath) {
  try {
    if (!fs.existsSync(filePath)) return null;
    return JSON.parse(fs.readFileSync(filePath, 'utf8'));
  } catch {
    return null;
  }
}

function writeJsonSecure(filePath, obj) {
  fs.mkdirSync(path.dirname(filePath), { recursive: true });
  fs.writeFileSync(filePath, JSON.stringify(obj, null, 2), { encoding: 'utf8', mode: 0o600 });
}

function getPrefs(savesDir) {
  const saved = readJsonSafe(prefsPath(savesDir)) || {};
  return {
    setupCompleted: Boolean(saved.setupCompleted),
    managerName: typeof saved.managerName === 'string' && saved.managerName.trim() ? saved.managerName.trim() : '',
    managerNationality:
      typeof saved.managerNationality === 'string' && saved.managerNationality.trim()
        ? saved.managerNationality.trim()
        : 'Valoria',
    preferredFormation:
      typeof saved.preferredFormation === 'string' && saved.preferredFormation.trim()
        ? saved.preferredFormation.trim()
        : '4-3-3',
    defaultSaveStorage: saved.defaultSaveStorage === 'gdrive' ? 'gdrive' : 'local',
  };
}

function savePrefs(savesDir, incoming) {
  const cur = getPrefs(savesDir);
  const next = {
    setupCompleted: incoming.setupCompleted !== undefined ? Boolean(incoming.setupCompleted) : cur.setupCompleted,
    managerName:
      typeof incoming.managerName === 'string' ? incoming.managerName.trim().slice(0, 48) : cur.managerName,
    managerNationality:
      typeof incoming.managerNationality === 'string' && incoming.managerNationality.trim()
        ? incoming.managerNationality.trim().slice(0, 48)
        : cur.managerNationality,
    preferredFormation:
      typeof incoming.preferredFormation === 'string' && incoming.preferredFormation.trim()
        ? incoming.preferredFormation.trim()
        : cur.preferredFormation,
    defaultSaveStorage:
      incoming.defaultSaveStorage === 'gdrive' || incoming.defaultSaveStorage === 'local'
        ? incoming.defaultSaveStorage
        : cur.defaultSaveStorage,
  };
  writeJsonSecure(prefsPath(savesDir), next);
  return next;
}

function detectSyncedDriveFolder() {
  const home = os.homedir();
  const candidates = [];

  if (process.platform === 'win32') {
    candidates.push('G:\\My Drive', 'H:\\My Drive', path.join(home, 'Google Drive'), path.join(home, 'GoogleDrive'));
  } else if (process.platform === 'darwin') {
    const cloudStorage = path.join(home, 'Library', 'CloudStorage');
    try {
      if (fs.existsSync(cloudStorage)) {
        for (const entry of fs.readdirSync(cloudStorage)) {
          if (entry.startsWith('GoogleDrive-')) {
            const myDrive = path.join(cloudStorage, entry, 'My Drive');
            candidates.push(fs.existsSync(myDrive) ? myDrive : path.join(cloudStorage, entry));
          }
        }
      }
    } catch {
      // ignore permission errors
    }
    candidates.push(path.join(home, 'Google Drive'));
  } else {
    // Linux: GNOME Online Accounts GVFS mount, Insync, rclone, or ~/GoogleDrive
    try {
      const uid = typeof process.getuid === 'function' ? process.getuid() : null;
      if (uid !== null) {
        const gvfs = `/run/user/${uid}/gvfs`;
        if (fs.existsSync(gvfs)) {
          for (const entry of fs.readdirSync(gvfs)) {
            if (entry.startsWith('google-drive:')) {
              candidates.push(path.join(gvfs, entry));
            }
          }
        }
      }
    } catch {
      // ignore
    }
    candidates.push(
      path.join(home, 'Google Drive'),
      path.join(home, 'GoogleDrive'),
      path.join(home, 'google-drive'),
      path.join(home, 'Insync')
    );
  }

  for (const dir of candidates) {
    try {
      if (fs.existsSync(dir) && fs.statSync(dir).isDirectory()) {
        return dir;
      }
    } catch {
      // ignore
    }
  }
  return null;
}

function cleanString(v) {
  return typeof v === 'string' ? v.trim() : '';
}

function readBundledClient() {
  const c = readJsonSafe(BUNDLED_CLIENT_PATH) || {};
  return { clientId: cleanString(c.clientId), clientSecret: cleanString(c.clientSecret) };
}

/**
 * Which Google OAuth client to use, in order: environment variables, a key the
 * player pasted in the app, then the client bundled with release builds.
 */
function getEffectiveConfig(savesDir) {
  const saved = readJsonSafe(configPath(savesDir)) || {};
  const folderPath = cleanString(saved.folderPath) || null;
  const envId = cleanString(process.env.OFM_GDRIVE_CLIENT_ID);
  if (envId) {
    return { clientId: envId, clientSecret: cleanString(process.env.OFM_GDRIVE_CLIENT_SECRET), clientSource: 'env', folderPath };
  }
  if (cleanString(saved.clientId)) {
    return { clientId: cleanString(saved.clientId), clientSecret: cleanString(saved.clientSecret), clientSource: 'custom', folderPath };
  }
  const bundled = readBundledClient();
  if (bundled.clientId) {
    return { ...bundled, clientSource: 'bundled', folderPath };
  }
  return { clientId: '', clientSecret: '', clientSource: null, folderPath };
}

/** The stored Google sign-in, if it belongs to the OAuth client currently in use. */
function readAuth(savesDir, cfg) {
  const auth = readJsonSafe(authPath(savesDir));
  if (!auth || (!auth.access_token && !auth.refresh_token)) return null;
  // Tokens only work with the client that issued them (older records have no clientId).
  if (auth.clientId && auth.clientId !== cfg.clientId) return null;
  return auth;
}

function clearAuth(savesDir) {
  try {
    fs.unlinkSync(authPath(savesDir));
  } catch {
    // already gone
  }
}

function getStatus(savesDir) {
  const cfg = getEffectiveConfig(savesDir);
  const configured = Boolean(cfg.clientId && cfg.clientSecret);
  const auth = cfg.clientId ? readAuth(savesDir, cfg) : null;
  const oauthConnected = Boolean(auth);
  const folderValid = Boolean(cfg.folderPath && fs.existsSync(cfg.folderPath));
  const mode = oauthConnected ? 'oauth' : folderValid ? 'folder' : null;
  const clientIdHint = cfg.clientId ? `${cfg.clientId.slice(0, 14)}…${cfg.clientId.slice(-18)}` : '';
  return {
    configured,
    connected: mode !== null,
    mode,
    email: oauthConnected ? auth.email || null : null,
    displayName: oauthConnected ? auth.displayName || null : null,
    folderPath: folderValid ? cfg.folderPath : null,
    // A linked synced folder that can't be found right now (e.g. Google Drive for desktop isn't running).
    folderUnavailable: !oauthConnected && cfg.folderPath && !folderValid ? cfg.folderPath : null,
    detectedFolder: detectSyncedDriveFolder(),
    clientSource: cfg.clientSource,
    clientIdHint,
    authInProgress: activeAuthCancel !== null,
  };
}

function saveConfig(savesDir, { clientId, clientSecret }) {
  const cleanId = cleanString(clientId);
  const cleanSecret = cleanString(clientSecret);
  if (!cleanId) {
    throw new Error('Google OAuth Client ID is required.');
  }
  if (!cleanId.endsWith('.apps.googleusercontent.com')) {
    throw new Error('Client ID should end with .apps.googleusercontent.com (Desktop app OAuth client).');
  }
  if (!cleanSecret) {
    // Google requires the secret for Desktop app clients, even with PKCE.
    throw new Error(
      'Client Secret is required. Copy it from your Desktop app OAuth client in Google Cloud Console (Credentials).'
    );
  }
  const existing = readJsonSafe(configPath(savesDir)) || {};
  if (existing.clientId !== cleanId) clearAuth(savesDir);
  writeJsonSecure(configPath(savesDir), { ...existing, clientId: cleanId, clientSecret: cleanSecret });
  return getStatus(savesDir);
}

/** Forgets a pasted Client ID/Secret, falling back to the bundled client if there is one. */
function clearConfig(savesDir) {
  cancelConnect();
  const existing = readJsonSafe(configPath(savesDir)) || {};
  if (existing.clientId || existing.clientSecret) {
    delete existing.clientId;
    delete existing.clientSecret;
    writeJsonSecure(configPath(savesDir), existing);
    clearAuth(savesDir);
  }
  return getStatus(savesDir);
}

function setFolderPath(savesDir, folderPath) {
  const clean = cleanString(folderPath);
  if (!clean) {
    throw new Error('Please choose a valid Google Drive folder.');
  }
  if (!fs.existsSync(clean) || !fs.statSync(clean).isDirectory()) {
    throw new Error('Selected folder does not exist or is not accessible.');
  }
  const subDir = path.basename(clean) === FOLDER_NAME ? clean : path.join(clean, FOLDER_NAME);
  fs.mkdirSync(subDir, { recursive: true });
  const existing = readJsonSafe(configPath(savesDir)) || {};
  writeJsonSecure(configPath(savesDir), { ...existing, folderPath: subDir });
  return getStatus(savesDir);
}

function cancelConnect() {
  if (activeAuthCancel) {
    activeAuthCancel();
    activeAuthCancel = null;
    return true;
  }
  return false;
}

function base64Url(buf) {
  return buf.toString('base64').replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/g, '');
}

/** fetch() with a timeout and a readable message when the network is down. */
async function netFetch(url, opts = {}, timeoutMs = REQUEST_TIMEOUT_MS) {
  try {
    return await fetch(url, { ...opts, signal: AbortSignal.timeout(timeoutMs) });
  } catch (e) {
    if (e && (e.name === 'TimeoutError' || e.name === 'AbortError')) {
      throw new Error('Google Drive took too long to respond. Check your internet connection and try again.');
    }
    throw new Error("Can't reach Google. Check your internet connection and try again.");
  }
}

async function readJsonBody(res) {
  try {
    return await res.json();
  } catch {
    return {};
  }
}

/** Turns a failed Google Drive API response into a message a player can act on. */
function driveErrorMessage(res, json, fallback) {
  const err = json && json.error ? json.error : {};
  const reasons = (err.errors || []).map((x) => x && x.reason).filter(Boolean);
  const message = typeof err.message === 'string' ? err.message : '';
  if (reasons.includes('accessNotConfigured') || /has not been used in project|is disabled/i.test(message)) {
    return 'The Google Drive API is turned off for your Google Cloud project. Enable it (Google Cloud Console → APIs & Services → Library → Google Drive API), wait a minute, then try again.';
  }
  if (reasons.includes('storageQuotaExceeded')) {
    return 'Your Google Drive is full. Free up space in Google Drive, then save again.';
  }
  if (res.status === 429 || reasons.some((r) => /rateLimitExceeded/i.test(r))) {
    return 'Google Drive is busy right now. Wait a minute and try again.';
  }
  if (res.status === 403 && /insufficient|scope/i.test(message)) {
    return `${SIGNED_OUT} Google didn't grant access to Drive files. Sign in again and tick the box that lets Open Football Manager see and edit its own Google Drive files.`;
  }
  if (res.status >= 500) {
    return 'Google Drive had a temporary problem. Try again in a moment.';
  }
  return message || fallback;
}

async function connect(savesDir, openExternalFn, onFocusWindowFn) {
  const cfg = getEffectiveConfig(savesDir);
  if (!cfg.clientId) {
    throw new Error(
      `${NEED_CLIENT} Enter your Google Desktop OAuth Client ID once to enable 1-click browser sign-in, or select a synced Google Drive folder.`
    );
  }
  if (!cfg.clientSecret) {
    throw new Error(
      `${NEED_CLIENT} Google also needs the Client Secret of your Desktop app OAuth client. Paste the Client ID and Client Secret below.`
    );
  }

  // Cancel any prior stuck sign-in attempt cleanly
  cancelConnect();

  const codeVerifier = base64Url(crypto.randomBytes(32));
  const codeChallenge = base64Url(crypto.createHash('sha256').update(codeVerifier).digest());
  const state = base64Url(crypto.randomBytes(16));

  const page = (title, color, body) =>
    `<html><body style="background:#0e1014;color:#f3f5f8;font-family:system-ui,sans-serif;padding:48px;text-align:center;"><div style="max-width:460px;margin:0 auto;padding:28px;background:#161920;border:1px solid #292e3a;border-radius:6px;"><h2 style="color:${color};margin-top:0;">${title}</h2><p style="color:#c5ccd8;line-height:1.5;">${body}</p></div></body></html>`;

  let server;
  let timeoutId;
  const authCodePromise = new Promise((resolve, reject) => {
    let settled = false;
    const finish = (err, code) => {
      if (settled) return;
      settled = true;
      activeAuthCancel = null;
      clearTimeout(timeoutId);
      try {
        server.close();
      } catch {
        // ignore close errors
      }
      if (err) reject(err);
      else resolve(code);
    };

    activeAuthCancel = () => finish(new Error('Google sign-in cancelled.'));

    server = http.createServer((req, res) => {
      try {
        const url = new URL(req.url || '/', 'http://127.0.0.1');
        if (url.pathname !== '/oauth2callback') {
          res.writeHead(404);
          res.end('Not found');
          return;
        }
        const errParam = url.searchParams.get('error');
        const retState = url.searchParams.get('state');
        const code = url.searchParams.get('code');
        if (retState !== state) {
          // Not our sign-in (e.g. a stale tab from an earlier attempt): ignore it.
          res.writeHead(400, { 'Content-Type': 'text/plain' });
          res.end('This sign-in link has expired. Start again from Open Football Manager.');
          return;
        }
        res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' });
        if (errParam || !code) {
          res.end(page('Sign-In Not Completed', '#f09294', 'You can close this tab and return to Open Football Manager.'));
          if (typeof onFocusWindowFn === 'function') onFocusWindowFn();
          finish(
            new Error(
              errParam === 'access_denied'
                ? 'Google sign-in was cancelled or blocked. If Google said "Access blocked", add your Google account as a test user in Google Cloud Console (Google Auth Platform → Audience) and try again.'
                : `Google sign-in failed (${errParam || 'no code returned'}).`
            )
          );
          return;
        }
        res.end(
          page(
            'Google Drive Connected',
            '#5ce09e',
            'Open Football Manager is now linked to your Google Drive. You can close this tab and return to the game.'
          )
        );
        if (typeof onFocusWindowFn === 'function') onFocusWindowFn();
        finish(null, code);
      } catch (e) {
        finish(e);
      }
    });

    timeoutId = setTimeout(() => {
      finish(new Error('Google sign-in timed out. Click Sign in with Google to try again.'));
    }, SIGN_IN_TIMEOUT_MS);

    server.on('error', (err) => finish(err));
  });
  // Keep an unhandled rejection from surfacing if we bail out before awaiting it.
  authCodePromise.catch(() => {});

  await new Promise((resolve, reject) => {
    server.listen(0, '127.0.0.1', () => resolve());
    server.once('error', reject);
  });
  const port = server.address().port;
  const redirectUri = `http://127.0.0.1:${port}/oauth2callback`;

  const authUrl = new URL('https://accounts.google.com/o/oauth2/v2/auth');
  authUrl.searchParams.set('client_id', cfg.clientId);
  authUrl.searchParams.set('redirect_uri', redirectUri);
  authUrl.searchParams.set('response_type', 'code');
  authUrl.searchParams.set('scope', DRIVE_SCOPE);
  authUrl.searchParams.set('access_type', 'offline');
  authUrl.searchParams.set('prompt', 'consent');
  authUrl.searchParams.set('state', state);
  authUrl.searchParams.set('code_challenge', codeChallenge);
  authUrl.searchParams.set('code_challenge_method', 'S256');

  try {
    await openExternalFn(authUrl.toString());
  } catch {
    cancelConnect();
    throw new Error("Couldn't open your web browser for Google sign-in.");
  }
  const code = await authCodePromise;

  const tokenRes = await netFetch('https://oauth2.googleapis.com/token', {
    method: 'POST',
    headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
    body: new URLSearchParams({
      code,
      client_id: cfg.clientId,
      client_secret: cfg.clientSecret,
      redirect_uri: redirectUri,
      grant_type: 'authorization_code',
      code_verifier: codeVerifier,
    }).toString(),
  });
  const tokenJson = await readJsonBody(tokenRes);
  if (!tokenRes.ok || !tokenJson.access_token) {
    if (tokenJson.error === 'invalid_client' || /client_secret/i.test(tokenJson.error_description || '')) {
      throw new Error(
        cfg.clientSource === 'custom'
          ? `${NEED_CLIENT} Google rejected the Client ID / Client Secret pair. Check both values from your Desktop app OAuth client and paste them again.`
          : 'Google rejected the Open Football Manager sign-in key. Use your own Google client key instead (link below).'
      );
    }
    throw new Error(tokenJson.error_description || tokenJson.error || 'Google sign-in failed. Try again.');
  }
  // With granular consent the player can untick the Drive permission.
  const granted = String(tokenJson.scope || DRIVE_SCOPE).split(/\s+/);
  if (!granted.includes(DRIVE_SCOPE)) {
    throw new Error(
      "Google didn't grant access to Drive files. Sign in again and tick the box that lets Open Football Manager see and edit its own Google Drive files."
    );
  }

  let email = null;
  let displayName = null;
  try {
    const aboutRes = await netFetch('https://www.googleapis.com/drive/v3/about?fields=user(emailAddress,displayName)', {
      headers: { Authorization: `Bearer ${tokenJson.access_token}` },
    });
    const about = await readJsonBody(aboutRes);
    if (!aboutRes.ok) {
      throw new Error(driveErrorMessage(aboutRes, about, 'Signed in, but Google Drive could not be reached.'));
    }
    email = about?.user?.emailAddress || null;
    displayName = about?.user?.displayName || null;
  } catch (e) {
    // Surface setup problems (e.g. Drive API disabled) now instead of on the first save.
    throw new Error(String(e.message || e).replace(SIGNED_OUT, '').trim());
  }

  writeJsonSecure(authPath(savesDir), {
    clientId: cfg.clientId,
    access_token: tokenJson.access_token,
    refresh_token: tokenJson.refresh_token || null,
    expires_at: Date.now() + (Number(tokenJson.expires_in) || 3600) * 1000,
    email,
    displayName,
  });
  return getStatus(savesDir);
}

async function disconnect(savesDir) {
  cancelConnect();
  const auth = readJsonSafe(authPath(savesDir));
  const token = auth?.refresh_token || auth?.access_token;
  if (token) {
    try {
      await netFetch(`https://oauth2.googleapis.com/revoke?token=${encodeURIComponent(token)}`, { method: 'POST' }, 10_000);
    } catch {
      // ignore network errors on logout
    }
  }
  clearAuth(savesDir);
  const existingCfg = readJsonSafe(configPath(savesDir));
  if (existingCfg && existingCfg.folderPath) {
    delete existingCfg.folderPath;
    writeJsonSecure(configPath(savesDir), existingCfg);
  }
  return getStatus(savesDir);
}

const signedOutMessage = () =>
  `${SIGNED_OUT} Your Google sign-in has expired. Sign in to Google Drive again. (If this happens every week, set your Google Cloud app's publishing status to "In production".)`;

async function ensureValidAccessToken(savesDir, { forceRefresh = false } = {}) {
  const cfg = getEffectiveConfig(savesDir);
  const auth = cfg.clientId ? readAuth(savesDir, cfg) : null;
  if (!auth) {
    throw new Error(`${SIGNED_OUT} Google Drive is not connected. Sign in first.`);
  }
  if (!forceRefresh && auth.access_token && auth.expires_at && Date.now() < auth.expires_at - 60_000) {
    return auth.access_token;
  }
  if (!auth.refresh_token) {
    clearAuth(savesDir);
    throw new Error(signedOutMessage());
  }

  const res = await netFetch('https://oauth2.googleapis.com/token', {
    method: 'POST',
    headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
    body: new URLSearchParams({
      client_id: cfg.clientId,
      client_secret: cfg.clientSecret,
      grant_type: 'refresh_token',
      refresh_token: auth.refresh_token,
    }).toString(),
  });
  const data = await readJsonBody(res);
  if (!res.ok || !data.access_token) {
    if (data.error === 'invalid_grant' || data.error === 'unauthorized_client' || data.error === 'invalid_client') {
      // Expired (7 days in Testing mode), revoked, or issued to another client: start over.
      clearAuth(savesDir);
      throw new Error(signedOutMessage());
    }
    throw new Error(data.error_description || 'Could not refresh your Google sign-in. Try again in a moment.');
  }
  auth.access_token = data.access_token;
  auth.expires_at = Date.now() + (Number(data.expires_in) || 3600) * 1000;
  if (data.refresh_token) auth.refresh_token = data.refresh_token;
  auth.clientId = cfg.clientId;
  writeJsonSecure(authPath(savesDir), auth);
  return auth.access_token;
}

/** Authorized Drive request; refreshes the token and retries once on 401. */
async function driveFetch(savesDir, url, opts = {}, timeoutMs = REQUEST_TIMEOUT_MS) {
  let token = await ensureValidAccessToken(savesDir);
  const send = (t) => netFetch(url, { ...opts, headers: { ...(opts.headers || {}), Authorization: `Bearer ${t}` } }, timeoutMs);
  let res = await send(token);
  if (res.status === 401) {
    token = await ensureValidAccessToken(savesDir, { forceRefresh: true });
    res = await send(token);
    if (res.status === 401) {
      clearAuth(savesDir);
      throw new Error(signedOutMessage());
    }
  }
  return res;
}

async function driveJson(savesDir, url, opts, fallback) {
  const res = await driveFetch(savesDir, url, opts);
  const json = await readJsonBody(res);
  if (!res.ok) throw new Error(driveErrorMessage(res, json, fallback));
  return json;
}

function driveQuery(q) {
  return encodeURIComponent(q);
}

async function ensureAppFolder(savesDir) {
  // drive.file only sees files this app created. Oldest first, so a duplicate
  // folder (created by two machines at once) never hides existing saves.
  const q = driveQuery(`name = '${FOLDER_NAME}' and mimeType = 'application/vnd.google-apps.folder' and trashed = false`);
  const found = await driveJson(
    savesDir,
    `https://www.googleapis.com/drive/v3/files?q=${q}&orderBy=createdTime&fields=files(id)&spaces=drive`,
    {},
    'Could not open the OpenFootballManager folder on Google Drive.'
  );
  if (found.files && found.files.length > 0) {
    return found.files[0].id;
  }
  const created = await driveJson(
    savesDir,
    'https://www.googleapis.com/drive/v3/files?fields=id',
    {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ name: FOLDER_NAME, mimeType: 'application/vnd.google-apps.folder' }),
    },
    'Could not create the OpenFootballManager folder on Google Drive.'
  );
  if (!created.id) throw new Error('Could not create the OpenFootballManager folder on Google Drive.');
  return created.id;
}

function saveMeta(cleanSlot, meta, savedAt) {
  return {
    slot_name: cleanSlot,
    user_club_name: String(meta?.user_club_name || cleanSlot),
    season: String(meta?.season || ''),
    current_matchday: String(meta?.current_matchday || ''),
    current_date: String(meta?.current_date || ''),
    saved_at: savedAt,
  };
}

function writeFileAtomic(dest, data) {
  const tmp = `${dest}.tmp`;
  fs.writeFileSync(tmp, data);
  fs.renameSync(tmp, dest);
}

async function uploadSave(savesDir, { slotName, meta }) {
  const cleanSlot = sanitizeSlotName(slotName);
  const fileName = `${cleanSlot}.db`;
  const localPath = path.join(savesDir, fileName);
  if (!fs.existsSync(localPath)) {
    throw new Error(`Local save file ${fileName} not found before cloud upload.`);
  }
  const fileBuf = fs.readFileSync(localPath);
  const savedAt = fs.statSync(localPath).mtime.toISOString();
  const st = getStatus(savesDir);

  if (st.mode === 'folder' && st.folderPath) {
    const dest = path.join(st.folderPath, fileName);
    writeFileAtomic(dest, fileBuf);
    const metaPayload = { ...saveMeta(cleanSlot, meta, savedAt), modified_time: new Date().toISOString() };
    writeFileAtomic(path.join(st.folderPath, `${cleanSlot}.meta.json`), JSON.stringify(metaPayload, null, 2));
    return { fileId: dest, slot_name: cleanSlot, name: fileName, modified_time: metaPayload.modified_time, size: fileBuf.length };
  }
  if (st.folderUnavailable) {
    throw new Error(
      `Your Google Drive folder isn't available (${st.folderUnavailable}). Start Google Drive for desktop, or link a different folder.`
    );
  }

  const folderId = await ensureAppFolder(savesDir);
  const q = driveQuery(`name = '${fileName}' and '${folderId}' in parents and trashed = false`);
  const existing = await driveJson(
    savesDir,
    `https://www.googleapis.com/drive/v3/files?q=${q}&orderBy=modifiedTime%20desc&fields=files(id)&spaces=drive`,
    {},
    'Could not check Google Drive for an existing copy of this save.'
  );
  const existingId = existing?.files?.[0]?.id || null;

  const appProperties = saveMeta(cleanSlot, meta, savedAt);
  const metadata = existingId ? { name: fileName, appProperties } : { name: fileName, parents: [folderId], appProperties };
  const fields = 'id,name,modifiedTime,size';

  // Resumable upload: works for saves of any size (multipart is capped at 5 MB).
  const initUrl = existingId
    ? `https://www.googleapis.com/upload/drive/v3/files/${encodeURIComponent(existingId)}?uploadType=resumable&fields=${fields}`
    : `https://www.googleapis.com/upload/drive/v3/files?uploadType=resumable&fields=${fields}`;
  const initRes = await driveFetch(savesDir, initUrl, {
    method: existingId ? 'PATCH' : 'POST',
    headers: {
      'Content-Type': 'application/json; charset=UTF-8',
      'X-Upload-Content-Type': 'application/x-sqlite3',
      'X-Upload-Content-Length': String(fileBuf.length),
    },
    body: JSON.stringify(metadata),
  });
  const sessionUrl = initRes.headers.get('location');
  if (!initRes.ok || !sessionUrl) {
    throw new Error(driveErrorMessage(initRes, await readJsonBody(initRes), 'Google Drive upload failed.'));
  }
  const upRes = await netFetch(sessionUrl, { method: 'PUT', body: fileBuf }, UPLOAD_TIMEOUT_MS);
  const upJson = await readJsonBody(upRes);
  if (!upRes.ok || !upJson.id) {
    throw new Error(driveErrorMessage(upRes, upJson, 'Google Drive upload failed.'));
  }
  return {
    fileId: upJson.id,
    slot_name: cleanSlot,
    name: upJson.name,
    modified_time: upJson.modifiedTime,
    size: Number(upJson.size || fileBuf.length),
  };
}

async function listSaves(savesDir) {
  const st = getStatus(savesDir);

  if (st.mode === 'folder' && st.folderPath) {
    const out = [];
    for (const entry of fs.readdirSync(st.folderPath)) {
      if (!entry.endsWith('.db')) continue;
      const fullPath = path.join(st.folderPath, entry);
      let stat;
      try {
        stat = fs.statSync(fullPath);
      } catch {
        continue; // removed or still syncing
      }
      const slot = sanitizeSlotName(entry.replace(/\.db$/i, ''));
      const meta = readJsonSafe(path.join(st.folderPath, `${slot}.meta.json`)) || {};
      out.push({
        id: fullPath,
        slot_name: slot,
        name: entry,
        user_club_name: meta.user_club_name || slot,
        season: Number(meta.season) || 2026,
        current_matchday: Number(meta.current_matchday) || 1,
        current_date: meta.current_date || stat.mtime.toISOString().slice(0, 10),
        modified_time: meta.modified_time || stat.mtime.toISOString(),
        size: stat.size,
      });
    }
    out.sort((a, b) => b.modified_time.localeCompare(a.modified_time));
    return out;
  }
  if (st.folderUnavailable) {
    throw new Error(
      `Your Google Drive folder isn't available (${st.folderUnavailable}). Start Google Drive for desktop, or link a different folder.`
    );
  }

  const folderId = await ensureAppFolder(savesDir);
  const q = driveQuery(`'${folderId}' in parents and trashed = false`);
  const fields = encodeURIComponent('nextPageToken,files(id,name,modifiedTime,size,appProperties)');
  const files = [];
  let pageToken = '';
  do {
    const data = await driveJson(
      savesDir,
      `https://www.googleapis.com/drive/v3/files?q=${q}&orderBy=modifiedTime%20desc&pageSize=200&fields=${fields}&spaces=drive${
        pageToken ? `&pageToken=${encodeURIComponent(pageToken)}` : ''
      }`,
      {},
      'Could not list your Google Drive saves.'
    );
    files.push(...(data.files || []));
    pageToken = data.nextPageToken || '';
  } while (pageToken);

  const seen = new Set();
  const out = [];
  for (const f of files) {
    if (typeof f.name !== 'string' || !f.name.endsWith('.db')) continue;
    const props = f.appProperties || {};
    const slot = sanitizeSlotName(props.slot_name || f.name.replace(/\.db$/i, ''));
    if (seen.has(slot)) continue; // keep only the newest copy of each slot
    seen.add(slot);
    out.push({
      id: f.id,
      slot_name: slot,
      name: f.name,
      user_club_name: props.user_club_name || slot,
      season: Number(props.season) || 2026,
      current_matchday: Number(props.current_matchday) || 1,
      current_date: props.current_date || '',
      modified_time: f.modifiedTime || '',
      size: Number(f.size || 0),
    });
  }
  return out;
}

/** Same rolling scheme as the engine: .bak1 (newest) → .bak2 → .bak3. */
function rotateLocalBackups(dest) {
  const bak = (n) => `${dest}.bak${n}`;
  try {
    if (fs.existsSync(bak(3))) fs.unlinkSync(bak(3));
    if (fs.existsSync(bak(2))) fs.renameSync(bak(2), bak(3));
    if (fs.existsSync(bak(1))) fs.renameSync(bak(1), bak(2));
    fs.copyFileSync(dest, bak(1));
  } catch {
    // backups are best-effort
  }
}

/**
 * Copies a Drive save into the local saves folder. If the local save with the
 * same name was saved after the Drive copy, nothing is replaced and
 * { conflict: true } is returned unless `overwrite` is set.
 */
async function downloadSave(savesDir, { fileId, slotName, cloudModified, overwrite = false }) {
  if (!fileId) throw new Error('Missing Google Drive file reference.');
  const cleanSlot = sanitizeSlotName(slotName);
  const dest = path.join(savesDir, `${cleanSlot}.db`);

  if (!overwrite && fs.existsSync(dest) && cloudModified) {
    const localTime = fs.statSync(dest).mtimeMs;
    const cloudTime = Date.parse(cloudModified);
    if (Number.isFinite(cloudTime) && localTime > cloudTime + 2000) {
      return {
        conflict: true,
        slot_name: cleanSlot,
        local_modified: new Date(localTime).toISOString(),
        cloud_modified: new Date(cloudTime).toISOString(),
      };
    }
  }

  const st = getStatus(savesDir);
  let buf;
  if (st.mode === 'folder' && st.folderPath) {
    const resolved = path.resolve(fileId);
    const allowedDir = path.resolve(st.folderPath);
    if (!resolved.startsWith(allowedDir + path.sep) || !fs.existsSync(resolved)) {
      throw new Error('Synced Google Drive save file could not be read.');
    }
    buf = fs.readFileSync(resolved);
  } else {
    const res = await driveFetch(
      savesDir,
      `https://www.googleapis.com/drive/v3/files/${encodeURIComponent(fileId)}?alt=media`,
      {},
      UPLOAD_TIMEOUT_MS
    );
    if (!res.ok) {
      throw new Error(driveErrorMessage(res, await readJsonBody(res), `Google Drive download failed (HTTP ${res.status}).`));
    }
    buf = Buffer.from(await res.arrayBuffer());
  }

  if (buf.length < 16 || buf.subarray(0, 15).toString('utf8') !== 'SQLite format 3') {
    throw new Error('The Google Drive file is not a valid Open Football Manager save.');
  }
  fs.mkdirSync(savesDir, { recursive: true });
  if (fs.existsSync(dest)) rotateLocalBackups(dest);
  // Stale WAL/SHM files from the old local copy must not be applied to the new database.
  for (const side of [`${dest}-wal`, `${dest}-shm`]) {
    try {
      fs.unlinkSync(side);
    } catch {
      // not present
    }
  }
  writeFileAtomic(dest, buf);
  return { conflict: false, slot_name: cleanSlot, path: dest };
}

module.exports = {
  getPrefs,
  savePrefs,
  getStatus,
  saveConfig,
  clearConfig,
  setFolderPath,
  connect,
  cancelConnect,
  disconnect,
  uploadSave,
  listSaves,
  downloadSave,
};
