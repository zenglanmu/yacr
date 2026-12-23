// Concept Scenes panel split structure (round 147; menu hook round 189).
//
// The Scenes body keeps the read state, pending request, inline rename, the
// shared active store and the one command funnel while the playback loop lives
// in its hook, the row menu and delete confirmation state/handlers/close effect
// live in `useScenePanelMenu.ts` and the row context-menu overlay lives in its
// own module. This suite pins that module boundary, the exports and the import
// chain so neither file grows back across the ceiling or imports the other
// cyclically.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

const PANEL = 'domains/concept/ConceptScenesPanel.tsx';
const MENU_HOOK = 'domains/concept/useScenePanelMenu.ts';

function physicalLines(source: string): number {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

test('the Scenes panel keeps its public entry and mounts the extracted row menu', async () => {
  const panel = await readModule(PANEL);
  const menu = await readModule('domains/concept/ScenePanelContextMenu.tsx');
  const menuHook = await readModule(MENU_HOOK);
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
  // Only the overlay chrome stays display-only: the menu module owns the
  // model and dispatch table, the body still owns the row markup.
  assert.ok(!menu.includes('concept-scenespanel__row'));
  assert.ok(!menu.includes('concept-scenespanel__scene'));
  assert.ok(menuHook.includes('const menuModel = menu !== null && menuRow !== null'));
  assert.ok(menuHook.includes('const runRowMenu = (item: SceneTabMenuItem) => {'));
  assert.ok(!panel.includes('const runRowMenu ='));
  assert.ok(panel.includes('menu={menuModel}'));
  assert.ok(panel.split('\n').length < 1000, 'body stays under the code-file ceiling');
  assert.ok(menu.split('\n').length < 1000, 'overlay stays under the code-file ceiling');
  assert.ok(menuHook.split('\n').length < 1000, 'menu hook stays under the code-file ceiling');
});

test('the body keeps the shared Scenes state and the overlay only owns placement', async () => {
  const panel = await readModule(PANEL);
  const dataHook = await readModule('domains/concept/useScenesPanelData.ts');
  const menu = await readModule('domains/concept/ScenePanelContextMenu.tsx');
  const playback = await readModule('domains/concept/useScenesPlayback.ts');
  const menuHook = await readModule(MENU_HOOK);
  const renameHook = await readModule('domains/concept/useScenePanelRename.ts');

  // The overlay owns only its placement and active-row index state.
  const menuStateCalls = (menu.match(/useState[(<]/g) ?? []).length;
  assert.equal(menuStateCalls, 2);
  for (const needle of [
    'const [placed, setPlaced] = useState<',
    'const [activeIndex, setActiveIndex] = useState(-1);',
  ]) {
    assert.ok(menu.includes(needle), needle);
  }

  // The panel state owners stay in the body, the menu and delete confirmation
  // state and handlers live in the menu hook, and playback state and
  // timer/ref ownership sits in its hook.
  for (const needle of [
    'useSyncExternalStore(',
    "import { useScenesPanelData, useScenesPanelRead } from './useScenesPanelData.ts';",
    '} = useScenesPanelData();',
    'useScenesPanelRead({',
    "import { useScenesPlayback } from './useScenesPlayback.ts';",
    '} = useScenesPlayback({',
    "import { useScenePanelMenu, useScenePanelMenuState } from './useScenePanelMenu.ts';",
    '} = useScenePanelMenuState();',
    '} = useScenePanelMenu({',
    "import { useScenePanelRename } from './useScenePanelRename.ts';",
    '} = useScenePanelRename({',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  for (const needle of [
    'const [pending, setPending] = useState<PendingSceneAction | null>(null);',
    'const [problem, setProblem] = useState<ScenePanelProblem | null>(null);',
    'const readSequenceRef = useRef(0);',
    'readScenes(invoke)',
    'const sequence = readSequenceRef.current + 1;',
    'let live = true;',
    'return () => { live = false; };',
  ]) {
    assert.ok(dataHook.includes(needle), needle);
  }
  for (const needle of [
    'const [renaming, setRenaming] = useState<string | null>(null);',
    "const [renameDraft, setRenameDraft] = useState('');",
    'const [renameProblem, setRenameProblem] = useState<SceneRenameProblem | null>(null);',
  ]) {
    assert.ok(renameHook.includes(needle), needle);
  }
  for (const needle of [
    'const [menu, setMenu] = useState<ScenePanelMenuState | null>(null);',
    'const [confirmDelete, setConfirmDelete] = useState<string | null>(null);',
    'const requestDeleteConfirm = (rowName: string) => {',
    'const cancelDeleteConfirm = () => {',
    'const dismissRowMenu = (restoreFocus: boolean) => {',
    'const openRowMenu = (rowName: string, event: MouseEvent<HTMLLIElement>) => {',
    'const openRowMenuByKey = (rowName: string, event: KeyboardEvent<HTMLButtonElement>): boolean => {',
    'const runRowMenu = (item: SceneTabMenuItem) => {',
    'const runDeleteConfirm = (rowName: string) => {',
  ]) {
    assert.ok(menuHook.includes(needle), needle);
  }
  for (const needle of [
    'const [confirmDelete, setConfirmDelete] = useState<string | null>(null);',
    'const [menu, setMenu] = useState<ScenePanelMenuState | null>(null);',
    'const dismissRowMenu = (restoreFocus: boolean) => {',
    'const openRowMenu = (rowName: string, event: React.MouseEvent<HTMLLIElement>) => {',
    'const runRowMenu = (item: SceneTabMenuItem) => {',
  ]) {
    assert.ok(!panel.includes(needle), `body must not keep ${needle}`);
  }
  for (const needle of [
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
    'const clearPlayTimer = () => {',
    'const stopPlayback = () => {',
    'const scheduleNextPlayStep = () => {',
    'const submitPlayStep = () => {',
    'const startPlayback = () => {',
    "document.addEventListener('pointerdown', onPointerDown, true);",
    'window.clearTimeout(playTimerRef.current);',
    'scenePlayDelayTimeoutMs(playDelayRef.current)',
  ]) {
    assert.ok(playback.includes(needle), needle);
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

test('the play interval control keeps its own state and the body binds it next to Play (round 150)', async () => {
  const panel = await readModule('domains/concept/ConceptScenesPanel.tsx');
  const menuHook = await readModule(MENU_HOOK);
  const renameHook = await readModule('domains/concept/useScenePanelRename.ts');
  const actions = await readModule('domains/concept/ScenesPanelActions.tsx');
  const component = await readModule('domains/concept/ScenePlayInterval.tsx');
  const delay = await readModule('domains/concept/scene-play-delay.ts');
  const playback = await readModule('domains/concept/useScenesPlayback.ts');

  // The body keeps the public entry and binds the playback hook; the hook owns
  // the interval owner hook and the actions view mounts the display component
  // in the same Play/Update slot.
  assert.match(panel, /export function ScenesBody\(\)/);
  assert.ok(panel.includes("import { useScenesPlayback } from './useScenesPlayback.ts';"));
  assert.ok(playback.includes("import { useScenePlayInterval } from './ScenePlayInterval.tsx';"));
  assert.ok(playback.includes('} = useScenePlayInterval();'));
  assert.ok(actions.includes("import { ScenePlayInterval } from './ScenePlayInterval.tsx';"));
  for (const needle of [
    'ref: playDelayRef,',
    'scenePlayDelayTimeoutMs(playDelayRef.current)',
  ]) {
    assert.ok(playback.includes(needle), needle);
  }
  for (const needle of [
    'playing={playing}',
    'playDelayDraft={playDelayDraft}',
    'playDelayError={playDelayError}',
    'changePlayDelay={changePlayDelay}',
    'normalizePlayDelayDraft={normalizePlayDelayDraft}',
    'playDelayKeyDown={playDelayKeyDown}',
    'resetPlayDelay={resetPlayDelay}',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  for (const needle of [
    '<ScenePlayInterval',
    'draft={playDelayDraft}',
    'error={playDelayError}',
    'disabled={playing}',
    'onChange={changePlayDelay}',
    'onBlur={normalizePlayDelayDraft}',
    'onKeyDown={playDelayKeyDown}',
    'onReset={resetPlayDelay}',
  ]) {
    assert.ok(actions.includes(needle), needle);
  }
  assert.ok(
    actions.indexOf('className="concept-scenespanel__play"')
      < actions.indexOf('<ScenePlayInterval'),
  );
  assert.ok(
    actions.indexOf('<ScenePlayInterval')
      < actions.indexOf('className="concept-scenespanel__update"'),
  );
  assert.ok(!panel.includes('className="concept-scenespanel__play-interval"'), 'field markup moved out');
  assert.ok(!actions.includes('className="concept-scenespanel__play-interval"'),
    'the interval field markup still lives in its own module');
  assert.ok(!panel.includes('const [playDelayMs, setPlayDelayMs]'), 'interval state moved out');

  // The new module has named exports for the owner hook and its display view.
  assert.match(component, /export function ScenePlayInterval\(/);
  assert.match(component, /export function useScenePlayInterval\(/);
  assert.ok(component.includes(
    'const playDelayMs = useSyncExternalStore(\n    subscribeScenePlayDelay,\n    getScenePlayDelayMs,\n    getScenePlayDelayMs,\n  );',
  ));
  assert.ok(component.includes('const [playDelayDraft, setPlayDelayDraft] = useState('));
  assert.ok(component.includes('const [playDelayError, setPlayDelayError] = useState(false);'));
  assert.ok(component.includes('const playDelayRef = useRef(playDelayMs);'));
  assert.ok(component.includes('const [syncedDelayMs, setSyncedDelayMs] = useState(playDelayMs);'));
  assert.ok(component.includes('playDelayRef.current = playDelayMs;'));
  for (const handler of [
    'const changePlayDelay = (raw: string) => {',
    'const normalizePlayDelayDraft = () => {',
    'const playDelayKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {',
    'const resetPlayDelay = () => {',
  ]) {
    assert.ok(component.includes(handler), handler);
  }

  // Its whole import set is the i18n hook, the local delay helper and React:
  // it cannot reach the body, the command funnel or the active store.
  const componentImports = [...component.matchAll(/from ['"]([^'"]+)['"]/g)]
    .map(match => match[1]);
  assert.deepEqual([...new Set(componentImports)].sort(), [
    '../../context.ts',
    './scene-play-delay.ts',
    'react',
  ]);
  assert.doesNotMatch(component, /from ['"][^'"]*ConceptScenesPanel/);
  assert.doesNotMatch(component, /from ['"][^'"]*ScenePanelContextMenu/);
  assert.ok(!component.includes('useShell'));
  assert.ok(!component.includes('shell.'));
  assert.ok(!component.includes('submitAction'));
  assert.ok(!component.includes('invoke('));
  assert.ok(!component.includes('setActiveScene'));
  assert.ok(!component.includes('readScenes'));
  assert.ok(!component.includes('localStorage'));
  assert.ok(!component.includes('sessionStorage'));
  assert.ok(!component.includes('window.setTimeout'));
  assert.ok(!component.includes('playTimerRef'));
  assert.ok(!component.includes('playQueueRef'));
  assert.ok(!panel.includes("from './ScenePlayInterval.tsx';"), 'body does not bind the interval hook directly');
  assert.ok(!panel.includes("from './scene-play-delay.ts';"), 'body does not import the delay helper');

  // The delay helper stays below the component; no cycle through the split.
  assert.ok(!delay.includes('ScenePlayInterval'));
  assert.ok(!delay.includes('ConceptScenesPanel'));
  assert.ok(!playback.includes('ConceptScenesPanel'));
  assert.ok(!playback.includes('ScenePanelContextMenu'));

  // Every file stays under the code-file ceiling; the body keeps the round-189
  // menu-hook headroom and the new module stays small.
  const panelLines = physicalLines(panel);
  assert.ok(panelLines >= 380 && panelLines <= 450, `panel body ${panelLines} lines within 380-450`);
  assert.ok(panelLines < 1000, 'body under the code-file ceiling');
  assert.ok(physicalLines(menuHook) > 0 && physicalLines(menuHook) < 1000, 'menu hook under the code-file ceiling');
  assert.ok(physicalLines(renameHook) > 0 && physicalLines(renameHook) < 1000, 'rename hook under the code-file ceiling');
  assert.ok(component.split('\n').length < 1000, 'interval component stays under the code-file ceiling');
  assert.ok(playback.split('\n').length < 1000, 'playback hook stays under the code-file ceiling');
});
