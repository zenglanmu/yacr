// Manager Pane tab customization (rounds 27/28): four real primary manager
// tabs, a visibility store that persists only hidden primary ids in one
// versioned localStorage entry, the tab's Customize... context menu and the
// Customize Manager Pane Tabs dialog. Pure data/store tests import the modules
// directly; the TSX wiring is a source-level contract because the Node test
// runner has no JSX loader. Storage is an in-memory fake; no DOM or host is
// touched.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  MECHANICAL_MANAGER_CUSTOMIZE_ITEM_ID,
  MECHANICAL_MANAGER_CUSTOMIZE_KEY,
  MECHANICAL_MANAGER_CUSTOMIZE_TABS_KEY,
  MECHANICAL_MANAGER_MENU_SECTION,
  MECHANICAL_MANAGER_TABS,
  isPrimaryManagerTab,
  managerTabContextMenu,
  managerTabCustomizeItem,
  visibleManagerTabs,
} from '../src/domains/mechanical/manager-tabs.ts';
import {
  MANAGER_PANE_TABS_STORAGE_KEY,
  MANAGER_PANE_TABS_STORAGE_VERSION,
  managerTabVisible,
  managerTabsSnapshot,
  parseManagerTabsStorage,
  reloadManagerTabsForTests,
  resetManagerTabs,
  setManagerTabVisible,
  setManagerTabsStorageForTests,
  subscribeManagerTabs,
  toggleManagerTab,
} from '../src/domains/mechanical/manager-tabs-store.ts';
import {
  mechanicalManagerSnapshot,
  setMechanicalManager,
} from '../src/domains/mechanical/manager-store.ts';
import { CSS, DATA, DIALOG, IDS, STORE, TRAY, memoryStorage, physicalLines, stripComments, stripCssComments } from "./four-real.ts";

test('a blocked or throwing storage never breaks the visibility store', () => {
  const throwing = {
    getItem() { throw new Error('private mode'); },
    setItem() { throw new Error('quota'); },
    removeItem() { throw new Error('refused'); },
  };
  setManagerTabsStorageForTests(throwing);
  assert.equal(managerTabsSnapshot().hidden.size, 0, 'a throwing getItem hydrates to the default');
  assert.equal(setManagerTabVisible('mechanical.properties', false), true, 'state still changes in memory');
  assert.equal(managerTabVisible('mechanical.properties'), false);
  assert.equal(toggleManagerTab('mechanical.properties'), true);
  assert.equal(managerTabVisible('mechanical.properties'), true);
  resetManagerTabs();
  assert.equal(setManagerTabVisible('mechanical.display', false), true);
  assert.doesNotThrow(() => resetManagerTabs());
  assert.equal(managerTabsSnapshot().hidden.size, 0);

  setManagerTabsStorageForTests(null);
  assert.equal(setManagerTabVisible('mechanical.configurations', false), true, 'no storage still works in memory');
  assert.equal(managerTabVisible('mechanical.configurations'), false);
  resetManagerTabs();
  assert.equal(managerTabsSnapshot().hidden.size, 0);
});

test('the tray renders visible primary managers and wires the tab context menu', async () => {
  const tray = await readModule(TRAY);
  assert.match(tray, /visibleManagerTabs\(hiddenManagerTabs\)\.map/, 'primary tabs are filtered by session visibility');
  assert.match(tray, /useSyncExternalStore\(\s*subscribeManagerTabs,/, 'the tray re-renders when visibility changes');
  assert.match(tray, /managerTabContextMenu\(\)/, 'the right-click menu uses the pure context-menu model');
  assert.match(tray, /<ContextMenu/);
  assert.match(
    tray,
    /onRun=\{item => \{\s*if \(item\.id !== MECHANICAL_MANAGER_CUSTOMIZE_ITEM_ID\) return;/,
    'running Customize is the only handled menu action',
  );
  assert.match(tray, /setCustomizeOpen\(true\)/, 'running Customize opens the dialog');
  assert.match(
    tray,
    /<ManagerPaneTabsDialog onClose=\{\(\) => setCustomizeOpen\(false\)\} \/>/,
    'the dialog is mounted alongside the strip',
  );
  assert.match(tray, /onContextMenu=\{event => \{\s*event\.preventDefault\(\);/);
  assert.match(tray, /managerMenuTriggerRef\.current = event\.currentTarget;/);
  assert.match(tray, /setMoreOpen\(false\);\s*setTabMenu\(\{ x: event\.clientX, y: event\.clientY \}\);/, 'opening the tab menu closes More');
  assert.match(tray, /if \(options\?\.restoreFocus\)/, 'keyboard dismissal restores focus to the triggering tab');
  assert.match(tray, /setTabMenu\(null\);\s*setMoreOpen\(open => !open\);/, 'opening More closes the tab menu');
  assert.equal((tray.match(/onContextMenu=/g) ?? []).length, 1, 'only the primary manager tabs get the shortcut menu');
  assert.equal(tray.includes('dimxpert'), false);
  assert.equal(tray.includes('DimXpert'), false);
  assert.doesNotMatch(tray, /invoke\(|cad_command|@tauri-apps/, 'the manager-tab chrome adds no host command');
  assert.match(
    tray,
    /const activeId = managerEntries\.some\(entry => entry\.id === manager\) \|\| layout\.tray\.some\(panel => panel\.id === manager\) \? manager : primaryManagers\[0\]\?\.id;/,
    'the active manager falls back to the first visible primary',
  );
  assert.match(tray, /<section className="sw-tray__instructor"/, 'the Instructor section stays');
  assert.match(tray, /className="sw-tray__splitter"/, 'the resize separator stays');
  assert.match(tray, /role="menuitemradio"/, 'the secondary More menu stays');
});

test('the dialog lists the four real managers and writes the visibility store', async () => {
  const dialog = await readModule(DIALOG);
  assert.ok(dialog.includes("import { createPortal } from 'react-dom';"));
  assert.ok(dialog.includes('return createPortal('));
  assert.ok(dialog.includes('document.body,'));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="sw-manager-tabs-title"'));
  assert.ok(dialog.includes('data-testid="manager-pane-tabs-dialog"'));
  assert.ok(dialog.includes('{t(MECHANICAL_MANAGER_CUSTOMIZE_TABS_KEY)}'));
  assert.ok(dialog.includes("label={t('layers.close')}"));
  assert.ok(dialog.includes('{orderedTabs.map(tab => {'), 'the dialog renders the persisted order');
  assert.ok(dialog.includes('const visible = !snapshot.hidden.has(tab.id);'));
  assert.ok(dialog.includes('const lastVisible = visible && visibleCount <= 1;'));
  assert.ok(dialog.includes('checked={visible}'));
  assert.ok(dialog.includes('disabled={lastVisible}'), 'the last visible checkbox is disabled');
  assert.ok(dialog.includes('onChange={() => { toggleManagerTab(tab.id); }}'));
  assert.ok(dialog.includes('{t(tab.labelKey)}'), 'rows reuse the existing manager labels');
  assert.ok(dialog.includes('useSyncExternalStore('));
  assert.ok(dialog.includes('subscribeManagerTabs'));
  assert.ok(dialog.includes('ManagerPaneTabsDialogProps'));
  assert.match(
    dialog,
    /import\s*\{[\s\S]*?\bmoveManagerTab\b[\s\S]*?\}\s*from '\.\/manager-tabs-store\.ts';/,
    'the dialog reorders through the shared manager tab store',
  );
  assert.match(
    dialog,
    /import\s*\{[\s\S]*?\bisPrimaryManagerTab\b[\s\S]*?\}\s*from '\.\/manager-tabs\.ts';/,
    'the dialog validates dragged manager ids',
  );
  for (const token of [
    'draggable',
    'onDragStart={event => {',
    'onDragOver={event => {',
    'onDragLeave={event => {',
    'onDrop={event => {',
    'onDragEnd={() => {',
    "event.dataTransfer.setData('text/plain', tab.id);",
    'moveManagerTab(',
    'isPrimaryManagerTab(sourceId)',
    'is-drop-before',
    'is-drop-after',
    'is-dragging',
    'suppressClickUntil',
  ]) {
    assert.ok(dialog.includes(token), `the dialog wiring stays visible: ${token}`);
  }
  assert.ok(dialog.includes('data-manager-id={tab.id}'), 'the row keeps its manager identity for drop targets');
  assert.equal(/dimxpert/i.test(stripComments(dialog)), false, 'the dialog fabricates no DimXpertManager row');
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'the dialog carries no hard-coded Chinese copy');
  for (const token of [
    'invoke(', 'queueCadCommand', 'localStorage', 'sessionStorage', 'indexedDB', 'fetch(', '@tauri-apps',
    'runCommand', 'submitCommand', 'cad_command',
  ]) {
    assert.equal(dialog.includes(token), false, `the dialog must not add ${token}`);
  }
});

test('the dialog dismisses through close, Escape and the backdrop and restores focus', async () => {
  const dialog = await readModule(DIALOG);
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  assert.ok(dialog.includes("if (event.key !== 'Escape' || event.isComposing) return;"));
  assert.ok(dialog.includes("window.addEventListener('keydown', onKeyDown, true);"));
  assert.ok(dialog.includes("window.removeEventListener('keydown', onKeyDown, true);"));
  assert.ok(dialog.includes('event.preventDefault();') && dialog.includes('event.stopPropagation();'));
  assert.ok(dialog.includes('onClick={onClose}'));
  assert.ok(dialog.includes('previousFocus.current = document.activeElement;'));
  assert.ok(dialog.includes('if (previous instanceof HTMLElement && previous.isConnected) previous.focus({ preventScroll: true });'));
  assert.ok(dialog.includes('dialogRef.current?.focus?.({ preventScroll: true });'));
});

test('both catalogs carry the customize keys and all four manager labels', async () => {
  const [zh, en] = await Promise.all([readCatalog('zh-CN'), readCatalog('en')]);

  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(zh['mechanical.manager.customize'], '自定义…');
  assert.equal(en['mechanical.manager.customize'], 'Customize…');
  assert.equal(zh['mechanical.manager.customize_tabs'], '自定义管理器窗格选项卡');
  assert.equal(en['mechanical.manager.customize_tabs'], 'Customize Manager Pane Tabs');
  assert.equal(MECHANICAL_MANAGER_CUSTOMIZE_KEY, 'mechanical.manager.customize');
  assert.equal(MECHANICAL_MANAGER_CUSTOMIZE_TABS_KEY, 'mechanical.manager.customize_tabs');
  for (const tab of MECHANICAL_MANAGER_TABS) {
    assert.equal(typeof zh[tab.labelKey], 'string', `zh-CN is missing ${tab.labelKey}`);
    assert.equal(typeof en[tab.labelKey], 'string', `en is missing ${tab.labelKey}`);
    assert.ok(zh[tab.labelKey].length > 0 && en[tab.labelKey].length > 0);
  }
  for (const value of [
    zh['mechanical.manager.customize'],
    en['mechanical.manager.customize'],
    zh['mechanical.manager.customize_tabs'],
    en['mechanical.manager.customize_tabs'],
  ]) {
    assert.doesNotMatch(value, /solidworks|sketchup|revit|autocad/i);
    assert.doesNotMatch(value, /未实现|pending|宿主|host|not implemented/i);
  }
});

test('the dialog stylesheet stays mechanical-scoped and self-contained', async () => {
  const css = await readModule(CSS);
  const clean = stripCssComments(css);
  const selectors = [];
  for (const match of clean.matchAll(/([^{}]+)\{/g)) selectors.push(match[1].trim());
  const dialogSelectors = selectors.filter(selector => selector.includes('.sw-manager-tabs'));
  assert.ok(dialogSelectors.length > 0, 'the stylesheet has dialog rules');
  for (const selector of dialogSelectors) {
    assert.ok(
      selector.startsWith(':root[data-domain="mechanical"]'),
      `every dialog selector is mechanical-scoped: ${selector}`,
    );
  }
  for (const token of [
    '.sw-manager-tabs__backdrop',
    '.sw-manager-tabs',
    '.sw-manager-tabs__head',
    '.sw-manager-tabs__list',
    '.sw-manager-tabs__row',
    'input[type="checkbox"]',
    ':focus-visible',
    ':disabled',
    'opacity:',
    '.sw-manager-tabs__row[draggable="true"]',
    '.sw-manager-tabs__row.is-dragging',
    '.sw-manager-tabs__row.is-drop-before::before',
    '.sw-manager-tabs__row.is-drop-after::before',
    'cursor: grab;',
    'cursor: grabbing;',
    'pointer-events: none;',
    '@media (max-width: 1024px)',
  ]) {
    assert.ok(clean.includes(token), `${token} is present`);
  }
  assert.doesNotMatch(css, /solidworks|sketchup|revit|autocad|https?:\/\/|@import|url\(/i);
  assert.doesNotMatch(css, /未实现|pending|宿主|host/i);
  assert.equal(/--[a-z0-9-]+\s*:/.test(clean), false, 'no shared token is redefined');
  assert.ok((await readModule(DIALOG)).includes("import './mechanical-manager-pane-tabs.css';"));
});

test('the touched manager-tab files stay under the code-file ceiling', async () => {
  const files = [
    ['manager-tabs.ts', await readModule(DATA)],
    ['manager-tabs-store.ts', await readModule(STORE)],
    ['ManagerPaneTabsDialog.tsx', await readModule(DIALOG)],
    ['mechanical-manager-pane-tabs.css', await readModule(CSS)],
    ['DomainTray.tsx', await readModule(TRAY)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
