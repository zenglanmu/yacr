// Contextual Table ribbon tab contract (the table-cell editing tab).
//
// The tab groups the cell controls into seven documented panels (`Rows`,
// `Columns`, `Merge`, `Cell Styles`, `Cell Format`, `Insert`, `Data`), each with
// its documented rows in documented order. Every live row must be a command the
// router already admits; every documented row this build cannot address (it
// needs a typed cell address, or the model does not exist) stays a labelled,
// disabled placeholder carrying the shared short status. Real controls with no
// documented row sit in an `Additional` subgroup at the end of their panel.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import {
  CONTEXTUAL_TABLE_PANEL_IDS,
  CONTEXTUAL_TABLE_TAB,
  CONTEXTUAL_TABLE_TAB_ID,
  TABLE_CELL_DATA_FORMAT_UNREPORTED_KEY,
  TABLE_SELECTION_TYPES,
  contextualTableTab,
  tableSelectionType,
} from '../src/ribbon/contextual-table.ts';
import { panelItems } from '../src/ribbon/ribbon-model.ts';
import { RIBBON_TABS } from '../src/ribbon/tabs.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { ARGUMENT_COMMANDS, DOCUMENT_SCOPED_COMMANDS } from '../src/commands/gating.ts';
import { CELL_LIVE_IDS, CELL_PENDING_IDS, EXTENSIONS, LIVE_ITEM_IDS, PANEL_ORDER, PANEL_ROWS, UNAVAILABLE, allItems, cell, cellTab, en, itemById, itemsOf, linesOf, liveItems, panelOf, pendingItems, selection, zh } from "./single-unmixed.ts";

test('an unusable cell falls back to the pre-existing pending tab', () => {
  for (const block of [
    null,
    cell({ row: 0 }),
    cell({ col: 0 }),
    cell({ row: -1 }),
    cell({ row: 1.5 }),
    cell({ row: '2' }),
    cell({ entityId: '' }),
    cell({ row: 4, rows: 3 }),
    cell({ col: 3, cols: 2 }),
  ]) {
    assert.equal(contextualTableTab(selection('AcDbTable'), block), CONTEXTUAL_TABLE_TAB,
      `${JSON.stringify(block)} must keep the no-cell tab`);
  }
  assert.equal(contextualTableTab(selection('AcDbLine'), cell()), null);
  assert.equal(contextualTableTab(null, cell()), null);
});

test('an old host that omits tableCell.format keeps the Data Format row pending', () => {
  const old = cellTab({ entityId: '7', row: 2, col: 1, rows: 3, cols: 2 });
  const dataFormat = itemById(old, 'TABLEDITFORMATDATA');
  assert.equal(dataFormat.pendingKey, TABLE_CELL_DATA_FORMAT_UNREPORTED_KEY);
  assert.equal(dataFormat.command, undefined);
  assert.equal(dataFormat.action, undefined);
  assert.equal(dataFormat.pendingKey, 'ribbon.table.pending.data_format_unreported');
  for (const catalog of [en, zh]) {
    assert.equal(typeof catalog[dataFormat.pendingKey], 'string');
    assert.ok(catalog[dataFormat.pendingKey].trim().length > 0);
    assert.equal(/AutoCAD|2024|this build|older-host|本构建|旧宿主/i.test(catalog[dataFormat.pendingKey]), false);
  }
  assert.equal(itemById(old, 'TABLEDITFORMATALIGN').command, 'TABLEDIT FORMAT 2 1 ALIGN TL');
  assert.equal(itemById(old, 'TABLEDITFORMATROTATION').command, 'TABLEDIT FORMAT 2 1 ROTATION 0');
});

test('the cell variant adds no new catalog key outside the two languages', () => {
  const keys = new Set();
  for (const panel of cellTab(cell()).panels) {
    keys.add(panel.titleKey);
    for (const group of panel.subgroups ?? []) keys.add(group.titleKey);
    for (const item of panelItems(panel)) {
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
    assert.equal(/AutoCAD|2024/.test(zh[key]), false, `${key} must not name the reference product`);
    assert.equal(/AutoCAD|2024/.test(en[key]), false, `${key} must not name the reference product`);
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(en[key]), false, `${key}: en has no CJK`);
  }
});
