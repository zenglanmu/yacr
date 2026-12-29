// Split out of `concept-custom-trays-menu-hook.test.ts` (piece 2) to keep both files within the 500-line gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';


const HOST = 'domains/concept/ConceptCustomTrays.tsx';
const HOOK = 'domains/concept/useCustomTrayMenu.ts';
const PANEL = 'domains/concept/CustomTrayPanel.tsx';
const MENU = 'domains/concept/CustomTrayMenu.tsx';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

function physicalLines(source: string): number {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source: string): string[] {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

function count(source: string, pattern: RegExp): number {
  return (source.match(pattern) ?? []).length;
}

function withoutComments(source: string): string {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

function between(source: string, start: string, end: string, label: string): string {
  const from = source.indexOf(start);
  const to = source.indexOf(end, from + start.length);
  assert.ok(from >= 0 && to > from, label);
  return source.slice(from, to);
}

function hookBody(hook: string): string {
  const start = hook.indexOf('export function useCustomTrayMenu(');
  assert.ok(start >= 0, 'the menu hook is exported');
  return hook.slice(start);
}

test('the menu hook is a named module imported and used by the tray window', async () => {
  const host = await readModule(HOST);
  const hook = await readModule(HOOK);

  assert.match(hook, /export function useCustomTrayMenu\(/);
  assert.match(hook, /export function customTrayPanelMenuTrigger\(/);
  assert.match(hook, /export function customTrayTitleMenuTrigger\(/);
  assert.ok(hook.includes('export interface CustomTrayMenuOptions {'));
  assert.ok(hook.includes('export interface CustomTrayMenuController {'));

  // The window keeps its public exports and binds the hook once at the window
  // top level; the panel header keyboard gate still calls the shared trigger
  // helper and the shared keyboard opener.
  assert.match(host, /export function ConceptCustomTrays\(\)/);
  assert.match(host, /export function CustomTrayPanel\(/);
  assert.ok(host.includes("import { customTrayPanelMenuTrigger, useCustomTrayMenu } from './useCustomTrayMenu.ts';"));
  assert.ok(host.includes('} = useCustomTrayMenu({ tray });'));
  assert.equal(host.split('useCustomTrayMenu(').length - 1, 1, 'window binds the menu hook once');
  assert.equal(host.split('customTrayPanelMenuTrigger(').length - 1, 1, 'the window keyboard gate calls the shared trigger helper once');
  assert.equal(host.split('openMenuByKey(').length - 1, 1, 'the window keyboard gate calls the shared opener once');
  assert.ok(!host.includes('export function useCustomTrayMenu('), 'hook not redefined in the window');
  assert.ok(!host.includes('function customTrayPanelMenuTrigger('), 'panel trigger not redefined in the window');
  assert.ok(!host.includes('function customTrayTitleMenuTrigger('), 'title trigger not redefined in the window');

  for (const needle of [
    '    menu,',
    '    menuRef,',
    '    menuPlaced,',
    '    menuRows,',
    '    openMenu,',
    '    onMenuKeyDown,',
    '    openMenuByKey,',
    '    onTitleKeyDown,',
    '    toggleMenuRow,',
    '    dockMenu,',
    '    openManageMenu,',
    '  } = useCustomTrayMenu({ tray });',
  ]) {
    assert.ok(host.includes(needle), needle);
  }
  for (const needle of [
    '    menu,',
    '    menuRef,',
    '    menuPlaced,',
    '    menuRows,',
    '    openMenu,',
    '    onMenuKeyDown,',
    '    openMenuByKey,',
    '    onTitleKeyDown,',
    '    toggleMenuRow,',
    '    dockMenu,',
    '    openManageMenu,',
  ]) {
    assert.ok(hookBody(hook).includes(needle), `hook returns ${needle}`);
  }
});

test('the menu hook imports only the shared menu helpers, React and the tray types', async () => {
  const hook = await readModule(HOOK);

  assert.deepEqual(importSet(hook), [
    '../../commands/context-menu.ts',
    '../../context.ts',
    './manage-trays-dialog.ts',
    './tray-layout.ts',
    './tray-menu.ts',
    './tray-panel-menu.ts',
    'react',
  ]);
  for (const match of hook.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
    assert.match(match[1], /\.(ts|tsx)$/, `explicit ${match[1]}`);
  }
  for (const needle of [
    "import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';",
    "import type {\n  KeyboardEvent as ReactKeyboardEvent,\n  MouseEvent as ReactMouseEvent,\n  RefObject,\n} from 'react';",
    "import { placeContextMenu } from '../../commands/context-menu.ts';",
    "import { useI18n } from '../../context.ts';",
    "import { openManageTraysDialog, selectManageTraysTray } from './manage-trays-dialog.ts';",
    "import { conceptCustomTrayMenuRows, toggleConceptCustomTrayPanel } from './tray-menu.ts';",
    "import type { ConceptCustomTrayMenuRow } from './tray-menu.ts';",
    "import { setConceptTrayDock } from './tray-layout.ts';",
    "import type { ConceptTray, ConceptTrayDock } from './tray-layout.ts';",
    "import { trayPanelMenuAnchor, trayPanelMenuKey } from './tray-panel-menu.ts';",
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  for (const match of hook.matchAll(/^import (?!type\b)([^'"]+from ['"]([^'"]+)['"])/gm)) {
    assert.ok(!match[0].includes('React'), 'no default React import');
  }
  assert.doesNotMatch(hook, /^import React/m, 'no default React import');
  const code = withoutComments(hook);
  assert.ok(!code.includes('./ConceptCustomTrays.tsx'), 'no window import');
  assert.ok(!code.includes('./CustomTrayPanel.tsx'), 'no panel view import');
  assert.ok(!code.includes('./CustomTrayMenu.tsx'), 'no menu view import');
  assert.ok(!hook.includes('.css'), 'no stylesheet');
  assert.ok(!hook.includes('useShell'), 'no shell read');
  assert.doesNotMatch(hook, /createPortal/, 'no portal');
});

test('no module imports the menu hook back and the hook imports no view back', async () => {
  const host = await readModule(HOST);
  const hook = await readModule(HOOK);

  for (const name of [
    'commands/context-menu.ts',
    'context.ts',
    'domains/concept/manage-trays-dialog.ts',
    'domains/concept/tray-menu.ts',
    'domains/concept/tray-layout.ts',
    'domains/concept/tray-panel-menu.ts',
    'domains/concept/tray-drag.ts',
    'domains/concept/tray-storage.ts',
    'domains/concept/tray-names.ts',
    'domains/concept/floating-panels.ts',
    'domains/concept/CustomTrayPanel.tsx',
    'domains/concept/CustomTrayMenu.tsx',
    'domains/concept/ConceptDockedTrays.tsx',
  ]) {
    const source = await readModule(name);
    assert.doesNotMatch(source, /useCustomTrayMenu/, `${name}: no cycle to the menu hook`);
  }
  const code = withoutComments(hook);
  assert.ok(!code.includes('./ConceptCustomTrays.tsx'), 'hook: no window import');
  assert.ok(!code.includes('./CustomTrayPanel.tsx'), 'hook: no panel view import');
  assert.ok(!code.includes('./CustomTrayMenu.tsx'), 'hook: no menu view import');
  assert.ok(host.includes("from './useCustomTrayMenu.ts'"), 'window imports the menu hook');
});

test('state ownership stays split and the hook adds no command, IPC, storage, copy or stylesheet', async () => {
  const host = await readModule(HOST);
  const hook = await readModule(HOOK);

  // The menu hook owns the two menu states, the two menu refs, the row memo,
  // the two menu callbacks, the placement effect, the dismissal effect and
  // every menu action.
  for (const needle of [
    'const [menu, setMenu] = useState<{ readonly x: number; readonly y: number } | null>(null);',
    'const [menuPlaced, setMenuPlaced] = useState<{ readonly left: number; readonly top: number } | null>(null);',
    'const menuRef = useRef<HTMLDivElement | null>(null);',
    'const menuTriggerRef = useRef<HTMLElement | null>(null);',
    'const menuRows = useMemo(',
    '() => conceptCustomTrayMenuRows(tray.id),',
    'const openMenu = useCallback((event: ReactMouseEvent<HTMLElement>) => {',
    'const closeMenu = useCallback(() => {',
    'useLayoutEffect(() => {',
    'useEffect(() => {',
    'function openMenuByKey(event: ReactKeyboardEvent<HTMLElement>, trigger: HTMLElement): void {',
    'function onTitleKeyDown(event: ReactKeyboardEvent<HTMLElement>): void {',
    'function onMenuKeyDown(event: ReactKeyboardEvent<HTMLDivElement>): void {',
    'function toggleMenuRow(rowId: string): void {',
    'function dockMenu(dock: ConceptTrayDock): void {',
    'function openManageMenu(): void {',
    'export function customTrayPanelMenuTrigger(',
    'export function customTrayTitleMenuTrigger(',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  for (const needle of [
    'const [menu, setMenu]',
    'const [menuPlaced, setMenuPlaced]',
    'const menuRef = useRef',
    'const menuTriggerRef = useRef',
    'const menuRows = useMemo',
    'const openMenu = useCallback',
    'const closeMenu = useCallback',
    'function openMenuByKey(',
    'function onTitleKeyDown(',
    'function onMenuKeyDown(',
    'function toggleMenuRow(',
    'function dockMenu(',
    'function openManageMenu(',
    'placeContextMenu(',
  ]) {
    assert.ok(!host.includes(needle), `window must not keep ${needle}`);
  }

  // The window keeps the layout read, the collapse and drag states, the
  // floating geometry, clamping, hiding, raising, the keyboard reorder and
  // the panel rendering callbacks.
  for (const needle of [
    'const titleId = useId();',
    'const trayRef = useRef<HTMLElement | null>(null);',
    'const pointer = useRef<PointerDrag | null>(null);',
    'const [openIds, setOpenIds] = useState<readonly string[]>([]);',
    'const [dragId, setDragId] = useState<string | null>(null);',
    'const [dropTarget, setDropTarget] = useState<{',
    'const [viewport, setViewport] = useState(() => ({',
    'const [size, setSize] = useState({ width: CONCEPT_FLOATING_TRAY_WIDTH, height: 0 });',
    'function togglePanel(id: string): void {',
    'function beginPanelDrag(event: React.DragEvent<HTMLElement>, id: string): void {',
    'function overPanel(event: React.DragEvent<HTMLElement>, targetId: string): void {',
    'function dropOnPanel(event: React.DragEvent<HTMLElement>, targetId: string): void {',
    'function endPanelDrag(): void {',
    'function movePanelByKey(event: React.KeyboardEvent<HTMLElement>, id: string): void {',
    'function onPointerDown(event: React.PointerEvent<HTMLElement>): void {',
    'function onPointerMove(event: React.PointerEvent<HTMLElement>): void {',
    'function endPointer(event: React.PointerEvent<HTMLElement>): void {',
    'function onKeyDown(event: React.KeyboardEvent<HTMLElement>): void {',
    'const layout = useSyncExternalStore(',
    'setConceptTrayPosition(tray.id, next);',
    'raiseConceptTray(tray.id)',
    'setConceptTrayVisible(tray.id, false)',
    'beginConceptTrayPanelDrag(id, tray.id);',
    'reorderConceptCustomTrayPanel(tray.id, active, targetId, position);',
    "moveConceptCustomTrayPanel(tray.id, id, event.key === 'ArrowUp' ? -1 : 1);",
  ]) {
    assert.ok(host.includes(needle), needle);
  }

  assert.equal(count(host, /\buseState(?:<|\()/g), 5, 'five window states');
  assert.equal(count(hook, /\buseState(?:<|\()/g), 2, 'two menu states');
  assert.equal(count(host, /\buseRef(?:<|\()/g), 2, 'two window refs');
  assert.equal(count(hook, /\buseRef(?:<|\()/g), 2, 'two menu refs');
  assert.equal(count(host, /\buseEffect\(/g), 2, 'two window effects');
  assert.equal(count(hook, /\buseEffect\(/g), 1, 'one dismissal effect');
  assert.equal(count(host, /\buseLayoutEffect\(/g), 1, 'one size layout effect');
  assert.equal(count(hook, /\buseLayoutEffect\(/g), 1, 'one placement layout effect');
  assert.equal(count(host, /\buseCallback\(/g), 0, 'no window menu callback');
  assert.equal(count(hook, /\buseCallback\(/g), 2, 'two menu callbacks');
  assert.equal(count(host, /\buseMemo\(/g), 0, 'no window memo');
  assert.equal(count(hook, /\buseMemo\(/g), 1, 'one row memo');
  assert.equal(count(host, /\buseId\(/g), 1, 'one title id');
  assert.equal(count(hook, /\buseId\(/g), 0, 'no menu id');
  assert.equal(count(host, /\buseSyncExternalStore\(/g), 1, 'one layout store read');
  assert.equal(count(hook, /\buseSyncExternalStore\(/g), 0, 'no menu store read');

  const code = withoutComments(hook);
  for (const forbidden of [
    'useShell',
    'shell.',
    'submitCommand',
    'invoke(',
    'localStorage',
    'sessionStorage',
    'useSyncExternalStore',
    'createPortal',
    'setOpenIds',
    'setDragId',
    'setDropTarget',
    'setConceptTrayPosition',
    'setConceptTrayVisible',
    'setConceptTrayPanelVisible',
    'raiseConceptTray',
    'subscribeConceptTrayLayout',
    'conceptTrayLayoutSnapshot',
    'className',
    '.css',
    'window.confirm',
    'fetch(',
    '@tauri-apps',
    'cad_command',
  ]) {
    assert.ok(!code.includes(forbidden), `hook must not contain ${forbidden}`);
  }
  assert.doesNotMatch(hook, BANNED);
  assert.doesNotMatch(hook, /\bt\(/, 'hook renders no translated copy');
  assert.doesNotMatch(hook, /[\u4e00-\u9fff]/, 'hook has no hardcoded CJK copy');
});

test('the hook keeps the trigger, open, gate, dismiss and focus-return ordering', async () => {
  const hook = await readModule(HOOK);
  const host = await readModule(HOST);

  // Target qualification: the panel header itself or its own collapse toggle
  // only; the tray titlebar itself or its heading only. Close buttons and other
  // controls never qualify.
  const panelTrigger = between(hook, 'export function customTrayPanelMenuTrigger(', 'export function customTrayTitleMenuTrigger(',
    'the panel trigger sits before the title trigger');
  assert.ok(panelTrigger.includes('if (target === currentTarget) return currentTarget;'));
  assert.ok(panelTrigger.includes('if (!(target instanceof Element)) return null;'));
  assert.ok(panelTrigger.includes("target.closest<HTMLElement>('button.concept-tray__toggle')"));
  assert.ok(panelTrigger.includes('if (toggle === null) return null;'));
  assert.ok(panelTrigger.includes('return currentTarget.contains(toggle) ? toggle : null;'));
  assert.doesNotMatch(panelTrigger, /\?\?\s*currentTarget/, 'the trigger never falls back to the header');
  assert.doesNotMatch(panelTrigger, /panel-close|concept-tray__body/);

  const titleTrigger = between(hook, 'export function customTrayTitleMenuTrigger(', 'export interface CustomTrayMenuOptions {',
    'the title trigger sits before the options interface');
  assert.ok(titleTrigger.includes('if (target === currentTarget) return currentTarget;'));
  assert.ok(titleTrigger.includes('if (!(target instanceof Element)) return null;'));
  assert.ok(titleTrigger.includes("target.closest('h2')"));
  assert.ok(titleTrigger.includes('currentTarget.contains(heading) ? currentTarget : null;'));
  assert.doesNotMatch(titleTrigger, /\?\?\s*currentTarget/, 'the trigger never falls back to the titlebar');
  assert.doesNotMatch(titleTrigger, /concept-floating-tray__close/);

  // Mouse path: clientX/clientY and clears any keyboard trigger.
  const openMenu = between(hook, 'const openMenu = useCallback', 'const closeMenu = useCallback',
    'openMenu sits before closeMenu');
  const mouseOpen = [
    'event.preventDefault();',
    'event.stopPropagation();',
    'menuTriggerRef.current = null;',
    'setMenuPlaced(null);',
    'setMenu({ x: event.clientX, y: event.clientY });',
  ];
  let previous = -1;
  for (const needle of mouseOpen) {
    const at = openMenu.indexOf(needle);
    assert.ok(at > previous, `mouse open order: ${needle}`);
    previous = at;
  }

  // Close path: clear state and return focus only to a connected keyboard trigger.
  const closeMenu = between(hook, 'const closeMenu = useCallback', 'useLayoutEffect(() => {',
    'closeMenu sits before the placement effect');
  const closeOrder = [
    'const trigger = menuTriggerRef.current;',
    'menuTriggerRef.current = null;',
    'setMenu(null);',
    'setMenuPlaced(null);',
    'if (trigger !== null && trigger.isConnected) trigger.focus({ preventScroll: true });',
  ];
  previous = -1;
  for (const needle of closeOrder) {
    const at = closeMenu.indexOf(needle);
    assert.ok(at > previous, `close order: ${needle}`);
    previous = at;
  }
  assert.equal(closeMenu.split('trigger.focus({ preventScroll: true })').length - 1, 1, 'one focus return');

  // Shared keyboard opener: helper key recognition, IME/keyCode 229, modifier
  // object, real rect anchor, existing menu state and no fake zero point.
  const openByKey = between(hook, 'function openMenuByKey(', 'function onTitleKeyDown(',
    'openMenuByKey sits before onTitleKeyDown');
  assert.ok(openByKey.includes('event.nativeEvent.isComposing || event.keyCode === 229'));
  assert.ok(openByKey.includes('{ ctrl: event.ctrlKey, alt: event.altKey, meta: event.metaKey, shift: event.shiftKey }'));
  assert.ok(openByKey.includes('trayPanelMenuKey(event.key, composing, modifiers, { menuOpen: false })'));
  assert.ok(openByKey.includes('trayPanelMenuKey(event.key, composing, modifiers, { menuOpen: menu !== null })'));
  assert.ok(openByKey.includes('trayPanelMenuAnchor(trigger.getBoundingClientRect())'));
  assert.match(openByKey, /setMenu\(\{ x: anchor\.x, y: anchor\.y \}\)/);
  assert.doesNotMatch(openByKey, /x:\s*0,\s*y:\s*0/);
  assert.doesNotMatch(openByKey, /openMenu\(event\)/);
  const firstGuard = openByKey.indexOf('{ menuOpen: false }');
  const consume = openByKey.indexOf('event.preventDefault();');
  const secondGuard = openByKey.indexOf('{ menuOpen: menu !== null }');
  const anchorAt = openByKey.indexOf('trayPanelMenuAnchor(');
  const recordAt = openByKey.indexOf('menuTriggerRef.current = trigger;');
  const placedAt = openByKey.indexOf('setMenuPlaced(null);');
  const openAt = openByKey.indexOf('setMenu({');
  assert.ok(
    firstGuard < consume && consume < openByKey.indexOf('event.stopPropagation();')
      && openByKey.indexOf('event.stopPropagation();') < secondGuard
      && secondGuard < anchorAt && anchorAt < recordAt && recordAt < placedAt && placedAt < openAt,
    'key recognition, consumption, open guard, anchor, trigger record and open state stay in order',
  );

  // Titlebar: target gate first, then the same opener.
  const titleKey = between(hook, 'function onTitleKeyDown(', 'function onMenuKeyDown(',
    'onTitleKeyDown sits before onMenuKeyDown');
  assert.ok(titleKey.includes('customTrayTitleMenuTrigger(event.currentTarget, event.target)'));
  assert.ok(titleKey.indexOf('if (trigger === null) return;') < titleKey.indexOf('openMenuByKey(event, trigger)'));
  assert.doesNotMatch(titleKey, /openMenu\(event\)|openMenu\(event, /);

  // Panel header/toggle: Alt+Arrow reorder stays ahead of the menu gesture.
  const move = between(host, 'function movePanelByKey(', '  return (',
    'movePanelByKey sits before the render return');
  assert.ok(move.includes('if (event.altKey) {'));
  assert.ok(move.indexOf("moveConceptCustomTrayPanel(tray.id, id, event.key === 'ArrowUp' ? -1 : 1)")
    < move.indexOf('customTrayPanelMenuTrigger('));
  assert.ok(move.includes('customTrayPanelMenuTrigger(event.currentTarget, event.target)'));
  assert.ok(move.indexOf('if (trigger === null) return;') < move.indexOf('openMenuByKey(event, trigger)'));
  assert.doesNotMatch(move, /openMenu\(event\)/);

  // Menu keyboard navigation: Escape/Tab close, arrows/Home/End move focus.
  const menuKey = between(hook, 'function onMenuKeyDown(', 'function toggleMenuRow(',
    'onMenuKeyDown sits before toggleMenuRow');
  const escapeAt = menuKey.indexOf("if (event.key === 'Escape')");
  const tabAt = menuKey.indexOf("if (event.key === 'Tab')");
  const itemsAt = menuKey.indexOf("querySelectorAll<HTMLButtonElement>('[role=\"menuitemcheckbox\"], [role=\"menuitem\"]')");
  assert.ok(escapeAt >= 0 && escapeAt < tabAt && tabAt < itemsAt, 'Escape, Tab and item query keep their order');
  for (const needle of [
    "if (event.key === 'ArrowDown')",
    "else if (event.key === 'ArrowUp')",
    "else if (event.key === 'Home')",
    "else if (event.key === 'End')",
    'items[next]?.focus();',
  ]) {
    assert.ok(menuKey.includes(needle), needle);
  }

  // Placement layout effect: the menu box is placed with the shared helper.
  const placement = between(hook, 'useLayoutEffect(() => {', 'useEffect(() => {',
    'the placement layout effect sits before the dismissal effect');
  for (const needle of [
    'if (menu === null) return;',
    'const node = menuRef.current;',
    'if (node === null) return;',
    'const rect = node.getBoundingClientRect();',
    'placeContextMenu({',
    'anchor: { x: menu.x, y: menu.y },',
    'size: { width: rect.width, height: rect.height },',
    'viewport: { width: window.innerWidth, height: window.innerHeight },',
    '}, [menu, menuRows, t]);',
  ]) {
    assert.ok(placement.includes(needle), needle);
  }
  assert.ok(placement.indexOf('getBoundingClientRect()') < placement.indexOf('placeContextMenu({'));
  assert.ok(placement.includes('setMenuPlaced(placeContextMenu({'));

  // Dismissal effect: first item focus and every existing listener registration
  // and removal are unchanged.
  const dismissal = between(hook, 'useEffect(() => {', 'function openMenuByKey(',
    'the dismissal effect sits before the handlers');
  for (const needle of [
    'if (menu === null) return undefined;',
    'const root = menuRef.current;',
    "const first = root?.querySelector<HTMLButtonElement>('[role=\"menuitemcheckbox\"], [role=\"menuitem\"]');",
    '(first ?? root)?.focus({ preventScroll: true });',
    'const dismiss = () => closeMenu();',
    "document.addEventListener('pointerdown', onPointerDown, true);",
    "window.addEventListener('keydown', onKeyDown, true);",
    "window.addEventListener('blur', dismiss);",
    "window.addEventListener('resize', dismiss);",
    "window.addEventListener('scroll', onScroll, true);",
    "document.removeEventListener('pointerdown', onPointerDown, true);",
    "window.removeEventListener('keydown', onKeyDown, true);",
    "window.removeEventListener('blur', dismiss);",
    "window.removeEventListener('resize', dismiss);",
    "window.removeEventListener('scroll', onScroll, true);",
    "if (event.key !== 'Escape') return;",
    '}, [menu, closeMenu]);',
  ]) {
    assert.ok(dismissal.includes(needle), needle);
  }
  assert.ok(
    dismissal.indexOf('(first ?? root)?.focus({ preventScroll: true });') < dismissal.indexOf("document.addEventListener('pointerdown'"),
    'the first item focuses before the listeners register',
  );
});
export { BANNED, HOOK, HOST, MENU, PANEL, between, count, hookBody, importSet, physicalLines, withoutComments };
