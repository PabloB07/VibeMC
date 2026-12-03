const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('vibemc', Object.freeze({
  getEngineStatus: () => ipcRenderer.invoke('engine:status'),
  validateConfig: (config) => ipcRenderer.invoke('project:validate', config),
  generateProject: (config) => ipcRenderer.invoke('project:generate', config),
  buildProject: (projectId) => ipcRenderer.invoke('project:build', projectId),
  exportProject: (projectId) => ipcRenderer.invoke('project:export', projectId),
}));
