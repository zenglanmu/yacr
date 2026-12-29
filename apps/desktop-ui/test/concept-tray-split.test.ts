// Concept default tray display split structure (round 180).
//
// The default tray body keeps the panel state owner, the focus request, the
// panel drag/drop dispatch and the store/host action calls; the panel
// visibility menu state, placement/dismissal effects and keyboard navigation
// live in `useDefaultTrayMenu.ts` (round 188). The panel section and the
// controlled menu markup live in two display-only siblings.
// This suite pins the named exports, the import/render chain, the DOM/aria
// contract, the exact import sets, the no-cycle boundary, the state ownership
// and the line headroom so either markup cannot drift back into the body.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { BANNED, HOOK, LIST, MENU, PANEL, SHELL, TRAY, importSet, physicalLines } from "./panel-section.ts";

test('every shared state owner, effect, drag handler and dispatch stays in the tray body', async () => {
  const tray = await readModule(TRAY);
  const panel = await readModule(PANEL);
  const menu = await readModule(MENU);
  const list = await readModule(LIST);
  const shell = await readModule(SHELL);
  const hook = await readModule(HOOK);

  for (const needle of [
    'const [openIds, setOpenIds] = useState<readonly string[]>([]);',
    'const [dragId, setDragId] = useState<string | null>(null);',
    'const [dropTarget, setDropTarget] = useState<{ readonly id: string; readonly position: ConceptTrayDropPosition } | null>(null);',
    'const trayRef = useRef<HTMLElement | null>(null);',
    'const sections = useRef(new Map<string, HTMLElement>());',
    'const pendingScroll = useRef<string | null>(null);',
    'const dropHandled = useRef(false);',
    'const dragPoint = useRef<{ readonly x: number; readonly y: number } | null>(null);',
    'const pointer = useRef<PointerDrag | null>(null);',
    'const [viewport, setViewport] = useState(() => ({',
    'const [size, setSize] = useState({ width: CONCEPT_FLOATING_TRAY_WIDTH, height: 0 });',
    'const visible = useMemo(',
    'const registerSection = useCallback(',
    'const togglePanel = useCallback(',
    'const beginDrag = useCallback(',
    'const overPanel = useCallback(',
    'const dropOnPanel = useCallback(',
    'const endDrag = useCallback(',
    'const trackDrag = useCallback(',
    'const moveByKey = useCallback(',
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
  ]) {
    assert.ok(tray.includes(needle), needle);
  }
  // The panel-visibility menu state, rows and menu callbacks live in the hook.
  for (const needle of [
    'const [menu, setMenu] = useState<MenuAnchor | null>(null);',
    'const [menuPlaced, setMenuPlaced] = useState<{ readonly left: number; readonly top: number } | null>(null);',
    'const menuRef = useRef<HTMLDivElement | null>(null);',
    'const menuTriggerRef = useRef<HTMLElement | null>(null);',
    'const menuRows = useMemo(',
    'const openMenu = useCallback(',
    'const closeMenu = useCallback(',
    'function panelMenuTrigger(',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  assert.ok(tray.includes('toggleTray={toggleTray}'), 'the body still passes the hide-tray dispatch');
  assert.ok(shell.includes('onClick={toggleTray}'), 'the shell keeps the real hide-tray control');
  assert.equal((tray.match(/\buseState(?:<|\()/g) ?? []).length, 5, 'the body keeps its five state components');
  assert.equal((tray.match(/\buseRef(?:<|\()/g) ?? []).length, 6, 'the body keeps its six refs');
  assert.equal((tray.match(/\buseEffect\(/g) ?? []).length, 4, 'the body keeps its four effects');
  assert.equal((tray.match(/\buseLayoutEffect\(/g) ?? []).length, 1, 'the body keeps its floating measure layout effect');
  assert.equal((tray.match(/\buseMemo\(/g) ?? []).length, 1, 'the body keeps its visible panel list memo');
  assert.equal((tray.match(/\buseCallback\(/g) ?? []).length, 8, 'the body keeps its eight callbacks');
  assert.equal((tray.match(/\buseSyncExternalStore\(/g) ?? []).length, 1, 'the shared layout store stays in the body');
  assert.equal((hook.match(/\buseState(?:<|\()/g) ?? []).length, 2, 'two menu states live in the hook');
  assert.equal((hook.match(/\buseRef(?:<|\()/g) ?? []).length, 2, 'two menu refs live in the hook');
  assert.equal((hook.match(/\buseEffect\(/g) ?? []).length, 1, 'one dismissal effect lives in the hook');
  assert.equal((hook.match(/\buseLayoutEffect\(/g) ?? []).length, 1, 'one placement layout effect lives in the hook');
  assert.equal((hook.match(/\buseMemo\(/g) ?? []).length, 1, 'one menu rows memo lives in the hook');
  assert.equal((hook.match(/\buseCallback\(/g) ?? []).length, 3, 'three menu callbacks live in the hook');
  assert.equal((hook.match(/\buseSyncExternalStore\(/g) ?? []).length, 0, 'the hook does not subscribe to the store');
  assert.equal((tray.match(/\buseI18n\(/g) ?? []).length, 0, 'the body no longer reads the translator for placement');
  assert.equal((hook.match(/\buseI18n\(/g) ?? []).length, 1, 'the hook reads the translator for placement');
  assert.equal((panel.match(/\buseState(?:<|\()/g) ?? []).length, 0);
  assert.equal((menu.match(/\buseState(?:<|\()/g) ?? []).length, 0);
  assert.equal((list.match(/\buseState(?:<|\()/g) ?? []).length, 0);
  assert.equal((shell.match(/\buseState(?:<|\()/g) ?? []).length, 0);
  assert.equal((panel.match(/\buseEffect\(/g) ?? []).length, 0);
  assert.equal((menu.match(/\buseEffect\(/g) ?? []).length, 0);
  assert.equal((list.match(/\buseEffect\(/g) ?? []).length, 0);
  assert.equal((shell.match(/\buseEffect\(/g) ?? []).length, 0);
  assert.equal((list.match(/\buseRef\b/g) ?? []).length, 0);
  assert.equal((shell.match(/\buseRef\b/g) ?? []).length, 0);
  assert.equal((list.match(/\buseCallback\b/g) ?? []).length, 0);
  assert.equal((shell.match(/\buseCallback\b/g) ?? []).length, 0);
});

test('the split files stay within the line budget and carry no brand or development wording', async () => {
  const tray = await readModule(TRAY);
  const hook = await readModule(HOOK);
  const panel = await readModule(PANEL);
  const menu = await readModule(MENU);
  const list = await readModule(LIST);
  const shell = await readModule(SHELL);

  const trayLines = physicalLines(tray);
  const hookLines = physicalLines(hook);
  const panelLines = physicalLines(panel);
  const menuLines = physicalLines(menu);
  const listLines = physicalLines(list);
  const shellLines = physicalLines(shell);
  assert.ok(trayLines >= 420 && trayLines <= 500, `ConceptTray.tsx is ${trayLines} lines`);
  assert.ok(hookLines >= 150 && hookLines <= 260, `useDefaultTrayMenu.ts is ${hookLines} lines`);
  assert.ok(panelLines > 0 && panelLines <= 1000, `ConceptTrayPanel.tsx is ${panelLines} lines`);
  assert.ok(menuLines > 0 && menuLines <= 1000, `ConceptTrayMenu.tsx is ${menuLines} lines`);
  assert.ok(listLines >= 60 && listLines <= 120, `DefaultTrayPanelList.tsx is ${listLines} lines`);
  assert.ok(shellLines >= 150 && shellLines <= 260, `DefaultTrayShell.tsx is ${shellLines} lines`);
  assert.ok(trayLines < 1000, 'tray body under the code-file ceiling');
  assert.ok(hookLines < 1000, 'menu hook under the code-file ceiling');
  assert.ok(listLines < 1000 && shellLines < 1000, 'new display files under the code-file ceiling');

  for (const [name, source] of [
    ['ConceptTray.tsx', tray],
    ['useDefaultTrayMenu.ts', hook],
    ['ConceptTrayPanel.tsx', panel],
    ['ConceptTrayMenu.tsx', menu],
    ['DefaultTrayPanelList.tsx', list],
    ['DefaultTrayShell.tsx', shell],
  ]) {
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(source, BANNED, `${name}: no brand or development wording`);
  }

  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = new Set<string>();
  for (const source of [panel, menu, shell]) {
    for (const match of source.matchAll(/t\('([^']+)'/g)) keys.add(match[1]);
  }
  assert.deepEqual([...keys].sort(), [
    'concept.tray.close_panel',
    'concept.tray.dock_default',
    'concept.tray.drag_hint',
    'concept.tray.hide_default',
    'concept.tray.menu',
    'concept.tray.title',
    'concept.trays.manage',
    'domain.tray_hide',
  ]);
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
});
