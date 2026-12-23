// Temporary floating tray title-bar menu (round 137).
//
// The temporary tray is the single-panel floating window. Right-clicking its
// title bar opens the shared tray options menu with the real Make Tray and
// Close actions; Make Tray turns the window into a named tray, Close hides the
// panel. The menu model and the store transitions are exercised against the
// live tray store; the React wiring, keyboard/focus and dismissal behavior are
// source-checked because these suites run plain Node without a DOM.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { CONCEPT_TRAY } from '../src/domains/concept/tray.ts';
import { conceptFloatingTrayMenuModel } from '../src/domains/concept/floating-panels.ts';
import {
  CONCEPT_DEFAULT_TRAY_ID,
  closeConceptTrayFloatingPanel,
  conceptTrayForPanel,
  conceptTrayLayoutSnapshot,
  floatConceptTrayPanel,
  floatingConceptTrayPanelIds,
  isConceptTrayPanelVisible,
  makeConceptTrayFromPanel,
  reloadConceptTrayLayoutFromStorage,
  resetConceptTrayPanels,
  setConceptTrayPanelVisible,
  subscribeConceptTrayLayout,
} from '../src/domains/concept/tray-layout.ts';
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

test('temporary tray title-bar menu rows are enabled only for a known floating panel', () => {
  const idle = conceptFloatingTrayMenuModel('concept.scenes');
  assert.equal(idle.labelKey, 'concept.traywindow.menu');
  assert.deepEqual(
    idle.rows.map(row => [row.action, row.labelKey, row.enabled]),
    [
      ['make-tray', 'concept.tray.make_tray', false],
      ['close', 'concept.tray.close_panel', false],
    ],
  );
  assert.ok(Object.isFrozen(idle));
  assert.ok(Object.isFrozen(idle.rows));
  for (const row of idle.rows) assert.ok(Object.isFrozen(row));

  // Unknown, blank and narrowed panel lists never offer actions.
  for (const id of ['concept.unknown', '', null]) {
    const row = conceptFloatingTrayMenuModel(id);
    assert.ok(row.rows.every(entry => entry.enabled === false), String(id));
  }
  const excluded = conceptFloatingTrayMenuModel(
    'concept.scenes',
    CONCEPT_TRAY.filter(panel => panel.id !== 'concept.scenes'),
  );
  assert.ok(excluded.rows.every(entry => entry.enabled === false));

  // A floated panel can run both real actions.
  floatConceptTrayPanel('concept.scenes', { x: 10, y: 20 });
  const floating = conceptFloatingTrayMenuModel('concept.scenes');
  assert.deepEqual(floating.rows.map(row => row.enabled), [true, true]);

  // Hiding closes the temporary window, so both rows become disabled again.
  setConceptTrayPanelVisible('concept.scenes', false);
  const hidden = conceptFloatingTrayMenuModel('concept.scenes');
  assert.deepEqual(hidden.rows.map(row => row.enabled), [false, false]);
});

test('Make Tray turns the temporary window into a named tray and refuses without side effects', () => {
  floatConceptTrayPanel('concept.scenes', { x: 40, y: 50 });
  let notifications = 0;
  const unsubscribe = subscribeConceptTrayLayout(() => { notifications += 1; });
  const created = makeConceptTrayFromPanel('concept.scenes', 'Scene Tray');
  assert.ok(created);
  assert.equal(notifications, 1, 'the real tray store publishes the conversion');
  assert.deepEqual([...floatingConceptTrayPanelIds()], []);
  const tray = conceptTrayLayoutSnapshot().trays.find(entry => entry.id === created);
  assert.equal(tray?.name, 'Scene Tray');
  assert.deepEqual([...tray?.panelIds ?? []], ['concept.scenes']);
  assert.deepEqual(tray?.position, { x: 40, y: 50 });
  assert.equal(tray?.visible, true);
  assert.equal(conceptTrayForPanel('concept.scenes'), created);
  assert.ok(conceptFloatingTrayMenuModel('concept.scenes').rows.every(row => !row.enabled));

  // A used name is refused: the floating window, its position and its menu stay.
  floatConceptTrayPanel('concept.styles', { x: 1, y: 2 });
  const beforeRefusal = conceptTrayLayoutSnapshot();
  assert.equal(makeConceptTrayFromPanel('concept.styles', 'Scene Tray'), null);
  assert.equal(conceptTrayLayoutSnapshot(), beforeRefusal);
  assert.deepEqual([...floatingConceptTrayPanelIds()], ['concept.styles']);
  assert.equal(conceptTrayLayoutSnapshot().trays.length, 1);
  assert.equal(conceptTrayForPanel('concept.styles'), CONCEPT_DEFAULT_TRAY_ID);
  assert.deepEqual(
    conceptFloatingTrayMenuModel('concept.styles').rows.map(row => row.enabled),
    [true, true],
    'the temporary window and menu are still live after the refusal',
  );

  // Unknown and no-longer-floating panels are refused as well.
  assert.equal(makeConceptTrayFromPanel('concept.unknown', 'Nope'), null);
  assert.equal(makeConceptTrayFromPanel('concept.scenes', 'Another'), null);
  unsubscribe();
});

test('Make Tray persists the named tray and closes the temporary window through the store', () => {
  const storage = createStorage();
  setConceptTrayStorageForTests(storage);
  reloadConceptTrayLayoutFromStorage();
  floatConceptTrayPanel('concept.tags', { x: 12, y: 34 });
  const created = makeConceptTrayFromPanel('concept.tags', 'Tags Tray');
  assert.ok(created);
  assert.deepEqual([...floatingConceptTrayPanelIds()], []);
  const saved = JSON.parse(storage.data.get(CONCEPT_TRAY_LAYOUT_STORAGE_KEY) ?? '{}');
  assert.deepEqual(saved.trays.find(entry => entry.id === created)?.panelIds, ['concept.tags']);
  assert.deepEqual(saved.floating, []);
});

test('the Close menu action hides the floating panel for real and is a no-op when already closed', () => {
  floatConceptTrayPanel('concept.fog', { x: 3, y: 4 });
  closeConceptTrayFloatingPanel('concept.fog');
  assert.deepEqual([...floatingConceptTrayPanelIds()], []);
  assert.equal(isConceptTrayPanelVisible('concept.fog'), false);
  assert.equal(conceptTrayForPanel('concept.fog'), null);
  assert.ok(conceptFloatingTrayMenuModel('concept.fog').rows.every(row => !row.enabled));
  const settled = conceptTrayLayoutSnapshot();
  closeConceptTrayFloatingPanel('concept.fog');
  assert.equal(conceptTrayLayoutSnapshot(), settled);
});

test('the temporary tray title bar opens the shared menu without dragging, docking or closing', async () => {
  const source = await readModule('domains/concept/ConceptFloatingTrays.tsx');
  const hook = await readModule('domains/concept/useFloatingTrayMenu.ts');
  assert.match(hook, /import \{ placeContextMenu \} from '\.\.\/\.\.\/commands\/context-menu\.ts';/);
  assert.match(hook, /conceptFloatingTrayMenuModel\(panelId\)/);
  assert.match(source, /<header[\s\S]*?onContextMenu=\{openMenu\}/);
  const openMenu = hook.slice(
    hook.indexOf('const openMenu = useCallback'),
    hook.indexOf('const closeMenu = useCallback'),
  );
  assert.match(openMenu, /event\.preventDefault\(\)/);
  assert.match(openMenu, /event\.stopPropagation\(\)/);
  assert.match(openMenu, /setMenuError\(null\)/);
  assert.match(openMenu, /setMenu\(\{ x: event\.clientX, y: event\.clientY \}\)/);
  assert.doesNotMatch(
    openMenu,
    /setConceptTrayFloatingPanelPosition|dockConceptTrayPanel|closeConceptTrayFloatingPanel|makeConceptTrayFromPanel|setTrayHidden/,
  );

  // Right-clicking the title never starts a drag: only the primary button drags.
  assert.match(
    source,
    /function onPointerDown\(event: React\.PointerEvent<HTMLElement>\): void \{\s*if \(event\.button !== 0\) return;/,
  );
  // The menu lives beside the title bar, so its clicks and keys never reach
  // the title's pointer handlers or its double-click dock shortcut.
  const headerEnd = source.indexOf('</header>');
  const menuStart = source.indexOf('{menu !== null ? (');
  assert.ok(headerEnd > 0 && menuStart > headerEnd);
  assert.doesNotMatch(source.slice(source.indexOf('<header'), headerEnd), /concept-tray__menu/);
  const menu = source.slice(menuStart, source.indexOf('</section>', menuStart));
  assert.match(menu, /className=\{\['concept-tray__menu', 'concept-floating-tray__menu', menuPlaced === null \? 'is-unplaced' : ''\]/);
  assert.match(menu, /role="menu"/);
  assert.match(menu, /role="menuitem"/);
  assert.match(menu, /menuModel\.rows\.map/);
  assert.match(menu, /<button[\s\S]*?type="button"[\s\S]*?role="menuitem"[\s\S]*?onClick=\{\(\) => runMenuAction\(row\.action\)\}/);
  assert.match(menu, /disabled=\{!row\.enabled\}/);
  assert.match(menu, /aria-disabled=\{row\.enabled \? undefined : 'true'\}/);
  assert.match(menu, /aria-label=\{t\(menuModel\.labelKey\)\}/);
  assert.match(menu, /onKeyDown=\{onMenuKeyDown\}/);
  assert.match(menu, /onContextMenu=\{event => event\.preventDefault\(\)\}/);
  assert.doesNotMatch(menu, /onPointerDown|onDoubleClick/);
});

test('menu actions call the real store and keep a refused Make Tray open and explicit', async () => {
  const source = await readModule('domains/concept/ConceptFloatingTrays.tsx');
  const hook = await readModule('domains/concept/useFloatingTrayMenu.ts');
  const action = hook.slice(
    hook.indexOf('function runMenuAction'),
    hook.indexOf('return {\n    menu,'),
  );
  assert.match(action, /const name = suggestConceptTrayName\(t\);/);
  assert.match(action, /const created = makeConceptTrayFromPanel\(panelId, name\);/);
  assert.match(action, /if \(created === null\) \{/);
  assert.match(action, /setMenuError\(t\('concept\.floating\.make_tray_failed'\)\);/);
  assert.match(action, /return;\s*\}\s*closeMenu\(false\);/);
  assert.match(action, /closeConceptTrayFloatingPanel\(panelId\);\s*closeMenu\(false\);/);
  assert.match(source, /role="alert"/);
  assert.match(source, /menuError !== null/);
  for (const file of [source, hook]) {
    assert.doesNotMatch(file, /\binvoke\(/);
    assert.doesNotMatch(file, /@tauri-apps/);
    assert.doesNotMatch(file, /cad_command/);
    assert.doesNotMatch(file, /createPortal/);
  }
});

test('the menu focuses and navigates its rows, dismisses outside, and closes before the window', async () => {
  const source = await readModule('domains/concept/ConceptFloatingTrays.tsx');
  const hook = await readModule('domains/concept/useFloatingTrayMenu.ts');
  assert.match(hook, /placeContextMenu\(\{/);
  assert.match(source, /menuPlaced === null \? 'is-unplaced' : ''/);
  assert.match(source, /menuRef/);
  assert.match(hook, /menuRef/);
  assert.match(hook, /querySelector<HTMLButtonElement>\('\[role="menuitem"\]:not\(:disabled\)'\)/);
  assert.match(hook, /\(first \?\? root\)\?\.focus\(\{ preventScroll: true \}\)/);
  assert.match(source, /onKeyDown=\{onMenuKeyDown\}/);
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
  assert.match(hook, /window\.removeEventListener\('blur', dismiss\)/);
  assert.match(hook, /window\.removeEventListener\('resize', dismiss\)/);
  assert.match(hook, /window\.removeEventListener\('scroll', onScroll, true\)/);

  // Escape first closes the menu (capture listener plus the menu handler) and
  // the window's own Escape handler is guarded while the menu is open.
  const menuKey = hook.slice(
    hook.indexOf('function onMenuKeyDown'),
    hook.indexOf('function runMenuAction'),
  );
  assert.match(menuKey, /event\.stopPropagation\(\);\s*closeMenu\(\);/);
  const windowKey = source.slice(
    source.indexOf('function onKeyDown(event: React.KeyboardEvent<HTMLElement>'),
    source.indexOf('  return (', source.indexOf('function onKeyDown(event: React.KeyboardEvent<HTMLElement>')),
  );
  assert.match(windowKey, /if \(menu !== null\) return;/);
  const closeMenu = hook.slice(
    hook.indexOf('const closeMenu = useCallback'),
    hook.indexOf('useLayoutEffect(() => {'),
  );
  assert.match(closeMenu, /setMenuError\(null\)/);
  assert.match(closeMenu, /if \(restoreFocus\) trayRef\.current\?\.focus\(\{ preventScroll: true \}\);/);
});

test('the temporary tray window keeps drag, clamp, dock, close, double-click and Escape', async () => {
  const source = await readModule('domains/concept/ConceptFloatingTrays.tsx');
  assert.match(source, /className="concept-tray--default concept-floating-tray"/);
  assert.match(source, /role="dialog"/);
  assert.match(source, /aria-modal="false"/);
  assert.match(source, /aria-labelledby=\{titleId\}/);
  assert.match(source, /onPointerDown=\{onPointerDown\}/);
  assert.match(source, /setPointerCapture\(event\.pointerId\)/);
  assert.match(source, /setConceptTrayFloatingPanelPosition\(panel\.id, next\)/);
  assert.match(source, /clampConceptFloatingTrayPosition\(/);
  assert.match(source, /defaultConceptFloatingTrayPosition\(/);
  assert.match(source, /dockConceptTrayPanel\(panel\.id\)/);
  assert.match(source, /setTrayHidden\(false\)/);
  assert.match(source, /onDoubleClick=/);
  assert.match(source, /closeConceptTrayFloatingPanel\(panel\.id\)/);
  assert.match(source, /aria-label=\{t\('concept\.floating\.dock_name', \{ name: title \}\)\}/);
  assert.match(source, /aria-label=\{t\('concept\.tray\.close_panel', \{ name: title \}\)\}/);
  assert.match(source, /event\.key !== 'Escape' \|\| event\.nativeEvent\.isComposing/);
  assert.match(source, /tag === 'INPUT' \|\| tag === 'TEXTAREA' \|\| tag === 'SELECT' \|\| target\.isContentEditable/);
  assert.match(source, /<Body panel=\{panel\} \/>/);
});

test('the temporary tray menu copy and styles are bilingual and user-facing', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.floating.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.floating.')).sort();
  assert.deepEqual(zhKeys, enKeys, 'both catalogs carry the same floating keys');
  assert.deepEqual(zhKeys, [
    'concept.floating.dock',
    'concept.floating.dock_name',
    'concept.floating.make_tray_failed',
  ]);
  for (const key of [
    'concept.floating.make_tray_failed',
    'concept.tray.make_tray',
    'concept.tray.close_panel',
    'concept.traywindow.menu',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].length > 0 && en[key].length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} uses development wording`);
    assert.doesNotMatch(en[key], BANNED, `en ${key} uses development wording`);
    const zhPlaceholders = [...zh[key].matchAll(/\{(\w+)\}/g)].map(match => match[1]).sort();
    const enPlaceholders = [...en[key].matchAll(/\{(\w+)\}/g)].map(match => match[1]).sort();
    assert.deepEqual(zhPlaceholders, enPlaceholders, key);
  }
  assert.equal(zh['concept.tray.make_tray'], '设为托盘');
  assert.equal(en['concept.tray.make_tray'], 'Make Tray');
  assert.match(zh['concept.tray.close_panel'], /\{name\}/);
  assert.match(en['concept.tray.close_panel'], /\{name\}/);

  const css = await readModule('domains/concept/concept-tray-drag.css');
  assert.match(css, /\.concept-tray--default \.concept-floating-tray__menu \.concept-tray__menu-item\[aria-disabled='true'\]/);
  assert.match(css, /\.concept-tray--default \.concept-floating-tray__menu-error/);
  assert.match(css, /border-top:\s*1px solid var\(--sw-tray-menu-border\);/);

  for (const file of [
    'domains/concept/floating-panels.ts',
    'domains/concept/ConceptFloatingTrays.tsx',
    'domains/concept/useFloatingTrayMenu.ts',
    'domains/concept/concept-tray-drag.css',
  ]) {
    assert.doesNotMatch(await readModule(file), BANNED, `${file} contains wording that must stay out of the UI`);
  }
});
