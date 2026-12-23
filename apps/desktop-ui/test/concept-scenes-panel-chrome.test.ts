// Concept Scenes panel header/list/actions split structure (round 176).
//
// The Scenes body keeps every piece of shared panel state, every handler, the
// menu model and its dispatch, and the one command funnel; playback state and
// the interval binding live in its own hook. The error/problem alerts and add
// toolbar, the empty/loading state with the row list and truncated note, and
// the custom-name/play/update/rename actions live in display-only modules that
// only receive props and callbacks. This suite pins the exports, the
// import/render chain, the exact import sets, the state ownership, the DOM
// contract and the line headroom so the markup cannot drift back into the body.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

const PANEL = 'domains/concept/ConceptScenesPanel.tsx';
const HEADER = 'domains/concept/ScenesPanelHeader.tsx';
const LIST = 'domains/concept/ScenesPanelList.tsx';
const ACTIONS = 'domains/concept/ScenesPanelActions.tsx';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bhost\b|宿主|stub/i;

function physicalLines(source: string): number {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source: string): string[] {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

test('the Scenes body keeps its public entry and mounts the three extracted views in order', async () => {
  const panel = await readModule(PANEL);
  const header = await readModule(HEADER);
  const list = await readModule(LIST);
  const actions = await readModule(ACTIONS);
  const displayBodies = await readModule('domains/ui/tray-display-bodies.tsx');
  const dispatcher = await readModule('domains/ui/tray-body.tsx');

  // The host entry keeps its named export and the tray chain still reaches it.
  assert.match(panel, /export function ScenesBody\(\)/);
  assert.ok(displayBodies.includes("export { ScenesBody } from '../concept/ConceptScenesPanel.tsx';"));
  assert.match(dispatcher, /import \{[^}]*ScenesBody[^}]*\} from '\.\/tray-display-bodies\.tsx';/);
  assert.match(dispatcher, /case 'scenes': return <ScenesBody \/>;/);
  assert.ok(panel.includes("import './concept-scenes-panel.css';"), 'body keeps the stylesheet');

  // Every extracted view is a named export, imported and rendered exactly once.
  assert.match(header, /export function ScenesPanelHeader\(/);
  assert.match(list, /export function ScenesPanelList\(/);
  assert.match(actions, /export function ScenesPanelActions\(/);
  assert.ok(panel.includes("import { ScenesPanelHeader } from './ScenesPanelHeader.tsx';"));
  assert.ok(panel.includes("import { ScenesPanelList } from './ScenesPanelList.tsx';"));
  assert.ok(panel.includes("import { ScenesPanelActions } from './ScenesPanelActions.tsx';"));
  for (const name of ['ScenesPanelHeader', 'ScenesPanelList', 'ScenesPanelActions']) {
    assert.equal(panel.split(`<${name}`).length - 1, 1, `${name}: one render site`);
    assert.doesNotMatch(panel, new RegExp(`export function ${name}\\(`), `${name}: not redefined`);
    assert.ok(!panel.includes(`interface ${name}Props`), `${name}: props type lives in its module`);
  }
  assert.ok(!header.includes('export function ScenesPanelList('));
  assert.ok(!header.includes('export function ScenesPanelActions('));
  assert.ok(!list.includes('export function ScenesPanelHeader('));
  assert.ok(!list.includes('export function ScenesPanelActions('));
  assert.ok(!actions.includes('export function ScenesPanelHeader('));
  assert.ok(!actions.includes('export function ScenesPanelList('));

  // DOM order is unchanged and the controlled row menu stays in the body.
  const headerAt = panel.indexOf('<ScenesPanelHeader');
  const listAt = panel.indexOf('<ScenesPanelList');
  const actionsAt = panel.indexOf('<ScenesPanelActions');
  const menuAt = panel.indexOf('<ScenePanelContextMenu');
  assert.ok(headerAt > 0 && headerAt < listAt && listAt < actionsAt && actionsAt < menuAt,
    'header, list, actions, then the row menu');
  assert.ok(panel.includes('className="concept-scenespanel"'));
  assert.ok(panel.includes('aria-busy={busy || loading ? true : undefined}'));
  assert.ok(panel.includes("import { ScenePanelContextMenu } from './ScenePanelContextMenu.tsx';"));
  assert.match(panel, /<ScenePanelContextMenu\b/);
  assert.ok(panel.includes('menu={menuModel}'));
  assert.ok(panel.includes('onRun={runRowMenu}'));
  assert.ok(panel.includes('onDismiss={dismissRowMenu}'));

  // The body binds its existing values and callbacks as explicit props.
  for (const needle of [
    'errorReason={errorReason}',
    'problemText={problemText}',
    'addDisabled={addDisabled}',
    'unavailableTitle={unavailableTitle}',
    'onRetry={() => setNonce(value => value + 1)}',
    'onAdd={addScene}',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  for (const needle of [
    'scenes={filteredScenes}',
    'sceneCount={scenes.length}',
    'active={active}',
    'canScene={canScene}',
    'busy={busy}',
    'restoreDisabled={restoreDisabled}',
    'renaming={renaming}',
    'confirmDelete={confirmDelete}',
    'menuOpen={menu !== null}',
    'renameDraft={renameDraft}',
    'renameProblemText={renameProblemText}',
    "errorPhase={state.phase === 'error'}",
    'loading={loading}',
    'truncated={state.answer !== null && state.answer.truncated}',
    'total={state.answer?.total ?? 0}',
    'onContextMenu={openRowMenu}',
    "onRestore={name => { submitAction('restore', name); }}",
    'onDeleteRequest={requestDeleteConfirm}',
    'onConfirmDelete={runDeleteConfirm}',
    'onCancelDelete={cancelDeleteConfirm}',
    'onRowKeyDown={rowKeyDown}',
    'onRenameDraftChange={changeRenameDraft}',
    'onSubmitRename={submitRename}',
    'onCancelRename={cancelRename}',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  for (const needle of [
    'name={name}',
    'saveDisabled={saveDisabled}',
    'onNameChange={setName}',
    'onSave={saveNamed}',
    'playing={playing}',
    'playTitle={playTitle}',
    'playDisabled={playDisabled}',
    'onTogglePlay={playing ? stopPlayback : startPlayback}',
    'playDelayDraft={playDelayDraft}',
    'playDelayError={playDelayError}',
    'changePlayDelay={changePlayDelay}',
    'normalizePlayDelayDraft={normalizePlayDelayDraft}',
    'playDelayKeyDown={playDelayKeyDown}',
    'resetPlayDelay={resetPlayDelay}',
    'updateDisabled={updateDisabled}',
    'updateTitle={updateTitle}',
    'onUpdate={updateScene}',
    'renameTitle={renameTitle}',
    'onRename={beginActiveRename}',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
});

test('the extracted views keep the exact DOM, aria and control contract', async () => {
  const header = await readModule(HEADER);
  const list = await readModule(LIST);
  const actions = await readModule(ACTIONS);

  // Header: error alert with Retry, problem alert, then the add toolbar.
  for (const needle of [
    'className="concept-scenespanel__message"',
    'role="alert"',
    "t('concept.scenes.error', { reason: errorReason })",
    'className="concept-scenespanel__retry"',
    'onClick={onRetry}',
    "t('concept.scenes.retry')",
    '{problemText}',
    'className="concept-scenespanel__toolbar"',
    'className="concept-scenespanel__tool"',
    "aria-label={t('concept.scenes.add')}",
    "title={addDisabled ? unavailableTitle : t('concept.scenes.add')}",
    'disabled={addDisabled}',
    'onClick={onAdd}',
    'Icon name="plus" size={14}',
  ]) {
    assert.ok(header.includes(needle), needle);
  }
  assert.ok(header.includes('{errorReason !== null ? ('));
  assert.ok(header.includes('{problemText !== null ? ('));
  assert.ok(header.indexOf('concept-scenespanel__message') < header.indexOf('concept-scenespanel__toolbar'));

  // List: empty/loading state or the shared row list, then the truncated note.
  for (const needle of [
    'scenes.length === 0',
    '!errorPhase',
    'className="concept-scenespanel__state"',
    "loading ? t('concept.scenes.loading') : t('concept.scenes.empty')",
    '<ScenePanelRows',
    'scenes={scenes}',
    'active={active}',
    'canScene={canScene}',
    'busy={busy}',
    'unavailableTitle={unavailableTitle}',
    'restoreDisabled={restoreDisabled}',
    'renaming={renaming}',
    'confirmDelete={confirmDelete}',
    'menuOpen={menuOpen}',
    'renameDraft={renameDraft}',
    'renameProblemText={renameProblemText}',
    'onContextMenu={onContextMenu}',
    'onRestore={onRestore}',
    'onDeleteRequest={onDeleteRequest}',
    'onConfirmDelete={onConfirmDelete}',
    'onCancelDelete={onCancelDelete}',
    'onRowKeyDown={onRowKeyDown}',
    'onRenameDraftChange={onRenameDraftChange}',
    'onRenameKeyDown={onRenameKeyDown}',
    'onSubmitRename={onSubmitRename}',
    'onCancelRename={onCancelRename}',
    'truncated ? (',
    'className="concept-scenespanel__note"',
    "t('concept.scenes.truncated', { shown: scenes.length, total })",
  ]) {
    assert.ok(list.includes(needle), needle);
  }
  assert.ok(list.indexOf('concept-scenespanel__state') < list.indexOf('<ScenePanelRows'));
  assert.ok(list.indexOf('<ScenePanelRows') < list.indexOf('concept-scenespanel__note'));

  // Actions: custom-name row, Play/interval/Update/Rename group, then the hint.
  for (const needle of [
    'className="concept-scenespanel__custom"',
    'className="concept-scenespanel__input"',
    'value={name}',
    "placeholder={t('concept.scenes.name')}",
    "aria-label={t('concept.scenes.name')}",
    'disabled={!canScene || busy}',
    'onChange={event => { onNameChange(event.currentTarget.value); }}',
    'className="concept-scenespanel__save"',
    'disabled={saveDisabled}',
    'onClick={onSave}',
    "t('concept.scenes.save')",
    'className="concept-scenespanel__actions"',
    'className="concept-scenespanel__play"',
    "data-playing={playing ? 'true' : undefined}",
    "aria-label={playing ? t('concept.scenes.stop') : t('concept.scenes.play')}",
    'title={playTitle}',
    'disabled={playDisabled}',
    'onClick={onTogglePlay}',
    "{playing ? t('concept.scenes.stop') : t('concept.scenes.play')}",
    '<ScenePlayInterval',
    'draft={playDelayDraft}',
    'error={playDelayError}',
    'disabled={playing}',
    'onChange={changePlayDelay}',
    'onBlur={normalizePlayDelayDraft}',
    'onKeyDown={playDelayKeyDown}',
    'onReset={resetPlayDelay}',
    'className="concept-scenespanel__update"',
    'title={updateTitle}',
    'disabled={updateDisabled}',
    'onClick={onUpdate}',
    "t('concept.scenes.update')",
    'className="concept-scenespanel__rename"',
    'title={renameTitle}',
    'onClick={onRename}',
    "t('concept.scenes.rename')",
    'className="concept-scenespanel__hint"',
    "{t('concept.scenes.hint')} {t('concept.scenes.row_nav_hint')}",
  ]) {
    assert.ok(actions.includes(needle), needle);
  }
  assert.equal((actions.match(/disabled=\{updateDisabled\}/g) ?? []).length, 2);
  assert.ok(actions.indexOf('concept-scenespanel__custom') < actions.indexOf('concept-scenespanel__actions'));
  assert.ok(actions.indexOf('concept-scenespanel__play') < actions.indexOf('<ScenePlayInterval'));
  assert.ok(actions.indexOf('<ScenePlayInterval') < actions.indexOf('concept-scenespanel__update'));
  assert.ok(actions.indexOf('concept-scenespanel__update') < actions.indexOf('concept-scenespanel__rename'));
  assert.ok(actions.indexOf('concept-scenespanel__actions') < actions.indexOf('concept-scenespanel__hint'));
});

test('the extracted views are display-only, import only their display boundary and form no cycles', async () => {
  const panel = await readModule(PANEL);
  const header = await readModule(HEADER);
  const list = await readModule(LIST);
  const actions = await readModule(ACTIONS);

  // Exact import sets: only React types, the i18n hook, icons and display siblings.
  assert.deepEqual(importSet(header), ['../../context.ts', '../../icons.tsx']);
  assert.deepEqual(importSet(list), [
    '../../context.ts',
    './ScenePanelRow.tsx',
    './scenes.ts',
    'react',
  ]);
  assert.deepEqual(importSet(actions), [
    '../../context.ts',
    './ScenePlayInterval.tsx',
    'react',
  ]);
  for (const [name, source] of [['header', header], ['list', list], ['actions', actions]]) {
    for (const match of source.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
      assert.match(match[1], /\.(ts|tsx)$/, `${name}: explicit ${match[1]}`);
    }
    assert.doesNotMatch(source, /from ['"][^'"]*ConceptScenesPanel/, `${name}: no body import`);
    assert.doesNotMatch(source, /from ['"][^'"]*ScenesPanel(Header|List|Actions)/, `${name}: no sibling cycle`);
    assert.ok(source.includes("import { useI18n } from '../../context.ts';"), `${name}: i18n hook only`);
  }
  assert.doesNotMatch(list, /from ['"][^'"]*ScenesPanelActions/);
  assert.doesNotMatch(actions, /from ['"][^'"]*ScenesPanelList/);

  // The shared helpers and split siblings never import the extracted views back.
  for (const name of [
    'domains/concept/scenes-panel.ts',
    'domains/concept/scene-tabs.ts',
    'domains/concept/active-scene.ts',
    'domains/concept/ScenePanelRow.tsx',
    'domains/concept/ScenePanelContextMenu.tsx',
    'domains/concept/ScenePlayInterval.tsx',
    'domains/concept/scene-row-focus.ts',
    'domains/concept/scene-play-delay.ts',
  ]) {
    const source = await readModule(name);
    for (const component of ['ScenesPanelHeader', 'ScenesPanelList', 'ScenesPanelActions']) {
      assert.ok(!source.includes(component), `${name}: no cycle to ${component}`);
    }
  }

  // Display-only: no state, effect, shell, command funnel, IPC, active-store
  // write, timer or persistence in any extracted view.
  for (const [name, source] of [['header', header], ['list', list], ['actions', actions]]) {
    for (const forbidden of [
      'useState',
      'useRef',
      'useEffect',
      'useLayoutEffect',
      'useMemo',
      'useSyncExternalStore',
      'useShell',
      'shell.',
      'submitAction',
      'submitCommand',
      'readScenes',
      'invoke(',
      'setActiveScene',
      'renameActiveScene',
      'bindActiveSceneDocument',
      'syncActiveSceneScenes',
      'localStorage',
      'sessionStorage',
      'window.setTimeout',
      'document.addEventListener',
      'cad_command',
      'SCENE ',
    ]) {
      assert.ok(!source.includes(forbidden), `${name} must not ${forbidden}`);
    }
  }
});

test('the body keeps every shared state owner, handler and the one funnel; new modules own none', async () => {
  const panel = await readModule(PANEL);
  const header = await readModule(HEADER);
  const list = await readModule(LIST);
  const actions = await readModule(ACTIONS);
  const playback = await readModule('domains/concept/useScenesPlayback.ts');
  const menuHook = await readModule('domains/concept/useScenePanelMenu.ts');
  const renameHook = await readModule('domains/concept/useScenePanelRename.ts');
  const dataHook = await readModule('domains/concept/useScenesPanelData.ts');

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
    'const submitAction = (kind: ScenePanelAction, rawName: string, rawTarget?: string): boolean => {',
    'const addScene = () => {',
    'const updateScene = () => {',
    'const navigateRow = (rowName: string, event: React.KeyboardEvent<HTMLButtonElement>): boolean => {',
    'const rowKeyTargetAllowed = (target: EventTarget | null): boolean => {',
    'const rowKeyDown = (rowName: string, event: React.KeyboardEvent<HTMLButtonElement>) => {',
    'const menuMessage = menu !== null && menuRow !== null',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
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
  for (const needle of [
    "const [name, setName] = useState('');",
    'const [renaming, setRenaming] = useState<string | null>(null);',
    "const [renameDraft, setRenameDraft] = useState('');",
    'const [renameProblem, setRenameProblem] = useState<SceneRenameProblem | null>(null);',
    'const saveNamed = () => {',
    'const cancelRename = () => {',
    'const submitRename = () => {',
    'const beginRename = (rowName: string) => {',
    'const renameProblemText = renameProblem === null',
  ]) {
    assert.ok(renameHook.includes(needle), needle);
  }
  for (const needle of [
    'const [confirmDelete, setConfirmDelete] = useState<string | null>(null);',
    'const [menu, setMenu] = useState<ScenePanelMenuState | null>(null);',
    'const requestDeleteConfirm = (rowName: string) => {',
    'const cancelDeleteConfirm = () => {',
    'const openRowMenuByKey = (rowName: string, event: KeyboardEvent<HTMLButtonElement>): boolean => {',
    'const openRowMenu = (rowName: string, event: MouseEvent<HTMLLIElement>) => {',
    'const dismissRowMenu = (restoreFocus: boolean) => {',
    'const runRowMenu = (item: SceneTabMenuItem) => {',
    'const runDeleteConfirm = (rowName: string) => {',
    'const menuRow = menu === null',
    'const menuModel = menu !== null && menuRow !== null',
  ]) {
    assert.ok(menuHook.includes(needle), needle);
  }
  for (const needle of [
    'const [confirmDelete, setConfirmDelete] = useState<string | null>(null);',
    'const [menu, setMenu] = useState<ScenePanelMenuState | null>(null);',
    'const openRowMenuByKey =',
    'const openRowMenu =',
    'const dismissRowMenu =',
    'const runRowMenu =',
    'const menuRow = menu === null',
    'const menuModel =',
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
    'const documentRef = useRef<string | null>(documentLabel);',
    'const clearPlayTimer = () => {',
    'const stopPlayback = () => {',
    'const scheduleNextPlayStep = () => {',
    'const submitPlayStep = () => {',
    'const startPlayback = () => {',
  ]) {
    assert.ok(playback.includes(needle), needle);
  }
  assert.equal((panel.match(/\buseState[<(]/g) ?? []).length, 1, 'body keeps only the local search query state');
  assert.equal((dataHook.match(/\buseState[<(]/g) ?? []).length, 4, 'data hook owns the read state');
  assert.equal((menuHook.match(/\buseState[<(]/g) ?? []).length, 2, 'menu hook owns menu and confirm state');
  assert.equal((renameHook.match(/\buseState[<(]/g) ?? []).length, 4, 'rename hook owns the name and rename editor state');
  assert.equal((panel.match(/\buseRef[<(]/g) ?? []).length, 1, 'body keeps only the submitAction bridge ref');
  assert.equal((dataHook.match(/\buseRef[<(]/g) ?? []).length, 2, 'data hook owns the pending and read-sequence refs');
  assert.equal((renameHook.match(/\buseRef[<(]/g) ?? []).length, 0, 'rename hook owns no ref');
  assert.equal((renameHook.match(/\buseEffect\(/g) ?? []).length, 0, 'rename hook owns no effect');
  assert.equal((playback.match(/\buseState[<(]/g) ?? []).length, 1, 'playback hook owns playing state');
  assert.equal((playback.match(/\buseRef[<(]/g) ?? []).length, 10, 'playback hook owns playback refs');
  assert.equal((playback.match(/\buseEffect\(/g) ?? []).length, 3, 'playback hook owns its effects');
  assert.equal(dataHook.split('readScenes(invoke)').length - 1, 1, 'one read site');
  assert.ok(!panel.includes('readScenes(invoke)'), 'the read site lives in the data hook');
  assert.equal(panel.split('shell.submitCommand(').length - 1, 1, 'one funnel site');
  assert.ok(!panel.includes("invoke('"));
  assert.ok(!panel.includes('cad_command'));
  assert.ok(!panel.includes('localStorage'));
  assert.ok(!panel.includes('sessionStorage'));

  for (const [name, source] of [['header', header], ['list', list], ['actions', actions]]) {
    assert.ok(!source.includes('useState'), `${name}: no state hook`);
    assert.ok(!source.includes('useRef'), `${name}: no ref`);
    assert.ok(!source.includes('useEffect'), `${name}: no effect`);
  }
});

test('the split files stay within the line budget and carry no brand or development wording', async () => {
  const panel = await readModule(PANEL);
  const header = await readModule(HEADER);
  const list = await readModule(LIST);
  const actions = await readModule(ACTIONS);

  const panelLines = physicalLines(panel);
  assert.ok(panelLines >= 380 && panelLines <= 450, `panel body ${panelLines} lines within 380-450`);
  assert.ok(panelLines < 1000, 'panel body under the code-file ceiling');
  for (const [name, source] of [['ScenesPanelHeader.tsx', header], ['ScenesPanelList.tsx', list], ['ScenesPanelActions.tsx', actions]]) {
    const lines = physicalLines(source);
    assert.ok(lines > 0 && lines < 1000, `${name}: ${lines} lines under the code-file ceiling`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(source, BANNED, `${name}: no brand or development wording`);
  }

  // Every copy key the views render exists in both catalogs and stays neutral.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = new Set<string>();
  for (const source of [header, list, actions]) {
    for (const match of source.matchAll(/t\('([^']+)'/g)) keys.add(match[1]);
  }
  assert.ok(keys.size > 0, 'the views render catalog copy');
  for (const key of keys) {
    assert.ok(key.startsWith('concept.scenes.'), key);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
});
