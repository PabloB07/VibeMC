const {
  app,
  BrowserWindow,
  dialog,
  ipcMain,
  Menu,
  safeStorage,
  shell,
} = require('electron');
const { spawn } = require('node:child_process');
const { randomUUID } = require('node:crypto');
const fs = require('node:fs/promises');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const {
  isGeneratedProject,
  loadProjectRegistry,
  readProjectMetadata,
  saveProjectRegistry,
  writeProjectMetadata,
} = require('./project-registry.cjs');
const { getToolchainEnvironment } = require('./toolchain-env.cjs');
const {
  formatApiConnectionError,
  isAllowedAssistantPath,
  normalizeApiBaseUrl,
  validateAssistantEdits,
} = require('./api-security.cjs');

const projects = new Map();
const activeProcesses = new Map();
const cancelledOperations = new Set();
const projectRoot = path.resolve(__dirname, '../../../');
const maxConfigBytes = 1024 * 1024;
const maxOutputBytes = 1024 * 1024;
const buildTimeoutMs = 22 * 60 * 1000;
let projectRegistryPath;
let desktopSettingsPath;
let encryptedSessionPath;
let apiBaseUrl = 'http://127.0.0.1:8080';
let apiSessionToken = null;
let authenticatedUser = null;
const authFlows = new Map();
const maxAssistantContextBytes = 128 * 1024;
const maxAssistantFileBytes = 24 * 1024;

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

function getChildEnvironment() {
  return getToolchainEnvironment({
    platform: process.platform,
    isPackaged: app.isPackaged,
    resourcesPath: process.resourcesPath,
    toolsPath: app.getPath('userData'),
  });
}

function commandInvocation(program, args) {
  if (process.platform !== 'win32' || !/\.(bat|cmd)$/i.test(program)) {
    return { program, args, windowsVerbatimArguments: false };
  }
  const command = `call "${program}" ${args.map((argument) => `"${argument}"`).join(' ')}`;
  return {
    program: process.env.ComSpec || 'cmd.exe',
    args: ['/D', '/S', '/C', command],
    windowsVerbatimArguments: true,
  };
}

function sendOperationOutput(operationId, stream, chunk) {
  if (!operationId) return;
  for (const window of BrowserWindow.getAllWindows()) {
    if (!window.isDestroyed()) {
      window.webContents.send('operation:output', {
        operationId,
        stream,
        text: chunk.toString('utf8'),
      });
    }
  }
}

function terminateProcessTree(child) {
  if (!child?.pid || child.exitCode !== null) return Promise.resolve();
  if (process.platform !== 'win32') {
    child.kill('SIGTERM');
    return Promise.resolve();
  }

  return new Promise((resolve) => {
    const killer = spawn('taskkill.exe', ['/PID', String(child.pid), '/T', '/F'], {
      windowsHide: true,
      stdio: 'ignore',
    });
    killer.once('error', () => {
      child.kill();
      resolve();
    });
    killer.once('close', (code) => {
      if (code !== 0) child.kill();
      resolve();
    });
  });
}

function runProcess(program, args, {
  cwd = projectRoot,
  timeoutMs = buildTimeoutMs,
  operationId,
  env = getChildEnvironment(),
} = {}) {
  return new Promise((resolve, reject) => {
    let child;
    const invocation = commandInvocation(program, args);
    try {
      child = spawn(invocation.program, invocation.args, {
        cwd,
        shell: false,
        windowsHide: true,
        windowsVerbatimArguments: invocation.windowsVerbatimArguments,
        env,
        stdio: ['ignore', 'pipe', 'pipe'],
      });
    } catch (error) {
      reject(new Error(`No se pudo iniciar ${program}: ${error.message}`));
      return;
    }

    let output = '';
    let outputBytes = 0;
    let timedOut = false;
    const appendOutput = (stream, chunk) => {
      if (outputBytes >= maxOutputBytes) return;
      const remaining = maxOutputBytes - outputBytes;
      const bounded = chunk.subarray(0, remaining);
      output += bounded.toString('utf8');
      outputBytes += bounded.length;
      sendOperationOutput(operationId, stream, bounded);
    };

    child.stdout.on('data', (chunk) => appendOutput('stdout', chunk));
    child.stderr.on('data', (chunk) => appendOutput('stderr', chunk));
    if (operationId) activeProcesses.set(operationId, child);

    const timeout = setTimeout(() => {
      timedOut = true;
      terminateProcessTree(child);
    }, timeoutMs);

    child.once('error', (error) => {
      clearTimeout(timeout);
      if (operationId) activeProcesses.delete(operationId);
      reject(new Error(`No se pudo iniciar ${program}: ${error.message}`));
    });

    child.once('close', (code) => {
      clearTimeout(timeout);
      if (operationId) activeProcesses.delete(operationId);
      if (timedOut) {
        reject(new Error(`El proceso del motor superó el límite de espera (${timeoutMs} ms).`));
        return;
      }
      if (cancelledOperations.delete(operationId)) {
        resolve({ ok: false, exitCode: code, output, cancelled: true });
        return;
      }
      if (outputBytes >= maxOutputBytes) {
        output += '\n[Salida truncada al alcanzar el límite de 1 MiB.]';
      }
      resolve({ ok: code === 0, exitCode: code, output });
    });
  });
}

function runEngine(args, cwd = projectRoot, timeoutMs = buildTimeoutMs, operationId) {
  return runProcess(getEnginePath(), args, { cwd, timeoutMs, operationId });
}

async function persistProjects() {
  if (!projectRegistryPath) throw new Error('El historial de proyectos aún no está inicializado.');
  await saveProjectRegistry(projectRegistryPath, projects);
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
    throw new Error('El proyecto no está registrado. Vuelve a abrirlo desde el historial.');
  }
  return projects.get(projectId);
}

function validateProjectId(projectId) {
  if (typeof projectId !== 'string' || !/^[0-9a-f-]{36}$/i.test(projectId)) {
    throw new Error('El identificador del proyecto no es válido.');
  }
}

async function writeAtomicFile(filePath, contents, mode = 0o600) {
  await fs.mkdir(path.dirname(filePath), { recursive: true });
  const temporaryPath = `${filePath}.${randomUUID()}.tmp`;
  try {
    await fs.writeFile(temporaryPath, contents, { encoding: 'utf8', mode, flag: 'wx' });
    await fs.rename(temporaryPath, filePath);
  } catch (error) {
    try {
      await fs.rm(temporaryPath, { force: true });
    } catch (cleanupError) {
      throw new Error(`${error.message}; tampoco se pudo limpiar el archivo temporal: ${cleanupError.message}`);
    }
    throw error;
  }
}

async function loadDesktopAuthState() {
  desktopSettingsPath = path.join(app.getPath('userData'), 'settings.json');
  encryptedSessionPath = path.join(app.getPath('userData'), 'session.enc');
  apiBaseUrl = normalizeApiBaseUrl(process.env.VIBEMC_API_URL || apiBaseUrl);
  try {
    const settings = JSON.parse(await fs.readFile(desktopSettingsPath, 'utf8'));
    if (typeof settings.apiBaseUrl === 'string') {
      apiBaseUrl = normalizeApiBaseUrl(settings.apiBaseUrl);
    }
  } catch (error) {
    if (error.code !== 'ENOENT') {
      throw new Error(`No se pudo leer la configuración de VibeMC: ${error.message}`);
    }
  }

  try {
    const encryptedSession = JSON.parse(await fs.readFile(encryptedSessionPath, 'utf8'));
    if (typeof encryptedSession.token !== 'string' || !safeStorage.isEncryptionAvailable()) {
      throw new Error('No se puede descifrar la sesión guardada en este equipo.');
    }
    apiSessionToken = safeStorage.decryptString(Buffer.from(encryptedSession.token, 'base64'));
    if (!/^[0-9a-f]{32}$/i.test(apiSessionToken)) {
      throw new Error('La sesión guardada de VibeMC no tiene un formato válido.');
    }
  } catch (error) {
    if (error.code === 'ENOENT') return;
    apiSessionToken = null;
    await fs.rm(encryptedSessionPath, { force: true });
    throw new Error(`Se descartó la sesión local porque no pudo recuperarse: ${error.message}`);
  }
}

async function persistApiSession(token) {
  apiSessionToken = token;
  authenticatedUser = null;
  if (!safeStorage.isEncryptionAvailable()) return false;
  const encryptedToken = safeStorage.encryptString(token).toString('base64');
  await writeAtomicFile(encryptedSessionPath, JSON.stringify({ token: encryptedToken }));
  return true;
}

async function clearApiSession() {
  apiSessionToken = null;
  authenticatedUser = null;
  if (encryptedSessionPath) await fs.rm(encryptedSessionPath, { force: true });
}

async function requestApi(endpoint, {
  method = 'GET',
  body,
  token = apiSessionToken,
  timeoutMs = 90_000,
} = {}) {
  let response;
  try {
    response = await fetch(`${apiBaseUrl}${endpoint}`, {
      method,
      headers: {
        Accept: 'application/json',
        ...(body === undefined ? {} : { 'Content-Type': 'application/json' }),
        ...(token ? { Authorization: `Bearer ${token}` } : {}),
      },
      ...(body === undefined ? {} : { body: JSON.stringify(body) }),
      signal: AbortSignal.timeout(timeoutMs),
    });
  } catch (error) {
    throw new Error(formatApiConnectionError(
      apiBaseUrl,
      error instanceof Error ? error : new Error(String(error)),
    ), { cause: error });
  }
  const contents = await response.text();
  let payload = null;
  if (contents) {
    try {
      payload = JSON.parse(contents);
    } catch {
      if (response.ok) throw new Error('La API de VibeMC devolvió una respuesta ilegible.');
    }
  }
  if (!response.ok) {
    throw new Error(payload?.error || `La API de VibeMC respondió con HTTP ${response.status}.`);
  }
  return payload;
}

async function getApiUserStatus() {
  if (!apiSessionToken) return { apiBaseUrl, user: null, error: '' };
  try {
    const response = await requestApi('/api/v1/auth/me');
    authenticatedUser = response.user;
    return { apiBaseUrl, user: authenticatedUser, error: '' };
  } catch (error) {
    if (/HTTP 401/.test(error.message) || /sesión.*válida|inicia sesión/i.test(error.message)) {
      await clearApiSession();
      return { apiBaseUrl, user: null, error: '' };
    }
    return {
      apiBaseUrl,
      user: authenticatedUser,
      error: error instanceof Error ? error.message : String(error),
    };
  }
}

async function collectAssistantProjectFiles(projectDirectory) {
  const files = [];
  let totalBytes = 0;
  async function visit(relativeDirectory, includeFile) {
    const directory = path.join(projectDirectory, relativeDirectory);
    let entries;
    try {
      entries = await fs.readdir(directory, { withFileTypes: true });
    } catch (error) {
      if (error.code === 'ENOENT') return;
      throw error;
    }
    for (const entry of entries.sort((left, right) => left.name.localeCompare(right.name))) {
      const childPath = path.join(directory, entry.name);
      const childStat = await fs.lstat(childPath);
      if (childStat.isSymbolicLink()) {
        throw new Error(`No se enviará código a través de un enlace simbólico: ${relativeDirectory}/${entry.name}`);
      }
      const relativePath = `${relativeDirectory}/${entry.name}`.replace(/\\/g, '/');
      if (childStat.isDirectory()) {
        await visit(relativePath, includeFile);
        continue;
      }
      if (!childStat.isFile() || !includeFile(relativePath)) continue;
      if (childStat.size > maxAssistantFileBytes || files.length >= 48) {
        throw new Error('El contexto del proyecto supera los límites del asistente (48 archivos y 24 KiB por archivo).');
      }
      const content = await fs.readFile(childPath, 'utf8');
      totalBytes += Buffer.byteLength(content, 'utf8');
      if (totalBytes > maxAssistantContextBytes) {
        throw new Error('El código fuente supera el límite de contexto del asistente (128 KiB).');
      }
      files.push({ path: relativePath, content });
    }
  }

  for (const sourceRoot of [
    'src/main/java',
    'modules/api/src/main/java',
    'modules/plugin/src/main/java',
  ]) {
    await visit(sourceRoot, (relativePath) => relativePath.endsWith('.java'));
  }
  for (const resourcesRoot of [
    'src/main/resources',
    'modules/plugin/src/main/resources',
  ]) {
    await visit(resourcesRoot, (relativePath) => relativePath.endsWith('/plugin.yml'));
  }
  if (files.length === 0) throw new Error('El proyecto no contiene fuentes Java para enviar al asistente.');
  return files;
}

async function ensureAssistantParent(projectDirectory, relativePath) {
  const root = await fs.realpath(projectDirectory);
  const parts = relativePath.split('/');
  let directory = root;
  for (const part of parts.slice(0, -1)) {
    directory = path.join(directory, part);
    try {
      const stat = await fs.lstat(directory);
      if (!stat.isDirectory() || stat.isSymbolicLink()) {
        throw new Error('La ruta de destino del asistente contiene un enlace o no es una carpeta.');
      }
    } catch (error) {
      if (error.code !== 'ENOENT') throw error;
      await fs.mkdir(directory);
    }
  }
  const targetPath = path.join(root, ...parts);
  if (!targetPath.startsWith(`${root}${path.sep}`)) {
    throw new Error('La propuesta intenta escribir fuera del proyecto.');
  }
  return targetPath;
}

async function applyAssistantEdits(projectDirectory, edits) {
  validateAssistantEdits(edits);
  const staged = [];
  for (const edit of edits) {
    if (!isAllowedAssistantPath(edit.path)) throw new Error('La propuesta incluye una ruta de archivo no permitida.');
    const targetPath = await ensureAssistantParent(projectDirectory, edit.path);
    let currentContent = null;
    let mode = 0o644;
    try {
      const stat = await fs.lstat(targetPath);
      if (!stat.isFile() || stat.isSymbolicLink()) {
        throw new Error(`No se modificó ${edit.path}: no es un archivo regular.`);
      }
      currentContent = await fs.readFile(targetPath, 'utf8');
      mode = stat.mode & 0o777;
    } catch (error) {
      if (error.code !== 'ENOENT') throw error;
    }
    if (currentContent !== edit.baseContent) {
      throw new Error(`No se modificó ningún archivo: ${edit.path} cambió desde que se generó la propuesta. Vuelve a solicitarla.`);
    }
    const temporaryPath = `${targetPath}.${randomUUID()}.tmp`;
    await fs.writeFile(temporaryPath, edit.content, { encoding: 'utf8', mode, flag: 'wx' });
    staged.push({ temporaryPath, targetPath });
  }
  try {
    for (const item of staged) await fs.rename(item.temporaryPath, item.targetPath);
  } catch (error) {
    throw new Error(`No se pudieron aplicar todos los archivos de la propuesta: ${error.message}`);
  } finally {
    for (const item of staged) await fs.rm(item.temporaryPath, { force: true });
  }
  return staged.length;
}

async function ensureProject(projectId, directoryHint, fallbackConfig) {
  validateProjectId(projectId);
  const registeredDirectory = projects.get(projectId);
  const candidates = [...new Set([registeredDirectory, directoryHint].filter(Boolean))];
  for (const directory of candidates) {
    const resolvedDirectory = path.resolve(directory);
    try {
      const metadata = await readProjectMetadata(resolvedDirectory);
      if (metadata && metadata.projectId !== projectId) {
        throw new Error('La carpeta pertenece a otro proyecto de VibeMC.');
      }
      if (!metadata && !(await isGeneratedProject(resolvedDirectory))) continue;
      if (!metadata) {
        await writeProjectMetadata(resolvedDirectory, {
          version: 1,
          projectId,
          createdAt: new Date().toISOString(),
          configValues: fallbackConfig || null,
        });
      }
      projects.set(projectId, resolvedDirectory);
      await persistProjects();
      return {
        projectDirectory: resolvedDirectory,
        configValues: metadata?.configValues || fallbackConfig || null,
      };
    } catch (error) {
      if (error.code === 'ENOENT') continue;
      throw error;
    }
  }

  const defaultPath = directoryHint && path.dirname(directoryHint);
  const selection = await dialog.showOpenDialog({
    title: 'Busca la carpeta del proyecto para volver a abrirlo',
    ...(defaultPath ? { defaultPath } : {}),
    properties: ['openDirectory'],
  });
  if (selection.canceled || selection.filePaths.length === 0) return { cancelled: true };

  const projectDirectory = path.resolve(selection.filePaths[0]);
  if (!(await isGeneratedProject(projectDirectory))) {
    throw new Error('La carpeta elegida no contiene un proyecto VibeMC Gradle/Maven válido.');
  }
  const metadata = await readProjectMetadata(projectDirectory);
  if (metadata && metadata.projectId !== projectId) {
    throw new Error('La carpeta elegida pertenece a otro proyecto de VibeMC.');
  }
  if (!metadata) {
    await writeProjectMetadata(projectDirectory, {
      version: 1,
      projectId,
      createdAt: new Date().toISOString(),
      configValues: fallbackConfig || null,
    });
  }
  projects.set(projectId, projectDirectory);
  await persistProjects();
  return {
    projectDirectory,
    configValues: metadata?.configValues || fallbackConfig || null,
  };
}

async function openProjectFolder(projectId, directoryHint, fallbackConfig) {
  const project = await ensureProject(projectId, directoryHint, fallbackConfig);
  if (project.cancelled) return project;
  const error = await shell.openPath(project.projectDirectory);
  if (error) throw new Error(`No se pudo abrir la carpeta del proyecto: ${error}`);
  return { ok: true, ...project };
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

ipcMain.handle('auth:status', async () => getApiUserStatus());

ipcMain.handle('auth:set-api-url', async (_event, input) => {
  const nextApiBaseUrl = normalizeApiBaseUrl(input);
  if (nextApiBaseUrl === apiBaseUrl) return { apiBaseUrl };
  await writeAtomicFile(desktopSettingsPath, JSON.stringify({ apiBaseUrl: nextApiBaseUrl }));
  apiBaseUrl = nextApiBaseUrl;
  authFlows.clear();
  await clearApiSession();
  return { apiBaseUrl, user: null };
});

ipcMain.handle('auth:github:start', async () => {
  const flow = await requestApi('/api/v1/auth/github/device', {
    method: 'POST',
    body: {},
    token: null,
    timeoutMs: 15_000,
  });
  const verificationUrl = new URL(flow.verification_uri);
  if (
    verificationUrl.protocol !== 'https:'
    || verificationUrl.hostname !== 'github.com'
    || verificationUrl.pathname !== '/login/device'
    || typeof flow.device_code !== 'string'
    || typeof flow.user_code !== 'string'
    || !Number.isInteger(flow.expires_in)
    || !Number.isInteger(flow.interval)
  ) {
    throw new Error('La API devolvió un flujo de inicio de sesión no válido.');
  }
  const flowId = randomUUID();
  authFlows.set(flowId, {
    deviceCode: flow.device_code,
    expiresAt: Date.now() + flow.expires_in * 1000,
    interval: flow.interval,
  });
  try {
    await shell.openExternal(verificationUrl.toString());
  } catch (error) {
    authFlows.delete(flowId);
    throw new Error(`No se pudo abrir la página de GitHub: ${error.message}`);
  }
  return {
    flowId,
    userCode: flow.user_code,
    verificationUri: verificationUrl.toString(),
    expiresIn: flow.expires_in,
    interval: flow.interval,
  };
});

ipcMain.handle('auth:github:poll', async (_event, flowId) => {
  if (typeof flowId !== 'string' || !authFlows.has(flowId)) {
    throw new Error('El inicio de sesión expiró o fue cancelado.');
  }
  const flow = authFlows.get(flowId);
  if (Date.now() >= flow.expiresAt) {
    authFlows.delete(flowId);
    throw new Error('El código de inicio de sesión expiró. Inténtalo otra vez.');
  }
  const response = await requestApi('/api/v1/auth/github/poll', {
    method: 'POST',
    body: { device_code: flow.deviceCode, interval: flow.interval },
    token: null,
    timeoutMs: 15_000,
  });
  if (response.status === 'pending') {
    flow.interval = response.interval || flow.interval;
    return { status: 'pending', interval: flow.interval };
  }
  if (
    response.status !== 'authorized'
    || typeof response.session_token !== 'string'
    || !/^[0-9a-f]{32}$/i.test(response.session_token)
    || !response.user
  ) {
    authFlows.delete(flowId);
    throw new Error('La API devolvió un resultado de inicio de sesión no válido.');
  }
  const remembered = await persistApiSession(response.session_token);
  authenticatedUser = response.user;
  authFlows.delete(flowId);
  return { status: 'authorized', user: authenticatedUser, remembered };
});

ipcMain.handle('auth:github:cancel', async (_event, flowId) => ({
  cancelled: authFlows.delete(flowId),
}));

ipcMain.handle('auth:logout', async () => {
  let warning = '';
  if (apiSessionToken) {
    try {
      await requestApi('/api/v1/auth/logout', { method: 'POST', body: {} });
    } catch (error) {
      warning = `La sesión local se cerró, pero el servidor no pudo revocarla: ${error.message}`;
    }
  }
  await clearApiSession();
  return { ok: true, warning };
});

ipcMain.handle('assistant:generate', async (_event, projectId, request, configValues) => {
  const projectDirectory = getProject(projectId);
  if (!apiSessionToken) throw new Error('Inicia sesión con GitHub antes de usar el asistente.');
  if (typeof request !== 'string' || request.trim().length === 0 || request.length > 4000) {
    throw new Error('Describe el cambio en un máximo de 4000 caracteres.');
  }
  if (!configValues || typeof configValues !== 'object' || Array.isArray(configValues)) {
    throw new Error('Falta la configuración del proyecto para preparar el contexto.');
  }
  const files = await collectAssistantProjectFiles(projectDirectory);
  const enabled = (value) => Object.entries(value || {})
    .filter(([, active]) => active === true)
    .map(([name]) => name);
  const proposal = await requestApi('/api/v1/assistant/generate', {
    method: 'POST',
    body: {
      request,
      project_name: String(configValues.name || ''),
      platform: String(configValues.platform || ''),
      minecraft_version: String(configValues.minecraft_version || ''),
      java_version: String(configValues.java_version || ''),
      build_system: String(configValues.build_system || ''),
      enabled_components: enabled(configValues.components),
      enabled_utilities: enabled(configValues.utils),
      libraries: Array.isArray(configValues.libraries)
        ? configValues.libraries.filter((library) => typeof library === 'string').slice(0, 32)
        : [],
      files,
    },
    timeoutMs: 90_000,
  });
  if (!proposal || !Array.isArray(proposal.edits)) {
    throw new Error('La API no devolvió una propuesta de código válida.');
  }
  validateAssistantEdits(proposal.edits.map((edit) => ({
    ...edit,
    baseContent: files.find((file) => file.path === edit.path)?.content ?? null,
  })));
  return {
    summary: proposal.summary,
    edits: proposal.edits.map((edit) => ({
      ...edit,
      baseContent: files.find((file) => file.path === edit.path)?.content ?? null,
    })),
  };
});

ipcMain.handle('assistant:apply', async (_event, projectId, edits) => {
  const projectDirectory = getProject(projectId);
  const appliedCount = await applyAssistantEdits(projectDirectory, edits);
  return { ok: true, appliedCount };
});

ipcMain.handle('project:validate', async (_event, config, operationId) =>
  withConfigFile(config, (configPath) =>
    runEngine(['validate', configPath], projectRoot, buildTimeoutMs, operationId),
  ),
);

ipcMain.handle('project:generate', async (_event, config, configValues, operationId) => {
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
    runEngine(['validate', configPath], projectRoot, buildTimeoutMs, operationId),
  );
  if (validation.cancelled) return validation;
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

  serializeConfig(configValues);

  const parentDirectory = path.resolve(selection.filePaths[0]);
  const outputDirectory = path.join(parentDirectory, artifact);
  try {
    await fs.lstat(outputDirectory);
    throw new Error(`La carpeta "${outputDirectory}" ya existe. Elige otra ubicación para evitar sobrescribir archivos.`);
  } catch (error) {
    if (error.code !== 'ENOENT') throw error;
  }

  const stagingDirectory = await fs.mkdtemp(
    path.join(parentDirectory, `.${artifact}.vibemc-stage-`),
  );
  try {
    const result = await withConfigFile(config, (configPath) =>
      runEngine(
        ['generate', configPath, '--out', stagingDirectory],
        projectRoot,
        buildTimeoutMs,
        operationId,
      ),
    );
    if (result.cancelled || !result.ok) {
      await fs.rm(stagingDirectory, { recursive: true, force: true });
      return result;
    }

    const projectId = randomUUID();
    const createdAt = new Date().toISOString();
    await writeProjectMetadata(stagingDirectory, {
      version: 1,
      projectId,
      createdAt,
      configValues: JSON.parse(serializeConfig(configValues)),
    });
    try {
      await fs.rename(stagingDirectory, outputDirectory);
    } catch (error) {
      if (error.code === 'EEXIST' || error.code === 'ENOTEMPTY') {
        throw new Error(`La carpeta "${outputDirectory}" ya existe. No se sobrescribió ningún archivo.`);
      }
      throw error;
    }

    projects.set(projectId, outputDirectory);
    let warning = '';
    try {
      await persistProjects();
    } catch (error) {
      warning = `El proyecto se generó, pero el historial local no se pudo guardar: ${error.message}`;
    }
    return {
      ...result,
      projectId,
      projectDirectory: outputDirectory,
      createdAt,
      configValues: JSON.parse(serializeConfig(configValues)),
      warning,
    };
  } catch (error) {
    await fs.rm(stagingDirectory, { recursive: true, force: true });
    throw error;
  }
});

ipcMain.handle('project:restore', async (_event, projectId, directoryHint, configValues) => {
  const result = await ensureProject(projectId, directoryHint, configValues);
  return result.cancelled ? result : { ok: true, ...result };
});

ipcMain.handle('project:open-folder', async (_event, projectId, directoryHint, configValues) =>
  openProjectFolder(projectId, directoryHint, configValues),
);

ipcMain.handle('project:build', async (_event, projectId, operationId) => {
  const projectDirectory = getProject(projectId);
  return runEngine(['build', projectDirectory], projectDirectory, buildTimeoutMs, operationId);
});

ipcMain.handle('project:export', async (_event, projectId, operationId) => {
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
    buildTimeoutMs,
    operationId,
  );
});

ipcMain.handle('configuration:export', async (_event, configValues) => {
  const contents = JSON.stringify({
    format: 'vibemc-project-config',
    version: 1,
    configValues: JSON.parse(serializeConfig(configValues)),
  }, null, 2);
  const selection = await dialog.showSaveDialog({
    title: 'Exportar configuración VibeMC',
    defaultPath: `${path.basename(configValues.artifact || 'vibemc-project')}.vibemc.json`,
    filters: [{ name: 'Configuración VibeMC', extensions: ['json'] }],
  });
  if (selection.canceled || !selection.filePath) return { cancelled: true };
  await fs.writeFile(selection.filePath, contents, { encoding: 'utf8', mode: 0o600 });
  return { ok: true, output: `Configuración exportada a ${selection.filePath}` };
});

ipcMain.handle('configuration:import', async () => {
  const selection = await dialog.showOpenDialog({
    title: 'Importar configuración VibeMC',
    properties: ['openFile'],
    filters: [{ name: 'Configuración VibeMC', extensions: ['json'] }],
  });
  if (selection.canceled || selection.filePaths.length === 0) return { cancelled: true };
  const configPath = selection.filePaths[0];
  const stat = await fs.stat(configPath);
  if (stat.size > maxConfigBytes) {
    throw new Error('El archivo de configuración supera el límite de 1 MiB.');
  }
  let savedConfig;
  try {
    savedConfig = JSON.parse(await fs.readFile(configPath, 'utf8'));
  } catch (error) {
    if (error instanceof SyntaxError) {
      throw new Error(`El archivo de configuración no contiene JSON válido: ${error.message}`);
    }
    throw error;
  }
  if (
    savedConfig?.format !== 'vibemc-project-config'
    || savedConfig.version !== 1
    || !savedConfig.configValues
  ) {
    throw new Error('El archivo no es una configuración VibeMC compatible.');
  }
  return {
    ok: true,
    configValues: savedConfig.configValues,
    output: `Configuración importada desde ${configPath}`,
  };
});

ipcMain.handle('logs:save', async (_event, contents) => {
  if (typeof contents !== 'string' || Buffer.byteLength(contents, 'utf8') > maxOutputBytes * 2) {
    throw new Error('El archivo de registros está vacío o supera el límite permitido.');
  }
  const selection = await dialog.showSaveDialog({
    title: 'Guardar registros de VibeMC',
    defaultPath: 'vibemc-operation.log',
    filters: [{ name: 'Registro de texto', extensions: ['log', 'txt'] }],
  });
  if (selection.canceled || !selection.filePath) return { cancelled: true };
  await fs.writeFile(selection.filePath, contents, { encoding: 'utf8' });
  return { ok: true, output: `Registros guardados en ${selection.filePath}` };
});

async function checkTool(tool, program, args, env) {
  try {
    const result = await runProcess(program, args, {
      timeoutMs: 15_000,
      env,
    });
    const version = result.output.split(/\r?\n/).map((line) => line.trim()).find(Boolean) || '';
    return {
      available: result.ok,
      version,
      path: program,
      error: result.ok ? '' : result.output || `${tool} terminó con código ${result.exitCode}.`,
    };
  } catch (error) {
    return {
      available: false,
      version: '',
      path: program,
      error: error instanceof Error ? error.message : String(error),
    };
  }
}

ipcMain.handle('toolchains:status', async () => {
  const env = getChildEnvironment();
  const extension = process.platform === 'win32' ? '.exe' : '';
  const javaHome = env.JAVA_HOME;
  const java = javaHome
    ? path.join(javaHome, 'bin', `java${extension}`)
    : process.platform === 'win32' ? 'java.exe' : 'java';
  const javac = javaHome
    ? path.join(javaHome, 'bin', `javac${extension}`)
    : process.platform === 'win32' ? 'javac.exe' : 'javac';
  const jar = javaHome
    ? path.join(javaHome, 'bin', `jar${extension}`)
    : process.platform === 'win32' ? 'jar.exe' : 'jar';
  const gradle = env.VIBEMC_GRADLE || (process.platform === 'win32' ? 'gradle.bat' : 'gradle');
  const maven = env.VIBEMC_MAVEN || (process.platform === 'win32' ? 'mvn.cmd' : 'mvn');

  const [javaCheck, javacCheck, jarCheck, gradleCheck, mavenCheck] = await Promise.all([
    checkTool('Java', java, ['-version'], env),
    checkTool('JDK compiler', javac, ['-version'], env),
    checkTool('JAR tool', jar, ['--version'], env),
    checkTool('Gradle', gradle, ['--version'], env),
    checkTool('Maven', maven, ['--version'], env),
  ]);
  const javaStatus = {
    available: javaCheck.available && javacCheck.available && jarCheck.available,
    version: javaCheck.version,
    path: env.JAVA_HOME || java,
    error: !javaCheck.available
      ? javaCheck.error
      : !javacCheck.available
        ? `Falta el compilador del JDK: ${javacCheck.error}`
        : !jarCheck.available
          ? `Falta la herramienta jar del JDK: ${jarCheck.error}`
          : '',
  };
  return { java: javaStatus, gradle: gradleCheck, maven: mavenCheck };
});

ipcMain.handle('toolchains:repair', async (_event, operationId) => {
  if (process.platform !== 'win32') {
    throw new Error('La reparación automática está disponible actualmente en Windows. En otros sistemas, instala un JDK y Gradle/Maven y vuelve a revisar el entorno.');
  }
  const scriptPath = app.isPackaged
    ? path.join(process.resourcesPath, 'install-toolchains.ps1')
    : path.join(projectRoot, 'apps', 'desktop', 'build', 'install-toolchains.ps1');
  await fs.access(scriptPath);
  const stagingDirectory = await fs.mkdtemp(
    path.join(app.getPath('temp'), 'vibemc-toolchain-repair-'),
  );
  const installDirectory = path.join(app.getPath('userData'), 'tools');
  const powershellArgs = [
    '-NoLogo',
    '-NoProfile',
    '-NonInteractive',
    '-ExecutionPolicy',
    'Bypass',
    '-File',
    scriptPath,
  ];
  try {
    const download = await runProcess('powershell.exe', [
      ...powershellArgs,
      '-Action',
      'Download',
      '-StageDirectory',
      stagingDirectory,
    ], { timeoutMs: 45 * 60 * 1000, operationId });
    if (download.cancelled || !download.ok) return download;
    return runProcess('powershell.exe', [
      ...powershellArgs,
      '-Action',
      'Install',
      '-StageDirectory',
      stagingDirectory,
      '-InstallDirectory',
      installDirectory,
    ], { timeoutMs: 10 * 60 * 1000, operationId });
  } finally {
    await fs.rm(stagingDirectory, { recursive: true, force: true });
  }
});

ipcMain.handle('operation:cancel', async (_event, operationId) => {
  if (typeof operationId !== 'string' || !activeProcesses.has(operationId)) {
    return { cancelled: false };
  }
  cancelledOperations.add(operationId);
  await terminateProcessTree(activeProcesses.get(operationId));
  return { cancelled: true };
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

app.whenReady().then(async () => {
  try {
    await loadDesktopAuthState();
  } catch (error) {
    dialog.showErrorBox('No se pudo recuperar el inicio de sesión', error.message);
    apiSessionToken = null;
    authenticatedUser = null;
    apiBaseUrl = normalizeApiBaseUrl(process.env.VIBEMC_API_URL || 'http://127.0.0.1:8080');
  }
  projectRegistryPath = path.join(app.getPath('userData'), 'projects.json');
  try {
    const savedProjects = await loadProjectRegistry(projectRegistryPath);
    for (const [projectId, projectDirectory] of savedProjects) {
      projects.set(projectId, projectDirectory);
    }
  } catch (error) {
    dialog.showErrorBox(
      'No se pudo cargar el historial de proyectos',
      `${error.message}\n\nPuedes continuar creando proyectos; revisa el archivo del historial para recuperar entradas anteriores.`,
    );
  }
  if (process.platform === 'win32') Menu.setApplicationMenu(null);
  createWindow();
  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) createWindow();
  });
});

app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') app.quit();
});
