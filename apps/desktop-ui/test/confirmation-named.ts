// Split out of `concept-scenes-panel-menu-hook.test.ts` (piece 2) to keep both files within the 500-line gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';


const PANEL = 'domains/concept/ConceptScenesPanel.tsx';
const HOOK = 'domains/concept/useScenePanelMenu.ts';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bhost\b|宿主|stub/i;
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

function stateHookOf(hook: string): string {
  const start = hook.indexOf('export function useScenePanelMenuState()');
  const end = hook.indexOf('export function useScenePanelMenu(');
  assert.ok(start >= 0 && end > start, 'the state hook precedes the menu hook');
  return hook.slice(start, end);
}

function menuHookOf(hook: string): string {
  const start = hook.indexOf('export function useScenePanelMenu(');
  assert.ok(start >= 0, 'the menu hook is exported');
  return hook.slice(start);
}

test('the menu and confirmation hooks are named modules imported and used by ScenesBody', async () => {
  const panel = await readModule(PANEL);
  const hook = await readModule(HOOK);
  const displayBodies = await readModule('domains/ui/tray-display-bodies.tsx');
  const dispatcher = await readModule('domains/ui/tray-body.tsx');

  assert.match(hook, /export function useScenePanelMenuState\(/);
  assert.match(hook, /export function useScenePanelMenu\(/);
  assert.ok(hook.includes('interface ScenePanelMenuOptions {'));
  assert.ok(hook.includes('export interface ScenePanelMenuState {'));
  assert.ok(panel.includes("import { useScenePanelMenu, useScenePanelMenuState } from './useScenePanelMenu.ts';"));
  assert.match(panel, /export function ScenesBody\(\)/);
  assert.ok(panel.includes('} = useScenePanelMenuState();'));
  assert.ok(panel.includes('} = useScenePanelMenu({'));
  assert.equal(panel.split('useScenePanelMenuState(').length - 1, 1, 'body binds the state hook once');
  assert.equal(panel.split('useScenePanelMenu(').length - 1, 1, 'body binds the menu hook once');
  assert.ok(!panel.includes('export function useScenePanelMenuState('), 'state hook not redefined in the body');
  assert.ok(!panel.includes('export function useScenePanelMenu('), 'menu hook not redefined in the body');

  // The tray chain still reaches the same named body export.
  assert.ok(displayBodies.includes("export { ScenesBody } from '../concept/ConceptScenesPanel.tsx';"));
  assert.match(dispatcher, /import \{[^}]*ScenesBody[^}]*\} from '\.\/tray-display-bodies\.tsx';/);
  assert.match(dispatcher, /case 'scenes': return <ScenesBody \/>;/);

  // The body receives every menu value and handler from the hooks and still
  // passes them to the extracted display views and the context-menu overlay.
  for (const needle of [
    '    menu,',
    '    setMenu,',
    '    confirmDelete,',
    '    setConfirmDelete,',
    '    requestDeleteConfirm,',
    '    cancelDeleteConfirm,',
    '    menuRow,',
    '    menuModel,',
    '    openRowMenu,',
    '    openRowMenuByKey,',
    '    dismissRowMenu,',
    '    runRowMenu,',
    '    runDeleteConfirm,',
    'confirmDelete={confirmDelete}',
    'menuOpen={menu !== null}',
    'onContextMenu={openRowMenu}',
    'onDeleteRequest={requestDeleteConfirm}',
    'onConfirmDelete={runDeleteConfirm}',
    'onCancelDelete={cancelDeleteConfirm}',
    'menu={menuModel}',
    'onRun={runRowMenu}',
    'onDismiss={dismissRowMenu}',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  for (const needle of [
    '    menu,',
    '    setMenu,',
    '    confirmDelete,',
    '    setConfirmDelete,',
    '    requestDeleteConfirm,',
    '    cancelDeleteConfirm,',
  ]) {
    assert.ok(stateHookOf(hook).includes(needle), `state hook returns ${needle}`);
  }
  for (const needle of [
    '    menuRow,',
    '    menuModel,',
    '    openRowMenu,',
    '    openRowMenuByKey,',
    '    dismissRowMenu,',
    '    runRowMenu,',
    '    runDeleteConfirm,',
  ]) {
    assert.ok(menuHookOf(hook).includes(needle), `menu hook returns ${needle}`);
  }
});

test('the menu hook imports only the shared menu helpers, React and the row type', async () => {
  const hook = await readModule(HOOK);

  assert.deepEqual(importSet(hook), [
    './scene-tabs.ts',
    './scenes-panel.ts',
    './scenes.ts',
    'react',
  ]);
  for (const match of hook.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
    assert.match(match[1], /\.(ts|tsx)$/, `explicit ${match[1]}`);
  }
  for (const needle of [
    "import { useEffect, useState } from 'react';",
    "import type { KeyboardEvent, MouseEvent, RefObject } from 'react';",
    "import type { SceneTabMenuItem } from './scene-tabs.ts';",
    "import type { SceneRow } from './scenes.ts';",
    'buildSceneTabMenu,',
    'sceneTabDeleteConfirmMenu,',
    'SCENE_TAB_MENU_CONFIRM_ITEMS,',
    'SCENE_TAB_MENU_ITEMS,',
    'sceneRowContextMenuKey,',
    'sceneRowMenuAllowed,',
    'sceneRowMenuAnchor,',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  assert.doesNotMatch(hook, /^import React/m, 'no default React import');
  assert.ok(!hook.includes('ConceptScenesPanel'));
  assert.ok(!hook.includes('ScenePanelContextMenu'));
  assert.ok(!hook.includes('ScenePanelRow'));
  assert.ok(!hook.includes('ScenesPanelList'));
  assert.ok(!hook.includes('ScenesPanelHeader'));
  assert.ok(!hook.includes('ScenesPanelActions'));
  assert.ok(!hook.includes('useScenesPlayback'));
  assert.ok(!hook.includes('.css'));
  assert.ok(!hook.includes('useI18n'));

  // No helper, store, display view, playback or body module imports the hook
  // back, so the split cannot form a cycle.
  for (const name of [
    'domains/concept/scene-tabs.ts',
    'domains/concept/scenes-panel.ts',
    'domains/concept/scenes.ts',
    'domains/concept/active-scene.ts',
    'domains/concept/ScenePanelContextMenu.tsx',
    'domains/concept/ScenePanelRow.tsx',
    'domains/concept/ScenesPanelList.tsx',
    'domains/concept/ScenesPanelHeader.tsx',
    'domains/concept/ScenesPanelActions.tsx',
    'domains/concept/useScenesPlayback.ts',
    'domains/concept/useSceneTabMenu.ts',
    'context.ts',
  ]) {
    const source = await readModule(name);
    assert.doesNotMatch(source, /useScenePanelMenu/, `${name}: no cycle to the menu hook`);
  }
  assert.ok((await readModule(PANEL)).includes('useScenePanelMenu'));
});

test('state ownership stays split and the hook adds no command, IPC, storage, copy or stylesheet', async () => {
  const panel = await readModule(PANEL);
  const dataHook = await readModule('domains/concept/useScenesPanelData.ts');
  const hook = await readModule(HOOK);
  const renameHook = await readModule('domains/concept/useScenePanelRename.ts');
  const stateHook = stateHookOf(hook);
  const menuHook = menuHookOf(hook);

  // The state hook owns the menu state and the delete confirmation row plus
  // its request/cancel handlers.
  for (const needle of [
    'const [menu, setMenu] = useState<ScenePanelMenuState | null>(null);',
    'const [confirmDelete, setConfirmDelete] = useState<string | null>(null);',
    'const requestDeleteConfirm = (rowName: string) => {',
    'setConfirmDelete(rowName);',
    'const cancelDeleteConfirm = () => {',
    'setConfirmDelete(null);',
  ]) {
    assert.ok(stateHook.includes(needle), needle);
  }
  // The menu hook owns the row/model derivation, every open/dismiss/run
  // handler, the inline delete dispatch and the vanished-row close effect.
  for (const needle of [
    'useEffect(() => {',
    'const menuRow = menu === null',
    'const menuModel = menu !== null && menuRow !== null',
    'const openRowMenuByKey = (rowName: string, event: KeyboardEvent<HTMLButtonElement>): boolean => {',
    'const openRowMenu = (rowName: string, event: MouseEvent<HTMLLIElement>) => {',
    'const dismissRowMenu = (restoreFocus: boolean) => {',
    'const runRowMenu = (item: SceneTabMenuItem) => {',
    'const runDeleteConfirm = (rowName: string) => {',
    "submitAction('delete', rowName);",
  ]) {
    assert.ok(menuHook.includes(needle), needle);
  }
  for (const needle of [
    'const [menu, setMenu] = useState<ScenePanelMenuState | null>(null);',
    'const [confirmDelete, setConfirmDelete] = useState<string | null>(null);',
    'const requestDeleteConfirm =',
    'const cancelDeleteConfirm =',
    'const openRowMenu =',
    'const openRowMenuByKey =',
    'const dismissRowMenu =',
    'const runRowMenu =',
    'const runDeleteConfirm =',
    'const menuRow = menu === null',
    'const menuModel =',
  ]) {
    assert.ok(!panel.includes(needle), `body must not keep ${needle}`);
  }

  // The body keeps the read state, pending action, problem, rename editor,
  // refresh nonce, selection, keyboard navigation and the one command funnel.
  for (const needle of [
    "import { useScenesPanelData, useScenesPanelRead } from './useScenesPanelData.ts';",
    '} = useScenesPanelData();',
    'useScenesPanelRead({',
    'const submitActionRef = useRef<',
    'const submitAction = (kind: ScenePanelAction, rawName: string, rawTarget?: string): boolean => {',
    'const addScene = () => {',
    'const updateScene = () => {',
    'const navigateRow = (rowName: string, event: React.KeyboardEvent<HTMLButtonElement>): boolean => {',
    'const rowKeyTargetAllowed = (target: EventTarget | null): boolean => {',
    'const rowKeyDown = (rowName: string, event: React.KeyboardEvent<HTMLButtonElement>) => {',
    'const menuMessage = menu !== null && menuRow !== null',
    'shell.submitCommand(command)',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  // The read state, pending request, problem, refresh nonce and read effect
  // live in the data hook; the body binds them through the two hooks.
  for (const needle of [
    'const [nonce, setNonce] = useState(0);',
    "const [state, setState] = useState<ScenesState>({ phase: 'ready', answer: null, reason: '' });",
    'const [pending, setPending] = useState<PendingSceneAction | null>(null);',
    'const [problem, setProblem] = useState<ScenePanelProblem | null>(null);',
    'const pendingRef = useRef<PendingSceneAction | null>(null);',
    'const readSequenceRef = useRef(0);',
    'readScenes(invoke)',
  ]) {
    assert.ok(dataHook.includes(needle), needle);
  }
  // The name draft and inline rename editor state and handlers live in the
  // rename hook; the body binds that hook once before the playback gate.
  for (const needle of [
    "const [name, setName] = useState('');",
    'const [renaming, setRenaming] = useState<string | null>(null);',
    "const [renameDraft, setRenameDraft] = useState('');",
    'const [renameProblem, setRenameProblem] = useState<SceneRenameProblem | null>(null);',
    'const saveNamed = () => {',
    'const cancelRename = () => {',
    'const submitRename = () => {',
    'const beginRename = (rowName: string) => {',
    'const beginActiveRename = () => {',
    'const changeRenameDraft = (raw: string) => {',
    'const renameKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {',
  ]) {
    assert.ok(renameHook.includes(needle), needle);
  }
  assert.equal((panel.match(/\buseState(?:<|\()/g) ?? []).length, 1, 'body keeps only the local search query state');
  assert.equal((dataHook.match(/\buseState(?:<|\()/g) ?? []).length, 4, 'data hook owns four state owners');
  assert.equal((stateHook.match(/\buseState(?:<|\()/g) ?? []).length, 2, 'two menu/confirm state owners');
  assert.equal((menuHook.match(/\buseState(?:<|\()/g) ?? []).length, 0, 'no state in the menu handlers hook');
  assert.equal((renameHook.match(/\buseState(?:<|\()/g) ?? []).length, 4, 'rename hook owns four state owners');
  assert.equal((panel.match(/\buseRef(?:<|\()/g) ?? []).length, 1, 'one body ref');
  assert.equal((dataHook.match(/\buseRef(?:<|\()/g) ?? []).length, 2, 'data hook owns two refs');
  assert.equal((hook.match(/\buseRef(?:<|\()/g) ?? []).length, 0, 'no refs in the hook module');
  assert.equal((renameHook.match(/\buseRef(?:<|\()/g) ?? []).length, 0, 'no refs in the rename hook');
  assert.equal((panel.match(/\buseEffect\(/g) ?? []).length, 2, 'two body effects');
  assert.equal((dataHook.match(/\buseEffect\(/g) ?? []).length, 1, 'one read effect in the data hook');
  assert.equal((stateHook.match(/\buseEffect\(/g) ?? []).length, 0, 'no effect in the state hook');
  assert.equal((menuHook.match(/\buseEffect\(/g) ?? []).length, 1, 'one vanished-row close effect');
  assert.equal((renameHook.match(/\buseEffect\(/g) ?? []).length, 0, 'no effect in the rename hook');
  assert.equal((panel.match(/\buseSyncExternalStore\(/g) ?? []).length, 1, 'one active-store read');
  assert.equal((hook.match(/\buseSyncExternalStore\(/g) ?? []).length, 0, 'no active-store read in the hook');

  // The body's reset effects, the command funnel and the rename editor close
  // menu and confirmation through the hook's own setters; the hook never
  // duplicates the state.
  assert.equal((panel.match(/setMenu\(null\)/g) ?? []).length, 3, 'play start, document reset and hidden-row search filter');
  assert.equal((panel.match(/setConfirmDelete\(null\)/g) ?? []).length, 4, 'play start, document reset, submit and hidden-row search filter');
  assert.equal((renameHook.match(/setMenu\(null\)/g) ?? []).length, 1, 'row rename closes the menu');
  assert.equal((renameHook.match(/setConfirmDelete\(null\)/g) ?? []).length, 2, 'row rename and the bottom Rename button');

  for (const forbidden of [
    'useShell',
    'shell.',
    'submitCommand',
    'invoke(',
    'readScenes',
    'setActiveScene',
    'renameActiveScene',
    'bindActiveSceneDocument',
    'syncActiveSceneScenes',
    'setProblem',
    'setRenaming',
    'setRenameDraft',
    'setRenameProblem',
    'setPending',
    'setNonce',
    'setState',
    'setName',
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
    'cad_command',
    'SketchUp',
    'Trimble',
  ]) {
    assert.ok(!hook.includes(forbidden), `hook must not ${forbidden}`);
  }
  assert.doesNotMatch(hook, BANNED);
  assert.doesNotMatch(hook, /\bt\(/, 'hook renders no translated copy');
  assert.doesNotMatch(hook, /[\u4e00-\u9fff]/, 'hook has no hardcoded CJK copy');
});
export { BANNED, CODE_BANNED, HOOK, PANEL, importSet, menuHookOf, physicalLines, stateHookOf, withoutComments };
