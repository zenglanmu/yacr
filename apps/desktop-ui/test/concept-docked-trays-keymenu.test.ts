// Docked named tray titlebar / panel header keyboard context-menu contract
// (round 179).
//
// Shift+F10 and the dedicated ContextMenu key on a focused docked tray title,
// panel header or collapse toggle open the existing panel visibility menu at
// that real painted box. Only those targets answer; the undock/close buttons,
// panel bodies and other controls keep their keys. The menu state, placement,
// keyboard navigation, dismissal and focus return are the existing controlled
// menu reused as-is in `useDockedTrayMenu.ts`, with a trigger ref for returning
// focus to the keyboard opener and no new state, command, IPC, storage or DOM
// shim in Node.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { placeContextMenu } from '../src/commands/context-menu.ts';
import {
  trayPanelMenuAnchor,
  trayPanelMenuKey,
} from '../src/domains/concept/tray-panel-menu.ts';

const DOCKED = 'domains/concept/ConceptDockedTrays.tsx';
const HOOK = 'domains/concept/useDockedTrayMenu.ts';
const SHARED = 'domains/concept/CustomTrayPanel.tsx';
const TRAY_MENU = 'domains/concept/tray-panel-menu.ts';
const CSS = [
  'domains/concept/concept-docked-trays.css',
  'domains/concept/concept-custom-trays.css',
];
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

const noModifiers = { ctrl: false, alt: false, meta: false, shift: false };

function gesture(key: string, modifiers = {}, composing = false, guards = {}) {
  return trayPanelMenuKey(key, composing, { ...noModifiers, ...modifiers }, {
    menuOpen: false,
    ...guards,
  });
}

function sliceBetween(source: string, startNeedle: string, endNeedle: string): string {
  const start = source.indexOf(startNeedle);
  const end = source.indexOf(endNeedle, start + startNeedle.length);
  assert.ok(start >= 0 && end > start, `${startNeedle} sits before ${endNeedle}`);
  return source.slice(start, end);
}

function titlebarSlice(source: string): string {
  const start = source.indexOf('<header');
  const end = source.indexOf('</header>', start);
  assert.ok(start >= 0 && end > start, 'the docked tray renders a titlebar header');
  return source.slice(start, end);
}

test('Shift+F10 and the ContextMenu key are the only docked tray menu gestures', () => {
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

test('the docked keyboard anchor is the real title/header/toggle box, never a fake zero point', () => {
  assert.deepEqual(trayPanelMenuAnchor({ left: 280, bottom: 190 }), { x: 280, y: 190 });
  assert.deepEqual(trayPanelMenuAnchor({ left: 0, bottom: 0 }), { x: 0, y: 0 });
  // The rect-derived point still flows through the shared placement flip and
  // clamps against the right/bottom viewport edges.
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

test('only the title, panel header and collapse toggle own the keyboard menu wiring', async () => {
  const source = await readModule(DOCKED);
  const hook = await readModule(HOOK);

  assert.match(hook, /import \{ trayPanelMenuAnchor, trayPanelMenuKey \} from '\.\/tray-panel-menu\.ts';/);
  assert.doesNotMatch(source, /tray-panel-menu\.ts/, 'the menu hook owns the shared panel menu helpers');
  // Exactly two keydown owners in this module: the titlebar and the menu
  // itself. The body, the undock/close buttons and the rail own no handler.
  assert.equal((source.match(/onKeyDown=/g) ?? []).length, 2);
  assert.equal((hook.match(/onKeyDown=/g) ?? []).length, 0, 'the hook owns no JSX key handler');

  const titlebar = titlebarSlice(source);
  assert.match(titlebar, /className="concept-docked-tray__titlebar"/);
  assert.match(titlebar, /tabIndex=\{-1\}/);
  assert.match(titlebar, /onContextMenu=\{openMenu\}/);
  assert.match(titlebar, /onKeyDown=\{onTitleKeyDown\}/);
  assert.match(titlebar, /className="concept-docked-tray__title"/);
  assert.match(titlebar, /className="concept-docked-tray__undock"/);
  assert.match(titlebar, /className="concept-docked-tray__close"/);

  // Title qualification: the titlebar itself or its own title text only. The
  // undock/close buttons and every other target return early.
  const titleTrigger = sliceBetween(hook, 'function titleMenuTrigger(', '/**\n * The panel header');
  assert.ok(titleTrigger.includes('if (target === currentTarget) return currentTarget;'));
  assert.ok(titleTrigger.includes('if (!(target instanceof Element)) return null;'));
  assert.ok(titleTrigger.includes("target.closest<HTMLElement>('.concept-docked-tray__title')"));
  assert.ok(titleTrigger.includes('if (title === null || !currentTarget.contains(title)) return null;'));
  assert.ok(titleTrigger.includes('return currentTarget;'));
  assert.doesNotMatch(titleTrigger, /\?\?\s*currentTarget/, 'the trigger never falls back to the titlebar');
  assert.doesNotMatch(titleTrigger, /__undock|__close|button/, 'buttons never qualify');

  // The docked tray's panel headers reuse the shared panel component; its
  // header keydown handler receives the collapse toggle's bubbled keydown and
  // forwards both to DockedTray.movePanelByKey.
  const panel = sliceBetween(source, '<CustomTrayPanel', '/>');
  assert.match(panel, /onToggle=\{\(\) => togglePanel\(panel\.id\)\}/);
  assert.match(panel, /onOpenMenu=\{openMenu\}/);
  assert.match(panel, /onMoveKey=\{movePanelByKey\}/);
  assert.match(panel, /onDragStart=\{beginPanelDrag\}/);
  assert.match(panel, /onDragOver=\{overPanel\}/);
  assert.match(panel, /onDrop=\{dropOnPanel\}/);
  assert.match(panel, /onDragEnd=\{endPanelDrag\}/);

  const sharedPanel = await readModule(SHARED);
  assert.match(sharedPanel, /className="concept-tray__panel-head"/);
  assert.match(sharedPanel, /className="concept-tray__toggle"/);
  assert.match(sharedPanel, /onContextMenu=\{openPanelMenu\}/);
  assert.equal(
    (sharedPanel.match(/onKeyDown=\{event => onMoveKey\(event, panel\.id\)\}/g) ?? []).length,
    1,
    'the shared panel header owns the keydown handler',
  );
  const sharedKey = sharedPanel.indexOf('onKeyDown={event => onMoveKey(event, panel.id)}');
  assert.ok(
    sharedKey >= 0 && sharedKey < sharedPanel.indexOf('className="concept-tray__toggle"'),
    'the collapse toggle sits inside the header keydown scope and bubbles to it',
  );

  // Panel target qualification: the header itself or its own collapse toggle.
  // The close button, body fields and every other target return early.
  const panelTrigger = sliceBetween(hook, 'function panelMenuTrigger(', 'export interface DockedTrayMenuOptions {');
  assert.ok(panelTrigger.includes('if (target === currentTarget) return currentTarget;'));
  assert.ok(panelTrigger.includes('if (!(target instanceof Element)) return null;'));
  assert.ok(panelTrigger.includes("target.closest<HTMLElement>('button.concept-tray__toggle')"));
  assert.ok(panelTrigger.includes('if (toggle === null) return null;'));
  assert.ok(panelTrigger.includes("if (currentTarget.classList.contains('concept-tray__toggle')) {"));
  assert.ok(panelTrigger.includes('return currentTarget === toggle ? currentTarget : null;'));
  assert.ok(panelTrigger.includes('return currentTarget.contains(toggle) ? toggle : null;'));
  assert.doesNotMatch(panelTrigger, /\?\?\s*currentTarget/, 'the trigger never falls back to the header');

  const move = sliceBetween(source, 'function movePanelByKey(', '  return (');
  assert.match(move, /if \(event\.altKey\) \{/);
  assert.match(move, /event\.key !== 'ArrowUp' && event\.key !== 'ArrowDown'/);
  assert.match(move, /moveConceptCustomTrayPanel\(tray\.id, id, event\.key === 'ArrowUp' \? -1 : 1\)/);
  assert.ok(move.includes('panelMenuTrigger(event.currentTarget, event.target)'));
  assert.ok(move.indexOf('return;') < move.indexOf('panelMenuTrigger('), 'Alt+Arrow returns before the menu path');
  assert.match(move, /openMenuByKey\(event, trigger\)/);

  const titleKey = sliceBetween(hook, 'function onTitleKeyDown(', 'function onMenuKeyDown(');
  assert.ok(titleKey.includes('titleMenuTrigger(event.currentTarget, event.target)'));
  assert.match(titleKey, /openMenuByKey\(event, trigger\)/);
  assert.equal(
    ((source + '\n' + hook).match(/openMenuByKey\(event, trigger\)/g) ?? []).length,
    2,
    'only the titlebar and panel header/toggle handlers open the menu by key',
  );
  assert.equal(
    (source.match(/openMenuByKey\(event, trigger\)/g) ?? []).length,
    1,
    'the panel header/toggle handler opens the menu by key',
  );
  assert.equal(
    (hook.match(/openMenuByKey\(event, trigger\)/g) ?? []).length,
    1,
    'the titlebar handler opens the menu by key',
  );
});

test('keyboard open reuses the pure helper and existing menu state with a real rect', async () => {
  const hook = await readModule(HOOK);
  const open = sliceBetween(hook, 'const openMenuByKey = useCallback', 'useLayoutEffect(() => {');

  const composing = open.indexOf('event.nativeEvent.isComposing || event.keyCode === 229');
  const recognize = open.indexOf('trayPanelMenuKey(event.key, false, modifiers, { menuOpen: false })');
  const prevent = open.indexOf('event.preventDefault();');
  const stop = open.indexOf('event.stopPropagation();');
  const gate = open.indexOf('trayPanelMenuKey(event.key, false, modifiers, { menuOpen: menu !== null })');
  const anchor = open.indexOf('trayPanelMenuAnchor(');
  const set = open.indexOf('setMenu({');

  assert.ok(composing >= 0, 'IME composition is guarded');
  assert.ok(recognize >= 0, 'the helper recognizes the gesture key');
  assert.ok(prevent >= 0 && stop >= 0, 'the gesture is consumed');
  assert.ok(gate >= 0, 'the helper also gates on the already open menu');
  assert.ok(anchor >= 0 && set >= 0, 'the menu opens with a real anchor');

  // IME falls through before consuming; a recognized gesture is consumed even
  // when the open-menu gate refuses it, then the real rect drives the anchor.
  assert.ok(composing < recognize);
  assert.ok(recognize < prevent);
  assert.ok(prevent < stop);
  assert.ok(stop < gate, 'the open-menu gate is checked after consuming the key');
  assert.ok(gate < anchor);
  assert.ok(anchor < set);

  for (const modifier of ['ctrl', 'alt', 'meta', 'shift']) {
    assert.ok(open.includes(`${modifier}: event.${modifier}Key`), `${modifier} modifier is forwarded`);
  }
  assert.ok(open.includes('trigger.getBoundingClientRect()'));
  assert.match(open, /setMenu\(\{ x: anchor\.x, y: anchor\.y \}\)/);
  assert.doesNotMatch(open, /x:\s*0,\s*y:\s*0/);
  assert.doesNotMatch(open, /openMenu\(event\)/, 'keyboard open does not go through the mouse clientX/clientY path');
});

test('keyboard-opened menus keep existing focus return, dismissal, navigation and mouse right-click', async () => {
  const source = await readModule(DOCKED);
  const hook = await readModule(HOOK);
  const openMenu = sliceBetween(hook, 'const openMenu = useCallback', 'const closeMenu = useCallback');
  assert.ok(openMenu.includes('event.preventDefault();'));
  assert.ok(openMenu.includes('event.stopPropagation();'));
  assert.ok(openMenu.includes('menuTriggerRef.current = null;'), 'the mouse path records no keyboard trigger');
  assert.ok(openMenu.includes('setMenu({ x: event.clientX, y: event.clientY })'));

  const closeMenu = sliceBetween(hook, 'const closeMenu = useCallback', '// Shift+F10 / ContextMenu on a focused titlebar');
  assert.ok(closeMenu.includes('const trigger = menuTriggerRef.current;'));
  assert.ok(closeMenu.includes('menuTriggerRef.current = null;'));
  assert.ok(closeMenu.includes('setMenu(null)'));
  assert.ok(closeMenu.includes('setMenuPlaced(null)'));
  assert.ok(closeMenu.includes('if (trigger !== null && trigger.isConnected) trigger.focus({ preventScroll: true });'));

  for (const needle of [
    'const menuTriggerRef = useRef<HTMLElement | null>(null);',
    'const menuRef = useRef<HTMLDivElement | null>(null);',
    'const [menu, setMenu] = useState<MenuAnchor | null>(null);',
    'const [menuPlaced, setMenuPlaced] = useState',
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
    'placeContextMenu(',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  for (const needle of [
    'role="menu"',
    'role="menuitemcheckbox"',
    'role="menuitem"',
    'aria-checked={row.checked}',
    "aria-label={t('concept.traywindow.menu_named', { name: tray.name })}",
    'onContextMenu={event => event.preventDefault()}',
  ]) {
    assert.ok(source.includes(needle), needle);
  }
  // The menu opens at the shared placement point after measuring its real box.
  assert.match(hook, /placeContextMenu\(\{/);
  assert.match(hook, /\(first \?\? root\)\?\.focus\(\{ preventScroll: true \}\)/);
});

test('the keyboard entry adds no state, command, IPC or storage path', async () => {
  const source = await readModule(DOCKED);
  const hook = await readModule(HOOK);
  assert.doesNotMatch(`${source}\n${hook}`, /\binvoke\s*\(|\brunCommand\s*\(|\blocalStorage\b|\bsessionStorage\b/);
  assert.equal((hook.match(/useState<MenuAnchor \| null>\(null\)/g) ?? []).length, 1);
  assert.equal((hook.match(/const \[menu, setMenu\] = useState/g) ?? []).length, 1);
  assert.equal((source.match(/const \[menu, setMenu\] = useState/g) ?? []).length, 0, 'the column keeps no menu state');
  // The keyboard trigger is a ref, not a second menu state or a stored value.
  assert.equal((hook.match(/const menuTriggerRef = useRef/g) ?? []).length, 1);
  assert.equal((source.match(/const menuTriggerRef = useRef/g) ?? []).length, 0);
  assert.doesNotMatch(source, /createPortal|@tauri-apps|cad_command/);
  assert.doesNotMatch(hook, /createPortal|@tauri-apps|cad_command/);

  const helper = await readModule(TRAY_MENU);
  assert.doesNotMatch(helper, /\binvoke\s*\(|\brunCommand\s*\(|\blocalStorage\b|\bsessionStorage\b/);
  assert.doesNotMatch(helper, /document\.|window\./);
});

test('Alt+Arrow reorder, drag, collapse, right-click menu, menu items and aria do not regress', async () => {
  const source = await readModule(DOCKED);
  const hook = await readModule(HOOK);
  for (const needle of [
    "moveConceptCustomTrayPanel(tray.id, id, event.key === 'ArrowUp' ? -1 : 1)",
    'event.altKey',
    'onContextMenu={openMenu}',
    'onOpenMenu={openMenu}',
    'onDragStart={beginPanelDrag}',
    'onDragOver={overPanel}',
    'onDrop={dropOnPanel}',
    'onDragEnd={endPanelDrag}',
    'onMoveKey={movePanelByKey}',
    'onToggle={() => togglePanel(panel.id)}',
    'onClick={() => toggleMenuRow(row.id)}',
    'onClick={() => dockMenu(entry.dock)}',
    'onClick={openManageMenu}',
    'setConceptTrayDock(tray.id, null)',
    'setConceptTrayVisible(tray.id, false)',
    'reorderConceptCustomTrayPanel(tray.id, active, targetId, position)',
    'moveConceptPanelBetweenTrays(draggedId, tray.id)',
    'markConceptTrayPanelDropHandled()',
    'role="region"',
    'role="menu"',
    'role="menuitemcheckbox"',
    'aria-checked={row.checked}',
    'aria-current={tray.dock === entry.dock ? \'true\' : undefined}',
    'data-tray={tray.id}',
    'data-dock={side}',
    'data-dock={entry.dock ?? \'float\'}',
  ]) {
    assert.ok(source.includes(needle), needle);
  }
  for (const needle of [
    'toggleConceptCustomTrayPanel(tray.id, rowId)',
    'setConceptTrayDock(tray.id, dock)',
    'conceptCustomTrayMenuRows(tray.id)',
    'selectManageTraysTray(tray.id)',
    'openManageTraysDialog()',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  // The menu row structure stays: one checkbox row list, two menuitem groups
  // (dock choices plus Manage Trays) and the existing section order. Count the
  // JSX role attributes, not the menu-item role selector strings.
  assert.equal((source.match(/^\s*role="menuitemcheckbox"\s*$/gm) ?? []).length, 1);
  assert.equal((source.match(/^\s*role="menuitem"\s*$/gm) ?? []).length, 2);
  const menuCheckbox = source.indexOf('role="menuitemcheckbox"\n');
  assert.ok(source.indexOf('concept-custom-tray__menu-title') < menuCheckbox);
  assert.ok(menuCheckbox < source.indexOf('DOCK_ROWS.map'));
  assert.ok(source.indexOf('DOCK_ROWS.map') < source.indexOf('onClick={openManageMenu}'));
  assert.doesNotMatch(source, /focusTrayPanel/, 'the docked tray does not add a panel focus command');
  assert.doesNotMatch(hook, /focusTrayPanel/, 'the docked tray menu hook adds no panel focus command');

  // The menu actions keep their original mutate-then-close order, and the
  // manage entry closes the menu before selecting the tray and opening it.
  const toggle = sliceBetween(hook, 'function toggleMenuRow(', 'function dockMenu(');
  assert.ok(toggle.indexOf('toggleConceptCustomTrayPanel(tray.id, rowId);') < toggle.indexOf('closeMenu();'));
  const dock = sliceBetween(hook, 'function dockMenu(', 'function openManageMenu(');
  assert.ok(dock.indexOf('setConceptTrayDock(tray.id, dock);') < dock.indexOf('closeMenu();'));
  const manage = sliceBetween(hook, 'function openManageMenu(', '  return {');
  assert.ok(manage.indexOf('closeMenu();') < manage.indexOf('selectManageTraysTray(tray.id);'));
  assert.ok(manage.indexOf('selectManageTraysTray(tray.id);') < manage.indexOf('openManageTraysDialog();'));

  // The docked tray body stays outside the titlebar keydown scope and keeps
  // its drag/drop handlers unchanged.
  const section = source.slice(source.indexOf('return ('));
  assert.ok(section.indexOf('concept-docked-tray__titlebar') < section.indexOf('concept-docked-tray__body'));
  assert.match(section, /className="concept-tray__body concept-docked-tray__body"/);
  assert.match(section, /onDragOver=\{event => \{/);
  assert.match(section, /onDrop=\{event => \{/);
});

test('the docked tray copy and stylesheets stay bilingual and free of branding or development tone', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const prefix = key =>
    key.startsWith('concept.trays.') || key.startsWith('concept.tray.') || key.startsWith('concept.traywindow.');
  assert.deepEqual(
    Object.keys(zh).filter(prefix).sort(),
    Object.keys(en).filter(prefix).sort(),
    'both catalogs carry the same tray keys',
  );
  for (const key of Object.keys(zh).filter(prefix)) {
    assert.ok(String(zh[key]).trim().length > 0, `${key} zh-CN is not empty`);
    assert.ok(String(en[key]).trim().length > 0, `${key} en is not empty`);
    assert.doesNotMatch(String(zh[key]), BANNED, `${key} zh-CN`);
    assert.doesNotMatch(String(en[key]), BANNED, `${key} en`);
  }
  assert.equal(zh['concept.traywindow.menu_named'], '托盘选项：{name}');
  assert.equal(en['concept.traywindow.menu_named'], 'Tray options: {name}');

  for (const file of [DOCKED, HOOK, ...CSS]) {
    assert.doesNotMatch(await readModule(file), BANNED, `${file} contains wording that must stay out of the UI`);
  }
});
