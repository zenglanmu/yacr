// Concept Scenes panel row split structure (round 161).
//
// The Scenes body keeps every piece of shared panel state, every handler and
// the command funnel while the playback loop lives in its own hook and the
// list and each scene row's markup live in their own display-only module.
// This suite pins that module boundary, the named exports, the import/render
// chain, the import set and the line headroom so the row markup cannot drift
// back into the body.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

test('the Scenes row list is a named component imported and rendered by the body', async () => {
  const panel = await readModule('domains/concept/ConceptScenesPanel.tsx');
  const header = await readModule('domains/concept/ScenesPanelHeader.tsx');
  const list = await readModule('domains/concept/ScenesPanelList.tsx');
  const actions = await readModule('domains/concept/ScenesPanelActions.tsx');
  const row = await readModule('domains/concept/ScenePanelRow.tsx');
  const displayBodies = await readModule('domains/ui/tray-display-bodies.tsx');
  const dispatcher = await readModule('domains/ui/tray-body.tsx');

  assert.match(row, /export function ScenePanelRows\(/);
  assert.match(row, /export function ScenePanelRow\(/);
  assert.ok(row.includes('interface ScenePanelRowsProps {'));
  assert.ok(row.includes('interface ScenePanelRowProps {'));
  assert.ok(list.includes("import { ScenePanelRows } from './ScenePanelRow.tsx';"));
  assert.match(list, /<ScenePanelRows\b/);
  assert.ok(panel.includes("import { ScenesPanelList } from './ScenesPanelList.tsx';"));
  assert.match(panel, /<ScenesPanelList\b/);
  assert.ok(!panel.includes('export function ScenePanelRow('));
  assert.ok(!panel.includes('export function ScenePanelRows('));
  assert.ok(!list.includes('export function ScenePanelRow('));
  assert.ok(!list.includes('export function ScenePanelRows('));
  assert.ok(!panel.includes('interface ScenePanelRowsProps'));
  assert.ok(!panel.includes('interface ScenePanelRowProps'));

  // The body binds its existing state, handlers and display values as props;
  // the row module renders them without owning any of that state.
  for (const needle of [
    'scenes={filteredScenes}',
    'active={active}',
    'canScene={canScene}',
    'busy={busy}',
    'unavailableTitle={unavailableTitle}',
    'restoreDisabled={restoreDisabled}',
    'renaming={renaming}',
    'confirmDelete={confirmDelete}',
    'menuOpen={menu !== null}',
    'renameDraft={renameDraft}',
    'renameProblemText={renameProblemText}',
    'onContextMenu={openRowMenu}',
    'onRowKeyDown={rowKeyDown}',
    "onRestore={name => { submitAction('restore', name); }}",
    'onDeleteRequest={requestDeleteConfirm}',
    'onConfirmDelete={runDeleteConfirm}',
    'onCancelDelete={cancelDeleteConfirm}',
    'onRenameDraftChange={changeRenameDraft}',
    'onSubmitRename={submitRename}',
    'onCancelRename={cancelRename}',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }

  // The row markup moved out of the body and keeps its real DOM contract.
  for (const selector of [
    'concept-scenespanel__list',
    'concept-scenespanel__row',
    'concept-scenespanel__card',
    'concept-scenespanel__scene',
    'concept-scenespanel__thumb',
    'concept-scenespanel__text',
    'concept-scenespanel__name',
    'concept-scenespanel__meta',
    'concept-scenespanel__delete',
    'concept-scenespanel__confirm',
    'concept-scenespanel__confirm-text',
    'concept-scenespanel__confirm-yes',
    'concept-scenespanel__confirm-no',
    'concept-scenespanel__rename-editor',
    'concept-scenespanel__rename-input',
    'concept-scenespanel__rename-confirm',
    'concept-scenespanel__rename-cancel',
    'concept-scenespanel__rename-error',
  ]) {
    assert.ok(row.includes(`className="${selector}"`), `row renders ${selector}`);
    assert.ok(!panel.includes(`className="${selector}"`), `panel no longer renders ${selector}`);
  }
  for (const needle of [
    'data-active={isActive ? \'true\' : undefined}',
    'data-scene-name={name}',
    'aria-current={isActive ? \'true\' : undefined}',
    "aria-keyshortcuts={renameKeyReady ? 'ArrowUp ArrowDown Home End F2 Delete' : deleteKeyReady ? 'Delete' : undefined}",
    'onContextMenu={onContextMenu}',
    'onKeyDown={onRowKeyDown}',
    'onClick={onRestore}',
    'role="img"',
    "aria-label={t('concept.scenes.thumbnail_unavailable')}",
    'Icon name="image" size={18}',
    'Icon name="trash" size={14}',
    '{meta.join(\' · \')}',
    '{renameProblemText}',
    'autoFocus',
    'onKeyDown={onRenameKeyDown}',
    'onClick={onSubmitRename}',
    'onClick={onCancelRename}',
  ]) {
    assert.ok(row.includes(needle), needle);
  }
  assert.ok(header.includes('Icon name="plus" size={14}'));
  assert.ok(!panel.includes('Icon name="plus" size={14}'));
  assert.ok(!panel.includes('Icon name="image"'));
  assert.ok(!panel.includes('Icon name="trash"'));
  assert.ok(!actions.includes('Icon name="image"'));
  assert.ok(!actions.includes('Icon name="trash"'));

  // The tray display chain still reaches the same body export.
  assert.ok(displayBodies.includes("export { ScenesBody } from '../concept/ConceptScenesPanel.tsx';"));
  assert.ok(dispatcher.includes("import { DisplayBody, ScenesBody, SoftenBody } from './tray-display-bodies.tsx';"));
  assert.ok(dispatcher.includes("case 'scenes': return <ScenesBody />;"));
});

test('the row module is display-only, has an exact import set and no cycle back', async () => {
  const panel = await readModule('domains/concept/ConceptScenesPanel.tsx');
  const dataHook = await readModule('domains/concept/useScenesPanelData.ts');
  const row = await readModule('domains/concept/ScenePanelRow.tsx');
  const playback = await readModule('domains/concept/useScenesPlayback.ts');
  const menuHook = await readModule('domains/concept/useScenePanelMenu.ts');
  const renameHook = await readModule('domains/concept/useScenePanelRename.ts');

  // The row module imports only React types, the i18n hook, the icon set and
  // the pure presentation helpers; it cannot reach the shell, the active store
  // or the command funnel.
  const rowImports = [...row.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual([...new Set(rowImports)].sort(), [
    '../../context.ts',
    '../../icons.tsx',
    './scenes-panel.ts',
    './scenes.ts',
    'react',
  ]);
  assert.doesNotMatch(row, /from ['"][^'"]*ConceptScenesPanel[^'"]*['"]/);
  assert.doesNotMatch(row, /from ['"][^'"]*ScenePanelContextMenu[^'"]*['"]/);
  assert.doesNotMatch(row, /from ['"][^'"]*ScenePlayInterval[^'"]*['"]/);
  assert.doesNotMatch(row, /from ['"][^'"]*active-scene[^'"]*['"]/);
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
    'playTimerRef',
    'playQueueRef',
    'cad_command',
    'SCENE ',
  ]) {
    assert.ok(!row.includes(forbidden), `row must not ${forbidden}`);
  }

  // The shared helpers and split siblings never import the row module back.
  for (const [name, source] of [
    ['scenes-panel.ts', await readModule('domains/concept/scenes-panel.ts')],
    ['scene-tabs.ts', await readModule('domains/concept/scene-tabs.ts')],
    ['active-scene.ts', await readModule('domains/concept/active-scene.ts')],
    ['ScenePanelContextMenu.tsx', await readModule('domains/concept/ScenePanelContextMenu.tsx')],
    ['ScenePlayInterval.tsx', await readModule('domains/concept/ScenePlayInterval.tsx')],
    ['scene-row-focus.ts', await readModule('domains/concept/scene-row-focus.ts')],
  ]) {
    assert.ok(!source.includes('ScenePanelRow'), `${name}: no cycle to the row module`);
  }

  // Every shared state owner and handler stayed in the body.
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
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  assert.ok(dataHook.includes('const [pending, setPending] = useState<PendingSceneAction | null>(null);'));
  for (const needle of [
    'const [renaming, setRenaming] = useState<string | null>(null);',
    'const [renameDraft, setRenameDraft] = useState(\'\');',
    'const [renameProblem, setRenameProblem] = useState<SceneRenameProblem | null>(null);',
    'const saveNamed = () => {',
    'const cancelRename = () => {',
    'const submitRename = () => {',
    'const beginRename = (rowName: string) => {',
  ]) {
    assert.ok(renameHook.includes(needle), needle);
  }
  for (const needle of [
    'const [confirmDelete, setConfirmDelete] = useState<string | null>(null);',
    'const [menu, setMenu] = useState<ScenePanelMenuState | null>(null);',
    'const requestDeleteConfirm = (rowName: string) => {',
    'const cancelDeleteConfirm = () => {',
    'const openRowMenu = (rowName: string, event: MouseEvent<HTMLLIElement>) => {',
    'const dismissRowMenu = (restoreFocus: boolean) => {',
    'const runRowMenu = (item: SceneTabMenuItem) => {',
    'const runDeleteConfirm = (rowName: string) => {',
  ]) {
    assert.ok(menuHook.includes(needle), needle);
  }
  for (const needle of [
    'const [confirmDelete, setConfirmDelete] = useState<string | null>(null);',
    'const [menu, setMenu] = useState<ScenePanelMenuState | null>(null);',
    'const openRowMenu = (rowName: string, event: React.MouseEvent<HTMLLIElement>) => {',
    'const dismissRowMenu = (restoreFocus: boolean) => {',
    'const runRowMenu = (item: SceneTabMenuItem) => {',
  ]) {
    assert.ok(!panel.includes(needle), `body must not keep ${needle}`);
  }
  for (const needle of [
    'const [playing, setPlaying] = useState(false);',
    'const playingRef = useRef(false);',
    'const playTimerRef = useRef<number | null>(null);',
    'const submitPlayStep = () => {',
    'const startPlayback = () => {',
    'const stopPlayback = () => {',
    'const scheduleNextPlayStep = () => {',
    "document.addEventListener('pointerdown', onPointerDown, true);",
    'window.clearTimeout(playTimerRef.current);',
  ]) {
    assert.ok(playback.includes(needle), needle);
  }

  // Both files stay under the ceiling; the body keeps real headroom after the
  // row markup moved out, and the row module stays small.
  const panelLines = panel.endsWith('\n') ? panel.slice(0, -1).split('\n').length : panel.split('\n').length;
  assert.ok(panelLines >= 380 && panelLines <= 450, `body ${panelLines} lines within 380-450`);
  assert.ok(row.split('\n').length < 1000, 'row module stays under the code-file ceiling');
  assert.ok(playback.split('\n').length < 1000, 'playback hook stays under the code-file ceiling');
  assert.ok(menuHook.split('\n').length < 1000, 'menu hook stays under the code-file ceiling');
});
