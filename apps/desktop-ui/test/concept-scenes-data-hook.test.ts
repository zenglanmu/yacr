// Concept Scenes panel read-state and read-effect hook split (round 191).
//
// The refresh nonce, read state, in-flight request, problem, read-sequence and
// pending refs and the `readScenes(invoke)` effect live in
// `useScenesPanelData.ts`; the panel body keeps the one command funnel,
// restore settlement, playback, menu, rename, selection, row keyboard and JSX.
// This suite pins the hook exports and call placement, the exact import set,
// the no-cycle rule, the state/effect ownership, the read-effect ordering and
// cleanup, the line budget and the absence of a second command, IPC, storage,
// copy or stylesheet.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

const PANEL = 'domains/concept/ConceptScenesPanel.tsx';
const DATA = 'domains/concept/useScenesPanelData.ts';
const CODE_BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

function physicalLines(source: string): number {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source: string): string[] {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

function withoutComments(source: string): string {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

test('the read-state and read-effect hooks are named modules imported and used by ScenesBody', async () => {
  const panel = await readModule(PANEL);
  const data = await readModule(DATA);
  const displayBodies = await readModule('domains/ui/tray-display-bodies.tsx');
  const dispatcher = await readModule('domains/ui/tray-body.tsx');

  assert.match(data, /export function useScenesPanelData\(/);
  assert.match(data, /export function useScenesPanelRead\(/);
  assert.ok(data.includes('interface ScenesPanelReadOptions {'));
  assert.ok(data.includes('export type ScenesState ='));
  assert.ok(data.includes('export interface PendingSceneAction {'));
  assert.ok(data.includes('export interface ScenePanelProblem {'));

  assert.ok(panel.includes("import { useScenesPanelData, useScenesPanelRead } from './useScenesPanelData.ts';"));
  assert.ok(panel.includes("import type { PendingSceneAction } from './useScenesPanelData.ts';"));
  assert.match(panel, /export function ScenesBody\(\)/);
  assert.ok(panel.includes('} = useScenesPanelData();'));
  assert.ok(panel.includes('useScenesPanelRead({'));
  assert.equal(panel.split('useScenesPanelData(').length - 1, 1, 'body binds the state hook once');
  assert.equal(panel.split('useScenesPanelRead(').length - 1, 1, 'body binds the read hook once');
  assert.ok(!panel.includes('export function useScenesPanelData('), 'state hook is not redefined');
  assert.ok(!panel.includes('export function useScenesPanelRead('), 'read hook is not redefined');

  // The tray chain still reaches the same named body export.
  assert.ok(displayBodies.includes("export { ScenesBody } from '../concept/ConceptScenesPanel.tsx';"));
  assert.match(dispatcher, /import \{[^}]*ScenesBody[^}]*\} from '\.\/tray-display-bodies\.tsx';/);
  assert.match(dispatcher, /case 'scenes': return <ScenesBody \/>;/);

  // The state hook sits with the old state slots before the editing gate and
  // playback; the read hook registers its effect at the original read-effect
  // position, after the document reset and before the menu close and settle.
  const dataAt = panel.indexOf('} = useScenesPanelData();');
  const editingAt = panel.indexOf('const editing = renaming !== null || confirmDelete !== null || menu !== null;');
  const playbackAt = panel.indexOf('} = useScenesPlayback({');
  assert.ok(dataAt > 0 && dataAt < editingAt && editingAt < playbackAt,
    'the state hook feeds the editing gate before playback');
  const documentResetAt = panel.indexOf('// A new drawing starts with no local selection');
  const readAt = panel.indexOf('useScenesPanelRead({');
  const menuAt = panel.indexOf('} = useScenePanelMenu({');
  const settleAt = panel.indexOf('// Settle the in-flight request');
  const noDocumentAt = panel.indexOf("return <p className=\"concept-panel__hint\">");
  assert.ok(
    documentResetAt > 0 && documentResetAt < readAt && readAt < menuAt
      && menuAt < settleAt && settleAt < noDocumentAt,
    'document reset, read, menu close and settle effects keep their order',
  );

  // The read hook receives the body-owned refs/setters and data dependencies.
  for (const needle of [
    '    documentLabel, entityCount, commandCount, nonce,',
    '    readSequenceRef, pendingRef, setState, setPending, setProblem,',
    '    playingRef, stopPlayback, finishRename,',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
});

test('the data hook imports only the shared helpers, active store, context type, host read and React', async () => {
  const data = await readModule(DATA);

  assert.deepEqual(importSet(data), [
    '../../context.ts',
    '../../host/invoke.ts',
    './active-scene.ts',
    './scene-tabs.ts',
    './scenes-panel.ts',
    './scenes.ts',
    'react',
  ]);
  for (const match of data.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
    assert.match(match[1], /\.(ts|tsx)$/, `explicit ${match[1]}`);
  }
  for (const needle of [
    "import { useEffect, useRef, useState } from 'react';",
    "import type { Dispatch, SetStateAction } from 'react';",
    "import type { ShellStatus } from '../../context.ts';",
    "import { invoke } from '../../host/invoke.ts';",
    "import { findSceneName, sceneRenameStoredName } from './scene-tabs.ts';",
    "import type { SceneTabsBaseline } from './scene-tabs.ts';",
    "import { readScenes } from './scenes.ts';",
    "import type { ScenesAnswer } from './scenes.ts';",
    "import { renameActiveScene, setActiveScene, syncActiveSceneScenes } from './active-scene.ts';",
    "import type { ScenePanelAction, ScenePanelActionFailure } from './scenes-panel.ts';",
  ]) {
    assert.ok(data.includes(needle), needle);
  }
  assert.doesNotMatch(data, /^import React/m, 'no default React import');
  const code = withoutComments(data);
  for (const forbidden of [
    'ConceptScenesPanel',
    'ScenePanelContextMenu',
    'ScenePanelRow',
    'ScenesPanelList',
    'ScenesPanelHeader',
    'ScenesPanelActions',
    'ScenePlayInterval',
    'useScenesPlayback',
    'useScenePanelMenu',
    'useScenePanelRename',
    'scene-row-focus',
    '.css',
    'useI18n',
    'useShell',
  ]) {
    assert.ok(!code.includes(forbidden), `data hook must not mention ${forbidden}`);
  }

  // No helper, store, display view, playback, menu or rename module imports
  // the data hook back, so the split cannot form a cycle.
  for (const name of [
    'domains/concept/scene-tabs.ts',
    'domains/concept/scenes-panel.ts',
    'domains/concept/scenes.ts',
    'domains/concept/active-scene.ts',
    'domains/concept/scene-row-focus.ts',
    'domains/concept/ScenePanelContextMenu.tsx',
    'domains/concept/ScenePanelRow.tsx',
    'domains/concept/ScenesPanelList.tsx',
    'domains/concept/ScenesPanelHeader.tsx',
    'domains/concept/ScenesPanelActions.tsx',
    'domains/concept/ScenePlayInterval.tsx',
    'domains/concept/useScenesPlayback.ts',
    'domains/concept/useScenePanelMenu.ts',
    'domains/concept/useScenePanelRename.ts',
    'domains/concept/useSceneTabMenu.ts',
    'context.ts',
  ]) {
    const source = await readModule(name);
    assert.ok(!source.includes('useScenesPanelData'), `${name}: no cycle to the data hook`);
  }
  assert.ok((await readModule(PANEL)).includes('useScenesPanelData'));
});

test('read state ownership moves to the data hook and the body keeps the funnel and settlement', async () => {
  const panel = await readModule(PANEL);
  const data = await readModule(DATA);

  // The data hook owns the refresh nonce, read state, pending request, problem
  // and both refs; it wires the pending ref to each rendered value.
  for (const needle of [
    'const [nonce, setNonce] = useState(0);',
    "const [state, setState] = useState<ScenesState>({ phase: 'ready', answer: null, reason: '' });",
    'const [pending, setPending] = useState<PendingSceneAction | null>(null);',
    'const [problem, setProblem] = useState<ScenePanelProblem | null>(null);',
    'const pendingRef = useRef<PendingSceneAction | null>(null);',
    'pendingRef.current = pending;',
    'const readSequenceRef = useRef(0);',
  ]) {
    assert.ok(data.includes(needle), needle);
  }
  for (const item of [
    '    nonce,',
    '    setNonce,',
    '    state,',
    '    setState,',
    '    pending,',
    '    setPending,',
    '    problem,',
    '    setProblem,',
    '    pendingRef,',
    '    readSequenceRef,',
  ]) {
    assert.ok(data.includes(item), `data hook returns ${item}`);
  }
  for (const forbidden of [
    "const [nonce, setNonce] = useState(0);",
    "const [state, setState] = useState<ScenesState>",
    'const [pending, setPending] = useState<PendingSceneAction | null>(null);',
    'const [problem, setProblem] = useState<ScenePanelProblem | null>(null);',
    'const pendingRef = useRef<PendingSceneAction | null>(null);',
    'const readSequenceRef = useRef(0);',
    'readScenes(invoke)',
    'readScenes(',
  ]) {
    assert.ok(!panel.includes(forbidden), `body must not keep ${forbidden}`);
  }

  // The body keeps the one command funnel and the restore/save/delete/rename
  // settlement; the read hook is passed the setters and refs it owns.
  for (const needle of [
    'const submitAction = (kind: ScenePanelAction, rawName: string, rawTarget?: string): boolean => {',
    'submitActionRef.current = submitAction;',
    'shell.submitCommand(command)',
    'pendingRef.current = null;',
    'setPending(null);',
    'setProblem(null);',
    'setNonce(value => value + 1)',
    'const acceptedPending: PendingSceneAction = { ...current, accepted: true };',
    'setPending(acceptedPending);',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  assert.equal(panel.split('shell.submitCommand(').length - 1, 1, 'one funnel site');
  assert.equal(panel.split('setPending(null);').length - 1, 5, 'document reset, settlement and host failure');
  assert.equal(panel.split('setProblem(null);').length - 1, 5, 'play start, document reset, settlement and submit');
  assert.ok(!panel.includes("invoke('cad_command'"));
  assert.ok(!panel.includes('localStorage'));
  assert.ok(!panel.includes('sessionStorage'));

  // Exact hook state ownership counts.
  assert.equal((panel.match(/\buseState[<(]/g) ?? []).length, 1, 'body keeps only the local search query state');
  assert.equal((panel.match(/\buseRef[<(]/g) ?? []).length, 1, 'body keeps only the submitAction bridge ref');
  assert.equal((panel.match(/\buseEffect\(/g) ?? []).length, 2, 'body keeps the document reset and settle effects');
  assert.equal((data.match(/\buseState[<(]/g) ?? []).length, 4, 'data hook owns four state hooks');
  assert.equal((data.match(/\buseRef[<(]/g) ?? []).length, 2, 'data hook owns two refs');
  assert.equal((data.match(/\buseEffect\(/g) ?? []).length, 1, 'data hook owns the read effect');
  assert.ok(panel.includes('useScenesPanelRead({'));
  assert.ok(!panel.includes('useScenesPanelRead()'));
});

test('the read effect preserves the sequence, liveness, error, pending settlement and cleanup order', async () => {
  const data = await readModule(DATA);

  const effectAt = data.indexOf('useEffect(() => {');
  assert.ok(effectAt > 0, 'the read effect exists');
  const effect = data.slice(effectAt);
  assert.ok(effect.includes('if (documentLabel === null) {'));
  assert.ok(effect.indexOf('if (documentLabel === null) {') < effect.indexOf('const sequence = readSequenceRef.current + 1;'));
  assert.ok(effect.indexOf('const sequence = readSequenceRef.current + 1;') < effect.indexOf('readSequenceRef.current = sequence;'));
  assert.ok(effect.indexOf('readSequenceRef.current = sequence;') < effect.indexOf('let live = true;'));
  assert.ok(effect.indexOf('let live = true;') < effect.indexOf("setState(previous => ({ phase: 'loading', answer: previous.answer, reason: '' }));"));
  assert.ok(effect.indexOf("setState(previous => ({ phase: 'loading', answer: previous.answer, reason: '' }));") < effect.indexOf('readScenes(invoke)'));
  assert.ok(effect.indexOf('readScenes(invoke)') < effect.indexOf('.then(answer => {'));
  assert.ok(effect.indexOf('.then(answer => {') < effect.indexOf('.catch((error: unknown) => {'));
  assert.equal(effect.split('readScenes(invoke)').length - 1, 1, 'one read call');
  assert.equal(effect.split('.catch((error: unknown) => {').length - 1, 1, 'one failure path');
  assert.equal(effect.split('if (!live || readSequenceRef.current !== sequence) return;').length - 1, 2, 'then and catch both race-check');

  // Document reset, success and failure state transitions.
  assert.ok(effect.includes("setState({ phase: 'ready', answer: null, reason: '' });"));
  assert.ok(effect.includes("setState({ phase: 'ready', answer, reason: '' });"));
  assert.ok(effect.includes("setState(previous => ({ phase: 'error', answer: previous.answer, reason }));"));
  assert.ok(effect.includes('const reason = error instanceof Error ? error.message : String(error);'));

  // Accepted save/delete/rename settle only from the fresh rows.
  assert.ok(effect.includes('if (current !== null && current.accepted) {'));
  assert.ok(effect.includes("if (current.kind === 'save') {"));
  assert.ok(effect.includes("} else if (current.kind === 'delete') {"));
  assert.ok(effect.includes("} else if (current.kind === 'rename' && current.renameTo !== undefined) {"));
  assert.ok(effect.includes('const stored = findSceneName(answer.scenes, current.name);'));
  assert.ok(effect.includes('const remaining = findSceneName(answer.scenes, current.name);'));
  assert.ok(effect.includes('const stored = sceneRenameStoredName(answer.scenes, current.name, current.renameTo);'));
  assert.ok(effect.includes("{ action: 'save', failure: { kind: 'unconfirmed' } }"));
  assert.ok(effect.includes("{ action: 'delete', failure: { kind: 'unconfirmed' } }"));
  assert.ok(effect.includes("{ action: 'rename', failure: { kind: 'unconfirmed' } }"));
  assert.ok(effect.includes('setActiveScene(documentLabel, stored);'));
  assert.ok(effect.includes('renameActiveScene(documentLabel, current.name, stored);'));
  assert.ok(effect.indexOf('renameActiveScene(documentLabel, current.name, stored);') < effect.indexOf('finishRename(current.name);'));
  assert.ok(effect.includes('syncActiveSceneScenes(documentLabel, answer.scenes.map(scene => scene.name));'));
  assert.ok(effect.indexOf('setState({ phase: \'ready\', answer, reason: \'\' });') < effect.indexOf('findSceneName(answer.scenes, current.name)'));

  // The failure path stops playback and reports accepted non-restore requests.
  assert.ok(effect.includes('if (playingRef.current) stopPlayback();'));
  assert.ok(effect.includes("if (current !== null && current.accepted && current.kind !== 'restore') {"));
  assert.ok(effect.includes("{ action: current.kind, failure: { kind: 'unconfirmed' } }"));
  assert.ok(effect.includes('return () => { live = false; };'));
  assert.ok(effect.includes('}, [documentLabel, entityCount, commandCount, nonce]);'));
  assert.equal(effect.split('return () => { live = false; };').length - 1, 1, 'one liveness cleanup');
});

test('the data hook adds no command, IPC, storage, copy, stylesheet or browser dialog', async () => {
  const panel = await readModule(PANEL);
  const data = await readModule(DATA);

  for (const forbidden of [
    'useShell',
    'shell.',
    'submitCommand',
    'submitAction',
    'runCommand',
    'cad_command',
    'localStorage',
    'sessionStorage',
    'useI18n',
    'className',
    '.css',
    'window.confirm',
    'window.setTimeout',
    'window.clearTimeout',
    'document.addEventListener',
    'fetch(',
    'SketchUp',
    'Trimble',
  ]) {
    assert.ok(!data.includes(forbidden), `data hook must not ${forbidden}`);
  }
  assert.doesNotMatch(withoutComments(data), /\bt\(/, 'no translated copy');
  assert.doesNotMatch(data, /[\u4e00-\u9fff]/, 'no hardcoded CJK copy');
  assert.doesNotMatch(withoutComments(data), CODE_BANNED);
  assert.doesNotMatch(panel, /[\u4e00-\u9fff]/, 'no hardcoded CJK copy');
  assert.doesNotMatch(withoutComments(panel), CODE_BANNED);
  assert.ok(!panel.includes('window.confirm'), 'no browser confirm');
  assert.ok(!panel.includes('localStorage'), 'no local persistence');
});

test('both split files stay within the line budget and keep no product terms', async () => {
  const panel = await readModule(PANEL);
  const data = await readModule(DATA);
  const menuHook = await readModule('domains/concept/useScenePanelMenu.ts');
  const renameHook = await readModule('domains/concept/useScenePanelRename.ts');
  const playback = await readModule('domains/concept/useScenesPlayback.ts');

  const panelLines = physicalLines(panel);
  assert.ok(panelLines >= 380 && panelLines <= 450, `ConceptScenesPanel.tsx is ${panelLines} lines within 380-450`);
  assert.ok(panelLines < 1000, 'panel under the code-file ceiling');
  const dataLines = physicalLines(data);
  assert.ok(dataLines > 100 && dataLines < 300, `useScenesPanelData.ts is ${dataLines} lines with headroom`);
  for (const [name, source] of [
    ['ConceptScenesPanel.tsx', panel],
    ['useScenesPanelData.ts', data],
    ['useScenePanelMenu.ts', menuHook],
    ['useScenePanelRename.ts', renameHook],
    ['useScenesPlayback.ts', playback],
  ]) {
    const lines = physicalLines(source);
    assert.ok(lines > 0 && lines < 1000, `${name}: ${lines} lines under the code-file ceiling`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
  }
});
