// The BIM level manager: pure command construction + registration contract.
//
// The host owns level existence/uniqueness/finite-elevation semantics. These
// tests pin only the lines the panel emits and the tray/body registration, so a
// UI edit cannot invent a second level store or a different command spelling.
import test from 'node:test';
import assert from 'node:assert/strict';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import { readModule } from './helpers.ts';
import { levelsOf } from '../src/cad/cad-status-shape.ts';
import {
  levelAddCommand,
  levelDeleteCommand,
  levelElevationCommand,
  levelRenameCommand,
  levelRows,
  parseElevation,
} from '../src/domains/bim/level-model.ts';

test('the level manager emits the host LEVEL/LEVELEDIT lines', () => {
  assert.equal(levelAddCommand(0, ''), 'LEVEL 0');
  assert.equal(levelAddCommand(3.5, 'Level 2'), 'LEVEL 3.5 Level 2');
  assert.equal(
    levelElevationCommand('Level 1', 4),
    'LEVELEDIT Level 1 ELEVATION 4',
  );
  assert.equal(
    levelRenameCommand('Level 1', 'Ground Floor'),
    'LEVELEDIT Level 1 NAME Ground Floor',
  );
  assert.equal(levelDeleteCommand('Level 1'), 'LEVELEDIT Level 1 DELETE');
  for (const invalid of [NaN, Infinity, -Infinity]) {
    assert.equal(levelAddCommand(invalid, 'X'), null);
    assert.equal(levelElevationCommand('X', invalid), null);
  }
  assert.equal(levelElevationCommand('  ', 1), null);
  assert.equal(levelRenameCommand('X', '  '), null);
  assert.equal(levelDeleteCommand(' '), null);
});

test('elevation input parsing is finite-only and empty is not zero', () => {
  assert.equal(parseElevation('0'), 0);
  assert.equal(parseElevation(' 3.5 '), 3.5);
  assert.equal(parseElevation(''), null);
  assert.equal(parseElevation('   '), null);
  assert.equal(parseElevation('abc'), null);
  assert.equal(parseElevation('Infinity'), null);
  assert.equal(parseElevation('NaN'), null);
});

test('rows are sorted by elevation then name without mutating the input', () => {
  const rows = [
    { name: 'B', elevation: 2 },
    { name: 'A', elevation: 2 },
    { name: 'C', elevation: 1 },
  ];
  assert.deepEqual(levelRows(rows).map(row => row.name), ['C', 'A', 'B']);
  assert.deepEqual(rows.map(row => row.name), ['B', 'A', 'C']);
});

test('the level manager is a real tray panel with a mounted body', async () => {
  const panel = BIM_TRAY.find(entry => entry.id === 'bim.levels');
  assert.ok(panel, 'the tray declares the level manager');
  assert.equal(panel.kind, 'bimLevels');
  assert.equal(panel.titleKey, 'bim.panel.levels');
  assert.equal(panel.pendingKey, undefined);
  assert.equal(panel.action, undefined);
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.match(body, /case 'bimLevels': return <BimLevelsBody \/>;/);
  const source = await readModule('domains/bim/BimLevels.tsx');
  for (const command of ['add', 'apply', 'rename', 'remove']) {
    assert.match(source, new RegExp(`shell\\.runCommand\\(${command}\\)`));
  }
  // The list is the host projection, never a local level store. Imported
  // definition levels are listed read-only (`editable: false`).
  assert.match(source, /levelsOf\(shell\.status\)/);
  assert.match(source, /level\.editable/);
  assert.match(source, /bim\.levels\.imported/);
});


test('the panel reads the host levels block and treats an older host omission as empty', () => {
  assert.deepEqual(levelsOf(null), []);
  assert.deepEqual(levelsOf({}), []);
  const levels = [{ name: 'Level 1', elevation: 0, source: 'native', editable: true }];
  assert.deepEqual(levelsOf({ levels }), levels);
});
