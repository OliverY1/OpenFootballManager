const crypto = require('crypto');
const fs = require('fs');
const http = require('http');
const path = require('path');

const DRIVE_SCOPE = 'https://www.googleapis.com/auth/drive.file';
const FOLDER_NAME = 'OpenFootballManager';

function sanitizeSlotName(name) {
  const cleaned = String(name || '')
    .replace(/[^a-zA-Z0-9_-]/g, '_')
    .trim();
  return cleaned || 'career_save';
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

function getEffectiveConfig(savesDir) {
  const saved = readJsonSafe(configPath(savesDir)) || {};
  const clientId = (process.env.OFM_GDRIVE_CLIENT_ID || saved.clientId || '').trim();
  const clientSecret = (process.env.OFM_GDRIVE_CLIENT_SECRET || saved.clientSecret || '').trim();
  return { clientId, clientSecret };
}

function getStatus(savesDir) {
  const cfg = getEffectiveConfig(savesDir);
  const auth = readJsonSafe(authPath(savesDir));
  const configured = cfg.clientId.length > 0;
  const connected = Boolean(configured && auth && (auth.refresh_token || auth.access_token));
  const clientIdHint = cfg.clientId
    ? `${cfg.clientId.slice(0, 14)}…${cfg.clientId.slice(-18)}`
    : '';
  return {
    configured,
    connected,
    email: auth?.email || null,
    displayName: auth?.displayName || null,
    clientIdHint,
  };
}

function saveConfig(savesDir, { clientId, clientSecret }) {
  const cleanId = String(clientId || '').trim();
  const cleanSecret = String(clientSecret || '').trim();
  if (!cleanId) {
    throw new Error('Google OAuth Client ID is required.');
  }
  if (!cleanId.includes('.apps.googleusercontent.com')) {
    throw new Error('Client ID should end with .apps.googleusercontent.com (Desktop App OAuth client).');
  }
  writeJsonSecure(configPath(savesDir), {
    clientId: cleanId,
    clientSecret: cleanSecret,
  });
  return getStatus(savesDir);
}

function base64Url(buf) {
  return buf.toString('base64').replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/g, '');
}

async function connect(savesDir, openExternalFn) {
  const cfg = getEffectiveConfig(savesDir);
  if (!cfg.clientId) {
    throw new Error(
      'Google Drive OAuth Client ID is not configured yet. Open Google Drive Setup and enter your Desktop OAuth Client ID.'
    );
  }

  const codeVerifier = base64Url(crypto.randomBytes(32));
  const codeChallenge = base64Url(crypto.createHash('sha256').update(codeVerifier).digest());
  const state = base64Url(crypto.randomBytes(16));

  let server;
  const authCodePromise = new Promise((resolve, reject) => {
    let settled = false;
    const finish = (err, code) => {
      if (settled) return;
      settled = true;
      clearTimeout(timeoutId);
      try {
        server.close();
      } catch {
        // ignore close errors
      }
      if (err) reject(err);
      else resolve(code);
    };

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
        if (errParam) {
          res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' });
          res.end(
            '<html><body style="background:#0e1014;color:#f3f5f8;font-family:sans-serif;padding:40px;text-align:center;"><h2>Sign-In Cancelled</h2><p>You may close this browser tab and return to Open Football Manager.</p></body></html>'
          );
          finish(new Error(`Google sign-in denied: ${errParam}`));
          return;
        }
        if (!code || retState !== state) {
          res.writeHead(400, { 'Content-Type': 'text/plain' });
          res.end('Invalid OAuth callback state.');
          finish(new Error('Invalid OAuth callback state.'));
          return;
        }
        res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' });
        res.end(
          '<html><body style="background:#0e1014;color:#f3f5f8;font-family:sans-serif;padding:40px;text-align:center;"><h2 style="color:#5ce09e;">Google Drive Connected</h2><p>Open Football Manager is now linked to your Google Drive. You may close this tab.</p></body></html>'
        );
        finish(null, code);
      } catch (e) {
        finish(e);
      }
    });

    const timeoutId = setTimeout(() => {
      finish(new Error('Google sign-in timed out after 3 minutes.'));
    }, 180_000);

    server.on('error', (err) => finish(err));
  });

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

  await openExternalFn(authUrl.toString());
  const code = await authCodePromise;

  const tokenBody = new URLSearchParams({
    code,
    client_id: cfg.clientId,
    redirect_uri: redirectUri,
    grant_type: 'authorization_code',
    code_verifier: codeVerifier,
  });
  if (cfg.clientSecret) {
    tokenBody.set('client_secret', cfg.clientSecret);
  }

  const tokenRes = await fetch('https://oauth2.googleapis.com/token', {
    method: 'POST',
    headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
    body: tokenBody.toString(),
  });
  const tokenJson = await tokenRes.json();
  if (!tokenRes.ok || !tokenJson.access_token) {
    throw new Error(tokenJson.error_description || tokenJson.error || 'OAuth token exchange failed.');
  }

  let email = null;
  let displayName = null;
  try {
    const aboutRes = await fetch('https://www.googleapis.com/drive/v3/about?fields=user(emailAddress,displayName)', {
      headers: { Authorization: `Bearer ${tokenJson.access_token}` },
    });
    if (aboutRes.ok) {
      const about = await aboutRes.json();
      email = about?.user?.emailAddress || null;
      displayName = about?.user?.displayName || null;
    }
  } catch {
    // non-fatal; account info is optional
  }

  const authRecord = {
    access_token: tokenJson.access_token,
    refresh_token: tokenJson.refresh_token || null,
    expires_at: Date.now() + (Number(tokenJson.expires_in) || 3600) * 1000,
    email,
    displayName,
  };
  writeJsonSecure(authPath(savesDir), authRecord);
  return getStatus(savesDir);
}

async function disconnect(savesDir) {
  const auth = readJsonSafe(authPath(savesDir));
  if (auth?.access_token) {
    try {
      await fetch(`https://oauth2.googleapis.com/revoke?token=${encodeURIComponent(auth.access_token)}`, {
        method: 'POST',
      });
    } catch {
      // ignore network errors on logout
    }
  }
  try {
    if (fs.existsSync(authPath(savesDir))) {
      fs.unlinkSync(authPath(savesDir));
    }
  } catch {
    // ignore
  }
  return getStatus(savesDir);
}

async function ensureValidAccessToken(savesDir) {
  const cfg = getEffectiveConfig(savesDir);
  const auth = readJsonSafe(authPath(savesDir));
  if (!auth || (!auth.access_token && !auth.refresh_token)) {
    throw new Error('Google Drive is not connected. Sign in first.');
  }
  if (auth.access_token && auth.expires_at && Date.now() < auth.expires_at - 60_000) {
    return auth.access_token;
  }
  if (!auth.refresh_token) {
    throw new Error('Google Drive session expired. Please reconnect your account.');
  }

  const body = new URLSearchParams({
    client_id: cfg.clientId,
    grant_type: 'refresh_token',
    refresh_token: auth.refresh_token,
  });
  if (cfg.clientSecret) {
    body.set('client_secret', cfg.clientSecret);
  }
  const res = await fetch('https://oauth2.googleapis.com/token', {
    method: 'POST',
    headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
    body: body.toString(),
  });
  const data = await res.json();
  if (!res.ok || !data.access_token) {
    throw new Error(data.error_description || 'Could not refresh Google Drive token. Please reconnect.');
  }
  auth.access_token = data.access_token;
  auth.expires_at = Date.now() + (Number(data.expires_in) || 3600) * 1000;
  writeJsonSecure(authPath(savesDir), auth);
  return auth.access_token;
}

async function ensureAppFolder(token) {
  const q = encodeURIComponent(
    `name = '${FOLDER_NAME}' and mimeType = 'application/vnd.google-apps.folder' and trashed = false`
  );
  const searchRes = await fetch(`https://www.googleapis.com/drive/v3/files?q=${q}&fields=files(id,name)&spaces=drive`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  const searchJson = await searchRes.json();
  if (!searchRes.ok) {
    throw new Error(searchJson?.error?.message || 'Failed to query Google Drive folder.');
  }
  if (searchJson.files && searchJson.files.length > 0) {
    return searchJson.files[0].id;
  }

  const createRes = await fetch('https://www.googleapis.com/drive/v3/files?fields=id', {
    method: 'POST',
    headers: {
      Authorization: `Bearer ${token}`,
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({
      name: FOLDER_NAME,
      mimeType: 'application/vnd.google-apps.folder',
    }),
  });
  const created = await createRes.json();
  if (!createRes.ok || !created.id) {
    throw new Error(created?.error?.message || 'Failed to create OpenFootballManager folder on Google Drive.');
  }
  return created.id;
}

async function uploadSave(savesDir, { slotName, meta }) {
  const cleanSlot = sanitizeSlotName(slotName);
  const fileName = `${cleanSlot}.db`;
  const localPath = path.join(savesDir, fileName);
  if (!fs.existsSync(localPath)) {
    throw new Error(`Local save file ${fileName} not found before cloud upload.`);
  }
  const fileBuf = fs.readFileSync(localPath);
  const token = await ensureValidAccessToken(savesDir);
  const folderId = await ensureAppFolder(token);

  // Check if a file with this slot name already exists in the folder
  const q = encodeURIComponent(`name = '${fileName}' and '${folderId}' in parents and trashed = false`);
  const findRes = await fetch(`https://www.googleapis.com/drive/v3/files?q=${q}&fields=files(id)&spaces=drive`, {
    headers: { Authorization: `Bearer ${token}` },
  });
  const findJson = await findRes.json();
  const existingId = findJson?.files?.[0]?.id || null;

  const appProperties = {
    slot_name: cleanSlot,
    user_club_name: String(meta?.user_club_name || ''),
    season: String(meta?.season || ''),
    current_matchday: String(meta?.current_matchday || ''),
    current_date: String(meta?.current_date || ''),
  };
  const metadata = existingId
    ? { name: fileName, appProperties }
    : { name: fileName, parents: [folderId], appProperties };

  const boundary = `ofm_boundary_${crypto.randomBytes(8).toString('hex')}`;
  const part1 = Buffer.from(
    `--${boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n${JSON.stringify(metadata)}\r\n` +
      `--${boundary}\r\nContent-Type: application/octet-stream\r\n\r\n`,
    'utf8'
  );
  const part2 = Buffer.from(`\r\n--${boundary}--`, 'utf8');
  const body = Buffer.concat([part1, fileBuf, part2]);

  const uploadUrl = existingId
    ? `https://www.googleapis.com/upload/drive/v3/files/${encodeURIComponent(existingId)}?uploadType=multipart&fields=id,name,modifiedTime,size`
    : 'https://www.googleapis.com/upload/drive/v3/files?uploadType=multipart&fields=id,name,modifiedTime,size';

  const upRes = await fetch(uploadUrl, {
    method: existingId ? 'PATCH' : 'POST',
    headers: {
      Authorization: `Bearer ${token}`,
      'Content-Type': `multipart/related; boundary=${boundary}`,
    },
    body,
  });
  const upJson = await upRes.json();
  if (!upRes.ok || !upJson.id) {
    throw new Error(upJson?.error?.message || 'Google Drive upload failed.');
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
  const token = await ensureValidAccessToken(savesDir);
  const folderId = await ensureAppFolder(token);
  const q = encodeURIComponent(`'${folderId}' in parents and trashed = false`);
  const fields = encodeURIComponent('files(id,name,modifiedTime,size,appProperties)');
  const res = await fetch(
    `https://www.googleapis.com/drive/v3/files?q=${q}&orderBy=modifiedTime%20desc&fields=${fields}&spaces=drive`,
    { headers: { Authorization: `Bearer ${token}` } }
  );
  const data = await res.json();
  if (!res.ok) {
    throw new Error(data?.error?.message || 'Failed to list Google Drive saves.');
  }
  return (data.files || [])
    .filter((f) => typeof f.name === 'string' && f.name.endsWith('.db'))
    .map((f) => {
      const props = f.appProperties || {};
      const slot = props.slot_name || f.name.replace(/\.db$/i, '');
      return {
        id: f.id,
        slot_name: sanitizeSlotName(slot),
        name: f.name,
        user_club_name: props.user_club_name || slot,
        season: Number(props.season) || 2026,
        current_matchday: Number(props.current_matchday) || 1,
        current_date: props.current_date || '',
        modified_time: f.modifiedTime || '',
        size: Number(f.size || 0),
      };
    });
}

async function downloadSave(savesDir, { fileId, slotName }) {
  if (!fileId) throw new Error('Missing Google Drive file ID.');
  const cleanSlot = sanitizeSlotName(slotName);
  const token = await ensureValidAccessToken(savesDir);
  const res = await fetch(
    `https://www.googleapis.com/drive/v3/files/${encodeURIComponent(fileId)}?alt=media`,
    { headers: { Authorization: `Bearer ${token}` } }
  );
  if (!res.ok) {
    throw new Error(`Google Drive download failed (HTTP ${res.status}).`);
  }
  const buf = Buffer.from(await res.arrayBuffer());
  if (buf.length < 16 || buf.subarray(0, 15).toString('utf8') !== 'SQLite format 3') {
    throw new Error('Downloaded file is not a valid SQLite career database.');
  }
  fs.mkdirSync(savesDir, { recursive: true });
  const dest = path.join(savesDir, `${cleanSlot}.db`);
  if (fs.existsSync(dest)) {
    try {
      fs.copyFileSync(dest, `${dest}.bak1`);
    } catch {
      // ignore backup copy errors
    }
  }
  const tmp = `${dest}.tmp`;
  fs.writeFileSync(tmp, buf);
  fs.renameSync(tmp, dest);
  return { slot_name: cleanSlot, path: dest };
}

module.exports = {
  getStatus,
  saveConfig,
  connect,
  disconnect,
  uploadSave,
  listSaves,
  downloadSave,
};
