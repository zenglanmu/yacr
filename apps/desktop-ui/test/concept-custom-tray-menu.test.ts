// Named tray header and panel header context menus (round 136).
//
// The official traying behavior lets a right-click on a tray or panel header
// choose the panels shown in the tray that was clicked. The custom-tray menu
// rows and their toggle transition are exercised against the live tray store;
// the React window, keyboard/placement wiring and the untouched Default Tray
// menu are source-checked because these suites run plain Node without a DOM.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { CONCEPT_TRAY } from '../src/domains/concept/tray.ts';
import {
  CONCEPT_DEFAULT_TRAY_ID,
  conceptTrayForPanel,
  conceptTrayLayoutSnapshot,
  createConceptTray,
  deleteConceptTray,
  floatConceptTrayPanel,
  floatingConceptTrayPanelIds,
  isConceptTrayPanelVisible,
  reloadConceptTrayLayoutFromStorage,
  resetConceptTrayPanels,
  setConceptTrayPanel,
  setConceptTrayPanelVisible,
  subscribeConceptTrayLayout,
} from '../src/domains/concept/tray-layout.ts';
import {
  conceptCustomTrayMenuRows,
  toggleConceptCustomTrayPanel,
} from '../src/domains/concept/tray-menu.ts';
import {
  CONCEPT_TRAY_LAYOUT_STORAGE_KEY,
  resetConceptTrayStorageForTests,
  setConceptTrayStorageForTests,
} from '../src/domains/concept/tray-storage.ts';

const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

function cleanup() {
  resetConceptTrayStorageForTests();
  resetConceptTrayPanels();
}

beforeEach(cleanup);
afterEach(cleanup);

function createStorage() {
  const data = new Map();
  return {
    data,
    getItem(key) {
      return data.has(key) ? data.get(key) : null;
    },
    setItem(key, value) {
      data.set(key, String(value));
    },
    removeItem(key) {
      data.delete(key);
    },
  };
}

test('named tray menu rows list every panel and check visible members', () => {
  const tray = createConceptTray('Work');
  assert.ok(tray);
  const emptyRows = conceptCustomTrayMenuRows(tray);
  assert.deepEqual(
    emptyRows.map(row => row.id),
    CONCEPT_TRAY.map(panel => panel.id),
    'the menu lists all 14 panels in session order',
  );
  assert.ok(emptyRows.every(row => row.checked === false), 'an empty tray checks nothing');
  for (const row of emptyRows) {
    const panel = CONCEPT_TRAY.find(entry => entry.id === row.id);
    assert.ok(panel);
    assert.equal(row.titleKey, panel.titleKey);
  }

  assert.equal(setConceptTrayPanel(tray, 'concept.materials', true), true);
  const rows = conceptCustomTrayMenuRows(tray);
  assert.equal(rows.find(row => row.id === 'concept.materials')?.checked, true);
  assert.equal(rows.filter(row => row.checked).length, 1);

  // A literal plugin title survives the row model.
  const titled = conceptCustomTrayMenuRows(tray, [
    { id: 'concept.materials', titleKey: 'plugin.title', title: 'Materials' },
  ]);
  assert.equal(titled.length, 1);
  assert.equal(titled[0].title, 'Materials');
  assert.equal(titled[0].checked, true);

  // Unknown, blank and non-string tray ids are safe.
  assert.deepEqual(conceptCustomTrayMenuRows('tray-unknown'), []);
  assert.deepEqual(conceptCustomTrayMenuRows(''), []);
  assert.deepEqual(conceptCustomTrayMenuRows(null), []);
});

test('checking a row moves a panel in from Default Tray, hidden, floating or another tray', () => {
  const a = createConceptTray('A');
  const b = createConceptTray('B');
  assert.ok(a);
  assert.ok(b);

  // Default Tray -> named tray.
  assert.equal(toggleConceptCustomTrayPanel(a, 'concept.materials'), true);
  assert.equal(conceptTrayForPanel('concept.materials'), a);
  assert.equal(conceptCustomTrayMenuRows(a).find(row => row.id === 'concept.materials')?.checked, true);
  assert.equal(isConceptTrayPanelVisible('concept.materials'), true);

  // Hidden -> named tray (shows the panel again).
  setConceptTrayPanelVisible('concept.tags', false);
  assert.equal(conceptTrayForPanel('concept.tags'), null);
  assert.equal(
    conceptCustomTrayMenuRows(a).find(row => row.id === 'concept.tags')?.checked,
    false,
    'a hidden panel is listed unchecked so it can be restored',
  );
  assert.equal(toggleConceptCustomTrayPanel(a, 'concept.tags'), true);
  assert.equal(isConceptTrayPanelVisible('concept.tags'), true);
  assert.equal(conceptTrayForPanel('concept.tags'), a);

  // Floating panel -> named tray (closes its floating window).
  floatConceptTrayPanel('concept.styles', { x: 5, y: 6 });
  assert.deepEqual([...floatingConceptTrayPanelIds()], ['concept.styles']);
  assert.equal(conceptCustomTrayMenuRows(a).find(row => row.id === 'concept.styles')?.checked, false);
  assert.equal(toggleConceptCustomTrayPanel(a, 'concept.styles'), true);
  assert.deepEqual([...floatingConceptTrayPanelIds()], []);
  assert.equal(conceptTrayForPanel('concept.styles'), a);

  // Another named tray -> this named tray, with unique ownership.
  assert.equal(setConceptTrayPanel(b, 'concept.fog', true), true);
  assert.equal(conceptCustomTrayMenuRows(b).find(row => row.id === 'concept.fog')?.checked, true);
  assert.equal(toggleConceptCustomTrayPanel(a, 'concept.fog'), true);
  assert.equal(conceptTrayForPanel('concept.fog'), a);
  assert.equal(conceptCustomTrayMenuRows(b).find(row => row.id === 'concept.fog')?.checked, false);

  // Unchecking returns the panel to the Default Tray visible and keeps it in
  // the menu so it can be checked again.
  assert.equal(toggleConceptCustomTrayPanel(a, 'concept.materials'), true);
  assert.equal(conceptTrayForPanel('concept.materials'), CONCEPT_DEFAULT_TRAY_ID);
  assert.equal(isConceptTrayPanelVisible('concept.materials'), true);
  const material = conceptCustomTrayMenuRows(a).find(row => row.id === 'concept.materials');
  assert.ok(material, 'an unchecked panel stays listed');
  assert.equal(material.checked, false);
  assert.equal(toggleConceptCustomTrayPanel(a, 'concept.materials'), true);
  assert.equal(conceptTrayForPanel('concept.materials'), a);

  // Unknown tray/panel ids are refused without publishing.
  const settled = conceptTrayLayoutSnapshot();
  assert.equal(toggleConceptCustomTrayPanel('tray-unknown', 'concept.materials'), false);
  assert.equal(toggleConceptCustomTrayPanel(a, 'concept.unknown'), false);
  assert.equal(toggleConceptCustomTrayPanel(a, ''), false);
  assert.equal(conceptTrayLayoutSnapshot(), settled);
});

test('named tray menus are safe for empty, single-panel, hidden and deleted trays', () => {
  const empty = createConceptTray('Empty');
  const single = createConceptTray('Single');
  assert.ok(empty);
  assert.ok(single);
  assert.ok(conceptCustomTrayMenuRows(empty).every(row => row.checked === false));
  assert.equal(toggleConceptCustomTrayPanel(empty, 'concept.outliner'), true);
  assert.deepEqual(
    conceptCustomTrayMenuRows(empty).filter(row => row.checked).map(row => row.id),
    ['concept.outliner'],
  );

  assert.equal(toggleConceptCustomTrayPanel(empty, 'concept.outliner'), true);
  // Hiding the single member removes it from the tray; the menu row unchecks.
  assert.equal(setConceptTrayPanel(single, 'concept.shadows', true), true);
  setConceptTrayPanelVisible('concept.shadows', false);
  assert.ok(conceptCustomTrayMenuRows(single).every(row => row.checked === false));
  assert.equal(conceptTrayForPanel('concept.shadows'), null);
  assert.equal(toggleConceptCustomTrayPanel(single, 'concept.shadows'), true);
  assert.equal(conceptTrayForPanel('concept.shadows'), single);

  assert.equal(deleteConceptTray(single), true);
  assert.deepEqual(conceptCustomTrayMenuRows(single), []);
  assert.equal(toggleConceptCustomTrayPanel(single, 'concept.shadows'), false);
});

test('named tray menu toggles notify subscribers and persist the layout', () => {
  const storage = createStorage();
  setConceptTrayStorageForTests(storage);
  reloadConceptTrayLayoutFromStorage();
  const tray = createConceptTray('Work');
  assert.ok(tray);

  let notifications = 0;
  const unsubscribe = subscribeConceptTrayLayout(() => { notifications += 1; });
  assert.equal(toggleConceptCustomTrayPanel(tray, 'concept.materials'), true);
  assert.equal(notifications, 1, 'the real tray store publishes the change');
  const saved = JSON.parse(storage.data.get(CONCEPT_TRAY_LAYOUT_STORAGE_KEY));
  assert.deepEqual(
    saved.trays.find(entry => entry.id === tray).panelIds,
    ['concept.materials'],
  );
  assert.equal(saved.hidden.includes('concept.materials'), false);

  assert.equal(toggleConceptCustomTrayPanel(tray, 'concept.materials'), true);
  assert.equal(notifications, 2);
  const savedAfter = JSON.parse(storage.data.get(CONCEPT_TRAY_LAYOUT_STORAGE_KEY));
  assert.deepEqual(savedAfter.trays.find(entry => entry.id === tray).panelIds, []);
  unsubscribe();
});

test('custom tray title and panel headers open the same checked panel menu', async () => {
  const source = await readModule('domains/concept/ConceptCustomTrays.tsx');
  const hook = await readModule('domains/concept/useCustomTrayMenu.ts');
  const panel = await readModule('domains/concept/CustomTrayPanel.tsx');
  const menu = await readModule('domains/concept/CustomTrayMenu.tsx');
  assert.match(hook, /import \{ conceptCustomTrayMenuRows, toggleConceptCustomTrayPanel \} from '\.\/tray-menu\.ts';/);
  assert.match(hook, /const menuRows = useMemo\(/);
  assert.match(hook, /conceptCustomTrayMenuRows\(tray\.id\)/);
  assert.match(source, /<header[\s\S]*?onContextMenu=\{openMenu\}/);
  assert.match(panel, /onContextMenu=\{openPanelMenu\}/);
  assert.match(menu, /role="menu"/);
  assert.match(menu, /role="menuitemcheckbox"/);
  assert.match(menu, /aria-checked=\{row\.checked\}/);
  assert.ok(menu.includes('aria-label={t(\'concept.traywindow.menu_named\', { name: tray.name })}'));
  assert.ok(menu.includes('className="concept-custom-tray__menu-title"'));
  assert.match(hook, /toggleConceptCustomTrayPanel\(tray\.id, rowId\)/);
  assert.match(menu, /onTogglePanel\(row\.id\)/);
  assert.match(menu, /row\.checked \? '✓' : ''/);
  assert.match(menu, /row\.title \?\? t\(row\.titleKey\)/);
  assert.match(menu, /t\('concept\.trays\.manage'\)/);
  assert.match(hook, /selectManageTraysTray\(tray\.id\)/);
  assert.match(hook, /openManageTraysDialog\(\)/);
  assert.doesNotMatch(source, /backdrop/i);
  assert.doesNotMatch(source, /createPortal/);
  assert.doesNotMatch(hook, /backdrop/i);
  assert.doesNotMatch(hook, /createPortal/);
  assert.doesNotMatch(menu, /backdrop/i);
  assert.doesNotMatch(menu, /createPortal/);
  assert.doesNotMatch(source, /\binvoke\(/);
  assert.doesNotMatch(source, /@tauri-apps/);
  assert.doesNotMatch(source, /cad_command/);
  assert.doesNotMatch(hook, /\binvoke\(/);
  assert.doesNotMatch(hook, /@tauri-apps/);
  assert.doesNotMatch(hook, /cad_command/);
});

test('custom tray menu positions, focuses, navigates and dismisses like the Default Tray menu', async () => {
  const source = await readModule('domains/concept/ConceptCustomTrays.tsx');
  const hook = await readModule('domains/concept/useCustomTrayMenu.ts');
  const menu = await readModule('domains/concept/CustomTrayMenu.tsx');
  assert.match(hook, /import \{ placeContextMenu \} from '\.\.\/\.\.\/commands\/context-menu\.ts';/);
  assert.match(hook, /placeContextMenu\(\{/);
  assert.match(menu, /menuPlaced === null \? 'is-unplaced' : ''/);
  assert.match(source, /menuRef/);
  assert.match(source, /onKeyDown=\{onMenuKeyDown\}/);
  assert.match(hook, /querySelector<HTMLButtonElement>\('\[role="menuitemcheckbox"\], \[role="menuitem"\]'\)/);
  assert.match(hook, /\(first \?\? root\)\?\.focus\(\{ preventScroll: true \}\)/);
  assert.match(hook, /event\.key === 'ArrowDown'/);
  assert.match(hook, /event\.key === 'ArrowUp'/);
  assert.match(hook, /event\.key === 'Home'/);
  assert.match(hook, /event\.key === 'End'/);
  assert.match(hook, /event\.key === 'Tab'/);
  assert.match(hook, /event\.key === 'Escape'/);
  assert.match(hook, /document\.addEventListener\('pointerdown', onPointerDown, true\)/);
  assert.match(hook, /window\.addEventListener\('keydown', onKeyDown, true\)/);
  assert.match(hook, /window\.addEventListener\('blur', dismiss\)/);
  assert.match(hook, /window\.addEventListener\('resize', dismiss\)/);
  assert.match(hook, /window\.addEventListener\('scroll', onScroll, true\)/);
  assert.match(hook, /document\.removeEventListener\('pointerdown', onPointerDown, true\)/);
  assert.match(hook, /window\.removeEventListener\('keydown', onKeyDown, true\)/);
  assert.match(menu, /onContextMenu=\{event => event\.preventDefault\(\)\}/);
});

test('panel headers keep drag, Alt+Arrow reorder, collapse and close while right-click opens the menu', async () => {
  const source = await readModule('domains/concept/ConceptCustomTrays.tsx');
  const hook = await readModule('domains/concept/useCustomTrayMenu.ts');
  const panel = await readModule('domains/concept/CustomTrayPanel.tsx');
  assert.match(panel, /className="concept-tray__panel-head"/);
  assert.match(panel, /draggable/);
  assert.match(panel, /onContextMenu=\{openPanelMenu\}/);
  assert.match(panel, /onDragStart=\{event => \{/);
  assert.match(panel, /pointerButton\.current !== null && pointerButton\.current !== 0/);
  assert.match(panel, /onKeyDown=\{event => onMoveKey\(event, panel\.id\)\}/);
  assert.match(panel, /aria-keyshortcuts="Alt\+ArrowUp Alt\+ArrowDown"/);
  assert.match(panel, /onClick=\{onClose\}/);
  assert.match(source, /setConceptTrayPanelVisible\(panel\.id, false\)/);
  const panelMenu = panel.slice(
    panel.indexOf('function openPanelMenu'),
    panel.indexOf('function clearPointerButton'),
  );
  assert.match(panelMenu, /event\.preventDefault\(\)/);
  assert.match(panelMenu, /event\.stopPropagation\(\)/);
  assert.match(panelMenu, /onOpenMenu\(event\)/);
  assert.doesNotMatch(panelMenu, /onDragStart|beginConceptTrayPanelDrag|onToggle|setConceptTrayPosition/);

  const windowPart = source.slice(source.indexOf('function CustomTrayWindow('));
  assert.match(windowPart, /onPointerDown=\{onPointerDown\}/);
  assert.match(windowPart, /if \(event\.button !== 0\) return;/);
  assert.match(windowPart, /moveConceptCustomTrayPanel\(tray\.id, id, event\.key === 'ArrowUp' \? -1 : 1\)/);
  assert.match(windowPart, /reorderConceptCustomTrayPanel\(tray\.id, active, targetId, position\)/);
  assert.match(windowPart, /setConceptTrayVisible\(tray\.id, false\)/);
  assert.match(windowPart, /setConceptTrayPosition\(tray\.id, next\)/);
  const openMenu = hook.slice(
    hook.indexOf('const openMenu = useCallback'),
    hook.indexOf('const closeMenu = useCallback'),
  );
  assert.match(openMenu, /event\.preventDefault\(\)/);
  assert.match(openMenu, /event\.stopPropagation\(\)/);
  assert.doesNotMatch(openMenu, /beginConceptTrayPanelDrag|setConceptTrayPosition|reorderConceptCustomTrayPanel/);
});

test('the Default Tray panel menu keeps its existing global-visibility behavior', async () => {
  const defaultTray = await readModule('domains/concept/ConceptTray.tsx');
  const defaultHook = await readModule('domains/concept/useDefaultTrayMenu.ts');
  const defaultMenu = await readModule('domains/concept/ConceptTrayMenu.tsx');
  const defaultShell = await readModule('domains/concept/DefaultTrayShell.tsx');
  assert.match(defaultHook, /conceptTrayMenuRows\(panels, layout\.hidden\)/);
  assert.match(defaultHook, /toggleConceptTrayPanel\(id\)/);
  assert.match(defaultMenu, /onClick=\{\(\) => onTogglePanel\(row\.id\)\}/);
  assert.match(defaultMenu, /aria-checked=\{row\.visible\}/);
  assert.match(defaultMenu, /role="menuitemcheckbox"/);
  assert.match(defaultShell, /onContextMenu=\{onOpenMenu\}/);
  assert.match(defaultTray, /onOpenMenu=\{openMenu\}/);
  assert.doesNotMatch(`${defaultTray}\n${defaultHook}\n${defaultShell}\n${defaultMenu}`, /conceptCustomTrayMenuRows|toggleConceptCustomTrayPanel/);

  const helper = await readModule('domains/concept/tray-menu.ts');
  assert.match(helper, /export function conceptTrayMenuChecked\(/);
  assert.match(helper, /export function conceptTrayMenuLabel\(/);
  assert.match(helper, /export function conceptCustomTrayMenuRows\(/);
  assert.match(helper, /export function toggleConceptCustomTrayPanel\(/);
  assert.match(helper, /return setConceptTrayPanel\(trayId, panelId, !row\.checked\);/);
  assert.match(helper, /return conceptTrayMenuRows\(panels, layout\.hidden\)\.map/);
});

test('the named tray menu copy and styles are user-facing in both catalogs', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const key = 'concept.traywindow.menu_named';
  assert.equal(zh[key], '托盘选项：{name}');
  assert.equal(en[key], 'Tray options: {name}');
  for (const catalog of [zh, en]) {
    assert.doesNotMatch(catalog[key], BANNED);
  }
  const prefix = name =>
    name.startsWith('concept.trays.') || name.startsWith('concept.tray.') || name.startsWith('concept.traywindow.');
  assert.deepEqual(
    Object.keys(zh).filter(prefix).sort(),
    Object.keys(en).filter(prefix).sort(),
    'both catalogs carry the same tray keys',
  );

  const css = await readModule('domains/concept/concept-custom-trays.css');
  assert.match(css, /\.concept-tray--default\.concept-custom-tray \.concept-custom-tray__menu-title \{/);
  assert.match(css, /border-bottom:\s*1px solid var\(--sw-tray-menu-border\);/);
  assert.match(css, /text-overflow:\s*ellipsis;/);

  for (const file of [
    'domains/concept/ConceptCustomTrays.tsx',
    'domains/concept/useCustomTrayMenu.ts',
    'domains/concept/CustomTrayPanel.tsx',
    'domains/concept/CustomTrayMenu.tsx',
    'domains/concept/concept-custom-trays.css',
  ]) {
    assert.doesNotMatch(await readModule(file), BANNED, `${file} contains wording that must stay out of the UI`);
  }
});
