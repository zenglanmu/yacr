// Split out of `concept-tray-split.test.ts` (piece 2) to keep both files within the 500-line gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';


const TRAY = 'domains/concept/ConceptTray.tsx';
const HOOK = 'domains/concept/useDefaultTrayMenu.ts';
const PANEL = 'domains/concept/ConceptTrayPanel.tsx';
const MENU = 'domains/concept/ConceptTrayMenu.tsx';
const LIST = 'domains/concept/DefaultTrayPanelList.tsx';
const SHELL = 'domains/concept/DefaultTrayShell.tsx';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|\bpending\b|not implemented|\bstub\b|\bADR\b|\bcontract\b|参考实现/i;

function physicalLines(source: string): number {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source: string): string[] {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

test('the panel section and menu are named siblings imported and rendered by the tray', async () => {
  const tray = await readModule(TRAY);
  const panel = await readModule(PANEL);
  const menu = await readModule(MENU);
  const list = await readModule(LIST);
  const shell = await readModule(SHELL);
  const hook = await readModule(HOOK);

  assert.match(panel, /export function ConceptTrayPanel\(/);
  assert.ok(panel.includes('interface ConceptTrayPanelProps {'));
  assert.match(menu, /export function ConceptTrayMenu\(/);
  assert.ok(menu.includes('interface ConceptTrayMenuProps {'));
  assert.ok(menu.includes('export interface ConceptTrayMenuDockRow {'));
  assert.match(list, /export function DefaultTrayPanelList\(/);
  assert.ok(list.includes('export interface DefaultTrayPanelListProps {'));
  assert.match(shell, /export function DefaultTrayShell\(/);
  assert.ok(shell.includes('export interface DefaultTrayShellProps {'));
  assert.ok(shell.includes('export interface MenuAnchor {'));
  assert.match(hook, /export function useDefaultTrayMenu\(/);
  assert.ok(hook.includes('export interface DefaultTrayMenuOptions {'));
  assert.ok(hook.includes('export interface DefaultTrayMenu {'));

  assert.ok(tray.includes("import { DefaultTrayShell } from './DefaultTrayShell.tsx';"));
  assert.ok(hook.includes("import type { MenuAnchor } from './DefaultTrayShell.tsx';"));
  assert.ok(tray.includes("import { panelMenuTrigger, useDefaultTrayMenu } from './useDefaultTrayMenu.ts';"));
  assert.ok(shell.includes("import { ConceptTrayMenu } from './ConceptTrayMenu.tsx';"));
  assert.ok(shell.includes("import type { ConceptTrayMenuDockRow } from './ConceptTrayMenu.tsx';"));
  assert.ok(shell.includes("import { DefaultTrayPanelList } from './DefaultTrayPanelList.tsx';"));
  assert.ok(list.includes("import { ConceptTrayPanel } from './ConceptTrayPanel.tsx';"));
  assert.equal(list.split('<ConceptTrayPanel').length - 1, 1, 'one panel render site');
  assert.equal(shell.split('<ConceptTrayMenu').length - 1, 1, 'one menu render site');
  assert.equal(shell.split('<DefaultTrayPanelList').length - 1, 1, 'one panel list render site');
  assert.ok(shell.indexOf('<DefaultTrayPanelList') < shell.indexOf('<ConceptTrayMenu'), 'panels render before the menu node');
  assert.equal((tray.match(/<ConceptTrayPanel\b|<ConceptTrayMenu\b/g) ?? []).length, 0, 'the body renders only the shell');
  assert.match(tray, /<DefaultTrayShell\b[\s\S]*?panels=\{visible\}[\s\S]*?openIds=\{openIds\}[\s\S]*?order=\{layout\.order\}[\s\S]*?menu=\{menu\}[\s\S]*?menuRows=\{menuRows\}/);
  assert.match(shell, /<ConceptTrayMenu\b[\s\S]*?menuRef=\{menuRef\}[\s\S]*?placed=\{menuPlaced\}[\s\S]*?rows=\{menuRows\}[\s\S]*?dockRows=\{DEFAULT_DOCK_ROWS\}[\s\S]*?defaultDock=\{defaultDock\}[\s\S]*?onKeyDown=\{onMenuKeyDown\}[\s\S]*?onTogglePanel=\{toggleMenuPanel\}[\s\S]*?onSelectDock=\{chooseMenuDock\}[\s\S]*?onManage=\{openManageFromMenu\}/);

  // The old inline shapes are gone from the body.
  assert.ok(!tray.includes('function PanelSection('));
  assert.ok(!tray.includes('interface PanelSectionProps'));
  assert.ok(!tray.includes('function ConceptTrayMenu('));
  assert.ok(!tray.includes('className="concept-tray__menu"'));
  assert.ok(!tray.includes('aria-checked={row.visible}'));
  assert.ok(!tray.includes('role="menu"'));
  assert.ok(!tray.includes('className="concept-tray__panel-head"'));
  assert.ok(!tray.includes('className="concept-tray__panels"'));
  assert.ok(!tray.includes('className="concept-tray__head"'));
  assert.ok(!tray.includes('concept-floating-tray__titlebar'));
  assert.ok(panel.includes('function ConceptTrayPanel('));
  assert.ok(!panel.includes('function PanelSection('));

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
});

test('the panel section keeps the exact header, toggle, close and body DOM contract', async () => {
  const panel = await readModule(PANEL);
  const tray = await readModule(TRAY);
  const list = await readModule(LIST);

  for (const needle of [
    "'concept-tray__panel'",
    "'concept-tray__section'",
    'concept-traymanager__drag-source',
    'concept-traymanager__drop-before',
    'concept-traymanager__drop-after',
    'ref={node => register(panel.id, node)}',
    'className={className}',
    'data-kind={panel.kind}',
    'data-open={open ? \'true\' : undefined}',
    'data-dragging={dragging ? \'true\' : undefined}',
    'data-drop={dropPosition ?? undefined}',
    'aria-label={title}',
    'className="concept-tray__panel-head" onContextMenu={onOpenMenu}',
    'tabIndex={-1}',
    'draggable={draggable}',
    'onDragStart={event => onDragStart(event, panel.id)}',
    'onDragOver={event => onDragOver(event, panel.id)}',
    'onDrop={event => onDrop(event, panel.id)}',
    'onDragEnd={event => onDragEnd(event, panel.id)}',
    'onDrag={onDrag}',
    'onKeyDown={event => onMoveKey(event, panel.id)}',
    'className="concept-tray__toggle"',
    'aria-expanded={open}',
    'aria-controls={bodyId}',
    'aria-keyshortcuts="Alt+ArrowUp Alt+ArrowDown"',
    "title={t('concept.tray.drag_hint')}",
    'onClick={() => onToggle(panel.id)}',
    "name={open ? 'chevronDown' : 'chevronRight'}",
    'className="concept-tray__panel-title"',
    'className="concept-tray__panel-close"',
    "aria-label={t('concept.tray.close_panel', { name: title })}",
    "title={t('concept.tray.close_panel', { name: title })}",
    'onClick={() => onClosePanel(panel.id)}',
    '{open ? (',
    '<div id={bodyId} className="concept-tray__body" role="region" aria-label={title}>',
    '<Body panel={panel} />',
    'const bodyId = useId();',
    'const title = panel.title ?? t(panel.titleKey);',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  assert.equal((panel.match(/onKeyDown=\{event => onMoveKey\(event, panel\.id\)\}/g) ?? []).length, 2);
  const head = panel.indexOf('className="concept-tray__panel-head"');
  const toggle = panel.indexOf('className="concept-tray__toggle"');
  const close = panel.indexOf('className="concept-tray__panel-close"');
  const body = panel.indexOf('className="concept-tray__body"');
  assert.ok(head > 0 && head < toggle && toggle < close && close < body, 'head, toggle, close then the expanded body');

  // The tray body passes explicit callbacks instead of the panel touching the store.
  for (const needle of [
    'onClosePanel={hidePanel}',
    'onOpenMenu={openMenu}',
    'onToggle={togglePanel}',
    'onDragStart={beginDrag}',
    'onDragOver={overPanel}',
    'onDrop={dropOnPanel}',
    'onDragEnd={endDrag}',
    'onDrag={trackDrag}',
    'onMoveKey={moveByKey}',
    'onClosePanel={hidePanel}',
  ]) {
    assert.ok(tray.includes(needle), needle);
  }
  // The list sibling maps the visible panels and forwards the same callbacks.
  for (const needle of [
    'className="concept-tray__panels"',
    'onDragOver={onListDragOver}',
    'onDrop={onListDrop}',
    '{panels.map(panel => (',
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
});

test('the controlled menu keeps its exact role, aria, placement, rows and order', async () => {
  const menu = await readModule(MENU);
  const tray = await readModule(TRAY);
  const shell = await readModule(SHELL);
  const hook = await readModule(HOOK);

  for (const needle of [
    'ref={menuRef}',
    "className={['concept-tray__menu', placed === null ? 'is-unplaced' : ''].filter(Boolean).join(' ')}",
    'role="menu"',
    'tabIndex={-1}',
    "aria-label={t('concept.tray.menu')}",
    'style={{ left: `${placed?.left ?? 0}px`, top: `${placed?.top ?? 0}px` }}',
    'onKeyDown={onKeyDown}',
    'onContextMenu={event => event.preventDefault()}',
    'role="menuitemcheckbox"',
    'aria-checked={row.visible}',
    'className="concept-tray__menu-item"',
    'onClick={() => onTogglePanel(row.id)}',
    'className="concept-tray__menu-check" aria-hidden="true">{row.visible ? \'✓\' : \'\'}',
    'className="concept-tray__menu-label">{row.title ?? t(row.titleKey)}',
    'className="ribbon-menu__separator" role="separator"',
    'role="menuitem"',
    'data-dock={entry.dock}',
    "aria-current={defaultDock === entry.dock ? 'true' : undefined}",
    "className={['concept-tray__menu-item', 'concept-default-tray__dock-item', defaultDock === entry.dock ? 'is-current' : ''].filter(Boolean).join(' ')}",
    'onClick={() => onSelectDock(entry.dock)}',
    'className="concept-tray__menu-check" aria-hidden="true">{defaultDock === entry.dock ? \'✓\' : \'\'}',
    'className="concept-tray__menu-label">{t(entry.labelKey)}',
    'onClick={onManage}',
    'className="concept-tray__menu-label">{t(\'concept.trays.manage\')}',
  ]) {
    assert.ok(menu.includes(needle), needle);
  }
  const rows = menu.indexOf('rows.map(row =>');
  const firstSeparator = menu.indexOf('className="ribbon-menu__separator"');
  const dockRows = menu.indexOf('dockRows.map(entry =>');
  const secondSeparator = menu.lastIndexOf('className="ribbon-menu__separator"');
  const manage = menu.indexOf('onClick={onManage}');
  assert.ok(rows > 0 && rows < firstSeparator && firstSeparator < dockRows && dockRows < secondSeparator && secondSeparator < manage, 'checkbox rows, separator, dock rows, separator, then Manage Trays');
  assert.equal((menu.match(/role="separator"/g) ?? []).length, 2);
  assert.equal((menu.match(/role="menuitemcheckbox"/g) ?? []).length, 1);
  assert.equal((menu.match(/role="menuitem"/g) ?? []).length, 2);

  // Menu state, placement, focus return and every menu dispatch live in the hook.
  for (const needle of [
    'const [menu, setMenu] = useState<MenuAnchor | null>(null);',
    'const [menuPlaced, setMenuPlaced] = useState<{ readonly left: number; readonly top: number } | null>(null);',
    'const menuRef = useRef<HTMLDivElement | null>(null);',
    'const menuTriggerRef = useRef<HTMLElement | null>(null);',
    'const menuRows = useMemo(',
    'conceptTrayMenuRows(panels, layout.hidden)',
    'const onMenuKeyDown = (event: ReactKeyboardEvent<HTMLDivElement>) => {',
    "event.key === 'Tab'",
    "event.key === 'ArrowDown'",
    "event.key === 'ArrowUp'",
    "event.key === 'Home'",
    "event.key === 'End'",
    "document.addEventListener('pointerdown', onPointerDown, true)",
    "window.addEventListener('keydown', onKeyDown, true)",
    "window.addEventListener('blur', dismiss)",
    "window.addEventListener('resize', dismiss)",
    "window.addEventListener('scroll', onScroll, true)",
    'placeContextMenu(',
    'const first = root?.querySelector<HTMLButtonElement>(\'[role="menuitemcheckbox"], [role="menuitem"]\');',
    "(first ?? root)?.focus({ preventScroll: true });",
    'if (trigger !== null && trigger.isConnected) trigger.focus({ preventScroll: true });',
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
  // The panel close alone stays in the tray body.
  for (const needle of [
    'function hidePanel(id: string): void {',
    'hideConceptTrayPanel(id);',
  ]) {
    assert.ok(tray.includes(needle), needle);
  }
  // The body keeps no second menu state, trigger, placement or dismissal.
  for (const needle of [
    'const [menu, setMenu]',
    'const [menuPlaced, setMenuPlaced]',
    'const menuRef = useRef',
    'const menuTriggerRef = useRef',
    'conceptTrayMenuRows(',
    'placeContextMenu(',
    "document.addEventListener('pointerdown'",
    "window.addEventListener('keydown'",
    'function toggleMenuPanel(',
    'function chooseMenuDock(',
    'function openManageFromMenu(',
  ]) {
    assert.ok(!tray.includes(needle), `tray must not keep ${needle}`);
  }
  // The dock-row model moved with the shell while the menu itself stays controlled.
  for (const needle of [
    'const DEFAULT_DOCK_ROWS: readonly ConceptTrayMenuDockRow[] = [',
    '{ dock: \'left\', labelKey: \'concept.tray.dock_left\' }',
    '{ dock: \'right\', labelKey: \'concept.tray.dock_right\' }',
    '{ dock: \'floating\', labelKey: \'concept.tray.float_default\' }',
    'dockRows={DEFAULT_DOCK_ROWS}',
  ]) {
    assert.ok(shell.includes(needle), needle);
  }
});

test('the new components import only their display boundary and nothing cycles', async () => {
  const tray = await readModule(TRAY);
  const panel = await readModule(PANEL);
  const menu = await readModule(MENU);
  const list = await readModule(LIST);
  const shell = await readModule(SHELL);
  const hook = await readModule(HOOK);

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
    'react',
  ]);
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
  for (const [name, source] of [['panel', panel], ['menu', menu], ['list', list], ['shell', shell], ['hook', hook]]) {
    for (const match of source.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
      assert.match(match[1], /\.(ts|tsx)$/, `${name}: explicit ${match[1]}`);
    }
    assert.doesNotMatch(source, /^import ['"]/m, `${name}: no side-effect import`);
    assert.doesNotMatch(source, /\.css['"]/, `${name}: no stylesheet import`);
  }
  assert.match(panel, /^import type \{ DragEvent, KeyboardEvent, MouseEvent \} from 'react';$/m);
  assert.match(panel, /^import type \{ TrayPanel \} from '\.\.\/ui\/slots\.ts';$/m);
  assert.match(panel, /^import type \{ ConceptTrayDropPosition \} from '\.\/tray-layout\.ts';$/m);
  assert.match(menu, /^import type \{ KeyboardEvent, RefObject \} from 'react';$/m);
  assert.match(menu, /^import type \{ ConceptDefaultTrayDock, ConceptTrayMenuRow \} from '\.\/tray-layout\.ts';$/m);
  assert.match(list, /^import type \{ DragEvent, KeyboardEvent, MouseEvent \} from 'react';$/m);
  assert.match(list, /^import type \{ TrayPanel \} from '\.\.\/ui\/slots\.ts';$/m);
  assert.match(list, /^import type \{ ConceptTrayDropPosition \} from '\.\/tray-layout\.ts';$/m);
  assert.match(shell, /^import type \{ DragEvent, KeyboardEvent, MouseEvent, PointerEvent, RefObject \} from 'react';$/m);
  assert.match(shell, /^import type \{ TrayPanel \} from '\.\.\/ui\/slots\.ts';$/m);
  assert.match(shell, /^import type \{ ConceptTrayMenuDockRow \} from '\.\/ConceptTrayMenu\.tsx';$/m);
  assert.match(shell, /^import type \{ ConceptDefaultTrayDock, ConceptTrayDropPosition, ConceptTrayMenuRow \} from '\.\/tray-layout\.ts';$/m);
  assert.match(hook, /^import type \{ KeyboardEvent as ReactKeyboardEvent, MouseEvent as ReactMouseEvent, RefObject \} from 'react';$/m);
  assert.match(hook, /^import type \{ TrayPanel \} from '\.\.\/ui\/slots\.ts';$/m);
  assert.match(hook, /^import type \{ MenuAnchor \} from '\.\/DefaultTrayShell\.tsx';$/m);
  assert.match(hook, /^import type \{\n  ConceptDefaultTrayDock,\n  ConceptTrayLayoutSnapshot,\n  ConceptTrayMenuRow,\n\} from '\.\/tray-layout\.ts';$/m);

  // The display siblings never import the body, and nothing cycles back.
  assert.doesNotMatch(panel, /from ['"][^'"]*ConceptTray\.tsx['"]/);
  assert.doesNotMatch(menu, /from ['"][^'"]*ConceptTray\.tsx['"]/);
  assert.doesNotMatch(list, /from ['"][^'"]*ConceptTray\.tsx['"]/);
  assert.doesNotMatch(shell, /from ['"][^'"]*ConceptTray\.tsx['"]/);
  assert.doesNotMatch(list, /from ['"][^'"]*DefaultTrayShell\.tsx['"]/);
  assert.doesNotMatch(list, /ConceptTrayMenu/);
  assert.doesNotMatch(shell, /from ['"][^'"]*ConceptTrayPanel\.tsx['"]/);
  assert.doesNotMatch(shell, /from ['"][^'"]*DefaultTrayShell\.tsx['"]/);
  assert.doesNotMatch(panel, /ConceptTrayMenu/);
  assert.doesNotMatch(menu, /ConceptTrayPanel/);
  for (const [name, source] of [['panel', panel], ['menu', menu]]) {
    assert.doesNotMatch(source, /from ['"]\.\/(ConceptTrayPanel|ConceptTrayMenu)\.tsx['"]/, `${name}: no sibling import`);
  }
  assert.doesNotMatch(list, /from ['"]\.\/(ConceptTrayMenu|DefaultTrayShell)\.tsx['"]/);
  assert.doesNotMatch(shell, /from ['"]\.\/(ConceptTrayPanel|DefaultTrayShell)\.tsx['"]/);
  assert.doesNotMatch(hook, /from ['"][^'"]*ConceptTray\.tsx['"]/, 'the hook never imports the tray body');
  assert.doesNotMatch(hook, /from ['"][^'"]*(ConceptTrayPanel|ConceptTrayMenu|DefaultTrayPanelList)\.tsx['"]/);
  for (const [name, source] of [
    ['tray', tray],
    ['host', await readModule('domains/concept/ConceptFloatingTrays.tsx')],
    ['domain-tray', await readModule('domains/ui/DomainTray.tsx')],
  ]) {
    if (name !== 'tray') {
      assert.doesNotMatch(source, /from ['"][^'"]*ConceptTray(Panel|Menu)[^'"]*['"]/, `${name}: no import of the display siblings`);
      assert.doesNotMatch(source, /from ['"][^'"]*DefaultTray(PanelList|Shell)[^'"]*['"]/, `${name}: no import of the default tray display`);
    }
  }
});

test('the display siblings own no state, effects, refs, shell, IPC or storage', async () => {
  const panel = await readModule(PANEL);
  const menu = await readModule(MENU);
  const list = await readModule(LIST);
  const shell = await readModule(SHELL);

  for (const [name, source] of [['panel', panel], ['menu', menu], ['list', list], ['shell', shell]]) {
    for (const forbidden of [
      'useState', 'useRef', 'useEffect', 'useLayoutEffect', 'useMemo', 'useCallback',
      'useReducer', 'useSyncExternalStore',
      'useShell', 'shell.', 'invoke(', 'runCommand', 'submitCommand', 'cad_command',
      'cad_set_', 'localStorage', 'sessionStorage',
      'addEventListener', 'window.', 'document.',
      'hideConceptTrayPanel(', 'toggleConceptTrayPanel(', 'setConceptDefaultTrayDock(',
      'setConceptTrayPanelVisible(', 'setConceptTrayPosition(', 'setTrayHidden(',
      'openManageTraysDialog(', 'clearFocusedTrayPanel(',
      'beginConceptTrayPanelDrag(', 'floatConceptTrayPanel(', 'reorderConceptTrayPanel(',
      'createPortal', 'makeConceptTrayFromPanel',
    ]) {
      assert.ok(!source.includes(forbidden), `${name} must not contain ${forbidden}`);
    }
  }
  assert.match(panel, /import \{ useId \} from 'react';/);
  assert.equal((panel.match(/\buseId\(/g) ?? []).length, 1, 'only the body id hook');
  assert.equal((panel.match(/\buseI18n\(/g) ?? []).length, 1, 'only the label lookup');
  assert.equal((menu.match(/\buseI18n\(/g) ?? []).length, 1, 'only the label lookup');
  assert.equal((list.match(/\buseI18n\(/g) ?? []).length, 0, 'the list only forwards props');
  assert.equal((shell.match(/\buseI18n\(/g) ?? []).length, 1, 'only the shell label lookup');
  assert.equal((panel.match(/\buseId\b/g) ?? []).length, 2, 'useId import name plus one call');
  assert.equal((list.match(/\buseId\b/g) ?? []).length, 0);
  assert.equal((shell.match(/\buseId\b/g) ?? []).length, 0);
});
export { BANNED, HOOK, LIST, MENU, PANEL, SHELL, TRAY, importSet, physicalLines };
