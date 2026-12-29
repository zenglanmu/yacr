// Split out of `concept-docked-trays-menu-hook.test.ts` (piece 2) to keep both files within the 500-line gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';


const DOCKED = 'domains/concept/ConceptDockedTrays.tsx';
const HOOK = 'domains/concept/useDockedTrayMenu.ts';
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

function hookReturn(hook: string): string {
  const start = hook.lastIndexOf('  return {');
  assert.ok(start >= 0, 'the menu hook returns its controller');
  return hook.slice(start);
}

test('the menu hook is a named module imported and used by the docked column', async () => {
  const docked = await readModule(DOCKED);
  const hook = await readModule(HOOK);

  assert.match(hook, /export function useDockedTrayMenu\(/);
  assert.match(hook, /export function titleMenuTrigger\(/);
  assert.match(hook, /export function panelMenuTrigger\(/);
  assert.ok(hook.includes('export interface DockedTrayMenuOptions {'));
  assert.ok(hook.includes('export interface DockedTrayMenuController {'));

  // The public entries, props and mount sites stay unchanged.
  assert.match(docked, /export interface ConceptDockedTraysProps \{/);
  assert.match(docked, /export function ConceptDockedTrays\(\{ side \}: ConceptDockedTraysProps\)/);
  assert.match(docked, /function DockedTray\(\{/);
  assert.ok(docked.includes("import { panelMenuTrigger, useDockedTrayMenu } from './useDockedTrayMenu.ts';"));
  assert.equal(docked.split('useDockedTrayMenu(').length - 1, 1, 'column binds the menu hook once');
  assert.equal(docked.split('panelMenuTrigger(').length - 1, 1, 'the panel key gate calls the shared trigger helper once');
  assert.equal(docked.split('openMenuByKey(').length - 1, 1, 'the panel key gate calls the shared opener once');
  assert.ok(!docked.includes('export function useDockedTrayMenu('), 'hook not redefined in the column');
  assert.ok(!docked.includes('function panelMenuTrigger('), 'panel trigger not redefined in the column');
  assert.ok(!docked.includes('function titleMenuTrigger('), 'title trigger not redefined in the column');
  assert.ok(!docked.includes('export function titleMenuTrigger('), 'title trigger not redefined in the column');
  assert.ok(!docked.includes('export function panelMenuTrigger('), 'panel trigger not redefined in the column');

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
    '  } = useDockedTrayMenu({ tray });',
  ]) {
    assert.ok(docked.includes(needle), needle);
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
    assert.ok(hookReturn(hook).includes(needle), `hook returns ${needle}`);
  }
  assert.ok(!hookReturn(hook).includes('closeMenu,'), 'the close callback stays internal to the hook');
});

test('the menu hook imports only the shared menu helpers, React and the tray types', async () => {
  const hook = await readModule(HOOK);
  const docked = await readModule(DOCKED);

  assert.deepEqual(importSet(hook), [
    '../../commands/context-menu.ts',
    '../../context.ts',
    './manage-trays-dialog.ts',
    './tray-layout.ts',
    './tray-menu.ts',
    './tray-panel-menu.ts',
    'react',
  ]);
  assert.deepEqual(importSet(docked), [
    '../../context.ts',
    '../../icons.tsx',
    '../ui/slots.ts',
    './ConceptCustomTrays.tsx',
    './tray-drag.ts',
    './tray-layout.ts',
    './tray.ts',
    './useDockedTrayMenu.ts',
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
  assert.doesNotMatch(hook, /^import React/m, 'no default React import');
  assert.doesNotMatch(hook, /^import ['"]/m, 'no side-effect import');
  const code = withoutComments(hook);
  for (const forbidden of [
    './ConceptDockedTrays.tsx',
    './ConceptCustomTrays.tsx',
    './CustomTrayPanel.tsx',
    './CustomTrayMenu.tsx',
    './useCustomTrayMenu.ts',
    '.css',
    'createPortal',
    'useShell',
  ]) {
    assert.ok(!code.includes(forbidden), `menu hook must not contain ${forbidden}`);
  }

  // The column keeps only the rendering/drag helpers, the shared panel, the
  // layout store and the new menu hook; menu state and actions are gone.
  for (const forbidden of [
    '../../commands/context-menu.ts',
    './manage-trays-dialog.ts',
    './tray-menu.ts',
    './tray-panel-menu.ts',
    'placeContextMenu',
    'trayPanelMenuKey',
    'trayPanelMenuAnchor',
    'openManageTraysDialog',
    'selectManageTraysTray',
    'conceptCustomTrayMenuRows',
    'toggleConceptCustomTrayPanel',
  ]) {
    assert.ok(!withoutComments(docked).includes(forbidden), `column must not keep ${forbidden}`);
  }
  assert.ok(docked.includes("import './concept-docked-trays.css';"), 'the column keeps the stylesheet');
  assert.ok(docked.includes("import type { TrayPanel } from '../ui/slots.ts';"));
  assert.ok(docked.includes("import type { ConceptTray, ConceptTrayDock, ConceptTrayDropPosition } from './tray-layout.ts';"));
});

test('no module imports the docked menu hook back and the hook imports no view back', async () => {
  const hook = await readModule(HOOK);
  const docked = await readModule(DOCKED);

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
    'domains/concept/ConceptCustomTrays.tsx',
    'domains/concept/CustomTrayPanel.tsx',
    'domains/concept/CustomTrayMenu.tsx',
    'domains/concept/useCustomTrayMenu.ts',
  ]) {
    const source = await readModule(name);
    assert.doesNotMatch(source, /useDockedTrayMenu/, `${name}: no cycle to the menu hook`);
  }
  const code = withoutComments(hook);
  assert.ok(!code.includes('./ConceptDockedTrays.tsx'), 'hook: no docked column import');
  assert.ok(!code.includes('./ConceptCustomTrays.tsx'), 'hook: no custom trays import');
  assert.ok(!code.includes('./CustomTrayPanel.tsx'), 'hook: no panel view import');
  assert.ok(!code.includes('./CustomTrayMenu.tsx'), 'hook: no menu view import');
  assert.ok(!code.includes('./useCustomTrayMenu.ts'), 'hook: no floating menu hook import');
  assert.ok(docked.includes("from './useDockedTrayMenu.ts'"), 'column imports the menu hook');
});

test('state and effect ownership stays split and the hook adds no command, IPC, storage, copy or stylesheet', async () => {
  const docked = await readModule(DOCKED);
  const hook = await readModule(HOOK);

  // The menu hook owns the two menu states, the two refs, the row memo, the
  // three callbacks, the placement and dismissal effects and every action.
  for (const needle of [
    'const [menu, setMenu] = useState<MenuAnchor | null>(null);',
    'const [menuPlaced, setMenuPlaced] = useState<{ readonly left: number; readonly top: number } | null>(null);',
    'const menuRef = useRef<HTMLDivElement | null>(null);',
    'const menuTriggerRef = useRef<HTMLElement | null>(null);',
    'const menuRows = useMemo(',
    '() => conceptCustomTrayMenuRows(tray.id),',
    '[tray.id, tray.panelIds],',
    'const openMenu = useCallback((event: ReactMouseEvent<HTMLElement>) => {',
    'const closeMenu = useCallback(() => {',
    'const openMenuByKey = useCallback((event: ReactKeyboardEvent<HTMLElement>, trigger: HTMLElement) => {',
    'useLayoutEffect(() => {',
    'useEffect(() => {',
    'function onTitleKeyDown(event: ReactKeyboardEvent<HTMLElement>): void {',
    'function onMenuKeyDown(event: ReactKeyboardEvent<HTMLDivElement>): void {',
    'function toggleMenuRow(rowId: string): void {',
    'function dockMenu(dock: ConceptTrayDock): void {',
    'function openManageMenu(): void {',
    'export function titleMenuTrigger(',
    'export function panelMenuTrigger(',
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
    'const openMenuByKey = useCallback',
    'useLayoutEffect(',
    'useEffect(',
    'function titleMenuTrigger(',
    'function panelMenuTrigger(',
    'function onTitleKeyDown(',
    'function onMenuKeyDown(',
    'function toggleMenuRow(',
    'function dockMenu(',
    'function openManageMenu(',
    'placeContextMenu(',
    'trayPanelMenuKey(',
    'trayPanelMenuAnchor(',
  ]) {
    assert.ok(!docked.includes(needle), `column must not keep ${needle}`);
  }

  // The column keeps the panel collapse state, drag state, title id, layout
  // read, panel list lookup, drag handlers, keyboard reorder and direct
  // undock/close writes.
  for (const needle of [
    'const { t } = useI18n();',
    'const titleId = useId();',
    'const [openIds, setOpenIds] = useState<readonly string[]>([]);',
    'const [dragId, setDragId] = useState<string | null>(null);',
    'const [dropTarget, setDropTarget] = useState<{',
    'const panels: TrayPanel[] = [];',
    'function togglePanel(id: string): void {',
    'function beginPanelDrag(event: React.DragEvent<HTMLElement>, id: string): void {',
    'function overPanel(event: React.DragEvent<HTMLElement>, targetId: string): void {',
    'function dropOnPanel(event: React.DragEvent<HTMLElement>, targetId: string): void {',
    'function endPanelDrag(): void {',
    'function movePanelByKey(event: React.KeyboardEvent<HTMLElement>, id: string): void {',
    'useSyncExternalStore(',
    'setConceptTrayDock(tray.id, null)',
    'setConceptTrayVisible(tray.id, false)',
    'beginConceptTrayPanelDrag(id, tray.id);',
    'reorderConceptCustomTrayPanel(tray.id, active, targetId, position);',
    "moveConceptCustomTrayPanel(tray.id, id, event.key === 'ArrowUp' ? -1 : 1);",
    'moveConceptPanelBetweenTrays(draggedId, tray.id)',
    'markConceptTrayPanelDropHandled()',
    'dockedConceptTrays(side)',
    'subscribeConceptTrayLayout,',
    'conceptTrayLayoutSnapshot,',
  ]) {
    assert.ok(docked.includes(needle), needle);
  }
  // The docked column reads the external store without holding a layout local.
  assert.ok(!docked.includes('const layout = useSyncExternalStore('), 'the docked column keeps no unused layout local');

  assert.equal(count(docked, /\buseState(?:<|\()/g), 3, 'three column states');
  assert.equal(count(hook, /\buseState(?:<|\()/g), 2, 'two menu states');
  assert.equal(count(docked, /\buseRef(?:<|\()/g), 0, 'no column ref');
  assert.equal(count(hook, /\buseRef(?:<|\()/g), 2, 'two menu refs');
  assert.equal(count(docked, /\buseEffect\(/g), 0, 'no column effect');
  assert.equal(count(hook, /\buseEffect\(/g), 1, 'one dismissal effect');
  assert.equal(count(docked, /\buseLayoutEffect\(/g), 0, 'no column layout effect');
  assert.equal(count(hook, /\buseLayoutEffect\(/g), 1, 'one placement layout effect');
  assert.equal(count(docked, /\buseCallback\(/g), 0, 'no column callback');
  assert.equal(count(hook, /\buseCallback\(/g), 3, 'three menu callbacks');
  assert.equal(count(docked, /\buseMemo\(/g), 0, 'no column memo');
  assert.equal(count(hook, /\buseMemo\(/g), 1, 'one row memo');
  assert.equal(count(docked, /\buseId\(/g), 1, 'one title id');
  assert.equal(count(hook, /\buseId\(/g), 0, 'no menu id');
  assert.equal(count(docked, /\buseSyncExternalStore\(/g), 1, 'one layout store read');
  assert.equal(count(hook, /\buseSyncExternalStore\(/g), 0, 'no menu store read');

  const hookCode = withoutComments(hook);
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
    assert.ok(!hookCode.includes(forbidden), `hook must not contain ${forbidden}`);
  }
  assert.doesNotMatch(hook, BANNED);
  assert.doesNotMatch(hook, /\bt\(/, 'hook renders no translated copy');
  assert.doesNotMatch(hook, /[\u4e00-\u9fff]/, 'hook has no hardcoded CJK copy');
});
export { BANNED, DOCKED, HOOK, between, count, hookReturn, importSet, physicalLines, withoutComments };
