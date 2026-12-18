const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('ofmCloud', {
  getStatus: () => ipcRenderer.invoke('ofm-cloud:status'),
  saveConfig: (cfg) => ipcRenderer.invoke('ofm-cloud:save-config', cfg),
  connect: () => ipcRenderer.invoke('ofm-cloud:connect'),
  disconnect: () => ipcRenderer.invoke('ofm-cloud:disconnect'),
  uploadSave: (payload) => ipcRenderer.invoke('ofm-cloud:upload-save', payload),
  listSaves: () => ipcRenderer.invoke('ofm-cloud:list-saves'),
  downloadSave: (payload) => ipcRenderer.invoke('ofm-cloud:download-save', payload),
});
