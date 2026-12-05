const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('vibemc', Object.freeze({
  getEngineStatus: () => ipcRenderer.invoke('engine:status'),
  getToolchainStatus: () => ipcRenderer.invoke('toolchains:status'),
  repairToolchains: (operationId) => ipcRenderer.invoke('toolchains:repair', operationId),
  getAuthStatus: () => ipcRenderer.invoke('auth:status'),
  setApiBaseUrl: (url) => ipcRenderer.invoke('auth:set-api-url', url),
  startGitHubOAuth: () => ipcRenderer.invoke('auth:github:start'),
  pollGitHubOAuth: (flowId) => ipcRenderer.invoke('auth:github:poll', flowId),
  cancelGitHubOAuth: (flowId) => ipcRenderer.invoke('auth:github:cancel', flowId),
  logout: () => ipcRenderer.invoke('auth:logout'),
  generateWithAssistant: (projectId, request, configValues) =>
    ipcRenderer.invoke('assistant:generate', projectId, request, configValues),
  applyAssistantEdits: (projectId, edits) =>
    ipcRenderer.invoke('assistant:apply', projectId, edits),
  validateConfig: (config, operationId) => ipcRenderer.invoke('project:validate', config, operationId),
  generateProject: (config, configValues, operationId) =>
    ipcRenderer.invoke('project:generate', config, configValues, operationId),
  restoreProject: (projectId, directoryHint, configValues) =>
    ipcRenderer.invoke('project:restore', projectId, directoryHint, configValues),
  openProjectFolder: (projectId, directoryHint, configValues) =>
    ipcRenderer.invoke('project:open-folder', projectId, directoryHint, configValues),
  buildProject: (projectId, operationId) =>
    ipcRenderer.invoke('project:build', projectId, operationId),
  exportProject: (projectId, operationId) =>
    ipcRenderer.invoke('project:export', projectId, operationId),
  exportConfig: (configValues) => ipcRenderer.invoke('configuration:export', configValues),
  importConfig: () => ipcRenderer.invoke('configuration:import'),
  saveLogs: (contents) => ipcRenderer.invoke('logs:save', contents),
  cancelOperation: (operationId) => ipcRenderer.invoke('operation:cancel', operationId),
  onOperationOutput: (callback) => {
    const listener = (_event, payload) => callback(payload);
    ipcRenderer.on('operation:output', listener);
    return () => ipcRenderer.removeListener('operation:output', listener);
  },
}));
