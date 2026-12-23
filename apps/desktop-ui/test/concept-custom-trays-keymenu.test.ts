// Named custom tray keyboard context-menu contract (round 179).
//
// Shift+F10 and the dedicated ContextMenu key on a focused floating tray
// titlebar, panel header or collapse toggle open the same checked panel menu a
// right-click opens, anchored at that target's real painted box. Only those
// targets answer; the two close buttons, panel bodies, drag handling,
// Alt+Arrow reorder, collapse and the mouse clientX/clientY path keep their
// existing behavior. Menu state, placement, keyboard navigation, dismissal and
// focus return are the existing controlled menu reused as-is, with a trigger
// ref for returning focus to the keyboard opener. Plain Node, no DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { placeContextMenu } from '../src/commands/context-menu.ts';
import {
  trayPanelMenuAnchor,
  trayPanelMenuKey,
} from '../src/domains/concept/tray-panel-menu.ts';

const SOURCE = 'domains/concept/ConceptCustomTrays.tsx';
const HOOK = 'domains/concept/useCustomTrayMenu.ts';
const PANEL = 'domains/concept/CustomTrayPanel.tsx';
const MENU = 'domains/concept/CustomTrayMenu.tsx';
const HELPER = 'domains/concept/tray-panel-menu.ts';
const CSS = 'domains/concept/concept-custom-trays.css';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

const noModifiers = { ctrl: false, alt: false, meta: false, shift: false };

function gesture(key: string, modifiers = {}, composing = false, guards = {}) {
  return trayPanelMenuKey(key, composing, { ...noModifiers, ...modifiers }, {
    menuOpen: false,
    ...guards,
  });
}

function between(source: string, start: string, end: string, label: string): string {
  const from = source.indexOf(start);
  const to = source.indexOf(end, from + start.length);
  assert.ok(from >= 0 && to > from, label);
  return source.slice(from, to);
}

function windowSlice(source: string): string {
  return source.slice(source.indexOf('function CustomTrayWindow('));
}

function panelTriggerSlice(source: string): string {
  return between(source, 'function customTrayPanelMenuTrigger(', 'function customTrayTitleMenuTrigger(',
    'the panel trigger sits before the title trigger');
}

function titleTriggerSlice(source: string): string {
  return between(source, 'function customTrayTitleMenuTrigger(', 'export interface CustomTrayMenuOptions {',
    'the title trigger sits before the menu options interface');
}

function moveKeySlice(source: string): string {
  return between(source, 'function movePanelByKey(', '  return (',
    'movePanelByKey sits before the render return');
}

function openByKeySlice(source: string): string {
  return between(source, 'function openMenuByKey(', 'function onTitleKeyDown(',
    'openMenuByKey sits before onTitleKeyDown');
}

function titleKeySlice(source: string): string {
  return between(source, 'function onTitleKeyDown(', 'function onMenuKeyDown(',
    'onTitleKeyDown sits before onMenuKeyDown');
}

function openMenuSlice(source: string): string {
  return between(source, 'const openMenu = useCallback', 'const closeMenu = useCallback',
    'openMenu sits before closeMenu');
}

function closeMenuSlice(source: string): string {
  return between(source, 'const closeMenu = useCallback', 'useLayoutEffect(() => {',
    'closeMenu sits before the placement effect');
}

function panelCloseSlice(panel: string): string {
  const from = panel.indexOf('className="concept-tray__panel-close"');
  assert.ok(from >= 0, 'the panel close button exists');
  return panel.slice(from, panel.indexOf('</button>', from));
}

function titleCloseSlice(windowPart: string): string {
  const from = windowPart.indexOf('className="concept-floating-tray__close"');
  assert.ok(from >= 0, 'the tray close button exists');
  return windowPart.slice(from, windowPart.indexOf('</button>', from));
}

test('Shift+F10 and the ContextMenu key are the only custom tray panel menu gestures', () => {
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

test('the keyboard anchor is the real header/toggle/title box, never a fake zero point', () => {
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

test('only the titlebar, panel header and its collapse toggle own the keyboard menu wiring', async () => {
  const source = await readModule(SOURCE);
  const hook = await readModule(HOOK);
  const panel = await readModule(PANEL);
  const windowPart = windowSlice(source);

  assert.match(hook, /import \{ trayPanelMenuAnchor, trayPanelMenuKey \} from '\.\/tray-panel-menu\.ts';/);
  // The titlebar keeps its right-click menu and drag pointer handlers and gains
  // the keyboard handler on the focusable header box.
  assert.match(windowPart, /<header[\s\S]*?className="concept-floating-tray__titlebar"[\s\S]*?tabIndex=\{-1\}[\s\S]*?onContextMenu=\{openMenu\}[\s\S]*?onKeyDown=\{onTitleKeyDown\}/);
  assert.match(windowPart, /title=\{t\('concept\.traywindow\.drag_hint'\)\}/);
  assert.match(windowPart, /onPointerDown=\{onPointerDown\}/);
  assert.match(windowPart, /onPointerMove=\{onPointerMove\}/);
  assert.match(windowPart, /onPointerUp=\{endPointer\}/);
  assert.match(windowPart, /onPointerCancel=\{endPointer\}/);

  // The panel head keeps its right-click menu, drag handles, Alt+Arrow keydown
  // and gains tabIndex so it can be a programmatic keyboard target.
  assert.match(panel, /className="concept-tray__panel-head"\s+tabIndex=\{-1\}\s+draggable/);
  assert.match(panel, /onContextMenu=\{openPanelMenu\}/);
  assert.match(panel, /pointerButton\.current !== null && pointerButton\.current !== 0/);
  assert.match(panel, /onDragStart=\{event => \{/);
  assert.match(panel, /onKeyDown=\{event => onMoveKey\(event, panel\.id\)\}/);
  assert.equal(
    (panel.match(/onMoveKey\(event, panel\.id\)/g) ?? []).length,
    1,
    'only the panel header wires the panel key handler',
  );
  assert.match(panel, /className="concept-tray__toggle"/);
  assert.match(panel, /aria-expanded=\{open\}/);
  assert.match(panel, /aria-controls=\{bodyId\}/);
  assert.match(panel, /aria-keyshortcuts="Alt\+ArrowUp Alt\+ArrowDown"/);
  assert.match(panel, /onClick=\{onToggle\}/);

  // Neither close button takes its own keyboard menu handler, and the body sits
  // outside the panel header keydown scope.
  assert.doesNotMatch(panelCloseSlice(panel), /onKeyDown/);
  assert.doesNotMatch(titleCloseSlice(windowPart), /onKeyDown/);
  assert.ok(panel.indexOf('className="concept-tray__panel-head"') < panel.indexOf('className="concept-tray__body"'));
  assert.match(panel, /<Body panel=\{panel\} \/>/);

  // Target qualification: the panel header itself or its own collapse toggle
  // only; the tray titlebar itself or its heading only. Close buttons and other
  // controls never qualify.
  const panelTrigger = panelTriggerSlice(hook);
  assert.ok(panelTrigger.includes('if (target === currentTarget) return currentTarget;'));
  assert.ok(panelTrigger.includes('if (!(target instanceof Element)) return null;'));
  assert.ok(panelTrigger.includes("target.closest<HTMLElement>('button.concept-tray__toggle')"));
  assert.ok(panelTrigger.includes('if (toggle === null) return null;'));
  assert.ok(panelTrigger.includes('return currentTarget.contains(toggle) ? toggle : null;'));
  assert.doesNotMatch(panelTrigger, /\?\?\s*currentTarget/, 'the trigger never falls back to the header');
  assert.doesNotMatch(panelTrigger, /panel-close|concept-tray__body/);

  const titleTrigger = titleTriggerSlice(hook);
  assert.ok(titleTrigger.includes('if (target === currentTarget) return currentTarget;'));
  assert.ok(titleTrigger.includes('if (!(target instanceof Element)) return null;'));
  assert.ok(titleTrigger.includes("target.closest('h2')"));
  assert.ok(titleTrigger.includes('currentTarget.contains(heading) ? currentTarget : null;'));
  assert.doesNotMatch(titleTrigger, /\?\?\s*currentTarget/, 'the trigger never falls back to the titlebar');
  assert.doesNotMatch(titleTrigger, /concept-floating-tray__close/);

  // Both entry points share one keyboard opener, and only the panel header and
  // the titlebar reference it.
  assert.equal(((source + '\n' + hook).match(/openMenuByKey\(/g) ?? []).length, 3, 'one definition and two callers');
  assert.ok(hook.includes('function onTitleKeyDown(event: ReactKeyboardEvent<HTMLElement>): void {'));
  assert.ok(!source.includes('function onTitleKeyDown('), 'the window does not define the title key handler');
  assert.match(windowPart, /onKeyDown=\{onTitleKeyDown\}/);
  assert.doesNotMatch(panel, /openMenuByKey|onTitleKeyDown/);
});

test('keyboard open reuses the pure helper and existing menu state with a real rect', async () => {
  const source = await readModule(SOURCE);
  const hook = await readModule(HOOK);
  const move = moveKeySlice(source);
  const openByKey = openByKeySlice(hook);
  const titleHandler = titleKeySlice(hook);

  // Panel header/toggle: target gate first, then the shared opener; Alt+Arrow
  // reorder stays ahead of the menu gesture.
  assert.ok(move.includes('if (event.altKey) {'));
  assert.ok(move.indexOf('moveConceptCustomTrayPanel(tray.id, id, event.key === \'ArrowUp\' ? -1 : 1)')
    < move.indexOf('customTrayPanelMenuTrigger('));
  assert.ok(move.includes('customTrayPanelMenuTrigger(event.currentTarget, event.target)'));
  assert.ok(move.indexOf('if (trigger === null) return;') < move.indexOf('openMenuByKey(event, trigger)'));
  assert.doesNotMatch(move, /openMenu\(event\)/);

  // Titlebar: target gate first, then the same opener.
  assert.ok(titleHandler.includes('customTrayTitleMenuTrigger(event.currentTarget, event.target)'));
  assert.ok(titleHandler.indexOf('if (trigger === null) return;') < titleHandler.indexOf('openMenuByKey(event, trigger)'));
  assert.doesNotMatch(titleHandler, /openMenu\(event\)|openMenu\(event, /);

  // Shared opener: helper key recognition, IME/keyCode 229, modifier object,
  // real rect anchor, existing menu state and no fake zero point.
  assert.ok(openByKey.includes('event.nativeEvent.isComposing || event.keyCode === 229'));
  assert.ok(openByKey.includes('{ ctrl: event.ctrlKey, alt: event.altKey, meta: event.metaKey, shift: event.shiftKey }'));
  assert.ok(openByKey.includes('trayPanelMenuKey(event.key, composing, modifiers, { menuOpen: false })'));
  assert.ok(openByKey.includes('trayPanelMenuKey(event.key, composing, modifiers, { menuOpen: menu !== null })'));
  assert.ok(openByKey.includes('trigger.getBoundingClientRect()'));
  assert.ok(openByKey.includes('trayPanelMenuAnchor('));
  assert.ok(openByKey.indexOf('trayPanelMenuKey(') < openByKey.indexOf('event.preventDefault();'));
  assert.ok(openByKey.indexOf('event.preventDefault();') < openByKey.indexOf('event.stopPropagation();'));
  assert.ok(openByKey.indexOf('event.stopPropagation();') < openByKey.indexOf('trayPanelMenuAnchor('));
  assert.ok(openByKey.indexOf('trayPanelMenuAnchor(') < openByKey.indexOf('setMenu({'));
  assert.match(openByKey, /setMenu\(\{ x: anchor\.x, y: anchor\.y \}\)/);
  assert.doesNotMatch(openByKey, /x:\s*0,\s*y:\s*0/);
  assert.doesNotMatch(openByKey, /openMenu\(event\)/);
  // A recognized gesture is consumed before the already-open guard; the
  // helper's IME gate still rejects before any consumption.
  const firstGuard = openByKey.indexOf('{ menuOpen: false }');
  const consume = openByKey.indexOf('event.preventDefault();');
  const secondGuard = openByKey.indexOf('{ menuOpen: menu !== null }');
  assert.ok(firstGuard < consume && consume < secondGuard, 'consume between key recognition and open guard');
  assert.ok(openByKey.indexOf('menuTriggerRef.current = trigger;') > secondGuard);
});

test('keyboard-opened menus keep existing focus return, dismissal and navigation', async () => {
  const source = await readModule(SOURCE);
  const hook = await readModule(HOOK);
  const menu = await readModule(MENU);
  const panel = await readModule(PANEL);
  const windowPart = windowSlice(source);
  const openMenu = openMenuSlice(hook);
  const closeMenu = closeMenuSlice(hook);

  // Mouse path: still clientX/clientY and clears any keyboard trigger.
  assert.ok(openMenu.includes('event.preventDefault();'));
  assert.ok(openMenu.includes('event.stopPropagation();'));
  assert.ok(openMenu.includes('menuTriggerRef.current = null;'), 'the mouse path records no keyboard trigger');
  assert.ok(openMenu.includes('setMenuPlaced(null);'));
  assert.ok(openMenu.includes('setMenu({ x: event.clientX, y: event.clientY });'));

  // Close path: clear state and return focus only to a connected keyboard trigger.
  assert.ok(closeMenu.includes('const trigger = menuTriggerRef.current;'));
  assert.ok(closeMenu.includes('menuTriggerRef.current = null;'));
  assert.ok(closeMenu.includes('setMenu(null);'));
  assert.ok(closeMenu.includes('setMenuPlaced(null);'));
  assert.ok(closeMenu.includes('if (trigger !== null && trigger.isConnected) trigger.focus({ preventScroll: true });'));
  assert.match(hook, /const menuTriggerRef = useRef<HTMLElement \| null>\(null\);/);

  // Existing controlled menu: placement, first-item focus, keyboard navigation
  // and all dismissal listeners are unchanged.
  assert.match(hook, /import \{ placeContextMenu \} from '\.\.\/\.\.\/commands\/context-menu\.ts';/);
  assert.match(menu, /menuPlaced === null \? 'is-unplaced' : ''/);
  assert.match(source, /menuRef/);
  assert.match(source, /onKeyDown=\{onMenuKeyDown\}/);
  assert.match(hook, /querySelector<HTMLButtonElement>\('\[role="menuitemcheckbox"\], \[role="menuitem"\]'\)/);
  assert.match(hook, /\(first \?\? root\)\?\.focus\(\{ preventScroll: true \}\)/);
  for (const needle of [
    "if (event.key === 'Escape')",
    "if (event.key === 'Tab')",
    "event.key === 'ArrowDown'",
    "event.key === 'ArrowUp'",
    "event.key === 'Home'",
    "event.key === 'End'",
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
    "placeContextMenu(",
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  for (const needle of [
    "role=\"menu\"",
    "role=\"menuitemcheckbox\"",
    "role=\"menuitem\"",
    "aria-checked={row.checked}",
    "aria-label={t('concept.traywindow.menu_named', { name: tray.name })}",
  ]) {
    assert.ok(menu.includes(needle), needle);
  }
  // The menu overlay still creates no portal/backdrop and stays inside the tray.
  assert.doesNotMatch(windowPart, /createPortal|backdrop/i);
  assert.doesNotMatch(hook, /createPortal|backdrop/i);
  assert.doesNotMatch(menu, /createPortal|backdrop/i);
  assert.doesNotMatch(panel, /createPortal|backdrop/i);
});

test('the keyboard entry adds no state, command, IPC or storage path', async () => {
  const source = await readModule(SOURCE);
  const hook = await readModule(HOOK);
  assert.doesNotMatch(source, /\binvoke\s*\(|\brunCommand\s*\(|\blocalStorage\b|\bsessionStorage\b/);
  assert.doesNotMatch(source, /@tauri-apps|cad_command/);
  assert.doesNotMatch(hook, /\binvoke\s*\(|\brunCommand\s*\(|\blocalStorage\b|\bsessionStorage\b/);
  assert.doesNotMatch(hook, /@tauri-apps|cad_command/);
  assert.equal((hook.match(/const \[menu, setMenu\] = useState/g) ?? []).length, 1);
  assert.equal((hook.match(/const menuTriggerRef = useRef/g) ?? []).length, 1);
  // The seven existing states stay the only states; the trigger is a ref.
  assert.equal(
    (source.match(/useState[<(]/g) ?? []).length,
    5,
    'openIds, dragId, dropTarget, viewport, size',
  );
  assert.equal(
    (hook.match(/useState[<(]/g) ?? []).length,
    2,
    'menu, menuPlaced',
  );
  assert.equal(
    ((source + '\n' + hook).match(/useState[<(]/g) ?? []).length,
    7,
    'openIds, dragId, dropTarget, menu, menuPlaced, viewport, size',
  );

  const helper = await readModule(HELPER);
  assert.doesNotMatch(helper, /\binvoke\s*\(|\brunCommand\s*\(|\blocalStorage\b|\bsessionStorage\b/);
  assert.doesNotMatch(helper, /document\.|window\./);
});

test('drag, collapse, right-click menu, menu actions and aria do not regress', async () => {
  const source = await readModule(SOURCE);
  const hook = await readModule(HOOK);
  const panel = await readModule(PANEL);
  const menu = await readModule(MENU);

  for (const needle of [
    'beginConceptTrayPanelDrag(id, tray.id)',
    'activeConceptTrayPanelDragSource() !== tray.id',
    'reorderConceptCustomTrayPanel(tray.id, active, targetId, position)',
    'markConceptTrayPanelDropHandled()',
    'moveConceptCustomTrayPanel(tray.id, id, event.key === \'ArrowUp\' ? -1 : 1)',
    'onPointerDown={onPointerDown}',
    'onPointerMove={onPointerMove}',
    'onPointerUp={endPointer}',
    'onPointerCancel={endPointer}',
    'event.currentTarget.setPointerCapture(event.pointerId)',
    'setConceptTrayPosition(tray.id, next)',
    'onPointerDownCapture={() => raiseConceptTray(tray.id)}',
    'raiseConceptTray(tray.id)',
    'setConceptTrayVisible(tray.id, false)',
    'onClick={() => setConceptTrayVisible(tray.id, false)}',
    'setOpenIds(current => current.includes(id)',
    'setConceptTrayPanelVisible(panel.id, false)',
    'onContextMenu={openMenu}',
    "data-tray={tray.id}",
    'role="dialog"',
    'aria-modal="false"',
    'aria-labelledby={titleId}',
    'role="region"',
  ]) {
    assert.ok(source.includes(needle), needle);
  }
  for (const needle of [
    'toggleConceptCustomTrayPanel(tray.id, rowId)',
    'setConceptTrayDock(tray.id, dock)',
    'selectManageTraysTray(tray.id)',
    'openManageTraysDialog()',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  for (const needle of [
    'onDragStart={event => {',
    'onDragOver={event => onDragOver(event, panel.id)}',
    'onDrop={event => onDrop(event, panel.id)}',
    'onDragEnd={event => onDragEnd(event, panel.id)}',
    'onClick={onToggle}',
    'onContextMenu={openPanelMenu}',
    'aria-expanded={open}',
    'aria-controls={bodyId}',
    'aria-keyshortcuts="Alt+ArrowUp Alt+ArrowDown"',
    'role="region"',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  for (const needle of [
    'onContextMenu={event => event.preventDefault()}',
    'onTogglePanel(row.id)',
    'onSelectDock(entry.dock)',
    'role="menuitemcheckbox"',
    'aria-checked={row.checked}',
    'aria-current={tray.dock === entry.dock ? \'true\' : undefined}',
    "t('concept.trays.manage')",
  ]) {
    assert.ok(menu.includes(needle), needle);
  }
  // Panel head right-click still goes through openPanelMenu before the keyboard
  // path, and the mouse handler is untouched by the keyboard additions.
  const panelMenu = between(panel, 'function openPanelMenu(', 'function clearPointerButton(',
    'openPanelMenu sits before clearPointerButton');
  assert.match(panelMenu, /event\.preventDefault\(\)/);
  assert.match(panelMenu, /event\.stopPropagation\(\)/);
  assert.match(panelMenu, /onOpenMenu\(event\)/);
  assert.doesNotMatch(panelMenu, /onDragStart|beginConceptTrayPanelDrag|onToggle|setConceptTrayPosition|trayPanelMenuKey/);

  // Dock rows list the left/right/float choices in the menu, unchanged.
  assert.match(menu, /\{ dock: 'left', labelKey: 'concept\.tray\.dock_left' \}/);
  assert.match(menu, /\{ dock: 'right', labelKey: 'concept\.tray\.dock_right' \}/);
  assert.match(menu, /\{ dock: null, labelKey: 'concept\.tray\.dock_float' \}/);
  assert.match(menu, /className="concept-custom-tray__menu-title"/);
});

test('the custom tray copy and stylesheets stay bilingual and free of branding or development tone', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const prefix = name =>
    name.startsWith('concept.trays.') || name.startsWith('concept.tray.') || name.startsWith('concept.traywindow.');
  const zhKeys = Object.keys(zh).filter(prefix).sort();
  const enKeys = Object.keys(en).filter(prefix).sort();
  assert.deepEqual(zhKeys, enKeys, 'both catalogs carry the same tray keys');
  assert.ok(zhKeys.length > 0, 'tray keys exist');
  for (const key of zhKeys) {
    assert.ok(String(zh[key]).trim().length > 0, `${key} zh-CN is not empty`);
    assert.ok(String(en[key]).trim().length > 0, `${key} en is not empty`);
    assert.doesNotMatch(String(zh[key]), BANNED, `${key} zh-CN`);
    assert.doesNotMatch(String(en[key]), BANNED, `${key} en`);
  }
  for (const file of [SOURCE, HOOK, PANEL, MENU, CSS]) {
    assert.doesNotMatch(await readModule(file), BANNED, `${file} contains wording that must stay out of the UI`);
  }
});
