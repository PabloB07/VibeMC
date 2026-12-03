import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { defaultValues, toProjectConfig } from '../src/lib/projectConfig.js';

const scriptDirectory = path.dirname(fileURLToPath(import.meta.url));
const workspaceRoot = path.resolve(scriptDirectory, '../../..');
const executable = process.platform === 'win32' ? 'vibemc.exe' : 'vibemc';
const enginePath = path.join(workspaceRoot, 'engine', 'rust', 'target', 'debug', executable);

if (!existsSync(enginePath)) {
  throw new Error(`No se encontró el CLI Rust: ${enginePath}. Compílalo con cargo build -p vibemc.`);
}

const temporaryDirectory = mkdtempSync(path.join(tmpdir(), 'vibemc-ui-contract-'));
const configPath = path.join(temporaryDirectory, 'project.json');

try {
  writeFileSync(configPath, JSON.stringify(toProjectConfig(defaultValues)), {
    encoding: 'utf8',
    mode: 0o600,
  });
  const result = spawnSync(enginePath, ['validate', configPath], { encoding: 'utf8' });
  if (result.error) throw result.error;
  if (result.stdout) process.stdout.write(result.stdout);
  if (result.stderr) process.stderr.write(result.stderr);
  if (result.status !== 0) {
    throw new Error(`El CLI rechazó la configuración por defecto (código ${result.status}).`);
  }
} finally {
  rmSync(temporaryDirectory, { recursive: true, force: true });
}
