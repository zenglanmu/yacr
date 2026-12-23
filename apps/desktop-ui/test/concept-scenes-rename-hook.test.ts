// Concept Scenes panel name draft and inline rename editor hook split (round 190).
//
// The new-scene name draft, the inline rename row/draft/problem state, the
// local validation and the editor handlers live in `useScenePanelRename.ts`;
// the panel body keeps the read state, the pending action, restore settlement,
// the one command funnel, the playback/menu hook bindings, row keyboard
// navigation, selection, the add control, the JSX and the public `ScenesBody`
// export. This suite pins the hook exports, the exact import set, the no-cycle
// rule, the state and effect ownership, the hook call position, the behavior
// ordering, the line budget and the absence of a second command, IPC, storage,
// copy or stylesheet.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

const PANEL = 'domains/concept/ConceptScenesPanel.tsx';
const RENAME = 'domains/concept/useScenePanelRename.ts';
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

test('the rename hook is a named module imported and used by ScenesBody', async () => {
  const panel = await readModule(PANEL);
  const hook = await readModule(RENAME);
  const displayBodies = await readModule('domains/ui/tray-display-bodies.tsx');
  const dispatcher = await readModule('domains/ui/tray-body.tsx');

  assert.match(hook, /export function useScenePanelRename\(/);
  assert.ok(hook.includes('interface ScenePanelRenameOptions {'));
  assert.ok(panel.includes("import { useScenePanelRename } from './useScenePanelRename.ts';"));
  assert.match(panel, /export function ScenesBody\(\)/);
  assert.ok(panel.includes('} = useScenePanelRename({'));
  assert.equal(panel.split('useScenePanelRename(').length - 1, 1, 'body binds the hook once');
  assert.ok(!panel.includes('export function useScenePanelRename('), 'hook is not redefined in the body');

  // The tray chain still reaches the same named body export.
  assert.ok(displayBodies.includes("export { ScenesBody } from '../concept/ConceptScenesPanel.tsx';"));
  assert.match(dispatcher, /import \{[^}]*ScenesBody[^}]*\} from '\.\/tray-display-bodies\.tsx';/);
  assert.match(dispatcher, /case 'scenes': return <ScenesBody \/>;/);

  // The hook runs before the playback gate because that gate reads the open
  // editor, and before the body's effects and early no-document return.
  const hookCallAt = panel.indexOf('} = useScenePanelRename({');
  const editingAt = panel.indexOf('const editing = renaming !== null || confirmDelete !== null || menu !== null;');
  const playbackCallAt = panel.indexOf('} = useScenesPlayback({');
  const resetAt = panel.indexOf('// A new drawing starts with no local selection');
  const noDocumentAt = panel.indexOf('const submitAction = ');
  assert.ok(hookCallAt > 0 && hookCallAt < editingAt && editingAt < playbackCallAt,
    'rename hook feeds the editing gate before playback');
  assert.ok(playbackCallAt < resetAt && resetAt < noDocumentAt,
    'the hook call stays above the effects and early return');
});

test('the rename hook imports only the shared helpers, translator type and React state', async () => {
  const hook = await readModule(RENAME);

  assert.deepEqual(importSet(hook), [
    '../../i18n.ts',
    './scenes-panel.ts',
    './scenes.ts',
    'react',
  ]);
  for (const match of hook.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
    assert.match(match[1], /\.(ts|tsx)$/, `explicit ${match[1]}`);
  }
  for (const needle of [
    "import { useState } from 'react';",
    "import type { KeyboardEvent } from 'react';",
    "import type { Translator } from '../../i18n.ts';",
    'sceneRenameProblemText,',
    'sceneRenameValidationError,',
    "import type { ScenePanelAction, SceneRenameProblem } from './scenes-panel.ts';",
    "import type { SceneRow } from './scenes.ts';",
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  assert.doesNotMatch(hook, /^import React/m, 'no default React import');
  const code = hook
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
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
    'scene-row-focus',
    'active-scene',
    '.css',
    'useI18n',
    'useShell',
  ]) {
    assert.ok(!code.includes(forbidden), `rename hook must not mention ${forbidden}`);
  }

  // No helper, store, display view, playback or body module imports the hook
  // back, so the split cannot form a cycle.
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
    'domains/concept/useSceneTabMenu.ts',
    'context.ts',
  ]) {
    const source = await readModule(name);
    assert.ok(!source.includes('useScenePanelRename'), `${name}: no cycle to the rename hook`);
  }
  assert.ok((await readModule(PANEL)).includes('useScenePanelRename'));
});

test('state ownership moves to the hook and the body keeps the read, funnel and editing gate', async () => {
  const panel = await readModule(PANEL);
  const dataHook = await readModule('domains/concept/useScenesPanelData.ts');
  const hook = await readModule(RENAME);

  // The hook owns the name draft and the inline rename editor state.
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
    'const resetRenameEditor = () => {',
    'const resetEditors = () => {',
    'const finishRename = (fromName: string) => {',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  // The body keeps the read state, pending action, problem, refs and the
  // shared active-store read, and destructures the hook values it binds.
  for (const needle of [
    'useSyncExternalStore(',
    "import { useScenesPanelData, useScenesPanelRead } from './useScenesPanelData.ts';",
    '} = useScenesPanelData();',
    'useScenesPanelRead({',
    'name, setName, renaming, renameDraft, renameProblemText,',
    'saveNamed, cancelRename, submitRename, beginRename, beginActiveRename,',
    'changeRenameDraft, renameKeyDown, resetRenameEditor, resetEditors, finishRename,',
    "import { useScenePanelRename } from './useScenePanelRename.ts';",
    'restoreDisabled: () => restoreDisabled,',
    'setMenu, setConfirmDelete, setProblem,',
    'submitAction: (kind, rawName, rawTarget) => submitAction(kind, rawName, rawTarget),',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  // The read state, pending request, problem, refs and read effect live in the
  // data hook; the body binds them and passes the rename helpers through.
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
  for (const forbidden of [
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
    'sceneRenameValidationError(',
    'sceneRenameProblemText(t, renameProblem)',
    'setRenameProblem',
    'setRenameDraft',
    'setRenaming',
    'const renameProblemText = renameProblem === null',
  ]) {
    assert.ok(!panel.includes(forbidden), `body must not keep ${forbidden}`);
  }

  assert.equal((panel.match(/\buseState(?:<|\()/g) ?? []).length, 1, 'body keeps only the local search query state');
  assert.equal((panel.match(/\buseRef(?:<|\()/g) ?? []).length, 1, 'one body ref');
  assert.equal((panel.match(/\buseEffect\(/g) ?? []).length, 2, 'two body effects');
  assert.equal((dataHook.match(/\buseState(?:<|\()/g) ?? []).length, 4, 'data hook owns four state owners');
  assert.equal((dataHook.match(/\buseRef(?:<|\()/g) ?? []).length, 2, 'data hook owns two refs');
  assert.equal((dataHook.match(/\buseEffect\(/g) ?? []).length, 1, 'data hook owns the read effect');
  assert.equal((hook.match(/\buseState(?:<|\()/g) ?? []).length, 4, 'rename hook owns four state owners');
  assert.equal((hook.match(/\buseRef(?:<|\()/g) ?? []).length, 0, 'no refs in the rename hook');
  assert.equal((hook.match(/\buseEffect\(/g) ?? []).length, 0, 'no effect in the rename hook');
  assert.equal((hook.match(/\buseSyncExternalStore\(/g) ?? []).length, 0, 'no active-store read in the rename hook');
  assert.equal((panel.match(/\buseSyncExternalStore\(/g) ?? []).length, 1, 'one active-store read stays in the body');

  // Every name/rename clear still reaches the hook's own state.
  assert.equal((panel.match(/resetRenameEditor\(\)/g) ?? []).length, 2, 'play start and the non-rename submit branch');
  assert.equal((panel.match(/resetEditors\(\)/g) ?? []).length, 1, 'document reset clears the name and editor');
  assert.equal((dataHook.match(/finishRename\(current\.name\)/g) ?? []).length, 1, 'confirmed rename closes via the hook');
  assert.ok(!panel.includes('finishRename(current.name)'), 'the read branch lives in the data hook');
  assert.ok(panel.includes('playingRef, stopPlayback, finishRename,'), 'the read hook receives the rename helper');
  assert.equal((hook.match(/setMenu\(null\)/g) ?? []).length, 1, 'row rename closes the menu');
  assert.equal((hook.match(/setConfirmDelete\(null\)/g) ?? []).length, 2, 'row rename and bottom Rename');
  assert.equal((hook.match(/setProblem\(null\)/g) ?? []).length, 2, 'row rename and bottom Rename');
});

test('the hook adds no command, IPC, storage, copy, stylesheet or browser dialog', async () => {
  const panel = await readModule(PANEL);
  const hook = await readModule(RENAME);

  for (const forbidden of [
    'useShell',
    'shell.',
    'submitCommand',
    'invoke(',
    'runCommand',
    'readScenes',
    'setActiveScene',
    'renameActiveScene',
    'bindActiveSceneDocument',
    'syncActiveSceneScenes',
    'setPending',
    'setNonce',
    'setState',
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
  assert.doesNotMatch(hook, /\bt\(/, 'hook uses only the existing scene rename problem helper');
  assert.doesNotMatch(hook, /[\u4e00-\u9fff]/, 'hook has no hardcoded CJK copy');
  assert.ok(hook.includes('sceneRenameProblemText(t, renameProblem)'));
  assert.doesNotMatch(panel, /[\u4e00-\u9fff]/, 'panel has no hardcoded CJK copy');
  assert.doesNotMatch(withoutComments(hook), CODE_BANNED);
  assert.doesNotMatch(withoutComments(panel), CODE_BANNED);
  assert.ok(!panel.includes("invoke('cad_command'"), 'no direct command invoke');
  assert.ok(!panel.includes('window.confirm'), 'no browser confirm');
  assert.ok(!panel.includes('localStorage'), 'no local persistence');
});

test('the hook preserves the editor, validation, submit, focus and reset ordering', async () => {
  const panel = await readModule(PANEL);
  const dataHook = await readModule('domains/concept/useScenesPanelData.ts');
  const hook = await readModule(RENAME);

  const submit = hook.slice(
    hook.indexOf('const submitRename = () => {'),
    hook.indexOf('const beginRename = (rowName: string) => {'),
  );
  assert.ok(submit.indexOf('if (renaming === null) return;') < submit.indexOf('sceneRenameValidationError('));
  assert.ok(submit.indexOf('sceneRenameValidationError(') < submit.indexOf('if (invalid !== null) { setRenameProblem(invalid); return; }'));
  assert.ok(submit.indexOf('if (invalid !== null) { setRenameProblem(invalid); return; }') < submit.indexOf('const target = renameDraft.trim();'));
  assert.ok(submit.indexOf('const target = renameDraft.trim();') < submit.indexOf('if (target === renaming) { cancelRename(); return; }'));
  assert.ok(submit.indexOf('if (target === renaming) { cancelRename(); return; }') < submit.indexOf("if (submitAction('rename', renaming, target)) setRenameProblem(null);"));
  assert.ok(
    submit.includes('sceneRenameValidationError(\n      renaming, renameDraft, scenes.map(scene => scene.name));'),
    'validation reads the edited row, draft and current rows',
  );
  assert.ok(submit.includes('scenes.map(scene => scene.name)'), 'duplicate check reads the current rows');

  const begin = hook.slice(
    hook.indexOf('const beginRename = (rowName: string) => {'),
    hook.indexOf('const beginActiveRename = () => {'),
  );
  const beginOrder = [
    'if (restoreDisabled()) return;',
    'setMenu(null);',
    'setProblem(null);',
    'setRenaming(rowName);',
    'setRenameDraft(rowName);',
    'setRenameProblem(null);',
    'setConfirmDelete(null);',
  ];
  let previous = -1;
  for (const marker of beginOrder) {
    const at = begin.indexOf(marker);
    assert.ok(at > previous, `beginRename order: ${marker}`);
    previous = at;
  }
  assert.ok(!begin.includes('submitAction'));
  assert.ok(!begin.includes('submitCommand'));

  const activeBegin = hook.slice(
    hook.indexOf('const beginActiveRename = () => {'),
    hook.indexOf('const changeRenameDraft = (raw: string) => {'),
  );
  assert.ok(activeBegin.indexOf('if (active === null) return;') >= 0);
  assert.ok(activeBegin.indexOf('if (active === null) return;') < activeBegin.indexOf('setRenaming(active);'));
  assert.ok(activeBegin.includes('setRenaming(active); setRenameDraft(active); setRenameProblem(null); setConfirmDelete(null); setProblem(null);'));
  assert.ok(!activeBegin.includes('setMenu'));
  assert.ok(!activeBegin.includes('restoreDisabled'));

  const change = hook.slice(
    hook.indexOf('const changeRenameDraft = (raw: string) => {'),
    hook.indexOf('const renameKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {'),
  );
  assert.ok(change.indexOf('setRenameDraft(raw);') < change.indexOf('setRenameProblem(null);'));

  const keys = hook.slice(
    hook.indexOf('const renameKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {'),
    hook.indexOf('const renameProblemText = renameProblem === null'),
  );
  assert.ok(keys.indexOf("if (event.key === 'Enter') {") >= 0);
  assert.ok(keys.indexOf("if (event.key === 'Enter') {") < keys.indexOf('event.preventDefault();'));
  assert.ok(keys.indexOf('event.preventDefault();') < keys.indexOf('submitRename();'));
  assert.ok(keys.indexOf('submitRename();') < keys.indexOf("} else if (event.key === 'Escape') {"));
  assert.ok(keys.indexOf("} else if (event.key === 'Escape') {") < keys.indexOf('cancelRename();'));

  const save = hook.slice(
    hook.indexOf('const saveNamed = () => {'),
    hook.indexOf('const cancelRename = () => {'),
  );
  assert.ok(save.includes("if (submitAction('save', name)) setName('');"));

  const finish = hook.slice(
    hook.indexOf('const finishRename = (fromName: string) => {'),
    hook.indexOf('const saveNamed = () => {'),
  );
  assert.ok(finish.indexOf('setRenaming(previous => (previous === fromName ? null : previous));') < finish.indexOf("setRenameDraft('');"));

  const reset = hook.slice(
    hook.indexOf('const resetRenameEditor = () => {'),
    hook.indexOf('const finishRename = (fromName: string) => {'),
  );
  assert.ok(reset.includes('setRenaming(null); setRenameDraft(\'\'); setRenameProblem(null);'));
  assert.ok(reset.indexOf('setName(\'\');') < reset.indexOf('resetRenameEditor();'));

  // The body keeps the read, funnel, restore settlement, playback, menu and
  // row keyboard and binds the hook helpers at the original points.
  for (const needle of [
    'resetRenameEditor();',
    'resetEditors();',
    "if (kind !== 'rename') resetRenameEditor();",
    'onRenameDraftChange={changeRenameDraft} onRenameKeyDown={renameKeyDown}',
    'onSubmitRename={submitRename} onCancelRename={cancelRename}',
    'name={name} canScene={canScene} busy={busy} saveDisabled={saveDisabled} onNameChange={setName} onSave={saveNamed}',
    'renameTitle={renameTitle} onRename={beginActiveRename}',
    'beginRename: name => beginRename(name),',
    'renaming: renaming !== null,',
    'beginRename(rowName);',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  for (const needle of [
    'renameActiveScene(documentLabel, current.name, stored);',
    'finishRename(current.name);',
  ]) {
    assert.ok(dataHook.includes(needle), needle);
  }
  assert.ok(
    dataHook.indexOf('renameActiveScene(documentLabel, current.name, stored);')
      < dataHook.indexOf('finishRename(current.name);'),
    'the active rekey runs before the editor closes',
  );
  assert.ok(
    panel.indexOf('const editing = renaming !== null || confirmDelete !== null || menu !== null;')
      < panel.indexOf('const playAvailable = scenePlayAvailable({'),
    'the playback gate still reads the open editor',
  );
  assert.ok(
    panel.indexOf('} = useScenePanelRename({') > 0
      && panel.indexOf('} = useScenePanelRename({') < panel.indexOf('} = useScenesPlayback({'),
    'the rename hook runs before playback',
  );
  assert.ok(!panel.includes('const renameProblemText = renameProblem === null'));
  assert.ok(panel.includes('renameProblemText={renameProblemText}'));
});

test('panel, rename hook and the other split modules stay within the line budget', async () => {
  const panel = await readModule(PANEL);
  const hook = await readModule(RENAME);
  const menuHook = await readModule('domains/concept/useScenePanelMenu.ts');
  const playback = await readModule('domains/concept/useScenesPlayback.ts');

  const panelLines = physicalLines(panel);
  assert.ok(panelLines >= 380 && panelLines <= 450, `ConceptScenesPanel.tsx is ${panelLines} lines`);
  assert.ok(panelLines < 1000, 'panel under the code-file ceiling');
  for (const [name, source] of [
    ['useScenePanelRename.ts', hook],
    ['useScenePanelMenu.ts', menuHook],
    ['useScenesPlayback.ts', playback],
  ]) {
    const lines = physicalLines(source);
    assert.ok(lines > 0 && lines < 1000, `${name}: ${lines} lines under the code-file ceiling`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
  }
  assert.ok(physicalLines(hook) < 400, 'rename hook stays small');
  for (const needle of [
    '    name,',
    '    setName,',
    '    renaming,',
    '    renameDraft,',
    '    renameProblemText,',
    '    saveNamed,',
    '    cancelRename,',
    '    submitRename,',
    '    beginRename,',
    '    beginActiveRename,',
    '    changeRenameDraft,',
    '    renameKeyDown,',
    '    resetRenameEditor,',
    '    resetEditors,',
    '    finishRename,',
  ]) {
    assert.ok(hook.includes(needle), `rename hook returns ${needle}`);
  }
});
