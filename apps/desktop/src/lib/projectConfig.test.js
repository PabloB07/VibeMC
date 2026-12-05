import assert from 'node:assert/strict';
import test from 'node:test';
import {
  defaultValues,
  getMinecraftVersionOptions,
  projectSchema,
  toProjectConfig,
} from './projectConfig.js';

test('default wizard values satisfy the client schema', () => {
  assert.equal(projectSchema.safeParse(defaultValues).success, true);
});

test('identifier validation matches Rust restrictions for reserved names', () => {
  assert.equal(projectSchema.safeParse({ ...defaultValues, name: 'CON' }).success, false);
  assert.equal(projectSchema.safeParse({ ...defaultValues, group: 'dev-bad.example' }).success, false);
  assert.equal(projectSchema.safeParse({ ...defaultValues, artifact: '../plugin' }).success, false);
  assert.equal(projectSchema.safeParse({ ...defaultValues, package: 'java.plugin' }).success, false);
  assert.equal(projectSchema.safeParse({ ...defaultValues, platform: 'pufferfish' }).success, false);
});

test('configuration serializes the exact Rust enum and build fields', () => {
  const config = toProjectConfig(defaultValues);

  assert.equal(config.schema_version, 1);
  assert.equal(config.build.system, 'gradle_kotlin_dsl');
  assert.deepEqual(config.build.java_version, { kind: 'java25' });
  assert.equal(config.database.driver, 'none');
  assert.equal(config.platform, 'paper');
  assert.deepEqual(config.authors, ['VibeMC']);
  assert.equal(config.website, null);
});

test('multi-module and NMS architecture choices serialize to the Rust model', () => {
  for (const architecture of ['multi_module', 'nms', 'multi_module_nms']) {
    const values = { ...defaultValues, architecture };
    assert.equal(projectSchema.safeParse(values).success, true);
    assert.equal(toProjectConfig(values).architecture, architecture);
  }
  assert.equal(projectSchema.safeParse({
    ...defaultValues,
    architecture: 'unsupported_architecture',
  }).success, false);
});

test('Minecraft versions are filtered by the selected Java minimum from the registry', () => {
  const registry = {
    platforms: [
      {
        platform: 'paper',
        releases: [
          { minecraft_version: '26.3', java_minimum: 25 },
          { minecraft_version: '1.21.11', java_minimum: 21 },
          { minecraft_version: '1.20.6', java_minimum: 17 },
          { minecraft_version: '1.20.5', java_minimum: null },
        ],
      },
      {
        platform: 'purpur',
        releases: [
          { minecraft_version: '26.3', java_minimum: null, java_minimum_inferred: 25 },
          { minecraft_version: '1.21.11', java_minimum: null, java_minimum_inferred: 21 },
          { minecraft_version: '1.20.6', java_minimum: null },
        ],
      },
      ...['leaf', 'spigot'].map((platform) => ({
        platform,
        releases: [
          { minecraft_version: '26.3', java_minimum: null, java_minimum_inferred: 25 },
          { minecraft_version: '1.21.11', java_minimum: null, java_minimum_inferred: 21 },
        ],
      })),
    ],
  };

  assert.deepEqual(
    getMinecraftVersionOptions(registry, 'paper', 'java21').map(({ version }) => version),
    ['1.21.11', '1.20.6'],
  );
  assert.deepEqual(
    getMinecraftVersionOptions(registry, 'paper', 'java25').map(({ version }) => version),
    ['26.3', '1.21.11', '1.20.6'],
  );
  for (const platform of ['purpur', 'leaf', 'spigot']) {
    assert.deepEqual(
      getMinecraftVersionOptions(registry, platform, 'java21').map(({ version }) => version),
      ['1.21.11'],
    );
    assert.deepEqual(
      getMinecraftVersionOptions(registry, platform, 'java25').map(({ version }) => version),
      ['26.3', '1.21.11'],
    );
    assert.ok(getMinecraftVersionOptions(registry, platform, 'java25')
      .every(({ javaMinimumInferred }) => javaMinimumInferred));
  }
  assert.deepEqual(getMinecraftVersionOptions(null, 'paper', 'java21'), []);
});

test('database and cache choices activate their required managers', () => {
  const config = toProjectConfig({
    ...defaultValues,
    database_driver: 'sqlite',
    cache_backend: 'redis',
  });

  assert.equal(config.components.database_manager, true);
  assert.equal(config.components.cache_manager, true);
  assert.equal(config.database.driver, 'sqlite');
  assert.equal(config.database.cache, 'redis');
});

test('authors are split and blank entries are dropped', () => {
  const config = toProjectConfig({ ...defaultValues, authors: 'Alex, Sam, ' });

  assert.deepEqual(config.authors, ['Alex', 'Sam']);
});
