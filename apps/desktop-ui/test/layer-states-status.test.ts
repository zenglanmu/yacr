// The additive `cad_status.layerStates` block on the status wire.
//
// The host publishes the session's saved named-layer-state store summary
// (`{ states: [{ name, description, layerCount, restoreMask? }], capacity }`)
// so the Layer States Manager can show each state's layer count and restore
// mask from the live snapshot. The parse is tolerant of an absent block (older
// host / no session: the manager keeps its own typed layer-state read) and
// strict about a present one (a malformed states array or field type is a
// contract violation, never a coerced empty store).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { layerStateCapacityOf, layerStatesOf } from '../src/cad/cad-status-shape.ts';
import { layerStateRowSummaryOf } from '../src/layers/layer-states-view.ts';
import {
  layerStateCommand,
  layerStateRestoreCommand,
  layerStateSaveCommand,
} from '../src/layers/layer-states.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('an absent layerStates block keeps parsing and means "not published"', () => {
  const parsed = parseCadStatus({ ...baseStatus });
  assert.equal(parsed.layerStates, undefined);
  assert.deepEqual(layerStatesOf(parsed), [], 'an omission is an empty list for list readers');
  assert.equal(layerStateCapacityOf(parsed), undefined, 'no published capacity is never a guessed 32');
  assert.deepEqual(layerStatesOf({}), []);
  assert.equal(layerStateCapacityOf({}), undefined);
  assert.equal(layerStateCapacityOf(null), undefined);
  assert.equal(layerStateCapacityOf(undefined), undefined);
});

test('a present layerStates block carries the store summary in save order', () => {
  const block = {
    states: [
      { name: 'Plan A', description: 'notes', layerCount: 5, restoreMask: 363 },
      { name: 'Plan B', description: '', layerCount: 2 },
    ],
    capacity: 32,
  };
  const parsed = parseCadStatus({ ...baseStatus, layerStates: block });
  assert.deepEqual(parsed.layerStates, block);
  assert.deepEqual(layerStatesOf(parsed), block.states);
  assert.equal(layerStateCapacityOf(parsed), 32);
  const wire = JSON.parse(JSON.stringify({ ...baseStatus, layerStates: block })).layerStates;
  assert.equal(wire.states[0].layerCount, 5);
  assert.equal(wire.states[0].restoreMask, 363);
  assert.equal(wire.capacity, 32);
});

test('a malformed layerStates block is a parse refusal, never a coerced empty store', () => {
  for (const layerStates of [
    null,
    [],
    2,
    'layerStates',
    {},
    { states: 'x', capacity: 32 },
    { states: [], capacity: -1 },
    { states: [], capacity: 1.5 },
    { states: [], capacity: '32' },
    { states: [], capacity: Number.NaN },
    { states: [null], capacity: 32 },
    { states: [[]], capacity: 32 },
    { states: [{ name: '', layerCount: 0 }], capacity: 32 },
    { states: [{ name: '   ', layerCount: 0 }], capacity: 32 },
    { states: [{ name: 1, layerCount: 0 }], capacity: 32 },
    { states: [{ name: 'A' }], capacity: 32 },
    { states: [{ name: 'A', layerCount: -1 }], capacity: 32 },
    { states: [{ name: 'A', layerCount: 1.5 }], capacity: 32 },
    { states: [{ name: 'A', layerCount: '1' }], capacity: 32 },
    { states: [{ name: 'A', layerCount: 1, description: 5 }], capacity: 32 },
    { states: [{ name: 'A', layerCount: 1, restoreMask: 1.5 }], capacity: 32 },
    { states: [{ name: 'A', layerCount: 1, restoreMask: '1' }], capacity: 32 },
    { states: [{ name: 'A', layerCount: 1, restoreMask: null }], capacity: 32 },
  ]) {
    assert.throws(
      () => parseCadStatus({ ...baseStatus, layerStates }),
      /CAD_STATUS_INVALID/,
      JSON.stringify(layerStates),
    );
  }
});

test('the manager row summary prefers the live status block and falls back to the typed row', () => {
  assert.deepEqual(
    layerStateRowSummaryOf({ name: 'Plan A', layerCount: 4 }, undefined),
    { layerCount: 4, restoreMask: null },
  );
  assert.deepEqual(
    layerStateRowSummaryOf(
      { name: 'Plan A', layerCount: 4, restoreMask: 7 },
      [{ name: 'Plan A', description: 'notes', layerCount: 5, restoreMask: 363 }],
    ),
    { layerCount: 5, restoreMask: 363 },
  );
  assert.deepEqual(
    layerStateRowSummaryOf(
      { name: 'Plan A', layerCount: 4, restoreMask: 7 },
      [{ name: 'Other', description: '', layerCount: 9, restoreMask: 1 }],
    ),
    { layerCount: 4, restoreMask: 7 },
  );
  assert.deepEqual(
    layerStateRowSummaryOf({ name: 'Plan A', layerCount: -1 }, undefined),
    { layerCount: null, restoreMask: null },
    'a mistyped count becomes the neutral placeholder instead of a number',
  );
});

test('the status block is validated and the manager renders the layer count and mask summary', async () => {
  const parse = await readModule('cad/cad-status-parse.ts');
  const parseLayerStates = await readModule('cad/cad-status-parse-layer-states.ts');
  const layoutTabs = await readModule('cad/layout-tabs.ts');
  const dialog = await readModule('components/LayerStatesDialog.tsx');
  const css = await readModule('components/layer-states.css');
  assert.ok(parse.includes("import { parseLayerStatesBlock } from './cad-status-parse-layer-states.ts'"));
  assert.ok(parse.includes('parseLayerStatesBlock(status);'));
  assert.ok(parseLayerStates.includes('export function parseLayerStatesBlock('));
  assert.ok(layoutTabs.includes('readonly layerStates?: CadLayerStates;'));
  assert.ok(dialog.includes('const projectedLayerStates = shell.status?.layerStates?.states;'));
  assert.ok(dialog.includes('const statusCapacity = shell.status?.layerStates?.capacity;'));
  assert.ok(dialog.includes('layerStateRowSummaryOf(row, projectedLayerStates)'));
  assert.ok(dialog.includes("t('layers.states.row_layer_count', { count: summary.layerCount })"));
  assert.ok(dialog.includes("t('layers.states.row_restore_mask', { mask: summary.restoreMask })"));
  assert.ok(dialog.includes("t('layers.states.limit_reached', { cap: statusCapacity ?? cap })"));
  // The existing official columns are unchanged; the new summary is a second
  // line spanning the row, not a fifth column.
  assert.ok(dialog.includes('LAYER_STATE_LIST_COLUMN_KEYS.map'));
  assert.ok(dialog.includes('className="layer-states__row-meta"'));
  assert.ok(css.includes('.layer-states__row-meta {'));
  assert.ok(css.includes('grid-column: 1 / -1;'));
  assert.ok(css.includes('.layer-states__limit {'));
  // The real manager actions still go through the one command funnel.
  assert.ok(dialog.includes('layerStateRestoreCommand(name, maskDraft)'));
  assert.ok(dialog.includes("layerStateCommand(action, name)"));
  assert.ok(dialog.includes('layerStateSaveCommand(name, description, mask)'));
  assert.ok(dialog.includes('shell.submitCommand(line)'));
});

test('the new manager copy exists in both catalogs with matching placeholders', () => {
  assert.equal(en['layers.states.row_layer_count'], '{count} layer(s)');
  assert.equal(zh['layers.states.row_layer_count'], '{count} 个图层');
  assert.equal(en['layers.states.row_restore_mask'], 'Restore mask {mask}');
  assert.equal(zh['layers.states.row_restore_mask'], '恢复掩码 {mask}');
  assert.equal(
    en['layers.states.limit_reached'],
    'This drawing holds {cap} layer states, the maximum. Saving a new state replaces the oldest.',
  );
  assert.equal(
    zh['layers.states.limit_reached'],
    '当前图纸已有 {cap} 个图层状态（上限）；保存新状态会替换最早的状态。',
  );
  const placeholders = text => [...String(text).matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
    .map(match => match[1]).sort();
  for (const key of [
    'layers.states.row_layer_count',
    'layers.states.row_restore_mask',
    'layers.states.limit_reached',
  ]) {
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders`);
    assert.ok(en[key].trim().length > 0, `en ${key} is non-empty`);
    assert.ok(zh[key].trim().length > 0, `zh ${key} is non-empty`);
  }
});

test('the manager entry and real restore/delete/save dispatch are unchanged', async () => {
  assert.equal(layerStateCommand('restore', 'Plan A'), 'LAYERSTATE RESTORE Plan A');
  assert.equal(layerStateCommand('delete', 'Plan A'), 'LAYERSTATE DELETE Plan A');
  assert.equal(
    layerStateRestoreCommand('Plan A', 2047),
    'LAYERSTATE RESTORE "Plan A" MASK 2047',
  );
  assert.equal(
    layerStateSaveCommand('Plan A', 'note one', 5),
    'LAYERSTATE SAVE "Plan A" DESCRIPTION "note one" MASK 5',
  );
  const tools = await readModule('components/LayersPaletteTools.tsx');
  const dialog = await readModule('components/LayerStatesDialog.tsx');
  const actions = await readModule('layers/command-invoke.ts');
  assert.ok(tools.includes("t('layers.states.manager')"));
  assert.ok(tools.includes('onClick={onOpenStates}'));
  assert.ok(tools.includes('aria-expanded={statesOpen}'));
  assert.ok(actions.includes("labelKey: 'layers.states.delete'"));
  assert.ok(dialog.includes('{t(action.labelKey)}'));
  assert.ok(dialog.includes("t('layers.states.restore')"));
  assert.ok(dialog.includes('disabled={!canNew}'));
  assert.ok(dialog.includes('disabled={!canDelete || confirmDelete !== null}'));
  assert.ok(dialog.includes('disabled={!selected || loading || busy || noDocument}'));
  assert.ok(dialog.includes('if (busy || loading || noDocument) return;'));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes("window.addEventListener('keydown', onKeyDown, true)"));
  assert.ok(dialog.includes("if (event.key !== 'Escape'"));
});
