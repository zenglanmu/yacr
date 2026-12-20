// Layer States Manager P1 contract: wire normalisation (description/space/raw
// mask/captured layers), typed LAYERSTATE builders for New/Update/Rename plus
// the existing actions, mask-bit helpers, read-back verdicts, the Manager and
// Edit dialogs read as source (no DOM), and bilingual catalog keys.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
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

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const layerRow = (overrides = {}) => ({
  layerId: 3,
  name: 'WALLS',
  off: true,
  frozen: false,
  frozenInNewViewport: false,
  locked: true,
  xrefDependent: false,
  plottable: true,
  colorAci: 1,
  colorRgb: [255, 0, 0],
  linetype: 'Continuous',
  lineweight: -1,
  opacity: 1,
  plotStyle: null,
  ...overrides,
});

test('the host answer normalises metadata, layers and legacy defaults', () => {
  assert.equal(LAYER_STATES_COMMAND, 'cad_layer_states');
  const answer = parseLayerStatesAnswer({
    states: [
      {
        name: 'Plan A',
        layerCount: 1,
        description: 'note one',
        restoreMask: 5,
        spaceRaw: 1,
        layers: [layerRow()],
      },
      { name: 'Legacy', layerCount: 0 },
      { name: '  Plan C  ', layerCount: 3 },
      { name: 'Plan A', layerCount: 9 },
      { name: '', layerCount: 2 },
      { name: 'Bad count', layerCount: -1 },
      { name: 'Bad desc', layerCount: 1, description: 7 },
      { name: 'Bad mask', layerCount: 1, restoreMask: Number.NaN },
      { name: 'Bad space', layerCount: 1, spaceRaw: 2 },
      { name: 'Bad layers', layerCount: 1, layers: 'x' },
      { name: 'Bad layer row', layerCount: 1, layers: [{ layerId: -1 }] },
      { layerCount: 2 },
      'not-a-row',
    ],
    cap: 32,
  });
  assert.deepEqual(answer.states, [
    {
      name: 'Plan A',
      layerCount: 1,
      description: 'note one',
      restoreMask: 5,
      spaceRaw: 1,
      layers: [layerRow()],
    },
    // A legacy answer without a mask field normalises to the full mask; the
    // presence tracker tells the dialog not to send it the RESTORE MASK form.
    { name: 'Legacy', layerCount: 0, description: '', restoreMask: LAYER_STATE_MASK_ALL, spaceRaw: 0, layers: [] },
    { name: 'Plan C', layerCount: 3, description: '', restoreMask: LAYER_STATE_MASK_ALL, spaceRaw: 0, layers: [] },
  ]);
  assert.equal(answer.cap, 32);
  assert.equal(layerStateRowReportsMask(answer.states[0]), true);
  assert.equal(layerStateRowReportsMask(answer.states[1]), false);
  assert.equal(layerStateRowReportsMask(answer.states[2]), false);
  assert.equal(answer.states[1]?.restoreMask, LAYER_STATE_MASK_ALL);
  // Malformed/absent answers never invent a state or cap.
  assert.deepEqual(parseLayerStatesAnswer(null), { states: [], cap: 0 });
  assert.deepEqual(parseLayerStatesAnswer({ states: 'x', cap: -1 }), { states: [], cap: 0 });
});

test('LAYERSTATE plain lines trim names, preserve spaces and refuse bad names', () => {
  assert.equal(LAYERSTATE_COMMAND, 'LAYERSTATE');
  assert.equal(layerStateCommand('save', '  Plan A  '), 'LAYERSTATE SAVE Plan A');
  assert.equal(layerStateCommand('restore', 'Plan A'), 'LAYERSTATE RESTORE Plan A');
  assert.equal(layerStateCommand('delete', 'Plan B'), 'LAYERSTATE DELETE Plan B');
  for (const bad of ['', '   ', '\n', 'A\nB', 'A\tB', null, undefined, 42, {}]) {
    assert.equal(layerStateCommand('save', bad), null, String(bad));
  }
  assert.equal(layerStateCommand('save', 'A B'), 'LAYERSTATE SAVE A B');
});

test('New/Update/Rename build the quoted metadata and rename lines', () => {
  assert.equal(
    layerStateSaveCommand('  Plan A  ', '  note one  ', 5),
    'LAYERSTATE SAVE "Plan A" DESCRIPTION "note one" MASK 5',
  );
  assert.equal(
    layerStateSaveCommand('Plan A', '', LAYER_STATE_MASK_ALL),
    'LAYERSTATE SAVE "Plan A" DESCRIPTION "" MASK 2047',
  );
  assert.equal(
    layerStateUpdateCommand('Plan A', 'note one', 0),
    'LAYERSTATE UPDATE "Plan A" DESCRIPTION "note one" MASK 0',
  );
  assert.equal(
    layerStateRenameCommand('  Plan A  ', 'Plan B'),
    'LAYERSTATE RENAME "Plan A" "Plan B"',
  );
  for (const bad of ['', '   ', 'A\nB', 'A\tB', 'A"B', null, undefined, 42, {}]) {
    assert.equal(layerStateSaveCommand(bad, 'note', 1), null, String(bad));
    assert.equal(layerStateUpdateCommand(bad, 'note', 1), null, String(bad));
    assert.equal(layerStateRenameCommand(bad, 'Plan B'), null, String(bad));
    assert.equal(layerStateRenameCommand('Plan A', bad), null, String(bad));
  }
  assert.equal(layerStateSaveCommand('Plan A', 'A"B', 1), null);
  assert.equal(layerStateUpdateCommand('Plan A', 'A\nB', 1), null);
  // The mask is any signed 32-bit integer (an imported raw mask may carry
  // bits outside the 11 exposed properties and must round-trip).
  assert.equal(
    layerStateUpdateCommand('Plan A', 'note', -2147483648),
    'LAYERSTATE UPDATE "Plan A" DESCRIPTION "note" MASK -2147483648',
  );
  for (const bad of [1.5, Number.NaN, 2147483648, '5', null]) {
    assert.equal(layerStateUpdateCommand('Plan A', 'note', bad), null, String(bad));
  }
});

test('descriptions trim and reject control characters and quotes', () => {
  assert.equal(normalizeLayerStateDescription('  note one  '), 'note one');
  assert.equal(normalizeLayerStateDescription('   '), '');
  assert.equal(normalizeLayerStateDescription(''), '');
  for (const bad of ['a\nb', 'a\tb', 'a"b', null, undefined, 42]) {
    assert.equal(normalizeLayerStateDescription(bad), null, String(bad));
  }
});

test('the restore-mask helpers use the official bits and preserve unknown bits', () => {
  assert.equal(LAYER_STATE_MASK_ALL, 0x7ff);
  assert.equal(LAYER_STATE_PROPERTY_COUNT, 11);
  assert.equal(LAYER_STATE_PROPERTY_LABEL_KEYS.length, 11);
  assert.deepEqual(
    LAYER_STATE_PROPERTY_BITS,
    [0x001, 0x002, 0x200, 0x004, 0x008, 0x020, 0x040, 0x080, 0x400, 0x100, 0x010],
  );
  assert.equal(
    LAYER_STATE_PROPERTY_BITS.reduce((all, bit) => all | bit, 0),
    LAYER_STATE_MASK_ALL,
    'the 11 bits cover the whole mask',
  );
  assert.equal(layerStateMaskHasBit(LAYER_STATE_MASK_ALL, 0), true);
  assert.equal(layerStateMaskHasBit(LAYER_STATE_MASK_ALL, 10), true);
  assert.equal(layerStateMaskHasBit(0, 0), false);
  // 5 = 0x001 On/Off + 0x004 Locked; display index 2 (current-VP 0x200) is off.
  assert.equal(layerStateMaskHasBit(5, 0), true);
  assert.equal(layerStateMaskHasBit(5, 1), false);
  assert.equal(layerStateMaskHasBit(5, 2), false);
  assert.equal(layerStateMaskHasBit(5, 3), true);
  assert.equal(layerStateMaskHasBit(5, 11), false);
  assert.equal(layerStateMaskHasBit(5, -1), false);
  assert.equal(toggleLayerStateMaskBit(5, 1), 7);
  assert.equal(toggleLayerStateMaskBit(7, 1), 5);
  assert.equal(toggleLayerStateMaskBit(0, 10), 0x010, 'New VP Frozen is bit 4');
  assert.equal(toggleLayerStateMaskBit(0, 2), 0x200, 'Current VP visibility is bit 9');
  assert.equal(toggleLayerStateMaskBit(0, 9), 0x100, 'Plot Style is bit 8');
  assert.equal(toggleLayerStateMaskBit(0, 8), 0x400, 'Transparency is bit 10');
  // Unknown upper bits survive a toggle and are reported as such.
  assert.equal(layerStateMaskUnknownBits(LAYER_STATE_MASK_ALL), 0);
  assert.equal(layerStateMaskUnknownBits(0x800), 0x800);
  assert.equal(toggleLayerStateMaskBit(0x800 | 5, 1), 0x800 | 7);
  assert.equal(layerStateMaskUnknownBits(toggleLayerStateMaskBit(0x800 | 5, 1)), 0x800);
  assert.equal(toggleLayerStateMaskBit(5, 11), 5, 'out-of-range index is unchanged');
  assert.equal(toggleLayerStateMaskBit(5.5, 1), 5.5, 'non-integer mask is unchanged');
});

test('RESTORE MASK builds the quoted mask line and refuses bad names or masks', () => {
  assert.equal(
    layerStateRestoreCommand('  Plan A  ', 32),
    'LAYERSTATE RESTORE "Plan A" MASK 32',
  );
  assert.equal(
    layerStateRestoreCommand('Plan A', LAYER_STATE_MASK_ALL),
    'LAYERSTATE RESTORE "Plan A" MASK 2047',
  );
  assert.equal(
    layerStateRestoreCommand('Plan A', -2147483648),
    'LAYERSTATE RESTORE "Plan A" MASK -2147483648',
  );
  for (const bad of ['', '   ', 'A\nB', 'A"B', null, undefined, 42, {}]) {
    assert.equal(layerStateRestoreCommand(bad, 1), null, String(bad));
  }
  for (const bad of [1.5, Number.NaN, 2147483648, '32', null]) {
    assert.equal(layerStateRestoreCommand('Plan A', bad), null, String(bad));
  }
  // The local grammar admits the new RESTORE form and keeps its text.
  const line = 'LAYERSTATE RESTORE "Plan A" MASK 32';
  assert.equal(isLayerStateArgument('RESTORE "Plan A" MASK 32'), true);
  assert.equal(commandTextForHost(splitCommandText(line), line), line);
});

const liveLayerRow = (overrides = {}) => ({
  name: 'WALLS',
  off: true,
  frozen: false,
  locked: true,
  plottable: true,
  color: { aci: 1, rgb: '#ff0000' },
  linetype: 'Continuous',
  lineweight: 'ByLayer',
  transparency: '0',
  ...overrides,
});

const savedStateRow = (overrides = {}) => ({
  name: 'Plan A',
  layerCount: 1,
  description: '',
  restoreMask: LAYER_STATE_MASK_ALL,
  spaceRaw: 0,
  layers: [layerRow()],
  ...overrides,
});

test('confirmLayerStateRestore verifies only the checked live properties', () => {
  // Matches every checked, live-readable property: On/Off, Frozen, Locked,
  // Plot, Color, Linetype, Lineweight and Transparency (8 of 11).
  assert.deepEqual(
    confirmLayerStateRestore(savedStateRow(), [liveLayerRow()], LAYER_STATE_MASK_ALL),
    { kind: 'ok', checked: 8, layers: 1 },
  );
  // Only the color bit: a different locked value is unchecked and must not fail.
  assert.deepEqual(
    confirmLayerStateRestore(
      savedStateRow({ restoreMask: 0x020 }),
      [liveLayerRow({ locked: false })],
      0x020,
    ),
    { kind: 'ok', checked: 1, layers: 1 },
  );
  // Checked color mismatch is reported with the layer and property label key.
  assert.deepEqual(
    confirmLayerStateRestore(
      savedStateRow(),
      [liveLayerRow({ color: { aci: 4, rgb: '#00ff00' } })],
      0x020,
    ),
    {
      kind: 'property_mismatch',
      layer: 'WALLS',
      propertyKey: 'layers.states.prop.color',
      expected: '1:#ff0000',
      actual: '4:#00ff00',
    },
  );
  // Lineweight and transparency compare in the live read's own vocabulary.
  assert.deepEqual(
    confirmLayerStateRestore(
      savedStateRow({ layers: [layerRow({ lineweight: -3, opacity: 1 })] }),
      [liveLayerRow({ lineweight: 'Default', transparency: '0' })],
      LAYER_STATE_MASK_ALL,
    ),
    { kind: 'ok', checked: 8, layers: 1 },
  );
  assert.deepEqual(
    confirmLayerStateRestore(
      savedStateRow({ layers: [layerRow({ opacity: 0.5 })] }),
      [liveLayerRow({ transparency: '0' })],
      0x400,
    ),
    {
      kind: 'property_mismatch',
      layer: 'WALLS',
      propertyKey: 'layers.states.prop.transparency',
      expected: '50',
      actual: '0',
    },
  );
  // A saved row whose layer is gone (name null) is skipped like the host does.
  assert.deepEqual(
    confirmLayerStateRestore(
      savedStateRow({
        layers: [layerRow({ layerId: 9, name: null }), layerRow()],
      }),
      [liveLayerRow()],
      LAYER_STATE_MASK_ALL,
    ),
    { kind: 'ok', checked: 8, layers: 1 },
  );
  // No checkable property (current-VP visibility, plot style or New VP only)
  // is never an assumed success.
  for (const mask of [0x200, 0x100, 0x010]) {
    assert.deepEqual(
      confirmLayerStateRestore(savedStateRow({ restoreMask: mask }), [liveLayerRow()], mask),
      { kind: 'unverified', checked: 0, reason: 'no_checkable_property' },
    );
  }
  assert.deepEqual(
    confirmLayerStateRestore(savedStateRow({ layers: [] }), [liveLayerRow()], LAYER_STATE_MASK_ALL),
    { kind: 'unverified', checked: 0, reason: 'no_layers' },
  );
  assert.deepEqual(
    confirmLayerStateRestore(
      savedStateRow({ layers: [layerRow({ layerId: 9, name: null })] }),
      [liveLayerRow()],
      LAYER_STATE_MASK_ALL,
    ),
    { kind: 'unverified', checked: 8, reason: 'no_layers' },
  );
  // A saved row still named but absent from the live read is an honest failure.
  assert.deepEqual(
    confirmLayerStateRestore(savedStateRow(), [], LAYER_STATE_MASK_ALL),
    { kind: 'missing_layer', layer: 'WALLS' },
  );
});

test('only layer-state host reasons are treated as dialog errors', () => {
  assert.equal(isLayerStateError('layerstate.unknown_name: no named layer state is called X'), true);
  assert.equal(isLayerStateError('layerstate.name_conflict: ...'), true);
  assert.equal(isLayerStateError('layerstate.description_control: ...'), true);
  assert.equal(isLayerStateError('layerstate.dangling_layer: ...'), true);
  assert.equal(isLayerStateError('unsupported-runtime: layerStates'), true);
  assert.equal(isLayerStateError('unsupported-runtime: layerstate-export ...'), true);
  assert.equal(isLayerStateError('unsupported-runtime: layerstate-import ...'), true);
  assert.equal(isLayerStateError('layerstate.exported: {"name":"A","path":"/x.las","bytes":3}'), false);
  assert.equal(isLayerStateError('layerstate.imported: {"name":"A","path":"/x.las","replace":false}'), false);
  assert.equal(isLayerStateError('layer.in_use: ...'), false);
  assert.equal(isLayerStateError(''), false);
  assert.equal(isLayerStateError(null), false);
});

test('the manager lists the official buttons in order and marks real and read-only entries', () => {
  assert.deepEqual(
    LAYER_STATE_MANAGER_ACTIONS.map(action => action.id),
    ['new', 'update', 'edit', 'rename', 'delete', 'import', 'export'],
  );
  assert.deepEqual(
    LAYER_STATE_MANAGER_ACTIONS.map(action => en[action.labelKey]),
    ['New...', 'Update', 'Edit...', 'Rename', 'Delete', 'Import...', 'Export...'],
  );
  // Rename is real now; Edit opens the read-only captured-layer dialog (shell);
  // no list-side action stays pending.
  assert.deepEqual(
    LAYER_STATE_MANAGER_ACTIONS.filter(action => action.kind === 'real').map(action => action.id),
    ['new', 'update', 'rename', 'delete', 'import', 'export'],
  );
  assert.deepEqual(
    LAYER_STATE_MANAGER_ACTIONS.filter(action => action.kind === 'shell').map(action => action.id),
    ['edit'],
  );
  assert.deepEqual(
    LAYER_STATE_MANAGER_ACTIONS.filter(action => action.kind === 'pending').map(action => action.id),
    [],
  );
  for (const action of LAYER_STATE_MANAGER_ACTIONS) {
    assert.ok(zh[action.labelKey]?.trim(), `zh label ${action.labelKey}`);
    assert.ok(en[action.labelKey]?.trim(), `en label ${action.labelKey}`);
    assert.equal(action.real, undefined, `${action.id} carries no stale boolean`);
    assert.equal(action.pendingKey, null, `${action.id} has no pending sentence`);
  }
});

test('Update read-back checks newest position, layer count, description and mask', () => {
  const answer = (states, cap = 32) => ({ states, cap });
  const row = (name, extra = {}) => ({ name, layerCount: 6, ...extra });
  assert.deepEqual(
    confirmLayerStateUpdate('Plan A', 6, answer([row('Plan B', { layerCount: 3 }), row('Plan A')])),
    { kind: 'ok', layerCount: 6 },
  );
  assert.deepEqual(
    confirmLayerStateUpdate(
      'Plan A',
      null,
      answer([row('Plan A', { description: 'note', restoreMask: 5 })]),
      'note',
      5,
    ),
    { kind: 'ok', layerCount: 6 },
  );
  assert.deepEqual(
    confirmLayerStateUpdate('Plan A', 6, answer([row('Plan B', { layerCount: 3 })])),
    { kind: 'missing' },
  );
  assert.deepEqual(
    confirmLayerStateUpdate('Plan A', 6, answer([row('Plan A'), row('Plan B', { layerCount: 3 })])),
    { kind: 'not_newest', layerCount: 6 },
  );
  assert.deepEqual(
    confirmLayerStateUpdate('Plan A', 6, answer([row('Plan A', { layerCount: 5 })])),
    { kind: 'count_mismatch', layerCount: 5, expected: 6 },
  );
  assert.deepEqual(
    confirmLayerStateUpdate('Plan A', 6, answer([row('Plan A', { description: 'old' })]), 'new'),
    { kind: 'description_mismatch', layerCount: 6, description: 'old', expected: 'new' },
  );
  assert.deepEqual(
    confirmLayerStateUpdate(
      'Plan A',
      6,
      answer([row('Plan A', { description: 'note', restoreMask: 5 })]),
      'note',
      7,
    ),
    { kind: 'mask_mismatch', layerCount: 6, mask: 5, expected: 7 },
  );
  // Non-integer expected count / absent metadata on old answers are tolerated.
  assert.deepEqual(
    confirmLayerStateUpdate('Plan A', Number.NaN, answer([row('Plan A', { layerCount: 5 })])),
    { kind: 'ok', layerCount: 5 },
  );
  assert.deepEqual(
    confirmLayerStateUpdate('Plan A', null, answer([row('Plan A')]), '', LAYER_STATE_MASK_ALL),
    { kind: 'ok', layerCount: 6 },
  );
});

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

test('the dialog reads cad_layer_states, writes via the shared funnel and is a portalled modal', async () => {
  const dialog = await readModule('components/LayerStatesDialog.tsx');
  assert.ok((await readModule('layers/layer-states.ts')).includes("export const LAYER_STATES_COMMAND = 'cad_layer_states'"));
  assert.ok(dialog.includes('readLayerStates(invoke)'));
  assert.ok(dialog.includes('shell.submitCommand(line)'), 'writes stay on the one command funnel');
  assert.ok(dialog.includes("import { createPortal } from 'react-dom'"));
  assert.ok(dialog.includes('document.body'));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="layer-states-title"'));
  assert.ok(dialog.includes('aria-describedby="layer-states-hint"'));
  assert.ok(dialog.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(dialog.includes("event.key !== 'Escape'"));
  assert.ok(dialog.includes('event.stopPropagation()'));
  assert.ok(dialog.includes('confirmDelete'), 'delete is a two-step confirmation inside the dialog');
  assert.ok(dialog.includes('void runSave()'));
  assert.ok(dialog.includes('runRestoreOrDelete(\'restore\''), 'double-click/row restore shares the action path');
  assert.ok(dialog.includes('runRestoreOrDelete(\'delete\''));
  assert.ok(dialog.includes('onChanged?.()'));
  assert.ok(dialog.includes("t('layers.states.read_failed'"));
  assert.ok(dialog.includes("t('layers.states.write_failed'"));
  assert.ok(dialog.includes('nameRef.current?.focus?.({ preventScroll: true })'));
  assert.ok(dialog.includes('if (loading || initialFocusDone.current) return;'), 'focus lands after loading enables the field');
  assert.ok(dialog.includes('const focusNewState = useCallback('));
  assert.ok(dialog.includes('nameRef.current?.select?.()'));
  assert.ok(dialog.includes('onClick={focusNewState}'));
});

test('the Manager shows real metadata columns and writes description/mask via New/Update', async () => {
  const dialog = await readModule('components/LayerStatesDialog.tsx');
  const wire = await readModule('layers/layer-states.ts');
  // Columns and row cells come from the host answer, never invented values.
  for (const key of ['layers.states.col_layers', 'layers.states.col_description', 'layers.states.col_space']) {
    assert.ok(dialog.includes(`t('${key}')`), `column ${key}`);
  }
  assert.ok(dialog.includes("t('layers.states.space_raw_value'"));
  assert.ok(dialog.includes('row.spaceRaw ?? 0'));
  assert.ok(dialog.includes('row.description'));
  assert.equal(dialog.includes('>Model<'), false, 'the raw space cell is never labelled Model');
  assert.equal(dialog.includes('>Layout<'), false, 'the raw space cell is never labelled Layout');
  // New/Update metadata builder and expected read-back.
  assert.ok(wire.includes('export function layerStateSaveCommand('));
  assert.ok(wire.includes('export function layerStateUpdateCommand('));
  assert.ok(dialog.includes('id="layer-states-description"'));
  assert.ok(dialog.includes('descriptionDraft'));
  assert.ok(dialog.includes('layerStateSaveCommand(name, description, maskDraft)'));
  assert.ok(dialog.includes('layerStateUpdateCommand(name, description, maskDraft)'));
  assert.ok(dialog.includes('normalizeLayerStateDescription(descriptionDraft)'));
  assert.ok(dialog.includes('confirmLayerStateUpdate(name, await liveLayerCount(invoke), latest, description, maskDraft)'));
  assert.ok(dialog.includes("t('layers.states.description_invalid'"));
  assert.ok(dialog.includes("t('layers.states.update_metadata_mismatch'"));
  assert.ok(dialog.includes("'layers.states.save_unconfirmed'"));
  assert.ok(wire.includes('refreshLayers(invoke)'), 'the live layer count cross-checks the snapshot size');
  // The 11 property checkboxes mirror and write the real restore-mask bits.
  assert.ok(dialog.includes('LAYER_STATE_PROPERTY_LABEL_KEYS.map((key, index)'));
  assert.ok(dialog.includes('checked={layerStateMaskHasBit(maskDraft, index)}'));
  assert.ok(dialog.includes('toggleLayerStateMaskBit(mask, index)'));
  assert.ok(dialog.includes('setMaskDraft(LAYER_STATE_MASK_ALL)'));
  assert.ok(dialog.includes('setMaskDraft(0)'));
  assert.ok(dialog.includes('layerStateMaskUnknownBits(maskDraft)'));
  assert.ok(dialog.includes("t('layers.states.mask_note'"));
  assert.ok(dialog.includes("t('layers.states.mask_unknown_bits'"));
  // Restore options stay disabled pending with their own sentence.
  assert.ok(dialog.includes('LAYER_STATE_RESTORE_OPTION_LABEL_KEYS.map('));
  assert.ok(dialog.includes("t('layers.states.pending_restore_options')"));
  // Restore is mask-aware: the checkboxes gate the host write and the result is
  // verified from the live layer table; an older host without a mask field only
  // gets the plain full-snapshot restore.
  assert.ok(dialog.includes('layerStateRestoreCommand(name, maskDraft)'));
  assert.ok(dialog.includes('restoreLayerStateAndConfirm(invoke, row, maskDraft)'));
  assert.ok(dialog.includes('layerStateRowReportsMask(row)'));
  assert.ok(dialog.includes("t('layers.states.restore_mask_unsupported_host'"));
  assert.ok(dialog.includes("t('layers.states.restore_mismatch'"));
  assert.ok(dialog.includes("t('layers.states.restore_missing_layer'"));
  assert.ok(dialog.includes("t('layers.states.restore_unconfirmed'"));
  assert.ok(wire.includes('export function confirmLayerStateRestore('));
  assert.ok(wire.includes('export function layerStateRestoreCommand('));
});

test('Rename is a real inline form confirmed by the host read-back', async () => {
  const dialog = await readModule('components/LayerStatesDialog.tsx');
  const wire = await readModule('layers/layer-states.ts');
  assert.ok(wire.includes('export function layerStateRenameCommand('));
  assert.ok(dialog.includes('layerStateRenameCommand(oldName, newName)'));
  assert.ok(dialog.includes('confirmLayerStateRename(before, latest, oldName, newName)'));
  assert.ok(dialog.includes('id="layer-states-rename"'));
  assert.ok(dialog.includes('ref={renameRef}'));
  assert.ok(dialog.includes('setRenameOld(selected)'));
  assert.ok(dialog.includes('action.id === \'rename\''));
  assert.ok(dialog.includes("t('layers.states.rename_label', { name: renameOld })"));
  assert.ok(dialog.includes("t('layers.states.rename_hint')"));
  assert.ok(dialog.includes("t('layers.states.rename_invalid')"));
  assert.ok(dialog.includes("t('layers.states.renamed'"));
  assert.ok(dialog.includes("t('layers.states.rename_unconfirmed'"));
  // The manager's Escape handler cancels an open rename form before closing.
  assert.ok(dialog.includes('if (renameOld !== null) {'));
  // Pending fallback branch remains for future actions, but no list action uses it.
  assert.ok(dialog.includes('action.pendingKey !== null ? t(action.pendingKey) : undefined'));
});

test('Edit... opens the read-only captured-layer dialog; unmodelled controls stay pending', async () => {
  const dialog = await readModule('components/LayerStatesDialog.tsx');
  const edit = await readModule('components/LayerStateEditDialog.tsx');
  assert.ok(dialog.includes("import { LayerStateEditDialog } from './LayerStateEditDialog.tsx'"));
  assert.ok(dialog.includes('<LayerStateEditDialog'));
  assert.ok(dialog.includes('row={editRow}'));
  assert.ok(dialog.includes('const canEdit = selected !== null && !loading && !busy;'));
  assert.ok(dialog.includes('onClick={() => { if (selected !== null) setEditName(selected); }}'));
  assert.ok(dialog.includes("title={t('layers.states.edit_hint')}"));
  assert.ok(dialog.includes('aria-haspopup="dialog"'));
  assert.ok(dialog.includes('if (editName !== null) return;'));
  assert.ok(edit.includes('aria-labelledby="layer-state-edit-title"'));
  assert.ok(edit.includes('aria-describedby="layer-state-edit-hint"'));
  assert.ok(edit.includes('row.layers ?? []'));
  assert.ok(edit.includes('LAYER_STATE_PROPERTY_LABEL_KEYS.map((key, index)'));
  assert.ok(edit.includes('checked={layerStateMaskHasBit(mask, index)}'));
  assert.ok(edit.includes('readOnly'));
  assert.ok(edit.includes("t('layers.states.edit_mask_readonly_note'"));
  assert.ok(edit.includes("t('layers.states.select_layers_to_add'"));
  assert.ok(edit.includes("t('layers.states.pending_select_layers'"));
  assert.ok(edit.includes("t('layers.states.pending_restore_options'"));
  assert.ok(edit.includes('layer.name ?? t(\'layers.states.edit_missing_layer\''));
  assert.ok(edit.includes('layerStateLineweight') === false);
  assert.ok(edit.includes('layers.states.value.by_layer'));
  assert.ok(edit.includes('layers.states.value.color_aci'));
  assert.ok(edit.includes('layers.states.value.plot_style') === false);
  // The Edit dialog never dispatches a command or reports a change.
  assert.equal(edit.includes('submitCommand'), false);
  assert.equal(edit.includes('onChanged'), false);
  assert.ok(edit.includes('onClick={onClose}'));
  assert.ok(edit.includes("window.addEventListener('keydown', onKeyDown, true)"));
});

test('Import.../Export... are real: path form, status confirmation and read-back, never ack-only', async () => {
  const dialog = await readModule('components/LayerStatesDialog.tsx');
  const wire = await readModule('layers/layer-states.ts');
  assert.ok(wire.includes('export function layerStateExportCommand('));
  assert.ok(wire.includes('export function layerStateImportCommand('));
  assert.ok(dialog.includes('layerStateExportCommand(name, path)'));
  assert.ok(dialog.includes('layerStateImportCommand(path, replace)'));
  assert.ok(dialog.includes('runExport(pathDraft)'));
  assert.ok(dialog.includes('runImport(pathDraft, replaceExisting)'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes('confirmLayerStateExportStatus(status, name, path)'));
  assert.ok(dialog.includes('confirmLayerStateImportStatus(status, path, replace)'));
  assert.ok(dialog.includes('confirmLayerStateImport(before, latest, importedName, replace)'));
  assert.ok(dialog.includes("t('layers.states.export_unconfirmed'"));
  assert.ok(dialog.includes("t('layers.states.import_unconfirmed'"));
  assert.ok(dialog.includes("t('layers.states.path_invalid'"));
  assert.ok(dialog.includes("t('layers.states.replace_existing')"));
  assert.ok(dialog.includes('checked={replaceExisting}'));
  assert.ok(dialog.includes('id="layer-states-path"'));
  assert.ok(dialog.includes("action.id === 'export'"));
  assert.ok(dialog.includes("action.id === 'import'"));
  assert.ok(dialog.includes("setFileForm('export')"));
  assert.ok(dialog.includes("setFileForm('import')"));
});

test('the dialog mirrors the official layout and keeps unmodelled controls disabled', async () => {
  const dialog = await readModule('components/LayerStatesDialog.tsx');
  for (const key of [
    'layers.states.manager', 'layers.states.list_group', 'layers.states.xref_filter',
    'layers.states.restore_options', 'layers.states.properties_group', 'layers.states.current_state',
    'layers.states.columns_omitted', 'layers.states.pending_note', 'layers.states.help',
    'layers.states.restore', 'layers.states.close', 'layers.states.select_all',
    'layers.states.clear_all', 'layers.states.collapse_properties', 'layers.states.expand_properties',
  ]) {
    assert.ok(dialog.includes(`t('${key}')`), `dialog renders ${key}`);
  }
  assert.ok(dialog.includes("t('layers.column.name')"));
  // Disabled placeholders: Xref filter and the two Restore options in the manager.
  assert.equal(dialog.match(/type="checkbox" disabled/g)?.length, 2, 'Xref + restore options');
  assert.equal(dialog.includes('defaultChecked'), false, 'placeholder checkboxes never fake a saved selection');
  assert.ok(dialog.includes("title={t('layers.states.pending_xref')}"));
  assert.ok(dialog.includes("title={t('layers.states.pending_help')}"));
  assert.equal(en['layers.states.current_state'], 'Current layer state: not tracked in this build');
  assert.ok(dialog.includes('hidden={!propertiesExpanded}'));
  assert.ok(dialog.includes('aria-expanded={propertiesExpanded}'));
  assert.ok(dialog.includes("icon={propertiesExpanded ? 'chevronLeft' : 'chevronRight'}"));
  assert.ok(dialog.includes('onClick={() => setPropertiesExpanded(open => !open)}'));
  assert.ok(dialog.includes('id="layer-states-pending-note"'));
});

test('the Edit dialog renders the real captured layer table read-only', async () => {
  const edit = await readModule('components/LayerStateEditDialog.tsx');
  for (const key of [
    'layers.states.edit_title', 'layers.states.edit_intro', 'layers.states.edit_metadata_group',
    'layers.states.description_label', 'layers.states.col_space', 'layers.states.edit_mask_label',
    'layers.states.edit_layers_group', 'layers.states.edit_restore_group',
    'layers.states.edit_empty_layers', 'layers.states.edit_no_properties', 'layers.states.col_xref',
    'layers.states.value.on', 'layers.states.value.off', 'layers.states.value.frozen',
    'layers.states.value.thawed', 'layers.states.value.locked', 'layers.states.value.unlocked',
    'layers.states.value.plot', 'layers.states.value.no_plot', 'layers.states.value.yes',
    'layers.states.value.no', 'layers.states.value.by_layer', 'layers.states.value.default',
  ]) {
    assert.ok(edit.includes(`'${key}'`), `edit renders ${key}`);
  }
  assert.ok(edit.includes('<table className="layer-states__layer-table">'));
  assert.ok(edit.includes('layers.map(layer => ('));
  assert.ok(edit.includes('layer.layerId'));
  assert.ok(edit.includes('layer.linetype'));
  assert.ok(edit.includes('layer.opacity'));
  assert.ok(edit.includes('layer.plotStyle'));
  assert.ok(edit.includes('layer.frozenInNewViewport'));
  assert.ok(edit.includes('layer.xrefDependent'));
  assert.ok(edit.includes("t('layers.states.edit_missing_layer', { id: layer.layerId })"));
  // The Edit dialog's Restore column is a read-only mirror of the mask bits;
  // restore options stay disabled pending.
  assert.ok(edit.includes('checked={layerStateMaskHasBit(mask, index)}'));
  assert.equal(edit.match(/type="checkbox" disabled/g)?.length, 1, 'restore options only; the mask mirror is multiline');
  assert.ok(edit.includes('aria-describedby="layer-state-edit-pending"'));
  assert.ok(edit.includes('id="layer-state-edit-pending"'));
});

test('the Layers palette exposes the manager trigger and reloads its table after a restore', async () => {
  const tools = await readModule('components/LayersPaletteTools.tsx');
  const palette = await readModule('components/LayersPalette.tsx');
  assert.ok(tools.includes('layers__states-trigger'));
  assert.ok(tools.includes("t('layers.states.manager')"));
  assert.ok(tools.includes('aria-haspopup="dialog"'));
  assert.ok(tools.includes('aria-expanded={statesOpen}'));
  assert.ok(palette.includes("import { LayerStatesDialog } from './LayerStatesDialog.tsx'"));
  assert.ok(palette.includes('<LayerStatesDialog'));
  assert.ok(palette.includes('void store.load()'), 'restore refreshes the layer table');
  assert.ok(palette.includes('statesTriggerRef.current?.focus?.({ preventScroll: true })'));
});

test('all Layer States Manager copy exists in both catalogs and the sources carry no CJK', async () => {
  const keys = [
    'layers.states.manager', 'layers.states.hint', 'layers.states.count',
    'layers.states.name_label', 'layers.states.new_placeholder', 'layers.states.save',
    'layers.states.restore', 'layers.states.delete', 'layers.states.delete_confirm',
    'layers.states.confirm_delete', 'layers.states.close', 'layers.states.empty',
    'layers.states.name_empty', 'layers.states.name_invalid', 'layers.states.read_failed',
    'layers.states.write_failed', 'layers.states.saved', 'layers.states.restored',
    'layers.states.restore_mask_unsupported_host', 'layers.states.restore_mismatch',
    'layers.states.restore_missing_layer', 'layers.states.restore_unconfirmed',
    'layers.states.deleted', 'layers.states.col_layers', 'layers.states.col_description',
    'layers.states.col_space', 'layers.states.space_raw_note', 'layers.states.space_raw_value',
    'layers.states.description_label', 'layers.states.description_placeholder',
    'layers.states.description_invalid', 'layers.states.busy', 'layers.states.new',
    'layers.states.update', 'layers.states.edit', 'layers.states.rename',
    'layers.states.import', 'layers.states.export', 'layers.states.help',
    'layers.states.list_group', 'layers.states.xref_filter', 'layers.states.restore_options',
    'layers.states.turn_off_missing', 'layers.states.viewport_overrides',
    'layers.states.properties_group', 'layers.states.select_all', 'layers.states.clear_all',
    'layers.states.current_state', 'layers.states.columns_omitted', 'layers.states.pending_note',
    'layers.states.update_hint', 'layers.states.updated', 'layers.states.update_unconfirmed',
    'layers.states.update_count_mismatch', 'layers.states.update_metadata_mismatch',
    'layers.states.save_unconfirmed', 'layers.states.edit_hint', 'layers.states.edit_title',
    'layers.states.edit_intro', 'layers.states.edit_no_properties', 'layers.states.edit_restore_group',
    'layers.states.edit_pending_note', 'layers.states.ok', 'layers.states.pending_help',
    'layers.states.pending_restore_options', 'layers.states.pending_select_layers',
    'layers.states.pending_xref', 'layers.states.collapse_properties',
    'layers.states.expand_properties', 'layers.states.export_hint', 'layers.states.import_hint',
    'layers.states.export_path_label', 'layers.states.import_path_label',
    'layers.states.path_placeholder', 'layers.states.replace_existing',
    'layers.states.export_action', 'layers.states.import_action', 'layers.states.path_invalid',
    'layers.states.exported', 'layers.states.imported', 'layers.states.export_unconfirmed',
    'layers.states.import_unconfirmed', 'layers.states.rename_action', 'layers.states.rename_hint',
    'layers.states.rename_label', 'layers.states.renamed', 'layers.states.rename_invalid',
    'layers.states.rename_unconfirmed', 'layers.states.mask_note', 'layers.states.mask_unknown_bits',
    'layers.states.select_layers_to_add', 'layers.states.edit_layers_group',
    'layers.states.edit_metadata_group', 'layers.states.edit_mask_label',
    'layers.states.edit_mask_value', 'layers.states.edit_mask_readonly_note',
    'layers.states.edit_empty_layers', 'layers.states.edit_missing_layer', 'layers.states.col_xref',
    ...LAYER_STATE_PROPERTY_LABEL_KEYS,
    ...LAYER_STATE_RESTORE_OPTION_LABEL_KEYS,
  ];
  const sources = [
    await readModule('components/LayerStatesDialog.tsx'),
    await readModule('components/LayerStateEditDialog.tsx'),
    await readModule('components/LayersPaletteTools.tsx'),
    await readModule('layers/layer-states.ts'),
  ].join('\n');
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
  }
  for (const name of [
    'components/LayerStatesDialog.tsx', 'components/LayerStateEditDialog.tsx',
    'components/LayersPaletteTools.tsx', 'layers/layer-states.ts',
  ]) {
    const source = await readModule(name);
    assert.equal(/[\u3400-\u9fff]/.test(source), false, name);
  }
  const placeholders = value => (String(value).match(/\{[a-z]+\}/gi) ?? []).sort().join(',');
  for (const key of [
    'layers.states.count', 'layers.states.delete_confirm', 'layers.states.read_failed',
    'layers.states.saved', 'layers.states.restored', 'layers.states.deleted',
    'layers.states.updated', 'layers.states.update_unconfirmed',
    'layers.states.update_count_mismatch', 'layers.states.exported', 'layers.states.imported',
    'layers.states.export_unconfirmed', 'layers.states.import_unconfirmed',
    'layers.states.space_raw_value', 'layers.states.rename_label', 'layers.states.renamed',
    'layers.states.rename_unconfirmed', 'layers.states.save_unconfirmed',
    'layers.states.update_metadata_mismatch', 'layers.states.mask_unknown_bits',
    'layers.states.restore_mask_unsupported_host', 'layers.states.restore_mismatch',
    'layers.states.restore_missing_layer', 'layers.states.restore_unconfirmed',
    'layers.states.edit_mask_value', 'layers.states.edit_missing_layer',
  ]) {
    assert.equal(placeholders(zh[key]), placeholders(en[key]), key);
  }
  for (const banned of ['AutoCAD', '2024']) {
    for (const key of keys.filter(k => k.startsWith('layers.states.'))) {
      assert.equal(String(en[key]).includes(banned), false, `${key} carries no ${banned}`);
      assert.equal(String(zh[key]).includes(banned), false, `${key} carries no ${banned}`);
    }
  }
});

test('the dialog styles use chrome tokens and style the new metadata/table/form regions', async () => {
  const css = await readModule('components/layer-states.css');
  for (const token of ['var(--chrome-2)', 'var(--field)', 'var(--line-soft)', 'var(--focus)', 'var(--danger)', 'var(--accent-strong)']) {
    assert.ok(css.includes(token), `uses ${token}`);
  }
  assert.ok(css.includes('.layer-states__backdrop'));
  assert.ok(css.includes('position: fixed'));
  assert.ok(css.includes('.layer-states__row.is-selected'));
  assert.ok(css.includes('max-height: calc(100dvh - 32px)'));
  for (const selector of [
    '.layer-states__state-actions', '.layer-states__check', '.layer-states__properties',
    '.layer-states__pending', '.layer-states__current', '.layer-states__collapse',
    '.layer-states__rename-form', '.layer-states__name-wide', '.layer-states__details',
    '.layer-states__layer-table-wrap', '.layer-states__layer-table', '.layer-states__row-description',
    '.layer-states__row-space', '.layer-states--edit',
  ]) {
    assert.ok(css.includes(selector), `styles ${selector}`);
  }
  // Grid templates for the list header/row include the description and space columns.
  assert.match(css, /grid-template-columns: minmax\(0, 1\.3fr\) 54px minmax\(0, 1fr\) 72px/);
});
