const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('ofmCloud', {
  getPrefs: () => ipcRenderer.invoke('ofm-prefs:get'),
  savePrefs: (prefs) => ipcRenderer.invoke('ofm-prefs:save', prefs),
  getStatus: () => ipcRenderer.invoke('ofm-cloud:status'),
  saveConfig: (cfg) => ipcRenderer.invoke('ofm-cloud:save-config', cfg),
  connect: () => ipcRenderer.invoke('ofm-cloud:connect'),
  cancelConnect: () => ipcRenderer.invoke('ofm-cloud:cancel-connect'),
  disconnect: () => ipcRenderer.invoke('ofm-cloud:disconnect'),
  chooseFolder: () => ipcRenderer.invoke('ofm-cloud:choose-folder'),
  useDetectedFolder: (folderPath) => ipcRenderer.invoke('ofm-cloud:use-folder', folderPath),
  clearConfig: () => ipcRenderer.invoke('ofm-cloud:clear-config'),
  openCloudConsole: (page) => ipcRenderer.invoke('ofm-cloud:open-console', page),
  uploadSave: (payload) => ipcRenderer.invoke('ofm-cloud:upload-save', payload),
  listSaves: () => ipcRenderer.invoke('ofm-cloud:list-saves'),
  downloadSave: (payload) => ipcRenderer.invoke('ofm-cloud:download-save', payload),
});

contextBridge.exposeInMainWorld('ofmBridge', {
  setCareerState: (state) => ipcRenderer.invoke('ofm-bridge:set-career-state', state),
  getConnection: () => ipcRenderer.invoke('ofm-bridge:get-connection'),
  onEngineRestarted: (callback) => {
    const handler = (_event, info) => callback(info);
    ipcRenderer.on('ofm-bridge:restarted', handler);
    return () => ipcRenderer.removeListener('ofm-bridge:restarted', handler);
  },
});
