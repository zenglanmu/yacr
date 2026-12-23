// Concept Scenes panel playback split structure (round 187).
//
// Play Animation's session-local state, timer/queue, cleanup effects and the
// bound Play interval control live in `useScenesPlayback.ts`; the Scenes body
// keeps its public entry, the one command funnel, every panel state and the
// menu/keyboard/rename/delete handlers. This suite pins the new module's
// exports, its exact import set, the body's import and call, the state
// ownership, the timer/cleanup order and the line budget so the split cannot
// drift back into the body or introduce a second funnel, store or copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

const PANEL = 'domains/concept/ConceptScenesPanel.tsx';
const PLAYBACK = 'domains/concept/useScenesPlayback.ts';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bhost\b|宿主|stub/i;

function physicalLines(source: string): number {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source: string): string[] {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

test('the playback hook is a named module imported and used by ScenesBody', async () => {
  const panel = await readModule(PANEL);
  const playback = await readModule(PLAYBACK);
  const displayBodies = await readModule('domains/ui/tray-display-bodies.tsx');
  const dispatcher = await readModule('domains/ui/tray-body.tsx');

  assert.match(playback, /export function useScenesPlayback\(/);
  assert.ok(playback.includes('interface ScenesPlaybackOptions {'));
  assert.ok(panel.includes("import { useScenesPlayback } from './useScenesPlayback.ts';"));
  assert.match(panel, /export function ScenesBody\(\)/);
  assert.ok(panel.includes('} = useScenesPlayback({'));
  assert.equal(panel.split('useScenesPlayback(').length - 1, 1, 'body binds the hook once');
  assert.ok(!panel.includes('export function useScenesPlayback('), 'hook is not redefined in the body');

  // The tray display chain still reaches the same named body export.
  assert.ok(displayBodies.includes("export { ScenesBody } from '../concept/ConceptScenesPanel.tsx';"));
  assert.match(dispatcher, /import \{[^}]*ScenesBody[^}]*\} from '\.\/tray-display-bodies\.tsx';/);
  assert.match(dispatcher, /case 'scenes': return <ScenesBody \/>;/);
});

test('the playback hook imports only the interval hook, delay helper, scene order and React types', async () => {
  const playback = await readModule(PLAYBACK);

  assert.deepEqual(importSet(playback), [
    './ScenePlayInterval.tsx',
    './active-scene.ts',
    './scene-play-delay.ts',
    './scenes-panel.ts',
    './scenes.ts',
    'react',
  ]);
  for (const match of playback.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
    assert.match(match[1], /\.(ts|tsx)$/, `explicit ${match[1]}`);
  }
  for (const needle of [
    "import type { ActiveSceneSnapshot } from './active-scene.ts';",
    "import type { SceneRow } from './scenes.ts';",
    "import type { ScenePanelAction } from './scenes-panel.ts';",
    "import { useScenePlayInterval } from './ScenePlayInterval.tsx';",
    "import { scenePlayDelayTimeoutMs } from './scene-play-delay.ts';",
    "import { scenePlayOrder } from './scenes-panel.ts';",
  ]) {
    assert.ok(playback.includes(needle), needle);
  }

  // No cycle back into the body or any display/helper module.
  assert.ok(!playback.includes('ConceptScenesPanel'));
  assert.ok(!playback.includes('ScenePanelContextMenu'));
  for (const name of [
    PANEL,
    'domains/concept/scenes-panel.ts',
    'domains/concept/scene-tabs.ts',
    'domains/concept/active-scene.ts',
    'domains/concept/scenes.ts',
    'domains/concept/ScenePlayInterval.tsx',
    'domains/concept/scene-play-delay.ts',
    'domains/concept/ScenesPanelHeader.tsx',
    'domains/concept/ScenesPanelList.tsx',
    'domains/concept/ScenesPanelActions.tsx',
    'domains/concept/ScenePanelRow.tsx',
    'domains/concept/ScenePanelContextMenu.tsx',
    'domains/concept/useScenePanelMenu.ts',
    'domains/concept/useScenePanelRename.ts',
  ]) {
    const source = await readModule(name);
    if (name === PANEL) {
      assert.ok(source.includes('useScenesPlayback'), `${name}: binds the hook`);
    } else {
      assert.ok(!source.includes('useScenesPlayback'), `${name}: no cycle to playback`);
    }
  }
});

test('state ownership stays with the body and the hook adds no command, IPC, storage, copy or stylesheet', async () => {
  const panel = await readModule(PANEL);
  const dataHook = await readModule('domains/concept/useScenesPanelData.ts');
  const playback = await readModule(PLAYBACK);
  const menuHook = await readModule('domains/concept/useScenePanelMenu.ts');
  const renameHook = await readModule('domains/concept/useScenePanelRename.ts');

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
    'const documentRef = useRef<string | null>(documentLabel);',
    'const clearPlayTimer = () => {',
    'const stopPlayback = () => {',
    'const scheduleNextPlayStep = () => {',
    'const submitPlayStep = () => {',
    'const startPlayback = () => {',
    '} = useScenePlayInterval();',
  ]) {
    assert.ok(playback.includes(needle), needle);
  }
  for (const needle of [
    'const [playing, setPlaying]',
    'const playingRef = useRef',
    'const playTimerRef =',
    'const playQueueRef =',
    'const playIndexRef =',
    'const playAwaitingRef =',
    'const playConfirmedRef =',
    'const playSubmitRef =',
    'const playDocumentRef =',
    'const sceneNamesRef =',
    'const documentRef =',
    'const clearPlayTimer =',
    'const stopPlayback = () => {',
    'const scheduleNextPlayStep = () => {',
    'const submitPlayStep = () => {',
    'const startPlayback = () => {',
    'window.setTimeout',
    'window.clearTimeout',
    'useScenePlayInterval',
    'scenePlayDelayTimeoutMs',
  ]) {
    assert.ok(!panel.includes(needle), `panel must not keep ${needle}`);
  }
  for (const needle of [
    "import { useScenesPanelData, useScenesPanelRead } from './useScenesPanelData.ts';",
    '} = useScenesPanelData();',
    'useScenesPanelRead({',
    'const submitAction = (kind: ScenePanelAction, rawName: string, rawTarget?: string): boolean => {',
    'submitActionRef.current = submitAction;',
    "import { useScenePanelMenu, useScenePanelMenuState } from './useScenePanelMenu.ts';",
    '} = useScenePanelMenuState();',
    '} = useScenePanelMenu({',
    "import { useScenePanelRename } from './useScenePanelRename.ts';",
    '} = useScenePanelRename({',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  for (const needle of [
    'const [state, setState] = useState<ScenesState>',
    'const [pending, setPending] = useState<PendingSceneAction | null>(null);',
    'const [problem, setProblem] = useState<ScenePanelProblem | null>(null);',
    'readScenes(invoke)',
  ]) {
    assert.ok(dataHook.includes(needle), needle);
  }
  for (const needle of [
    "const [name, setName] = useState('');",
    'const [renaming, setRenaming] = useState<string | null>(null);',
  ]) {
    assert.ok(renameHook.includes(needle), needle);
  }
  for (const needle of [
    'const [confirmDelete, setConfirmDelete] = useState<string | null>(null);',
    'const [menu, setMenu] = useState<ScenePanelMenuState | null>(null);',
    'const openRowMenuByKey = (rowName: string, event: KeyboardEvent<HTMLButtonElement>): boolean => {',
    'const dismissRowMenu = (restoreFocus: boolean) => {',
    'const runRowMenu = (item: SceneTabMenuItem) => {',
  ]) {
    assert.ok(menuHook.includes(needle), needle);
  }
  for (const needle of [
    'const [confirmDelete, setConfirmDelete] = useState<string | null>(null);',
    'const [menu, setMenu] = useState<ScenePanelMenuState | null>(null);',
    'const openRowMenuByKey =',
    'const dismissRowMenu =',
    'const runRowMenu =',
  ]) {
    assert.ok(!panel.includes(needle), `body must not keep ${needle}`);
  }
  for (const forbidden of [
    'setMenu',
    'setConfirmDelete',
    'setRenaming',
    'setRenameDraft',
    'setRenameProblem',
    'setProblem',
    'setPending',
    'setState',
    'setName',
    'setNonce',
  ]) {
    assert.ok(!playback.includes(forbidden), `hook must not ${forbidden}`);
  }
  assert.ok(playback.includes('onStart();'), 'start clears panel editors through the callback');

  // No new command, IPC, storage access, copy, stylesheet or product word.
  for (const forbidden of [
    'useShell',
    'shell.',
    'submitCommand',
    'submitAction(',
    'readScenes',
    'invoke(',
    'runCommand',
    'cad_command',
    'SCENE ',
    'localStorage',
    'sessionStorage',
    'setScenePlayDelayMs',
    'readStoredScenePlayDelayMs',
    'writeStoredScenePlayDelayMs',
    'parseScenePlayDelayInput',
    'SCENE_PLAY_DELAY_STORAGE_KEY',
    'useI18n',
    '.css',
    'className',
    'document.createElement',
    'fetch(',
    'SketchUp',
    'Trimble',
  ]) {
    assert.ok(!playback.includes(forbidden), `hook must not ${forbidden}`);
  }
  assert.doesNotMatch(playback, BANNED);
  assert.doesNotMatch(playback, /\bt\(/, 'hook renders no translated copy');
  assert.doesNotMatch(playback, /[\u4e00-\u9fff]/);
});

test('the hook preserves the timer, cleanup, start and settle ordering', async () => {
  const panel = await readModule(PANEL);
  const playback = await readModule(PLAYBACK);

  const schedule = playback.slice(
    playback.indexOf('const scheduleNextPlayStep = () => {'),
    playback.indexOf('// A click outside'),
  );
  assert.ok(schedule.includes('if (playIndexRef.current >= playQueueRef.current.length) {'));
  assert.ok(schedule.indexOf('stopPlayback();') < schedule.indexOf('window.setTimeout('));
  assert.ok(schedule.includes('playSubmitRef.current();'));
  assert.ok(schedule.includes('scenePlayDelayTimeoutMs(playDelayRef.current)'));

  const pointer = playback.indexOf("document.addEventListener('pointerdown', onPointerDown, true);");
  const unmount = playback.indexOf('// Unmounting (closing the tray)');
  const active = playback.indexOf('// Another surface');
  assert.ok(pointer > 0 && pointer < unmount && unmount < active, 'pointer, unmount and active effects stay in order');

  const start = playback.slice(
    playback.indexOf('const startPlayback = () => {'),
    playback.indexOf('\n  return {'),
  );
  assert.ok(start.indexOf('clearPlayTimer();') < start.indexOf('onStart();'));
  assert.ok(start.indexOf('onStart();') < start.indexOf('playQueueRef.current = scenePlayOrder(scenes, active);'));
  assert.ok(start.indexOf('playQueueRef.current = scenePlayOrder(scenes, active);') < start.indexOf('playingRef.current = true;'));
  assert.ok(start.indexOf('playingRef.current = true;') < start.indexOf('setPlaying(true);'));
  assert.ok(start.indexOf('setPlaying(true);') < start.indexOf('submitPlayStep();'));

  const restore = panel.slice(
    panel.indexOf("if (current.kind === 'restore') {"),
    panel.indexOf("if (current.kind === 'update') {"),
  );
  assert.ok(restore.indexOf('playAwaitingRef.current = null;') < restore.indexOf('setActiveScene(documentLabel, current.name);'));
  assert.ok(restore.indexOf('setActiveScene(documentLabel, current.name);') < restore.indexOf('scheduleNextPlayStep();'));
  assert.ok(restore.includes('} else if (playingRef.current) {\n        stopPlayback();'));
});

test('both split files stay within the line budget and the hook returns the interval bindings', async () => {
  const panel = await readModule(PANEL);
  const playback = await readModule(PLAYBACK);

  const panelLines = physicalLines(panel);
  assert.ok(panelLines >= 380 && panelLines <= 450, `panel ${panelLines} lines within 380-450`);
  assert.ok(panelLines < 1000, 'panel under the code-file ceiling');
  const playbackLines = physicalLines(playback);
  assert.ok(playbackLines > 0 && playbackLines < 1000, `playback ${playbackLines} lines under the code-file ceiling`);

  for (const needle of [
    '    playing,',
    '    playingRef,',
    '    playAwaitingRef,',
    '    playConfirmedRef,',
    '    startPlayback,',
    '    stopPlayback,',
    '    scheduleNextPlayStep,',
    '    playDelayDraft,',
    '    playDelayError,',
    '    changePlayDelay,',
    '    normalizePlayDelayDraft,',
    '    playDelayKeyDown,',
    '    resetPlayDelay,',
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
    'onTogglePlay={playing ? stopPlayback : startPlayback}',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
});
