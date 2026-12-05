import assert from 'node:assert/strict';
import test from 'node:test';
import { addProjectToHistory } from './projectHistory.js';

test('new projects appear first in history', () => {
  const existingProject = { projectId: 'old', name: 'Old Plugin' };
  const newProject = { projectId: 'new', name: 'New Plugin' };

  assert.deepEqual(
    addProjectToHistory([existingProject], newProject),
    [newProject, existingProject],
  );
});

test('adding a known project updates it without duplicating the entry', () => {
  const oldEntry = { projectId: 'same', name: 'Old Name' };
  const updatedEntry = { projectId: 'same', name: 'Updated Name' };

  assert.deepEqual(
    addProjectToHistory([oldEntry], updatedEntry),
    [updatedEntry],
  );
});
