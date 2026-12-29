// Layer States Manager P1 contract: wire normalisation (description/space/raw
// mask/captured layers), typed LAYERSTATE builders for New/Update/Rename plus
// the existing actions, mask-bit helpers, read-back verdicts and the pure
// list/space view model. The component and catalog parity suite lives in
// layer-states-ui.test.ts.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog } from './helpers.ts';
import {
  LAYER_STATES_COMMAND,
  LAYER_STATE_MANAGER_ACTIONS,
  LAYER_STATE_MASK_ALL,
  LAYER_STATE_PROPERTY_BITS,
  LAYER_STATE_PROPERTY_COUNT,
  LAYER_STATE_PROPERTY_LABEL_KEYS,
  LAYER_STATE_RESTORE_OPTION_LABEL_KEYS,
  LAYERSTATE_COMMAND,
  confirmLayerStateExportStatus,
  confirmLayerStateImport,
  confirmLayerStateImportStatus,
  confirmLayerStateRename,
  confirmLayerStateRestore,
  confirmLayerStateUpdate,
  findLayerStateRow,
  isLayerStateError,
  layerStateExportCommand,
  layerStateImportCommand,
  layerStateMaskHasBit,
  layerStateMaskUnknownBits,
  layerStateRenameCommand,
  layerStateRestoreCommand,
  layerStateRowReportsMask,
  layerStateSaveCommand,
  layerStateCommand,
  layerStateUpdateCommand,
  normalizeLayerStateDescription,
  parseLayerStateFileStatus,
  parseLayerStatesAnswer,
  toggleLayerStateMaskBit,
} from '../src/layers/layer-states.ts';
import { isLayerStateArgument } from '../src/commands/argument-3d-and-leader-grammar.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  LAYER_STATE_EMPTY_CELL,
  LAYER_STATE_LIST_COLUMN_KEYS,
  layerStateSpaceLabelKey,
} from '../src/layers/layer-states-view.ts';
import { en, layerRow, liveLayerRow, savedStateRow, zh } from "./host-answer.ts";

test('Rename read-back requires in-place rename with the same layers and metadata', () => {
  const before = {
    states: [
      { name: 'Plan A', layerCount: 3, description: 'notes', restoreMask: 5, spaceRaw: 1 },
      { name: 'Plan B', layerCount: 2, description: '', restoreMask: 2047, spaceRaw: 0 },
    ],
    cap: 32,
  };
  const after = {
    states: [
      { name: 'Plan C', layerCount: 3, description: 'notes', restoreMask: 5, spaceRaw: 1 },
      before.states[1],
    ],
    cap: 32,
  };
  assert.deepEqual(
    confirmLayerStateRename(before, after, 'Plan A', 'Plan C'),
    { kind: 'ok', name: 'Plan C', layerCount: 3 },
  );
  // Case-only rename is a real in-place rename.
  assert.deepEqual(
    confirmLayerStateRename(before, {
      states: [
        { ...before.states[0], name: 'PLAN A' },
        before.states[1],
      ],
      cap: 32,
    }, 'Plan A', 'PLAN A'),
    { kind: 'ok', name: 'PLAN A', layerCount: 3 },
  );
  assert.deepEqual(
    confirmLayerStateRename(before, after, 'Missing', 'Plan C'),
    { kind: 'missing_old' },
  );
  assert.deepEqual(
    confirmLayerStateRename(before, before, 'Plan A', 'Plan C'),
    { kind: 'missing_new' },
  );
  assert.deepEqual(
    confirmLayerStateRename(before, {
      states: [...after.states, before.states[0]],
      cap: 32,
    }, 'Plan A', 'Plan C'),
    { kind: 'old_still_listed' },
  );
  assert.deepEqual(
    confirmLayerStateRename(before, {
      states: [{ ...after.states[0], layerCount: 4 }, after.states[1]],
      cap: 32,
    }, 'Plan A', 'Plan C'),
    { kind: 'count_mismatch', layerCount: 4, expected: 3 },
  );
  assert.deepEqual(
    confirmLayerStateRename(before, {
      states: [after.states[1], after.states[0]],
      cap: 32,
    }, 'Plan A', 'Plan C'),
    { kind: 'order_changed', layerCount: 3 },
  );
  assert.deepEqual(
    confirmLayerStateRename(before, {
      states: [{ ...after.states[0], description: 'changed' }, after.states[1]],
      cap: 32,
    }, 'Plan A', 'Plan C'),
    { kind: 'metadata_mismatch', layerCount: 3 },
  );
});

test('Import/Export build one quoted LAYERSTATE line and require the host status + read-back', () => {
  assert.equal(
    layerStateExportCommand('Plan A', '/tmp/plan a.las'),
    'LAYERSTATE EXPORT "Plan A" "/tmp/plan a.las"',
  );
  assert.equal(layerStateImportCommand('/tmp/plan.las', false), 'LAYERSTATE IMPORT "/tmp/plan.las"');
  assert.equal(
    layerStateImportCommand('/tmp/plan.las', true),
    'LAYERSTATE IMPORT "/tmp/plan.las" REPLACE',
  );
  for (const bad of ['', '   ', 'plan.txt', 'a\nb.las', 'a"b.las', null, undefined, 42]) {
    assert.equal(layerStateExportCommand('Plan A', bad), null, String(bad));
    assert.equal(layerStateImportCommand(bad, false), null, String(bad));
  }
  assert.equal(layerStateExportCommand('A"B', '/tmp/x.las'), null);
  assert.deepEqual(
    parseLayerStateFileStatus('layerstate.exported: {"name":"Plan A","path":"/tmp/a.las","bytes":123}'),
    { kind: 'exported', name: 'Plan A', path: '/tmp/a.las', bytes: 123 },
  );
  assert.deepEqual(
    parseLayerStateFileStatus('layerstate.imported: {"name":"Plan A","path":"/tmp/a.las","replace":true}'),
    { kind: 'imported', name: 'Plan A', path: '/tmp/a.las', replace: true },
  );
  for (const bad of [
    '', 'layerstate.exported: {', 'layerstate.exported: {"name":"A"}',
    'layerstate.exported: {"name":"A","path":"/x","bytes":-1}',
    'layerstate.imported: {"name":"A","path":"/x","replace":"yes"}',
    'layerstate.exported: []', null,
  ]) {
    assert.equal(parseLayerStateFileStatus(bad), null, String(bad));
  }
  assert.deepEqual(
    confirmLayerStateExportStatus(
      'layerstate.exported: {"name":"Plan A","path":"/tmp/a.las","bytes":9}', 'Plan A', '/tmp/a.las',
    ),
    { kind: 'ok', bytes: 9 },
  );
  assert.deepEqual(
    confirmLayerStateExportStatus(
      'layerstate.exported: {"name":"Other","path":"/tmp/a.las","bytes":9}', 'Plan A', '/tmp/a.las',
    ),
    { kind: 'none' },
  );
  assert.deepEqual(
    confirmLayerStateImportStatus(
      'layerstate.imported: {"name":"Plan A","path":"/tmp/a.las","replace":false}', '/tmp/a.las', false,
    ),
    { kind: 'ok', name: 'Plan A' },
  );
  assert.deepEqual(
    confirmLayerStateImportStatus(
      'layerstate.imported: {"name":"Plan A","path":"/tmp/a.las","replace":true}', '/tmp/a.las', false,
    ),
    { kind: 'none' },
  );
  const before = { states: [{ name: 'Plan B', layerCount: 2 }], cap: 32 };
  assert.deepEqual(
    confirmLayerStateImport(before, {
      states: [{ name: 'Plan B', layerCount: 2 }, { name: 'Plan A', layerCount: 3 }],
      cap: 32,
    }, 'Plan A', false),
    { kind: 'ok', layerCount: 3 },
  );
  const beforeWithA = {
    states: [{ name: 'Plan A', layerCount: 2 }, { name: 'Plan B', layerCount: 2 }],
    cap: 32,
  };
  assert.deepEqual(
    confirmLayerStateImport(beforeWithA, beforeWithA, 'Plan A', false),
    { kind: 'conflict' },
  );
  assert.deepEqual(
    confirmLayerStateImport(before, beforeWithA, 'Plan A', true),
    { kind: 'not_newest', layerCount: 2 },
  );
  assert.deepEqual(
    confirmLayerStateImport(before, { states: [{ name: 'Plan B', layerCount: 2 }], cap: 32 }, 'Plan A', true),
    { kind: 'missing' },
  );
});

test('findLayerStateRow resolves the exact stored name and never guesses', () => {
  const answer = { states: [{ name: 'Plan A', layerCount: 2 }], cap: 32 };
  assert.deepEqual(findLayerStateRow(answer, ' Plan A '), { name: 'Plan A', layerCount: 2 });
  assert.equal(findLayerStateRow(answer, 'plan a'), null);
  assert.equal(findLayerStateRow(answer, 'Plan'), null);
  assert.equal(findLayerStateRow(answer, ''), null);
  assert.equal(findLayerStateRow(answer, null), null);
  assert.equal(findLayerStateRow({ states: [], cap: 0 }, 'Plan A'), null);
});

test('the restore-option and 11-property lists follow the official order', () => {
  assert.deepEqual(
    LAYER_STATE_PROPERTY_LABEL_KEYS.map(key => en[key]),
    [
      'On / Off', 'Frozen / Thawed', 'Visibility in Current VP', 'Locked / Unlocked',
      'Plot / No Plot', 'Color', 'Linetype', 'Lineweight', 'Transparency', 'Plot Style',
      'New VP Frozen / Thawed',
    ],
  );
  assert.equal(LAYER_STATE_PROPERTY_LABEL_KEYS.length, 11);
  assert.deepEqual(
    LAYER_STATE_RESTORE_OPTION_LABEL_KEYS.map(key => en[key]),
    ['Turn off layers not found in layer state', 'Apply properties as viewport overrides'],
  );
  for (const key of [...LAYER_STATE_PROPERTY_LABEL_KEYS, ...LAYER_STATE_RESTORE_OPTION_LABEL_KEYS]) {
    assert.ok(zh[key]?.trim(), `zh ${key}`);
    assert.ok(en[key]?.trim(), `en ${key}`);
  }
});

test('the local LAYERSTATE grammar admits all real options and the text tail keeps its case', () => {
  for (const good of [
    'LIST', 'SAVE Plan A', 'RESTORE Plan A', 'DELETE Plan A',
    'EXPORT "Plan A" "/tmp/plan a.las"', 'IMPORT "/tmp/plan.las" REPLACE',
    'UPDATE "Plan A" DESCRIPTION "note one" MASK 5',
    'RENAME "Plan A" "Plan B"',
  ]) {
    assert.equal(isLayerStateArgument(good), true, good);
  }
  for (const bad of ['', 'BOGUS', 'LIST extra', 'SAVE', 'UPDATE', 'RENAME']) {
    assert.equal(isLayerStateArgument(bad), false, bad);
  }
  const line = 'LAYERSTATE UPDATE "Plan A" DESCRIPTION "Note One" MASK 5';
  const split = splitCommandText(line);
  assert.equal(commandTextForHost(split, line), line, 'user data keeps its spelling');
  const plain = 'LAYERSTATE SAVE Plan A';
  assert.equal(commandTextForHost(splitCommandText(plain), plain), plain);
  assert.equal(commandTextForHost(splitCommandText('LAYERSTATESAVE Plan A'), 'LAYERSTATESAVE Plan A'), 'LAYERSTATESAVE Plan A');
});

test('the list columns follow the official order and raw space values become readable labels', () => {
  assert.deepEqual(
    LAYER_STATE_LIST_COLUMN_KEYS.map(key => en[key]),
    ['Name', 'Space', 'Same as DWG', 'Description'],
  );
  for (const key of LAYER_STATE_LIST_COLUMN_KEYS) {
    assert.ok(zh[key]?.trim(), `zh ${key}`);
    assert.ok(en[key]?.trim(), `en ${key}`);
  }
  assert.equal(layerStateSpaceLabelKey(0), 'layers.states.space.model');
  assert.equal(en[layerStateSpaceLabelKey(0)], 'Model');
  assert.equal(layerStateSpaceLabelKey(1), 'layers.states.space.layout');
  assert.equal(en[layerStateSpaceLabelKey(1)], 'Layout');
  assert.equal(layerStateSpaceLabelKey(undefined), null);
  assert.equal(layerStateSpaceLabelKey(2), null);
  assert.equal(LAYER_STATE_EMPTY_CELL, '—');
});
