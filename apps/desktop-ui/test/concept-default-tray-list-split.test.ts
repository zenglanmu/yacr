// Default Tray panel-list and shell display split structure (round 186).
//
// `ConceptTray.tsx` keeps the panel state owners, the focus request, the
// drag/drop dispatch and every store action; the menu open/close/placement/
// dismissal/keyboard moved to `useDefaultTrayMenu.ts` (round 188). The visible
// panel list and the docked/floating shells live in display-only siblings that
// only receive props and callbacks.
// This suite pins the named exports, the render chain, the exact import sets,
// the no-cycle boundary, the state ownership, the DOM/aria/wiring contract and
// the line headroom so the moved markup cannot drift back into the body.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

const TRAY = 'domains/concept/ConceptTray.tsx';
const HOOK = 'domains/concept/useDefaultTrayMenu.ts';
const LIST = 'domains/concept/DefaultTrayPanelList.tsx';
const SHELL = 'domains/concept/DefaultTrayShell.tsx';
const PANEL = 'domains/concept/ConceptTrayPanel.tsx';
const MENU = 'domains/concept/ConceptTrayMenu.tsx';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|\bpending\b|not implemented|\bstub\b|\bADR\b|\bcontract\b|参考实现/i;

function physicalLines(source: string): number {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source: string): string[] {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

test('the panel list and shell are named display siblings rendered by the tray', async () => {
  const tray = await readModule(TRAY);
  const list = await readModule(LIST);
  const shell = await readModule(SHELL);
  const hook = await readModule(HOOK);

  assert.match(list, /export function DefaultTrayPanelList\(/);
  assert.ok(list.includes('export interface DefaultTrayPanelListProps {'));
  assert.match(shell, /export function DefaultTrayShell\(/);
  assert.ok(shell.includes('export interface DefaultTrayShellProps {'));
  assert.ok(shell.includes('export interface MenuAnchor {'));
  assert.match(hook, /export function useDefaultTrayMenu\(/);

  // The body imports and renders only the shell; the list and menu are its children.
  assert.ok(tray.includes("import { DefaultTrayShell } from './DefaultTrayShell.tsx';"));
  assert.ok(hook.includes("import type { MenuAnchor } from './DefaultTrayShell.tsx';"));
  assert.ok(tray.includes("import { panelMenuTrigger, useDefaultTrayMenu } from './useDefaultTrayMenu.ts';"));
  assert.equal(tray.split('<DefaultTrayShell').length - 1, 1, 'one shell render site');
  assert.equal((tray.match(/<ConceptTrayPanel\b|<ConceptTrayMenu\b/g) ?? []).length, 0, 'the moved markup stays out of the body');
  assert.ok(!tray.includes("from './ConceptTrayPanel.tsx'"), 'the body no longer imports the panel section');
  assert.ok(!tray.includes("from './ConceptTrayMenu.tsx'"), 'the body no longer imports the menu');
  assert.ok(shell.includes("import { DefaultTrayPanelList } from './DefaultTrayPanelList.tsx';"));
  assert.ok(shell.includes("import { ConceptTrayMenu } from './ConceptTrayMenu.tsx';"));
  assert.equal(shell.split('<DefaultTrayPanelList').length - 1, 1, 'one list render site in the shell');
  assert.equal(shell.split('<ConceptTrayMenu').length - 1, 1, 'one menu render site in the shell');
  assert.ok(shell.indexOf('<DefaultTrayPanelList') < shell.indexOf('<ConceptTrayMenu'), 'the panel list renders before the menu');
  assert.ok(list.includes("import { ConceptTrayPanel } from './ConceptTrayPanel.tsx';"));
  assert.equal(list.split('<ConceptTrayPanel').length - 1, 1, 'one panel render site in the list');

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
});

test('the panel list keeps the exact container and panel wiring from explicit props', async () => {
  const list = await readModule(LIST);
  const shell = await readModule(SHELL);

  for (const needle of [
    'readonly panels: readonly TrayPanel[];',
    'readonly openIds: readonly string[];',
    'readonly order: readonly string[];',
    'readonly dragId: string | null;',
    'readonly dropTarget: { readonly id: string; readonly position: ConceptTrayDropPosition } | null;',
    'readonly register: (id: string, node: HTMLElement | null) => void;',
    'readonly onToggle: (id: string) => void;',
    'readonly onOpenMenu: (event: MouseEvent<HTMLElement>) => void;',
    'readonly onClosePanel: (id: string) => void;',
    'readonly onListDragOver: (event: DragEvent<HTMLDivElement>) => void;',
    'readonly onListDrop: (event: DragEvent<HTMLDivElement>) => void;',
    'className="concept-tray__panels"',
    'onDragOver={onListDragOver}',
    'onDrop={onListDrop}',
    '{panels.map(panel => (',
    'key={panel.id}',
    'panel={panel}',
    'open={openIds.includes(panel.id)}',
    'register={register}',
    'onToggle={onToggle}',
    'onOpenMenu={onOpenMenu}',
    'onClosePanel={onClosePanel}',
    'draggable={order.includes(panel.id)}',
    'dragging={dragId === panel.id}',
    'dropPosition={dropTarget !== null && dropTarget.id === panel.id && dragId !== panel.id',
    'onDragStart={onDragStart}',
    'onDragOver={onDragOver}',
    'onDrop={onDrop}',
    'onDragEnd={onDragEnd}',
    'onDrag={onDrag}',
    'onMoveKey={onMoveKey}',
  ]) {
    assert.ok(list.includes(needle), needle);
  }
  assert.ok(list.indexOf('<div') < list.indexOf('{panels.map(panel => ('), 'the list container wraps the mapped panels');
  assert.ok(list.indexOf('onDragStart={onDragStart}') < list.indexOf('onDrag={onDrag}'));
  assert.ok(list.indexOf('onDrag={onDrag}') < list.indexOf('onMoveKey={onMoveKey}'));

  for (const needle of [
    'register={register}',
    'onToggle={onToggle}',
    'onOpenMenu={onOpenMenu}',
    'onClosePanel={onClosePanel}',
    'onDragStart={onDragStart}',
    'onDragOver={onDragOver}',
    'onDrop={onDrop}',
    'onDragEnd={onDragEnd}',
    'onDrag={onDrag}',
    'onMoveKey={onMoveKey}',
    'onListDragOver={onListDragOver}',
    'onListDrop={onListDrop}',
    'order={order}',
    'dragId={dragId}',
    'dropTarget={dropTarget}',
    'openIds={openIds}',
    'panels={panels}',
  ]) {
    assert.ok(shell.includes(needle), needle);
  }
});

test('the shell keeps the floating dialog and docked aside DOM, aria and order', async () => {
  const shell = await readModule(SHELL);

  for (const needle of [
    "readonly floating: boolean;",
    "readonly side: 'left' | 'right';",
    'readonly titleId: string;',
    'readonly trayRef: RefObject<HTMLElement | null>;',
    'readonly floatingPosition: { readonly x: number; readonly y: number } | null;',
    'readonly menu: MenuAnchor | null;',
    'readonly menuRef: RefObject<HTMLDivElement | null>;',
    'readonly menuPlaced: { readonly left: number; readonly top: number } | null;',
    'readonly menuRows: readonly ConceptTrayMenuRow[];',
    'readonly defaultDock: ConceptDefaultTrayDock;',
    'if (floating) {',
    'className="concept-tray--default concept-floating-tray concept-floating-tray--default"',
    'data-default-tray="floating"',
    'role="dialog"',
    'aria-modal="false"',
    'aria-labelledby={titleId}',
    'tabIndex={-1}',
    'style={{ left: `${floatingPosition?.x ?? 0}px`, top: `${floatingPosition?.y ?? 0}px` }}',
    'onKeyDown={onFloatingKeyDown}',
    'className="concept-floating-tray__titlebar"',
    'onPointerDown={onTitlePointerDown}',
    'onPointerMove={onTitlePointerMove}',
    'onPointerUp={onTitlePointerEnd}',
    'onPointerCancel={onTitlePointerEnd}',
    'onContextMenu={onOpenMenu}',
    'onDoubleClick={onTitleDoubleClick}',
    'className="concept-floating-tray__title"',
    "t('concept.tray.title')",
    'className="concept-floating-tray__dock"',
    "t('concept.tray.dock_default')",
    '<Icon name="pin" size={12} />',
    'onClick={dockFloatingDefaultTray}',
    'className="concept-floating-tray__close"',
    "t('concept.tray.hide_default')",
    '<Icon name="close" size={11} />',
    'onClick={closeFloatingDefaultTray}',
    "className={['concept-tray', 'concept-tray--default', side === 'left' ? 'concept-tray--left' : ''].filter(Boolean).join(' ')}",
    'aria-label={t(\'concept.tray.title\')}',
    'className="concept-tray__head" onContextMenu={onOpenMenu}',
    'className="concept-tray__title"',
    'className="concept-tray__hide"',
    "t('domain.tray_hide')",
    '<Icon name="close" size={13} />',
    'onClick={toggleTray}',
    '{panelList}',
    '{menuNode}',
  ]) {
    assert.ok(shell.includes(needle), needle);
  }
  const floatingSection = shell.indexOf('if (floating) {');
  const dockedAside = shell.indexOf('<aside');
  assert.ok(floatingSection > 0 && floatingSection < dockedAside, 'the floating variant comes first');
  const panelListNode = shell.indexOf('const panelList = (');
  const menuNode = shell.indexOf('const menuNode = menu !== null ? (');
  assert.ok(panelListNode > 0 && panelListNode < menuNode, 'the panel list node precedes the menu node');
  assert.ok(shell.indexOf('{panelList}') < shell.indexOf('{menuNode}'), 'the panel list renders before the menu');
  assert.match(shell, /const DEFAULT_DOCK_ROWS: readonly ConceptTrayMenuDockRow\[\] = \[/);
  assert.equal((shell.match(/role="dialog"/g) ?? []).length, 1);
  assert.equal((shell.match(/<aside\b/g) ?? []).length, 1);
  assert.equal((shell.match(/<section\b/g) ?? []).length, 1);
});

test('the new display siblings import only their display boundary and nothing cycles', async () => {
  const tray = await readModule(TRAY);
  const hook = await readModule(HOOK);
  const list = await readModule(LIST);
  const shell = await readModule(SHELL);

  assert.deepEqual(importSet(list), [
    '../ui/slots.ts',
    './ConceptTrayPanel.tsx',
    './tray-layout.ts',
    'react',
  ]);
  assert.deepEqual(importSet(shell), [
    '../../context.ts',
    '../../icons.tsx',
    '../ui/slots.ts',
    './ConceptTrayMenu.tsx',
    './DefaultTrayPanelList.tsx',
    './tray-layout.ts',
    'react',
  ]);
  assert.deepEqual(importSet(tray), [
    '../store.ts',
    '../ui/slots.ts',
    './DefaultTrayShell.tsx',
    './floating-panels.ts',
    './tray-drag.ts',
    './tray-layout.ts',
    './useDefaultTrayMenu.ts',
    'react',
  ]);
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
  for (const [name, source] of [['list', list], ['shell', shell], ['hook', hook]]) {
    for (const match of source.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
      assert.match(match[1], /\.(ts|tsx)$/, `${name}: explicit ${match[1]}`);
    }
    assert.doesNotMatch(source, /^import ['"]/m, `${name}: no side-effect import`);
  }
  for (const match of tray.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
    assert.match(match[1], /\.(ts|tsx|css)$/, `tray: explicit ${match[1]}`);
  }
  for (const [name, source] of [['list', list], ['shell', shell], ['hook', hook]]) {
    assert.doesNotMatch(source, /\.css['"]/, `${name}: no stylesheet import`);
  }
  assert.ok(tray.includes("import './concept-tray-drag.css';"));
  assert.ok(tray.includes("import './concept-default-tray.css';"));
  assert.match(list, /^import type \{ DragEvent, KeyboardEvent, MouseEvent \} from 'react';$/m);
  assert.match(shell, /^import type \{ DragEvent, KeyboardEvent, MouseEvent, PointerEvent, RefObject \} from 'react';$/m);
  assert.match(shell, /^import type \{ ConceptTrayMenuDockRow \} from '\.\/ConceptTrayMenu\.tsx';$/m);
  assert.match(shell, /^import type \{ ConceptDefaultTrayDock, ConceptTrayDropPosition, ConceptTrayMenuRow \} from '\.\/tray-layout\.ts';$/m);
  assert.match(hook, /^import type \{ KeyboardEvent as ReactKeyboardEvent, MouseEvent as ReactMouseEvent, RefObject \} from 'react';$/m);
  assert.match(hook, /^import type \{ TrayPanel \} from '\.\.\/ui\/slots\.ts';$/m);
  assert.match(hook, /^import type \{ MenuAnchor \} from '\.\/DefaultTrayShell\.tsx';$/m);
  assert.match(hook, /^import type \{\n  ConceptDefaultTrayDock,\n  ConceptTrayLayoutSnapshot,\n  ConceptTrayMenuRow,\n\} from '\.\/tray-layout\.ts';$/m);

  // No display sibling imports the body and nothing cycles back through the shell.
  assert.doesNotMatch(list, /from ['"][^'"]*ConceptTray\.tsx['"]/);
  assert.doesNotMatch(shell, /from ['"][^'"]*ConceptTray\.tsx['"]/);
  assert.doesNotMatch(hook, /from ['"][^'"]*ConceptTray\.tsx['"]/);
  assert.doesNotMatch(list, /from ['"][^'"]*DefaultTrayShell\.tsx['"]/);
  assert.doesNotMatch(list, /ConceptTrayMenu/);
  assert.doesNotMatch(shell, /from ['"][^'"]*ConceptTrayPanel\.tsx['"]/);
  assert.doesNotMatch(shell, /from ['"][^'"]*DefaultTrayShell\.tsx['"]/);
  assert.doesNotMatch(hook, /from ['"][^'"]*(ConceptTrayPanel|ConceptTrayMenu|DefaultTrayPanelList)\.tsx['"]/);
  assert.doesNotMatch(tray, /from ['"][^'"]*(DefaultTrayPanelList|ConceptTrayPanel|ConceptTrayMenu)\.tsx['"]/);
});

test('the new display siblings own no state, effects, refs, shell, IPC or storage', async () => {
  const tray = await readModule(TRAY);
  const hook = await readModule(HOOK);
  const list = await readModule(LIST);
  const shell = await readModule(SHELL);

  for (const [name, source] of [['list', list], ['shell', shell]]) {
    for (const forbidden of [
      'useState', 'useRef', 'useEffect', 'useLayoutEffect', 'useMemo', 'useCallback',
      'useReducer', 'useSyncExternalStore',
      'useShell', 'shell.', 'invoke(', 'runCommand', 'submitCommand', 'cad_command',
      'cad_set_', 'localStorage', 'sessionStorage',
      'addEventListener', 'window.', 'document.', 'createPortal',
      'hideConceptTrayPanel(', 'toggleConceptTrayPanel(', 'setConceptDefaultTrayDock(',
      'setConceptTrayPanelVisible(', 'setConceptTrayPosition(', 'setTrayHidden(',
      'openManageTraysDialog(', 'clearFocusedTrayPanel(',
      'beginConceptTrayPanelDrag(', 'floatConceptTrayPanel(', 'reorderConceptTrayPanel(',
      'moveConceptPanelBetweenTrays(', 'conceptTrayDraggedPanel(',
      'activeConceptTrayPanelDrag(', 'raiseConceptTrayFloatingPanel(',
      'consumeConceptTrayPanelDropHandled(', 'markConceptTrayPanelDropHandled(',
      'makeConceptTrayFromPanel(',
    ]) {
      assert.ok(!source.includes(forbidden), `${name} must not contain ${forbidden}`);
    }
  }
  assert.equal((list.match(/\buse[A-Z][A-Za-z]*\(/g) ?? []).length, 0, 'the list only forwards props');
  assert.equal((shell.match(/\buseI18n\(/g) ?? []).length, 1, 'the shell only looks up its labels');
  assert.equal((shell.match(/\buse[A-Z][A-Za-z0-9]*\(/g) ?? []).length, 1, 'no other hooks in the shell');

  // Every drag/floating/panel transition stays in the tray body; the menu
  // actions moved with the menu state into the hook.
  for (const needle of [
    'hideConceptTrayPanel(id)',
    'reorderConceptTrayPanel(dragId, id, position)',
    'floatConceptTrayPanel(id, { x, y })',
    'moveConceptTrayPanel(id, event.key === \'ArrowUp\' ? -1 : 1)',
    'raiseConceptTrayFloatingPanel(panel.id)',
    'setConceptTrayPanelVisible(panel.id, true)',
    'clearFocusedTrayPanel()',
    'dockConceptDefaultTray(\'right\')',
    'setConceptDefaultTrayPosition(next)',
    'setTrayHidden(true)',
    'beginConceptTrayPanelDrag(id)',
    'endConceptTrayPanelDrag()',
    'consumeConceptTrayPanelDropHandled()',
    'markConceptTrayPanelDropHandled()',
    'moveConceptPanelBetweenTrays(crossId, CONCEPT_DEFAULT_TRAY_ID)',
    'activeConceptTrayPanelDrag()',
    'conceptTrayDraggedPanel(event)',
  ]) {
    assert.ok(tray.includes(needle), needle);
  }
  for (const needle of [
    'toggleConceptTrayPanel(id)',
    'setConceptDefaultTrayDock(dock)',
    'openManageTraysDialog()',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
});

test('every remaining shared state owner, callback and shell wiring stays in the tray body', async () => {
  const tray = await readModule(TRAY);
  const hook = await readModule(HOOK);
  const list = await readModule(LIST);
  const shell = await readModule(SHELL);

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
    'function overPanelList(event: React.DragEvent<HTMLDivElement>): void {',
    'function dropOnPanelList(event: React.DragEvent<HTMLDivElement>): void {',
    'function hidePanel(id: string): void {',
    'function onFloatingKeyDown(event: React.KeyboardEvent<HTMLElement>): void {',
    'function onTitlePointerDown(event: React.PointerEvent<HTMLElement>): void {',
    'function onTitlePointerMove(event: React.PointerEvent<HTMLElement>): void {',
    'function onTitlePointerEnd(event: React.PointerEvent<HTMLElement>): void {',
    'function onTitleDoubleClick(event: React.MouseEvent<HTMLElement>): void {',
  ]) {
    assert.ok(tray.includes(needle), needle);
  }
  // The panel-visibility menu state, rows and menu actions moved to the hook.
  for (const needle of [
    'const [menu, setMenu] = useState<MenuAnchor | null>(null);',
    'const [menuPlaced, setMenuPlaced] = useState<{ readonly left: number; readonly top: number } | null>(null);',
    'const menuRef = useRef<HTMLDivElement | null>(null);',
    'const menuTriggerRef = useRef<HTMLElement | null>(null);',
    'const menuRows = useMemo(',
    'const onMenuKeyDown = (event: ReactKeyboardEvent<HTMLDivElement>) => {',
    'function panelMenuTrigger(',
    'function toggleMenuPanel(id: string): void {',
    'function chooseMenuDock(dock: ConceptDefaultTrayDock): void {',
    'function openManageFromMenu(): void {',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  assert.equal((tray.match(/\buseState(?:<|\()/g) ?? []).length, 5, 'five state components stay in the body');
  assert.equal((tray.match(/\buseRef(?:<|\()/g) ?? []).length, 6, 'six refs stay in the body');
  assert.equal((tray.match(/\buseEffect\(/g) ?? []).length, 4, 'four effects stay in the body');
  assert.equal((tray.match(/\buseLayoutEffect\(/g) ?? []).length, 1, 'the floating measure layout effect stays in the body');
  assert.equal((tray.match(/\buseMemo\(/g) ?? []).length, 1, 'the visible panel list memo stays in the body');
  assert.equal((tray.match(/\buseCallback\(/g) ?? []).length, 8, 'eight callbacks stay in the body');
  assert.equal((tray.match(/\buseSyncExternalStore\(/g) ?? []).length, 1, 'the shared layout store');
  assert.equal((hook.match(/\buseState(?:<|\()/g) ?? []).length, 2, 'two menu states live in the hook');
  assert.equal((hook.match(/\buseRef(?:<|\()/g) ?? []).length, 2, 'two menu refs live in the hook');
  assert.equal((hook.match(/\buseEffect\(/g) ?? []).length, 1, 'one dismissal effect lives in the hook');
  assert.equal((hook.match(/\buseLayoutEffect\(/g) ?? []).length, 1, 'one placement layout effect lives in the hook');
  assert.equal((hook.match(/\buseMemo\(/g) ?? []).length, 1, 'one menu rows memo lives in the hook');
  assert.equal((hook.match(/\buseCallback\(/g) ?? []).length, 3, 'three menu callbacks live in the hook');
  assert.equal((hook.match(/\buseSyncExternalStore\(/g) ?? []).length, 0, 'the hook does not subscribe to the store');
  for (const [name, source] of [['list', list], ['shell', shell]]) {
    assert.equal((source.match(/\buseState(?:<|\()/g) ?? []).length, 0, `${name}: no state`);
    assert.equal((source.match(/\buseEffect\(/g) ?? []).length, 0, `${name}: no effects`);
    assert.equal((source.match(/\buseLayoutEffect\(/g) ?? []).length, 0, `${name}: no layout effects`);
    assert.equal((source.match(/\buseRef\b/g) ?? []).length, 0, `${name}: no refs`);
    assert.equal((source.match(/\buseMemo\(/g) ?? []).length, 0, `${name}: no memos`);
    assert.equal((source.match(/\buseCallback\(/g) ?? []).length, 0, `${name}: no callbacks`);
    assert.equal((source.match(/\buseSyncExternalStore\(/g) ?? []).length, 0, `${name}: no external store`);
  }
  for (const needle of [
    'floating={floating}',
    'side={side}',
    'titleId={titleId}',
    'trayRef={trayRef}',
    'floatingPosition={floatingPosition}',
    'panels={visible}',
    'openIds={openIds}',
    'order={layout.order}',
    'dragId={dragId}',
    'dropTarget={dropTarget}',
    'register={registerSection}',
    'onToggle={togglePanel}',
    'onOpenMenu={openMenu}',
    'onClosePanel={hidePanel}',
    'onDragStart={beginDrag}',
    'onDragOver={overPanel}',
    'onDrop={dropOnPanel}',
    'onDragEnd={endDrag}',
    'onDrag={trackDrag}',
    'onMoveKey={moveByKey}',
    'onListDragOver={overPanelList}',
    'onListDrop={dropOnPanelList}',
    'menu={menu}',
    'menuRef={menuRef}',
    'menuPlaced={menuPlaced}',
    'menuRows={menuRows}',
    'defaultDock={layout.defaultDock}',
    'onMenuKeyDown={onMenuKeyDown}',
    'toggleMenuPanel={toggleMenuPanel}',
    'chooseMenuDock={chooseMenuDock}',
    'openManageFromMenu={openManageFromMenu}',
    'onFloatingKeyDown={onFloatingKeyDown}',
    'onTitlePointerDown={onTitlePointerDown}',
    'onTitlePointerMove={onTitlePointerMove}',
    'onTitlePointerEnd={onTitlePointerEnd}',
    'onTitleDoubleClick={onTitleDoubleClick}',
    'dockFloatingDefaultTray={dockFloatingDefaultTray}',
    'closeFloatingDefaultTray={closeFloatingDefaultTray}',
    'toggleTray={toggleTray}',
  ]) {
    assert.ok(tray.includes(needle), needle);
  }
  assert.ok(!tray.includes('const panelList = ('), 'the panel list markup moved out of the body');
  assert.ok(!tray.includes('const menuNode = menu !== null ? ('), 'the menu markup moved out of the body');
  assert.ok(!tray.includes('DEFAULT_DOCK_ROWS'), 'the dock-row model moved with the shell');
});

test('the split files stay within the line budget and carry no brand or development wording', async () => {
  const tray = await readModule(TRAY);
  const hook = await readModule(HOOK);
  const list = await readModule(LIST);
  const shell = await readModule(SHELL);
  const panel = await readModule(PANEL);
  const menu = await readModule(MENU);

  const trayLines = physicalLines(tray);
  const hookLines = physicalLines(hook);
  const listLines = physicalLines(list);
  const shellLines = physicalLines(shell);
  assert.ok(trayLines >= 420 && trayLines <= 500, `ConceptTray.tsx is ${trayLines} lines`);
  assert.ok(hookLines >= 150 && hookLines <= 260, `useDefaultTrayMenu.ts is ${hookLines} lines`);
  assert.ok(listLines >= 60 && listLines <= 120, `DefaultTrayPanelList.tsx is ${listLines} lines`);
  assert.ok(shellLines >= 150 && shellLines <= 260, `DefaultTrayShell.tsx is ${shellLines} lines`);
  assert.ok(trayLines < 1000 && listLines < 1000 && shellLines < 1000, 'all files under the code-file ceiling');

  for (const [name, source] of [
    ['ConceptTray.tsx', tray],
    ['useDefaultTrayMenu.ts', hook],
    ['DefaultTrayPanelList.tsx', list],
    ['DefaultTrayShell.tsx', shell],
    ['ConceptTrayPanel.tsx', panel],
    ['ConceptTrayMenu.tsx', menu],
  ]) {
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(source, BANNED, `${name}: no brand or development wording`);
  }

  // The shell's labels are the existing bilingual tray keys.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of [
    'concept.tray.title',
    'domain.tray_hide',
    'concept.tray.dock_default',
    'concept.tray.hide_default',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
});
