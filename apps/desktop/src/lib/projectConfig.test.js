import assert from 'node:assert/strict';
import test from 'node:test';
import {
  defaultValues,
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
