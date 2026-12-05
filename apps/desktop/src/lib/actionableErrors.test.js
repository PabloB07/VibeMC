import assert from 'node:assert/strict';
import test from 'node:test';
import { withActionableAdvice } from './actionableErrors.js';

test('environment errors include a direct recovery action', () => {
  assert.match(
    withActionableAdvice("JAVA_HOME is not set and no 'java' command could be found"),
    /Instalar \/ reparar herramientas/,
  );
  assert.match(
    withActionableAdvice('"gradle" program not found'),
    /instala o repara Gradle/i,
  );
});

test('compatibility errors explain that the selected combination must change', () => {
  assert.match(
    withActionableAdvice('librerías sin coordenada verificada: ["placeholderapi"]'),
    /plataforma y versión/i,
  );
});

test('unclassified errors retain the original output', () => {
  assert.equal(withActionableAdvice('unexpected build failure'), 'unexpected build failure');
});
