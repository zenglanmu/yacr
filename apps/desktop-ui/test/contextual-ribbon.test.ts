// Contextual Text Editor ribbon tab contract.
//
// AutoCAD opens a selection-time contextual tab when the current selection is a
// text-bearing object. The pure detector is tested directly (no DOM), and the
// ribbon integration + CSS/catalog contracts are read from source.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import {
  CONTEXTUAL_TEXT_TAB,
  CONTEXTUAL_TEXT_TAB_ID,
  CONTEXTUAL_TEXT_PANEL_IDS,
  TEXT_SELECTION_TYPES,
  contextualTextTab,
  textSelectionType,
} from '../src/ribbon/contextual-text.ts';
import { offeredPanels, panelItems } from '../src/ribbon/ribbon-model.ts';
import { RIBBON_TABS } from '../src/ribbon/tabs.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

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

test('only a single-unmixed text-family type row opens the contextual tab', () => {
  assert.equal(textSelectionType(null), null);
  assert.equal(textSelectionType(undefined), null);
  assert.equal(textSelectionType(selection('AcDbLine')), null);
  assert.equal(textSelectionType(selection('AcDbText', { count: 0, empty: true })), null);
  for (const type of TEXT_SELECTION_TYPES) {
    assert.equal(textSelectionType(selection(type)), type);
    assert.equal(contextualTextTab(selection(type)), CONTEXTUAL_TEXT_TAB);
  }
  // Spelling variants still resolve to the canonical family name.
  assert.equal(textSelectionType(selection('acdbtext')), 'AcDbText');
  // Missing/mixed/blank type rows never guess.
  for (const rows of [
    [],
    [{ key: 'layer', value: '0', group: 'entity', mixed: false, editable: true, kind: 'enum', options: [] }],
    [{ key: 'type', value: 'AcDbText', group: 'entity', mixed: true, editable: false, kind: 'text', options: [] }],
    [{ key: 'type', value: '  ', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] }],
  ]) {
    assert.equal(contextualTextTab({ ...selection('AcDbText'), rows }), null);
  }
});

test('the contextual tab is a frozen tail tab of the eight reference panels', () => {
  assert.equal(CONTEXTUAL_TEXT_TAB.id, CONTEXTUAL_TEXT_TAB_ID);
  assert.equal(CONTEXTUAL_TEXT_TAB.contextual, true);
  assert.equal(CONTEXTUAL_TEXT_TAB.labelKey, 'ribbon.contextual.text');
  // It is not part of the permanent reference structure/order.
  assert.equal(RIBBON_TABS.some(tab => tab.id === CONTEXTUAL_TEXT_TAB_ID), false);
  assert.deepEqual(
    CONTEXTUAL_TEXT_TAB.panels.map(panel => panel.id),
    [...CONTEXTUAL_TEXT_PANEL_IDS],
    'the eight panels keep their reference order',
  );
  const ids = CONTEXTUAL_TEXT_TAB.panels.flatMap(panel => panelItems(panel).map(item => item.id));
  assert.equal(new Set(ids).size, ids.length, 'item ids are unique');
  // The real commands this tab exposed before the eight-panel layout stay
  // reachable: dropping them would remove capability, not a placeholder.
  for (const id of ['TEXTEDIT', 'SCALETEXT', 'TEXTFIT', 'JUSTIFYTEXT', 'TEXTALIGN', 'TEXTMASK', 'TEXTUNMASK', 'PROPERTIES', 'TEXTTOFRONT']) {
    assert.ok(ids.includes(id), `missing contextual item ${id}`);
  }
  for (const panel of CONTEXTUAL_TEXT_TAB.panels) {
    for (const item of panelItems(panel)) {
      const token = Boolean(item.command || item.action);
      // Exactly one of the two states, never both: a placeholder carries no
      // dispatch token (running it is a no-op) and a live item names no gap.
      assert.notEqual(token, Boolean(item.pendingKey), `${item.id}: token xor pendingKey`);
    }
  }
  const keys = new Set(['ribbon.contextual.text']);
  for (const panel of CONTEXTUAL_TEXT_TAB.panels) {
    keys.add(panel.titleKey);
    for (const group of panel.subgroups ?? []) keys.add(group.titleKey);
    for (const item of panelItems(panel)) {
      keys.add(item.labelKey);
      if (item.pendingKey) keys.add(item.pendingKey);
      if (item.hintKey) keys.add(item.hintKey);
      for (const variant of item.variants ?? []) keys.add(variant.labelKey);
    }
  }
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
  }
});

test('Ribbon appends the contextual tab at the tail, styles it and restores the previous tab', async () => {
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(ribbon.includes("from '../ribbon/contextual-text.ts'"));
  assert.ok(ribbon.includes('contextualTextTab(shell.status?.selection)'));
  assert.ok(ribbon.includes('[...RIBBON_TABS, contextualTab]'), 'the selected contextual tab is appended at the tail');
  assert.ok(ribbon.includes('contextualHatchTab(shell.status?.selection)'), 'the hatch family shares the one contextual slot');
  assert.ok(ribbon.includes('tabs={tabs}'), 'the collapsed menu bar sees the same tabs');
  assert.ok(ribbon.includes('{tabs.map((entry, index) => ('), 'the strip renders the computed tab list');
  assert.ok(ribbon.includes("entry.contextual ? 'is-contextual' : ''"));
  assert.ok(ribbon.includes('lastPermanentTab.current'), 'leaving the selection restores the previous tab');
  const tabs = await readModule('ribbon/tabs.ts');
  assert.ok(tabs.includes('export function ribbonTab(id: string, tabs: readonly RibbonTab[] = RIBBON_TABS)'));
  const css = await readCss();
  assert.ok(css.includes('.ribbon-tab.is-contextual'));
  assert.ok(css.includes('box-shadow: inset 0 2px 0 var(--ok)'));
  assert.ok(css.includes('.ribbon-tab.is-contextual.is-active'));
});

test('the contextual module and ribbon carry no hardcoded CJK', async () => {
  assert.equal(/[\u3400-\u9fff]/.test(await readModule('ribbon/contextual-text.ts')), false);
  assert.equal(/[\u3400-\u9fff]/.test(await readModule('components/Ribbon.tsx')), false);
});

test('panel subgroups flatten after the official rows and keep subgroup-only panels', () => {
  const style = CONTEXTUAL_TEXT_TAB.panels.find(panel => panel.id === 'contextual_text_style');
  assert.deepEqual(panelItems(style).map(item => item.id), [
    ...style.items.map(item => item.id),
    ...style.subgroups[0].items.map(item => item.id),
  ]);
  // A panel whose only rows live in an additional subgroup is not dropped by
  // the carrier reduction, and the band renders the subgroup caption.
  const onlySubgroup = {
    id: 'contextual_probe',
    titleKey: 'ribbon.subgroup.additional',
    items: [],
    subgroups: [{ id: 'contextual_probe_extra', titleKey: 'ribbon.subgroup.additional', items: style.subgroups[0].items }],
  };
  assert.deepEqual(offeredPanels([onlySubgroup], false), [onlySubgroup]);
});

test('the band renders subgroups and the shared helper flattens them for the compact menu', async () => {
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(ribbon.includes('ribbon-panel__subgroup'));
  assert.ok(ribbon.includes('ribbon-panel__subgroup-title'));
  const menu = await readModule('ribbon/ribbon-menu.ts');
  assert.ok(menu.includes('panelItems(panel)'), 'collapsed menu includes subgroup rows');
  const mobile = await readModule('layout/mobile-ribbon.ts');
  assert.ok(mobile.includes('panelItems(panel)'), 'mobile drawer includes subgroup rows');
});
