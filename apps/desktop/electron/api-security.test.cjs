const assert = require('node:assert/strict');
const test = require('node:test');
const {
  formatApiConnectionError,
  isAllowedAssistantPath,
  normalizeApiBaseUrl,
  validateAssistantEdits,
} = require('./api-security.cjs');

test('API URL requires HTTPS except for loopback development servers', () => {
  assert.equal(normalizeApiBaseUrl('https://api.example.com/'), 'https://api.example.com');
  assert.equal(normalizeApiBaseUrl('http://127.0.0.1:8080/'), 'http://127.0.0.1:8080');
  assert.equal(normalizeApiBaseUrl('https://127.0.0.1:8080/'), 'http://127.0.0.1:8080');
  assert.equal(normalizeApiBaseUrl('https://localhost:8080'), 'http://localhost:8080');
  assert.throws(() => normalizeApiBaseUrl('http://api.example.com'), /HTTPS/);
  assert.throws(() => normalizeApiBaseUrl('https://user:pass@example.com'), /HTTPS/);
});

test('API connection errors explain how to recover from local and remote failures', () => {
  const localError = formatApiConnectionError(
    'http://127.0.0.1:8080',
    new TypeError('fetch failed'),
  );
  assert.match(localError, /http:\/\/127\.0\.0\.1:8080/);
  assert.match(localError, /La API local usa HTTP/);

  const remoteError = formatApiConnectionError(
    'https://api.example.com',
    new TypeError('fetch failed'),
  );
  assert.match(remoteError, /https:\/\/api\.example\.com/);
  assert.match(remoteError, /Comprueba tu conexión/);
});

test('assistant edits cannot escape project source and resource directories', () => {
  assert.equal(isAllowedAssistantPath('src/main/java/dev/example/Feature.java'), true);
  assert.equal(isAllowedAssistantPath('src/main/resources/plugin.yml'), true);
  assert.equal(isAllowedAssistantPath('modules/api/src/main/java/dev/example/PluginApi.java'), true);
  assert.equal(isAllowedAssistantPath('modules/plugin/src/main/resources/plugin.yml'), true);
  assert.equal(isAllowedAssistantPath('../../outside.java'), false);
  assert.equal(isAllowedAssistantPath('build.gradle.kts'), false);
  assert.equal(isAllowedAssistantPath('modules/plugin/build.gradle.kts'), false);
  assert.equal(isAllowedAssistantPath('src/main/java/../../pom.xml'), false);
});

test('assistant proposals reject duplicate or oversized file changes', () => {
  assert.throws(() => validateAssistantEdits([
    { path: 'src/main/java/Feature.java', content: 'class Feature {}', baseContent: null },
    { path: 'src/main/java/Feature.java', content: 'class Feature {}', baseContent: null },
  ]), /repetido/);
  assert.throws(() => validateAssistantEdits([
    { path: 'pom.xml', content: '<project/>', baseContent: null },
  ]), /fuera de los límites/);
});
