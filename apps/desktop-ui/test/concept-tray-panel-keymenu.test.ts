// Concept Default Tray panel header keyboard context-menu contract (round 174).
//
// Shift+F10 and the dedicated ContextMenu key on a focused panel header or its
// collapse toggle open the existing panel visibility menu at that real
// header/toggle box. Only the header/toggle target answers; the close button,
// panel bodies, drag handling, Alt+Arrow reorder and the mouse right-click path
// keep their existing behavior. The menu state, placement, keyboard navigation,
// dismissal and focus return are the existing controlled menu reused as-is,
// with a trigger ref for returning focus to the keyboard opener and no new
// state, command, IPC, storage or DOM shim in Node.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { placeContextMenu } from '../src/commands/context-menu.ts';
import {
  trayPanelMenuAnchor,
  trayPanelMenuKey,
} from '../src/domains/concept/tray-panel-menu.ts';

const TRAY = 'domains/concept/ConceptTray.tsx';
const HOOK = 'domains/concept/useDefaultTrayMenu.ts';
const PANEL = 'domains/concept/ConceptTrayPanel.tsx';
const MENU = 'domains/concept/ConceptTrayMenu.tsx';
const SHELL = 'domains/concept/DefaultTrayShell.tsx';
const TRAY_MENU = 'domains/concept/tray-panel-menu.ts';
const CSS = [
  'domains/concept/concept-default-tray.css',
  'domains/concept/concept-tray-drag.css',
];
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

const noModifiers = { ctrl: false, alt: false, meta: false, shift: false };

function gesture(key: string, modifiers = {}, composing = false, guards = {}) {
  return trayPanelMenuKey(key, composing, { ...noModifiers, ...modifiers }, {
    menuOpen: false,
    ...guards,
  });
}

function panelSlice(source: string): string {
  const start = source.indexOf('export function ConceptTrayPanel(');
  assert.ok(start >= 0, 'ConceptTrayPanel is the named panel section');
  return source.slice(start);
}

function moveKeySlice(source: string): string {
  const start = source.indexOf('const moveByKey = useCallback');
  const end = source.indexOf('const floatingWidth =');
  assert.ok(start >= 0 && end > start, 'moveByKey sits before the floating geometry');
  return source.slice(start, end);
}

function triggerSlice(source: string): string {
  const start = source.indexOf('function panelMenuTrigger(');
  const end = source.indexOf('export interface DefaultTrayMenuOptions');
  assert.ok(start >= 0 && end > start, 'panelMenuTrigger sits before DefaultTrayMenuOptions');
  return source.slice(start, end);
}

test('Shift+F10 and the ContextMenu key are the only panel menu gestures', () => {
  assert.equal(gesture('F10', { shift: true }), 'shift-f10');
  assert.equal(gesture('F10'), null, 'plain F10 stays with the shell');
  for (const modifier of ['ctrl', 'alt', 'meta']) {
    assert.equal(gesture('F10', { shift: true, [modifier]: true }), null, `Shift+${modifier}+F10`);
    assert.equal(gesture('F10', { [modifier]: true }), null, `${modifier}+F10`);
    assert.equal(gesture('ContextMenu', { [modifier]: true }), null, `${modifier}+ContextMenu`);
  }
  assert.equal(gesture('ContextMenu'), 'context-menu');
  assert.equal(gesture('ContextMenu', { shift: true }), null, 'Shift+ContextMenu is not a menu gesture');
  for (const key of [
    'F2', 'Delete', 'Enter', ' ', 'ArrowUp', 'ArrowDown', 'Home', 'End',
    'Tab', 'Escape', 'F11', 'ContextMenu2',
  ]) {
    assert.equal(gesture(key, { shift: true }), null, `shifted ${key}`);
    assert.equal(gesture(key), null, key);
  }
  // IME composition and an already open panel menu keep both gestures inert.
  assert.equal(gesture('F10', { shift: true }, true), null);
  assert.equal(gesture('ContextMenu', {}, true), null);
  assert.equal(gesture('F10', { shift: true }, false, { menuOpen: true }), null);
  assert.equal(gesture('ContextMenu', {}, false, { menuOpen: true }), null);
});

test('the keyboard anchor is the real header/toggle box, never a fake zero point', () => {
  assert.deepEqual(trayPanelMenuAnchor({ left: 280, bottom: 190 }), { x: 280, y: 190 });
  assert.deepEqual(trayPanelMenuAnchor({ left: 0, bottom: 0 }), { x: 0, y: 0 });
  // The rect-derived point still flows through the shared placement flip.
  const anchor = trayPanelMenuAnchor({ left: 290, bottom: 300 });
  assert.deepEqual(
    placeContextMenu({
      anchor,
      size: { width: 100, height: 100 },
      viewport: { width: 320, height: 320 },
    }),
    { left: 190, top: 200 },
  );
});

test('only the panel header and its collapse toggle own the keyboard menu wiring', async () => {
  const source = await readModule(TRAY);
  const hook = await readModule(HOOK);
  const shell = await readModule(SHELL);
  const panel = panelSlice(await readModule(PANEL));

  assert.match(hook, /import \{ trayPanelMenuAnchor, trayPanelMenuKey \} from '\.\/tray-panel-menu\.ts';/);
  assert.ok(source.includes("import { panelMenuTrigger, useDefaultTrayMenu } from './useDefaultTrayMenu.ts';"));
  // The header keeps its right-click menu, drag handles, Alt+Arrow keydown and
  // gains the same handler; the toggle has the keyboard handler too. Exactly
  // these two elements in the default tray reference the panel key handler.
  assert.match(panel, /className="concept-tray__panel-head" onContextMenu=\{onOpenMenu\}/);
  assert.match(panel, /draggable=\{draggable\}/);
  assert.match(panel, /onKeyDown=\{event => onMoveKey\(event, panel\.id\)\}/);
  const toggle = panel.slice(
    panel.indexOf('className="concept-tray__toggle"'),
    panel.indexOf('className="concept-tray__panel-close"'),
  );
  assert.match(toggle, /onClick=\{\(\) => onToggle\(panel\.id\)\}/);
  assert.match(toggle, /onKeyDown=\{event => onMoveKey\(event, panel\.id\)\}/);
  assert.match(toggle, /aria-expanded=\{open\}/);
  assert.match(toggle, /aria-controls=\{bodyId\}/);
  assert.match(toggle, /aria-keyshortcuts="Alt\+ArrowUp Alt\+ArrowDown"/);
  assert.equal(
    (panel.match(/onKeyDown=\{event => onMoveKey\(event, panel\.id\)\}/g) ?? []).length,
    2,
    'the header and toggle are the only panel keydown wiring',
  );

  // Target qualification: the header itself or its own collapse toggle only.
  // The close button, body controls and every other target return early.
  const trigger = triggerSlice(hook);
  assert.ok(trigger.includes('if (target === currentTarget) return currentTarget;'));
  assert.ok(trigger.includes('if (!(target instanceof Element)) return null;'));
  assert.ok(trigger.includes("target.closest<HTMLElement>('button.concept-tray__toggle')"));
  assert.ok(trigger.includes('if (toggle === null) return null;'));
  assert.ok(trigger.includes("if (currentTarget.classList.contains('concept-tray__toggle')) {"));
  assert.ok(trigger.includes('return currentTarget === toggle ? currentTarget : null;'));
  assert.ok(trigger.includes('return currentTarget.contains(toggle) ? toggle : null;'));
  assert.doesNotMatch(trigger, /\?\?\s*currentTarget/, 'the trigger never falls back to the header');

  // The tray title row, floating titlebar and panel bodies do not gain the key.
  assert.match(shell, /className="concept-tray__head" onContextMenu=\{onOpenMenu\}/);
  assert.match(source, /onOpenMenu=\{openMenu\}/);
});

test('keyboard open reuses the pure helper and existing menu state with a real rect', async () => {
  const source = await readModule(TRAY);
  const hook = await readModule(HOOK);
  const move = moveKeySlice(source);
  const menuStart = hook.indexOf('const openPanelMenuByKey = useCallback');
  const menuEnd = hook.indexOf('useLayoutEffect(() => {');
  assert.ok(menuStart >= 0 && menuEnd > menuStart, 'openPanelMenuByKey sits before the placement effect');
  const menuPart = hook.slice(menuStart, menuEnd);

  assert.ok(move.includes('panelMenuTrigger(event.currentTarget, event.target)'));
  assert.ok(move.includes('openPanelMenuByKey(event, trigger)'));
  assert.ok(menuPart.includes('trayPanelMenuKey('));
  assert.ok(menuPart.includes('event.nativeEvent.isComposing || event.keyCode === 229'));
  assert.ok(menuPart.includes('{ ctrl: event.ctrlKey, alt: event.altKey, meta: event.metaKey, shift: event.shiftKey }'));
  assert.ok(menuPart.includes('{ menuOpen: menu !== null }'));
  assert.ok(menuPart.includes('trigger.getBoundingClientRect()'));
  assert.ok(menuPart.indexOf('if (gesture === null) return;') < menuPart.indexOf('event.preventDefault();'));
  assert.ok(menuPart.indexOf('event.preventDefault();') < menuPart.indexOf('event.stopPropagation();'));
  assert.ok(menuPart.indexOf('event.stopPropagation();') < menuPart.indexOf('trayPanelMenuAnchor('));
  assert.ok(menuPart.indexOf('trayPanelMenuAnchor(') < menuPart.indexOf('setMenu({'));
  assert.match(menuPart, /setMenu\(\{ x: anchor\.x, y: anchor\.y \}\)/);
  assert.doesNotMatch(menuPart, /x:\s*0,\s*y:\s*0/);
  assert.doesNotMatch(menuPart, /openMenu\(event\)/, 'keyboard open does not go through the mouse clientX/clientY path');
});

test('keyboard-opened menus keep existing focus return, dismissal and navigation', async () => {
  const source = await readModule(HOOK);
  const menu = await readModule(MENU);
  const openMenu = source.slice(
    source.indexOf('const openMenu = useCallback'),
    source.indexOf('const closeMenu = useCallback'),
  );
  assert.ok(openMenu.includes('menuTriggerRef.current = null;'), 'the mouse path records no keyboard trigger');
  assert.ok(openMenu.includes('setMenu({ x: event.clientX, y: event.clientY })'));

  const closeMenu = source.slice(
    source.indexOf('const closeMenu = useCallback'),
    source.indexOf('const openPanelMenuByKey = useCallback'),
  );
  assert.ok(closeMenu.includes('const trigger = menuTriggerRef.current;'));
  assert.ok(closeMenu.includes('menuTriggerRef.current = null;'));
  assert.ok(closeMenu.includes('setMenu(null)'));
  assert.ok(closeMenu.includes('setMenuPlaced(null)'));
  assert.ok(closeMenu.includes('if (trigger !== null && trigger.isConnected) trigger.focus({ preventScroll: true });'));

  assert.match(source, /const menuTriggerRef = useRef<HTMLElement \| null>\(null\);/);
  for (const needle of [
    "document.addEventListener('pointerdown', onPointerDown, true)",
    "window.addEventListener('keydown', onKeyDown, true)",
    "window.addEventListener('blur', dismiss)",
    "window.addEventListener('resize', dismiss)",
    "window.addEventListener('scroll', onScroll, true)",
    "document.removeEventListener('pointerdown', onPointerDown, true)",
    "window.removeEventListener('keydown', onKeyDown, true)",
    "event.key !== 'Escape'",
    "event.key === 'ArrowDown'",
    "event.key === 'ArrowUp'",
    "event.key === 'Home'",
    "event.key === 'End'",
    "event.key === 'Tab'",
    "placeContextMenu(",
  ]) {
    assert.ok(source.includes(needle), needle);
  }
  for (const needle of [
    "role=\"menu\"",
    "role=\"menuitemcheckbox\"",
    "role=\"menuitem\"",
    "aria-checked={row.visible}",
    "aria-label={t('concept.tray.menu')}",
  ]) {
    assert.ok(menu.includes(needle), needle);
  }
});

test('the keyboard entry adds no state, command, IPC or storage path', async () => {
  const source = await readModule(TRAY);
  const hook = await readModule(HOOK);
  assert.doesNotMatch(source, /\binvoke\s*\(|\brunCommand\s*\(|\blocalStorage\b|\bsessionStorage\b/);
  assert.doesNotMatch(hook, /\binvoke\s*\(|\brunCommand\s*\(|\blocalStorage\b|\bsessionStorage\b/);
  assert.equal((hook.match(/useState<MenuAnchor \| null>\(null\)/g) ?? []).length, 1);
  assert.equal((hook.match(/const \[menu, setMenu\] = useState/g) ?? []).length, 1);
  assert.equal((source.match(/const \[menu, setMenu\]/g) ?? []).length, 0, 'the body keeps no second menu state');
  // The keyboard trigger is a ref, not a second menu state or a stored value.
  assert.equal((hook.match(/const menuTriggerRef = useRef/g) ?? []).length, 1);
  assert.equal((source.match(/menuTriggerRef/g) ?? []).length, 0, 'the body keeps no trigger ref');

  const helper = await readModule(TRAY_MENU);
  assert.doesNotMatch(helper, /\binvoke\s*\(|\brunCommand\s*\(|\blocalStorage\b|\bsessionStorage\b/);
  assert.doesNotMatch(helper, /document\.|window\./);
});

test('Alt+Arrow reorder, drag, collapse, right-click menu and aria do not regress', async () => {
  const source = await readModule(TRAY);
  const hook = await readModule(HOOK);
  const panel = await readModule(PANEL);
  const menu = await readModule(MENU);
  const shell = await readModule(SHELL);
  for (const needle of [
    'moveConceptTrayPanel(id, event.key === \'ArrowUp\' ? -1 : 1)',
    'event.altKey',
    'hideConceptTrayPanel(id)',
    'setConceptTrayPanelVisible(panel.id, true)',
    'clearFocusedTrayPanel()',
    'dockConceptDefaultTray(\'right\')',
    'toggleTray={toggleTray}',
    'onOpenMenu={openMenu}',
  ]) {
    assert.ok(source.includes(needle), needle);
  }
  for (const needle of [
    'toggleConceptTrayPanel(id)',
    'setConceptDefaultTrayDock(dock)',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  assert.match(shell, /onClick=\{toggleTray\}/);
  assert.match(shell, /className="concept-tray__head" onContextMenu=\{onOpenMenu\}/);
  for (const needle of [
    'onContextMenu={onOpenMenu}',
    'onDragStart={event => onDragStart(event, panel.id)}',
    'onDragOver={event => onDragOver(event, panel.id)}',
    'onDrop={event => onDrop(event, panel.id)}',
    'onDragEnd={event => onDragEnd(event, panel.id)}',
    'onDrag={onDrag}',
    'onClick={() => onToggle(panel.id)}',
    'aria-expanded={open}',
    'aria-controls={bodyId}',
    'aria-keyshortcuts="Alt+ArrowUp Alt+ArrowDown"',
    "aria-label={t('concept.tray.close_panel', { name: title })}",
    'onClick={() => onClosePanel(panel.id)}',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  for (const needle of [
    'aria-checked={row.visible}',
    'onClick={() => onTogglePanel(row.id)}',
  ]) {
    assert.ok(menu.includes(needle), needle);
  }
  // The panel body remains outside the header keydown scope.
  const section = panelSlice(panel);
  assert.ok(section.indexOf('className="concept-tray__panel-head"') < section.indexOf('className="concept-tray__body"'));
  assert.match(section, /<div id=\{bodyId\} className="concept-tray__body" role="region" aria-label=\{title\}>/);
  assert.match(section, /<Body panel=\{panel\} \/>/);
});

test('the tray copy and stylesheets stay bilingual and free of branding or development tone', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.tray.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.tray.')).sort();
  assert.deepEqual(zhKeys, enKeys, 'both catalogs carry the same tray keys');
  assert.ok(zhKeys.length > 0, 'tray keys exist');
  for (const key of zhKeys) {
    assert.ok(String(zh[key]).trim().length > 0, `${key} zh-CN is not empty`);
    assert.ok(String(en[key]).trim().length > 0, `${key} en is not empty`);
    assert.doesNotMatch(String(zh[key]), BANNED, `${key} zh-CN`);
    assert.doesNotMatch(String(en[key]), BANNED, `${key} en`);
  }
  const css = (await Promise.all(CSS.map(name => readModule(name)))).join('\n');
  assert.doesNotMatch(css, BANNED);
});
