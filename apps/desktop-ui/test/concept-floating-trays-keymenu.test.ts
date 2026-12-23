// Concept floating tray title-bar keyboard context-menu contract (round 179).
//
// Shift+F10 and the dedicated ContextMenu key on the focused floating title
// bar open the existing temporary-tray menu (Make Tray / Close), anchored at
// that real title bar box. Only the title bar and its title text qualify; the
// dock/close controls and the panel body keep their own keys. The controlled
// menu, its first-row focus, arrow/Home/End/Tab/Escape keys, outside pointer
// down, blur/resize/scroll dismissal and the mouse right-click path stay as
// they are; a trigger ref returns focus to the title bar after a keyboard
// menu closes. Node has no DOM, so the React wiring is source-checked and the
// pure helpers are imported directly.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { placeContextMenu } from '../src/commands/context-menu.ts';
import {
  trayPanelMenuAllowed,
  trayPanelMenuAnchor,
  trayPanelMenuKey,
} from '../src/domains/concept/tray-panel-menu.ts';

const FLOATING = 'domains/concept/ConceptFloatingTrays.tsx';
const HOOK = 'domains/concept/useFloatingTrayMenu.ts';
const HELPER = 'domains/concept/tray-panel-menu.ts';
const CSS = 'domains/concept/concept-tray-drag.css';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

const noModifiers = { ctrl: false, alt: false, meta: false, shift: false };

function gesture(key, modifiers = {}, composing = false, guards = {}) {
  return trayPanelMenuKey(key, composing, { ...noModifiers, ...modifiers }, {
    menuOpen: false,
    ...guards,
  });
}

function headerSlice(source) {
  const start = source.indexOf('<header');
  const end = source.indexOf('</header>', start);
  assert.ok(start >= 0 && end > start, 'the floating title header is rendered');
  return source.slice(start, end);
}

function keyHandlerSlice(source) {
  const start = source.indexOf('function openMenuByKey');
  const end = source.indexOf('function onMenuKeyDown');
  assert.ok(start >= 0 && end > start, 'openMenuByKey sits before onMenuKeyDown');
  return source.slice(start, end);
}

function triggerSlice(source) {
  const start = source.indexOf('function floatingTrayMenuTrigger');
  const end = source.indexOf('export interface FloatingTrayMenuOptions');
  assert.ok(start >= 0 && end > start, 'floatingTrayMenuTrigger sits before the hook options');
  return source.slice(start, end);
}

test('Shift+F10 and the ContextMenu key are the only title-bar menu gestures', () => {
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
  // IME composition and the helper's own open-menu guard keep both gestures inert.
  assert.equal(gesture('F10', { shift: true }, true), null);
  assert.equal(gesture('ContextMenu', {}, true), null);
  assert.equal(gesture('F10', { shift: true }, false, { menuOpen: true }), null);
  assert.equal(gesture('ContextMenu', {}, false, { menuOpen: true }), null);
  // The open-menu gate is a separate pure fact: the handler consumes the key
  // before asking it, so an already open menu is never stacked.
  assert.equal(trayPanelMenuAllowed({ menuOpen: false }), true);
  assert.equal(trayPanelMenuAllowed({ menuOpen: true }), false);
});

test('the keyboard anchor is the real title-bar box, never a fake zero point', () => {
  assert.deepEqual(trayPanelMenuAnchor({ left: 280, bottom: 190 }), { x: 280, y: 190 });
  assert.deepEqual(trayPanelMenuAnchor({ left: 0, bottom: 0 }), { x: 0, y: 0 });
  // The title-bar-derived point still flows through the shared placement flip.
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

test('only the floating title bar and its title text own the keyboard menu wiring', async () => {
  const source = await readModule(FLOATING);
  const hook = await readModule(HOOK);
  assert.match(
    hook,
    /import \{ trayPanelMenuAllowed, trayPanelMenuAnchor, trayPanelMenuKey \} from '\.\/tray-panel-menu\.ts';/,
  );

  const header = headerSlice(source);
  assert.match(header, /className="concept-floating-tray__titlebar"/);
  assert.match(header, /tabIndex=\{0\}/);
  assert.match(header, /onContextMenu=\{openMenu\}/);
  assert.match(header, /onKeyDown=\{openMenuByKey\}/);
  assert.match(header, /<h2 id=\{titleId\} className="concept-floating-tray__title">\{title\}<\/h2>/);
  assert.match(header, /onDoubleClick=/);
  // Exactly the header carries the keyboard handler; the dock and close
  // buttons are nested button targets and never qualify.
  assert.equal((header.match(/onKeyDown=/g) ?? []).length, 1);
  assert.equal((source.match(/onKeyDown=\{openMenuByKey\}/g) ?? []).length, 1);
  assert.equal((source.match(/onKeyDown=\{onKeyDown\}/g) ?? []).length, 1);

  // Target qualification: the header itself or its title text only. Buttons,
  // the panel body and body controls never become the trigger.
  const trigger = triggerSlice(hook);
  assert.ok(trigger.includes('if (target === currentTarget) return currentTarget;'));
  assert.ok(trigger.includes('if (!(target instanceof Element)) return null;'));
  assert.ok(trigger.includes("target.closest<HTMLElement>('.concept-floating-tray__title')"));
  assert.ok(trigger.includes('return currentTarget.contains(title) ? currentTarget : null;'));
  assert.doesNotMatch(trigger, /\?\?\s*currentTarget/, 'the trigger never falls back to the header');
  assert.doesNotMatch(trigger, /closest<HTMLElement>\('button'\)|\bbody\b/, 'buttons and the body never become triggers');

  // The section keeps its Escape handler and the body keeps shared panel
  // rendering; the keyboard menu handler is not attached to body controls.
  assert.match(source, /onKeyDown=\{onKeyDown\}/);
  assert.match(source, /<Body panel=\{panel\} \/>/);
});

test('keyboard open reuses the pure helpers and existing menu state with a real rect', async () => {
  const hook = await readModule(HOOK);
  const handler = keyHandlerSlice(hook);

  assert.ok(handler.includes('floatingTrayMenuTrigger(event.currentTarget, event.target)'));
  assert.ok(handler.includes('trayPanelMenuKey('));
  assert.ok(handler.includes('event.nativeEvent.isComposing || event.keyCode === 229'));
  assert.ok(handler.includes('{ ctrl: event.ctrlKey, alt: event.altKey, meta: event.metaKey, shift: event.shiftKey }'));
  assert.ok(handler.includes('{ menuOpen: false }'), 'the gesture is recognized without the open-menu gate');
  assert.ok(handler.includes('trayPanelMenuAllowed({ menuOpen: menu !== null })'));
  assert.ok(handler.indexOf('if (trigger === null) return;') < handler.indexOf('trayPanelMenuKey('));
  assert.ok(handler.indexOf('if (gesture === null) return;') < handler.indexOf('event.preventDefault();'));
  assert.ok(handler.indexOf('event.preventDefault();') < handler.indexOf('event.stopPropagation();'));
  assert.ok(
    handler.indexOf('event.stopPropagation();') < handler.indexOf('trayPanelMenuAllowed('),
    'a refused open-menu gate still consumes the recognized key',
  );
  assert.ok(handler.indexOf('trayPanelMenuAllowed(') < handler.indexOf('trigger.getBoundingClientRect()'));
  assert.ok(handler.indexOf('trigger.getBoundingClientRect()') < handler.indexOf('setMenu({'));
  assert.ok(handler.includes('trayPanelMenuAnchor(trigger.getBoundingClientRect())'));
  assert.ok(handler.includes('menuTriggerRef.current = trigger;'));
  assert.ok(handler.includes('setMenu({ x: anchor.x, y: anchor.y })'));
  assert.doesNotMatch(handler, /x:\s*0,\s*y:\s*0/, 'the keyboard open never uses a fake zero anchor');
  assert.doesNotMatch(handler, /clientX|clientY|openMenu\(event\)/, 'keyboard open never goes through the mouse path');
});

test('keyboard-opened menus keep the mouse path, trigger focus return, dismissal and navigation', async () => {
  const source = await readModule(FLOATING);
  const hook = await readModule(HOOK);
  const openMenu = hook.slice(
    hook.indexOf('const openMenu = useCallback'),
    hook.indexOf('const closeMenu = useCallback'),
  );
  assert.ok(openMenu.includes('menuTriggerRef.current = null;'), 'the mouse path records no keyboard trigger');
  assert.ok(openMenu.includes('setMenu({ x: event.clientX, y: event.clientY })'));

  const closeMenu = hook.slice(
    hook.indexOf('const closeMenu = useCallback'),
    hook.indexOf('useLayoutEffect(() => {'),
  );
  assert.ok(closeMenu.includes('const trigger = menuTriggerRef.current;'));
  assert.ok(closeMenu.includes('menuTriggerRef.current = null;'));
  assert.ok(closeMenu.includes('if (restoreFocus && trigger !== null && trigger.isConnected) {'));
  assert.ok(closeMenu.includes('trigger.focus({ preventScroll: true });'));
  assert.ok(closeMenu.includes('if (restoreFocus) trayRef.current?.focus({ preventScroll: true });'));

  assert.match(hook, /const menuTriggerRef = useRef<HTMLElement \| null>\(null\);/);
  for (const needle of [
    "document.addEventListener('pointerdown', onPointerDown, true)",
    "window.addEventListener('keydown', onKeyDown, true)",
    "window.addEventListener('blur', dismiss)",
    "window.addEventListener('resize', dismiss)",
    "window.addEventListener('scroll', onScroll, true)",
    "document.removeEventListener('pointerdown', onPointerDown, true)",
    "window.removeEventListener('keydown', onKeyDown, true)",
    "window.removeEventListener('blur', dismiss)",
    "window.removeEventListener('resize', dismiss)",
    "window.removeEventListener('scroll', onScroll, true)",
    "event.key !== 'Escape'",
    "event.key === 'ArrowDown'",
    "event.key === 'ArrowUp'",
    "event.key === 'Home'",
    "event.key === 'End'",
    "event.key === 'Tab'",
    'placeContextMenu(',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  for (const needle of [
    'role="menu"',
    'role="menuitem"',
    'aria-label={t(menuModel.labelKey)}',
    'onKeyDown={onMenuKeyDown}',
    'onClick={() => runMenuAction(row.action)}',
  ]) {
    assert.ok(source.includes(needle), needle);
  }
  assert.match(hook, /querySelector<HTMLButtonElement>\('\[role="menuitem"\]:not\(:disabled\)'\)/);
  assert.ok(hook.includes('(first ?? root)?.focus({ preventScroll: true });'));
});

test('the keyboard entry adds no state, command, IPC or storage path', async () => {
  const source = await readModule(FLOATING);
  const hook = await readModule(HOOK);
  for (const file of [source, hook]) {
    assert.doesNotMatch(
      file,
      /\binvoke\s*\(|\brunCommand\s*\(|\blocalStorage\b|\bsessionStorage\b|cad_command|@tauri-apps|createPortal/,
    );
    assert.doesNotMatch(file, /useReducer|createContext|new Map\(\)/, 'no new state container is introduced');
  }
  assert.equal((hook.match(/const \[menu, setMenu\] = useState/g) ?? []).length, 1);
  assert.equal((source.match(/const \[menu, setMenu\] = useState/g) ?? []).length, 0, 'the menu state lives in the hook');
  assert.equal((source.match(/useState[<(]/g) ?? []).length, 2, 'the window keeps its viewport and size state');
  assert.equal((hook.match(/useState[<(]/g) ?? []).length, 3, 'the hook owns menu, placement and error state');
  assert.equal(
    (source.match(/useState[<(]/g) ?? []).length + (hook.match(/useState[<(]/g) ?? []).length,
    5,
    'the existing five state slots are unchanged',
  );
  // The keyboard trigger is a ref, not a second menu state or a stored value.
  assert.equal((hook.match(/const menuTriggerRef = useRef/g) ?? []).length, 1);
  assert.equal((source.match(/const menuTriggerRef = useRef/g) ?? []).length, 0);

  const helper = await readModule(HELPER);
  assert.doesNotMatch(helper, /\binvoke\s*\(|\brunCommand\s*\(|\blocalStorage\b|\bsessionStorage\b/);
  assert.doesNotMatch(helper, /document\.|window\./);
});

test('menu actions, drag, dock, close, right-click, aria and the window Escape do not regress', async () => {
  const source = await readModule(FLOATING);
  const hook = await readModule(HOOK);
  for (const needle of [
    'closeConceptTrayFloatingPanel(panel.id)',
    'dockConceptTrayPanel(panel.id)',
    'setTrayHidden(false)',
    'onPointerDown={onPointerDown}',
    'onPointerMove={onPointerMove}',
    'onPointerUp={endPointer}',
    'onPointerCancel={endPointer}',
    'setPointerCapture(event.pointerId)',
    'setConceptTrayFloatingPanelPosition(panel.id, next)',
    'clampConceptFloatingTrayPosition(',
    'defaultConceptFloatingTrayPosition(',
    'onDoubleClick=',
    'onContextMenu={openMenu}',
    'role="dialog"',
    'aria-modal="false"',
    'aria-labelledby={titleId}',
    'tabIndex={-1}',
    'className="concept-floating-tray__titlebar"',
    "aria-label={t('concept.floating.dock_name', { name: title })}",
    "aria-label={t('concept.tray.close_panel', { name: title })}",
    "event.key !== 'Escape' || event.nativeEvent.isComposing",
    "tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || target.isContentEditable",
    'disabled={!row.enabled}',
    "aria-disabled={row.enabled ? undefined : 'true'}",
    "onContextMenu={event => event.preventDefault()}",
  ]) {
    assert.ok(source.includes(needle), needle);
  }
  for (const needle of [
    'makeConceptTrayFromPanel(panelId, name)',
    "setMenuError(t('concept.floating.make_tray_failed'))",
    "conceptFloatingTrayMenuModel(panelId)",
    'closeConceptTrayFloatingPanel(panelId)',
    'suggestConceptTrayName(t)',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  // The menu stays a sibling of the body and outside the title header; the
  // header's double-click dock still ignores its own buttons.
  const headerEnd = source.indexOf('</header>');
  const menuStart = source.indexOf('{menu !== null ? (');
  assert.ok(headerEnd > 0 && menuStart > headerEnd);
  assert.doesNotMatch(source.slice(source.indexOf('<header'), headerEnd), /concept-tray__menu/);
  assert.match(source, /if \(target instanceof Element && target\.closest\('button'\) !== null\) return;\s*dock\(\);/);
});

test('the floating tray copy and styles stay bilingual and free of branding or development tone', async () => {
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
    'concept.floating.dock',
    'concept.floating.dock_name',
    'concept.floating.make_tray_failed',
    'concept.tray.make_tray',
    'concept.tray.close_panel',
    'concept.traywindow.menu',
  ]) {
    assert.ok(typeof zh[key] === 'string' && zh[key].length > 0, `zh missing ${key}`);
    assert.ok(typeof en[key] === 'string' && en[key].length > 0, `en missing ${key}`);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} uses development wording`);
    assert.doesNotMatch(en[key], BANNED, `en ${key} uses development wording`);
    const zhPlaceholders = [...zh[key].matchAll(/\{(\w+)\}/g)].map(match => match[1]).sort();
    const enPlaceholders = [...en[key].matchAll(/\{(\w+)\}/g)].map(match => match[1]).sort();
    assert.deepEqual(zhPlaceholders, enPlaceholders, key);
  }
  for (const file of [FLOATING, HOOK, CSS]) {
    assert.doesNotMatch(await readModule(file), BANNED, `${file} contains wording that must stay out of the UI`);
  }
});
