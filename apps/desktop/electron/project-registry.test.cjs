const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const os = require('node:os');
const path = require('node:path');
const test = require('node:test');
const {
  isGeneratedProject,
  loadProjectRegistry,
  readProjectMetadata,
  saveProjectRegistry,
  writeProjectMetadata,
} = require('./project-registry.cjs');

test('project registry persists ids and absolute directories atomically', async (t) => {
  const temporaryDirectory = await fs.mkdtemp(path.join(os.tmpdir(), 'vibemc-registry-test-'));
  t.after(() => fs.rm(temporaryDirectory, { recursive: true, force: true }));
  const registryPath = path.join(temporaryDirectory, 'state', 'projects.json');
  const projects = new Map([['14703dfa-ec6e-48da-945c-0f5a803b59a9', temporaryDirectory]]);

  await saveProjectRegistry(registryPath, projects);

  assert.deepEqual([...await loadProjectRegistry(registryPath)], [...projects]);
  assert.deepEqual(await fs.readdir(path.dirname(registryPath)), ['projects.json']);
});

test('missing registry is an empty history and malformed registry is reported', async (t) => {
  const temporaryDirectory = await fs.mkdtemp(path.join(os.tmpdir(), 'vibemc-registry-test-'));
  t.after(() => fs.rm(temporaryDirectory, { recursive: true, force: true }));
  const registryPath = path.join(temporaryDirectory, 'projects.json');

  assert.equal((await loadProjectRegistry(registryPath)).size, 0);
  await fs.writeFile(registryPath, '{invalid');
  await assert.rejects(loadProjectRegistry(registryPath), /JSON válido/);
});

test('project metadata identifies a generated project and restores its config', async (t) => {
  const temporaryDirectory = await fs.mkdtemp(path.join(os.tmpdir(), 'vibemc-project-test-'));
  t.after(() => fs.rm(temporaryDirectory, { recursive: true, force: true }));
  await fs.mkdir(path.join(temporaryDirectory, 'src', 'main', 'resources'), { recursive: true });
  await fs.writeFile(path.join(temporaryDirectory, 'build.gradle.kts'), '');
  await fs.writeFile(path.join(temporaryDirectory, 'src', 'main', 'resources', 'plugin.yml'), '');
  const metadata = {
    version: 1,
    projectId: '14703dfa-ec6e-48da-945c-0f5a803b59a9',
    configValues: { name: 'Sky Wars' },
  };

  assert.equal(await isGeneratedProject(temporaryDirectory), true);
  await writeProjectMetadata(temporaryDirectory, metadata);
  assert.deepEqual(await readProjectMetadata(temporaryDirectory), metadata);
});

test('project folder validation rejects non-projects and ambiguous builds', async (t) => {
  const temporaryDirectory = await fs.mkdtemp(path.join(os.tmpdir(), 'vibemc-project-test-'));
  t.after(() => fs.rm(temporaryDirectory, { recursive: true, force: true }));
  await fs.mkdir(path.join(temporaryDirectory, 'src', 'main', 'resources'), { recursive: true });
  await fs.writeFile(path.join(temporaryDirectory, 'src', 'main', 'resources', 'plugin.yml'), '');
  await fs.writeFile(path.join(temporaryDirectory, 'pom.xml'), '');
  assert.equal(await isGeneratedProject(temporaryDirectory), true);

  await fs.writeFile(path.join(temporaryDirectory, 'build.gradle.kts'), '');
  assert.equal(await isGeneratedProject(temporaryDirectory), false);
});
