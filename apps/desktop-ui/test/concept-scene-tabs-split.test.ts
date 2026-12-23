// Concept Scene Tabs display split structure (round 182).
//
// The strip body keeps the inline rename state, the command funnel, the
// click/rename handlers, the focus and rename-close effects, the active-store
// read and the JSX; the read state, pending action, problem, refresh nonce,
// reset/read/settle effects and active-row sync live in `useSceneTabsData.ts`,
// while the controlled tab menu state, model and handlers live in
// `useSceneTabMenu.ts`. The tab list, the inline rename field,
// the empty sentence, the add control and the message row live in a
// display-only component driven purely by props and callbacks; this suite pins
// that boundary, the named exports, the exact import set, the no-cycle rule and
// the line budgets so neither view grows back into the other.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

const TABS = 'domains/concept/ConceptSceneTabs.tsx';
const STRIP = 'domains/concept/SceneTabStrip.tsx';
const HOOK = 'domains/concept/useSceneTabMenu.ts';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|\bpending\b|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;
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

test('the strip body keeps its public entry and mounts the extracted strip and message row', async () => {
  const tabs = await readModule(TABS);
  const strip = await readModule(STRIP);
  const shell = await readModule('shell/ShellChrome.tsx');

  // The host keeps the named export and the shell still mounts it.
  assert.match(tabs, /export function ConceptSceneTabs\(\)/);
  assert.ok(shell.includes("import { ConceptSceneTabs } from '../domains/concept/ConceptSceneTabs.tsx';"));
  assert.ok(shell.includes('<ConceptSceneTabs />'));
  assert.ok(tabs.includes("import './concept-scene-tabs.css';"), 'the body keeps the stylesheet');
  assert.ok(!strip.includes('concept-scene-tabs.css'), 'the strip view relies on the body stylesheet');

  // Both display views are imported by name and rendered exactly once; their
  // definitions no longer live in the strip body.
  assert.ok(tabs.includes("import { SceneTabStrip, SceneTabsMessage } from './SceneTabStrip.tsx';"));
  assert.equal(tabs.split('<SceneTabStrip').length - 1, 1, 'one strip render site');
  assert.equal(tabs.split('<SceneTabsMessage').length - 1, 1, 'one message render site');
  assert.match(strip, /export function SceneTabStrip\(/);
  assert.match(strip, /export function SceneTabsMessage\(/);
  assert.doesNotMatch(tabs, /export function SceneTabStrip\(/);
  assert.doesNotMatch(tabs, /export function SceneTabsMessage\(/);

  // The body hands the views the real state values and callbacks explicitly.
  for (const needle of [
    'scenes={scenes}',
    'active={active}',
    'rename={rename}',
    'renameInputRef={renameInputRef}',
    'canScene={canScene}',
    'busy={busy}',
    'restoreDisabled={restoreDisabled}',
    'addDisabled={addDisabled}',
    'loading={loading}',
    'phase={data.phase}',
    'queueRestore={queueRestore}',
    'openTabMenu={openTabMenu}',
    'openTabMenuByKey={openTabMenuByKey}',
    'beginRename={beginRename}',
    'changeRenameDraft={changeRenameDraft}',
    'submitRename={submitRename}',
    'cancelRename={cancelRename}',
    'renameBlur={renameBlur}',
    'addScene={addScene}',
    'data={data}',
    'problem={problem}',
    'onRetry={() => setRefreshNonce(value => value + 1)}',
  ]) {
    assert.ok(tabs.includes(needle), needle);
  }
  assert.ok(!tabs.includes('concept-scene-tabs__strip'));
  assert.ok(!tabs.includes('concept-scene-tabs__message'));
});

test('the tab strip view keeps the real tab, rename, empty and add DOM', async () => {
  const strip = await readModule(STRIP);

  for (const needle of [
    'export function SceneTabStrip(',
    "const { t } = useI18n();",
    'const emptyText = scenes.length === 0',
    "t('concept.scene_tabs.loading')",
    "t('concept.scene_tabs.empty')",
    'className="concept-scene-tabs__strip"',
    'className="concept-scene-tabs__tablist"',
    'role="tablist"',
    "aria-label={t('concept.scene_tabs.label')}",
    'const selected = active === scene.name;',
    'if (rename !== null && rename.from === scene.name)',
    "'concept-scene-tabs__tab--editing'",
    'ref={renameInputRef}',
    'type="text"',
    'className="concept-scene-tabs__rename-input"',
    'value={rename.draft}',
    "aria-label={t('concept.scene_tabs.rename_input')}",
    'aria-invalid={rename.problem !== null ? true : undefined}',
    "placeholder={t('concept.scene_tabs.rename_input')}",
    'autoFocus',
    'readOnly={busy}',
    'event.currentTarget.select()',
    'changeRenameDraft(value);',
    'event.nativeEvent.isComposing',
    "event.key === 'Enter'",
    'submitRename();',
    "event.key === 'Escape'",
    'cancelRename();',
    'onBlur={() => {',
    'renameBlur();',
    'role="tab"',
    'aria-selected={selected}',
    'aria-keyshortcuts="F2"',
    'disabled={restoreDisabled}',
    "title={canScene ? scene.name : t('concept.scene_tabs.unavailable')}",
    'queueRestore(scene.name, event.detail);',
    'openTabMenu(scene.name, event);',
    'onDoubleClick={event => {',
    'event.preventDefault();',
    'beginRename(scene.name);',
    'openTabMenuByKey(scene.name, event)',
    "if (event.key === 'F2')",
    'className="concept-scene-tabs__label"',
    'concept-scene-tabs__empty',
    'className="concept-scene-tabs__add"',
    "aria-label={t('concept.scene_tabs.add')}",
    "title={addDisabled ? t('concept.scene_tabs.unavailable') : t('concept.scene_tabs.add')}",
    'disabled={addDisabled}',
    'onClick={addScene}',
    '<Icon name="plus" size={14} />',
  ]) {
    assert.ok(strip.includes(needle), needle);
  }

  // The tab list precedes the empty sentence which precedes the add control.
  assert.ok(strip.indexOf('concept-scene-tabs__tablist') < strip.indexOf('concept-scene-tabs__empty'));
  assert.ok(strip.indexOf('concept-scene-tabs__empty') < strip.indexOf('concept-scene-tabs__add'));
  // The rename field replaces the tab button before the button branch.
  assert.ok(
    strip.indexOf('if (rename !== null && rename.from === scene.name)')
      < strip.indexOf('role="tab"'),
  );
  // Only the real tab button carries the context-menu handler.
  assert.equal(strip.split('onContextMenu={').length - 1, 1);
  assert.equal(strip.split('openTabMenuByKey(scene.name, event)').length - 1, 1);
  // The add control carries no tab-menu handler.
  const addBranch = strip.slice(
    strip.indexOf('className="concept-scene-tabs__add"'),
    strip.indexOf('</button>', strip.indexOf('className="concept-scene-tabs__add"')),
  );
  assert.ok(addBranch.length > 0);
  assert.ok(!addBranch.includes('onContextMenu'));
  assert.ok(!addBranch.includes('openTabMenuByKey'));
});

test('the message row keeps the alert, retry and real failure sentences', async () => {
  const strip = await readModule(STRIP);
  const tabs = await readModule(TABS);

  for (const needle of [
    'export function SceneTabsMessage(',
    'sceneTabsFailureText(t, problem.action, problem.failure)',
    'rename !== null && rename.problem !== null',
    'sceneRenameProblemText(t, rename.problem)',
    "data.phase === 'error'",
    "t('concept.scene_tabs.read_error', { reason: data.reason })",
    'problemText !== null || renameProblemText !== null || dataText !== null',
    'className="concept-scene-tabs__message"',
    'role="alert"',
    'className="concept-scene-tabs__message-text"',
    'className="concept-scene-tabs__retry"',
    'onClick={onRetry}',
    "t('concept.scene_tabs.retry')",
  ]) {
    assert.ok(strip.includes(needle), needle);
  }
  // Problem, rename-problem and read-error sentences precede the retry button.
  assert.ok(
    strip.indexOf('{problemText}') < strip.indexOf('{renameProblemText}'),
    'problem sentence precedes the rename sentence',
  );
  assert.ok(
    strip.indexOf('{renameProblemText}') < strip.indexOf('{dataText}'),
    'rename sentence precedes the read-error sentence',
  );
  assert.ok(strip.indexOf('{dataText}') < strip.indexOf('concept-scene-tabs__retry'));
  // The retry control still bumps the body's existing refresh nonce.
  assert.ok(tabs.includes('onRetry={() => setRefreshNonce(value => value + 1)}'));
});

test('the split view imports only its display boundary and has no cycle back', async () => {
  const tabs = await readModule(TABS);
  const strip = await readModule(STRIP);

  assert.deepEqual(importSet(strip), [
    '../../context.ts',
    '../../icons.tsx',
    './scene-tabs.ts',
    './scenes-panel.ts',
    'react',
  ]);
  for (const match of strip.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
    assert.match(match[1], /\.(ts|tsx)$/, `explicit ${match[1]}`);
  }
  assert.ok(strip.includes("import type { KeyboardEvent, MouseEvent, RefObject } from 'react';"));
  assert.ok(strip.includes("import { useI18n } from '../../context.ts';"));
  assert.ok(strip.includes("import { Icon } from '../../icons.tsx';"));
  assert.ok(strip.includes("import { sceneRenameProblemText } from './scenes-panel.ts';"));
  assert.ok(strip.includes("import type { SceneRenameProblem } from './scenes-panel.ts';"));
  assert.ok(strip.includes("import { sceneTabsFailureText } from './scene-tabs.ts';"));
  assert.ok(strip.includes("import type { SceneTabsActionFailure } from './scene-tabs.ts';"));
  assert.doesNotMatch(strip, /^import ['"]/m, 'no side-effect import');
  assert.doesNotMatch(strip, /from ['"][^'"]*ConceptSceneTabs[^'"]*['"]/);
  assert.doesNotMatch(strip, /from ['"][^'"]*SceneTabContextMenu[^'"]*['"]/);
  assert.doesNotMatch(strip, /useShell/);

  // No helper, store or sibling module imports either display view back.
  for (const file of [
    'domains/concept/scene-tabs.ts',
    'domains/concept/scenes-panel.ts',
    'context.ts',
    'icons.tsx',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, /from ['"][^'"]*SceneTabStrip[^'"]*['"]/, `${file}: no cycle`);
  }
  assert.match(tabs, /import \{ SceneTabStrip, SceneTabsMessage \} from '\.\/SceneTabStrip\.tsx';/);
  assert.ok(tabs.indexOf("from './SceneTabStrip.tsx'") > 0);
});

test('the views are display-only and the strip body keeps every state owner and handler', async () => {
  const tabs = await readModule(TABS);
  const dataHook = await readModule('domains/concept/useSceneTabsData.ts');
  const strip = await readModule(STRIP);
  const hook = await readModule(HOOK);

  // No state, refs, effects, stores, shell, commands, IPC, storage, listeners
  // or global DOM access in the display view.
  assert.equal((strip.match(/\buseState(?:<|\()/g) ?? []).length, 0, 'no state');
  assert.equal((strip.match(/\buseRef(?:<|\()/g) ?? []).length, 0, 'no refs');
  assert.equal((strip.match(/\buseEffect\(/g) ?? []).length, 0, 'no effects');
  assert.doesNotMatch(strip, /\buse(SyncExternalStore|Memo|Reducer|Callback|LayoutEffect)\b/);
  for (const forbidden of [
    'useShell', 'shell.', 'invoke(', 'cad_command', 'cad_set_', 'localStorage',
    'sessionStorage', 'createPortal', 'addEventListener', 'window.', 'document.',
    'readScenes', 'submitAction', 'setActiveScene', 'renameActiveScene',
    'bindActiveSceneDocument', 'syncActiveSceneScenes', 'setMenu', 'setRename',
    'setPending', 'setProblem', 'setData', 'setRefreshNonce', 'nextSceneName',
    'sceneSaveCommand', 'sceneRestoreCommand', 'sceneRenameCommand',
    'sceneUpdateCommand', 'sceneDeleteCommand', 'sceneTabsTransition',
  ]) {
    assert.ok(!strip.includes(forbidden), `strip view must not contain ${forbidden}`);
  }

  // Every shared state owner, ref, effect and handler stays in the strip body
  // or its tab menu hook; the display view owns none of them.
  for (const needle of [
    'const [rename, setRename] = useState<SceneRenameEdit | null>(null);',
    'const restoreTimerRef = useRef<number | null>(null);',
    'const restoreActionRef = useRef<',
    'const renameInputRef = useRef<HTMLInputElement | null>(null);',
    'const activeSnapshot = useSyncExternalStore(',
    'subscribeActiveScene',
    'activeSceneSnapshot',
    'const active = activeSceneNameFor(documentLabel, activeSnapshot);',
    'sceneTabsVisible({',
    'sceneTabsBaseline(',
    'const submitAction = (',
    'const queueRestore = (name: string, detail: number) => {',
    'const beginRename = (name: string) => {',
    'const cancelRename = () => {',
    'const submitRename = () => {',
    'const changeRenameDraft = (value: string) => {',
    'const renameBlur = () => {',
    'const addScene = () => {',
    'const menuMessage = menu !== null && menuRow !== null',
    'renameInputRef.current?.focus();',
    'window.setTimeout(',
    'window.clearTimeout(',
    'if (pendingRef.current === null) cancelRename();',
    'restoreActionRef.current = submitAction;',
    'shell.submitCommand(command)',
    'if (!visible) return null;',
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
    'sceneTabsTransition({',
  ]) {
    assert.ok(dataHook.includes(needle), needle);
  }

  // The controlled tab menu state, model and handlers live in their hook.
  for (const needle of [
    'const [menu, setMenu] = useState<SceneTabMenuState | null>(null);',
    'const openTabMenuByKey = (name: string, event: KeyboardEvent<HTMLButtonElement>): boolean => {',
    'const openTabMenu = (name: string, event: MouseEvent<HTMLButtonElement>) => {',
    'const dismissTabMenu = (restoreFocus: boolean) => {',
    'const runTabMenu = (item: SceneTabMenuItem) => {',
    'const menuRow = menu === null',
    'const menuModel = menu !== null && menuRow !== null',
    'sceneTabMenuAllowed({',
    'sceneTabMenuAnchor(event.currentTarget.getBoundingClientRect())',
    'const trigger = menu?.trigger ?? null;',
    'if (restoreFocus) trigger?.focus?.({ preventScroll: true });',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  assert.ok(tabs.includes("import { useSceneTabMenu } from './useSceneTabMenu.ts';"));
  assert.equal(tabs.split('useSceneTabMenu(').length - 1, 1, 'the body calls the hook once');
  assert.ok(!tabs.includes('export function useSceneTabMenu('));
  assert.ok(!hook.includes('shell.submitCommand('));
  assert.ok(!hook.includes('readScenes(invoke)'));

  assert.equal((tabs.match(/\buseState(?:<|\()/g) ?? []).length, 1, 'one body state owner (inline rename)');
  assert.equal((dataHook.match(/\buseState(?:<|\()/g) ?? []).length, 4, 'four data state owners');
  assert.equal((hook.match(/\buseState(?:<|\()/g) ?? []).length, 1, 'one menu state owner');
  assert.equal((tabs.match(/\buseRef(?:<|\()/g) ?? []).length, 3, 'three body refs');
  assert.equal((dataHook.match(/\buseRef(?:<|\()/g) ?? []).length, 2, 'two data refs');
  assert.equal((tabs.match(/\buseEffect\(/g) ?? []).length, 3, 'three body effects');
  assert.equal((dataHook.match(/\buseEffect\(/g) ?? []).length, 4, 'four data effects');
  assert.equal((hook.match(/\buseEffect\(/g) ?? []).length, 1, 'one menu close effect');
  assert.equal((tabs.match(/\buseSyncExternalStore\(/g) ?? []).length, 1, 'one active-store read');
  assert.equal(
    (tabs.match(/\buseState(?:<|\()/g) ?? []).length
      + (dataHook.match(/\buseState(?:<|\()/g) ?? []).length
      + (hook.match(/\buseState(?:<|\()/g) ?? []).length
      + (strip.match(/\buseState(?:<|\()/g) ?? []).length,
    6,
    'the split keeps exactly the six existing state components',
  );
  assert.equal(tabs.split('shell.submitCommand(').length - 1, 1);
  assert.equal(tabs.split('readScenes(invoke)').length - 1, 0);
  assert.equal(dataHook.split('readScenes(invoke)').length - 1, 1);
  assert.equal(tabs.split('sceneTabsTransition(').length - 1, 0);
  assert.equal(dataHook.split('sceneTabsTransition(').length - 1, 1);
});

test('the split files stay within the line budget and carry no brand or development wording', async () => {
  const tabs = await readModule(TABS);
  const dataHook = await readModule('domains/concept/useSceneTabsData.ts');
  const strip = await readModule(STRIP);
  const hook = await readModule(HOOK);

  const tabLines = physicalLines(tabs);
  const dataLines = physicalLines(dataHook);
  const stripLines = physicalLines(strip);
  const hookLines = physicalLines(hook);
  assert.ok(tabLines >= 340 && tabLines <= 430, `ConceptSceneTabs.tsx is ${tabLines} lines`);
  assert.ok(dataLines > 150 && dataLines < 400, `useSceneTabsData.ts is ${dataLines} lines with headroom`);
  assert.ok(stripLines > 0 && stripLines <= 1000, `SceneTabStrip.tsx is ${stripLines} lines`);
  assert.ok(hookLines > 0 && hookLines <= 1000, `useSceneTabMenu.ts is ${hookLines} lines`);
  assert.ok(tabLines < 1000, 'strip body under the code-file ceiling');

  for (const [name, source] of [
    ['ConceptSceneTabs.tsx', tabs],
    ['useSceneTabsData.ts', dataHook],
    ['SceneTabStrip.tsx', strip],
    ['useSceneTabMenu.ts', hook],
  ] as const) {
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(withoutComments(source), CODE_BANNED, `${name}: no brand or development wording`);
    assert.ok(!source.includes("invoke('cad_command'"), `${name}: no direct command invoke`);
    assert.ok(!source.includes('window.confirm'), `${name}: no browser confirm`);
    assert.ok(!source.includes('localStorage'), `${name}: no local persistence`);
  }

  // Every literal copy key the two modules render exists in both catalogs.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = new Set<string>();
  for (const source of [tabs, dataHook, strip, hook]) {
    for (const match of source.matchAll(/\bt\('([^']+)'/g)) keys.add(match[1]);
  }
  assert.ok(keys.size > 0, 'the strip renders catalog copy');
  for (const key of keys) {
    assert.ok(key.startsWith('concept.scene_tabs.'), key);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
});
