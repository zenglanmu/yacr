// The mechanical heads-up view toolbar's official "View (Heads-Up)" switch.
//
// Round 29 adds the real show/hide entry the reference keeps under
// `View > Toolbars > View (Heads-Up)`; round 30 persists that choice. One
// versioned localStorage key (`yacr.mechanical.headsupToolbar`,
// `{version:1, visible:boolean}`) is shared by the mechanical View menu row,
// its checkmark and the floating toolbar. Hiding the toolbar removes only the
// 13-row toolbar and its dropdown portals; the Confirmation Corner keeps its
// own gate and stays mounted. The same View menu row shows the toolbar again.
// No CAD command, IPC payload, other browser storage or new i18n key is added.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import { MECHANICAL_HEADSUP_ITEMS } from '../src/domains/mechanical/headsup.ts';
import { mechanicalMenuChecked } from '../src/domains/mechanical/menu-state.ts';
import {
  HEADSUP_VISIBLE_STORAGE_KEY,
  HEADSUP_VISIBLE_STORAGE_VERSION,
  headsupToolbarVisible,
  headsupVisibleSnapshot,
  hydrateHeadsUpVisible,
  resetHeadsUpVisibleState,
  setHeadsUpVisible,
  subscribeHeadsUpVisible,
  toggleHeadsUpVisible,
} from '../src/domains/mechanical/headsup-visible-store.ts';
import {
  resetTaskPaneUiState,
  taskPaneUiSnapshot,
} from '../src/domains/mechanical/taskpane-ui-store.ts';
import {
  resetRibbonDisplayState,
  ribbonDisplaySnapshot,
} from '../src/domains/ui/ribbon-display-store.ts';
import { resetDomainStore, trayHidden } from '../src/domains/store.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import { ACTIONS, DOMAIN_MENU, MENU, MENU_STATE, ROW_ID, SHELL_VALUE, STORE, TOOLBAR, between, headsupRow, memoryStorage, physicalLines, replaceLocalStorage, viewWorkspace, withLocalStorage } from "./visibility-store.ts";

test('the floating toolbar reads the store, hides only itself while hidden and keeps the Corner mounted', async () => {
  const source = await readModule(TOOLBAR);
  assert.match(source, /import React, \{[^}]*\buseSyncExternalStore\b[^}]*\} from 'react';/);
  assert.match(
    source,
    /import \{[\s\S]*?\bheadsupToolbarVisible\b[\s\S]*?\bsubscribeHeadsUpVisible\b[\s\S]*?\} from '\.\/headsup-visible-store\.ts';/,
  );
  assert.ok(
    source.includes('headsupToolbarVisible,'),
    'the getSnapshot selector returns a boolean, not the snapshot object',
  );
  assert.equal(
    source.includes('headsupVisibleSnapshot,'),
    false,
    'the snapshot object is never passed as the truthy toolbar gate',
  );
  const hookAt = source.indexOf('useSyncExternalStore(');
  const shellGateAt = source.indexOf('if (!shellVisible) return null;');
  const gateStart = source.indexOf('{toolbarVisible ? (');
  const gateEnd = source.indexOf(') : null}', gateStart);
  const rowsAt = source.indexOf('headsupEntries(renderedItems)');
  const cornerAt = source.indexOf('<MechanicalConfirmationCorner />');
  assert.ok(hookAt > 0 && shellGateAt > hookAt, 'the store hook runs before the shell gate');
  assert.ok(
    gateStart > shellGateAt && rowsAt > gateStart && gateEnd > rowsAt,
    'the 13 rows live inside the toolbar-only gate and disappear while hidden',
  );
  assert.ok(
    cornerAt > gateEnd,
    'the Confirmation Corner stays mounted outside the toolbar gate while the toolbar is hidden',
  );
  assert.equal(
    source.includes('if (!toolbarVisible) return null;'),
    false,
    'the toolbar flag never unmounts the whole component',
  );
  assert.ok(
    source.includes("const shellVisible = renderedDomain(shell.status) === 'mechanical' && shell.documentVisible;"),
    'the existing mechanical/document gate stays',
  );
  assert.ok(
    source.includes('const toolbarVisible = headsUpVisible && shellVisible;'),
    'the store gates only the toolbar',
  );
  assert.ok(
    source.includes('!toolbarVisible || orientationAnchor === null'),
    'the dropdown portals close with the toolbar',
  );
  assert.ok(
    source.includes('const visibleItems = orderedItems.filter(item => !hiddenIds.has(item.id));'),
    'only the hidden-row store filters individual buttons',
  );
  assert.equal(
    /\.filter\([^\n]*headsUpVisible/.test(source),
    false,
    'the overall visibility switch never filters individual rows',
  );

  setHeadsUpVisible(false);
  assert.equal(headsupVisibleSnapshot().visible, false);
  assert.equal(MECHANICAL_HEADSUP_ITEMS.length, 13, 'hiding leaves the 13-row model intact');
  assert.deepEqual(
    MECHANICAL_HEADSUP_ITEMS.map(item => item.id),
    [
      'mechanical.headsup.fit',
      'mechanical.headsup.previous',
      'mechanical.headsup.section',
      'mechanical.headsup.isometric',
      'mechanical.headsup.style',
      'mechanical.headsup.hide_show',
      'mechanical.headsup.appearance',
      'mechanical.headsup.scene',
      'mechanical.headsup.view_settings',
      'mechanical.headsup.orbit',
      'mechanical.headsup.pan',
      'mechanical.headsup.zoomin',
      'mechanical.headsup.zoomout',
    ],
    'hiding changes no row, order or menu entry',
  );
  setHeadsUpVisible(true);
  assert.equal(headsupVisibleSnapshot().visible, true);
  assert.equal(MECHANICAL_HEADSUP_ITEMS.length, 13, 'showing restores the same 13-row model');
});

test('the View (Heads-Up) switch leaves the Task Pane, CommandManager and tray stores untouched', () => {
  toggleHeadsUpVisible();
  assert.equal(headsupVisibleSnapshot().visible, false);
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: false, openContent: null }, 'Task Pane state is unchanged');
  assert.equal(ribbonDisplaySnapshot().enabled, true, 'CommandManager stays enabled');
  assert.equal(trayHidden(), false, 'the domain tray stays visible');
  toggleHeadsUpVisible();
  assert.equal(headsupVisibleSnapshot().visible, true);
  assert.deepEqual(taskPaneUiSnapshot(), { collapsed: false, openContent: null });
  assert.equal(ribbonDisplaySnapshot().enabled, true);
  assert.equal(trayHidden(), false);
});

test('the menu bar subscribes to the visibility store only for mechanical', async () => {
  const source = await readModule(DOMAIN_MENU);
  assert.match(
    source,
    /import \{[\s\S]*?\bsubscribeHeadsUpVisible\b[\s\S]*?\bheadsupVisibleSnapshot\b[\s\S]*?\} from '\.\.\/mechanical\/headsup-visible-store\.ts';/,
  );
  assert.ok(source.includes('mechanical ? subscribeHeadsUpVisible : NO_MECHANICAL_SUBSCRIBE'));
  assert.ok(source.includes('mechanical ? headsupVisibleSnapshot : NO_MECHANICAL_SNAPSHOT'));
  assert.ok(source.includes('const NO_MECHANICAL_SUBSCRIBE = () => () => undefined;'));
  assert.ok(source.includes('const NO_MECHANICAL_SNAPSHOT = () => null;'));
  const earlyReturn = source.indexOf('if (!layout.menu || layout.menu.length === 0) return null;');
  const subscription = source.indexOf('mechanical ? subscribeHeadsUpVisible');
  assert.ok(earlyReturn > 0 && subscription > 0 && subscription < earlyReturn, 'the subscription is unconditional');
  assert.doesNotMatch(source, /useState|useReducer/, 'the checkmark is never a local mirror');
});

test('the row reuses the existing i18n label and both catalogs keep the same key set', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(headsupRow().labelKey, 'mechanical.headsup.label');
  assert.equal(zh['mechanical.headsup.label'], '视图工具栏');
  assert.equal(en['mechanical.headsup.label'], 'View toolbar');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'no key is added to only one catalog');
});

test('the changed modules and this suite stay within the file-size gate', async () => {
  const files = [
    ['mechanical/headsup-visible-store.ts', await readModule(STORE)],
    ['mechanical/HeadsUpToolbar.tsx', await readModule(TOOLBAR)],
    ['mechanical/menu.ts', await readModule(MENU)],
    ['mechanical/menu-state.ts', await readModule(MENU_STATE)],
    ['ui/DomainMenuBar.tsx', await readModule(DOMAIN_MENU)],
    ['ribbon/actions.ts', await readModule(ACTIONS)],
    ['shell/shell-value.ts', await readModule(SHELL_VALUE)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
