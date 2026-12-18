// Writes electron/gdrive-client.json from OFM_GDRIVE_CLIENT_ID and
// OFM_GDRIVE_CLIENT_SECRET so packaged builds can offer one-click
// "Sign in with Google" without each player creating a Google Cloud key.
// Google treats a Desktop app client secret as non-confidential, but the
// file is still gitignored and only generated at build time.
const fs = require('fs');
const path = require('path');

const out = path.join(__dirname, '..', 'electron', 'gdrive-client.json');
const clientId = (process.env.OFM_GDRIVE_CLIENT_ID || '').trim();
const clientSecret = (process.env.OFM_GDRIVE_CLIENT_SECRET || '').trim();

if (!clientId && !clientSecret) {
  if (fs.existsSync(out)) {
    console.log('[gdrive-client] Using existing electron/gdrive-client.json');
  } else {
    console.log('[gdrive-client] No OFM_GDRIVE_CLIENT_ID set: players will enter their own Google key.');
  }
  process.exit(0);
}
if (!clientId.endsWith('.apps.googleusercontent.com') || !clientSecret) {
  console.error('[gdrive-client] OFM_GDRIVE_CLIENT_ID must end with .apps.googleusercontent.com and OFM_GDRIVE_CLIENT_SECRET must be set.');
  process.exit(1);
}
fs.writeFileSync(out, JSON.stringify({ clientId, clientSecret }, null, 2) + '\n', { mode: 0o600 });
console.log('[gdrive-client] Bundled Google OAuth client written to electron/gdrive-client.json');
