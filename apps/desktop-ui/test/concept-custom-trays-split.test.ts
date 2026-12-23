// Concept named custom tray split structure (round 182).
//
// `ConceptCustomTrays.tsx` keeps the window states, refs, effects, drag
// coordination and the tray-layout writes other than the menu actions; the
// menu state, placement, dismissal, keyboard handling and menu actions live in
// `useCustomTrayMenu.ts`. The panel section and the checked panel menu render
// in display-only siblings; this suite pins that boundary, the named exports
// and the host's compatibility wrapper, the rendered DOM contract, the exact
// import sets, the no-cycle rule, display-only views, state ownership and the
// line headroom so no view grows back into the window or writes the shared
// stores directly.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

const HOST = 'domains/concept/ConceptCustomTrays.tsx';
const HOOK = 'domains/concept/useCustomTrayMenu.ts';
const PANEL = 'domains/concept/CustomTrayPanel.tsx';
const MENU = 'domains/concept/CustomTrayMenu.tsx';
const DOCKED = 'domains/concept/ConceptDockedTrays.tsx';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|\bpending\b|not implemented|\bstub\b|\bADR\b|\bcontract\b|参考实现/i;
const VIEW_NAMES = ['CustomTrayPanel', 'CustomTrayMenu'];

function physicalLines(source: string): number {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source: string): string[] {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

function count(source: string, pattern: RegExp): number {
  return (source.match(pattern) ?? []).length;
}

test('the host keeps its entry and mounts the extracted views', async () => {
  const host = await readModule(HOST);
  const hook = await readModule(HOOK);
  const panel = await readModule(PANEL);
  const menu = await readModule(MENU);

  // The public entries and the docked rail's import path stay the same.
  assert.match(host, /export function ConceptCustomTrays\(\)/);
  assert.match(host, /export function CustomTrayPanel\(/);
  assert.match(host, /function CustomTrayWindow\(/);
  const docked = await readModule(DOCKED);
  assert.match(docked, /import \{ CustomTrayPanel \} from '\.\/ConceptCustomTrays\.tsx';/);
  assert.match(docked, /<CustomTrayPanel/);

  // Every view is imported by name, rendered exactly once and no longer
  // defined inline in the host.
  assert.ok(host.includes("import { CustomTrayMenu } from './CustomTrayMenu.tsx';"));
  assert.ok(host.includes("import { CustomTrayPanelView } from './CustomTrayPanel.tsx';"));
  assert.ok(host.includes("import type { CustomTrayPanelViewProps } from './CustomTrayPanel.tsx';"));
  assert.equal(host.split('<CustomTrayPanelView\n').length - 1, 1, 'one panel view render site');
  assert.equal(host.split('<CustomTrayMenu').length - 1, 1, 'one menu render site');
  assert.equal(host.split('<CustomTrayPanel\n').length - 1, 1, 'one exported panel wrapper render site');
  assert.equal(host.split('<CustomTrayWindow').length - 1, 1, 'one tray window render site');
  assert.doesNotMatch(host, /export function CustomTrayPanelView\(/);
  assert.doesNotMatch(host, /export function CustomTrayMenu\(/);
  assert.doesNotMatch(host, /function CustomTrayPanelView\(/);
  assert.doesNotMatch(host, /function CustomTrayMenu\(/);
  assert.ok(host.includes("import { customTrayPanelMenuTrigger, useCustomTrayMenu } from './useCustomTrayMenu.ts';"));
  assert.equal(host.split('useCustomTrayMenu(').length - 1, 1, 'one menu hook call');
  assert.doesNotMatch(host, /export function useCustomTrayMenu\(/);
  assert.match(hook, /export function useCustomTrayMenu\(/);
  assert.match(panel, /export interface CustomTrayPanelViewProps \{/);
  assert.match(panel, /export function CustomTrayPanelView\(/);
  assert.match(menu, /export interface CustomTrayMenuProps \{/);
  assert.match(menu, /export function CustomTrayMenu\(/);

  // The compatibility wrapper injects the shared panel-visibility write, so
  // the docked rail's existing call site keeps the same close behavior.
  assert.match(host, /type CustomTrayPanelHostProps = Omit<CustomTrayPanelViewProps, 'onClose'>;/);
  assert.match(host, /export function CustomTrayPanel\(\{ panel, \.\.\.props \}: CustomTrayPanelHostProps\)/);
  assert.match(host, /<CustomTrayPanelView[\s\S]*?panel=\{panel\}[\s\S]*?\{\.\.\.props\}[\s\S]*?onClose=\{\(\) => setConceptTrayPanelVisible\(panel\.id, false\)\}/, 'the host supplies the panel close action');

  // The document order stays titlebar, panel body, then the menu overlay.
  const titlebar = host.indexOf('className="concept-floating-tray__titlebar"');
  const body = host.indexOf('className="concept-tray__body concept-floating-tray__body concept-custom-tray__body"');
  const menuAt = host.indexOf('<CustomTrayMenu');
  assert.ok(titlebar > 0 && body > titlebar, 'the titlebar renders before the body');
  assert.ok(body < menuAt, 'the menu renders after the panel body');

  // The host keeps the stylesheet; the views rely on it and mount none.
  assert.ok(host.includes("import './concept-custom-trays.css';"), 'the host keeps the stylesheet');
  for (const [name, source] of [['panel', panel], ['menu', menu]] as const) {
    assert.ok(!source.includes('.css'), `${name}: relies on the host stylesheet`);
    assert.doesNotMatch(source, /createPortal/, `${name}: the host owns the window`);
  }
  assert.doesNotMatch(host, /createPortal/, 'the host owns the window');
});

test('the panel view keeps the panel header, toggle, close and body contract', async () => {
  const host = await readModule(HOST);
  const panel = await readModule(PANEL);

  for (const needle of [
    'className="concept-tray__panel-head"',
    'tabIndex={-1}',
    'draggable',
    "t('concept.traywindow.panel_drag_hint')",
    'onPointerDown={event => { pointerButton.current = event.button; }}',
    'onPointerUp={clearPointerButton}',
    'onPointerCancel={clearPointerButton}',
    'onContextMenu={openPanelMenu}',
    'onDragStart={event => {',
    'pointerButton.current !== null && pointerButton.current !== 0',
    'event.preventDefault();',
    'pointerButton.current = null;',
    'onDragStart(event, panel.id)',
    'onDragOver={event => onDragOver(event, panel.id)}',
    'onDrop={event => onDrop(event, panel.id)}',
    'onDragEnd={event => onDragEnd(event, panel.id)}',
    'onKeyDown={event => onMoveKey(event, panel.id)}',
    'className="concept-tray__toggle"',
    'aria-expanded={open}',
    'aria-controls={bodyId}',
    'aria-keyshortcuts="Alt+ArrowUp Alt+ArrowDown"',
    'onClick={onToggle}',
    'className="concept-tray__panel-close"',
    "aria-label={t('concept.tray.close_panel', { name: title })}",
    "title={t('concept.tray.close_panel', { name: title })}",
    'onClick={onClose}',
    '<Body panel={panel} />',
    'id={bodyId}',
    'className="concept-tray__body"',
    'role="region"',
    'aria-label={title}',
    'data-kind={panel.kind}',
    "data-open={open ? 'true' : undefined}",
    "data-dragging={dragging ? 'true' : undefined}",
    'data-drop={dropPosition ?? undefined}',
    'concept-traymanager__drag-source',
    'concept-traymanager__drop-before',
    'concept-traymanager__drop-after',
    'const title = panel.title ?? t(panel.titleKey);',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }

  const panelMenu = panel.slice(
    panel.indexOf('function openPanelMenu('),
    panel.indexOf('function clearPointerButton('),
  );
  assert.ok(panelMenu.length > 0, 'panel menu handler exists');
  assert.match(panelMenu, /event\.preventDefault\(\)/);
  assert.match(panelMenu, /event\.stopPropagation\(\)/);
  assert.match(panelMenu, /onOpenMenu\(event\)/);
  assert.doesNotMatch(panelMenu, /onDragStart|beginConceptTrayPanelDrag|onToggle|setConceptTrayPosition|trayPanelMenuKey/);

  // The host binds every window callback and the close write explicitly.
  for (const needle of [
    'panel={panel}',
    'open={openIds.includes(panel.id)}',
    'dragging={dragId === panel.id}',
    'dropPosition={dropTarget !== null && dropTarget.id === panel.id',
    'onToggle={() => togglePanel(panel.id)}',
    'onOpenMenu={openMenu}',
    'onDragStart={beginPanelDrag}',
    'onDragOver={overPanel}',
    'onDrop={dropOnPanel}',
    'onDragEnd={endPanelDrag}',
    'onMoveKey={movePanelByKey}',
    'setConceptTrayPanelVisible(panel.id, false)',
  ]) {
    assert.ok(host.includes(needle), needle);
  }
  assert.doesNotMatch(panel, /setConceptTrayPanelVisible|setConceptTray|@tauri-apps|\binvoke\(|cad_command/);
});

test('the menu view keeps the checked rows, dock choices and Manage Trays entry', async () => {
  const host = await readModule(HOST);
  const hook = await readModule(HOOK);
  const menu = await readModule(MENU);

  for (const needle of [
    'ref={menuRef}',
    "['concept-tray__menu', 'concept-custom-tray__menu', menuPlaced === null ? 'is-unplaced' : '']",
    'role="menu"',
    'tabIndex={-1}',
    "aria-label={t('concept.traywindow.menu_named', { name: tray.name })}",
    'style={{ left: `${menuPlaced?.left ?? 0}px`, top: `${menuPlaced?.top ?? 0}px` }}',
    'onKeyDown={onKeyDown}',
    'onContextMenu={event => event.preventDefault()}',
    'className="concept-custom-tray__menu-title"',
    'role="presentation">{tray.name}',
    'role="menuitemcheckbox"',
    'aria-checked={row.checked}',
    'className="concept-tray__menu-item"',
    'onClick={() => onTogglePanel(row.id)}',
    "{row.checked ? '✓' : ''}",
    '{row.title ?? t(row.titleKey)}',
    'role="menuitem"',
    'data-dock={entry.dock ?? \'float\'}',
    "aria-current={tray.dock === entry.dock ? 'true' : undefined}",
    'concept-custom-tray__dock-item',
    "tray.dock === entry.dock ? '✓' : ''",
    'onClick={() => onSelectDock(entry.dock)}',
    't(entry.labelKey)',
    "t('concept.trays.manage')",
    'onClick={onManage}',
  ]) {
    assert.ok(menu.includes(needle), needle);
  }
  assert.equal(count(menu, /role="separator"/g), 2, 'two section separators');
  assert.equal(count(menu, /role="menuitemcheckbox"/g), 1, 'one checked panel row list');
  assert.equal(count(menu, /^\s*role="menuitem"$/gm), 2, 'dock choices and Manage Trays');
  assert.equal(count(menu, /\{ dock: 'left', labelKey: 'concept\.tray\.dock_left' \}/g), 1);
  assert.equal(count(menu, /\{ dock: 'right', labelKey: 'concept\.tray\.dock_right' \}/g), 1);
  assert.equal(count(menu, /\{ dock: null, labelKey: 'concept\.tray\.dock_float' \}/g), 1);

  // The host wires the menu state, rows and callback handlers into the view.
  for (const needle of [
    'menuRef={menuRef}',
    'tray={tray}',
    'rows={menuRows}',
    'menuPlaced={menuPlaced}',
    'onKeyDown={onMenuKeyDown}',
    'onTogglePanel={toggleMenuRow}',
    'onSelectDock={dockMenu}',
    'onManage={openManageMenu}',
  ]) {
    assert.ok(host.includes(needle), needle);
  }
  // The menu hook defines the actions that write the shared tray store.
  for (const needle of [
    'function toggleMenuRow(rowId: string): void {',
    'toggleConceptCustomTrayPanel(tray.id, rowId);',
    'function dockMenu(dock: ConceptTrayDock): void {',
    'setConceptTrayDock(tray.id, dock);',
    'function openManageMenu(): void {',
    'selectManageTraysTray(tray.id);',
    'openManageTraysDialog();',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  assert.ok(!host.includes('function toggleMenuRow('), 'the host does not define the toggle action');
  assert.ok(!host.includes('function dockMenu('), 'the host does not define the dock action');
  assert.ok(!host.includes('function openManageMenu('), 'the host does not define the manage action');

  // The menu actions keep their original order: mutate, then close, and the
  // manage entry closes the menu before selecting the tray and opening it.
  const toggle = hook.slice(hook.indexOf('function toggleMenuRow('), hook.indexOf('function dockMenu('));
  assert.ok(toggle.indexOf('toggleConceptCustomTrayPanel(tray.id, rowId);') < toggle.indexOf('closeMenu();'));
  const dock = hook.slice(hook.indexOf('function dockMenu('), hook.indexOf('function openManageMenu('));
  assert.ok(dock.indexOf('setConceptTrayDock(tray.id, dock);') < dock.indexOf('closeMenu();'));
  const manage = hook.slice(hook.indexOf('function openManageMenu('), hook.indexOf('function openManageMenu(') + 240);
  assert.ok(manage.indexOf('closeMenu();') < manage.indexOf('selectManageTraysTray(tray.id);'));
  assert.ok(manage.indexOf('selectManageTraysTray(tray.id);') < manage.indexOf('openManageTraysDialog();'));

  assert.doesNotMatch(menu, /setConceptTray|toggleConceptCustomTrayPanel|selectManageTraysTray|openManageTraysDialog|@tauri-apps|\binvoke\(|cad_command|localStorage/);
});

test('the views import only their display boundary and have no cycle back', async () => {
  const host = await readModule(HOST);
  const hook = await readModule(HOOK);
  const panel = await readModule(PANEL);
  const menu = await readModule(MENU);

  assert.deepEqual(importSet(panel), [
    '../../context.ts',
    '../../icons.tsx',
    '../ui/slots.ts',
    '../ui/tray-body.tsx',
    './tray-layout.ts',
    'react',
  ]);
  assert.deepEqual(importSet(menu), [
    '../../context.ts',
    './tray-layout.ts',
    './tray-menu.ts',
    'react',
  ]);

  for (const [name, source] of [['panel', panel], ['menu', menu]] as const) {
    for (const match of source.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
      assert.match(match[1], /\.(ts|tsx)$/, `${name}: explicit ${match[1]}`);
    }
    assert.doesNotMatch(source, /^import ['"]/m, `${name}: no side-effect import`);
  }

  // Type-only imports stay type-only.
  assert.ok(panel.includes("import { useId, useRef } from 'react';"));
  assert.ok(panel.includes("import type { DragEvent, KeyboardEvent, MouseEvent } from 'react';"));
  assert.ok(panel.includes("import { useI18n } from '../../context.ts';"));
  assert.ok(panel.includes("import { Icon } from '../../icons.tsx';"));
  assert.ok(panel.includes("import type { TrayPanel } from '../ui/slots.ts';"));
  assert.ok(panel.includes("import { Body } from '../ui/tray-body.tsx';"));
  assert.ok(panel.includes("import type { ConceptTrayDropPosition } from './tray-layout.ts';"));
  assert.ok(menu.includes("import type { KeyboardEvent, RefObject } from 'react';"));
  assert.ok(menu.includes("import { useI18n } from '../../context.ts';"));
  assert.ok(menu.includes("import type { ConceptTray, ConceptTrayDock } from './tray-layout.ts';"));
  assert.ok(menu.includes("import type { ConceptCustomTrayMenuRow } from './tray-menu.ts';"));

  // No view imports the host or the sibling view.
  for (const [name, source] of [['panel', panel], ['menu', menu]] as const) {
    const code = source.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');
    assert.ok(!code.includes('ConceptCustomTrays.tsx'), `${name}: no host import`);
    assert.ok(!code.includes('./CustomTrayPanel.tsx'), `${name}: no panel cycle`);
    assert.ok(!code.includes('./CustomTrayMenu.tsx'), `${name}: no menu cycle`);
    assert.ok(!code.includes('./useCustomTrayMenu.ts'), `${name}: no menu hook cycle`);
  }

  // No helper, store or sibling module imports a view or the menu hook back.
  for (const file of [
    'domains/concept/tray-layout.ts',
    'domains/concept/tray-menu.ts',
    'domains/concept/tray-panel-menu.ts',
    'domains/concept/tray-drag.ts',
    'domains/concept/tray-storage.ts',
    'domains/concept/tray-names.ts',
    'domains/concept/floating-panels.ts',
  ]) {
    const source = await readModule(file);
    for (const view of VIEW_NAMES) {
      assert.ok(!source.includes(`./${view}.tsx`), `${file}: no cycle to ${view}`);
    }
    assert.ok(!source.includes('./useCustomTrayMenu.ts'), `${file}: no cycle to the menu hook`);
  }

  // The host imports both views by name and the menu hook that owns the menu.
  assert.match(host, /import \{ CustomTrayMenu \} from '\.\/CustomTrayMenu\.tsx';/);
  assert.match(host, /import \{ CustomTrayPanelView \} from '\.\/CustomTrayPanel\.tsx';/);
  assert.match(host, /import type \{ CustomTrayPanelViewProps \} from '\.\/CustomTrayPanel\.tsx';/);
  assert.ok(host.includes("import { customTrayPanelMenuTrigger, useCustomTrayMenu } from './useCustomTrayMenu.ts';"));
  const hookCode = hook.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');
  assert.ok(!hookCode.includes('ConceptCustomTrays.tsx'), 'menu hook: no host import');
  assert.ok(!hookCode.includes('./CustomTrayPanel.tsx'), 'menu hook: no panel import');
  assert.ok(!hookCode.includes('./CustomTrayMenu.tsx'), 'menu hook: no menu view import');
});

test('the views are display-only and the host and menu hook keep every state owner and handler', async () => {
  const host = await readModule(HOST);
  const hook = await readModule(HOOK);
  const panel = await readModule(PANEL);
  const menu = await readModule(MENU);

  // The panel keeps only its local pointer-button ref and id generation; the
  // menu has no local hooks beyond the translator.
  assert.equal(count(panel, /\buseState(?:<|\()/g), 0, 'panel: no state');
  assert.equal(count(panel, /\buseEffect\(/g), 0, 'panel: no effects');
  assert.equal(count(panel, /\buseLayoutEffect\(/g), 0, 'panel: no layout effects');
  assert.equal(count(panel, /\buseMemo\(/g), 0, 'panel: no memo');
  assert.equal(count(panel, /\buseCallback\(/g), 0, 'panel: no callback');
  assert.equal(count(panel, /\buseSyncExternalStore\(/g), 0, 'panel: no store read');
  assert.equal(count(panel, /\buseRef(?:<|\()/g), 1, 'panel: only the local pointer-button guard');
  assert.equal(count(panel, /\buseId\(/g), 1, 'panel: only the body id');
  assert.equal(count(menu, /\buse(?:State|Effect|LayoutEffect|Memo|Callback|Ref|Id|SyncExternalStore|Reducer)(?:<|\()/g), 0, 'menu: no hooks');

  for (const [name, source] of [['panel', panel], ['menu', menu]] as const) {
    const code = source.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');
    for (const forbidden of [
      'useShell', 'useSyncExternalStore', 'invoke(', 'cad_command', 'cad_set_',
      'localStorage', 'sessionStorage', 'createPortal', 'addEventListener',
      'document.', 'setOpenIds', 'setDragId', 'setDropTarget',
      'setMenu', 'setMenuPlaced', 'setSize', 'setViewport',
      'setConceptTrayVisible', 'setConceptTrayDock', 'setConceptTrayPanel',
      'setConceptTrayPanelVisible', 'setConceptTrayPosition', 'raiseConceptTray',
      'subscribeConceptTrayLayout', 'conceptTrayLayoutSnapshot',
      'conceptCustomTrayMenuRows', 'toggleConceptCustomTrayPanel',
      'moveConceptPanelBetweenTrays', 'reorderConceptCustomTrayPanel',
      'placeContextMenu', 'trayPanelMenuKey', 'trayPanelMenuAnchor',
    ]) {
      assert.ok(!code.includes(forbidden), `${name} must not contain ${forbidden}`);
    }
    assert.doesNotMatch(code, /(?<![A-Za-z])window\./, `${name} must not contain window.`);
  }

  // The window keeps its own state, refs and handlers outside the menu.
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
    '} = useCustomTrayMenu({ tray });',
    'const layout = useSyncExternalStore(',
    'setConceptTrayPosition(tray.id, next);',
    'raiseConceptTray(tray.id)',
    'setConceptTrayVisible(tray.id, false)',
    'beginConceptTrayPanelDrag(id, tray.id);',
    'reorderConceptCustomTrayPanel(tray.id, active, targetId, position);',
    'moveConceptCustomTrayPanel(tray.id, id, event.key === \'ArrowUp\' ? -1 : 1);',
  ]) {
    assert.ok(host.includes(needle), needle);
  }

  // The menu hook keeps the menu state, refs, memo, callbacks, effects and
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
    'function openMenuByKey(event: ReactKeyboardEvent<HTMLElement>, trigger: HTMLElement): void {',
    'function onTitleKeyDown(event: ReactKeyboardEvent<HTMLElement>): void {',
    'function onMenuKeyDown(event: ReactKeyboardEvent<HTMLDivElement>): void {',
    'function toggleMenuRow(rowId: string): void {',
    'function dockMenu(dock: ConceptTrayDock): void {',
    'function openManageMenu(): void {',
    'placeContextMenu({',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }

  // The window keeps no menu state, ref, memo, effect or action of its own.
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
    assert.ok(!host.includes(needle), `host must not keep ${needle}`);
  }

  // The split preserves the exact hook inventory of the single-file component
  // across the window, the menu hook and both display views.
  const total = (regex: RegExp): number =>
    [host, hook, panel, menu].reduce((sum, source) => sum + count(source, regex), 0);
  assert.equal(total(/\buseState(?:<|\()/g), 7, 'the seven window states');
  assert.equal(total(/\buseRef(?:<|\()/g), 5, 'four window refs and the panel pointer-button guard');
  assert.equal(total(/\buseEffect\(/g), 3, 'the three window effects');
  assert.equal(total(/\buseLayoutEffect\(/g), 2, 'size and menu placement effects');
  assert.equal(total(/\buseCallback\(/g), 2, 'the mouse and close menu callbacks');
  assert.equal(total(/\buseMemo\(/g), 1, 'the menu row memo');
  assert.equal(total(/\buseId\(/g), 2, 'title and body ids');
  assert.equal(total(/\buseSyncExternalStore\(/g), 1, 'the tray layout store read');
  assert.equal(count(host, /\buseState(?:<|\()/g), 5, 'the window owns five states');
  assert.equal(count(hook, /\buseState(?:<|\()/g), 2, 'the menu hook owns two states');
  assert.equal(count(host, /\buseRef(?:<|\()/g), 2, 'the window owns two refs');
  assert.equal(count(hook, /\buseRef(?:<|\()/g), 2, 'the menu hook owns two refs');
  assert.equal(count(host, /\buseEffect\(/g), 2, 'the window owns two effects');
  assert.equal(count(hook, /\buseEffect\(/g), 1, 'the menu hook owns one effect');
  assert.equal(count(host, /\buseLayoutEffect\(/g), 1, 'the window owns the size effect');
  assert.equal(count(hook, /\buseLayoutEffect\(/g), 1, 'the menu hook owns the placement effect');
  assert.equal(count(host, /\buseCallback\(/g), 0, 'the window owns no menu callback');
  assert.equal(count(hook, /\buseCallback\(/g), 2, 'the menu hook owns the mouse and close callbacks');
  assert.equal(count(host, /\buseMemo\(/g), 0, 'the window owns no memo');
  assert.equal(count(hook, /\buseMemo\(/g), 1, 'the menu hook owns the row memo');
  assert.equal(count(host, /\buseId\(/g), 1, 'the window owns the title id');
  assert.equal(count(hook, /\buseId\(/g), 0, 'the menu hook owns no id');
  assert.equal(count(host, /\buseSyncExternalStore\(/g), 1, 'the host owns the store read');
  assert.equal(count(hook, /\buseSyncExternalStore\(/g), 0, 'the menu hook owns no store read');
});

test('the split files stay within the line budget and carry no brand or development wording', async () => {
  const host = await readModule(HOST);
  const hook = await readModule(HOOK);
  const panel = await readModule(PANEL);
  const menu = await readModule(MENU);

  const hostLines = physicalLines(host);
  assert.ok(hostLines >= 380 && hostLines <= 460, `ConceptCustomTrays.tsx is ${hostLines} lines`);
  for (const [name, source] of [['useCustomTrayMenu.ts', hook], ['CustomTrayPanel.tsx', panel], ['CustomTrayMenu.tsx', menu]] as const) {
    const lines = physicalLines(source);
    assert.ok(lines > 0 && lines <= 1000, `${name} is ${lines} lines`);
  }

  const sources = [
    ['ConceptCustomTrays.tsx', host],
    ['useCustomTrayMenu.ts', hook],
    ['CustomTrayPanel.tsx', panel],
    ['CustomTrayMenu.tsx', menu],
  ] as const;
  for (const [name, source] of sources) {
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(source, BANNED, `${name}: no brand or development wording`);
  }

  // Every literal copy key the four modules render exists in both catalogs.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = new Set<string>();
  for (const [, source] of sources) {
    for (const match of source.matchAll(/\bt\('([^']+)'/g)) keys.add(match[1]);
  }
  for (const key of [
    'concept.traywindow.drag_hint',
    'concept.traywindow.close',
    'concept.traywindow.panel_drag_hint',
    'concept.tray.close_panel',
    'concept.traywindow.menu_named',
    'concept.trays.manage',
    'concept.trays.empty',
  ]) {
    assert.ok(keys.has(key), `the split keeps t('${key}')`);
  }
  for (const key of keys) {
    assert.ok(
      key.startsWith('concept.trays.') || key.startsWith('concept.tray.') || key.startsWith('concept.traywindow.'),
      key,
    );
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }

  // The dock choice label keys also exist in both catalogs.
  const dockKeys = [...new Set([...menu.matchAll(/labelKey: '([^']+)'/g)].map(match => match[1]))].sort();
  assert.deepEqual(dockKeys, [
    'concept.tray.dock_float',
    'concept.tray.dock_left',
    'concept.tray.dock_right',
  ]);
  for (const key of dockKeys) {
    assert.ok((zh[key] ?? '').trim().length > 0, `zh-CN ${key}`);
    assert.ok((en[key] ?? '').trim().length > 0, `en ${key}`);
  }
});
