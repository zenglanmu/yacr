// Floating tray title-bar menu hook split structure (round 193).
//
// The floating window keeps its public entry, fixed geometry, drag, clamp,
// dock, close control, window Escape focus handling and the shared panel body.
// The title-bar menu open state, menu error, element and keyboard-trigger
// refs, menu model, placement effect, dismissal listeners, keyboard
// navigation, focus return, keyboard opener and Make Tray / Close actions live
// in `useFloatingTrayMenu.ts`. This suite pins the new module's exports, the
// window's import and single call, the exact import sets, the no-cycle
// boundary, the state ownership, the effect order and dependencies, the focus
// and dismissal wiring and the line budget so the menu logic cannot drift
// back into the window or split into a second store.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

const FLOATING = 'domains/concept/ConceptFloatingTrays.tsx';
const HOOK = 'domains/concept/useFloatingTrayMenu.ts';
const HOST = 'domains/concept/ConceptToolbarsDialog.tsx';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|\bpending\b|not implemented|\bstub\b|\bADR\b|\bcontract\b|参考实现/i;

function physicalLines(source: string): number {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source: string): string[] {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

test('the menu hook is a named module imported and used once by ConceptFloatingTrays', async () => {
  const source = await readModule(FLOATING);
  const hook = await readModule(HOOK);

  assert.match(hook, /export function useFloatingTrayMenu\(/);
  assert.match(hook, /export function floatingTrayMenuTrigger\(/);
  assert.ok(hook.includes('export interface FloatingTrayMenuOptions {'));
  assert.ok(hook.includes('export interface FloatingTrayMenu {'));
  assert.ok(source.includes("import { useFloatingTrayMenu } from './useFloatingTrayMenu.ts';"));
  assert.ok(!source.includes('export function useFloatingTrayMenu('), 'the hook is not redefined in the window');
  assert.ok(!source.includes('function floatingTrayMenuTrigger('), 'the trigger helper moved to the hook module');
  assert.equal(source.split('useFloatingTrayMenu(').length - 1, 1, 'the window binds the hook once');
  assert.ok(source.includes('} = useFloatingTrayMenu({ panelId: panel.id, trayRef });'));

  // The public window export and host mount stay compatible.
  assert.match(source, /export function ConceptFloatingTrays\(\)/);
  const host = await readModule(HOST);
  assert.ok(host.includes("import { ConceptFloatingTrays } from './ConceptFloatingTrays.tsx';"));
  assert.match(host, /<ConceptFloatingTrays \/>/);
});

test('the menu hook imports only the existing menu helpers and nothing cycles', async () => {
  const source = await readModule(FLOATING);
  const hook = await readModule(HOOK);

  assert.deepEqual(importSet(hook), [
    '../../commands/context-menu.ts',
    '../../context.ts',
    './floating-panels.ts',
    './tray-layout.ts',
    './tray-names.ts',
    './tray-panel-menu.ts',
    'react',
  ]);
  for (const match of hook.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
    assert.match(match[1], /\.(ts|tsx)$/, `explicit ${match[1]}`);
  }
  assert.doesNotMatch(hook, /^import ['"]/m, 'no side-effect import');
  assert.doesNotMatch(hook, /\.css['"]/, 'no stylesheet import');
  for (const needle of [
    "import { useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react';",
    "import type { KeyboardEvent as ReactKeyboardEvent, MouseEvent as ReactMouseEvent, RefObject } from 'react';",
    "import { placeContextMenu } from '../../commands/context-menu.ts';",
    "import { useI18n } from '../../context.ts';",
    "import { suggestConceptTrayName } from './tray-names.ts';",
    "import { trayPanelMenuAllowed, trayPanelMenuAnchor, trayPanelMenuKey } from './tray-panel-menu.ts';",
    "import { conceptFloatingTrayMenuModel } from './floating-panels.ts';",
    "import type { ConceptFloatingTrayMenu, ConceptFloatingTrayMenuAction } from './floating-panels.ts';",
    "} from './tray-layout.ts';",
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  for (const match of source.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
    assert.match(match[1], /\.(ts|tsx|css)$/, `explicit ${match[1]}`);
  }
  assert.deepEqual(importSet(source), [
    '../../context.ts',
    '../../icons.tsx',
    '../store.ts',
    '../ui/slots.ts',
    '../ui/tray-body.tsx',
    './ConceptTray.tsx',
    './floating-panels.ts',
    './tray-layout.ts',
    './tray.ts',
    './useFloatingTrayMenu.ts',
    'react',
  ]);
  assert.ok(source.includes("import './concept-tray-drag.css';"));
  assert.ok(source.includes('import type { TrayPanel } from \'../ui/slots.ts\';'));

  // The hook never imports the window or any display sibling, and no other
  // module imports this hook, so the boundary stays one-directional.
  assert.doesNotMatch(hook, /from ['"][^'"]*ConceptFloatingTrays(\.tsx)?['"]/);
  assert.doesNotMatch(hook, /from ['"][^'"]*(ConceptTray|ConceptTrayPanel|ConceptTrayMenu)\.tsx['"]/);
  assert.doesNotMatch(hook, /from ['"][^'"]*(DefaultTrayPanelList|DefaultTrayShell|CustomTrayPanel|CustomTrayMenu)\.tsx['"]/);
  for (const name of [
    'domains/concept/floating-panels.ts',
    'domains/concept/tray-layout.ts',
    'domains/concept/tray-names.ts',
    'domains/concept/tray-panel-menu.ts',
    'domains/concept/tray.ts',
    'domains/concept/ConceptTray.tsx',
    'domains/concept/ConceptTrayMenu.tsx',
    'domains/concept/ConceptTrayPanel.tsx',
    'domains/concept/DefaultTrayShell.tsx',
    'domains/concept/DefaultTrayPanelList.tsx',
    'domains/concept/useDefaultTrayMenu.ts',
    'domains/concept/CustomTrayPanel.tsx',
    'domains/concept/CustomTrayMenu.tsx',
    'domains/concept/ConceptCustomTrays.tsx',
    'domains/concept/useCustomTrayMenu.ts',
    'domains/concept/ConceptToolbarsDialog.tsx',
    'domains/ui/DomainTray.tsx',
  ]) {
    const other = await readModule(name);
    assert.ok(!other.includes('useFloatingTrayMenu'), `${name}: no import of the floating menu hook`);
    assert.ok(!other.includes('floatingTrayMenuTrigger'), `${name}: no import of the floating trigger helper`);
  }
  assert.ok(source.includes('useFloatingTrayMenu'));
});

test('the hook owns the menu state, effects, keyboard and actions; the window keeps geometry, drag and dock', async () => {
  const source = await readModule(FLOATING);
  const hook = await readModule(HOOK);

  for (const needle of [
    'const menuRef = useRef<HTMLDivElement | null>(null);',
    'const menuTriggerRef = useRef<HTMLElement | null>(null);',
    'const [menu, setMenu] = useState<{ readonly x: number; readonly y: number } | null>(null);',
    'const [menuPlaced, setMenuPlaced] = useState<{ readonly left: number; readonly top: number } | null>(null);',
    'const [menuError, setMenuError] = useState<string | null>(null);',
    'const menuModel = conceptFloatingTrayMenuModel(panelId);',
    'const openMenu = useCallback(',
    'const closeMenu = useCallback(',
    'function openMenuByKey(event: ReactKeyboardEvent<HTMLElement>): void {',
    'function onMenuKeyDown(event: ReactKeyboardEvent<HTMLDivElement>): void {',
    'function runMenuAction(action: ConceptFloatingTrayMenuAction): void {',
    'function floatingTrayMenuTrigger(',
    'placeContextMenu(',
    'trayPanelMenuKey(',
    'trayPanelMenuAnchor(',
    'trayPanelMenuAllowed(',
    'suggestConceptTrayName(t)',
    'makeConceptTrayFromPanel(panelId, name)',
    'closeConceptTrayFloatingPanel(panelId)',
    "setMenuError(t('concept.floating.make_tray_failed'))",
    'return {',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  for (const needle of [
    'const [menu, setMenu]',
    'const [menuPlaced, setMenuPlaced]',
    'const [menuError, setMenuError]',
    'const menuRef =',
    'const menuTriggerRef =',
    'const menuModel =',
    'conceptFloatingTrayMenuModel(',
    'const openMenu = useCallback(',
    'const closeMenu = useCallback(',
    'function openMenuByKey(',
    'function onMenuKeyDown(',
    'function runMenuAction(',
    'function floatingTrayMenuTrigger(',
    'placeContextMenu(',
    'trayPanelMenuKey(',
    'trayPanelMenuAnchor(',
    'trayPanelMenuAllowed(',
    'suggestConceptTrayName(',
    'makeConceptTrayFromPanel(',
    'setMenuError(',
  ]) {
    assert.ok(!source.includes(needle), `window must not keep ${needle}`);
  }

  // The window keeps its fixed geometry, drag, dock, close control, window
  // Escape focus handling and the shared panel body.
  for (const needle of [
    'const [viewport, setViewport] = useState(() => ({',
    'const [size, setSize] = useState({ width: CONCEPT_FLOATING_TRAY_WIDTH, height: 0 });',
    'const trayRef = useRef<HTMLElement | null>(null);',
    'const pointer = useRef<PointerDrag | null>(null);',
    'function dock(): void {',
    'setTrayHidden(false);',
    'dockConceptTrayPanel(panel.id);',
    'function onPointerDown(event: React.PointerEvent<HTMLElement>): void {',
    'function onPointerMove(event: React.PointerEvent<HTMLElement>): void {',
    'function endPointer(event: React.PointerEvent<HTMLElement>): void {',
    'setPointerCapture(event.pointerId);',
    'setConceptTrayFloatingPanelPosition(panel.id, next);',
    'clampConceptFloatingTrayPosition(',
    'defaultConceptFloatingTrayPosition(',
    'function onKeyDown(event: React.KeyboardEvent<HTMLElement>): void {',
    'closeConceptTrayFloatingPanel(panel.id);',
    '<Body panel={panel} />',
    'onDoubleClick=',
    'onKeyDown={onKeyDown}',
    'onKeyDown={openMenuByKey}',
    'onContextMenu={openMenu}',
  ]) {
    assert.ok(source.includes(needle), needle);
  }
  for (const needle of [
    'const [viewport, setViewport]',
    'const [size, setSize]',
    'const trayRef = useRef',
    'const pointer = useRef',
    'function dock(',
    'dockConceptTrayPanel(',
    'setTrayHidden(',
    'function onPointerDown(',
    'function onPointerMove(',
    'function endPointer(',
    'setPointerCapture(',
    'setConceptTrayFloatingPanelPosition(',
    'clampConceptFloatingTrayPosition(',
    'defaultConceptFloatingTrayPosition(',
    'onDoubleClick',
    '<Body panel=',
    'className',
    'useSyncExternalStore',
    'useId',
    'useShell',
  ]) {
    assert.ok(!hook.includes(needle), `hook must not keep ${needle}`);
  }

  // No new command, IPC, storage, stylesheet, portal or second store.
  for (const forbidden of [
    'useShell',
    'shell.',
    'invoke(',
    'runCommand',
    'cad_command',
    'localStorage',
    'sessionStorage',
    'fetch(',
    '.css',
    'className',
    'createPortal',
    'document.createElement',
    'window.setTimeout',
    'useReducer',
    'createContext',
    'new Map()',
  ]) {
    assert.ok(!hook.includes(forbidden), `hook must not contain ${forbidden}`);
  }
  assert.ok(hook.includes('useI18n();'), 'only the title-bar language input is read');
  assert.equal((hook.match(/t\('([^']+)'/g) ?? []).length, 1, 'the hook only reuses the existing Make Tray failure copy');
  assert.ok(hook.includes("t('concept.floating.make_tray_failed')"));
  assert.ok(!source.includes('concept.floating.make_tray_failed'), 'that copy moved to the hook with its action');
});

test('the hook keeps keyboard menu open, focus return, dismissal and navigation wiring', async () => {
  const hook = await readModule(HOOK);

  for (const needle of [
    'event.preventDefault();',
    'event.stopPropagation();',
    'menuTriggerRef.current = null;',
    'setMenuPlaced(null);',
    'setMenu({ x: event.clientX, y: event.clientY });',
    'const trigger = menuTriggerRef.current;',
    'setMenu(null)',
    'if (restoreFocus && trigger !== null && trigger.isConnected) {',
    'trigger.focus({ preventScroll: true });',
    'if (restoreFocus) trayRef.current?.focus({ preventScroll: true });',
    'floatingTrayMenuTrigger(event.currentTarget, event.target)',
    'trayPanelMenuKey(',
    'event.nativeEvent.isComposing || event.keyCode === 229',
    '{ ctrl: event.ctrlKey, alt: event.altKey, meta: event.metaKey, shift: event.shiftKey }',
    '{ menuOpen: false }',
    'trayPanelMenuAllowed({ menuOpen: menu !== null })',
    'trayPanelMenuAnchor(trigger.getBoundingClientRect())',
    'setMenu({ x: anchor.x, y: anchor.y })',
    'placeContextMenu(',
    "const first = root?.querySelector<HTMLButtonElement>('[role=\"menuitem\"]:not(:disabled)');",
    '(first ?? root)?.focus({ preventScroll: true });',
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
    "event.key === 'Tab'",
    "event.key === 'ArrowDown'",
    "event.key === 'ArrowUp'",
    "event.key === 'Home'",
    "event.key === 'End'",
    "event.currentTarget.querySelectorAll<HTMLButtonElement>('[role=\"menuitem\"]:not(:disabled)')",
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  // A recognized title-bar gesture is consumed before the open-menu gate, and
  // the keyboard path records its trigger while the mouse path clears it.
  const handler = hook.slice(
    hook.indexOf('function openMenuByKey'),
    hook.indexOf('function onMenuKeyDown'),
  );
  assert.ok(handler.indexOf('if (trigger === null) return;') < handler.indexOf('trayPanelMenuKey('));
  assert.ok(handler.indexOf('if (gesture === null) return;') < handler.indexOf('event.preventDefault();'));
  assert.ok(handler.indexOf('event.stopPropagation();') < handler.indexOf('trayPanelMenuAllowed('));
  assert.ok(handler.indexOf('trayPanelMenuAllowed(') < handler.indexOf('trigger.getBoundingClientRect()'));
  assert.ok(handler.indexOf('trigger.getBoundingClientRect()') < handler.indexOf('setMenu({'));
  assert.doesNotMatch(handler, /clientX|clientY|openMenu\(event\)/);
});

test('the hook is called after the window focus/resize effects and before the size measure layout effect', async () => {
  const source = await readModule(FLOATING);
  const hook = await readModule(HOOK);

  const focus = source.indexOf('trayRef.current?.focus({ preventScroll: true });');
  const resize = source.indexOf("window.addEventListener('resize', onResize)");
  const hookCall = source.indexOf('} = useFloatingTrayMenu({ panelId: panel.id, trayRef });');
  const measure = source.indexOf('const observer = new ResizeObserver(measure);');
  assert.ok(focus > 0 && focus < resize, 'the window focus effect precedes the viewport resize effect');
  assert.ok(resize < hookCall, 'the resize effect precedes the hook call that registers menu effects');
  assert.ok(hookCall < measure, 'the hook call precedes the size measure layout effect');
  assert.ok(source.indexOf('const base = layout.positions[panel.id]') > hookCall);

  // Inside the hook the mouse open/close precede the placement layout effect,
  // the dismissal effect, the keyboard opener, navigation and actions.
  const openMenu = hook.indexOf('const openMenu = useCallback(');
  const closeMenu = hook.indexOf('const closeMenu = useCallback(');
  const placement = hook.indexOf('useLayoutEffect(() => {');
  const dismissal = hook.indexOf('useEffect(() => {');
  const openByKey = hook.indexOf('function openMenuByKey(');
  const menuKeyDown = hook.indexOf('function onMenuKeyDown(');
  const actions = hook.indexOf('function runMenuAction(');
  assert.ok(openMenu > 0 && openMenu < closeMenu, 'openMenu precedes closeMenu');
  assert.ok(closeMenu < placement, 'closeMenu precedes the placement layout effect');
  assert.ok(placement < dismissal, 'the placement layout effect precedes the dismissal effect');
  assert.ok(dismissal < openByKey, 'the dismissal effect precedes the keyboard opener');
  assert.ok(openByKey < menuKeyDown, 'the keyboard opener precedes menu navigation');
  assert.ok(menuKeyDown < actions, 'menu navigation precedes the menu actions');

  assert.ok(hook.includes('}, [menu, menuError, t]);'));
  assert.ok(hook.includes('}, [menu, closeMenu]);'));
  assert.equal((hook.match(/useLayoutEffect\(/g) ?? []).length, 1, 'the hook owns exactly the placement layout effect');
  assert.equal((hook.match(/useEffect\(/g) ?? []).length, 1, 'the hook owns exactly the dismissal effect');
  assert.equal((source.match(/useLayoutEffect\(/g) ?? []).length, 1, 'the window keeps exactly the size measure layout effect');
  assert.equal((source.match(/useEffect\(/g) ?? []).length, 2, 'the window keeps exactly the focus and resize effects');
  assert.equal((hook.match(/useState[<(]/g) ?? []).length, 3);
  assert.equal((source.match(/useState[<(]/g) ?? []).length, 2);
});

test('the rendered menu markup stays in the window and is wired to the hook values', async () => {
  const source = await readModule(FLOATING);
  const hook = await readModule(HOOK);
  const header = source.slice(source.indexOf('<header'), source.indexOf('</header>'));
  assert.match(header, /onContextMenu=\{openMenu\}/);
  assert.match(header, /onKeyDown=\{openMenuByKey\}/);
  assert.equal((header.match(/onKeyDown=/g) ?? []).length, 1);
  assert.equal((source.match(/onKeyDown=\{onHeaderKeyDown\}/g) ?? []).length, 0);
  for (const needle of [
    '{menu !== null ? (',
    "className={['concept-tray__menu', 'concept-floating-tray__menu', menuPlaced === null ? 'is-unplaced' : ''].filter(Boolean).join(' ')}",
    'ref={menuRef}',
    'role="menu"',
    'role="menuitem"',
    'aria-label={t(menuModel.labelKey)}',
    'style={{ left: `${menuPlaced?.left ?? 0}px`, top: `${menuPlaced?.top ?? 0}px` }}',
    'onKeyDown={onMenuKeyDown}',
    'onContextMenu={event => event.preventDefault()}',
    '{menuModel.rows.map(row => (',
    'disabled={!row.enabled}',
    "aria-disabled={row.enabled ? undefined : 'true'}",
    'onClick={() => runMenuAction(row.action)}',
    'menuError !== null',
    'role="alert"',
  ]) {
    assert.ok(source.includes(needle), needle);
  }
  for (const needle of [
    'readonly menu: { readonly x: number; readonly y: number } | null;',
    'readonly menuPlaced: { readonly left: number; readonly top: number } | null;',
    'readonly menuError: string | null;',
    'readonly menuRef: RefObject<HTMLDivElement | null>;',
    'readonly menuModel: ConceptFloatingTrayMenu;',
    'readonly openMenu: (event: ReactMouseEvent<HTMLElement>) => void;',
    'readonly openMenuByKey: (event: ReactKeyboardEvent<HTMLElement>) => void;',
    'readonly onMenuKeyDown: (event: ReactKeyboardEvent<HTMLDivElement>) => void;',
    'readonly runMenuAction: (action: ConceptFloatingTrayMenuAction) => void;',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
});

test('the split files stay within the line budget and carry no brand or development wording', async () => {
  const source = await readModule(FLOATING);
  const hook = await readModule(HOOK);

  const sourceLines = physicalLines(source);
  const hookLines = physicalLines(hook);
  assert.ok(sourceLines >= 280 && sourceLines <= 350, `ConceptFloatingTrays.tsx is ${sourceLines} lines`);
  assert.ok(hookLines >= 150 && hookLines <= 300, `useFloatingTrayMenu.ts is ${hookLines} lines`);
  assert.ok(sourceLines < 1000 && hookLines < 1000, 'both split files under the code-file ceiling');
  assert.ok(sourceLines + hookLines < 700, 'the menu logic moved out of the window rather than duplicating it');

  for (const [name, file] of [
    ['ConceptFloatingTrays.tsx', source],
    ['useFloatingTrayMenu.ts', hook],
  ]) {
    assert.ok(!/[\u4e00-\u9fff]/.test(file), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(file, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(file, BANNED, `${name}: no brand or development wording`);
  }
});
