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
import { BANNED, LOADED, en, tEn, tZh, zh } from "./tool-names.ts";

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
