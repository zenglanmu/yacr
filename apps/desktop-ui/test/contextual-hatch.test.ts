// Contextual Hatch Editor ribbon tab contract.
//
// The tab used to carry three panels; the reference help page groups the editor
// into six (`Boundaries`, `Pattern`, `Properties`, `Origin`, `Options`,
// `Close`), which is what this suite pins. Every live row must be a command the
// router already admits (payload-free, or a keyword-carrying `HATCHEDIT` form)
// and every reference row this build cannot run must stay a labelled disabled
// row with its own sentence — never a fake button.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import {
  CONTEXTUAL_HATCH_TAB,
  CONTEXTUAL_HATCH_TAB_ID,
  HATCH_SELECTION_TYPES,
  contextualHatchTab,
  hatchSelectionType,
} from '../src/ribbon/contextual-hatch.ts';
import { HATCH_GAP_TOLERANCE_ACTION } from '../src/ribbon/contextual-hatch-create.ts';
import { RIBBON_TABS } from '../src/ribbon/tabs.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { ARGUMENT_COMMANDS, DOCUMENT_SCOPED_COMMANDS, SELECTION_REQUIREMENTS } from '../src/commands/gating.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

/** The reference panel order of the editor tab. */
const PANEL_ORDER = [
  'contextual_hatch_boundary',
  'contextual_hatch_pattern',
  'contextual_hatch_properties',
  'contextual_hatch_origin',
  'contextual_hatch_options',
  'contextual_hatch_close',
];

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

function allItems() {
  return CONTEXTUAL_HATCH_TAB.panels.flatMap(panel => panel.items);
}

function liveItems() {
  return allItems().filter(item => item.pendingKey === undefined);
}

function pendingItems() {
  return allItems().filter(item => item.pendingKey !== undefined);
}

test('only a single-unmixed AcDbHatch selection opens the Hatch Editor tab', () => {
  assert.deepEqual([...HATCH_SELECTION_TYPES], ['AcDbHatch']);
  assert.equal(hatchSelectionType(null), null);
  assert.equal(hatchSelectionType(undefined), null);
  assert.equal(hatchSelectionType(selection('AcDbLine')), null);
  assert.equal(hatchSelectionType(selection('AcDbText')), null);
  assert.equal(hatchSelectionType(selection('AcDbHatch', { count: 0, empty: true })), null);
  assert.equal(hatchSelectionType(selection('AcDbHatch')), 'AcDbHatch');
  assert.equal(hatchSelectionType(selection('acdbhatch')), 'AcDbHatch');
  assert.equal(contextualHatchTab(selection('AcDbHatch')), CONTEXTUAL_HATCH_TAB);
  for (const rows of [
    [],
    [{ key: 'layer', value: '0', group: 'entity', mixed: false, editable: true, kind: 'enum', options: [] }],
    [{ key: 'type', value: 'AcDbHatch', group: 'entity', mixed: true, editable: false, kind: 'text', options: [] }],
    [{ key: 'type', value: '  ', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] }],
  ]) {
    assert.equal(contextualHatchTab({ ...selection('AcDbHatch'), rows }), null);
  }
});

test('the Hatch Editor tab keeps the six reference panels in order', () => {
  assert.equal(CONTEXTUAL_HATCH_TAB.id, CONTEXTUAL_HATCH_TAB_ID);
  assert.equal(CONTEXTUAL_HATCH_TAB.contextual, true);
  assert.equal(CONTEXTUAL_HATCH_TAB.labelKey, 'ribbon.contextual.hatch');
  assert.equal(RIBBON_TABS.some(tab => tab.id === CONTEXTUAL_HATCH_TAB_ID), false);
  assert.deepEqual(CONTEXTUAL_HATCH_TAB.panels.map(panel => panel.id), PANEL_ORDER);
  assert.deepEqual(CONTEXTUAL_HATCH_TAB.panels.map(panel => panel.titleKey), [
    'ribbon.panel.hatch_boundaries',
    'ribbon.panel.hatch_pattern',
    'properties.panel',
    'ribbon.panel.hatch_origin',
    'ribbon.panel.hatch_options',
    'ribbon.panel.hatch_close',
  ]);
  for (const panel of CONTEXTUAL_HATCH_TAB.panels) {
    assert.ok(panel.items.length > 0, `${panel.id} keeps at least one row`);
  }
});

test('every editor row is either live with one token or a labelled pending row', () => {
  const ids = allItems().map(item => item.id);
  assert.equal(new Set(ids).size, ids.length, 'item ids are unique');
  for (const item of allItems()) {
    const tokens = [item.command, item.standardView, item.viewPreset, item.action]
      .filter(token => token !== undefined);
    assert.ok(tokens.length <= 1, `${item.id} carries at most one dispatch token`);
    if (item.pendingKey === undefined) {
      assert.equal(tokens.length, 1, `${item.id} is live and needs a dispatch token`);
    } else {
      assert.equal(tokens.length, 0, `${item.id} is pending and must carry no token`);
    }
    for (const variant of item.variants ?? []) {
      assert.equal(typeof variant.command, 'string', `${variant.id} dispatches a command`);
    }
  }
  // The live rows the reference editor really has in this build.
  const live = liveItems();
  const liveIds = new Set(live.map(item => item.id));
  for (const id of [
    'HATCHGENERATEBOUNDARY',
    'HATCHSETBOUNDARY',
    'HATCHEDITADDBOUNDARIES',
    'HATCHEDITREMOVEBOUNDARIES',
    'HATCHEDIT',
    'PROPERTIES',
    'HATCHSETORIGIN',
    'HATCHEDITSTYLE',
    'HATCHEDITDRAWORDER',
    'HATCHTOBACK',
    'HATCHEDITSEPARATE',
    'HATCHEDITASSOCIATE',
    'HATCHEDITDISASSOCIATE',
  ]) {
    assert.ok(liveIds.has(id), `missing live editor row ${id}`);
  }
  // Reference rows with no payload-free dispatch token stay pending.
  const pending = pendingItems();
  assert.ok(pending.length >= 12, 'the unmodelled reference rows are kept as pending rows');
  for (const id of ['HATCHEDITPATTERNNAME', 'HATCHEDITCOLOR', 'HATCHEDITANGLE', 'HATCHEDITSCALE',
    'HATCHEDITORIGIN', 'HATCHEDITANNOTATIVE', 'HATCHEDITCLOSE']) {
    assert.ok(pending.some(item => item.id === id), `missing pending editor row ${id}`);
  }
  // Association editing is wired now: the two real command rows replace the old
  // pending row.
  for (const item of live) {
    if (item.id === 'HATCHEDITASSOCIATE') assert.equal(item.command, 'HATCHEDIT ASSOCIATE');
    if (item.id === 'HATCHEDITDISASSOCIATE') assert.equal(item.command, 'HATCHEDIT DISASSOCIATE');
  }
  // Gap tolerance is wired now: the row opens the chrome-local HPGAPTOL dialog
  // on the shared action token (the field writes SETVAR on the one funnel).
  const gap = live.find(item => item.id === 'HATCHEDITGAP');
  assert.equal(gap?.action, HATCH_GAP_TOLERANCE_ACTION);
  assert.equal(gap?.command, undefined, 'the gap dialog has no router command');
  assert.equal(gap?.pendingKey, undefined, 'a live row states no refusal');
});

test('every live editor command is admitted by the router and its local grammar', () => {
  const hostNames = new Set(HOST_NAMES);
  const catalog = new Set(COMMAND_CATALOG.map(command => command.id));
  const lines = [];
  for (const item of liveItems()) {
    if (typeof item.command === 'string') lines.push(item.command);
    for (const variant of item.variants ?? []) lines.push(variant.command);
  }
  assert.ok(lines.length >= 14, 'the editor keeps its live command rows');
  for (const line of lines) {
    const [base, ...rest] = line.split(/\s+/);
    assert.ok(hostNames.has(base), `${line}: ${base} must be in the host vocabulary`);
    assert.ok(catalog.has(base), `${line}: ${base} must be a catalogued command`);
    if (rest.length === 0) continue;
    assert.equal(ARGUMENT_COMMANDS[base]?.parse(rest.join(' ')), true,
      `${line} must pass the local argument grammar`);
  }
  // The gates the editor rows really carry: a drawing, plus the pre-selection
  // each edit works on (the host refuses any other count).
  for (const base of ['HATCHTOBACK', 'HATCHSETBOUNDARY', 'HATCHSETORIGIN']) {
    assert.ok(DOCUMENT_SCOPED_COMMANDS.includes(base), `${base} needs an open drawing`);
  }
  assert.equal(SELECTION_REQUIREMENTS['HATCHEDIT']?.count, 1);
  assert.equal(SELECTION_REQUIREMENTS['HATCHGENERATEBOUNDARY']?.count, 1);
  assert.equal(SELECTION_REQUIREMENTS['HATCHSETORIGIN']?.count, 1);
  assert.equal(SELECTION_REQUIREMENTS['HATCHSETBOUNDARY']?.count, 2);
});

test('every editor catalog key exists in both languages and names nothing it cannot run', () => {
  const keys = new Set(['ribbon.contextual.hatch']);
  for (const panel of CONTEXTUAL_HATCH_TAB.panels) {
    keys.add(panel.titleKey);
    for (const item of panel.items) {
      keys.add(item.labelKey);
      if (item.hintKey) keys.add(item.hintKey);
      if (item.pendingKey) keys.add(item.pendingKey);
      for (const variant of item.variants ?? []) keys.add(variant.labelKey);
    }
  }
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    for (const text of [zh[key], en[key]]) {
      assert.equal(/AutoCAD|2024/.test(text), false, `${key} must not name the reference product`);
    }
  }
});

test('the editor model stays pure data with no React or IPC import', async () => {
  const source = await readModule('ribbon/contextual-hatch.ts');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'no hardcoded CJK');
  assert.equal(source.includes('invoke('), false);
  assert.equal(source.includes("from 'react'"), false);
  assert.ok(source.includes("from './variants.ts'"));
});

test('Ribbon still selects the hatch tab through the one contextual tail slot', async () => {
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(ribbon.includes("from '../ribbon/contextual-hatch.ts'"));
  assert.ok(ribbon.includes("from '../ribbon/contextual-hatch-create.ts'"));
  assert.ok(ribbon.includes('const hatchCreationContextual = contextualHatchCreationTab(shell.status?.tool);'));
  assert.ok(ribbon.includes('const hatchContextual = hatchCreationContextual === null'));
  assert.ok(ribbon.includes('?? mleaderContextual;'));
  assert.ok(ribbon.includes('contextualTab ? [...RIBBON_TABS, contextualTab] : RIBBON_TABS'));
});
