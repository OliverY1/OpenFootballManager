const { app, BrowserWindow } = require('electron');
const { spawn } = require('child_process');
const path = require('path');
const fs = require('fs');
const http = require('http');

const BRIDGE_PORT = parseInt(process.env.OFM_BRIDGE_PORT || '47890', 10);
const REPO_ROOT = path.resolve(__dirname, '..', '..');

let bridgeProcess = null;
let mainWindow = null;

function findBridgeBinary() {
  const ext = process.platform === 'win32' ? '.exe' : '';
  const candidates = [
    path.join(REPO_ROOT, 'target', 'release', `ofm-bridge${ext}`),
    path.join(REPO_ROOT, 'target', 'debug', `ofm-bridge${ext}`),
  ];
  for (const c of candidates) {
    if (fs.existsSync(c)) return c;
  }
  return null;
}

function checkBridgeHealth() {
  return new Promise((resolve) => {
    const req = http.get(`http://127.0.0.1:${BRIDGE_PORT}/health`, (res) => {
      resolve(res.statusCode === 200);
    });
    req.on('error', () => resolve(false));
    req.setTimeout(300, () => {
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

  bridgeProcess = spawn(
    bin,
    [
      '--port',
      String(BRIDGE_PORT),
      '--data-dir',
      path.join(REPO_ROOT, 'data'),
      '--saves-dir',
      path.join(REPO_ROOT, 'saves'),
    ],
    {
      cwd: REPO_ROOT,
      stdio: ['ignore', 'pipe', 'pipe'],
    }
  );

  bridgeProcess.stdout.on('data', (d) => process.stdout.write(`[ofm-bridge] ${d}`));
  bridgeProcess.stderr.on('data', (d) => process.stderr.write(`[ofm-bridge err] ${d}`));

  for (let i = 0; i < 40; i++) {
    if (await checkBridgeHealth()) return true;
    await new Promise((r) => setTimeout(r, 100));
  }
  return false;
}

async function createWindow() {
  await ensureBridgeRunning();

  mainWindow = new BrowserWindow({
    width: 1500,
    height: 920,
    minWidth: 1180,
    minHeight: 740,
    backgroundColor: '#090d16',
    title: 'Open Football Manager',
    autoHideMenuBar: true,
    webPreferences: {
      contextIsolation: true,
      nodeIntegration: false,
    },
  });

  if (process.env.OFM_DEV_URL) {
    await mainWindow.loadURL(process.env.OFM_DEV_URL);
  } else {
    await mainWindow.loadFile(path.join(__dirname, '..', 'dist', 'index.html'));
  }

  mainWindow.on('closed', () => {
    mainWindow = null;
  });
}

app.whenReady().then(createWindow);

app.on('window-all-closed', () => {
  if (bridgeProcess) {
    bridgeProcess.kill();
    bridgeProcess = null;
  }
  if (process.platform !== 'darwin') app.quit();
});

app.on('before-quit', () => {
  if (bridgeProcess) {
    bridgeProcess.kill();
    bridgeProcess = null;
  }
});
