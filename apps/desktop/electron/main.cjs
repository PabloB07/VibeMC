const { app, BrowserWindow, dialog, ipcMain, Menu } = require('electron');
const { spawn } = require('node:child_process');
const { randomUUID } = require('node:crypto');
const fs = require('node:fs/promises');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { getToolchainEnvironment } = require('./toolchain-env.cjs');

const projects = new Map();
const projectRoot = path.resolve(__dirname, '../../../');
const maxConfigBytes = 1024 * 1024;
const maxOutputBytes = 1024 * 1024;
const buildTimeoutMs = 22 * 60 * 1000;

function getEnginePath() {
  if (process.env.VIBEMC_ENGINE_PATH) return process.env.VIBEMC_ENGINE_PATH;

  const executable = process.platform === 'win32' ? 'vibemc.exe' : 'vibemc';
  const bundled = path.join(process.resourcesPath, 'engine', executable);
  if (app.isPackaged) return bundled;
  return path.join(projectRoot, 'engine', 'rust', 'target', 'debug', executable);
}

function getAppIconPath() {
  const iconName = process.platform === 'win32' ? 'icon.ico' : 'icon.png';
  return app.isPackaged
    ? path.join(process.resourcesPath, `app-${iconName}`)
    : path.join(projectRoot, 'apps', 'desktop', 'build', iconName);
}

function runEngine(args, cwd = projectRoot, timeoutMs = buildTimeoutMs) {
  const executable = getEnginePath();
  return new Promise((resolve, reject) => {
    let child;
    try {
      child = spawn(executable, args, {
        cwd,
        shell: false,
        windowsHide: true,
        env: getToolchainEnvironment({
          platform: process.platform,
          isPackaged: app.isPackaged,
          resourcesPath: process.resourcesPath,
        }),
        stdio: ['ignore', 'pipe', 'pipe'],
      });
    } catch (error) {
      reject(new Error(`No se pudo iniciar el motor VibeMC: ${error.message}`));
      return;
    }

    let output = '';
    let outputBytes = 0;
    let timedOut = false;
    const appendOutput = (chunk) => {
      if (outputBytes >= maxOutputBytes) return;
      const remaining = maxOutputBytes - outputBytes;
      const bounded = chunk.subarray(0, remaining);
      output += bounded.toString('utf8');
      outputBytes += bounded.length;
    };

    child.stdout.on('data', appendOutput);
    child.stderr.on('data', appendOutput);

    const timeout = setTimeout(() => {
      timedOut = true;
      child.kill();
    }, timeoutMs);

    child.once('error', (error) => {
      clearTimeout(timeout);
      reject(new Error(`No se pudo iniciar el motor VibeMC: ${error.message}`));
    });

    child.once('close', (code) => {
      clearTimeout(timeout);
      if (timedOut) {
        reject(new Error(`El proceso del motor superó el límite de espera (${timeoutMs} ms).`));
        return;
      }
      if (outputBytes >= maxOutputBytes) {
        output += '\n[Salida truncada al alcanzar el límite de 1 MiB.]';
      }
      resolve({ ok: code === 0, exitCode: code, output });
    });
  });
}

function serializeConfig(config) {
  if (!config || typeof config !== 'object' || Array.isArray(config)) {
    throw new Error('La configuración del proyecto debe ser un objeto JSON.');
  }
  const serialized = JSON.stringify(config);
  if (Buffer.byteLength(serialized, 'utf8') > maxConfigBytes) {
    throw new Error('La configuración supera el límite de 1 MiB.');
  }
  return serialized;
}

async function removeDirectoryIfEmpty(directory) {
  try {
    await fs.rmdir(directory);
  } catch (error) {
    if (error.code !== 'ENOENT' && error.code !== 'ENOTEMPTY') throw error;
  }
}

async function withConfigFile(config, run) {
  const serialized = serializeConfig(config);
  const temporaryDirectory = await fs.mkdtemp(
    path.join(app.getPath('temp'), 'vibemc-config-'),
  );
  const configPath = path.join(temporaryDirectory, 'project.json');
  try {
    await fs.writeFile(configPath, serialized, { encoding: 'utf8', mode: 0o600 });
    return await run(configPath);
  } finally {
    await fs.rm(temporaryDirectory, { recursive: true, force: true });
  }
}

function getProject(projectId) {
  if (typeof projectId !== 'string' || !projects.has(projectId)) {
    throw new Error('El proyecto no está disponible en esta sesión de la aplicación.');
  }
  return projects.get(projectId);
}

ipcMain.handle('engine:status', async () => {
  try {
    const result = await runEngine(['--version'], projectRoot, 15_000);
    return result.ok
      ? { available: true, version: result.output.trim() }
      : { available: false, error: result.output || `El motor terminó con código ${result.exitCode}.` };
  } catch (error) {
    return {
      available: false,
      error: error instanceof Error ? error.message : String(error),
    };
  }
});

ipcMain.handle('project:validate', async (_event, config) =>
  withConfigFile(config, (configPath) => runEngine(['validate', configPath])),
);

ipcMain.handle('project:generate', async (_event, config) => {
  const artifact = config?.artifact;
  if (
    typeof artifact !== 'string' ||
    !/^[A-Za-z0-9][A-Za-z0-9._-]{0,99}$/.test(artifact) ||
    artifact === '.' ||
    artifact === '..' ||
    (process.platform === 'win32' && /^(con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\.|$)/i.test(artifact))
  ) {
    throw new Error('El identificador del artefacto no puede usarse como nombre de carpeta.');
  }

  const validation = await withConfigFile(config, (configPath) =>
    runEngine(['validate', configPath]),
  );
  if (!validation.ok) {
    return {
      ok: false,
      output: `No se generó el proyecto porque la validación falló.\n${validation.output}`,
    };
  }

  const selection = await dialog.showOpenDialog({
    title: 'Elige dónde guardar el proyecto generado',
    properties: ['openDirectory', 'createDirectory'],
  });
  if (selection.canceled || selection.filePaths.length === 0) {
    return { cancelled: true };
  }

  const outputDirectory = path.join(selection.filePaths[0], artifact);
  try {
    await fs.mkdir(outputDirectory);
  } catch (error) {
    if (error.code === 'EEXIST') {
      throw new Error(`La carpeta "${outputDirectory}" ya existe. Elige otra ubicación para evitar sobrescribir archivos.`);
    }
    throw error;
  }

  let result;
  try {
    result = await withConfigFile(config, (configPath) =>
      runEngine(['generate', configPath, '--out', outputDirectory]),
    );
  } catch (error) {
    await removeDirectoryIfEmpty(outputDirectory);
    throw error;
  }
  if (!result.ok) {
    await removeDirectoryIfEmpty(outputDirectory);
    return { ...result, projectDirectory: outputDirectory };
  }

  const projectId = randomUUID();
  projects.set(projectId, outputDirectory);
  return { ...result, projectId, projectDirectory: outputDirectory };
});

ipcMain.handle('project:build', async (_event, projectId) => {
  const projectDirectory = getProject(projectId);
  return runEngine(['build', projectDirectory], projectDirectory);
});

ipcMain.handle('project:export', async (_event, projectId) => {
  const projectDirectory = getProject(projectId);
  const selection = await dialog.showSaveDialog({
    title: 'Exportar proyecto como ZIP',
    defaultPath: path.join(path.dirname(projectDirectory), `${path.basename(projectDirectory)}.zip`),
    filters: [{ name: 'Archivo ZIP', extensions: ['zip'] }],
  });
  if (selection.canceled || !selection.filePath) return { cancelled: true };

  return runEngine(
    ['export', projectDirectory, '--out', selection.filePath],
    projectDirectory,
  );
});

function createWindow() {
  const window = new BrowserWindow({
    width: 1180,
    height: 820,
    minWidth: 760,
    minHeight: 640,
    backgroundColor: '#0b1117',
    icon: getAppIconPath(),
    title: 'VibeMC',
    webPreferences: {
      preload: path.join(__dirname, 'preload.cjs'),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: true,
    },
  });

  window.webContents.setWindowOpenHandler(() => ({ action: 'deny' }));
  window.webContents.on('will-navigate', (event, url) => {
    const devUrl = process.env.VITE_DEV_SERVER_URL || 'http://127.0.0.1:5173';
    let allowed = url === pathToFileURL(path.resolve(__dirname, '../dist/index.html')).href;
    if (!app.isPackaged) {
      try {
        allowed = new URL(url).origin === new URL(devUrl).origin;
      } catch {
        allowed = false;
      }
    }
    if (!allowed) event.preventDefault();
  });

  if (app.isPackaged) {
    window.loadFile(path.join(__dirname, '../dist/index.html'));
  } else {
    window.loadURL(process.env.VITE_DEV_SERVER_URL || 'http://127.0.0.1:5173');
  }
}

app.whenReady().then(() => {
  if (process.platform === 'win32') Menu.setApplicationMenu(null);
  createWindow();
  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) createWindow();
  });
});

app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') app.quit();
});
