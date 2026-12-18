const { app, BrowserWindow, dialog, ipcMain, shell } = require('electron');
const { spawn } = require('child_process');
const crypto = require('crypto');
const path = require('path');
const fs = require('fs');
const http = require('http');
const gdrive = require('./gdrive.cjs');

const envPortRaw = process.env.OFM_BRIDGE_PORT ? parseInt(process.env.OFM_BRIDGE_PORT, 10) : NaN;
// Default to port 0 (OS-assigned ephemeral port) so we never collide with or reuse a foreign process.
// Honor explicit OFM_BRIDGE_PORT when provided (e.g., dev scripts or CI smoke tests).
const REQUESTED_BRIDGE_PORT =
  Number.isInteger(envPortRaw) && envPortRaw >= 1024 && envPortRaw <= 65535 ? envPortRaw : 0;
const DEV_REPO_ROOT = path.resolve(__dirname, '..', '..');

app.setName('Open Football Manager');

function getDataDir() {
  return app.isPackaged ? path.join(process.resourcesPath, 'data') : path.join(DEV_REPO_ROOT, 'data');
}

function getSavesDir() {
  const dir = app.isPackaged ? path.join(app.getPath('userData'), 'saves') : path.join(DEV_REPO_ROOT, 'saves');
  fs.mkdirSync(dir, { recursive: true });
  return dir;
}

let bridgeProcess = null;
let bridgePort = null;
let bridgeToken = null;
let mainWindow = null;
let isShuttingDown = false;
let quitSaveComplete = false;
let restartDialogOpen = false;
let activeSlotName = null;
let activeInMatch = false;

function killBridge() {
  if (bridgeProcess && !bridgeProcess.killed) {
    try {
      bridgeProcess.kill();
    } catch {
      // ignore if process already exited
    }
  }
  bridgeProcess = null;
}

function findBridgeBinary() {
  const ext = process.platform === 'win32' ? '.exe' : '';
  const candidates = app.isPackaged
    ? [
        path.join(process.resourcesPath, 'bin', `ofm-bridge${ext}`),
        path.join(process.resourcesPath, `ofm-bridge${ext}`),
      ]
    : [
        path.join(DEV_REPO_ROOT, 'target', 'release', `ofm-bridge${ext}`),
        path.join(DEV_REPO_ROOT, 'target', 'debug', `ofm-bridge${ext}`),
      ];
  for (const c of candidates) {
    if (fs.existsSync(c)) return c;
  }
  return null;
}

function checkBridgeHealth(port) {
  return new Promise((resolve) => {
    if (!port) {
      resolve(false);
      return;
    }
    const req = http.get(`http://127.0.0.1:${port}/health`, (res) => {
      if (res.statusCode !== 200) {
        res.resume();
        resolve(false);
        return;
      }
      let raw = '';
      res.setEncoding('utf8');
      res.on('data', (chunk) => {
        raw += chunk;
      });
      res.on('end', () => {
        try {
          const parsed = JSON.parse(raw);
          resolve(parsed && parsed.status === 'ok');
        } catch {
          resolve(false);
        }
      });
    });
    req.on('error', () => resolve(false));
    req.setTimeout(500, () => {
      req.destroy();
      resolve(false);
    });
  });
}

/** Sends an authenticated JSON-RPC call directly to our supervised ofm-bridge process. */
function bridgeRpcFromMain(method, params = {}, timeoutMs = 2500) {
  return new Promise((resolve) => {
    if (!bridgePort || !bridgeProcess || bridgeProcess.killed) {
      resolve(false);
      return;
    }
    const payload = JSON.stringify({ id: 999999, method, params });
    const headers = {
      'Content-Type': 'application/json',
      'Content-Length': Buffer.byteLength(payload),
    };
    if (bridgeToken) {
      headers['X-OFM-Token'] = bridgeToken;
    }
    const req = http.request(
      {
        hostname: '127.0.0.1',
        port: bridgePort,
        path: '/rpc',
        method: 'POST',
        headers,
      },
      (res) => {
        res.resume();
        resolve(res.statusCode === 200);
      }
    );
    req.on('error', () => resolve(false));
    req.setTimeout(timeoutMs, () => {
      req.destroy();
      resolve(false);
    });
    req.write(payload);
    req.end();
  });
}

async function saveActiveCareerBeforeExit() {
  if (!activeSlotName || !bridgePort || !bridgeProcess || bridgeProcess.killed) {
    return;
  }
  await bridgeRpcFromMain('save_career', { slot_name: activeSlotName }, 2500);
}

/**
 * Always spawns a fresh, private `ofm-bridge` instance owned by this Electron process
 * with a unique 256-bit launch token and OS-assigned ephemeral port (unless OFM_BRIDGE_PORT is set).
 */
async function startOwnedBridge() {
  killBridge();
  const bin = findBridgeBinary();
  if (!bin) {
    console.error('Compiled Rust binary ofm-bridge not found. Run ./scripts/build.sh first.');
    return false;
  }

  const dataDir = getDataDir();
  const savesDir = getSavesDir();
  const freshToken = crypto.randomBytes(32).toString('hex');
  bridgeToken = freshToken;
  bridgePort = null;

  let spawnFailed = false;
  let stdoutBuf = '';
  let resolveReadyPort = null;
  const readyPortPromise = new Promise((resolve) => {
    resolveReadyPort = resolve;
  });

  const child = spawn(
    bin,
    [
      '--port',
      String(REQUESTED_BRIDGE_PORT),
      '--data-dir',
      dataDir,
      '--saves-dir',
      savesDir,
    ],
    {
      cwd: savesDir,
      env: {
        ...process.env,
        OFM_BRIDGE_TOKEN: freshToken,
      },
      stdio: ['ignore', 'pipe', 'pipe'],
      // Keep Windows from opening a console window for the engine process.
      windowsHide: true,
    }
  );
  bridgeProcess = child;

  child.on('error', (err) => {
    spawnFailed = true;
    console.error(`[ofm-bridge spawn error] ${err.message}`);
    if (resolveReadyPort) {
      resolveReadyPort(null);
      resolveReadyPort = null;
    }
  });

  child.stdout.on('data', (d) => {
    const text = d.toString();
    process.stdout.write(`[ofm-bridge] ${text}`);
    if (resolveReadyPort) {
      stdoutBuf += text;
      const m = stdoutBuf.match(/OFM_BRIDGE_READY\s+port=(\d+)/);
      if (m) {
        const parsed = parseInt(m[1], 10);
        resolveReadyPort(Number.isInteger(parsed) && parsed > 0 ? parsed : null);
        resolveReadyPort = null;
      }
    }
  });

  child.stderr.on('data', (d) => process.stderr.write(`[ofm-bridge err] ${d}`));

  child.on('exit', (code, signal) => {
    if (resolveReadyPort) {
      resolveReadyPort(null);
      resolveReadyPort = null;
    }
    if (bridgeProcess !== child) {
      return; // stale process from an earlier restart
    }
    bridgeProcess = null;
    if (isShuttingDown) {
      return;
    }
    console.error(`[ofm-bridge unexpected exit] code=${code} signal=${signal}`);
    handleUnexpectedBridgeExit();
  });

  const timeoutPromise = new Promise((resolve) => setTimeout(() => resolve(null), 5000));
  const detectedPort = await Promise.race([readyPortPromise, timeoutPromise]);
  if (spawnFailed || !detectedPort) {
    killBridge();
    return false;
  }

  bridgePort = detectedPort;
  for (let i = 0; i < 30; i++) {
    if (spawnFailed || bridgeProcess !== child) return false;
    if (await checkBridgeHealth(bridgePort)) return true;
    await new Promise((r) => setTimeout(r, 100));
  }
  return false;
}

async function handleUnexpectedBridgeExit() {
  if (isShuttingDown || restartDialogOpen || !mainWindow || mainWindow.isDestroyed()) {
    return;
  }
  restartDialogOpen = true;
  try {
    const detail = activeSlotName
      ? `Your last autosave ("${activeSlotName}") is safe. Would you like to restart the engine and reload your career?`
      : 'Would you like to restart the simulation engine?';
    const { response } = await dialog.showMessageBox(mainWindow, {
      type: 'warning',
      title: 'Open Football Manager — Engine Stopped',
      message: 'The game engine stopped unexpectedly.',
      detail,
      buttons: ['Restart Engine', 'Quit'],
      defaultId: 0,
      cancelId: 1,
    });
    if (response === 0) {
      const ok = await startOwnedBridge();
      if (ok && mainWindow && !mainWindow.isDestroyed()) {
        mainWindow.webContents.send('ofm-bridge:restarted', {
          port: bridgePort,
          token: bridgeToken,
          slotName: activeSlotName,
        });
      } else {
        dialog.showErrorBox(
          'Open Football Manager — Restart Failed',
          'Could not restart the local Rust simulation engine (ofm-bridge).'
        );
        isShuttingDown = true;
        quitSaveComplete = true;
        app.quit();
      }
    } else {
      isShuttingDown = true;
      quitSaveComplete = true;
      app.quit();
    }
  } finally {
    restartDialogOpen = false;
  }
}

async function createWindow() {
  const ready = await startOwnedBridge();
  if (!ready) {
    dialog.showErrorBox(
      'Open Football Manager — Engine Unavailable',
      'Could not start the local Rust simulation engine (ofm-bridge).\n\nRun ./scripts/build.sh if running from source, or reinstall the application.'
    );
  }

  mainWindow = new BrowserWindow({
    width: 1500,
    height: 920,
    minWidth: 1180,
    minHeight: 740,
    backgroundColor: '#0e1014',
    title: 'Open Football Manager',
    icon: path.join(__dirname, 'icon.png'),
    autoHideMenuBar: true,
    webPreferences: {
      contextIsolation: true,
      nodeIntegration: false,
      preload: path.join(__dirname, 'preload.cjs'),
    },
  });

  const query = {
    bridgePort: String(bridgePort || 47890),
    bridgeToken: bridgeToken || '',
  };

  if (process.env.OFM_DEV_URL) {
    const devUrl = new URL(process.env.OFM_DEV_URL);
    devUrl.searchParams.set('bridgePort', query.bridgePort);
    devUrl.searchParams.set('bridgeToken', query.bridgeToken);
    await mainWindow.loadURL(devUrl.toString());
  } else {
    await mainWindow.loadFile(path.join(__dirname, '..', 'dist', 'index.html'), { query });
  }

  // P2: Save active career cleanly before closing the window
  mainWindow.on('close', (e) => {
    if (quitSaveComplete) return;
    e.preventDefault();
    isShuttingDown = true;
    saveActiveCareerBeforeExit()
      .catch(() => {})
      .finally(() => {
        quitSaveComplete = true;
        killBridge();
        if (mainWindow && !mainWindow.isDestroyed()) {
          mainWindow.destroy();
        }
        if (process.platform !== 'darwin') {
          app.quit();
        }
      });
  });

  mainWindow.on('closed', () => {
    mainWindow = null;
  });
}

const gotSingleLock = app.requestSingleInstanceLock();
if (!gotSingleLock) {
  app.quit();
} else {
  app.on('second-instance', () => {
    if (mainWindow) {
      if (mainWindow.isMinimized()) mainWindow.restore();
      mainWindow.focus();
    }
  });

  app.whenReady().then(() => {
    const savesDir = getSavesDir();
    const focusMainWindow = () => {
      if (mainWindow && !mainWindow.isDestroyed()) {
        if (mainWindow.isMinimized()) mainWindow.restore();
        mainWindow.show();
        mainWindow.focus();
      }
    };

    ipcMain.handle('ofm-bridge:set-career-state', (_ev, payload) => {
      const p = payload || {};
      activeSlotName = typeof p.slotName === 'string' && p.slotName.trim() ? p.slotName.trim() : null;
      activeInMatch = Boolean(p.inMatch);
      return { ok: true, inMatch: activeInMatch };
    });
    ipcMain.handle('ofm-bridge:get-connection', () => ({
      port: bridgePort,
      token: bridgeToken,
    }));

    ipcMain.handle('ofm-prefs:get', () => gdrive.getPrefs(savesDir));
    ipcMain.handle('ofm-prefs:save', (_ev, prefs) => gdrive.savePrefs(savesDir, prefs || {}));
    ipcMain.handle('ofm-cloud:status', () => gdrive.getStatus(savesDir));
    ipcMain.handle('ofm-cloud:save-config', (_ev, cfg) => gdrive.saveConfig(savesDir, cfg || {}));
    ipcMain.handle('ofm-cloud:connect', () =>
      gdrive.connect(savesDir, (url) => shell.openExternal(url), focusMainWindow)
    );
    ipcMain.handle('ofm-cloud:cancel-connect', () => gdrive.cancelConnect());
    ipcMain.handle('ofm-cloud:disconnect', () => gdrive.disconnect(savesDir));
    ipcMain.handle('ofm-cloud:choose-folder', async () => {
      const res = await dialog.showOpenDialog(mainWindow || undefined, {
        title: 'Select Your Google Drive Synced Folder',
        properties: ['openDirectory', 'createDirectory'],
      });
      if (res.canceled || !res.filePaths || res.filePaths.length === 0) {
        return { cancelled: true, status: gdrive.getStatus(savesDir) };
      }
      return { cancelled: false, status: gdrive.setFolderPath(savesDir, res.filePaths[0]) };
    });
    ipcMain.handle('ofm-cloud:use-folder', (_ev, folderPath) => gdrive.setFolderPath(savesDir, folderPath));
    ipcMain.handle('ofm-cloud:clear-config', () => gdrive.clearConfig(savesDir));
    const consolePages = {
      credentials: 'https://console.cloud.google.com/apis/credentials',
      'drive-api': 'https://console.cloud.google.com/apis/library/drive.googleapis.com',
      audience: 'https://console.cloud.google.com/auth/audience',
    };
    ipcMain.handle('ofm-cloud:open-console', (_ev, page) =>
      shell.openExternal(consolePages[page] || consolePages.credentials)
    );
    ipcMain.handle('ofm-cloud:upload-save', (_ev, payload) => gdrive.uploadSave(savesDir, payload || {}));
    ipcMain.handle('ofm-cloud:list-saves', () => gdrive.listSaves(savesDir));
    ipcMain.handle('ofm-cloud:download-save', (_ev, payload) => gdrive.downloadSave(savesDir, payload || {}));
    return createWindow();
  });

  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) {
      isShuttingDown = false;
      quitSaveComplete = false;
      createWindow();
    }
  });

  app.on('window-all-closed', () => {
    isShuttingDown = true;
    killBridge();
    if (process.platform !== 'darwin') app.quit();
  });

  app.on('before-quit', (e) => {
    if (quitSaveComplete) {
      isShuttingDown = true;
      killBridge();
      return;
    }
    e.preventDefault();
    isShuttingDown = true;
    saveActiveCareerBeforeExit()
      .catch(() => {})
      .finally(() => {
        quitSaveComplete = true;
        killBridge();
        app.quit();
      });
  });

  for (const sig of ['SIGINT', 'SIGTERM']) {
    process.on(sig, () => {
      isShuttingDown = true;
      quitSaveComplete = true;
      killBridge();
      app.quit();
    });
  }
}
