const { app, BrowserWindow, dialog, ipcMain, shell } = require('electron');
const { spawn } = require('child_process');
const path = require('path');
const fs = require('fs');
const http = require('http');
const gdrive = require('./gdrive.cjs');

const parsedPort = parseInt(process.env.OFM_BRIDGE_PORT || '47890', 10);
const BRIDGE_PORT =
  Number.isInteger(parsedPort) && parsedPort >= 1024 && parsedPort <= 65535 ? parsedPort : 47890;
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
let mainWindow = null;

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

function checkBridgeHealth() {
  return new Promise((resolve) => {
    const req = http.get(`http://127.0.0.1:${BRIDGE_PORT}/health`, (res) => {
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
    req.setTimeout(400, () => {
      req.destroy();
      resolve(false);
    });
  });
}

async function ensureBridgeRunning() {
  if (await checkBridgeHealth()) return true;

  const bin = findBridgeBinary();
  if (!bin) {
    console.error('Compiled Rust binary ofm-bridge not found. Run ./scripts/build.sh first.');
    return false;
  }

  const dataDir = getDataDir();
  const savesDir = getSavesDir();
  let spawnFailed = false;
  bridgeProcess = spawn(
    bin,
    [
      '--port',
      String(BRIDGE_PORT),
      '--data-dir',
      dataDir,
      '--saves-dir',
      savesDir,
    ],
    {
      cwd: savesDir,
      stdio: ['ignore', 'pipe', 'pipe'],
      // Keep Windows from opening a console window for the engine process.
      windowsHide: true,
    }
  );

  bridgeProcess.on('error', (err) => {
    spawnFailed = true;
    console.error(`[ofm-bridge spawn error] ${err.message}`);
  });
  bridgeProcess.on('exit', (code, signal) => {
    if (code !== 0 && signal !== 'SIGTERM') {
      console.error(`[ofm-bridge exited] code=${code} signal=${signal}`);
    }
    bridgeProcess = null;
  });

  bridgeProcess.stdout.on('data', (d) => process.stdout.write(`[ofm-bridge] ${d}`));
  bridgeProcess.stderr.on('data', (d) => process.stderr.write(`[ofm-bridge err] ${d}`));

  for (let i = 0; i < 50; i++) {
    if (spawnFailed) return false;
    if (await checkBridgeHealth()) return true;
    await new Promise((r) => setTimeout(r, 100));
  }
  return false;
}

async function createWindow() {
  const ready = await ensureBridgeRunning();
  if (!ready) {
    dialog.showErrorBox(
      'Open Football Manager — Engine Unavailable',
      `Could not start or reach the local Rust simulation engine (ofm-bridge) on 127.0.0.1:${BRIDGE_PORT}.\n\nRun ./scripts/build.sh or check whether another process is occupying port ${BRIDGE_PORT}.`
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

  if (process.env.OFM_DEV_URL) {
    const devUrl = new URL(process.env.OFM_DEV_URL);
    devUrl.searchParams.set('bridgePort', String(BRIDGE_PORT));
    await mainWindow.loadURL(devUrl.toString());
  } else {
    await mainWindow.loadFile(path.join(__dirname, '..', 'dist', 'index.html'), {
      query: { bridgePort: String(BRIDGE_PORT) },
    });
  }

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
      createWindow();
    }
  });

  app.on('window-all-closed', () => {
    killBridge();
    if (process.platform !== 'darwin') app.quit();
  });

  app.on('before-quit', () => {
    killBridge();
  });

  for (const sig of ['SIGINT', 'SIGTERM']) {
    process.on(sig, () => {
      killBridge();
      app.quit();
    });
  }
}
