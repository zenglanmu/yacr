// Concept default tray display split structure (round 180).
//
// The default tray body keeps every shared state owner, the panel visibility
// menu state, the placement/dismissal effects, the menu keyboard navigation,
// the panel drag/drop dispatch and the store/host action calls. The panel
// section and the controlled menu markup live in two display-only siblings.
// This suite pins the named exports, the import/render chain, the DOM/aria
// contract, the exact import sets, the no-cycle boundary, the state ownership
// and the line headroom so either markup cannot drift back into the body.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

const TRAY = 'domains/concept/ConceptTray.tsx';
const PANEL = 'domains/concept/ConceptTrayPanel.tsx';
const MENU = 'domains/concept/ConceptTrayMenu.tsx';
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

  assert.match(panel, /export function ConceptTrayPanel\(/);
  assert.ok(panel.includes('interface ConceptTrayPanelProps {'));
  assert.match(menu, /export function ConceptTrayMenu\(/);
  assert.ok(menu.includes('interface ConceptTrayMenuProps {'));
  assert.ok(menu.includes('export interface ConceptTrayMenuDockRow {'));

  assert.ok(tray.includes("import { ConceptTrayPanel } from './ConceptTrayPanel.tsx';"));
  assert.ok(tray.includes("import { ConceptTrayMenu } from './ConceptTrayMenu.tsx';"));
  assert.ok(tray.includes("import type { ConceptTrayMenuDockRow } from './ConceptTrayMenu.tsx';"));
  assert.equal(tray.split('<ConceptTrayPanel').length - 1, 1, 'one panel render site');
  assert.equal(tray.split('<ConceptTrayMenu').length - 1, 1, 'one menu render site');
  assert.ok(tray.indexOf('<ConceptTrayPanel') < tray.indexOf('<ConceptTrayMenu'), 'panels render before the menu node');
  assert.match(tray, /<ConceptTrayMenu\b[\s\S]*?menuRef=\{menuRef\}[\s\S]*?placed=\{menuPlaced\}[\s\S]*?rows=\{menuRows\}[\s\S]*?dockRows=\{DEFAULT_DOCK_ROWS\}[\s\S]*?defaultDock=\{layout\.defaultDock\}[\s\S]*?onKeyDown=\{onMenuKeyDown\}[\s\S]*?onTogglePanel=\{toggleMenuPanel\}[\s\S]*?onSelectDock=\{chooseMenuDock\}[\s\S]*?onManage=\{openManageFromMenu\}/);

  // The old inline shapes are gone from the body.
  assert.ok(!tray.includes('function PanelSection('));
  assert.ok(!tray.includes('interface PanelSectionProps'));
  assert.ok(!tray.includes('function ConceptTrayMenu('));
  assert.ok(!tray.includes('className="concept-tray__menu"'));
  assert.ok(!tray.includes('aria-checked={row.visible}'));
  assert.ok(!tray.includes('role="menu"'));
  assert.ok(!tray.includes('className="concept-tray__panel-head"'));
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
});

test('the controlled menu keeps its exact role, aria, placement, rows and order', async () => {
  const menu = await readModule(MENU);
  const tray = await readModule(TRAY);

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

  // State, placement, focus return and every dispatch stay in the tray body.
  for (const needle of [
    'const [menu, setMenu] = useState<MenuAnchor | null>(null);',
    'const [menuPlaced, setMenuPlaced] = useState<{ readonly left: number; readonly top: number } | null>(null);',
    'const menuRef = useRef<HTMLDivElement | null>(null);',
    'const menuTriggerRef = useRef<HTMLElement | null>(null);',
    'const menuRows = useMemo(',
    'conceptTrayMenuRows(panels, layout.hidden)',
    'const DEFAULT_DOCK_ROWS: readonly ConceptTrayMenuDockRow[] = [',
    '{ dock: \'left\', labelKey: \'concept.tray.dock_left\' }',
    '{ dock: \'right\', labelKey: \'concept.tray.dock_right\' }',
    '{ dock: \'floating\', labelKey: \'concept.tray.float_default\' }',
    'const onMenuKeyDown = (event: React.KeyboardEvent<HTMLDivElement>) => {',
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
    'function hidePanel(id: string): void {',
    'hideConceptTrayPanel(id);',
  ]) {
    assert.ok(tray.includes(needle), needle);
  }
});

test('the new components import only their display boundary and nothing cycles', async () => {
  const tray = await readModule(TRAY);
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
    'react',
  ]);
  for (const [name, source] of [['panel', panel], ['menu', menu]]) {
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

  // Neither sibling imports the body or the other sibling, and nothing cycles back.
  assert.doesNotMatch(panel, /from ['"][^'"]*ConceptTray\.tsx['"]/);
  assert.doesNotMatch(menu, /from ['"][^'"]*ConceptTray\.tsx['"]/);
  assert.doesNotMatch(panel, /ConceptTrayMenu/);
  assert.doesNotMatch(menu, /ConceptTrayPanel/);
  for (const [name, source] of [['panel', panel], ['menu', menu]]) {
    assert.doesNotMatch(source, /from ['"]\.\/(ConceptTrayPanel|ConceptTrayMenu)\.tsx['"]/, `${name}: no sibling import`);
  }
  for (const [name, source] of [
    ['tray', tray],
    ['host', await readModule('domains/concept/ConceptFloatingTrays.tsx')],
    ['domain-tray', await readModule('domains/ui/DomainTray.tsx')],
  ]) {
    if (name !== 'tray') {
      assert.doesNotMatch(source, /from ['"][^'"]*ConceptTray(Panel|Menu)[^'"]*['"]/, `${name}: no import of the display siblings`);
    }
  }
});

test('the display siblings own no state, effects, refs, shell, IPC or storage', async () => {
  const panel = await readModule(PANEL);
  const menu = await readModule(MENU);

  for (const [name, source] of [['panel', panel], ['menu', menu]]) {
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
  assert.equal((panel.match(/\buseId\b/g) ?? []).length, 2, 'useId import name plus one call');
});

test('every shared state owner, effect, drag handler and dispatch stays in the tray body', async () => {
  const tray = await readModule(TRAY);
  const panel = await readModule(PANEL);
  const menu = await readModule(MENU);

  for (const needle of [
    'const [openIds, setOpenIds] = useState<readonly string[]>([]);',
    'const [menu, setMenu] = useState<MenuAnchor | null>(null);',
    'const [menuPlaced, setMenuPlaced] = useState<{ readonly left: number; readonly top: number } | null>(null);',
    'const [dragId, setDragId] = useState<string | null>(null);',
    'const [dropTarget, setDropTarget] = useState<{ readonly id: string; readonly position: ConceptTrayDropPosition } | null>(null);',
    'const menuRef = useRef<HTMLDivElement | null>(null);',
    'const menuTriggerRef = useRef<HTMLElement | null>(null);',
    'const trayRef = useRef<HTMLElement | null>(null);',
    'const sections = useRef(new Map<string, HTMLElement>());',
    'const pendingScroll = useRef<string | null>(null);',
    'const dropHandled = useRef(false);',
    'const dragPoint = useRef<{ readonly x: number; readonly y: number } | null>(null);',
    'const pointer = useRef<PointerDrag | null>(null);',
    'const [viewport, setViewport] = useState(() => ({',
    'const [size, setSize] = useState({ width: CONCEPT_FLOATING_TRAY_WIDTH, height: 0 });',
    'const visible = useMemo(',
    'const menuRows = useMemo(',
    'const registerSection = useCallback(',
    'const togglePanel = useCallback(',
    'const openMenu = useCallback(',
    'const closeMenu = useCallback(',
    'const beginDrag = useCallback(',
    'const overPanel = useCallback(',
    'const dropOnPanel = useCallback(',
    'const endDrag = useCallback(',
    'const trackDrag = useCallback(',
    'const moveByKey = useCallback(',
    'function panelMenuTrigger(',
    'reorderConceptTrayPanel(dragId, id, position)',
    'floatConceptTrayPanel(id, { x, y })',
    'moveConceptTrayPanel(id, event.key === \'ArrowUp\' ? -1 : 1)',
    'beginConceptTrayPanelDrag(id)',
    'endConceptTrayPanelDrag()',
    'consumeConceptTrayPanelDropHandled()',
    'conceptTrayDraggedPanel(event)',
    'moveConceptPanelBetweenTrays(crossId, CONCEPT_DEFAULT_TRAY_ID)',
    'markConceptTrayPanelDropHandled()',
    'raiseConceptTrayFloatingPanel(panel.id)',
    'setConceptTrayPanelVisible(panel.id, true)',
    'clearFocusedTrayPanel()',
    'dockConceptDefaultTray(\'right\')',
    'setConceptDefaultTrayPosition(next)',
    'setTrayHidden(true)',
    'onClick={toggleTray}',
  ]) {
    assert.ok(tray.includes(needle), needle);
  }
  assert.equal((tray.match(/\buseState(?:<|\()/g) ?? []).length, 7, 'all seven state components stay in the body');
  assert.equal((tray.match(/\buseRef(?:<|\()/g) ?? []).length, 8, 'all eight refs stay in the body');
  assert.equal((tray.match(/\buseEffect\(/g) ?? []).length, 5, 'all five effects stay in the body');
  assert.equal((tray.match(/\buseLayoutEffect\(/g) ?? []).length, 2, 'both layout effects stay in the body');
  assert.equal((tray.match(/\buseMemo\(/g) ?? []).length, 2, 'both memoized panel lists stay in the body');
  assert.equal((tray.match(/\buseCallback\(/g) ?? []).length, 10, 'all ten callbacks stay in the body');
  assert.equal((tray.match(/\buseSyncExternalStore\(/g) ?? []).length, 1, 'the shared layout store stays in the body');
  assert.equal((panel.match(/\buseState(?:<|\()/g) ?? []).length, 0);
  assert.equal((menu.match(/\buseState(?:<|\()/g) ?? []).length, 0);
  assert.equal((panel.match(/\buseEffect\(/g) ?? []).length, 0);
  assert.equal((menu.match(/\buseEffect\(/g) ?? []).length, 0);
});

test('the split files stay within the line budget and carry no brand or development wording', async () => {
  const tray = await readModule(TRAY);
  const panel = await readModule(PANEL);
  const menu = await readModule(MENU);

  const trayLines = physicalLines(tray);
  const panelLines = physicalLines(panel);
  const menuLines = physicalLines(menu);
  assert.ok(trayLines >= 550 && trayLines <= 650, `ConceptTray.tsx is ${trayLines} lines`);
  assert.ok(panelLines > 0 && panelLines <= 1000, `ConceptTrayPanel.tsx is ${panelLines} lines`);
  assert.ok(menuLines > 0 && menuLines <= 1000, `ConceptTrayMenu.tsx is ${menuLines} lines`);
  assert.ok(trayLines < 1000, 'tray body under the code-file ceiling');

  for (const [name, source] of [
    ['ConceptTray.tsx', tray],
    ['ConceptTrayPanel.tsx', panel],
    ['ConceptTrayMenu.tsx', menu],
  ]) {
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(source, BANNED, `${name}: no brand or development wording`);
  }

  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = new Set<string>();
  for (const source of [panel, menu]) {
    for (const match of source.matchAll(/t\('([^']+)'/g)) keys.add(match[1]);
  }
  assert.deepEqual([...keys].sort(), [
    'concept.tray.close_panel',
    'concept.tray.drag_hint',
    'concept.tray.menu',
    'concept.trays.manage',
  ]);
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
});
