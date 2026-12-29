// The mechanical heads-up view toolbar: official group order, one real token
// per row, explicit group separators and the scoped separator style. Round 29
// adds the official View (Heads-Up) overall switch; round 30 persists that
// choice in one versioned localStorage key that the View menu, the menu
// checkmark and the floating toolbar share.
//
// Pure data and source checks only; no DOM and no browser.
import test from 'node:test';
import assert from 'node:assert/strict';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import {
  MECHANICAL_HEADSUP_GROUPS,
  MECHANICAL_HEADSUP_HIDE_SHOW_ID,
  MECHANICAL_HEADSUP_ITEMS,
  MECHANICAL_HEADSUP_VIEW_SETTINGS_ID,
  headsupEntries,
} from '../src/domains/mechanical/headsup.ts';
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
  HEADSUP_HIDE_OBJECTS_ID,
  HEADSUP_HIDE_SHOW_SECTION_ID,
  HEADSUP_ISOLATE_OBJECTS_ID,
  HEADSUP_SHOW_OBJECTS_ID,
  HEADSUP_UNISOLATE_OBJECTS_ID,
  headsupHideShowCommandForMenuId,
  headsupHideShowMenu,
} from '../src/domains/mechanical/headsup-hide-show.ts';
import {
  HEADSUP_FOG_ID,
  HEADSUP_GRID_ID,
  HEADSUP_SHADOWS_ID,
  HEADSUP_UCSICON_ID,
  HEADSUP_VIEW_SETTINGS_SECTION_ID,
  headsupViewSettingsCommandForMenuId,
  headsupViewSettingsMenu,
} from '../src/domains/mechanical/headsup-view-settings.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { splitCommandText } from '../src/commands/command-text.ts';
import { commandOwnerDomains } from '../src/commands/command-domains.ts';
import { STANDARD_VIEW_KEYS } from '../src/cad/view3d.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { CSS, DATA, DOC_WITHOUT_SELECTION, EXPANDED, EXPECTED, HIDE_SHOW, HOST_ONLY_COMMANDS, SCOPE, TOOLBAR, VIEW_SETTINGS, VISIBLE_STORE, blockFor, rules } from "./rows-follow.ts";

test('the heads-up visibility store is persisted, immutable and defaults visible', async () => {
  resetHeadsUpVisibleState();
  const first = headsupVisibleSnapshot();
  assert.deepEqual(first, { visible: true });
  assert.equal(Object.isFrozen(first), true, 'the published snapshot is frozen');
  assert.equal(headsupVisibleSnapshot(), first, 'an unchanged store keeps its snapshot');
  assert.equal(typeof headsupToolbarVisible(), 'boolean', 'the gate selector returns a boolean');
  assert.equal(headsupToolbarVisible(), true);

  let calls = 0;
  const unsubscribe = subscribeHeadsUpVisible(() => { calls += 1; });
  setHeadsUpVisible(true);
  assert.equal(calls, 0, 'repeating the current state publishes nothing');
  setHeadsUpVisible(false);
  assert.equal(calls, 1, 'hiding publishes one notification');
  const hidden = headsupVisibleSnapshot();
  assert.deepEqual(hidden, { visible: false });
  assert.equal(Object.isFrozen(hidden), true, 'the new snapshot is frozen too');
  assert.notEqual(hidden, first, 'a change publishes a fresh snapshot');
  assert.deepEqual(first, { visible: true }, 'the old snapshot is never mutated');
  assert.equal(Boolean(hidden), true, 'the hidden snapshot object is still truthy');
  assert.equal(headsupToolbarVisible(), false, 'the boolean selector reports hidden');
  setHeadsUpVisible(false);
  assert.equal(calls, 1, 'repeating hidden publishes nothing');

  toggleHeadsUpVisible();
  assert.equal(calls, 2, 'showing publishes one notification');
  assert.deepEqual(headsupVisibleSnapshot(), { visible: true });
  assert.equal(headsupToolbarVisible(), true);
  toggleHeadsUpVisible();
  assert.equal(calls, 3, 'the next toggle hides again');
  assert.deepEqual(headsupVisibleSnapshot(), { visible: false });
  assert.equal(headsupToolbarVisible(), false);

  unsubscribe();
  setHeadsUpVisible(true);
  assert.equal(calls, 3, 'unsubscribed listeners stay silent');
  assert.deepEqual(headsupVisibleSnapshot(), { visible: true });

  resetHeadsUpVisibleState();
  assert.deepEqual(headsupVisibleSnapshot(), { visible: true }, 'reset restores the visible default');
  assert.equal(Object.isFrozen(headsupVisibleSnapshot()), true);
  assert.equal(headsupToolbarVisible(), true);

  const source = await readModule(VISIBLE_STORE);
  for (const name of [
    'headsupVisibleSnapshot',
    'headsupToolbarVisible',
    'subscribeHeadsUpVisible',
    'setHeadsUpVisible',
    'toggleHeadsUpVisible',
    'resetHeadsUpVisibleState',
    'hydrateHeadsUpVisible',
  ]) {
    assert.ok(source.includes(`export function ${name}`), `the store exports ${name}`);
  }
  assert.equal(HEADSUP_VISIBLE_STORAGE_KEY, 'yacr.mechanical.headsupToolbar');
  assert.equal(HEADSUP_VISIBLE_STORAGE_VERSION, 1);
  assert.equal(typeof hydrateHeadsUpVisible, 'function', 'hydrate is a callable export');
  assert.ok(source.includes("yacr.mechanical.headsupToolbar"), 'the versioned storage key is present');
  assert.ok(source.includes('version: HEADSUP_VISIBLE_STORAGE_VERSION'), 'the payload carries the version');
  assert.ok(source.includes('typeof record.visible !== \'boolean\''), 'non-boolean visible is rejected');
  for (const banned of ["from 'react'", 'document.', 'window.', 'fetch(']) {
    assert.equal(source.includes(banned), false, `the store must not reference ${banned}`);
  }
});

test('the floating toolbar reads the persisted visibility store and hides only itself while hidden', async () => {
  const source = await readModule(TOOLBAR);
  assert.match(source, /import React, \{[^}]*\buseSyncExternalStore\b[^}]*\} from 'react';/);
  assert.match(
    source,
    /import \{[\s\S]*?\bheadsupToolbarVisible\b[\s\S]*?\bsubscribeHeadsUpVisible\b[\s\S]*?\} from '\.\/headsup-visible-store\.ts';/,
  );
  assert.ok(source.includes('const headsUpVisible = useSyncExternalStore('), 'the toolbar subscribes to the store');
  assert.ok(source.includes('subscribeHeadsUpVisible,'), 'it subscribes to the heads-up visibility changes');
  assert.ok(source.includes('headsupToolbarVisible,'), 'the getSnapshot selector returns a boolean');
  assert.equal(
    source.includes('headsupVisibleSnapshot,'),
    false,
    'the snapshot object is never passed as the truthy toolbar gate',
  );
  assert.ok(
    source.includes("const shellVisible = renderedDomain(shell.status) === 'mechanical' && shell.documentVisible;"),
    'the existing domain/document visibility gate stays',
  );
  assert.ok(
    source.includes('const toolbarVisible = headsUpVisible && shellVisible;'),
    'the visibility store switches only the toolbar gate',
  );
  assert.ok(source.includes('if (!shellVisible) return null;'), 'the shell gate still returns null');
  assert.equal(
    source.includes('if (!toolbarVisible) return null;'),
    false,
    'hiding the toolbar never unmounts the whole component',
  );
  const gateStart = source.indexOf('{toolbarVisible ? (');
  const gateEnd = source.indexOf(') : null}', gateStart);
  const render = source.indexOf('headsupEntries(renderedItems)');
  const corner = source.indexOf('<MechanicalConfirmationCorner />');
  assert.ok(
    gateStart > 0 && render > gateStart && gateEnd > render,
    'the 13 rows live inside the toolbar-only gate and disappear with it',
  );
  assert.ok(corner > gateEnd, 'the Confirmation Corner stays mounted outside the toolbar gate');
  assert.ok(
    source.includes('!toolbarVisible || orientationAnchor === null'),
    'the dropdown portals close with the toolbar',
  );
  assert.ok(
    source.indexOf('useSyncExternalStore(') < source.indexOf('if (!shellVisible) return null;'),
    'the subscription hook runs before the shell gate, so hook order never depends on it',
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
  assert.equal(MECHANICAL_HEADSUP_ITEMS.length, 13, 'the toolbar model keeps all 13 rows');

  resetHeadsUpVisibleState();
  toggleHeadsUpVisible();
  assert.deepEqual(headsupVisibleSnapshot(), { visible: false });
  assert.equal(MECHANICAL_HEADSUP_ITEMS.length, 13, 'hiding changes no row');
  toggleHeadsUpVisible();
  assert.deepEqual(headsupVisibleSnapshot(), { visible: true });
  assert.deepEqual(
    MECHANICAL_HEADSUP_ITEMS.map(item => item.id),
    EXPECTED.map(row => row[0]),
    'showing restores the same 13 rows in the same order',
  );
  resetHeadsUpVisibleState();
});

test('the View menu row reuses the existing heads-up label and adds no i18n key', async () => {
  const view = MECHANICAL_MENU.find(tab => tab.id === 'mechanical.menu.view');
  assert.ok(view, 'the mechanical View menu exists');
  const workspace = view.panels.find(panel => panel.id === 'mechanical.menu.view_workspace');
  assert.ok(workspace, 'the View workspace panel exists');
  const item = workspace.items.find(entry => entry.id === 'mechanical.menu.headsup_toolbar');
  assert.ok(item, 'the heads-up toolbar visibility row exists');
  assert.equal(item.labelKey, 'mechanical.headsup.label', 'the row reuses the existing toolbar label');
  assert.equal(item.icon, 'view');
  assert.equal(item.action, SHELL_ACTIONS.headsupToolbar);
  assert.equal(SHELL_ACTIONS.headsupToolbar, 'headsupToolbar');
  assert.equal(item.command, undefined, 'the row adds no CAD command');
  assert.equal(item.pendingKey, undefined);
  assert.equal(
    workspace.items[workspace.items.indexOf(item) - 1].id,
    'mechanical.menu.task_pane',
    'the row appends after the Task Pane row',
  );

  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['mechanical.headsup.label'], '视图工具栏');
  assert.equal(en['mechanical.headsup.label'], 'View toolbar');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');
});

test('the layout helper separates any group change', () => {
  const rows = headsupEntries([
    { id: 'a', labelKey: 'x', icon: 'fit', group: 'zoom', command: 'FIT' },
    { id: 'b', labelKey: 'x', icon: 'fit', group: 'zoom', command: 'FIT' },
    { id: 'c', labelKey: 'x', icon: 'fit', group: 'section', command: 'SECTIONPLANE' },
    { id: 'd', labelKey: 'x', icon: 'fit', group: 'zoom', command: 'FIT' },
  ]);
  assert.deepEqual(
    rows.map(entry => (entry.kind === 'separator' ? '|' : entry.key)),
    ['a', 'b', '|', 'c', '|', 'd'],
  );
});

test('the toolbar renders real separators and keeps the shared dispatch path', async () => {
  const source = await readModule(TOOLBAR);
  assert.ok(source.includes('headsupEntries(renderedItems)'));
  assert.ok(source.includes('role="toolbar"'));
  assert.ok(source.includes("aria-label={t('mechanical.headsup.label')}"));
  assert.ok(source.includes('className="sw-headsup__separator"'));
  assert.ok(source.includes('role="separator"'));
  assert.ok(source.includes('aria-hidden="true"'));
  assert.ok(source.includes('key={button.id}'));
  assert.ok(source.includes('title={t(button.labelKey)}'));
  assert.ok(source.includes('disabled={!enabled}'));
  assert.ok(source.includes('aria-haspopup={isMenu ? \'menu\' : undefined}'));
  assert.ok(source.includes('aria-expanded={isMenu ? menuOpen : undefined}'));
  assert.ok(source.includes('standardViewAvailable(shell, button.standardView)'));
  assert.ok(source.includes('shell.canCommand(button.command)'));
  assert.ok(source.includes('shell.runStandardView(button.standardView)'));
  assert.ok(source.includes('shell.runCommand(button.command)'));
  assert.ok(source.includes('shell.runAction(button.action)'));
  assert.ok(source.includes('button.action !== undefined'), 'shell actions bypass command admission');
  assert.ok(source.includes('const isHideShow = button.id === MECHANICAL_HEADSUP_HIDE_SHOW_ID;'));
  assert.ok(source.includes('const isViewSettings = button.id === MECHANICAL_HEADSUP_VIEW_SETTINGS_ID;'));
  assert.ok(source.includes('const isMenu = isOrientation || isHideShow || isViewSettings;'));
  assert.ok(source.includes('headsupHideShowEnabled(command => shell.canCommand(command))'));
  assert.ok(source.includes('headsupHideShowMenu(command => shell.canCommand(command))'));
  assert.ok(source.includes('headsupHideShowCommandForMenuId(item.id)'));
  assert.ok(source.includes('headsupViewSettingsEnabled(command => shell.canCommand(command), display)'));
  assert.ok(source.includes('headsupViewSettingsMenu(command => shell.canCommand(command), shell.status, display)'));
  assert.ok(source.includes('headsupViewSettingsCommandForMenuId(item.id, display)'));
  assert.ok(source.includes('readDisplay(invoke)'), 'the view-settings menu reads the real display record');
  assert.ok(source.includes('shell.runCommand(command)'));
  assert.equal(source.includes("'HIDEOBJECTS'"), false, 'hide uses the generic command branch, with no special case');
  assert.equal(source.includes('"HIDEOBJECTS"'), false, 'hide uses the generic command branch, with no special case');
  assert.equal(source.includes("'SHOWOBJECTS'"), false, 'show uses the generic command branch, with no special case');
  assert.equal(source.includes('"SHOWOBJECTS"'), false, 'show uses the generic command branch, with no special case');
  assert.equal(source.includes("'ISOLATEOBJECTS'"), false, 'isolate uses the generic command branch, with no special case');
  assert.equal(source.includes('"ISOLATEOBJECTS"'), false, 'isolate uses the generic command branch, with no special case');
  assert.equal(source.includes("'UNISOLATEOBJECTS'"), false, 'un-isolate uses the generic command branch, with no special case');
  assert.equal(source.includes('"UNISOLATEOBJECTS"'), false, 'un-isolate uses the generic command branch, with no special case');
  assert.equal(source.includes("'MATERIALS'"), false, 'appearance uses the generic command branch, with no special case');
  assert.equal(source.includes('"MATERIALS"'), false, 'appearance uses the generic command branch, with no special case');
  assert.equal(source.includes("'sceneManager'"), false, 'scene uses the generic action branch, with no hardcoded token');
  assert.equal(source.includes('"sceneManager"'), false, 'scene uses the generic action branch, with no hardcoded token');
  assert.equal(source.includes("'GRID'"), false, 'grid uses the mapped command, with no hardcoded token');
  assert.equal(source.includes('"GRID"'), false, 'grid uses the mapped command, with no hardcoded token');
  assert.equal(source.includes("'UCSICON"), false, 'UCS icon uses the mapped command, with no hardcoded token');
  assert.equal(source.includes('"UCSICON'), false, 'UCS icon uses the mapped command, with no hardcoded token');
  assert.equal(source.includes("'SHADOWS"), false, 'Shadows uses the mapped command, with no hardcoded token');
  assert.equal(source.includes('"SHADOWS'), false, 'Shadows uses the mapped command, with no hardcoded token');
  assert.equal(source.includes("'FOG"), false, 'Fog uses the mapped command, with no hardcoded token');
  assert.equal(source.includes('"FOG'), false, 'Fog uses the mapped command, with no hardcoded token');
  for (const banned of ['invoke(', '@tauri-apps', 'localStorage', 'sessionStorage', 'indexedDB', "'cad_command'", '"cad_command"']) {
    assert.equal(source.includes(banned), false, `the toolbar must not add ${banned}`);
  }
});

test('the separator is styled inside the mechanical scope with no positional hack', async () => {
  const css = await readModule(CSS);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.equal(clean.includes('nth-child(4)'), false, 'the child-position divider hack is gone');
  assert.ok(!clean.includes('--ribbon-h'), 'shared band geometry stays with the shell');
  assert.ok(!/https?:|@import|url\(/.test(clean), 'no external resource');

  for (const { selector } of rules(css)) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped selector: ${part.trim()}`);
    }
  }

  const separator = blockFor(css, `${SCOPE} .sw-headsup__separator`);
  assert.ok(separator.includes('width: 1px;'));
  assert.ok(separator.includes('height: 16px;'));
  assert.ok(separator.includes('background: var(--mech-divider);'));
  assert.ok(separator.includes('pointer-events: none;'));
  assert.ok(!/display:\s*none/.test(separator));

  const button = blockFor(css, `${SCOPE} .sw-headsup__button`);
  assert.ok(button.includes('width: 24px;'));
  assert.ok(button.includes('height: 24px;'));
  assert.ok(button.includes('margin-left: 0;'));
  assert.ok(button.includes('box-shadow: none;'));
});

test('the data and toolbar modules add no command, IPC or storage surface', async () => {
  for (const path of [DATA, HIDE_SHOW, VIEW_SETTINGS, TOOLBAR]) {
    const source = await readModule(path);
    for (const banned of ['invoke(', '@tauri-apps', 'localStorage', 'sessionStorage', 'indexedDB', "'cad_command'", '"cad_command"', 'fetch(']) {
      assert.equal(source.includes(banned), false, `${path} must not add ${banned}`);
    }
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, `${path}: no hardcoded CJK`);
    const lines = source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
    assert.ok(lines > 0 && lines <= 1000, `${path} is ${lines} lines`);
  }

  const store = await readModule(VISIBLE_STORE);
  for (const banned of ['invoke(', '@tauri-apps', 'sessionStorage', 'indexedDB', "'cad_command'", '"cad_command"', 'fetch(', 'queueCadCommand', 'storage.clear(', 'storage.key(']) {
    assert.equal(store.includes(banned), false, `the visibility store must not add ${banned}`);
  }
  assert.ok(store.includes('localStorage'), 'the visibility store uses its one localStorage key');
  assert.deepEqual(
    [...new Set(store.match(/yacr\.[A-Za-z0-9._-]+/g) ?? [])],
    [HEADSUP_VISIBLE_STORAGE_KEY],
    'the visibility store names no other key',
  );
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(store), false, 'the visibility store: no hardcoded CJK');
  const storeLines = store.endsWith('\n') ? store.slice(0, -1).split('\n').length : store.split('\n').length;
  assert.ok(storeLines > 0 && storeLines <= 1000, `the visibility store is ${storeLines} lines`);
});
