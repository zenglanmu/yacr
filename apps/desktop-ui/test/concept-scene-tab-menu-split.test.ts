// Concept Scene Tabs context-menu overlay split structure (round 175).
//
// The strip body keeps the inline rename state, the pending restore click,
// pending window timer and the shared active-scene store; the read state,
// pending action and problem live in `useSceneTabsData.ts`. The controlled
// menu state, model and the menu open, dismiss and run handlers live in
// `useSceneTabMenu.ts`. The menu overlay
// lives in its own module and only renders the shared menu surface and its
// placement, keyboard traversal and dismissal behaviour. This suite pins that
// module boundary, the exports and the import chain so neither file grows back
// across the ceiling or imports the other cyclically.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

const TABS = 'domains/concept/ConceptSceneTabs.tsx';
const STRIP = 'domains/concept/SceneTabStrip.tsx';
const MENU = 'domains/concept/SceneTabContextMenu.tsx';
const HOOK = 'domains/concept/useSceneTabMenu.ts';
const DATA = 'domains/concept/useSceneTabsData.ts';

test('the Scene Tabs strip keeps its public entry and mounts the extracted tab menu', async () => {
  const tabs = await readModule(TABS);
  const strip = await readModule(STRIP);
  const menu = await readModule(MENU);
  const hook = await readModule(HOOK);
  const dataHook = await readModule(DATA);
  const shell = await readModule('shell/ShellChrome.tsx');

  // The host entry keeps its named export and the shell still mounts it.
  assert.match(tabs, /export function ConceptSceneTabs\(\)/);
  assert.ok(shell.includes("import { ConceptSceneTabs } from '../domains/concept/ConceptSceneTabs.tsx';"));
  assert.ok(shell.includes('<ConceptSceneTabs />'));
  assert.ok(tabs.includes("import './concept-scene-tabs.css';"), 'body keeps the stylesheet');
  assert.ok(!strip.includes('.css'), 'tab strip view relies on the body stylesheet');
  assert.ok(!menu.includes('.css'), 'overlay relies on the body stylesheet');

  // The display-only strip and message row are imported, rendered with
  // explicit props, and no longer defined inside the strip body.
  assert.match(tabs, /import \{ SceneTabStrip, SceneTabsMessage \} from '\.\/SceneTabStrip\.tsx';/);
  assert.match(tabs, /<SceneTabStrip\b/);
  assert.match(tabs, /<SceneTabsMessage\b/);
  assert.match(strip, /export function SceneTabStrip\(/);
  assert.match(strip, /export function SceneTabsMessage\(/);
  assert.doesNotMatch(tabs, /function SceneTabStrip\b/);
  assert.doesNotMatch(tabs, /function SceneTabsMessage\b/);

  // The overlay is imported, rendered with explicit props, and no longer
  // defined inside the strip body.
  assert.match(tabs, /import \{ SceneTabContextMenu \} from '\.\/SceneTabContextMenu\.tsx';/);
  assert.match(tabs, /<SceneTabContextMenu\b/);
  assert.match(tabs, /menu=\{menuModel\}/);
  assert.match(tabs, /anchor=\{\{ x: menu\.x, y: menu\.y \}\}/);
  assert.match(tabs, /label=\{t\('concept\.scene_tabs\.menu_label'\)\}/);
  assert.match(tabs, /message=\{menuMessage\}/);
  assert.match(tabs, /onRun=\{runTabMenu\}/);
  assert.match(tabs, /onDismiss=\{dismissTabMenu\}/);
  assert.doesNotMatch(tabs, /function SceneTabContextMenu\b/);
  assert.doesNotMatch(tabs, /interface SceneTabContextMenuProps\b/);
  assert.match(menu, /export function SceneTabContextMenu\(/);

  // The overlay imports the shared pure helpers and rendered copy directly.
  for (const needle of [
    "import React, { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';",
    "import { useI18n } from '../../context.ts';",
    "import { sceneTabMenuItems } from './scene-tabs.ts';",
    "import type { SceneTabMenuItem, SceneTabMenuModel } from './scene-tabs.ts';",
    'edgeEnabledIndex,',
    'nextEnabledIndex,',
    'placeContextMenu,',
  ]) {
    assert.ok(menu.includes(needle), needle);
  }
  // The overlay's whole import set is display-only and cannot reach back into
  // the strip body, its command funnel or its active store.
  const menuImports = [...menu.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual([...new Set(menuImports)].sort(), [
    '../../commands/context-menu.ts',
    '../../context.ts',
    './scene-tabs.ts',
    'react',
  ]);
  assert.doesNotMatch(menu, /from ['"][^'"]*ConceptSceneTabs[^'"]*['"]/);
  for (const name of [
    'domains/concept/scene-tabs.ts',
    'context.ts',
    'commands/context-menu.ts',
  ]) {
    const source = await readModule(name);
    assert.doesNotMatch(
      source,
      /from ['"][^'"]*SceneTabContextMenu['"]/,
      `${name}: no cycle to the overlay`,
    );
  }
  // Only the overlay chrome moved: the body keeps the menu model and the
  // dispatch table; the display view owns the tab, rename and add markup.
  assert.ok(!menu.includes('role="tab"'));
  assert.ok(!menu.includes('concept-scene-tabs__tablist'));
  assert.ok(!menu.includes('concept-scene-tabs__tab--editing'));
  assert.ok(!menu.includes('openTabMenuByKey'));
  assert.ok(!menu.includes('dismissTabMenu'));
  assert.ok(!menu.includes('runTabMenu'));
  assert.ok(hook.includes('const menuModel = menu !== null && menuRow !== null'));
  assert.ok(hook.includes('const runTabMenu = (item: SceneTabMenuItem) => {'));
  assert.ok(strip.includes('role="tablist"'));
  assert.ok(hook.includes('const openTabMenu ='));
  assert.ok(hook.includes('const openTabMenuByKey ='));
  assert.ok(hook.includes('const dismissTabMenu ='));
  assert.equal(tabs.split('<SceneTabContextMenu').length - 1, 1, 'one render site');

  // All four files stay under the code-file ceiling; the strip body keeps the
  // agreed headroom and the hook and display views stay small.
  const tabLines = tabs.split('\n').length;
  const dataLines = dataHook.split('\n').length;
  const stripLines = strip.split('\n').length;
  const menuLines = menu.split('\n').length;
  const hookLines = hook.split('\n').length;
  assert.ok(tabLines >= 340 && tabLines <= 430, `strip body ${tabLines} lines within 340-430`);
  assert.ok(tabLines < 1000, 'strip body under the code-file ceiling');
  assert.ok(dataLines > 0 && dataLines < 1000, `data hook ${dataLines} lines under the code-file ceiling`);
  assert.ok(stripLines > 0 && stripLines < 1000, `tab strip view ${stripLines} lines under the ceiling`);
  assert.ok(menuLines < 1000, `overlay ${menuLines} lines under the code-file ceiling`);
  assert.ok(hookLines > 0 && hookLines < 1000, `menu hook ${hookLines} lines under the code-file ceiling`);
});

test('the hook keeps the shared menu state and the overlay only owns placement', async () => {
  const tabs = await readModule(TABS);
  const dataHook = await readModule(DATA);
  const strip = await readModule(STRIP);
  const menu = await readModule(MENU);
  const hook = await readModule(HOOK);

  // The overlay owns only its placement and active-row index state.
  const menuStateCalls = (menu.match(/useState[(<]/g) ?? []).length;
  assert.equal(menuStateCalls, 2);
  for (const needle of [
    'const [placed, setPlaced] = useState<',
    'const [activeIndex, setActiveIndex] = useState(-1);',
  ]) {
    assert.ok(menu.includes(needle), needle);
  }
  assert.ok(!menu.includes('setMenu'), 'overlay never owns the menu anchor state');
  assert.ok(!menu.includes('menuModel'), 'overlay never builds the menu model');
  const bodyStateCalls = (tabs.match(/useState[(<]/g) ?? []).length;
  assert.equal(bodyStateCalls, 1, 'strip body keeps only the inline rename state');
  const dataStateCalls = (dataHook.match(/useState[(<]/g) ?? []).length;
  assert.equal(dataStateCalls, 4, 'data hook keeps the read, action and problem state');
  const hookStateCalls = (hook.match(/useState[(<]/g) ?? []).length;
  assert.equal(hookStateCalls, 1, 'menu hook keeps the menu state');
  const stripStateCalls = (strip.match(/useState[(<]/g) ?? []).length;
  assert.equal(stripStateCalls, 0, 'tab strip view renders values handed to it');

  // Every shared state owner, timer and ref stays in the body; the menu state
  // and its handlers live in the hook; the strip view renders values handed in.
  for (const needle of [
    'const [rename, setRename] = useState<SceneRenameEdit | null>(null);',
    'const restoreTimerRef = useRef<number | null>(null);',
    'const restoreActionRef = useRef<',
    'const renameInputRef = useRef<HTMLInputElement | null>(null);',
    'useSyncExternalStore(',
    'const queueRestore = (name: string, detail: number) => {',
    'const beginRename = (name: string) => {',
    'const cancelRename = () => {',
    'const submitRename = () => {',
    'const submitAction = (',
    'const menuMessage = menu !== null && menuRow !== null',
  ]) {
    assert.ok(tabs.includes(needle), needle);
  }
  for (const needle of [
    'const [data, setData] = useState<SceneTabsData>',
    'const [pending, setPending] = useState<PendingSceneAction | null>(null);',
    'const [problem, setProblem] = useState<SceneTabsProblem | null>(null);',
    'const [refreshNonce, setRefreshNonce] = useState(0);',
    'const pendingRef = useRef<PendingSceneAction | null>(null);',
    'const readSequenceRef = useRef(0);',
  ]) {
    assert.ok(dataHook.includes(needle), needle);
  }
  for (const needle of [
    'const [menu, setMenu] = useState<SceneTabMenuState | null>(null);',
    'const openTabMenu = (name: string, event: MouseEvent<HTMLButtonElement>) => {',
    'const openTabMenuByKey = (name: string, event: KeyboardEvent<HTMLButtonElement>): boolean => {',
    'const dismissTabMenu = (restoreFocus: boolean) => {',
    'const runTabMenu = (item: SceneTabMenuItem) => {',
    'const menuRow = menu === null',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  assert.ok(!tabs.includes('useLayoutEffect'), 'overlay placement effect stays out of the body');
  assert.ok(!tabs.includes('useMemo'), 'overlay item derivation stays out of the body');

  // The overlay is display-only: no shell, command funnel, IPC, active-store
  // write or persistence.
  for (const forbidden of [
    'useShell',
    'shell.submitCommand',
    'submitAction',
    'invoke(',
    'readScenes',
    'setActiveScene',
    'renameActiveScene',
    'bindActiveSceneDocument',
    'syncActiveSceneScenes',
    'localStorage',
    'sessionStorage',
    'setMenu',
    'setRename',
    'setPending',
    'setProblem',
  ]) {
    assert.ok(!menu.includes(forbidden), `overlay must not ${forbidden}`);
  }
});

test('the menu state owner keeps every open, dismiss and run path', async () => {
  const tabs = await readModule(TABS);
  const dataHook = await readModule(DATA);
  const menu = await readModule(MENU);
  const hook = await readModule(HOOK);

  for (const needle of [
    'setMenu({',
    'rowName: name,',
    "phase: 'main',",
    'trigger: event.currentTarget,',
    'const trigger = menu?.trigger ?? null;',
    'if (restoreFocus) trigger?.focus?.({ preventScroll: true });',
    'case SCENE_TAB_MENU_ITEMS.restore:',
    'case SCENE_TAB_MENU_ITEMS.update:',
    'case SCENE_TAB_MENU_ITEMS.rename:',
    'case SCENE_TAB_MENU_ITEMS.delete:',
    "setMenu({ ...current, phase: 'confirmDelete' });",
    'sceneTabMenuAllowed({',
    'sceneTabMenuAnchor(event.currentTarget.getBoundingClientRect())',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  assert.equal(tabs.split('shell.submitCommand(').length - 1, 1);
  assert.equal(tabs.split('readScenes(invoke)').length - 1, 0);
  assert.equal(dataHook.split('readScenes(invoke)').length - 1, 1);
  assert.ok(!hook.includes('shell.submitCommand('));
  assert.ok(!hook.includes('readScenes(invoke)'));

  // The overlay still owns the surface keyboard/pointer contract; the body
  // owns focus return to the trigger and every dispatched command.
  for (const needle of [
    'role="menu"',
    'role="menuitem"',
    'aria-activedescendant={activeId}',
    "document.addEventListener('pointerdown', onPointerDown, true)",
    "window.addEventListener('blur', dismiss)",
    "window.addEventListener('resize', dismiss)",
    "window.addEventListener('scroll', onScroll, true)",
  ]) {
    assert.ok(menu.includes(needle), needle);
  }
  for (const forbidden of [
    'setMenu(',
    'submitAction',
    'readScenes',
    'shell.',
    'invoke(',
    'localStorage',
    'window.confirm',
  ]) {
    assert.ok(!menu.includes(forbidden), `overlay must not ${forbidden}`);
  }
});
