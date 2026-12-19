// Contextual Dimension ribbon tab contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import {
  CONTEXTUAL_DIMENSION_TAB,
  CONTEXTUAL_DIMENSION_TAB_ID,
  DIMEDIT_OPTION_ITEMS,
  DIMENSION_SELECTION_TYPES,
  DIMTEDIT_OPTION_ITEMS,
  contextualDimensionTab,
  dimensionSelectionType,
} from '../src/ribbon/contextual-dimension.ts';
import { RIBBON_TABS } from '../src/ribbon/tabs.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

setCommandCatalog(HOST_NAMES);

// A drawing with exactly one dimension selected: the state that opens this tab
// and the state `DIMTEDIT` requires, so admission turns only on the command.
const dimensionSelected = {
  documentLabel: 'fixture.dwg',
  entityCount: 4,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 1 },
};

// User-visible copy must never name the reference product or its release.
const PRODUCT = /autocad|2024/i;

function selection(type, overrides = {}) {
  return {
    count: 1,
    empty: false,
    rows: [{ key: 'type', value: type, group: 'entity', mixed: false, editable: false, kind: 'text', options: [] }],
    mixedKeys: [],
    text: null,
    text_multiline: false,
    ...overrides,
  };
}

test('only a single-unmixed AcDbDimension selection opens the Dimension tab', () => {
  assert.deepEqual([...DIMENSION_SELECTION_TYPES], ['AcDbDimension']);
  assert.equal(dimensionSelectionType(null), null);
  assert.equal(dimensionSelectionType(selection('AcDbLine')), null);
  assert.equal(dimensionSelectionType(selection('AcDbBlockReference')), null);
  assert.equal(dimensionSelectionType(selection('AcDbDimension', { count: 0, empty: true })), null);
  assert.equal(dimensionSelectionType(selection('AcDbDimension')), 'AcDbDimension');
  assert.equal(dimensionSelectionType(selection('acdbdimension')), 'AcDbDimension');
  assert.equal(dimensionSelectionType(selection('AcDbDimension', { count: 13 })), 'AcDbDimension');
  assert.equal(contextualDimensionTab(selection('AcDbDimension')), CONTEXTUAL_DIMENSION_TAB);
  for (const rows of [
    [],
    [{ key: 'type', value: 'AcDbDimension', group: 'entity', mixed: true, editable: false, kind: 'text', options: [] }],
    [{ key: 'type', value: '   ', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] }],
  ]) {
    assert.equal(contextualDimensionTab({ ...selection('AcDbDimension'), rows }), null);
  }
});

test('the Dimension tab is a frozen tail tab with only real actions', () => {
  assert.equal(CONTEXTUAL_DIMENSION_TAB.id, CONTEXTUAL_DIMENSION_TAB_ID);
  assert.equal(CONTEXTUAL_DIMENSION_TAB.contextual, true);
  assert.equal(CONTEXTUAL_DIMENSION_TAB.labelKey, 'ribbon.contextual.dimension');
  assert.equal(RIBBON_TABS.some(tab => tab.id === CONTEXTUAL_DIMENSION_TAB_ID), false);
  const ids = CONTEXTUAL_DIMENSION_TAB.panels.flatMap(panel => panel.items.map(item => item.id));
  assert.equal(new Set(ids).size, ids.length, 'item ids are unique');
  for (const id of ['DIMEDIT', 'DIMTEDIT', 'DIMOVERRIDE', 'DIMSPACE', 'DIMSTYLE', 'PROPERTIES']) {
    assert.ok(ids.includes(id), `missing dimension contextual item ${id}`);
  }
  for (const panel of CONTEXTUAL_DIMENSION_TAB.panels) {
    for (const item of panel.items) {
      assert.ok(item.command || item.action, `${item.id} must carry a real dispatch token`);
      assert.equal(Boolean(item.pendingKey), false, `${item.id} is not a placeholder`);
    }
  }
  for (const catalog of [zh, en]) {
    for (const key of ['ribbon.contextual.dimension', 'ribbon.panel.dimension_style',
      'ribbon.panel.dimension', 'draw.kind.dimedit', 'draw.kind.dimtedit',
      'draw.kind.dimoverride', 'draw.kind.dimspace', 'draw.kind.dimstyle', 'properties.panel']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});

test('Ribbon cascades dimension after text, hatch and block through one tail slot', async () => {
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(ribbon.includes("from '../ribbon/contextual-dimension.ts'"));
  assert.ok(ribbon.includes('const dimensionContextual = textContextual === null'));
  assert.ok(ribbon.includes('? contextualDimensionTab(shell.status?.selection)'));
  assert.ok(ribbon.includes("from '../ribbon/contextual-hatch-create.ts'"));
  assert.ok(ribbon.includes('const hatchCreationContextual = contextualHatchCreationTab(shell.status?.tool);'));
  assert.ok(ribbon.includes('const contextualTab = hatchCreationContextual'));
  assert.ok(ribbon.includes('?? dimensionContextual'));
  assert.ok(ribbon.includes('?? tableContextual'));
  assert.ok(ribbon.includes('?? solidContextual'));
  assert.ok(ribbon.includes('?? mleaderContextual;'));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(await readModule('ribbon/contextual-dimension.ts')), false);
});

test('DIMTEDIT offers the host option list in contract order with the four payload-free rows live', () => {
  assert.deepEqual(DIMTEDIT_OPTION_ITEMS.map(item => item.id), [
    'DIMTEDIT MOVE', 'DIMTEDIT LEFT', 'DIMTEDIT RIGHT', 'DIMTEDIT CENTER',
    'DIMTEDIT HOME', 'DIMTEDIT ANGLE', 'DIMTEDIT OBLIQUE',
  ]);
  const live = DIMTEDIT_OPTION_ITEMS.filter(item => typeof item.command === 'string');
  // The justification/position options take no value, so they are the whole live
  // set: the host declares them and the local argument grammar now admits them.
  assert.deepEqual(live.map(item => item.command), [
    'DIMTEDIT LEFT', 'DIMTEDIT RIGHT', 'DIMTEDIT CENTER', 'DIMTEDIT HOME',
  ]);
  for (const item of live) {
    assert.equal(admitCommandText(item.command, { status: dimensionSelected }).kind, 'admitted', item.id);
    // The selection gate owns enablement: no dimension selected means the row is
    // answered with the sentence that says to pick one, not with "unsupported".
    const noSelection = admitCommandText(item.command, {
      status: { ...dimensionSelected, selection: { count: 0 } },
    });
    assert.equal(noSelection.kind, 'unavailable', item.id);
    assert.equal(noSelection.reasonKey, 'draw.kind.dimtedit.hint', item.id);
  }
  // The value-carrying rows stay labelled, disabled pending rows: a caret row
  // that cannot run must never become a dead button.
  for (const item of DIMTEDIT_OPTION_ITEMS.filter(row => typeof row.command !== 'string')) {
    assert.deepEqual(
      ['DIMTEDIT MOVE', 'DIMTEDIT ANGLE', 'DIMTEDIT OBLIQUE'].includes(item.id),
      true,
      `${item.id} is not a payload-free option`,
    );
    assert.equal(typeof item.pendingKey, 'string', `${item.id} needs a pending sentence`);
  }
});

test('DIMEDIT offers the host option list with Reset Text and Home Text live', () => {
  assert.deepEqual(DIMEDIT_OPTION_ITEMS.map(item => item.id), [
    'DIMEDIT TEXT', 'DIMEDIT RESET', 'DIMEDIT HOME', 'DIMEDIT ROTATE', 'DIMEDIT OBLIQUE',
  ]);
  const live = DIMEDIT_OPTION_ITEMS.filter(item => typeof item.command === 'string');
  assert.deepEqual(live.map(item => item.command), ['DIMEDIT RESET', 'DIMEDIT HOME']);
  // Each live row really is admitted by the shared funnel on a dimension
  // selection; that is the invariant a caret entry must satisfy, and it keeps
  // holding for every row added later (including the pending ones above, once
  // their grammar lands).
  for (const item of live) {
    assert.equal(admitCommandText(item.command, { status: dimensionSelected }).kind, 'admitted', item.id);
  }
  for (const item of DIMEDIT_OPTION_ITEMS.filter(row => typeof row.command !== 'string')) {
    assert.equal(typeof item.pendingKey, 'string', `${item.id} needs a pending sentence`);
  }
});

test('the two command heads keep their caret menus and the panel order is unchanged', () => {
  const editPanel = CONTEXTUAL_DIMENSION_TAB.panels[0];
  assert.deepEqual(editPanel.items.map(item => item.id), ['DIMEDIT', 'DIMTEDIT', 'DIMOVERRIDE', 'DIMSPACE']);
  const dimedit = editPanel.items.find(item => item.id === 'DIMEDIT');
  const dimtedit = editPanel.items.find(item => item.id === 'DIMTEDIT');
  assert.equal(dimedit.command, 'DIMEDIT');
  assert.equal(dimtedit.command, 'DIMTEDIT');
  assert.deepEqual(dimedit.variants, DIMEDIT_OPTION_ITEMS);
  assert.deepEqual(dimtedit.variants, DIMTEDIT_OPTION_ITEMS);
  // The bare selectors stay real: the host answers each with its own sentence
  // naming the typed form (`dimedit.payload` / `dimtedit.payload`).
  assert.equal(admitCommandText('DIMEDIT', { status: dimensionSelected }).kind, 'admitted');
  assert.equal(admitCommandText('DIMTEDIT', { status: dimensionSelected }).kind, 'admitted');
});

test('every dimension option label and sentence is bilingual and product-free', () => {
  for (const catalog of [zh, en]) {
    for (const item of [...DIMTEDIT_OPTION_ITEMS, ...DIMEDIT_OPTION_ITEMS]) {
      for (const key of [item.labelKey, item.pendingKey].filter(candidate => candidate !== undefined)) {
        assert.equal(typeof catalog[key], 'string', key);
        assert.ok(catalog[key].trim().length > 0, key);
        assert.equal(PRODUCT.test(catalog[key]), false, `${key} must not name the reference product`);
      }
    }
  }
});
