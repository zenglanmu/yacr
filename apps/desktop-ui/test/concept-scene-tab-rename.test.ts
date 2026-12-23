// Concept Scene Tabs rename contract (round 134).
//
// A tab edits its own name in place: double-click or F2 opens a prefilled,
// focused field; Enter submits the real quote-aware `SCENE RENAME` line through
// the one shell funnel, Escape/blur cancels without a command, and a local
// refusal (empty/control/too-long/duplicate) is shown neutrally before any
// command exists. A rename is confirmed only by a fresh scene list that shows
// the new name (and, unless the change is case-only, no old row); only then
// does the shared active name follow the edited row, and only when that row
// was active. These contracts pin the pure helpers, the real store semantics,
// the component wiring, the scoped styles and the bilingual copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { createTranslator } from '../src/i18n.ts';
import {
  SCENE_TAB_CLICK_DELAY_MS,
  sceneRenameCommand,
  sceneRenameStoredName,
  sceneTabClickIntent,
  sceneTabsFailureText,
} from '../src/domains/concept/scene-tabs.ts';
import {
  sceneRenameProblemText,
  sceneRenameValidationError,
} from '../src/domains/concept/scenes-panel.ts';
import {
  activeSceneNameFor,
  bindActiveSceneDocument,
  renameActiveScene,
  resetActiveSceneStore,
  setActiveScene,
  subscribeActiveScene,
  syncActiveSceneScenes,
} from '../src/domains/concept/active-scene.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tEn = createTranslator({ en }, 'en');
const tZh = createTranslator({ 'zh-CN': zh }, 'zh-CN');
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b/i;

test('a tab click restores only when it cannot still become a double-click', () => {
  // A keyboard-activated click restores at once.
  assert.equal(sceneTabClickIntent(0), 'restore');
  // The first mouse click may still become a double-click (rename).
  assert.equal(sceneTabClickIntent(1), 'defer');
  // The second and later clicks of a double-click never restore.
  assert.equal(sceneTabClickIntent(2), 'ignore');
  assert.equal(sceneTabClickIntent(3), 'ignore');
  assert.ok(SCENE_TAB_CLICK_DELAY_MS > 0, 'a deferred click waits before restoring');
  assert.ok(SCENE_TAB_CLICK_DELAY_MS <= 1000, 'the wait stays short');
});

test('tab rename reuses the panel validation and the quote-aware RENAME builder', () => {
  const existing = ['Overview', 'Scene 1', 'Other'];
  assert.equal(sceneRenameValidationError('Overview', '   ', existing), 'empty');
  assert.equal(sceneRenameValidationError('Overview', 'Bad\nName', existing), 'control');
  assert.equal(sceneRenameValidationError('Overview', 'x'.repeat(256), existing), 'too_long');
  assert.equal(sceneRenameValidationError('Overview', 'x'.repeat(255), existing), null);
  assert.equal(sceneRenameValidationError('Overview', ' scene 1 ', existing), 'duplicate');
  // The edited row is excluded from the duplicate check: a case-only change
  // and a re-trimmed same name stay possible.
  assert.equal(sceneRenameValidationError('Overview', 'overview', existing), null);
  assert.equal(sceneRenameValidationError('Overview', '  Overview  ', existing), null);
  assert.equal(sceneRenameValidationError('Overview', 'Scene 2', existing), null);
  assert.equal(sceneRenameProblemText(tEn, 'empty'), en['concept.scenes.rename_empty']);
  assert.equal(sceneRenameProblemText(tZh, 'control'), zh['concept.scenes.rename_invalid']);
  assert.equal(sceneRenameProblemText(tEn, 'too_long'), en['concept.scenes.rename_too_long']);
  assert.equal(
    sceneRenameProblemText(tEn, 'duplicate'),
    en['concept.scenes.rename_duplicate'],
  );

  // The shared quote-aware command builder: bare names stay bare, names with
  // whitespace, quotes or backslashes are quoted with the host's escapes.
  assert.equal(sceneRenameCommand('Overview', 'Massing'), 'SCENE RENAME Overview Massing');
  assert.equal(sceneRenameCommand('Old Name', 'New Name'), 'SCENE RENAME "Old Name" "New Name"');
  assert.equal(
    sceneRenameCommand('Old Name', 'New "Name" \\'),
    'SCENE RENAME "Old Name" "New \\"Name\\" \\\\"',
  );
  assert.equal(sceneRenameCommand('A', '   '), null);
  assert.equal(sceneRenameCommand('', 'B'), null);
  assert.equal(sceneRenameCommand('A', 'Bad\nName'), null);
});

test('a rename is confirmed only by the fresh list with the new name stored', () => {
  const rows = (...names) => names.map(name => ({ name }));

  // The old row is gone and the new name is stored.
  assert.equal(sceneRenameStoredName(rows('Massing'), 'Overview', 'Massing'), 'Massing');
  // The new name did not appear, or the old row is still there.
  assert.equal(sceneRenameStoredName(rows('Overview'), 'Overview', 'Massing'), null);
  assert.equal(
    sceneRenameStoredName(rows('Overview', 'Massing'), 'Overview', 'Massing'),
    null,
  );
  // Trimmed inputs resolve like the host does.
  assert.equal(
    sceneRenameStoredName(rows('Target'), ' Overview ', ' Target '),
    'Target',
  );
  assert.equal(sceneRenameStoredName(rows('Overview'), 'Overview', '   '), null);
  // A case-only rename is real: the stale old spelling never confirms it, the
  // requested new spelling does.
  assert.equal(
    sceneRenameStoredName(rows('Overview'), 'Overview', 'overview'),
    null,
  );
  assert.equal(
    sceneRenameStoredName(rows('overview'), 'Overview', 'overview'),
    'overview',
  );
});

test('the rename failure copy carries the host words and the unconfirmed sentence', () => {
  assert.equal(
    sceneTabsFailureText(tEn, 'rename', {
      kind: 'host',
      detail: 'scene.duplicate_name: a scene named `B` already exists in this drawing',
    }),
    'Could not rename the scene: scene.duplicate_name: a scene named `B` already exists in this drawing',
  );
  assert.equal(
    sceneTabsFailureText(tZh, 'rename', { kind: 'host', detail: 'scene.unknown: A' }),
    '重命名场景失败：scene.unknown: A',
  );
  const unsupported = {
    kind: 'unsupported',
    command: 'SCENE RENAME A B',
    reasonKey: 'command.unsupported',
  };
  assert.equal(
    sceneTabsFailureText(tEn, 'rename', { kind: 'result', result: unsupported }),
    'Could not rename the scene: Command SCENE RENAME A B is not supported yet.',
  );
  assert.equal(
    sceneTabsFailureText(tEn, 'rename', { kind: 'unconfirmed' }),
    en['concept.scene_tabs.rename_unconfirmed'],
  );
  assert.equal(
    sceneTabsFailureText(tZh, 'rename', { kind: 'unconfirmed' }),
    zh['concept.scene_tabs.rename_unconfirmed'],
  );
  // The existing restore/save sentences are untouched.
  assert.equal(
    sceneTabsFailureText(tEn, 'restore', { kind: 'host', detail: 'scene.unknown: A' }),
    'Could not switch scenes: scene.unknown: A',
  );
  assert.equal(
    sceneTabsFailureText(tEn, 'save', { kind: 'unconfirmed' }),
    en['concept.scene_tabs.save_unconfirmed'],
  );
});

test('renaming a non-active tab never moves the shared active row', () => {
  resetActiveSceneStore();
  bindActiveSceneDocument('fixture.dwg');
  setActiveScene('fixture.dwg', 'Overview');
  let notifications = 0;
  const unsubscribe = subscribeActiveScene(() => { notifications += 1; });

  // The edited tab is not the active row: no rekey and no notification.
  assert.equal(renameActiveScene('fixture.dwg', 'Massing', 'Massing 2'), false);
  assert.equal(activeSceneNameFor('fixture.dwg'), 'Overview');
  assert.equal(notifications, 0);
  // The fresh list now shows the renamed row; the active row stays.
  syncActiveSceneScenes('fixture.dwg', ['Overview', 'Massing 2']);
  assert.equal(activeSceneNameFor('fixture.dwg'), 'Overview');
  assert.equal(notifications, 0);

  // Renaming the active row rekeys it once; the fresh list keeps the new name.
  assert.equal(renameActiveScene('fixture.dwg', 'Overview', 'Overview 2'), true);
  assert.equal(activeSceneNameFor('fixture.dwg'), 'Overview 2');
  assert.equal(notifications, 1);
  syncActiveSceneScenes('fixture.dwg', ['Overview 2', 'Massing 2']);
  assert.equal(activeSceneNameFor('fixture.dwg'), 'Overview 2');

  // A late rename for another document is ignored.
  assert.equal(renameActiveScene('other.dwg', 'Overview 2', 'Late'), false);
  assert.equal(activeSceneNameFor('fixture.dwg'), 'Overview 2');
  unsubscribe();
  resetActiveSceneStore();
});

test('the tab editor opens on double-click/F2, prefill, Enter, Escape and blur', async () => {
  const tabs = await readModule('domains/concept/ConceptSceneTabs.tsx');
  const dataHook = await readModule('domains/concept/useSceneTabsData.ts');
  const source = `${tabs}\n${dataHook}`;
  const strip = await readModule('domains/concept/SceneTabStrip.tsx');
  const needed = [
    'sceneRenameCommand(name, targetName ?? \'\')',
    'sceneRenameStoredName(answer.scenes, current.name, current.renameTo)',
    'renameActiveScene(documentLabel, current.name, stored)',
    'sceneTabClickIntent(detail)',
    'SCENE_TAB_CLICK_DELAY_MS',
    'window.setTimeout(',
    'window.clearTimeout(',
    'if (pendingRef.current === null) cancelRename();',
    'setRename({ from: name, draft: name, problem: null })',
    'sceneRenameValidationError(',
    'scenes.map(scene => scene.name)',
    'setRename(previous => (',
  ];
  for (const needle of needed) assert.ok(source.includes(needle), needle);
  const displayNeeded = [
    'event.detail',
    'onDoubleClick={event => {',
    'beginRename(scene.name);',
    "event.key === 'F2'",
    'aria-keyshortcuts="F2"',
    '<input',
    'type="text"',
    'className="concept-scene-tabs__rename-input"',
    'value={rename.draft}',
    'aria-label={t(\'concept.scene_tabs.rename_input\')}',
    'placeholder={t(\'concept.scene_tabs.rename_input\')}',
    'autoFocus',
    'event.currentTarget.select()',
    'readOnly={busy}',
    'event.nativeEvent.isComposing',
    "event.key === 'Enter'",
    'submitRename();',
    "event.key === 'Escape'",
    'cancelRename();',
    'onBlur={() => {',
    'sceneRenameProblemText(t, rename.problem)',
    'aria-invalid={rename.problem !== null ? true : undefined}',
    'role="alert"',
  ];
  for (const needle of displayNeeded) assert.ok(strip.includes(needle), needle);
  // The inline editor reuses the Scenes panel's validation helpers; the
  // import also carries the tab menu's update/delete command helpers, so pin
  // the real multi-line import block instead of one formatted line.
  assert.match(
    source,
    /import \{\s*sceneDeleteCommand,\s*sceneRenameValidationError,\s*sceneUpdateCommand,\s*\} from '\.\/scenes-panel\.ts';/,
  );
  assert.match(
    strip,
    /import \{ sceneRenameProblemText \} from '\.\/scenes-panel\.ts';/,
  );

  // One funnel site, one read site, no second command path or local rows.
  assert.equal(source.split('shell.submitCommand(').length - 1, 1);
  assert.equal(source.split('readScenes(invoke)').length - 1, 1);
  assert.ok(!source.includes('invoke(\'cad_command\''));
  assert.ok(!source.includes('\'cad_command\''));
  assert.ok(!source.includes('localStorage'));
  assert.ok(!source.includes('window.confirm'));
  assert.ok(!source.includes('SCENE DELETE'));

  // Opening the editor never submits, never restores and never changes active.
  const beginBody = source.slice(
    source.indexOf('const beginRename ='),
    source.indexOf('const queueRestore ='),
  );
  assert.ok(beginBody.includes('if (restoreDisabled) return;'));
  assert.ok(beginBody.includes('clearRestoreTimer();'));
  assert.ok(beginBody.includes('setProblem(null);'));
  assert.ok(beginBody.includes('setRename({ from: name, draft: name, problem: null });'));
  assert.ok(!beginBody.includes('submitAction'));
  assert.ok(!beginBody.includes('renameActiveScene'));

  // Cancelling restores the tab without any command.
  const cancelBody = source.slice(
    source.indexOf('const cancelRename = () => {'),
    source.indexOf('const beginRename ='),
  );
  assert.ok(cancelBody.includes('setRename(null);'));
  assert.ok(!cancelBody.includes('submitAction'));
  assert.ok(!cancelBody.includes('submitCommand'));

  // The double-click handler only opens the editor; the first click's restore
  // was deferred and is cleared when a double-click arrives.
  const doubleClick = strip.slice(
    strip.indexOf('onDoubleClick={event => {'),
    strip.indexOf('onKeyDown={event => {', strip.indexOf('onDoubleClick={event => {')),
  );
  assert.ok(doubleClick.includes('event.preventDefault();'));
  assert.ok(doubleClick.includes('beginRename(scene.name);'));
  assert.ok(!doubleClick.includes('submitAction'));
  assert.ok(!doubleClick.includes('queueRestore'));

  const queueBody = source.slice(
    source.indexOf('const queueRestore ='),
    source.indexOf('const submitRename = () => {'),
  );
  assert.ok(queueBody.includes('if (restoreDisabled) return;'));
  assert.ok(queueBody.includes('const intent = sceneTabClickIntent(detail);'));
  assert.ok(queueBody.includes('clearRestoreTimer();'));
  assert.ok(queueBody.includes("if (intent === 'ignore') return;"));
  assert.ok(queueBody.includes("if (intent === 'restore') {"));
  assert.equal(
    queueBody.split("restoreActionRef.current('restore', name)").length - 1,
    2,
    'keyboard restores at once; a deferred click restores after the wait',
  );
  assert.ok(source.includes('restoreActionRef.current = submitAction;'));
  assert.ok(queueBody.includes('restoreTimerRef.current = window.setTimeout(() => {'));
  assert.ok(queueBody.indexOf('window.setTimeout(') > queueBody.indexOf("if (intent === 'restore') {"));

  // Enter runs the same local validation as the Scenes panel before submit;
  // a local refusal never reaches the funnel.
  const submitBody = source.slice(
    source.indexOf('const submitRename = () => {'),
    source.indexOf('return (', source.indexOf('const submitRename = () => {')),
  );
  assert.ok(submitBody.includes('if (rename === null || restoreDisabled) return;'));
  assert.ok(submitBody.includes('sceneRenameValidationError('));
  assert.ok(submitBody.includes('rename.from,'));
  assert.ok(submitBody.includes('rename.draft,'));
  assert.ok(submitBody.includes('scenes.map(scene => scene.name),'));
  assert.ok(submitBody.includes('if (invalid !== null) {'));
  assert.ok(submitBody.includes('setRename({ ...rename, problem: invalid });'));
  assert.ok(submitBody.indexOf("setRename({ ...rename, problem: invalid });")
    < submitBody.indexOf("submitAction('rename', rename.from, target)"));
  assert.ok(submitBody.includes("if (target === rename.from) {"));
  assert.ok(submitBody.includes('cancelRename();'));
  assert.ok(submitBody.includes("submitAction('rename', rename.from, target)"));
  assert.ok(submitBody.includes('setRename({ ...rename, draft: target, problem: null });'));
  assert.ok(!submitBody.includes('renameActiveScene'));
});

test('a tab rename is confirmed by the fresh list before the active name moves', async () => {
  const tabs = await readModule('domains/concept/ConceptSceneTabs.tsx');
  const dataHook = await readModule('domains/concept/useSceneTabsData.ts');
  const source = `${tabs}\n${dataHook}`;

  // No optimistic active update anywhere in the submit path.
  const submitAction = source.slice(
    source.indexOf('const submitAction'),
    source.indexOf('if (!visible) return null;'),
  );
  assert.ok(!submitAction.includes('setActiveScene'));
  assert.ok(!submitAction.includes('renameActiveScene'));
  assert.equal(source.split('renameActiveScene(').length - 1, 1);
  assert.equal(source.split('sceneRenameStoredName(').length - 1, 1);

  // The confirmation branch re-keys only the edited row, clears its editor on
  // success, and runs before the list sync can clear an old active name.
  const readBranch = source.slice(
    source.indexOf('const stored = sceneRenameStoredName('),
    source.indexOf('syncActiveSceneScenes(documentLabel, answer.scenes.map(scene => scene.name))'),
  );
  assert.ok(readBranch.includes('renameActiveScene(documentLabel, current.name, stored)'));
  assert.ok(readBranch.indexOf('const stored = sceneRenameStoredName(')
    < readBranch.indexOf('renameActiveScene('));
  assert.ok(readBranch.indexOf('renameActiveScene(')
    < readBranch.indexOf('setRename(previous => ('));
  assert.ok(readBranch.includes('setProblem({ action: \'rename\', failure: { kind: \'unconfirmed\' } });'));
  assert.ok(readBranch.includes('setProblem(null);'));

  // A failed or unconfirmed rename keeps the editor open with the host words.
  const transitionFailed = source.slice(
    source.indexOf("if (transition.kind === 'failed') {"),
    source.indexOf("if (current.kind === 'restore') {"),
  );
  assert.ok(transitionFailed.includes('setProblem({ action: current.kind, failure: transition.failure });'));
  assert.ok(!transitionFailed.includes('setRename'));
  assert.ok(!transitionFailed.includes('renameActiveScene'));
  const catchBlock = source.slice(
    source.indexOf('.catch((error: unknown) => {'),
    source.indexOf('return () => { live = false; };'),
  );
  assert.ok(catchBlock.includes('setProblem({ action: \'rename\', failure: { kind: \'unconfirmed\' } });'));
  assert.ok(!catchBlock.includes('setRename'));
  assert.ok(!catchBlock.includes('renameActiveScene'));

  // A save confirmation still matches its own row and sets the active name;
  // the rename branch never sets active directly.
  const saveBranch = source.slice(
    source.indexOf("if (current !== null && current.kind === 'save' && current.accepted) {"),
    source.indexOf('} else if ('),
  );
  assert.ok(saveBranch.includes('findSceneName(answer.scenes, current.name)'));
  assert.ok(saveBranch.includes('setActiveScene(documentLabel, stored);'));

  // A row renamed/deleted elsewhere closes its editor, but an in-flight rename
  // keeps the editor until its fresh list settles.
  assert.ok(source.includes('if (pending !== null && pending.kind === \'rename\') return;'));
  assert.ok(source.includes('if (!data.answer.scenes.some(scene => scene.name === rename.from)) setRename(null);'));

  // The accepted marker comes from the shared transition, not from queue
  // admission; save and rename both wait for a fresh read.
  assert.ok(source.includes('const acceptedPending: PendingSceneAction = { ...current, accepted: true };'));
  assert.ok(source.includes('sceneTabsTransition({'));
});

test('the rename field is scoped to the Scene Tabs stylesheet', async () => {
  const css = await readModule('domains/concept/concept-scene-tabs.css');
  assert.match(css, /\.concept-scene-tabs__tab--editing \{[^}]*height: var\(--sw-scene-tabs-tab-active-h\)/);
  assert.match(css, /\.concept-scene-tabs__tab--editing \{[^}]*background: var\(--sw-scene-tabs-active-bg\)/);
  assert.match(css, /\.concept-scene-tabs__rename-input \{[^}]*width: 100%/);
  assert.match(css, /\.concept-scene-tabs__rename-input \{[^}]*font-size: var\(--sw-scene-tabs-font-size\)/);
  assert.match(css, /\.concept-scene-tabs__rename-input:focus-visible \{[^}]*outline: 2px solid var\(--focus, var\(--sw-scene-tabs-accent\)\)/);
  assert.match(css, /\.concept-scene-tabs__rename-input\[aria-invalid='true'\] \{[^}]*border-color: #b04a4a/);
  assert.match(css, /\.concept-scene-tabs__rename-input:read-only \{[^}]*opacity: 0\.7/);
  const withoutComments = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = [...withoutComments.matchAll(/([^{}]+)\{/g)].map(match => match[1].trim());
  assert.ok(selectors.length >= 10);
  for (const selectorList of selectors) {
    for (const selector of selectorList.split(',').map(part => part.trim()).filter(Boolean)) {
      assert.ok(selector.startsWith('.concept-scene-tabs'), `unscoped selector: ${selector}`);
    }
  }
  assert.ok(!/url\(|data:image/i.test(css), 'no copied reference image');
});

test('the Scene Tabs rename copy is bilingual and free of product or development wording', async () => {
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.scene_tabs.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.scene_tabs.')).sort();
  assert.deepEqual(zhKeys, enKeys, 'both catalogs carry the same Scene Tabs keys');
  const added = [
    'concept.scene_tabs.rename_input',
    'concept.scene_tabs.rename_failed',
    'concept.scene_tabs.rename_unconfirmed',
  ];
  for (const key of added) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} empty ${key}`);
      assert.doesNotMatch(catalog[key], BANNED, `${locale} ${key}`);
    }
  }
  assert.match(zh['concept.scene_tabs.rename_failed'], /\{reason\}/);
  assert.match(en['concept.scene_tabs.rename_failed'], /\{reason\}/);
  // The local validation copy is shared with the Scenes panel.
  for (const [key, value] of Object.entries({
    'concept.scenes.rename_empty': zh['concept.scenes.rename_empty'],
    'concept.scenes.rename_invalid': zh['concept.scenes.rename_invalid'],
    'concept.scenes.rename_too_long': zh['concept.scenes.rename_too_long'],
    'concept.scenes.rename_duplicate': zh['concept.scenes.rename_duplicate'],
  })) {
    assert.equal(typeof value, 'string', key);
    assert.doesNotMatch(value, BANNED, key);
  }
  // No invented success sentence: the list itself is the evidence.
  assert.ok(!zhKeys.some(key => /rename_(success|done)/.test(key)));
  assert.ok(!enKeys.some(key => /rename_(success|done)/.test(key)));
  // Production files ship no product branding or calendar-version wording
  // outside the documentation comments that cite the measured fixture.
  const withoutComments = source => source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
  for (const path of [
    'domains/concept/ConceptSceneTabs.tsx',
    'domains/concept/useSceneTabsData.ts',
    'domains/concept/SceneTabStrip.tsx',
    'domains/concept/SceneTabContextMenu.tsx',
    'domains/concept/scene-tabs.ts',
    'domains/concept/concept-scene-tabs.css',
  ]) {
    const code = withoutComments(await readModule(path));
    assert.doesNotMatch(code, /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented/i, path);
  }
  for (const path of [
    'domains/concept/ConceptSceneTabs.tsx',
    'domains/concept/useSceneTabsData.ts',
    'domains/concept/SceneTabStrip.tsx',
    'domains/concept/SceneTabContextMenu.tsx',
    'domains/concept/scene-tabs.ts',
  ]) {
    const code = withoutComments(await readModule(path));
    assert.ok(!code.includes('invoke(\'cad_command\''), `${path}: no direct command invoke`);
  }
});
