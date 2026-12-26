// The assembly Mate PropertyManager contract.
//
// The panel must expose exactly the mate kinds this build implements
// (`MATE COINCIDENT`, `MATE PARALLEL`, `MATE PERPENDICULAR`, `MATE DISTANCE <v>`,
// `MATE ANGLE <deg>`, `MATE LOCK`, `MATE CONCENTRIC`, `MATE TANGENT`,
// `MATE SYMMETRIC`) and keep
// the pending list empty. These assertions are pure: they read the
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

test('the mate-type selector names the nine implemented kinds in order', () => {
  const rows = mateTypeCommands();
  assert.deepEqual(rows.map(row => row.id), [
    'coincident',
    'parallel',
    'perpendicular',
    'distance',
    'angle',
    'lock',
    'concentric',
    'tangent',
    'symmetric',
  ]);
  assert.deepEqual(rows.map(row => row.command), [
    'MATE COINCIDENT',
    'MATE PARALLEL',
    'MATE PERPENDICULAR',
    'MATE DISTANCE',
    'MATE ANGLE',
    'MATE LOCK',
    'MATE CONCENTRIC',
    'MATE TANGENT',
    'MATE SYMMETRIC',
  ]);
  assert.deepEqual(rows.map(row => row.labelKey), [
    'assembly.mates.apply_coincident',
    'assembly.mates.apply_parallel',
    'assembly.mates.apply_perpendicular',
    'assembly.mates.apply_distance',
    'assembly.mates.apply_angle',
    'assembly.mates.apply_lock',
    'assembly.item.mate_concentric',
    'assembly.item.mate_tangent',
    'assembly.item.mate_symmetric',
  ]);
  assert.deepEqual(rows.map(row => row.value), [null, null, null, 'distance', 'angle', null, null, null, null]);
});

test('the selector is one frozen table, not a per-call rebuild', () => {
  assert.equal(mateTypeCommands(), MATE_TYPE_COMMANDS);
  assert.equal(Object.isFrozen(MATE_TYPE_COMMANDS), true);
});

test('every implemented mate kind is a real row and no pending kind remains', () => {
  assert.deepEqual([...PENDING_MATE_KINDS], []);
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
        || row.id === 'concentric' || row.id === 'tangent' || row.id === 'symmetric',
      true,
      row.id,
    );
  }
  const commands = mateTypeCommands().map(row => row.command);
  assert.equal(commands.includes('MATE TANGENT'), true, 'a real MATE TANGENT row');
  assert.equal(commands.includes('MATE CONCENTRIC'), true, 'a real MATE CONCENTRIC row');
  assert.equal(commands.includes('MATE SYMMETRIC'), true, 'a real MATE SYMMETRIC row');
});

test('the panel wires the selector, the selection rule and the conditional pending sentence', async () => {
  const source = await readModule('domains/assembly/MateList.tsx');
  // The shared selection rule (same helper the shortcut menu uses).
  assert.match(source, /import \{ selectionCount \} from '\.\.\/\.\.\/cad\/selection-wire\.ts';/);
  assert.match(source, /selectionCount\(shell\.status\?\.selection\) === 2/);
  assert.match(source, /selectionCount\(shell\.status\?\.selection\) === 3/);
  assert.match(source, /const symmetricReady = selectionCount/);
  // Nine real apply buttons come from the table; the host keeps the verdict.
  assert.match(source, /mateTypeCommands\(\)\.map/);
  assert.match(source, /disabled=\{row\.id === 'symmetric' \? !symmetricReady : !ready\}/);
  // The kind heading, the arity hint and the pending sentence render only
  // while PENDING_MATE_KINDS is non-empty (it is empty for this build).
  assert.match(source, /t\('assembly\.mates\.kind'\)/);
  assert.match(source, /t\('assembly\.mates\.selection_hint'\)/);
  assert.match(source, /PENDING_MATE_KINDS\.length > 0/);
  assert.match(source, /t\('assembly\.mates\.pending'\)/);
  // Existing beats stay: error alert, mate list and DELMATE deletion.
  assert.match(source, /role="alert"/);
  assert.match(source, /'DELMATE'/);
  assert.match(source, /mateKindKey\(row\.token\)/);
  // The tangent row lives in the shared table, not as a hard-coded panel command.
  assert.equal(source.includes('MATE TANGENT'), false);
  assert.equal(source.includes('MATE SYMMETRIC'), false);
});
