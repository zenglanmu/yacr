// Concept Scene Tabs context-menu hook split structure (round 188).
//
// The controlled tab menu's state, row/model derivation, open/dismiss/run
// handlers, trigger focus return and vanished-row close effect live in
// `useSceneTabMenu.ts`; the strip body keeps its public entry, inline rename,
// timer/bridge refs, command funnel, queueRestore and rename handlers, while
// the read state, pending action, problem and refresh nonce live in
// `useSceneTabsData.ts`; the body's reset effects close the menu through a
// body callback to the hook's own setter. This suite pins the hook exports, the
// exact import set, the no-cycle rule, the state ownership, the open/run/close
// ordering and the line budget so the menu logic cannot drift back into the
// body or grow a second command, IPC, store or copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

const TABS = 'domains/concept/ConceptSceneTabs.tsx';
const HOOK = 'domains/concept/useSceneTabMenu.ts';
const DATA = 'domains/concept/useSceneTabsData.ts';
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

test('the menu hook is a named module imported and used by ConceptSceneTabs', async () => {
  const tabs = await readModule(TABS);
  const hook = await readModule(HOOK);
  const shell = await readModule('shell/ShellChrome.tsx');

  assert.match(hook, /export function useSceneTabMenu\(/);
  assert.ok(hook.includes('interface SceneTabMenuOptions {'));
  assert.ok(hook.includes('export interface SceneTabMenuState {'));
  assert.ok(tabs.includes("import { useSceneTabMenu } from './useSceneTabMenu.ts';"));
  assert.match(tabs, /export function ConceptSceneTabs\(\)/);
  assert.ok(tabs.includes('} = useSceneTabMenu({'));
  assert.equal(tabs.split('useSceneTabMenu(').length - 1, 1, 'body binds the hook once');
  assert.ok(!tabs.includes('export function useSceneTabMenu('), 'hook is not redefined in the body');

  // The shell still mounts the same named entry.
  assert.ok(shell.includes("import { ConceptSceneTabs } from '../domains/concept/ConceptSceneTabs.tsx';"));
  assert.ok(shell.includes('<ConceptSceneTabs />'));

  // The body receives every menu value and handler from the hook and still
  // passes them to the extracted display views.
  for (const needle of [
    '    menu,',
    '    setMenu,',
    '    menuRow,',
    '    menuModel,',
    '    openTabMenu,',
    '    openTabMenuByKey,',
    '    dismissTabMenu,',
    '    runTabMenu,',
    'openTabMenu={openTabMenu}',
    'openTabMenuByKey={openTabMenuByKey}',
    'menu={menuModel}',
    'onRun={runTabMenu}',
    'onDismiss={dismissTabMenu}',
  ]) {
    assert.ok(tabs.includes(needle), needle);
  }
  for (const needle of [
    '    menu,',
    '    setMenu,',
    '    menuRow,',
    '    menuModel,',
    '    openTabMenu,',
    '    openTabMenuByKey,',
    '    dismissTabMenu,',
    '    runTabMenu,',
  ]) {
    assert.ok(hook.includes(needle), `hook returns ${needle}`);
  }
});

test('the menu hook imports only the shared menu helpers, React and the row type', async () => {
  const hook = await readModule(HOOK);

  assert.deepEqual(importSet(hook), [
    './scene-tabs.ts',
    './scenes.ts',
    'react',
  ]);
  for (const match of hook.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
    assert.match(match[1], /\.(ts|tsx)$/, `explicit ${match[1]}`);
  }
  for (const needle of [
    "import { useEffect, useState } from 'react';",
    "import type { KeyboardEvent, MouseEvent } from 'react';",
    "import type { SceneTabMenuItem } from './scene-tabs.ts';",
    "import type { SceneRow } from './scenes.ts';",
    'buildSceneTabMenu,',
    'sceneTabContextMenuKey,',
    'sceneTabDeleteConfirmMenu,',
    'sceneTabMenuAllowed,',
    'sceneTabMenuAnchor,',
    'SCENE_TAB_MENU_CONFIRM_ITEMS,',
    'SCENE_TAB_MENU_ITEMS,',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  assert.doesNotMatch(hook, /^import React/m, 'no default React import');
  assert.ok(!hook.includes('ConceptSceneTabs'));
  assert.ok(!hook.includes('SceneTabContextMenu'));
  assert.ok(!hook.includes('SceneTabStrip'));
  assert.ok(!hook.includes('.css'));
  assert.ok(!hook.includes('useI18n'));

  // No helper, store, display view or body module imports the hook back.
  for (const name of [
    'domains/concept/scene-tabs.ts',
    'domains/concept/scenes.ts',
    'domains/concept/scenes-panel.ts',
    'domains/concept/active-scene.ts',
    'domains/concept/SceneTabStrip.tsx',
    'domains/concept/SceneTabContextMenu.tsx',
    'domains/concept/useSceneTabsData.ts',
    'context.ts',
  ]) {
    const source = await readModule(name);
    assert.doesNotMatch(source, /useSceneTabMenu/, `${name}: no cycle to the menu hook`);
  }
  assert.ok((await readModule(TABS)).includes('useSceneTabMenu'));
});

test('state ownership stays split and the hook adds no command, IPC, storage, copy or stylesheet', async () => {
  const tabs = await readModule(TABS);
  const dataHook = await readModule(DATA);
  const hook = await readModule(HOOK);

  // The hook owns the menu state, its close effect, the row/model derivation
  // and every open/dismiss/run handler.
  for (const needle of [
    'const [menu, setMenu] = useState<SceneTabMenuState | null>(null);',
    'const menuRow = menu === null',
    'const menuModel = menu !== null && menuRow !== null',
    'const openTabMenuByKey = (name: string, event: KeyboardEvent<HTMLButtonElement>): boolean => {',
    'const openTabMenu = (name: string, event: MouseEvent<HTMLButtonElement>) => {',
    'const dismissTabMenu = (restoreFocus: boolean) => {',
    'const runTabMenu = (item: SceneTabMenuItem) => {',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  for (const needle of [
    'const [menu, setMenu] =',
    'const openTabMenu =',
    'const openTabMenuByKey =',
    'const dismissTabMenu =',
    'const runTabMenu =',
    'const menuRow = menu === null',
    'const menuModel =',
  ]) {
    assert.ok(!tabs.includes(needle), `body must not keep ${needle}`);
  }

  // The body keeps the inline rename state, timer/bridge/input refs, command
  // funnel and rename/restore handlers; the read state, pending action,
  // problem, refresh nonce and their refs live in the data hook.
  for (const needle of [
    'const [rename, setRename] = useState<SceneRenameEdit | null>(null);',
    'const restoreTimerRef = useRef<number | null>(null);',
    'const restoreActionRef = useRef<',
    'const renameInputRef = useRef<HTMLInputElement | null>(null);',
    'const submitAction = (',
    'const queueRestore = (name: string, detail: number) => {',
    'const beginRename = (name: string) => {',
    'const cancelRename = () => {',
    'const submitRename = () => {',
    'const changeRenameDraft = (value: string) => {',
    'const renameBlur = () => {',
    'const addScene = () => {',
    'shell.submitCommand(command)',
  ]) {
    assert.ok(tabs.includes(needle), needle);
  }
  for (const needle of [
    "const [data, setData] = useState<SceneTabsData>({ phase: 'idle', answer: null, reason: '' });",
    'const [pending, setPending] = useState<PendingSceneAction | null>(null);',
    'const [problem, setProblem] = useState<SceneTabsProblem | null>(null);',
    'const [refreshNonce, setRefreshNonce] = useState(0);',
    'const pendingRef = useRef<PendingSceneAction | null>(null);',
    'const readSequenceRef = useRef(0);',
    'readScenes(invoke)',
  ]) {
    assert.ok(dataHook.includes(needle), needle);
  }
  assert.equal((tabs.match(/\buseState(?:<|\()/g) ?? []).length, 1, 'one body state owner (inline rename)');
  assert.equal((dataHook.match(/\buseState(?:<|\()/g) ?? []).length, 4, 'four data state owners');
  assert.equal((hook.match(/\buseState(?:<|\()/g) ?? []).length, 1, 'one menu state owner');
  assert.equal((tabs.match(/\buseRef(?:<|\()/g) ?? []).length, 3, 'three body refs');
  assert.equal((dataHook.match(/\buseRef(?:<|\()/g) ?? []).length, 2, 'two data refs');
  assert.equal((hook.match(/\buseRef(?:<|\()/g) ?? []).length, 0, 'no hook refs');
  assert.equal((tabs.match(/\buseEffect\(/g) ?? []).length, 3, 'three body effects');
  assert.equal((dataHook.match(/\buseEffect\(/g) ?? []).length, 4, 'four data effects');
  assert.equal((hook.match(/\buseEffect\(/g) ?? []).length, 1, 'one menu close effect');
  assert.equal((tabs.match(/\buseSyncExternalStore\(/g) ?? []).length, 1, 'one active-store read');
  assert.equal((hook.match(/\buseSyncExternalStore\(/g) ?? []).length, 0, 'no active-store read in the hook');

  // The body's reset effects and rename entry close the menu through the
  // hook's own state setter; the hook never duplicates the state.
  assert.equal((tabs.match(/setMenu\(null\)/g) ?? []).length, 2, 'rename entry and the reset close callback');
  assert.ok(tabs.includes('closeMenu: () => setMenu(null),'));
  assert.equal(
    (dataHook.match(/\bcloseMenu\(\);/g) ?? []).length,
    2,
    'document and visibility resets close the menu',
  );
  assert.ok(tabs.includes('setMenu,\n    menuRow,'));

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
    'localStorage',
    'sessionStorage',
    'useI18n',
    'className',
    '.css',
    'window.confirm',
    'window.setTimeout',
    'window.clearTimeout',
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

test('the hook preserves open, gate, dismiss, focus-return and delete-confirm ordering', async () => {
  const tabs = await readModule(TABS);
  const hook = await readModule(HOOK);

  // Hook internal registration and handler order.
  const stateAt = hook.indexOf('const [menu, setMenu] = useState<SceneTabMenuState | null>(null);');
  const effectAt = hook.indexOf('useEffect(() => {');
  const rowAt = hook.indexOf('const menuRow = menu === null');
  const modelAt = hook.indexOf('const menuModel = menu !== null && menuRow !== null');
  const keyAt = hook.indexOf('const openTabMenuByKey =');
  const openAt = hook.indexOf('const openTabMenu =');
  const dismissAt = hook.indexOf('const dismissTabMenu =');
  const runAt = hook.indexOf('const runTabMenu =');
  const returnAt = hook.indexOf('  return {');
  assert.ok(
    stateAt > 0 && stateAt < effectAt && effectAt < rowAt && rowAt < modelAt
      && modelAt < keyAt && keyAt < openAt && openAt < dismissAt && dismissAt < runAt
      && runAt < returnAt,
    'state, close effect, model and handlers keep their order',
  );
  assert.ok(hook.includes('  }, [menu, data]);'), 'the close effect keeps its exact dependencies');
  assert.ok(
    hook.includes('if (!data.answer.scenes.some(scene => scene.name === menu.rowName)) setMenu(null);'),
    'a vanished row still closes its menu through the same condition',
  );
  assert.ok(hook.indexOf("if (data.phase !== 'ready' || data.answer === null) return;") < hook.indexOf('setMenu(null);', effectAt));

  // Keyboard entry: gate and gesture consumption keep their exact order and
  // the real button box anchors the menu.
  const keyBody = hook.slice(keyAt, openAt);
  assert.ok(keyBody.indexOf('key === null') < keyBody.indexOf('event.preventDefault();'));
  assert.ok(keyBody.indexOf('event.preventDefault();') < keyBody.indexOf('event.stopPropagation();'));
  assert.ok(keyBody.indexOf('event.stopPropagation();') < keyBody.indexOf('const allowed = sceneTabMenuAllowed({'));
  for (const gateField of ['busy,', 'restoreDisabled,', 'renaming,', 'menuOpen: menu !== null,']) {
    assert.ok(keyBody.includes(gateField), `gate ${gateField}`);
  }
  assert.ok(keyBody.includes('if (!allowed) return true;'), 'blocked gestures are still consumed');
  assert.ok(keyBody.indexOf('getBoundingClientRect()') < keyBody.indexOf('clearRestoreTimer();'));
  assert.ok(keyBody.indexOf('clearRestoreTimer();') < keyBody.indexOf('setMenu({'));
  assert.ok(keyBody.includes('rowName: name,'));
  assert.ok(keyBody.includes('x: anchor.x,'));
  assert.ok(keyBody.includes('y: anchor.y,'));
  assert.ok(keyBody.includes("phase: 'main',"));
  assert.ok(keyBody.includes('trigger: event.currentTarget,'));
  assert.ok(keyBody.includes('return true;'));
  assert.ok(!keyBody.includes('submitAction'));
  assert.ok(!keyBody.includes('beginRename'));

  // Mouse entry: the same gate and the pointer's own coordinates, no rect.
  const openBody = hook.slice(openAt, dismissAt);
  assert.ok(openBody.indexOf('event.preventDefault();') < openBody.indexOf('if (restoreDisabled || renaming) return;'));
  assert.ok(openBody.indexOf('event.stopPropagation();') < openBody.indexOf('if (restoreDisabled || renaming) return;'));
  assert.ok(openBody.indexOf('clearRestoreTimer();') < openBody.indexOf('setMenu({'));
  assert.ok(openBody.includes('x: event.clientX,'));
  assert.ok(openBody.includes('y: event.clientY,'));
  assert.ok(openBody.includes('trigger: event.currentTarget,'));
  assert.ok(!openBody.includes('getBoundingClientRect'));
  assert.ok(!openBody.includes('submitAction'));
  assert.ok(!openBody.includes('beginRename'));

  // Dismiss: the trigger is read before clearing, focus returns afterwards.
  const dismissBody = hook.slice(dismissAt, runAt);
  assert.ok(dismissBody.indexOf('const trigger = menu?.trigger ?? null;') < dismissBody.indexOf('setMenu(null);'));
  assert.ok(dismissBody.indexOf('setMenu(null);') < dismissBody.indexOf('if (restoreFocus) trigger?.focus?.({ preventScroll: true });'));
  assert.equal(hook.split('if (restoreFocus) trigger?.focus?.({ preventScroll: true });').length - 1, 1);
  assert.ok(!dismissBody.includes('submitAction'));

  // Run: delete keeps its confirming second step; rename closes the menu
  // before opening the editor; restore/update dispatch through the body.
  const runBody = hook.slice(runAt, returnAt);
  assert.ok(runBody.includes("if (current.phase === 'confirmDelete') {"));
  assert.ok(runBody.indexOf('dismissTabMenu(true);') < runBody.indexOf('if (item.id === SCENE_TAB_MENU_CONFIRM_ITEMS.confirm) {'));
  assert.ok(runBody.indexOf('if (item.id === SCENE_TAB_MENU_CONFIRM_ITEMS.confirm) {') < runBody.indexOf("submitAction('delete', row.name);"));
  for (const needle of [
    'case SCENE_TAB_MENU_ITEMS.restore:',
    "submitAction('restore', row.name);",
    'case SCENE_TAB_MENU_ITEMS.update:',
    "submitAction('update', row.name);",
    'case SCENE_TAB_MENU_ITEMS.rename:',
    'beginRename(row.name);',
    'case SCENE_TAB_MENU_ITEMS.delete:',
    "setMenu({ ...current, phase: 'confirmDelete' });",
  ]) {
    assert.ok(runBody.includes(needle), needle);
  }
  const renameCase = runBody.slice(
    runBody.indexOf('case SCENE_TAB_MENU_ITEMS.rename:'),
    runBody.indexOf('case SCENE_TAB_MENU_ITEMS.delete:'),
  );
  assert.ok(renameCase.indexOf('setMenu(null);') < renameCase.indexOf('beginRename(row.name);'));
  assert.ok(!runBody.includes('setActiveScene'));
  assert.ok(!runBody.includes('renameActiveScene'));
  assert.ok(!runBody.includes('submitCommand'));

  // The body's effect order and hook call position stay as before: the menu
  // close effect still registers after the rename-editor close effect, and
  // the command funnel still reads the same render's callbacks.
  const dataHook = await readModule(DATA);
  const bodyMarkers = [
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
  for (const marker of bodyMarkers) {
    const at = tabs.indexOf(marker);
    assert.ok(at > previous, `body order: ${marker}`);
    previous = at;
  }
  const dataMarkers = [
    '// A new drawing starts with no active scene, editor, timer or messages.',
    '// Hiding the strip drops an in-flight action, a pending click and its',
    '// The read: mount, document change, any executed host command (the command',
    "// Settle one in-flight action from the next fresh command/status snapshot.",
  ];
  let previousData = -1;
  for (const marker of dataMarkers) {
    const at = dataHook.indexOf(marker);
    assert.ok(at > previousData, `data order: ${marker}`);
    previousData = at;
  }
  for (const option of [
    '    data,',
    '    scenes,',
    '    active,',
    '    canScene,',
    '    busy,',
    '    ready,',
    '    restoreDisabled,',
    '    renaming: rename !== null,',
    '    clearRestoreTimer,',
    '    submitAction: (kind, name) => submitAction(kind, name),',
    '    beginRename: name => beginRename(name),',
  ]) {
    assert.ok(tabs.includes(option), option);
  }
});

test('the hook keeps the menu model on real row facts and the body keeps the confirm copy', async () => {
  const tabs = await readModule(TABS);
  const hook = await readModule(HOOK);

  assert.ok(hook.includes('    : (scenes.find(scene => scene.name === menu.rowName) ?? null);'));
  const model = hook.slice(
    hook.indexOf('const menuModel = menu !== null && menuRow !== null'),
    hook.indexOf('// Shift+F10 / ContextMenu'),
  );
  assert.ok(model.indexOf("menu.phase === 'confirmDelete'") < model.indexOf('sceneTabDeleteConfirmMenu({'));
  for (const needle of [
    'name: menuRow.name,',
    'activeName: active,',
    'canScene,',
    'busy,',
    'ready,',
    'renaming,',
  ]) {
    assert.equal(model.split(needle).length - 1, 2, `both menu models carry ${needle}`);
  }
  assert.ok(model.includes('buildSceneTabMenu({'));
  assert.ok(model.includes('    : null;'));

  assert.ok(tabs.includes("const menuMessage = menu !== null && menuRow !== null && menu.phase === 'confirmDelete'"));
  assert.ok(tabs.includes("t('concept.scene_tabs.delete_confirm', { name: menuRow.name })"));
  assert.ok(tabs.includes('menu !== null && menuRow !== null && menuModel !== null'));
});

test('both split files stay within the line budget and carry no brand or development wording', async () => {
  const tabs = await readModule(TABS);
  const dataHook = await readModule(DATA);
  const hook = await readModule(HOOK);

  const tabLines = physicalLines(tabs);
  const dataLines = physicalLines(dataHook);
  const hookLines = physicalLines(hook);
  assert.ok(tabLines >= 340 && tabLines <= 430, `ConceptSceneTabs.tsx is ${tabLines} lines`);
  assert.ok(dataLines > 150 && dataLines < 400, `useSceneTabsData.ts is ${dataLines} lines with headroom`);
  assert.ok(tabLines < 1000, 'strip body under the code-file ceiling');
  assert.ok(hookLines > 0 && hookLines < 1000, `useSceneTabMenu.ts is ${hookLines} lines`);

  for (const [name, source, banned] of [
    ['ConceptSceneTabs.tsx', tabs, CODE_BANNED],
    ['useSceneTabsData.ts', dataHook, CODE_BANNED],
    ['useSceneTabMenu.ts', hook, BANNED],
  ] as const) {
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(withoutComments(source), banned, `${name}: no brand or development wording`);
    assert.ok(!source.includes("invoke('cad_command'"), `${name}: no direct command invoke`);
    assert.ok(!source.includes('window.confirm'), `${name}: no browser confirm`);
    assert.ok(!source.includes('localStorage'), `${name}: no local persistence`);
  }
});
