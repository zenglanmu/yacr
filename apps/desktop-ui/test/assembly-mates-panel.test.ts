// The assembly Mate PropertyManager contract.
//
// The panel must expose exactly the mate kinds this build implements
// (`MATE COINCIDENT`, `MATE PARALLEL`, `MATE PERPENDICULAR`, `MATE DISTANCE <v>`,
// `MATE ANGLE <deg>`, `MATE LOCK`, `MATE CONCENTRIC`) and state the
// unimplemented ones as pending text. These assertions are pure: they read the
// shared command catalog, the mate-type table and the panel source, so no
// DOM/React rendering is needed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import {
  MATE_TYPE_COMMANDS,
  PENDING_MATE_KINDS,
  mateTypeCommands,
} from '../src/domains/assembly/mate-types.ts';
import { readModule } from './helpers.ts';

test('MATE and DELMATE are catalogued commands', () => {
  const ids = new Set(COMMAND_CATALOG.map(command => command.id));
  assert.ok(ids.has('MATE'), 'MATE');
  assert.ok(ids.has('DELMATE'), 'DELMATE');
});

test('the mate-type selector names the seven implemented kinds in order', () => {
  const rows = mateTypeCommands();
  assert.deepEqual(rows.map(row => row.id), [
    'coincident',
    'parallel',
    'perpendicular',
    'distance',
    'angle',
    'lock',
    'concentric',
  ]);
  assert.deepEqual(rows.map(row => row.command), [
    'MATE COINCIDENT',
    'MATE PARALLEL',
    'MATE PERPENDICULAR',
    'MATE DISTANCE',
    'MATE ANGLE',
    'MATE LOCK',
    'MATE CONCENTRIC',
  ]);
  assert.deepEqual(rows.map(row => row.labelKey), [
    'assembly.mates.apply_coincident',
    'assembly.mates.apply_parallel',
    'assembly.mates.apply_perpendicular',
    'assembly.mates.apply_distance',
    'assembly.mates.apply_angle',
    'assembly.mates.apply_lock',
    'assembly.item.mate_concentric',
  ]);
  assert.deepEqual(rows.map(row => row.value), [null, null, null, 'distance', 'angle', null, null]);
});

test('the selector is one frozen table, not a per-call rebuild', () => {
  assert.equal(mateTypeCommands(), MATE_TYPE_COMMANDS);
  assert.equal(Object.isFrozen(MATE_TYPE_COMMANDS), true);
});

test('tangent has no clickable row while concentric is a real row', () => {
  assert.deepEqual([...PENDING_MATE_KINDS], ['tangent']);
  const ids = new Set(mateTypeCommands().map(row => row.id));
  const labels = new Set(mateTypeCommands().map(row => row.labelKey));
  for (const kind of PENDING_MATE_KINDS) {
    assert.equal(ids.has(kind), false, `no id row for ${kind}`);
    assert.equal(labels.has(`assembly.mates.apply_${kind}`), false, `no label row for ${kind}`);
  }
  for (const row of mateTypeCommands()) {
    assert.equal(
      row.id === 'coincident' || row.id === 'parallel' || row.id === 'perpendicular'
        || row.id === 'distance' || row.id === 'angle' || row.id === 'lock'
        || row.id === 'concentric',
      true,
      row.id,
    );
  }
  const commands = mateTypeCommands().map(row => row.command);
  assert.equal(commands.includes('MATE TANGENT'), false, 'no MATE TANGENT row');
  assert.equal(commands.includes('MATE CONCENTRIC'), true, 'a real MATE CONCENTRIC row');
});

test('the panel wires the selector, the selection rule and the pending sentence', async () => {
  const source = await readModule('domains/assembly/MateList.tsx');
  // The shared selection rule (same helper the shortcut menu uses).
  assert.match(source, /import \{ selectionCount \} from '\.\.\/\.\.\/cad\/selection-wire\.ts';/);
  assert.match(source, /selectionCount\(shell\.status\?\.selection\) === 2/);
  // Seven real apply buttons come from the table; the host keeps the verdict.
  assert.match(source, /mateTypeCommands\(\)\.map/);
  assert.match(source, /disabled=\{!ready\}/);
  // The kind heading, the arity hint and the explicit pending sentence.
  assert.match(source, /t\('assembly\.mates\.kind'\)/);
  assert.match(source, /t\('assembly\.mates\.selection_hint'\)/);
  assert.match(source, /t\('assembly\.mates\.pending'\)/);
  // Existing beats stay: error alert, mate list and DELMATE deletion.
  assert.match(source, /role="alert"/);
  assert.match(source, /'DELMATE'/);
  assert.match(source, /mateKindKey\(row\.token\)/);
  // No fake button for an unimplemented kind.
  for (const kind of ['TANGENT']) {
    assert.equal(source.includes(`MATE ${kind}`), false, kind);
  }
});
