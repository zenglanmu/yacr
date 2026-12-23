// Concept Scenes panel contract (round 124).
//
// The default-tray Scenes panel was reshaped after the official Scenes panel
// while staying honest about what this build can do: the rows are the host's
// real `cad_scenes` rows (name, space, style, 3D marker), the `+` tool saves the
// first unused automatic name with a real `SCENE SAVE`, the secondary name
// field saves an explicit name, a row restores with `SCENE RESTORE`, and a
// confirmed delete sends `SCENE DELETE`. Update Scene re-saves the shared
// active row with the same real `SCENE SAVE` grammar; Rename edits the active
// name inline and sends the quote-aware `SCENE RENAME <old> <new>` line.
// Play Animation is a local sequence over the same real restore line (no new
// host command); export still has no host command and no control. A thumbnail
// slot is a neutral labelled placeholder, never an invented picture.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { createTranslator } from '../src/i18n.ts';
import {
  nextSceneName,
  sceneRenameCommand,
  sceneRenameStoredName,
  sceneRestoreCommand,
  sceneSaveCommand,
} from '../src/domains/concept/scene-tabs.ts';
import {
  activeSceneNameFor,
  bindActiveSceneDocument,
  renameActiveScene,
  resetActiveSceneStore,
  setActiveScene,
  syncActiveSceneScenes,
} from '../src/domains/concept/active-scene.ts';
import {
  sceneDeleteCommand,
  scenePanelFailureText,
  scenePanelMeta,
  sceneRenamePanelCommand,
  sceneRenameProblemText,
  sceneRenameValidationError,
} from '../src/domains/concept/scenes-panel.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { HOST_NAMES } from './helpers.ts';

setCommandCatalog(HOST_NAMES);
const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tEn = createTranslator({ en }, 'en');
const tZh = createTranslator({ 'zh-CN': zh }, 'zh-CN');
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bhost\b|宿主/i;
const LOADED = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 3, empty: false, rows: [], mixedKeys: [] },
};

test('the + tool names the next scene and builds a real SCENE SAVE line', () => {
  // The automatic name reuses the shared host-folded collision check, through
  // the panel's own bilingual template.
  assert.equal(nextSceneName([], zh['concept.scenes.default_name']), '场景 1');
  assert.equal(nextSceneName([], en['concept.scenes.default_name']), 'Scene 1');
  assert.equal(
    nextSceneName(['场景 1'], zh['concept.scenes.default_name']),
    '场景 2',
  );
  assert.equal(
    nextSceneName(['scene 1', '  SCENE 2 '], en['concept.scenes.default_name']),
    'Scene 3',
  );
  assert.equal(
    sceneSaveCommand(nextSceneName(['Scene 1'], en['concept.scenes.default_name'])),
    'SCENE SAVE Scene 2',
  );
  assert.equal(
    sceneSaveCommand(nextSceneName([], zh['concept.scenes.default_name'])),
    'SCENE SAVE 场景 1',
  );

  // The secondary name field trims through the same grammar; an unusable name
  // never forms a line, and the row actions build their own real lines.
  assert.equal(sceneSaveCommand('  My Scene  '), 'SCENE SAVE My Scene');
  assert.equal(sceneSaveCommand('   '), null);
  assert.equal(sceneSaveCommand('Bad\nName'), null);
  assert.equal(sceneRestoreCommand('Overview'), 'SCENE RESTORE Overview');
  assert.equal(sceneDeleteCommand('  Street View '), 'SCENE DELETE Street View');
  assert.equal(sceneDeleteCommand(''), null);
  assert.equal(sceneDeleteCommand('Tab\tName'), null);

  for (const line of [
    'SCENE SAVE Scene 2',
    'SCENE SAVE 场景 1',
    'SCENE RESTORE Overview',
    'SCENE DELETE Street View',
  ]) {
    assert.deepEqual(admitCommandText(line, { status: LOADED }), {
      kind: 'admitted',
      command: line,
      reasonKey: null,
    });
  }
});

test('row facts are the host space/style and 3D marker, never invented', () => {
  const threeD = '3D';
  assert.deepEqual(
    scenePanelMeta({ name: 'A', is3d: false, space: 'Model', style: 'SHADED' }, threeD),
    ['Model', 'SHADED'],
  );
  assert.deepEqual(
    scenePanelMeta({ name: 'B', is3d: true, space: 'A1', style: 'WIREFRAME' }, threeD),
    ['A1', 'WIREFRAME', '3D'],
  );
  // A missing field is omitted rather than filled with a placeholder word.
  assert.deepEqual(
    scenePanelMeta({ name: 'C', is3d: false, space: '  ', style: '' }, threeD),
    [],
  );
  assert.deepEqual(
    scenePanelMeta({ name: 'D', is3d: true, space: '', style: 'SHADED' }, threeD),
    ['SHADED', '3D'],
  );
});

test('panel failures report the host words and the unconfirmed save/delete', () => {
  assert.equal(
    scenePanelFailureText(tEn, 'save', { kind: 'host', detail: 'scene.exists: A' }),
    'Could not save the scene: scene.exists: A',
  );
  assert.equal(
    scenePanelFailureText(tEn, 'restore', { kind: 'host', detail: 'scene.unknown: A' }),
    'Could not restore the scene: scene.unknown: A',
  );
  assert.equal(
    scenePanelFailureText(tEn, 'delete', { kind: 'host', detail: 'scene.unknown: A' }),
    'Could not delete the scene: scene.unknown: A',
  );
  assert.equal(
    scenePanelFailureText(tZh, 'save', { kind: 'host', detail: 'scene.exists: A' }),
    '保存场景失败：scene.exists: A',
  );
  const unsupported = { kind: 'unsupported', command: 'SCENE SAVE A', reasonKey: 'command.unsupported' };
  assert.equal(
    scenePanelFailureText(tEn, 'save', { kind: 'result', result: unsupported }),
    'Could not save the scene: Command SCENE SAVE A is not supported yet.',
  );
  assert.equal(
    scenePanelFailureText(tEn, 'delete', {
      kind: 'result',
      result: { kind: 'failed', command: 'SCENE DELETE A', error: 'CAD_COMMAND_NOT_ACCEPTED' },
    }),
    'Could not delete the scene: Operation failed: CAD_COMMAND_NOT_ACCEPTED',
  );
  assert.equal(
    scenePanelFailureText(tEn, 'save', { kind: 'unconfirmed' }),
    en['concept.scenes.save_unconfirmed'],
  );
  assert.equal(
    scenePanelFailureText(tEn, 'delete', { kind: 'unconfirmed' }),
    en['concept.scenes.delete_unconfirmed'],
  );
});

test('ScenesBody renders the official panel shape over real reads and lines', async () => {
  const source = await readModule('domains/concept/ConceptScenesPanel.tsx');
  const dataHook = await readModule('domains/concept/useScenesPanelData.ts');
  const header = await readModule('domains/concept/ScenesPanelHeader.tsx');
  const list = await readModule('domains/concept/ScenesPanelList.tsx');
  const actions = await readModule('domains/concept/ScenesPanelActions.tsx');
  const row = await readModule('domains/concept/ScenePanelRow.tsx');
  const helpers = await readModule('domains/concept/scenes-panel.ts');
  const needed = [
    "import './concept-scenes-panel.css';",
    'sceneNameForCommand(rawName)',
    'sceneSaveCommand(sceneName)',
    'sceneRestoreCommand(sceneName)',
    'sceneDeleteCommand(sceneName)',
    'sceneTabsBaseline(',
    'sceneTabsTransition({',
    'scenePanelFailureText(t, problem.action, problem.failure)',
    "nextSceneName(existing, t('concept.scenes.default_name'))",
    'shell.submitCommand(command)',
    "kind: 'host'",
    'aria-busy={busy || loading ? true : undefined}',
    'className="concept-scenespanel"',
    "t('concept.scenes.no_document')",
    'readSequenceRef',
    "const errorReason = state.phase === 'error' ? state.reason : null;",
    'errorReason={errorReason}',
    'problemText={problemText}',
    'addDisabled={addDisabled}',
    'onRetry={() => setNonce(value => value + 1)}',
    'onAdd={addScene}',
    'saveDisabled={saveDisabled}',
    'onSave={saveNamed}',
    'onNameChange={setName}',
    'playDelayDraft={playDelayDraft}',
    'playDelayError={playDelayError}',
    'changePlayDelay={changePlayDelay}',
    'normalizePlayDelayDraft={normalizePlayDelayDraft}',
    'playDelayKeyDown={playDelayKeyDown}',
    'resetPlayDelay={resetPlayDelay}',
    'playing={playing}',
    'onTogglePlay={playing ? stopPlayback : startPlayback}',
    'updateDisabled={updateDisabled}',
    'updateTitle={updateTitle}',
    'onUpdate={updateScene}',
    'renameTitle={renameTitle}',
    "errorPhase={state.phase === 'error'}",
    'loading={loading}',
    'truncated={state.answer !== null && state.answer.truncated}',
    'total={state.answer?.total ?? 0}',
  ];
  for (const needle of needed) assert.ok(source.includes(needle), needle);
  // The read state, read effect and unconfirmed save/delete settlement live in
  // the data hook; the body still binds the hook and keeps the one funnel.
  for (const needle of [
    'readScenes(invoke)',
    'findSceneName(answer.scenes, current.name)',
    "{ action: 'save', failure: { kind: 'unconfirmed' } }",
    "{ action: 'delete', failure: { kind: 'unconfirmed' } }",
    "setState({ phase: 'ready', answer, reason: '' })",
    "setState(previous => ({ phase: 'error', answer: previous.answer, reason }))",
  ]) {
    assert.ok(dataHook.includes(needle), needle);
  }
  // The alerts and add toolbar live in the header view; the body owns the
  // error reason derivation, retry nonce and add handler it binds.
  for (const needle of [
    'className="concept-scenespanel__message"',
    'role="alert"',
    "t('concept.scenes.error', { reason: errorReason })",
    "t('concept.scenes.retry')",
    'onClick={onRetry}',
    '{problemText}',
    'className="concept-scenespanel__toolbar"',
    "aria-label={t('concept.scenes.add')}",
    "title={addDisabled ? unavailableTitle : t('concept.scenes.add')}",
    'disabled={addDisabled}',
    'onClick={onAdd}',
    'className="concept-scenespanel__tool"',
  ]) {
    assert.ok(header.includes(needle), needle);
  }
  // The empty/loading state, row list and truncated note live in the list view.
  for (const needle of [
    'className="concept-scenespanel__state"',
    "t('concept.scenes.empty')",
    "t('concept.scenes.loading')",
    'errorPhase',
    '<ScenePanelRows',
    'className="concept-scenespanel__note"',
    "t('concept.scenes.truncated', { shown: scenes.length, total })",
  ]) {
    assert.ok(list.includes(needle), needle);
  }
  // The custom-name row, playback controls, Update, Rename and hint live in
  // the bottom actions view; the body passes their values and callbacks.
  for (const needle of [
    'className="concept-scenespanel__custom"',
    'className="concept-scenespanel__input"',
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
    '<ScenePlayInterval',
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
  // The row markup and row-only display props live in the extracted module;
  // the body owns the state, handlers and the one command funnel it binds.
  const rowNeeded = [
    "scenePanelMeta(scene, t('concept.scenes.three_d'))",
    'disabled={restoreDisabled}',
    "title={canScene ? t('concept.scenes.restore') : unavailableTitle}",
    "aria-label={t('concept.scenes.delete')}",
    'disabled={!canScene || busy}',
    'confirmDelete === scene.name',
    "t('concept.scenes.delete_confirm', { name })",
    "t('concept.scenes.confirm_delete')",
    "t('concept.scenes.cancel')",
    "data-active={isActive ? 'true' : undefined}",
    "aria-current={isActive ? 'true' : undefined}",
    "t('concept.scenes.list_label')",
    'role="img"',
    "aria-label={t('concept.scenes.thumbnail_unavailable')}",
    'className="concept-scenespanel__row"',
    'className="concept-scenespanel__scene"',
    'className="concept-scenespanel__card"',
    'className="concept-scenespanel__delete"',
    'className="concept-scenespanel__confirm"',
    'className="concept-scenespanel__rename-editor"',
    'onClick={onRestore}',
    'onClick={onDeleteRequest}',
    'onClick={onConfirmDelete}',
    'onClick={onCancelDelete}',
  ];
  for (const needle of rowNeeded) assert.ok(row.includes(needle), needle);
  for (const needle of [
    'onRestore={name => { submitAction(\'restore\', name); }}',
    'onDeleteRequest={requestDeleteConfirm}',
    'onConfirmDelete={runDeleteConfirm}',
    'onCancelDelete={cancelDeleteConfirm}',
  ]) {
    assert.ok(source.includes(needle), needle);
  }

  // One read site and one funnel site: no second IPC, no local rows.
  assert.equal(dataHook.split('readScenes(invoke)').length - 1, 1);
  assert.ok(!source.includes('readScenes(invoke)'), 'the read site lives in the data hook');
  assert.equal(source.split('shell.submitCommand(').length - 1, 1);
  assert.ok(!source.includes("invoke('cad_command'"), 'never a second cad_command site');
  assert.ok(!source.includes('localStorage'), 'no local scene persistence');
  assert.ok(!source.includes('window.confirm'));
  // A save/delete becomes visible only after the fresh read agrees.
  assert.ok(
    dataHook.indexOf('findSceneName(answer.scenes, current.name)')
      > dataHook.indexOf("setState({ phase: 'ready', answer, reason: '' })"),
  );
  // Errors keep the old rows visible and offer the real retry control.
  assert.ok(dataHook.includes('setState(previous => ({ phase: \'error\', answer: previous.answer, reason }))'));
  assert.ok(source.includes('setNonce(value => value + 1)'));
  // No fake controls for official actions this build has no command behind.
  for (const fake of [
    'SCENE UPDATE',
    'SCENE EXPORT',
    'SCENE ANIMATION',
    'SCENE PLAY',
    '<img',
    'background-image',
    'scene.thumbnail',
  ]) {
    for (const [name, text] of [
      ['panel', source],
      ['header', header],
      ['list', list],
      ['actions', actions],
      ['row', row],
      ['helpers', helpers],
    ]) {
      assert.ok(!text.includes(fake), `${name}: ${fake}`);
    }
  }
  assert.doesNotMatch(source, /SCENE (SAVE|RESTORE|DELETE) \$\{/);
  // The delete builder is the only line this module adds.
  assert.match(helpers, /`SCENE DELETE \$\{valid\}`/);
});

test('ScenesBody lives in its own module and stays reachable from the tray dispatcher', async () => {
  const scenes = await readModule('domains/concept/ConceptScenesPanel.tsx');
  const displayBodies = await readModule('domains/ui/tray-display-bodies.tsx');
  const dispatcher = await readModule('domains/ui/tray-body.tsx');

  // The real component is defined in the concept module, not re-implemented in
  // the display bodies module that used to host it.
  assert.ok(scenes.includes('export function ScenesBody()'));
  assert.ok(!displayBodies.includes('function ScenesBody('));
  // The display bodies module keeps its public exports compatible for the
  // tray dispatcher and still provides the Shadows/Fog and Soften bodies.
  assert.ok(
    displayBodies.includes("export { ScenesBody } from '../concept/ConceptScenesPanel.tsx';"),
  );
  assert.ok(displayBodies.includes('export function DisplayBody('));
  assert.ok(displayBodies.includes('export function SoftenBody('));
  // The tray dispatcher still imports ScenesBody from the display bodies module
  // and renders it for the `scenes` panel kind.
  assert.ok(
    dispatcher.includes("import { DisplayBody, ScenesBody, SoftenBody } from './tray-display-bodies.tsx';"),
  );
  assert.ok(dispatcher.includes("case 'scenes': return <ScenesBody />;"));
});

test('the Scenes panel stylesheet carries the locked metrics and neutral placeholder', async () => {
  const css = await readModule('domains/concept/concept-scenes-panel.css');
  const fixture = JSON.parse(await readFile(
    new URL('./fixtures/sketchup-2026-scenes-panel.json', import.meta.url),
    'utf8',
  ));
  const hex = rgb => `#${rgb.map(value => value.toString(16).padStart(2, '0')).join('')}`;
  const custom = name => {
    const match = new RegExp(`--${name}:\\s*([^;]+);`).exec(css);
    assert.ok(match, `--${name}`);
    return match[1].trim();
  };
  assert.equal(custom('sw-scenespanel-toolbar-h'), `${fixture.scenesPanel.toolbarHeight}px`);
  assert.equal(custom('sw-scenespanel-tool-size'), `${fixture.scenesPanel.toolSize}px`);
  assert.equal(custom('sw-scenespanel-row-h'), `${fixture.scenesPanel.rowHeight}px`);
  assert.equal(custom('sw-scenespanel-thumb-w'), `${fixture.scenesPanel.thumbnailWidth}px`);
  assert.equal(custom('sw-scenespanel-thumb-h'), `${fixture.scenesPanel.thumbnailHeight}px`);
  assert.equal(custom('sw-scenespanel-font-size'), `${fixture.scenesPanel.fontSize}px`);
  assert.equal(custom('sw-scenespanel-name-size'), `${fixture.scenesPanel.nameFontSize}px`);
  assert.equal(custom('sw-scenespanel-meta-size'), `${fixture.scenesPanel.metaFontSize}px`);
  assert.equal(custom('sw-scenespanel-active-border'), `${fixture.scenesPanel.activeBorder}px`);
  assert.equal(custom('sw-scenespanel-radius'), `${fixture.scenesPanel.radius}px`);
  assert.equal(custom('sw-scenespanel-toolbar-bg'), hex(fixture.colors.toolbarRgb));
  assert.equal(custom('sw-scenespanel-row-bg'), hex(fixture.colors.rowRgb));
  assert.equal(custom('sw-scenespanel-active-bg'), hex(fixture.colors.activeRgb));
  assert.equal(custom('sw-scenespanel-hover-bg'), hex(fixture.colors.hoverRgb));
  assert.equal(custom('sw-scenespanel-border'), hex(fixture.colors.borderRgb));
  assert.equal(custom('sw-scenespanel-row-border'), hex(fixture.colors.rowBorderRgb));
  assert.equal(custom('sw-scenespanel-thumb-bg'), hex(fixture.colors.thumbRgb));
  assert.equal(custom('sw-scenespanel-thumb-icon'), hex(fixture.colors.thumbIconRgb));
  assert.equal(custom('sw-scenespanel-text'), hex(fixture.colors.textRgb));
  assert.equal(custom('sw-scenespanel-muted'), hex(fixture.colors.mutedRgb));
  assert.equal(custom('sw-scenespanel-icon'), hex(fixture.colors.iconRgb));
  assert.equal(custom('sw-scenespanel-disabled'), hex(fixture.colors.disabledRgb));
  assert.equal(custom('sw-scenespanel-accent'), hex(fixture.colors.accentRgb));

  // The measured reference stays ordered the way the panel shows it.
  assert.ok(fixture.referencePhysicalPx.panelWidth > 0);
  assert.ok(fixture.referencePhysicalPx.rowHeight >= fixture.referencePhysicalPx.thumbnailHeight);
  assert.ok(fixture.referencePhysicalPx.selectedBorderPx > 0);

  // The rules drive the panel from those variables and keep the tray scope.
  assert.match(css, /\.concept-scenespanel__toolbar \{[^}]*min-height: var\(--sw-scenespanel-toolbar-h\)/);
  assert.match(css, /\.concept-scenespanel__tool \{[^}]*width: var\(--sw-scenespanel-tool-size\)/);
  assert.match(css, /\.concept-scenespanel__tool \{[^}]*height: var\(--sw-scenespanel-tool-size\)/);
  assert.match(css, /\.concept-scenespanel__thumb \{[^}]*width: var\(--sw-scenespanel-thumb-w\)/);
  assert.match(css, /\.concept-scenespanel__thumb \{[^}]*height: var\(--sw-scenespanel-thumb-h\)/);
  assert.match(css, /\.concept-scenespanel__thumb \{[^}]*background: var\(--sw-scenespanel-thumb-bg\)/);
  assert.match(css, /\.concept-scenespanel__row\[data-active='true'\] \{[^}]*box-shadow: inset 0 0 0 var\(--sw-scenespanel-active-border\) var\(--sw-scenespanel-accent\)/);
  assert.match(css, /\.concept-scenespanel__scene \{[^}]*min-height: var\(--sw-scenespanel-row-h\)/);
  assert.match(css, /\.concept-scenespanel__name \{[^}]*font-size: var\(--sw-scenespanel-name-size\)/);
  assert.match(css, /\.concept-scenespanel__meta \{[^}]*font-size: var\(--sw-scenespanel-meta-size\)/);
  assert.match(css, /\.concept-tray--default \.concept-tray__body \.concept-scenespanel \.concept-scenespanel__input \{[^}]*font-size: var\(--sw-scenespanel-font-size\)/);
  assert.match(css, /\.concept-scenespanel__message \{[^}]*background: #fdf1f1/);
  assert.match(css, /\.concept-scenespanel__confirm \{[^}]*background: #fff7ea/);

  // The placeholder is a flat neutral slot: no image URL or bitmap anywhere.
  const withoutComments = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.ok(!/url\(|background-image|<img/i.test(withoutComments));
  // Every rule is scoped to the panel or the concept default tray body.
  const selectors = withoutComments
    .split('}')
    .map(chunk => chunk.split('{')[0]?.trim() ?? '')
    .filter(selector => selector !== '' && !selector.startsWith('@'));
  for (const selector of selectors) {
    for (const part of selector.split(',')) {
      const trimmed = part.trim();
      if (trimmed === '') continue;
      assert.ok(
        trimmed.includes('.concept-scenespanel') || trimmed.includes('.concept-tray--default'),
        `unscoped selector: ${trimmed}`,
      );
    }
  }
});

test('Rename builds a quote-aware SCENE RENAME line the host admits', () => {
  assert.equal(sceneRenameCommand('A', 'B'), 'SCENE RENAME A B');
  assert.equal(
    sceneRenameCommand('  My Scene  ', 'New Name'),
    'SCENE RENAME "My Scene" "New Name"',
  );
  assert.equal(
    sceneRenameCommand('Wall "A"', 'Wall \\ B'),
    'SCENE RENAME "Wall \\"A\\"" "Wall \\\\ B"',
  );
  assert.equal(sceneRenamePanelCommand('A', 'B'), 'SCENE RENAME A B');
  assert.equal(sceneRenameCommand('', 'B'), null);
  assert.equal(sceneRenameCommand('A', '   '), null);
  assert.equal(sceneRenameCommand('A', 'Bad\nName'), null);
  assert.equal(sceneRenameCommand('Bad\tName', 'B'), null);
  for (const line of [
    'SCENE RENAME A B',
    'SCENE RENAME "My Scene" "New Name"',
    'SCENE RENAME "Wall \\"A\\"" "Wall \\\\ B"',
  ]) {
    assert.deepEqual(admitCommandText(line, { status: LOADED }), {
      kind: 'admitted',
      command: line,
      reasonKey: null,
    });
  }
});

test('Rename validates the draft locally without blocking a case-only change', () => {
  const existing = ['Overview', 'Scene 1', 'Other'];
  assert.equal(sceneRenameValidationError('Overview', '   ', existing), 'empty');
  assert.equal(sceneRenameValidationError('Overview', 'Bad\nName', existing), 'control');
  assert.equal(sceneRenameValidationError('Overview', 'x'.repeat(256), existing), 'too_long');
  assert.equal(sceneRenameValidationError('Overview', 'x'.repeat(255), existing), null);
  assert.equal(sceneRenameValidationError('Overview', ' scene 1 ', existing), 'duplicate');
  assert.equal(sceneRenameValidationError('Overview', 'Scene 2', existing), null);
  assert.equal(sceneRenameValidationError('Overview', 'overview', existing), null);
  assert.equal(sceneRenameValidationError('Overview', '  Overview  ', existing), null);
  assert.equal(sceneRenameProblemText(tEn, 'empty'), en['concept.scenes.rename_empty']);
  assert.equal(sceneRenameProblemText(tZh, 'control'), zh['concept.scenes.rename_invalid']);
  assert.equal(sceneRenameProblemText(tEn, 'too_long'), en['concept.scenes.rename_too_long']);
  assert.equal(
    sceneRenameProblemText(tEn, 'duplicate'),
    en['concept.scenes.rename_duplicate'],
  );
  assert.equal(
    scenePanelFailureText(tEn, 'rename', {
      kind: 'host',
      detail: 'scene.duplicate_name: a scene named `B` already exists in this drawing',
    }),
    'Could not rename the scene: scene.duplicate_name: a scene named `B` already exists in this drawing',
  );
  assert.equal(
    scenePanelFailureText(tZh, 'rename', { kind: 'host', detail: 'scene.unknown: A' }),
    '重命名场景失败：scene.unknown: A',
  );
  assert.equal(
    scenePanelFailureText(tEn, 'rename', { kind: 'unconfirmed' }),
    en['concept.scenes.rename_unconfirmed'],
  );
});

test('panel rename confirmation uses the shared fresh-list helper for plain and case-only renames', () => {
  const rows = (...names: string[]) => names.map(name => ({ name }));

  // An ordinary rename needs the new row and no old row left behind.
  assert.equal(sceneRenameStoredName(rows('Massing'), 'Overview', 'Massing'), 'Massing');
  assert.equal(sceneRenameStoredName(rows('Overview'), 'Overview', 'Massing'), null);
  // A partial write kept both rows, so it is not a confirmed rename.
  assert.equal(
    sceneRenameStoredName(rows('Overview', 'Massing'), 'Overview', 'Massing'),
    null,
  );
  assert.equal(sceneRenameStoredName(rows(), 'Overview', 'Massing'), null);

  // A case-only rename resolves to the same folded row in the host, so the
  // old spelling still being found is expected; only the requested stored
  // spelling confirms. A stale list that still shows the old spelling must
  // not be treated as success.
  assert.equal(sceneRenameStoredName(rows('Plan'), 'Plan', 'PLAN'), null);
  assert.equal(sceneRenameStoredName(rows('PlAn'), 'Plan', 'PLAN'), null);
  assert.equal(sceneRenameStoredName(rows('PLAN'), 'Plan', 'PLAN'), 'PLAN');
  assert.equal(sceneRenameStoredName(rows('PLAN', 'Other'), 'Plan', 'PLAN'), 'PLAN');

  // Trimmed requests resolve the same way the host trims them.
  assert.equal(sceneRenameStoredName(rows('PLAN'), ' Plan ', ' PLAN '), 'PLAN');
  assert.equal(sceneRenameStoredName(rows('PLAN'), 'Plan', '   '), null);
});

test('a confirmed case-only rename rekeys the active row to the stored spelling only', () => {
  resetActiveSceneStore();
  bindActiveSceneDocument('fixture.dwg');
  setActiveScene('fixture.dwg', 'Plan');

  // A stale fresh list leaves the helper unconfirmed, so no rekey happens.
  const stale = sceneRenameStoredName([{ name: 'Plan' }], 'Plan', 'PLAN');
  assert.equal(stale, null);
  assert.equal(activeSceneNameFor('fixture.dwg'), 'Plan');

  // The confirmed stored spelling moves the active name once; a later list
  // with the new spelling keeps it.
  const stored = sceneRenameStoredName([{ name: 'PLAN' }], 'Plan', 'PLAN');
  assert.equal(stored, 'PLAN');
  assert.equal(renameActiveScene('fixture.dwg', 'Plan', stored ?? ''), true);
  assert.equal(activeSceneNameFor('fixture.dwg'), 'PLAN');
  syncActiveSceneScenes('fixture.dwg', ['PLAN']);
  assert.equal(activeSceneNameFor('fixture.dwg'), 'PLAN');

  // A row that is not the active one is never moved by the same confirmation.
  assert.equal(renameActiveScene('fixture.dwg', 'Other', 'OTHER'), false);
  assert.equal(activeSceneNameFor('fixture.dwg'), 'PLAN');

  // An ordinary rename still moves the active row to its stored new name.
  setActiveScene('fixture.dwg', 'Massing');
  const moved = sceneRenameStoredName([{ name: 'Massing 2' }], 'Massing', 'Massing 2');
  assert.equal(moved, 'Massing 2');
  assert.equal(renameActiveScene('fixture.dwg', 'Massing', moved ?? ''), true);
  assert.equal(activeSceneNameFor('fixture.dwg'), 'Massing 2');
  resetActiveSceneStore();
});

test('Rename is a real active-row editor over the one submit funnel', async () => {
  const panel = await readModule('domains/concept/ConceptScenesPanel.tsx');
  const dataHook = await readModule('domains/concept/useScenesPanelData.ts');
  const rename = await readModule('domains/concept/useScenePanelRename.ts');
  const actions = await readModule('domains/concept/ScenesPanelActions.tsx');
  const row = await readModule('domains/concept/ScenePanelRow.tsx');
  const helpers = await readModule('domains/concept/scenes-panel.ts');
  const tabs = await readModule('domains/concept/scene-tabs.ts');
  const scenesBody = panel.slice(panel.indexOf('export function ScenesBody()'));
  for (const needle of [
    'sceneRenamePanelCommand(sceneName, targetName ?? \'\')',
    "t('concept.scenes.rename')",
    "t('concept.scenes.rename_unavailable')",
    "if (kind !== 'rename') resetRenameEditor();",
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  for (const needle of [
    'renameActiveScene(documentLabel, current.name, stored)',
    'const stored = sceneRenameStoredName(',
    "{ action: 'rename', failure: { kind: 'unconfirmed' } }",
    'finishRename(current.name);',
  ]) {
    assert.ok(dataHook.includes(needle), needle);
  }
  // The rename editor state, local validation and handlers live in the hook.
  for (const needle of [
    'const [renaming, setRenaming] = useState<string | null>(null);',
    "const [renameDraft, setRenameDraft] = useState('');",
    'const [renameProblem, setRenameProblem] = useState<SceneRenameProblem | null>(null);',
    'sceneRenameValidationError(',
    'sceneRenameProblemText(t, renameProblem)',
    "event.key === 'Enter'",
    "event.key === 'Escape'",
    'if (target === renaming) { cancelRename(); return; }',
    "if (submitAction('rename', renaming, target)) setRenameProblem(null);",
    'setRenaming(active); setRenameDraft(active);',
    'const [name, setName] = useState(\'\');',
    'if (submitAction(\'save\', name)) setName(\'\');',
  ]) {
    assert.ok(rename.includes(needle), needle);
  }
  // The bottom Rename button markup lives in the actions view; the body keeps
  // the active-row gate and the inline rename action it binds.
  for (const needle of [
    'className="concept-scenespanel__rename"',
    'title={renameTitle}',
    'disabled={updateDisabled}',
    'onClick={onRename}',
    "t('concept.scenes.rename')",
  ]) {
    assert.ok(actions.includes(needle), needle);
  }
  for (const needle of [
    'className="concept-scenespanel__rename-editor"',
    'className="concept-scenespanel__rename-input"',
    'className="concept-scenespanel__rename-confirm"',
    'className="concept-scenespanel__rename-cancel"',
    'className="concept-scenespanel__rename-error"',
    "aria-label={t('concept.scenes.rename_input')}",
    "t('concept.scenes.rename_confirm')",
    'autoFocus',
  ]) {
    assert.ok(row.includes(needle), needle);
  }
  assert.ok(helpers.includes('export function sceneRenamePanelCommand('));
  assert.ok(helpers.includes('return sceneRenameCommand(from, to);'));
  assert.ok(helpers.includes('export function sceneRenameValidationError('));
  assert.ok(helpers.includes("if (action === 'rename') return t('concept.scenes.rename_failed', { reason });"));
  assert.ok(tabs.includes('export function sceneRenameCommand('));
  assert.ok(tabs.includes("return `SCENE RENAME ${sceneRenameToken(oldName)} ${sceneRenameToken(newName)}`;"));
  assert.ok(tabs.includes('export function sceneRenameStoredName('));
  // One command site, no optimistic rename, and the confirmed read re-keys
  // the shared active store before the list sync can clear an old name.
  assert.equal(scenesBody.split('shell.submitCommand(').length - 1, 1);
  const submit = scenesBody.slice(
    scenesBody.indexOf('const submitAction = ('),
    scenesBody.indexOf('const addScene'),
  );
  assert.ok(!submit.includes('renameActiveScene'));
  assert.ok(!submit.includes('setActiveScene'));
  // The only clear in submitAction is the guarded non-rename branch; a
  // rename is never cleared optimistically before the fresh read confirms it.
  assert.ok(submit.includes("if (kind !== 'rename') resetRenameEditor();"));
  assert.equal(submit.split('resetRenameEditor()').length - 1, 1);
  const renameClearLine = submit.split('\n').find(line => line.includes('resetRenameEditor()'));
  assert.ok(renameClearLine !== undefined);
  assert.match(renameClearLine, /if \(kind !== 'rename'\)/);
  assert.ok(rename.includes('const resetRenameEditor = () => {'));
  assert.ok(rename.includes("setRenaming(null); setRenameDraft(''); setRenameProblem(null);"));
  const readBranch = dataHook.slice(
    dataHook.indexOf("} else if (current.kind === 'rename'"),
    dataHook.indexOf('syncActiveSceneScenes(documentLabel, answer.scenes.map(scene => scene.name))'),
  );
  assert.ok(readBranch.includes('sceneRenameStoredName('));
  assert.ok(readBranch.includes('sceneRenameStoredName(answer.scenes, current.name, current.renameTo)'));
  assert.ok(readBranch.includes('if (stored !== null) {'));
  assert.ok(!readBranch.includes('oldRemaining'), 'no case-sensitive old-row gate');
  assert.ok(readBranch.includes('renameActiveScene(documentLabel, current.name, stored)'));
  assert.ok(
    readBranch.indexOf('renameActiveScene(')
      < readBranch.indexOf('finishRename(current.name)'),
  );
  assert.ok(rename.includes('const finishRename = (fromName: string) => {'));
  assert.ok(rename.includes('setRenaming(previous => (previous === fromName ? null : previous));'));
  assert.ok(rename.includes("setRenameDraft('');"));
  assert.ok(
    readBranch.indexOf('renameActiveScene(') > readBranch.indexOf('const stored = sceneRenameStoredName('),
  );
  // The panel imports and uses the same fresh-list helper as the tabs.
  assert.ok(dataHook.includes('sceneRenameStoredName'));
  assert.equal(dataHook.split('sceneRenameStoredName(').length - 1, 1);
  // The rename gate matches Update Scene and never guesses an active row.
  assert.ok(scenesBody.includes('const renameTitle = !canScene ? unavailableTitle'));
  assert.ok(scenesBody.includes(': active === null || !activeInList ? t(\'concept.scenes.rename_unavailable\')'));
  assert.ok(scenesBody.includes(': updateDisabled ? unavailableTitle : t(\'concept.scenes.rename\');'));
  assert.ok(!scenesBody.includes('SCENE UPDATE'));
  assert.ok(!scenesBody.includes("invoke('cad_command'"));
  assert.ok(!scenesBody.includes('localStorage'));
});

test('an unconfirmed or failed panel rename keeps the editor and never claims success', async () => {
  const panel = await readModule('domains/concept/ConceptScenesPanel.tsx');
  const dataHook = await readModule('domains/concept/useScenesPanelData.ts');
  const rename = await readModule('domains/concept/useScenePanelRename.ts');
  const scenesBody = panel.slice(panel.indexOf('export function ScenesBody()'));
  const readBranch = dataHook.slice(
    dataHook.indexOf("} else if (current.kind === 'rename'"),
    dataHook.indexOf('syncActiveSceneScenes(documentLabel, answer.scenes.map(scene => scene.name))'),
  );
  // The unconfirmed branch reports the neutral sentence and never rekeys the
  // active row or closes the editor early.
  const unconfirmed = readBranch.slice(readBranch.indexOf('} else {'));
  assert.ok(unconfirmed.includes("{ action: 'rename', failure: { kind: 'unconfirmed' } }"));
  assert.ok(!unconfirmed.includes('renameActiveScene'));
  assert.ok(!unconfirmed.includes('setRenaming'));
  assert.ok(!unconfirmed.includes('setRenameDraft'));
  assert.ok(!unconfirmed.includes('finishRename'));
  assert.ok(!unconfirmed.includes('resetEditors'));
  assert.ok(!unconfirmed.includes('resetRenameEditor'));
  // Success clears the editor only after the active rekey has run.
  assert.ok(readBranch.indexOf('renameActiveScene(') < readBranch.indexOf('finishRename(current.name)'));
  const finishRename = rename.slice(
    rename.indexOf('const finishRename = (fromName: string) => {'),
    rename.indexOf('const saveNamed = () => {'),
  );
  assert.ok(finishRename.includes('setRenaming(previous => (previous === fromName ? null : previous));'));
  assert.ok(finishRename.includes("setRenameDraft('');"));
  // A refused result/host error settles through the shared transition and
  // keeps the editor open with the host's words.
  const transitionFailed = scenesBody.slice(
    scenesBody.indexOf("if (transition.kind === 'failed') {"),
    scenesBody.indexOf("if (current.kind === 'restore') {"),
  );
  assert.ok(transitionFailed.includes("setProblem({ action: current.kind, failure: transition.failure });"));
  assert.ok(!transitionFailed.includes('setRenaming'));
  assert.ok(!transitionFailed.includes('renameActiveScene'));
  assert.ok(!transitionFailed.includes('finishRename'));
  assert.ok(!transitionFailed.includes('resetEditors'));
  assert.ok(!transitionFailed.includes('resetRenameEditor'));
  // A rejected read after an accepted rename reports unconfirmed instead of
  // clearing the editor or pretending the rename landed.
  const catchBlock = dataHook.slice(
    dataHook.indexOf('.catch((error: unknown) => {'),
    dataHook.indexOf('return () => { live = false; };'),
  );
  assert.ok(catchBlock.includes("current.kind !== 'restore'"));
  assert.ok(catchBlock.includes("{ action: current.kind, failure: { kind: 'unconfirmed' } }"));
  assert.ok(!catchBlock.includes('setRenaming'));
  assert.ok(!catchBlock.includes('renameActiveScene'));
  assert.ok(!catchBlock.includes('finishRename'));
  assert.ok(!catchBlock.includes('resetEditors'));
  assert.ok(!catchBlock.includes('resetRenameEditor'));
  // No optimistic success sentence or second confirmation path exists.
  assert.ok(!panel.includes('rename_success'));
  assert.ok(!panel.includes('rename_done'));
});

test('the Rename action and inline editor use the panel styling', async () => {
  const css = await readModule('domains/concept/concept-scenes-panel.css');
  assert.match(css, /\.concept-scenespanel__rename \{[^}]*min-height: 24px/);
  assert.match(css, /\.concept-scenespanel__rename \{[^}]*background: linear-gradient\(#fdfdfd, #eceef1\)/);
  assert.match(css, /\.concept-scenespanel__rename:disabled \{[^}]*color: var\(--sw-scenespanel-disabled\)/);
  assert.match(css, /\.concept-scenespanel__rename:focus-visible \{[^}]*outline: 2px solid var\(--focus\)/);
  assert.match(css, /\.concept-scenespanel__rename-editor \{[^}]*display: flex/);
  assert.match(css, /\.concept-scenespanel__rename-input \{[^}]*min-height: 22px/);
  assert.match(css, /\.concept-scenespanel__rename-error \{[^}]*overflow-wrap: anywhere/);
  const withoutComments = css.replace(/\/\*[\s\S]*?\*\//g, '');
  for (const selectorList of [...withoutComments.matchAll(/([^{}]+)\{/g)].map(match => match[1].trim())) {
    for (const selector of selectorList.split(',').map(part => part.trim()).filter(Boolean)) {
      assert.ok(
        selector.includes('.concept-scenespanel') || selector.includes('.concept-tray--default'),
        `unscoped selector: ${selector}`,
      );
    }
  }
  assert.ok(!/url\(|data:image/i.test(css));
});

test('the Scenes panel copy is bilingual, user-facing and free of development wording', () => {
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.scenes.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.scenes.')).sort();
  assert.deepEqual(zhKeys, enKeys);
  for (const key of zhKeys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].length > 0 && en[key].length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
  for (const suffix of [
    'add', 'default_name', 'three_d', 'thumbnail_unavailable', 'list_label',
    'delete_confirm', 'confirm_delete', 'cancel', 'retry', 'unavailable',
    'save_failed', 'restore_failed', 'delete_failed', 'save_unconfirmed',
    'delete_unconfirmed',
    'rename', 'rename_unavailable', 'rename_input', 'rename_confirm',
    'rename_failed', 'rename_unconfirmed', 'rename_empty', 'rename_invalid',
    'rename_too_long', 'rename_duplicate',
  ]) {
    assert.ok(zhKeys.includes(`concept.scenes.${suffix}`), suffix);
  }
  assert.equal(zh['concept.scenes.default_name'], '场景 {n}');
  assert.equal(en['concept.scenes.default_name'], 'Scene {n}');
  assert.match(zh['concept.scenes.delete_confirm'], /\{name\}/);
  assert.match(en['concept.scenes.delete_confirm'], /\{name\}/);
  for (const key of [
    'concept.scenes.save_failed',
    'concept.scenes.restore_failed',
    'concept.scenes.delete_failed',
    'concept.scenes.rename_failed',
  ]) {
    assert.match(zh[key], /\{reason\}/, key);
    assert.match(en[key], /\{reason\}/, key);
  }
});
