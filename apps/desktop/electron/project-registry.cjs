const fs = require('node:fs/promises');
const path = require('node:path');
const { randomUUID } = require('node:crypto');

const projectMetadataFile = '.vibemc-project.json';

async function loadProjectRegistry(filePath) {
  let contents;
  try {
    contents = await fs.readFile(filePath, 'utf8');
  } catch (error) {
    if (error.code === 'ENOENT') return new Map();
    throw error;
  }

  let entries;
  try {
    entries = JSON.parse(contents);
  } catch (error) {
    throw new Error(`El historial local de proyectos no contiene JSON válido: ${error.message}`);
  }
  if (!Array.isArray(entries)) {
    throw new Error('El historial local de proyectos tiene un formato no válido.');
  }

  const projects = new Map();
  for (const entry of entries) {
    if (
      !entry
      || typeof entry.projectId !== 'string'
      || !/^[0-9a-f-]{36}$/i.test(entry.projectId)
      || typeof entry.projectDirectory !== 'string'
      || !path.isAbsolute(entry.projectDirectory)
    ) {
      throw new Error('El historial local contiene una entrada de proyecto no válida.');
    }
    projects.set(entry.projectId, path.resolve(entry.projectDirectory));
  }
  return projects;
}

async function saveProjectRegistry(filePath, projects) {
  await fs.mkdir(path.dirname(filePath), { recursive: true });
  const temporaryPath = `${filePath}.${randomUUID()}.tmp`;
  const contents = JSON.stringify(
    [...projects].map(([projectId, projectDirectory]) => ({ projectId, projectDirectory })),
    null,
    2,
  );
  try {
    await fs.writeFile(temporaryPath, contents, { encoding: 'utf8', mode: 0o600, flag: 'wx' });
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

async function readProjectMetadata(projectDirectory) {
  try {
    const contents = await fs.readFile(path.join(projectDirectory, projectMetadataFile), 'utf8');
    const metadata = JSON.parse(contents);
    if (
      !metadata
      || metadata.version !== 1
      || typeof metadata.projectId !== 'string'
    ) {
      throw new Error('El archivo de proyecto VibeMC tiene un formato no válido.');
    }
    return metadata;
  } catch (error) {
    if (error.code === 'ENOENT') return null;
    if (error instanceof SyntaxError) {
      throw new Error(`El archivo de proyecto VibeMC no contiene JSON válido: ${error.message}`);
    }
    throw error;
  }
}

async function writeProjectMetadata(projectDirectory, metadata) {
  await fs.writeFile(
    path.join(projectDirectory, projectMetadataFile),
    JSON.stringify(metadata, null, 2),
    { encoding: 'utf8', mode: 0o600, flag: 'wx' },
  );
}

async function isGeneratedProject(projectDirectory) {
  const stat = await fs.stat(projectDirectory).catch((error) => {
    if (error.code === 'ENOENT') return null;
    throw error;
  });
  if (!stat?.isDirectory()) return false;

  const checks = await Promise.all([
    fs.access(path.join(projectDirectory, 'build.gradle.kts')).then(() => true, (error) => {
      if (error.code === 'ENOENT') return false;
      throw error;
    }),
    fs.access(path.join(projectDirectory, 'pom.xml')).then(() => true, (error) => {
      if (error.code === 'ENOENT') return false;
      throw error;
    }),
    fs.access(path.join(projectDirectory, 'src', 'main', 'resources', 'plugin.yml')).then(() => true, (error) => {
      if (error.code === 'ENOENT') return false;
      throw error;
    }),
  ]);
  return checks[0] !== checks[1] && checks[2];
}

module.exports = {
  isGeneratedProject,
  loadProjectRegistry,
  readProjectMetadata,
  saveProjectRegistry,
  writeProjectMetadata,
};
