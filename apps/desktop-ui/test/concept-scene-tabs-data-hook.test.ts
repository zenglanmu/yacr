// Concept Scene Tabs read-state and read-effect hook split (round 192).
//
// The read state, pending action, problem, refresh nonce, refs, document and
// visibility resets, the one scene read and the transition settle effect live
// in `useSceneTabsData.ts`; the strip body keeps the inline rename, click
// queue, command funnel, focus/rename-close effects, menu hook wiring and JSX.
// This suite pins the hook exports and call placement, the exact import set,
// the no-cycle rule, the state ownership counts, the effect ordering and
// cleanup, the line budget and the absence of a second command, IPC, storage,
// copy or stylesheet.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

const TABS = 'domains/concept/ConceptSceneTabs.tsx';
const DATA = 'domains/concept/useSceneTabsData.ts';
const MENU = 'domains/concept/useSceneTabMenu.ts';
const STRIP = 'domains/concept/SceneTabStrip.tsx';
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

test('the read-state and read-effect hooks are named modules imported and used by ConceptSceneTabs', async () => {
  const tabs = await readModule(TABS);
  const data = await readModule(DATA);
  const shell = await readModule('shell/ShellChrome.tsx');

  assert.match(data, /export function useSceneTabsData\(/);
  assert.match(data, /export function useSceneTabsRead\(/);
  assert.ok(data.includes('interface SceneTabsReadOptions {'));
  assert.ok(data.includes('export interface SceneTabsData {'));
  assert.ok(data.includes('export type SceneTabsActionKind ='));
  assert.ok(data.includes('export interface PendingSceneAction {'));
  assert.ok(data.includes('export interface SceneTabsProblem {'));
  assert.ok(data.includes('export interface SceneRenameEdit {'));

  assert.ok(tabs.includes("import { useSceneTabsData, useSceneTabsRead } from './useSceneTabsData.ts';"));
  assert.ok(tabs.includes('} from \'./useSceneTabsData.ts\';'));
  assert.ok(tabs.includes('  PendingSceneAction,'));
  assert.ok(tabs.includes('  SceneRenameEdit,'));
  assert.ok(tabs.includes('  SceneTabsActionKind,'));
  assert.match(tabs, /export function ConceptSceneTabs\(\)/);
  assert.ok(tabs.includes('} = useSceneTabsData();'));
  assert.ok(tabs.includes('useSceneTabsRead({'));
  assert.equal(tabs.split('useSceneTabsData(').length - 1, 1, 'body binds the state hook once');
  assert.equal(tabs.split('useSceneTabsRead(').length - 1, 1, 'body binds the read hook once');
  assert.ok(!tabs.includes('export function useSceneTabsData('), 'state hook is not redefined');
  assert.ok(!tabs.includes('export function useSceneTabsRead('), 'read hook is not redefined');

  // The shell still mounts the same named entry.
  assert.ok(shell.includes("import { ConceptSceneTabs } from '../domains/concept/ConceptSceneTabs.tsx';"));
  assert.ok(shell.includes('<ConceptSceneTabs />'));

  // The state hook feeds the inline rename/active facts; the read hook sits
  // after the focus/unmount effects and before the rename-close effect and
  // the tab menu hook, keeping the original effect registration order.
  const markers = [
    '} = useSceneTabsData();',
    'const [rename, setRename] = useState<SceneRenameEdit | null>(null);',
    'renameInputRef.current?.focus();',
    '// A pending single-click restore must not fire after the strip goes away.',
    'useSceneTabsRead({',
    '// A row renamed or deleted elsewhere closes its inline editor; an in-flight',
    '} = useSceneTabMenu({',
    'const submitAction = (',
    'restoreActionRef.current = submitAction;',
    'if (!visible) return null;',
  ];
  let previous = -1;
  for (const marker of markers) {
    const at = tabs.indexOf(marker);
    assert.ok(at > previous, `body order: ${marker}`);
    previous = at;
  }

  // The read hook receives the body-owned rename setter, menu close callback
  // and restore-timer cleanup along with the data state and shell snapshot.
  for (const needle of [
    '    visible,',
    '    documentLabel,',
    '    commandLogLength,',
    '    refreshNonce,',
    '    status: shell.status,',
    '    commandResult: (shell.commandResult ?? null) as CadCommandResult | null,',
    '    pending,',
    '    data,',
    '    pendingRef,',
    '    readSequenceRef,',
    '    setData,',
    '    setPending,',
    '    setProblem,',
    '    setRefreshNonce,',
    '    setRename,',
    '    closeMenu: () => setMenu(null),',
    '    clearRestoreTimer,',
  ]) {
    assert.ok(tabs.includes(needle), needle);
  }

  // The hook registers its reset, read and settle effects in the original
  // document-reset -> visibility-reset -> read -> settle order.
  const dataMarkers = [
    'export function useSceneTabsRead(',
    '// A new drawing starts with no active scene, editor, timer or messages.',
    '// Hiding the strip drops an in-flight action, a pending click and its',
    '// The read: mount, document change, any executed host command (the command',
    '// Settle one in-flight action from the next fresh command/status snapshot.',
  ];
  let previousData = -1;
  for (const marker of dataMarkers) {
    const at = data.indexOf(marker);
    assert.ok(at > previousData, `data order: ${marker}`);
    previousData = at;
  }
});

test('the data hook imports only the shared helpers, active store, context type, shell read, host read and React', async () => {
  const data = await readModule(DATA);

  assert.deepEqual(importSet(data), [
    '../../cad/cad-command.ts',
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
    "import type { CadCommandResult } from '../../cad/cad-command.ts';",
    "import { readScenes } from './scenes.ts';",
    "import type { ScenesAnswer } from './scenes.ts';",
    "import type { SceneRenameProblem } from './scenes-panel.ts';",
    'findSceneName,',
    'sceneRenameStoredName,',
    'sceneTabsTransition,',
    "from './scene-tabs.ts';",
    'SceneTabsActionFailure,',
    'SceneTabsBaseline,',
    'bindActiveSceneDocument,',
    'renameActiveScene,',
    'setActiveScene,',
    'syncActiveSceneScenes,',
    "from './active-scene.ts';",
  ]) {
    assert.ok(data.includes(needle), needle);
  }
  assert.doesNotMatch(data, /^import React/m, 'no default React import');

  const code = withoutComments(data);
  for (const forbidden of [
    'ConceptSceneTabs',
    'SceneTabStrip',
    'SceneTabContextMenu',
    'useSceneTabMenu',
    'useI18n',
    'useShell',
    'shell.',
    '.css',
    'submitCommand',
    'submitAction',
    'runCommand',
  ]) {
    assert.ok(!code.includes(forbidden), `data hook must not mention ${forbidden}`);
  }

  // No helper, store, display view, menu hook or body module imports the data
  // hook back, so the split cannot form a cycle.
  for (const name of [
    'domains/concept/scene-tabs.ts',
    'domains/concept/scenes.ts',
    'domains/concept/scenes-panel.ts',
    'domains/concept/active-scene.ts',
    'domains/concept/SceneTabStrip.tsx',
    'domains/concept/SceneTabContextMenu.tsx',
    'domains/concept/useSceneTabMenu.ts',
    'context.ts',
    'host/invoke.ts',
  ]) {
    const source = await readModule(name);
    assert.ok(!source.includes('useSceneTabsData'), `${name}: no cycle to the data hook`);
  }
  assert.ok((await readModule(TABS)).includes('useSceneTabsData'));
});

test('read state ownership moves to the data hook and the body keeps the funnel, rename and handlers', async () => {
  const tabs = await readModule(TABS);
  const data = await readModule(DATA);
  const menuHook = await readModule(MENU);

  // The data hook owns the read state, pending action, problem, refresh nonce
  // and both data refs; it wires the pending ref to each rendered value.
  for (const needle of [
    "const [data, setData] = useState<SceneTabsData>({ phase: 'idle', answer: null, reason: '' });",
    'const [pending, setPending] = useState<PendingSceneAction | null>(null);',
    'const [problem, setProblem] = useState<SceneTabsProblem | null>(null);',
    'const [refreshNonce, setRefreshNonce] = useState(0);',
    'const pendingRef = useRef<PendingSceneAction | null>(null);',
    'pendingRef.current = pending;',
    'const readSequenceRef = useRef(0);',
  ]) {
    assert.ok(data.includes(needle), needle);
  }
  for (const item of [
    '    data,',
    '    setData,',
    '    pending,',
    '    setPending,',
    '    problem,',
    '    setProblem,',
    '    refreshNonce,',
    '    setRefreshNonce,',
    '    pendingRef,',
    '    readSequenceRef,',
  ]) {
    assert.ok(data.includes(item), `data hook returns ${item}`);
  }
  for (const forbidden of [
    "const [data, setData] = useState",
    "const [pending, setPending] = useState",
    "const [problem, setProblem] = useState",
    "const [refreshNonce, setRefreshNonce] = useState(0)",
    'const pendingRef = useRef',
    'const readSequenceRef = useRef',
    'readScenes(invoke)',
    'readScenes(',
    'sceneTabsTransition(',
    'findSceneName(',
    'sceneRenameStoredName(',
    'bindActiveSceneDocument(',
    'setActiveScene(',
    'renameActiveScene(',
    'syncActiveSceneScenes(',
  ]) {
    assert.ok(!tabs.includes(forbidden), `body must not keep ${forbidden}`);
  }

  // The body keeps the inline rename state, timer/bridge/input refs, the one
  // command funnel, the restore queue and the rename/restore handlers.
  for (const needle of [
    'const [rename, setRename] = useState<SceneRenameEdit | null>(null);',
    'const restoreTimerRef = useRef<number | null>(null);',
    'const restoreActionRef = useRef<',
    'const renameInputRef = useRef<HTMLInputElement | null>(null);',
    'const activeSnapshot = useSyncExternalStore(',
    'const active = activeSceneNameFor(documentLabel, activeSnapshot);',
    'const submitAction = (',
    'pendingRef.current = nextPending;',
    'setPending(nextPending);',
    'setProblem(null);',
    'sceneTabsBaseline(',
    'shell.submitCommand(command)',
    'const queueRestore = (name: string, detail: number) => {',
    'const beginRename = (name: string) => {',
    'const cancelRename = () => {',
    'const submitRename = () => {',
    'const changeRenameDraft = (value: string) => {',
    'const renameBlur = () => {',
    'const addScene = () => {',
    'if (!visible) return null;',
  ]) {
    assert.ok(tabs.includes(needle), needle);
  }
  assert.ok(tabs.includes('if (pending !== null && pending.kind === \'rename\') return;'));
  assert.ok(tabs.includes('if (!data.answer.scenes.some(scene => scene.name === rename.from)) setRename(null);'));
  assert.equal(tabs.split('shell.submitCommand(').length - 1, 1, 'one funnel site');
  assert.ok(!tabs.includes("invoke('cad_command'"));
  assert.ok(!tabs.includes('localStorage'));
  assert.ok(!tabs.includes('sessionStorage'));

  // Exact hook ownership counts; the split keeps the six state components,
  // five refs and eight effects that existed before it.
  assert.equal((tabs.match(/\buseState(?:<|\()/g) ?? []).length, 1, 'body keeps only the inline rename state');
  assert.equal((data.match(/\buseState(?:<|\()/g) ?? []).length, 4, 'data hook owns four state hooks');
  assert.equal((menuHook.match(/\buseState(?:<|\()/g) ?? []).length, 1, 'menu hook owns one state hook');
  assert.equal((tabs.match(/\buseRef(?:<|\()/g) ?? []).length, 3, 'body keeps three refs');
  assert.equal((data.match(/\buseRef(?:<|\()/g) ?? []).length, 2, 'data hook owns two refs');
  assert.equal((menuHook.match(/\buseRef(?:<|\()/g) ?? []).length, 0, 'menu hook owns no refs');
  assert.equal((tabs.match(/\buseEffect\(/g) ?? []).length, 3, 'body keeps focus, unmount and rename-close effects');
  assert.equal((data.match(/\buseEffect\(/g) ?? []).length, 4, 'data hook owns reset, visibility, read and settle effects');
  assert.equal((menuHook.match(/\buseEffect\(/g) ?? []).length, 1, 'menu hook keeps the vanished-row close effect');
  assert.equal((tabs.match(/\buseSyncExternalStore\(/g) ?? []).length, 1, 'one active-store read');
  assert.equal(
    (tabs.match(/\buseState(?:<|\()/g) ?? []).length
      + (data.match(/\buseState(?:<|\()/g) ?? []).length
      + (menuHook.match(/\buseState(?:<|\()/g) ?? []).length
      + ((await readModule(STRIP)).match(/\buseState(?:<|\()/g) ?? []).length,
    6,
    'the split keeps exactly the six existing state components',
  );
});

test('the reset, read and settle effects preserve order, dependencies, branches and cleanup', async () => {
  const data = await readModule(DATA);
  const tabs = await readModule(TABS);

  // Data hook state/ref declaration order stays the same before the split.
  const stateMarkers = [
    'const [data, setData] = useState<SceneTabsData>',
    'const [pending, setPending] = useState<PendingSceneAction | null>(null);',
    'const [problem, setProblem] = useState<SceneTabsProblem | null>(null);',
    'const [refreshNonce, setRefreshNonce] = useState(0);',
    'const pendingRef = useRef<PendingSceneAction | null>(null);',
    'pendingRef.current = pending;',
    'const readSequenceRef = useRef(0);',
    'export function useSceneTabsRead(',
  ];
  let previousState = -1;
  for (const marker of stateMarkers) {
    const at = data.indexOf(marker);
    assert.ok(at > previousState, `state order: ${marker}`);
    previousState = at;
  }

  // Document reset and visibility reset keep their exact clears and deps.
  const resetAt = data.indexOf('// A new drawing starts with no active scene, editor, timer or messages.');
  const hideAt = data.indexOf('// Hiding the strip drops an in-flight action, a pending click and its');
  const readAt = data.indexOf('// The read: mount, document change, any executed host command (the command');
  const settleAt = data.indexOf('// Settle one in-flight action from the next fresh command/status snapshot.');
  assert.ok(resetAt > 0 && resetAt < hideAt && hideAt < readAt && readAt < settleAt);
  const resets = data.slice(resetAt, readAt);
  for (const needle of [
    'pendingRef.current = null;',
    'setPending(null);',
    'bindActiveSceneDocument(documentLabel);',
    'setProblem(null);',
    'setRename(null);',
    'closeMenu();',
    'clearRestoreTimer();',
    "setData({ phase: 'idle', answer: null, reason: '' });",
    '}, [documentLabel]);',
    'if (visible) return;',
    '}, [visible]);',
  ]) {
    assert.ok(resets.includes(needle), needle);
  }
  assert.equal(resets.split('closeMenu();').length - 1, 2, 'both resets close the menu');
  assert.equal(resets.split('clearRestoreTimer();').length - 1, 2, 'both resets drop the click timer');
  assert.equal(resets.split('setRename(null);').length - 1, 2, 'both resets clear the inline editor');

  // Read effect: sequence, liveness, loading, one read, then/catch race guards,
  // accepted save/rename/delete settlement and the active-name sync.
  const read = data.slice(readAt, settleAt);
  assert.ok(read.includes('if (!visible || documentLabel === null) return undefined;'));
  assert.ok(read.indexOf('const sequence = readSequenceRef.current + 1;') < read.indexOf('readSequenceRef.current = sequence;'));
  assert.ok(read.indexOf('readSequenceRef.current = sequence;') < read.indexOf('let live = true;'));
  assert.ok(read.indexOf('let live = true;') < read.indexOf("setData(previous => ({ phase: 'loading', answer: previous.answer, reason: '' }));"));
  assert.ok(read.indexOf("setData(previous => ({ phase: 'loading', answer: previous.answer, reason: '' }));") < read.indexOf('readScenes(invoke)'));
  assert.ok(read.indexOf('readScenes(invoke)') < read.indexOf('.then(answer => {'));
  assert.ok(read.indexOf('.then(answer => {') < read.indexOf('.catch((error: unknown) => {'));
  assert.equal(read.split('readScenes(invoke)').length - 1, 1, 'one read call');
  assert.equal(read.split('.catch((error: unknown) => {').length - 1, 1, 'one failure path');
  assert.equal(read.split('if (!live || readSequenceRef.current !== sequence) return;').length - 1, 2, 'then and catch both race-check');
  assert.ok(read.includes("setData({ phase: 'ready', answer, reason: '' });"));
  assert.ok(read.includes("setData(previous => ({ phase: 'error', answer: previous.answer, reason }));"));
  assert.ok(read.includes('const reason = error instanceof Error ? error.message : String(error);'));
  assert.ok(read.includes("if (current !== null && current.kind === 'save' && current.accepted) {"));
  assert.ok(read.includes("} else if (current !== null && current.kind === 'delete' && current.accepted) {"));
  assert.ok(read.includes('const stored = findSceneName(answer.scenes, current.name);'));
  assert.ok(read.includes('const remaining = findSceneName(answer.scenes, current.name);'));
  assert.ok(read.includes('const stored = sceneRenameStoredName(answer.scenes, current.name, current.renameTo);'));
  assert.ok(read.includes("{ action: 'save', failure: { kind: 'unconfirmed' } }"));
  assert.ok(read.includes("{ action: 'rename', failure: { kind: 'unconfirmed' } }"));
  assert.ok(read.includes("{ action: 'delete', failure: { kind: 'unconfirmed' } }"));
  assert.ok(read.includes("{ action: 'update', failure: { kind: 'unconfirmed' } }"));
  assert.ok(read.includes('setActiveScene(documentLabel, stored);'));
  assert.ok(read.indexOf("setData({ phase: 'ready', answer, reason: '' });") < read.indexOf('findSceneName(answer.scenes, current.name)'));
  assert.ok(read.includes('renameActiveScene(documentLabel, current.name, stored);'));
  assert.ok(read.indexOf('renameActiveScene(documentLabel, current.name, stored);') < read.indexOf('setRename(previous => ('));
  assert.ok(read.includes('previous !== null && previous.from === current.name ? null : previous'));
  assert.ok(read.includes('syncActiveSceneScenes(documentLabel, answer.scenes.map(scene => scene.name));'));
  assert.ok(read.includes('return () => { live = false; };'));
  assert.equal(read.split('return () => { live = false; };').length - 1, 1, 'one liveness cleanup');
  assert.ok(read.includes('}, [visible, documentLabel, commandLogLength, refreshNonce]);'));

  // Settle effect keeps the transition branches, accepted marker and deps.
  const settle = data.slice(settleAt);
  for (const needle of [
    'if (!visible) return;',
    'const current = pendingRef.current;',
    'if (current === null) return;',
    'sceneTabsTransition({',
    'baseline: current.baseline,',
    'accepted: current.accepted,',
    'status,',
    'commandResult,',
    "if (transition.kind === 'wait') return;",
    "if (transition.kind === 'failed') {",
    'setProblem({ action: current.kind, failure: transition.failure });',
    "if (current.kind === 'restore') {",
    "if (current.kind === 'update') {",
    'setActiveScene(documentLabel, current.name);',
    'const acceptedPending: PendingSceneAction = { ...current, accepted: true };',
    'pendingRef.current = acceptedPending;',
    'setPending(acceptedPending);',
    'setRefreshNonce(value => value + 1);',
    '}, [visible, status, commandResult, pending, documentLabel]);',
  ]) {
    assert.ok(settle.includes(needle), needle);
  }
  assert.equal(settle.split('setRefreshNonce(value => value + 1);').length - 1, 3, 'restore, update and accepted marker refresh');
  assert.ok(!settle.includes('setRename'));
  assert.ok(!settle.includes('closeMenu'));

  // The body's rename-close effect stays after the data hook and before the
  // menu hook, so a vanished row closes the editor after the fresh read.
  const closeAt = tabs.indexOf('// A row renamed or deleted elsewhere closes its inline editor; an in-flight');
  assert.ok(closeAt > tabs.indexOf('useSceneTabsRead({'));
  assert.ok(closeAt < tabs.indexOf('} = useSceneTabMenu({'));
  assert.ok(tabs.includes('if (pending !== null && pending.kind === \'rename\') return;'));
  assert.ok(tabs.includes('}, [rename, pending, data]);'));
});

test('the data hook adds no command, IPC, storage, copy, stylesheet or browser dialog', async () => {
  const tabs = await readModule(TABS);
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
  assert.equal(data.split('readScenes(invoke)').length - 1, 1, 'one read site');
  assert.doesNotMatch(withoutComments(data), /\bt\(/, 'no translated copy');
  assert.doesNotMatch(data, /[\u4e00-\u9fff]/, 'no hardcoded CJK copy');
  assert.doesNotMatch(withoutComments(data), CODE_BANNED);
  assert.doesNotMatch(tabs, /[\u4e00-\u9fff]/, 'no hardcoded CJK copy');
  assert.doesNotMatch(withoutComments(tabs), CODE_BANNED);
  assert.ok(!tabs.includes('window.confirm'), 'no browser confirm');
  assert.ok(!tabs.includes('localStorage'), 'no local persistence');
});

test('the split files stay within the line budget and keep no product terms', async () => {
  const tabs = await readModule(TABS);
  const data = await readModule(DATA);
  const menuHook = await readModule(MENU);
  const strip = await readModule(STRIP);
  const overlay = await readModule('domains/concept/SceneTabContextMenu.tsx');

  const tabLines = physicalLines(tabs);
  assert.ok(tabLines >= 340 && tabLines <= 430, `ConceptSceneTabs.tsx is ${tabLines} lines within 340-430`);
  assert.ok(tabLines < 1000, 'strip body under the code-file ceiling');
  const dataLines = physicalLines(data);
  assert.ok(dataLines > 150 && dataLines < 400, `useSceneTabsData.ts is ${dataLines} lines with headroom`);
  assert.ok(dataLines < 1000, 'data hook under the code-file ceiling');

  for (const [name, source] of [
    ['ConceptSceneTabs.tsx', tabs],
    ['useSceneTabsData.ts', data],
    ['useSceneTabMenu.ts', menuHook],
    ['SceneTabStrip.tsx', strip],
    ['SceneTabContextMenu.tsx', overlay],
  ]) {
    const lines = physicalLines(source);
    assert.ok(lines > 0 && lines < 1000, `${name}: ${lines} lines under the code-file ceiling`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(withoutComments(source), CODE_BANNED, `${name}: no brand or development wording`);
  }
});
