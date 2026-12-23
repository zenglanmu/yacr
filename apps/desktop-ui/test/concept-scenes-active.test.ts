// Shared active-scene store and the Scenes panel Update Scene contract
// (round 129).
//
// The host exposes the saved scene rows but no active-scene field. Scene Tabs
// and the Scenes panel therefore share one chrome-local (session) active name:
// it starts unknown, is only recorded after a confirmed restore/save, clears
// when a fresh list no longer contains it, and drives the highlight in both
// surfaces. Update Scene re-saves the active row with the real `SCENE SAVE`
// line through the one shell funnel; when the host reports the scene unchanged
// the panel keeps the same active row and never claims a write.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { createTranslator } from '../src/i18n.ts';
import {
  activeSceneNameFor,
  activeSceneSnapshot,
  bindActiveSceneDocument,
  clearActiveScene,
  renameActiveScene,
  resetActiveSceneStore,
  setActiveScene,
  subscribeActiveScene,
  syncActiveSceneScenes,
} from '../src/domains/concept/active-scene.ts';
import {
  scenePanelFailureText,
  sceneUpdateCommand,
} from '../src/domains/concept/scenes-panel.ts';
import { sceneSaveCommand } from '../src/domains/concept/scene-tabs.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tEn = createTranslator({ en }, 'en');
const tZh = createTranslator({ 'zh-CN': zh }, 'zh-CN');
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b/i;

test('the shared active scene starts unknown and never guesses a row', () => {
  resetActiveSceneStore();
  assert.deepEqual(activeSceneSnapshot(), { document: null, name: null });
  assert.equal(activeSceneNameFor('fixture.dwg'), null);
  assert.equal(activeSceneNameFor(null), null);

  let notifications = 0;
  const unsubscribe = subscribeActiveScene(() => { notifications += 1; });

  // Binding the shown document does not invent an active row.
  bindActiveSceneDocument('fixture.dwg');
  assert.deepEqual(activeSceneSnapshot(), { document: 'fixture.dwg', name: null });
  assert.equal(activeSceneNameFor('fixture.dwg'), null);
  const afterBind = notifications;
  bindActiveSceneDocument('fixture.dwg');
  assert.equal(notifications, afterBind, 'rebinding the same document is a no-op');

  // A confirmed restore/save records the row and notifies once.
  setActiveScene('fixture.dwg', 'Overview');
  assert.equal(notifications, afterBind + 1);
  assert.equal(activeSceneNameFor('fixture.dwg'), 'Overview');
  assert.equal(activeSceneNameFor('other.dwg'), null);
  setActiveScene('fixture.dwg', 'Overview');
  assert.equal(notifications, afterBind + 1, 'the same name does not notify again');

  // A blank name or an explicit clear removes the active row.
  setActiveScene('fixture.dwg', '   ');
  assert.equal(activeSceneNameFor('fixture.dwg'), null);
  setActiveScene('fixture.dwg', 'Massing');
  clearActiveScene('fixture.dwg');
  assert.equal(activeSceneNameFor('fixture.dwg'), null);

  // A document switch clears the previous name; a late write for the old
  // document is ignored instead of overwriting the new document.
  setActiveScene('fixture.dwg', 'Massing');
  bindActiveSceneDocument('second.dwg');
  assert.equal(activeSceneNameFor('second.dwg'), null);
  assert.equal(activeSceneNameFor('fixture.dwg'), null);
  setActiveScene('fixture.dwg', 'Stale');
  assert.equal(activeSceneNameFor('second.dwg'), null);
  setActiveScene('second.dwg', 'Plan');
  assert.equal(activeSceneNameFor('second.dwg'), 'Plan');

  // A remount of the same document keeps the shared value.
  bindActiveSceneDocument('second.dwg');
  assert.equal(activeSceneNameFor('second.dwg'), 'Plan');

  unsubscribe();
  const before = notifications;
  setActiveScene('second.dwg', 'AfterUnsubscribe');
  assert.equal(notifications, before, 'unsubscribe stops notifications');

  // No document means no active scene.
  bindActiveSceneDocument(null);
  assert.deepEqual(activeSceneSnapshot(), { document: null, name: null });
});

test('a fresh scene list keeps a present active row and clears a vanished one', () => {
  resetActiveSceneStore();
  bindActiveSceneDocument('fixture.dwg');
  setActiveScene('fixture.dwg', 'Overview');
  syncActiveSceneScenes('fixture.dwg', ['Overview', 'Massing']);
  assert.equal(activeSceneNameFor('fixture.dwg'), 'Overview');
  // A stale answer for another document never touches this one.
  syncActiveSceneScenes('other.dwg', []);
  assert.equal(activeSceneNameFor('fixture.dwg'), 'Overview');
  // The active row disappeared (deleted here or changed elsewhere).
  syncActiveSceneScenes('fixture.dwg', ['Massing']);
  assert.equal(activeSceneNameFor('fixture.dwg'), null);
  // A list with one scene does not guess an active row.
  syncActiveSceneScenes('fixture.dwg', ['Massing']);
  assert.equal(activeSceneNameFor('fixture.dwg'), null);
});

test('a confirmed rename re-keys only the matching active row', () => {
  resetActiveSceneStore();
  bindActiveSceneDocument('fixture.dwg');
  setActiveScene('fixture.dwg', 'Old Name');
  let notifications = 0;
  const unsubscribe = subscribeActiveScene(() => { notifications += 1; });

  // Another active row is untouched and does not notify.
  assert.equal(renameActiveScene('fixture.dwg', 'Other', 'New'), false);
  assert.equal(activeSceneNameFor('fixture.dwg'), 'Old Name');
  assert.equal(notifications, 0);
  // A blank target or a stale document is ignored.
  assert.equal(renameActiveScene('fixture.dwg', 'Old Name', '   '), false);
  assert.equal(renameActiveScene('other.dwg', 'Old Name', 'New'), false);
  assert.equal(activeSceneNameFor('fixture.dwg'), 'Old Name');
  assert.equal(activeSceneNameFor('other.dwg'), null);
  // The confirmed rename publishes once and keeps the document binding.
  assert.equal(renameActiveScene('fixture.dwg', 'Old Name', ' New Name '), true);
  assert.equal(activeSceneNameFor('fixture.dwg'), 'New Name');
  assert.equal(notifications, 1);
  assert.deepEqual(activeSceneSnapshot(), { document: 'fixture.dwg', name: 'New Name' });
  // Repeating the same rename is a no-op.
  assert.equal(renameActiveScene('fixture.dwg', 'Old Name', 'New Name'), false);
  assert.equal(renameActiveScene('fixture.dwg', 'New Name', 'New Name'), false);
  assert.equal(notifications, 1);

  // The fresh list after the rename keeps the new name; a stale old list
  // would still clear an unknown active name (the existing rule).
  syncActiveSceneScenes('fixture.dwg', ['New Name', 'Other']);
  assert.equal(activeSceneNameFor('fixture.dwg'), 'New Name');
  // A document switch still clears the shared value and ignores late renames.
  bindActiveSceneDocument('second.dwg');
  assert.equal(activeSceneNameFor('second.dwg'), null);
  assert.equal(renameActiveScene('fixture.dwg', 'New Name', 'Late'), false);
  assert.equal(activeSceneNameFor('second.dwg'), null);
  setActiveScene('second.dwg', 'Plan');
  unsubscribe();
  const before = notifications;
  renameActiveScene('second.dwg', 'Plan', 'AfterUnsubscribe');
  assert.equal(notifications, before);
  assert.equal(activeSceneNameFor('second.dwg'), 'AfterUnsubscribe');
  resetActiveSceneStore();
});

test('Update Scene reuses the real SCENE SAVE grammar and own failure copy', () => {
  assert.equal(sceneUpdateCommand(null), null);
  assert.equal(sceneUpdateCommand(''), null);
  assert.equal(sceneUpdateCommand('   '), null);
  assert.equal(sceneUpdateCommand('Bad\nName'), null);
  assert.equal(sceneUpdateCommand('Overview'), 'SCENE SAVE Overview');
  assert.equal(sceneUpdateCommand('  My Scene  '), 'SCENE SAVE My Scene');
  assert.equal(sceneUpdateCommand('Wall "A"'), sceneSaveCommand('Wall "A"'));
  // The helper adds no quoting or escaping layer of its own.
  assert.equal(sceneUpdateCommand('Wall "A"'), 'SCENE SAVE Wall "A"');
  assert.equal(sceneUpdateCommand('A  B'), 'SCENE SAVE A  B');

  assert.equal(
    scenePanelFailureText(tEn, 'update', { kind: 'host', detail: 'scene.unknown: A' }),
    'Could not update the scene: scene.unknown: A',
  );
  assert.equal(
    scenePanelFailureText(tZh, 'update', { kind: 'host', detail: 'scene.unknown: A' }),
    '更新场景失败：scene.unknown: A',
  );
  const unsupported = { kind: 'unsupported', command: 'SCENE SAVE A', reasonKey: 'command.unsupported' };
  assert.equal(
    scenePanelFailureText(tEn, 'update', { kind: 'result', result: unsupported }),
    'Could not update the scene: Command SCENE SAVE A is not supported yet.',
  );
  assert.equal(
    scenePanelFailureText(tEn, 'update', { kind: 'unconfirmed' }),
    en['concept.scenes.update_unconfirmed'],
  );
});

test('Scene Tabs and the Scenes panel read and write the same active store', async () => {
  const tabs = await readModule('domains/concept/ConceptSceneTabs.tsx');
  const tabsDataHook = await readModule('domains/concept/useSceneTabsData.ts');
  const strip = await readModule('domains/concept/SceneTabStrip.tsx');
  const panel = await readModule('domains/concept/ConceptScenesPanel.tsx');
  const dataHook = await readModule('domains/concept/useScenesPanelData.ts');
  const row = await readModule('domains/concept/ScenePanelRow.tsx');
  const panelSource = panel + '\n' + dataHook;
  const tabsSource = tabs + '\n' + tabsDataHook;
  for (const [label, source] of [['tabs', tabsSource], ['panel', panelSource]]) {
    assert.ok(source.includes('useSyncExternalStore('), label);
    assert.ok(source.includes('subscribeActiveScene'), label);
    assert.ok(source.includes('activeSceneSnapshot'), label);
    assert.ok(source.includes('const active = activeSceneNameFor(documentLabel, activeSnapshot);'), label);
    assert.ok(source.includes('bindActiveSceneDocument(documentLabel)'), label);
    assert.ok(source.includes('syncActiveSceneScenes(documentLabel, answer.scenes.map(scene => scene.name))'), label);
    assert.ok(source.includes('setActiveScene(documentLabel, stored)'), label);
    assert.ok(source.includes('setActiveScene(documentLabel, current.name)'), label);
    assert.ok(!source.includes('const [active, setActive]'), `${label}: no local active state`);
    assert.ok(!source.includes('setActive('), `${label}: no local active setter`);
    assert.ok(!source.includes('localStorage'), `${label}: active stays session memory`);
    assert.ok(!source.includes("invoke('cad_command'"), `${label}: no second command site`);
  }

  // The tabs highlight from the shared name, and a save/restore only records it
  // after the host confirmed it (fresh read for a save, transition for restore).
  assert.ok(strip.includes('aria-selected={selected}'));
  assert.ok(strip.includes('const selected = active === scene.name;'));
  assert.ok(
    tabsSource.indexOf('setActiveScene(documentLabel, stored)')
      > tabsSource.indexOf('findSceneName(answer.scenes, current.name)'),
  );
  assert.ok(
    tabsSource.indexOf('setActiveScene(documentLabel, current.name)')
      > tabsSource.indexOf('if (transition.kind === \'failed\')'),
  );
  assert.ok(
    tabsSource.indexOf('setActiveScene(documentLabel, current.name)')
      < tabsSource.indexOf("if (current.kind === 'restore') {") + 400,
  );
  // The restore success scope is after the failure return, never before submit.
  const tabSubmit = tabs.slice(tabs.indexOf('const submitAction'), tabs.indexOf('if (!visible) return null;'));
  assert.ok(!tabSubmit.includes('setActiveScene'), 'tabs never set active optimistically');
  // A confirmed tab rename reuses the shared store rekey; opening or
  // submitting the rename field never touches the active name directly.
  assert.ok(tabsSource.includes('renameActiveScene(documentLabel, current.name, stored)'));
  const tabRenameSubmit = tabs.slice(
    tabs.indexOf('const submitRename = () => {'),
    tabs.indexOf('return (', tabs.indexOf('const submitRename = () => {')),
  );
  assert.ok(!tabRenameSubmit.includes('setActiveScene'));
  assert.ok(!tabRenameSubmit.includes('renameActiveScene'));

  // The panel highlight and the update gate read the same shared name.
  assert.ok(row.includes("const isActive = active === scene.name;"));
  assert.ok(row.includes("data-active={isActive ? 'true' : undefined}"));
  assert.ok(row.includes("aria-current={isActive ? 'true' : undefined}"));
  assert.ok(panel.includes('active={active}'));
  assert.ok(!row.includes('useSyncExternalStore('));
  assert.ok(!row.includes('setActiveScene'));
  assert.ok(!row.includes('active-scene.ts'));
  assert.ok(panel.includes('const activeInList = active !== null && scenes.some(scene => scene.name === active);'));
  // A stale/absent active disables Update; no list-based guess.
  assert.ok(panel.includes('const updateDisabled = !canScene || busy || active === null || !activeInList'));
  const panelSubmit = panel.slice(panel.indexOf('const submitAction = ('), panel.indexOf('const addScene'));
  assert.ok(!panelSubmit.includes('setActiveScene'), 'panel never sets active optimistically');
});

test('Update Scene is a real gated panel control and keeps the active row', async () => {
  const panel = await readModule('domains/concept/ConceptScenesPanel.tsx');
  const actions = await readModule('domains/concept/ScenesPanelActions.tsx');
  const row = await readModule('domains/concept/ScenePanelRow.tsx');
  const helpers = await readModule('domains/concept/scenes-panel.ts');
  for (const needle of [
    'sceneDeleteCommand,',
    'scenePanelFailureText,',
    'sceneUpdateCommand,',
    "from './scenes-panel.ts';",
    'sceneUpdateCommand(sceneName)',
    "const updateScene = () => {",
    "submitAction('update', active)",
    "t('concept.scenes.update')",
    "t('concept.scenes.update_unavailable')",
    'updateDisabled={updateDisabled}',
    'updateTitle={updateTitle}',
    'onUpdate={updateScene}',
  ]) {
    assert.ok(panel.includes(needle), needle);
  }
  for (const needle of [
    'disabled={updateDisabled}',
    'title={updateTitle}',
    'onClick={onUpdate}',
    "t('concept.scenes.update')",
    "className=\"concept-scenespanel__update\"",
  ]) {
    assert.ok(actions.includes(needle), needle);
  }
  assert.ok(row.includes('scenePanelMeta'));
  assert.ok(row.includes("from './scenes-panel.ts';"));
  assert.match(helpers, /export function sceneUpdateCommand\(name: string \| null\): string \| null/);
  assert.ok(helpers.includes('return sceneSaveCommand(name);'));

  // One funnel site, no direct command bypass, no invented command.
  assert.equal(panel.split('shell.submitCommand(').length - 1, 1);
  assert.ok(panel.includes('shell.submitCommand(command)'));
  assert.ok(!panel.includes('SCENE UPDATE'));
  assert.ok(!panel.includes("invoke('cad_command'"));
  const scenesBody = panel.slice(panel.indexOf('export function ScenesBody()'));
  assert.ok(!scenesBody.includes('runCommand('));
  assert.ok(!helpers.includes('SCENE UPDATE'));

  // The accepted update branch keeps the active name (no setActiveScene call)
  // and only refreshes the row facts; failure settles with the host's words.
  const updateBranch = panel.slice(
    panel.indexOf("if (current.kind === 'update') {"),
    panel.indexOf('// A save/delete waits for its row'),
  );
  assert.ok(updateBranch.length > 0);
  assert.ok(!updateBranch.includes('setActiveScene'), 'update does not change the active name');
  assert.ok(updateBranch.includes('setNonce(value => value + 1)'));
  // An unchanged scene reports no local success claim.
  assert.ok(!panel.includes('update_success'));
  assert.ok(!panel.includes('update_done'));
  assert.ok(!Object.keys(zh).some(key => key.startsWith('concept.scenes.update_success')));
  assert.ok(!Object.keys(en).some(key => key.startsWith('concept.scenes.update_success')));
  // Failure copy stays the real reason sentence.
  assert.ok(panel.includes('scenePanelFailureText(t, problem.action, problem.failure)'));
});

test('the Update Scene control uses the panel bottom-action styling', async () => {
  const css = await readModule('domains/concept/concept-scenes-panel.css');
  assert.match(css, /\.concept-scenespanel__actions \{[^}]*display: flex/);
  assert.match(css, /\.concept-scenespanel__update \{[^}]*min-height: 24px/);
  assert.match(css, /\.concept-scenespanel__update \{[^}]*background: linear-gradient\(#fdfdfd, #eceef1\)/);
  assert.match(css, /\.concept-scenespanel__update:disabled \{[^}]*color: var\(--sw-scenespanel-disabled\)/);
  assert.match(css, /\.concept-scenespanel__update:focus-visible \{[^}]*outline: 2px solid var\(--focus\)/);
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

test('the shared store and Update Scene copy are session-only and bilingual', async () => {
  const store = await readModule('domains/concept/active-scene.ts');
  assert.ok(!store.includes('localStorage'));
  assert.ok(!store.includes('sessionStorage'));
  assert.ok(!store.includes('invoke'));
  assert.ok(!store.includes('SketchUp'));
  assert.ok(!store.includes('Trimble'));

  for (const key of [
    'concept.scenes.update',
    'concept.scenes.update_unavailable',
    'concept.scenes.update_failed',
    'concept.scenes.update_unconfirmed',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
  assert.match(zh['concept.scenes.update_failed'], /\{reason\}/);
  assert.match(en['concept.scenes.update_failed'], /\{reason\}/);
  assert.equal(zh['concept.scenes.update'], '更新场景');
  assert.equal(en['concept.scenes.update'], 'Update Scene');
});
