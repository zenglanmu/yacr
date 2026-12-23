// Concept Scenes panel split structure (round 147).
//
// The Scenes body keeps every piece of shared state (read state, pending
// request, playback timer/queue, delete confirmation, inline rename, row menu
// anchor, row dispatch and the shared active store) while the row context-menu
// overlay lives in its own module. This suite pins that module boundary, the
// exports and the import chain so neither file grows back across the ceiling
// or imports the other cyclically.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

test('the Scenes panel keeps its public entry and mounts the extracted row menu', async () => {
  const panel = await readModule('domains/concept/ConceptScenesPanel.tsx');
  const menu = await readModule('domains/concept/ScenePanelContextMenu.tsx');
  const displayBodies = await readModule('domains/ui/tray-display-bodies.tsx');
  const dispatcher = await readModule('domains/ui/tray-body.tsx');

  // The host entry keeps its named export and the tray chain still reaches it.
  assert.match(panel, /export function ScenesBody\(\)/);
  assert.match(
    displayBodies,
    /export \{ ScenesBody \} from '\.\.\/concept\/ConceptScenesPanel\.tsx';/,
  );
  assert.match(
    dispatcher,
    /import \{[^}]*ScenesBody[^}]*\} from '\.\/tray-display-bodies\.tsx';/,
  );
  assert.match(dispatcher, /case 'scenes': return <ScenesBody \/>;/);
  assert.ok(panel.includes("import './concept-scenes-panel.css';"), 'body keeps the stylesheet');
  assert.ok(!menu.includes('concept-scenes-panel.css'), 'overlay relies on the body stylesheet');

  // The overlay is imported, rendered with explicit props, and no longer
  // defined inside the body module.
  assert.match(panel, /import \{ ScenePanelContextMenu \} from '\.\/ScenePanelContextMenu\.tsx';/);
  assert.match(panel, /<ScenePanelContextMenu\b/);
  assert.match(panel, /menu=\{menuModel\}/);
  assert.match(panel, /anchor=\{\{ x: menu\.x, y: menu\.y \}\}/);
  assert.match(panel, /label=\{t\('concept\.scenes\.menu_label'\)\}/);
  assert.match(panel, /message=\{menuMessage\}/);
  assert.match(panel, /onRun=\{runRowMenu\}/);
  assert.match(panel, /onDismiss=\{dismissRowMenu\}/);
  assert.doesNotMatch(panel, /function ScenePanelContextMenu\b/);
  assert.doesNotMatch(panel, /interface ScenePanelMenuProps\b/);
  assert.match(menu, /export function ScenePanelContextMenu\(/);

  // The overlay imports the shared pure helpers and rendered copy directly.
  for (const needle of [
    "import { useI18n } from '../../context.ts';",
    "import { sceneTabMenuItems } from './scene-tabs.ts';",
    "import type { SceneTabMenuItem, SceneTabMenuModel } from './scene-tabs.ts';",
    "from '../../commands/context-menu.ts';",
    'edgeEnabledIndex,',
    'nextEnabledIndex,',
    'placeContextMenu,',
  ]) {
    assert.ok(menu.includes(needle), needle);
  }
  // The overlay's whole import set is display-only and cannot reach back into
  // the body, its command funnel or its active store.
  const menuImports = [...menu.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual([...new Set(menuImports)].sort(), [
    '../../commands/context-menu.ts',
    '../../context.ts',
    './scene-tabs.ts',
    'react',
  ]);
  assert.doesNotMatch(menu, /from ['"][^'"]*ConceptScenesPanel[^'"]*['"]/);
  for (const [name, source] of [
    ['scene-tabs.ts', await readModule('domains/concept/scene-tabs.ts')],
    ['scenes-panel.ts', await readModule('domains/concept/scenes-panel.ts')],
    ['active-scene.ts', await readModule('domains/concept/active-scene.ts')],
  ]) {
    assert.ok(!source.includes('ScenePanelContextMenu'), `${name}: no cycle to the overlay`);
  }
  // Only the overlay chrome moved: the body keeps the row markup, the menu
  // model and the dispatch table.
  assert.ok(!menu.includes('concept-scenespanel__row'));
  assert.ok(!menu.includes('concept-scenespanel__scene'));
  assert.ok(panel.includes('const menuModel = menu !== null && menuRow !== null'));
  assert.ok(panel.includes('const runRowMenu = (item: SceneTabMenuItem) => {'));
  assert.ok(panel.split('\n').length < 1000, 'body stays under the code-file ceiling');
  assert.ok(menu.split('\n').length < 1000, 'overlay stays under the code-file ceiling');
});

test('the body keeps the shared Scenes state and the overlay only owns placement', async () => {
  const panel = await readModule('domains/concept/ConceptScenesPanel.tsx');
  const menu = await readModule('domains/concept/ScenePanelContextMenu.tsx');

  // The overlay owns only its placement and active-row index state.
  const menuStateCalls = (menu.match(/useState[(<]/g) ?? []).length;
  assert.equal(menuStateCalls, 2);
  for (const needle of [
    'const [placed, setPlaced] = useState<',
    'const [activeIndex, setActiveIndex] = useState(-1);',
  ]) {
    assert.ok(menu.includes(needle), needle);
  }

  // Every shared state owner and every timer/ref stays in the body.
  for (const needle of [
    'const [pending, setPending] = useState<PendingSceneAction | null>(null);',
    'const [problem, setProblem] = useState<ScenePanelProblem | null>(null);',
    'const [confirmDelete, setConfirmDelete] = useState<string | null>(null);',
    'const [renaming, setRenaming] = useState<string | null>(null);',
    'const [menu, setMenu] = useState<ScenePanelMenuState | null>(null);',
    'const [playing, setPlaying] = useState(false);',
    'const playingRef = useRef(false);',
    'const playTimerRef = useRef<number | null>(null);',
    'const playQueueRef = useRef<readonly string[]>([]);',
    'const playIndexRef = useRef(0);',
    'const playAwaitingRef = useRef<string | null>(null);',
    'const playConfirmedRef = useRef<string | null>(null);',
    'const playSubmitRef = useRef<() => void>(() => {});',
    'const playDocumentRef = useRef<string | null>(null);',
    'const sceneNamesRef = useRef<readonly string[]>([]);',
    'const readSequenceRef = useRef(0);',
    'useSyncExternalStore(',
    'const stopPlayback = () => {',
    'const scheduleNextPlayStep = () => {',
    "document.addEventListener('pointerdown', onPointerDown, true);",
    'window.clearTimeout(playTimerRef.current);',
    'const dismissRowMenu = (restoreFocus: boolean) => {',
    'const openRowMenu = (rowName: string, event: React.MouseEvent<HTMLLIElement>) => {',
    'const runRowMenu = (item: SceneTabMenuItem) => {',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  assert.ok(!panel.includes('useLayoutEffect'), 'overlay placement effect stays out of the body');
  assert.ok(!panel.includes('useMemo'), 'overlay item derivation stays out of the body');

  // The overlay is display-only: no shell, command funnel, IPC, active-store
  // write or persistence.
  for (const forbidden of [
    'useShell',
    'shell.submitCommand',
    'submitAction',
    'invoke(',
    'setActiveScene',
    'renameActiveScene',
    'bindActiveSceneDocument',
    'syncActiveSceneScenes',
    'localStorage',
    'sessionStorage',
  ]) {
    assert.ok(!menu.includes(forbidden), `overlay must not ${forbidden}`);
  }
});
