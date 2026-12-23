// Concept Default Tray panel-visibility menu hook split structure (round 188).
//
// The default tray body keeps its public entry, the visible panel list,
// the collapse set, the focus request, the panel header drag/drop dispatch,
// the floating geometry and every store action. The menu open state, menu/trigger
// refs, derived rows, placement effect, dismissal listeners, keyboard
// navigation, focus return, panel menu trigger qualification and menu actions
// live in `useDefaultTrayMenu.ts`. This suite pins the new module's exports,
// the body's import and single call, the exact import sets, the no-cycle
// boundary, the state ownership, the effect registration order and
// dependencies, the focus/dismissal contract and the line budget so the menu
// logic cannot drift back into the body or split into a second store.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

const TRAY = 'domains/concept/ConceptTray.tsx';
const HOOK = 'domains/concept/useDefaultTrayMenu.ts';
const SHELL = 'domains/concept/DefaultTrayShell.tsx';
const MENU = 'domains/concept/ConceptTrayMenu.tsx';
const PANEL = 'domains/concept/ConceptTrayPanel.tsx';
const LIST = 'domains/concept/DefaultTrayPanelList.tsx';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|\bpending\b|not implemented|\bstub\b|\bADR\b|\bcontract\b|参考实现/i;

function physicalLines(source: string): number {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source: string): string[] {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

test('the menu hook is a named module imported and used once by ConceptTray', async () => {
  const tray = await readModule(TRAY);
  const hook = await readModule(HOOK);
  const shell = await readModule(SHELL);

  assert.match(hook, /export function useDefaultTrayMenu\(/);
  assert.match(hook, /export function panelMenuTrigger\(/);
  assert.ok(hook.includes('export interface DefaultTrayMenuOptions {'));
  assert.ok(hook.includes('export interface DefaultTrayMenu {'));
  assert.ok(tray.includes("import { panelMenuTrigger, useDefaultTrayMenu } from './useDefaultTrayMenu.ts';"));
  assert.ok(!tray.includes('export function useDefaultTrayMenu('), 'the hook is not redefined in the body');
  assert.ok(!tray.includes('function panelMenuTrigger('), 'the trigger helper moved to the hook module');
  assert.equal(tray.split('useDefaultTrayMenu(').length - 1, 1, 'the body binds the hook once');
  assert.ok(tray.includes('} = useDefaultTrayMenu({ panels, layout });'));
  assert.ok(tray.includes('panelMenuTrigger(event.currentTarget, event.target)'), 'the body still qualifies the panel key target');
  assert.ok(tray.includes('openPanelMenuByKey(event, trigger)'), 'the body delegates the keyboard open to the hook');

  // The public tray export and props stay compatible with existing hosts.
  assert.ok(tray.includes('export function ConceptTray({'));
  assert.ok(tray.includes('export interface ConceptTrayProps {'));
  for (const needle of [
    'readonly panels: readonly TrayPanel[];',
    'readonly focusedPanel: string | null;',
    "readonly side?: 'left' | 'right';",
    'readonly floating?: boolean;',
  ]) {
    assert.ok(tray.includes(needle), needle);
  }
  const domainTray = await readModule('domains/ui/DomainTray.tsx');
  assert.ok(domainTray.includes("import { ConceptTray } from '../concept/ConceptTray.tsx';"));
  assert.match(domainTray, /<ConceptTray panels=\{layout\.tray\} focusedPanel=\{focusedPanel\} side=\{side\} \/>/);
  const host = await readModule('domains/concept/ConceptFloatingTrays.tsx');
  assert.ok(host.includes("import { ConceptTray } from './ConceptTray.tsx';"));
  assert.match(host, /<ConceptTray panels=\{CONCEPT_TRAY\} focusedPanel=\{focusedPanel\} floating \/>/);

  // The shell contract the body passes through is unchanged.
  assert.ok(shell.includes('export interface MenuAnchor {'));
  assert.ok(shell.includes('export interface DefaultTrayShellProps {'));
  assert.match(shell, /const DEFAULT_DOCK_ROWS: readonly ConceptTrayMenuDockRow\[\] = \[/);
  assert.ok(tray.includes('<DefaultTrayShell'));
});

test('the menu hook imports only the existing menu helpers and nothing cycles', async () => {
  const tray = await readModule(TRAY);
  const hook = await readModule(HOOK);

  assert.deepEqual(importSet(hook), [
    '../../commands/context-menu.ts',
    '../../context.ts',
    '../ui/slots.ts',
    './DefaultTrayShell.tsx',
    './manage-trays-dialog.ts',
    './tray-layout.ts',
    './tray-panel-menu.ts',
    'react',
  ]);
  for (const match of hook.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
    assert.match(match[1], /\.(ts|tsx)$/, `explicit ${match[1]}`);
  }
  assert.doesNotMatch(hook, /^import ['"]/m, 'no side-effect import');
  assert.doesNotMatch(hook, /\.css['"]/, 'no stylesheet import');
  for (const needle of [
    "import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';",
    "import type { KeyboardEvent as ReactKeyboardEvent, MouseEvent as ReactMouseEvent, RefObject } from 'react';",
    "import { placeContextMenu } from '../../commands/context-menu.ts';",
    "import { useI18n } from '../../context.ts';",
    "import type { TrayPanel } from '../ui/slots.ts';",
    "import type { MenuAnchor } from './DefaultTrayShell.tsx';",
    "import { openManageTraysDialog } from './manage-trays-dialog.ts';",
    "import { conceptTrayMenuRows, setConceptDefaultTrayDock, toggleConceptTrayPanel } from './tray-layout.ts';",
    "import { trayPanelMenuAnchor, trayPanelMenuKey } from './tray-panel-menu.ts';",
  ]) {
    assert.ok(hook.includes(needle), needle);
  }

  // The hook never imports the body or any display sibling, and no display
  // sibling imports the hook; the shell stays display-only.
  assert.doesNotMatch(hook, /from ['"][^'"]*ConceptTray\.tsx['"]/);
  assert.doesNotMatch(hook, /from ['"][^'"]*(ConceptTrayPanel|ConceptTrayMenu|DefaultTrayPanelList)\.tsx['"]/);
  for (const name of [
    SHELL,
    MENU,
    PANEL,
    LIST,
    'domains/concept/ConceptFloatingTrays.tsx',
    'domains/concept/useFloatingTrayMenu.ts',
    'domains/ui/DomainTray.tsx',
  ]) {
    const source = await readModule(name);
    assert.ok(!source.includes('useDefaultTrayMenu'), `${name}: no import of the menu hook`);
    assert.ok(!source.includes('panelMenuTrigger'), `${name}: no import of the trigger helper`);
  }
  assert.ok(tray.includes('useDefaultTrayMenu'));
});

test('the menu hook owns the menu state, effects, keyboard and actions; the body keeps panels, drag and floating', async () => {
  const tray = await readModule(TRAY);
  const hook = await readModule(HOOK);

  for (const needle of [
    'const [menu, setMenu] = useState<MenuAnchor | null>(null);',
    'const [menuPlaced, setMenuPlaced] = useState<{ readonly left: number; readonly top: number } | null>(null);',
    'const menuRef = useRef<HTMLDivElement | null>(null);',
    'const menuTriggerRef = useRef<HTMLElement | null>(null);',
    'const menuRows = useMemo(',
    'conceptTrayMenuRows(panels, layout.hidden)',
    'const openMenu = useCallback(',
    'const closeMenu = useCallback(',
    'const openPanelMenuByKey = useCallback(',
    'const onMenuKeyDown = (event: ReactKeyboardEvent<HTMLDivElement>) => {',
    'function panelMenuTrigger(',
    'function toggleMenuPanel(id: string): void {',
    'toggleConceptTrayPanel(id);',
    'function chooseMenuDock(dock: ConceptDefaultTrayDock): void {',
    'setConceptDefaultTrayDock(dock);',
    'function openManageFromMenu(): void {',
    'closeMenu();',
    'openManageTraysDialog();',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  for (const needle of [
    'const [menu, setMenu]',
    'const [menuPlaced, setMenuPlaced]',
    'const menuRef =',
    'const menuTriggerRef =',
    'const menuRows =',
    'conceptTrayMenuRows(',
    'const openMenu = useCallback(',
    'const closeMenu = useCallback(',
    'const openPanelMenuByKey =',
    'const onMenuKeyDown =',
    'function panelMenuTrigger(',
    'function toggleMenuPanel(',
    'function chooseMenuDock(',
    'function openManageFromMenu(',
    'toggleConceptTrayPanel(',
    'setConceptDefaultTrayDock(',
    'openManageTraysDialog(',
    'placeContextMenu(',
  ]) {
    assert.ok(!tray.includes(needle), `tray must not keep ${needle}`);
  }

  // The body keeps the visible panel list, the collapse set, the focus
  // request, the panel close, the drag/drop dispatch and the floating geometry.
  for (const needle of [
    'const [openIds, setOpenIds] = useState<readonly string[]>([]);',
    'const [dragId, setDragId] = useState<string | null>(null);',
    'const [dropTarget, setDropTarget] = useState<{ readonly id: string; readonly position: ConceptTrayDropPosition } | null>(null);',
    'const [viewport, setViewport] = useState(() => ({',
    'const [size, setSize] = useState({ width: CONCEPT_FLOATING_TRAY_WIDTH, height: 0 });',
    'const trayRef = useRef<HTMLElement | null>(null);',
    'const sections = useRef(new Map<string, HTMLElement>());',
    'const pendingScroll = useRef<string | null>(null);',
    'const dropHandled = useRef(false);',
    'const dragPoint = useRef<{ readonly x: number; readonly y: number } | null>(null);',
    'const pointer = useRef<PointerDrag | null>(null);',
    'const visible = useMemo(',
    'visibleConceptTrayPanels(panels, layout.hidden)',
    'function hidePanel(id: string): void {',
    'hideConceptTrayPanel(id);',
    'hideConceptTrayPanel(id)',
    'setConceptTrayPanelVisible(panel.id, true)',
    'clearFocusedTrayPanel()',
    'raiseConceptTrayFloatingPanel(panel.id)',
    'reorderConceptTrayPanel(dragId, id, position)',
    'floatConceptTrayPanel(id, { x, y })',
    'moveConceptTrayPanel(id, event.key === \'ArrowUp\' ? -1 : 1)',
    'beginConceptTrayPanelDrag(id)',
    'endConceptTrayPanelDrag()',
    'consumeConceptTrayPanelDropHandled()',
    'markConceptTrayPanelDropHandled()',
    'moveConceptPanelBetweenTrays(crossId, CONCEPT_DEFAULT_TRAY_ID)',
    'dockConceptDefaultTray(\'right\')',
    'setTrayHidden(true)',
    'setConceptDefaultTrayPosition(next)',
  ]) {
    assert.ok(tray.includes(needle), needle);
  }
  for (const needle of [
    'const [openIds, setOpenIds]',
    'const [dragId, setDragId]',
    'const [dropTarget, setDropTarget]',
    'const [viewport, setViewport]',
    'const [size, setSize]',
    'const trayRef = useRef',
    'const sections = useRef',
    'const pendingScroll = useRef',
    'const dropHandled = useRef',
    'const dragPoint = useRef',
    'const pointer = useRef',
    'visibleConceptTrayPanels(',
    'hideConceptTrayPanel(',
    'reorderConceptTrayPanel(',
    'floatConceptTrayPanel(',
    'moveConceptTrayPanel(',
    'beginConceptTrayPanelDrag(',
    'endConceptTrayPanelDrag(',
    'dockConceptDefaultTray(',
    'setTrayHidden(',
    'setConceptDefaultTrayPosition(',
    'moveConceptPanelBetweenTrays(',
    'raiseConceptTrayFloatingPanel(',
    'clearFocusedTrayPanel(',
    'setConceptTrayPanelVisible(',
  ]) {
    assert.ok(!hook.includes(needle), `hook must not keep ${needle}`);
  }

  // No new command, IPC, storage, copy, stylesheet, portal or second store.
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
    'setConceptTrayPanelVisible(',
    'reorderConceptTrayPanel(',
    'moveConceptTrayPanel(',
    'floatConceptTrayPanel(',
    'dockConceptDefaultTray(',
    'setConceptDefaultTrayPosition(',
    'setTrayHidden(',
  ]) {
    assert.ok(!hook.includes(forbidden), `hook must not contain ${forbidden}`);
  }
  assert.ok(hook.includes('useI18n();'), 'only the placement language input is read');
  assert.equal((hook.match(/t\('([^']+)'/g) ?? []).length, 0, 'the hook adds no user-visible copy');
});

test('the hook keeps the keyboard menu open, focus return, dismissal and navigation contract', async () => {
  const hook = await readModule(HOOK);
  const menu = await readModule(MENU);

  for (const needle of [
    'event.preventDefault();',
    'event.stopPropagation();',
    'menuTriggerRef.current = null;',
    'setMenuPlaced(null);',
    'setMenu({ x: event.clientX, y: event.clientY });',
    'const trigger = menuTriggerRef.current;',
    'setMenu(null)',
    'if (trigger !== null && trigger.isConnected) trigger.focus({ preventScroll: true });',
    'trayPanelMenuKey(',
    'event.nativeEvent.isComposing || event.keyCode === 229',
    '{ ctrl: event.ctrlKey, alt: event.altKey, meta: event.metaKey, shift: event.shiftKey }',
    '{ menuOpen: menu !== null }',
    'trayPanelMenuAnchor(trigger.getBoundingClientRect())',
    'setMenu({ x: anchor.x, y: anchor.y })',
    'placeContextMenu(',
    "const first = root?.querySelector<HTMLButtonElement>('[role=\"menuitemcheckbox\"], [role=\"menuitem\"]');",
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
    "event.currentTarget.querySelectorAll<HTMLButtonElement>('[role=\"menuitemcheckbox\"], [role=\"menuitem\"]')",
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  for (const needle of [
    'role="menu"',
    'role="menuitemcheckbox"',
    'role="menuitem"',
    'aria-checked={row.visible}',
    "aria-label={t('concept.tray.menu')}",
  ]) {
    assert.ok(menu.includes(needle), needle);
  }
});

test('the hook is called after the tray effects and keeps effect order and dependencies', async () => {
  const tray = await readModule(TRAY);
  const hook = await readModule(HOOK);

  // The body's focus, pending scroll, floating resize, floating measure layout
  // effect and floating focus register before the hook's menu effects.
  const focus = tray.indexOf('if (focusedPanel === null) return;');
  const pendingScroll = tray.indexOf('const id = pendingScroll.current;');
  const floatingResize = tray.indexOf("window.addEventListener('resize', onResize)");
  const floatingMeasure = tray.indexOf('const observer = new ResizeObserver(measure);');
  const floatingFocus = tray.indexOf('if (floating) trayRef.current?.focus({ preventScroll: true });');
  const hookCall = tray.indexOf('} = useDefaultTrayMenu({ panels, layout });');
  const drag = tray.indexOf('const beginDrag = useCallback(');
  assert.ok(focus > 0 && focus < pendingScroll, 'the focus request effect precedes the pending scroll effect');
  assert.ok(pendingScroll < floatingResize, 'the pending scroll effect precedes the floating resize effect');
  assert.ok(floatingResize < floatingMeasure, 'the floating resize effect precedes the floating measure layout effect');
  assert.ok(floatingMeasure < floatingFocus, 'the floating measure layout effect precedes the floating focus effect');
  assert.ok(floatingFocus < hookCall, 'the hook call follows the tray floating effects so they register first');
  assert.ok(hookCall < drag, 'the hook call precedes the panel drag callbacks');

  // Inside the hook the placement layout effect precedes the dismissal effect,
  // and the menu keyboard handler/actions follow both.
  const openMenu = hook.indexOf('const openMenu = useCallback(');
  const closeMenu = hook.indexOf('const closeMenu = useCallback(');
  const openByKey = hook.indexOf('const openPanelMenuByKey = useCallback(');
  const placement = hook.indexOf('useLayoutEffect(() => {');
  const dismissal = hook.indexOf('useEffect(() => {');
  const menuKeyDown = hook.indexOf('const onMenuKeyDown =');
  const togglePanel = hook.indexOf('function toggleMenuPanel(');
  assert.ok(openMenu > 0 && openMenu < closeMenu, 'openMenu precedes closeMenu');
  assert.ok(closeMenu < openByKey, 'closeMenu precedes the keyboard opener');
  assert.ok(openByKey < placement, 'the keyboard opener precedes the placement effect');
  assert.ok(placement < dismissal, 'the placement layout effect precedes the dismissal effect');
  assert.ok(dismissal < menuKeyDown, 'the dismissal effect precedes the menu keyboard navigation');
  assert.ok(menuKeyDown < togglePanel, 'the keyboard navigation precedes the menu actions');

  // The effect dependencies and memo inputs are the ones the body used.
  for (const needle of [
    '[panels, layout.hidden, layout.order, layout.floating],',
    '}, [menu, menuRows, t]);',
    '}, [menu, closeMenu]);',
    '}, [menu]);',
    'const { t } = useI18n();',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  assert.ok(tray.includes('const moveByKey = useCallback('));
  assert.ok(tray.includes('}, [openPanelMenuByKey]);'));
  assert.match(tray, /const moveByKey = useCallback\(\(event: React\.KeyboardEvent<HTMLElement>, id: string\) => \{[\s\S]*?openPanelMenuByKey\(event, trigger\);[\s\S]*?\}, \[openPanelMenuByKey\]\);/);
  // The body's Alt+Arrow path still runs before the menu trigger path.
  assert.ok(tray.indexOf('moveConceptTrayPanel(id, event.key === \'ArrowUp\' ? -1 : 1)')
    < tray.indexOf('openPanelMenuByKey(event, trigger)'));
});

test('the split files stay within the line budget and carry no brand or development wording', async () => {
  const tray = await readModule(TRAY);
  const hook = await readModule(HOOK);
  const shell = await readModule(SHELL);
  const menu = await readModule(MENU);
  const panel = await readModule(PANEL);
  const list = await readModule(LIST);

  const trayLines = physicalLines(tray);
  const hookLines = physicalLines(hook);
  const shellLines = physicalLines(shell);
  const menuLines = physicalLines(menu);
  const panelLines = physicalLines(panel);
  const listLines = physicalLines(list);
  assert.ok(trayLines >= 420 && trayLines <= 500, `ConceptTray.tsx is ${trayLines} lines`);
  assert.ok(hookLines >= 150 && hookLines <= 260, `useDefaultTrayMenu.ts is ${hookLines} lines`);
  assert.ok(trayLines < 1000 && hookLines < 1000, 'both split files under the code-file ceiling');
  assert.ok(shellLines >= 150 && shellLines <= 260, `DefaultTrayShell.tsx is ${shellLines} lines`);
  assert.ok(menuLines > 0 && menuLines <= 1000, `ConceptTrayMenu.tsx is ${menuLines} lines`);
  assert.ok(panelLines > 0 && panelLines <= 1000, `ConceptTrayPanel.tsx is ${panelLines} lines`);
  assert.ok(listLines >= 60 && listLines <= 120, `DefaultTrayPanelList.tsx is ${listLines} lines`);
  assert.ok(trayLines + hookLines < 700, 'the menu logic moved out of the body rather than duplicating it');

  for (const [name, source] of [
    ['ConceptTray.tsx', tray],
    ['useDefaultTrayMenu.ts', hook],
    ['DefaultTrayShell.tsx', shell],
    ['ConceptTrayMenu.tsx', menu],
    ['ConceptTrayPanel.tsx', panel],
    ['DefaultTrayPanelList.tsx', list],
  ]) {
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(source, BANNED, `${name}: no brand or development wording`);
  }
});
