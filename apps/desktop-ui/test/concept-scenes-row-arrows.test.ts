// Concept Scenes panel row arrow/Home/End focus navigation contract (round 159).
//
// A focused real scene row's main button moves focus between the currently
// painted, enabled row main buttons: ArrowUp/ArrowDown step one row, Home/End
// jump to the first/last row and every edge clamps (no wrap). The pure helper
// returns a target name; the focus glue reads the enabled main buttons from the
// DOM at key time. Focus navigation never restores a scene, changes the active
// row, opens a rename/delete/menu, writes state or calls IPC; Enter/Space keep
// native row activation and the existing F2/Delete row keys stay untouched.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  SCENE_ROW_NAVIGATION_KEYS,
  isSceneRowNavigationKey,
  sceneRowNavigation,
} from '../src/domains/concept/scenes-panel.ts';
import { sceneRowFocusByKey } from '../src/domains/concept/scene-row-focus.ts';

const baseModifiers = { ctrl: false, alt: false, meta: false, shift: false };
const baseGuards = { renaming: false, confirming: false, menuOpen: false };

function nav(names, current, key, options = {}) {
  return sceneRowNavigation(
    names,
    current,
    key,
    options.composing ?? false,
    { ...baseModifiers, ...(options.modifiers ?? {}) },
    { ...baseGuards, ...(options.guards ?? {}) },
  );
}

function focusKey(buttons, current, key, options = {}) {
  return sceneRowFocusByKey(
    buttons,
    current,
    key,
    options.composing ?? false,
    { ...baseModifiers, ...(options.modifiers ?? {}) },
    { ...baseGuards, ...(options.guards ?? {}) },
  );
}

function fakeRow(name, disabled = false) {
  const calls = [];
  return {
    dataset: { sceneName: name },
    disabled,
    focus() { calls.push(name); },
    calls,
  };
}

test('only ArrowUp, ArrowDown, Home and End are scene-row navigation keys', () => {
  assert.deepEqual([...SCENE_ROW_NAVIGATION_KEYS], ['ArrowUp', 'ArrowDown', 'Home', 'End']);
  for (const key of SCENE_ROW_NAVIGATION_KEYS) {
    assert.equal(isSceneRowNavigationKey(key), true, key);
  }
  for (const key of ['ArrowLeft', 'ArrowRight', 'Enter', ' ', 'F2', 'Delete', 'Tab', 'Helm', 'a']) {
    assert.equal(isSceneRowNavigationKey(key), false, key);
    assert.deepEqual(nav(['A', 'B', 'C'], 'B', key), { handled: false, target: null }, key);
  }
});

test('ArrowUp/ArrowDown step one row and clamp at the ends without wrapping', () => {
  const names = ['Overview', 'Interior', 'Street'];
  assert.deepEqual(nav(names, 'Overview', 'ArrowDown'), { handled: true, target: 'Interior' });
  assert.deepEqual(nav(names, 'Interior', 'ArrowDown'), { handled: true, target: 'Street' });
  assert.deepEqual(nav(names, 'Interior', 'ArrowUp'), { handled: true, target: 'Overview' });
  assert.deepEqual(nav(names, 'Street', 'ArrowUp'), { handled: true, target: 'Interior' });
  assert.deepEqual(nav(names, 'Overview', 'ArrowUp'), { handled: true, target: null });
  assert.deepEqual(nav(names, 'Street', 'ArrowDown'), { handled: true, target: null });
  assert.deepEqual(nav(names, 'Interior', 'Home'), { handled: true, target: 'Overview' });
  assert.deepEqual(nav(names, 'Interior', 'End'), { handled: true, target: 'Street' });
  assert.deepEqual(nav(names, 'Overview', 'Home'), { handled: true, target: null });
  assert.deepEqual(nav(names, 'Street', 'End'), { handled: true, target: null });
});

test('empty, single-row, unknown-current and disabled-only lists stay safe', () => {
  for (const key of SCENE_ROW_NAVIGATION_KEYS) {
    assert.deepEqual(nav([], '', key), { handled: true, target: null }, `empty ${key}`);
    assert.deepEqual(nav(['Only'], 'Only', key), { handled: true, target: null }, `single ${key}`);
    assert.deepEqual(nav(['A', 'B'], 'Missing', key), { handled: true, target: null }, `unknown ${key}`);
  }
  // The panel passes only the enabled main buttons; disabled rows are absent.
  const enabled = ['A', 'C'];
  assert.deepEqual(nav(enabled, 'A', 'ArrowDown'), { handled: true, target: 'C' });
  assert.deepEqual(nav(enabled, 'C', 'ArrowUp'), { handled: true, target: 'A' });
  assert.deepEqual(nav(enabled, 'A', 'End'), { handled: true, target: 'C' });
  // Every row disabled (busy or unavailable) leaves no target, not a crash.
  assert.deepEqual(nav([], 'A', 'ArrowDown'), { handled: true, target: null });
  assert.deepEqual(nav([], 'A', 'End'), { handled: true, target: null });
  // A single enabled row between disabled rows still stays put.
  assert.deepEqual(nav(['B'], 'B', 'ArrowDown'), { handled: true, target: null });
});

test('IME, modifier chords and open editors or confirmations keep navigation inert', () => {
  for (const key of SCENE_ROW_NAVIGATION_KEYS) {
    assert.deepEqual(nav(['A', 'B'], 'A', key, { composing: true }),
      { handled: false, target: null }, `${key} composing`);
    for (const modifier of ['ctrl', 'alt', 'meta', 'shift']) {
      assert.deepEqual(nav(['A', 'B'], 'A', key, { modifiers: { [modifier]: true } }),
        { handled: false, target: null }, `${key} ${modifier}`);
    }
    for (const guard of ['renaming', 'confirming', 'menuOpen']) {
      assert.deepEqual(nav(['A', 'B'], 'A', key, { guards: { [guard]: true } }),
        { handled: false, target: null }, `${key} ${guard}`);
    }
  }
  // A guarded event is unhandled even at an edge or on an unknown row.
  assert.deepEqual(nav(['A', 'B'], 'A', 'ArrowUp', { guards: { confirming: true } }),
    { handled: false, target: null });
  // Enter/Space remain activation keys: never handled by navigation, even
  // with plausible rows and no guards.
  assert.deepEqual(nav(['A', 'B'], 'A', 'Enter'), { handled: false, target: null });
  assert.deepEqual(nav(['A', 'B'], 'A', ' '), { handled: false, target: null });
});

test('the focus glue moves focus only to the enabled target and never clicks', () => {
  const rows = [fakeRow('A'), fakeRow('B'), fakeRow('C')];
  assert.equal(focusKey(rows, 'A', 'ArrowDown'), true);
  assert.deepEqual(rows[1].calls, ['B']);
  assert.deepEqual(rows[0].calls, []);
  assert.deepEqual(rows[2].calls, []);

  const atEnd = [fakeRow('A'), fakeRow('B')];
  assert.equal(focusKey(atEnd, 'B', 'ArrowDown'), true);
  assert.deepEqual(atEnd.flatMap(row => row.calls), []);

  const home = [fakeRow('A'), fakeRow('B'), fakeRow('C')];
  assert.equal(focusKey(home, 'C', 'Home'), true);
  assert.deepEqual(home[0].calls, ['A']);

  // Enter/Space/stray keys and IME/modifier/guard events are not consumed and
  // move no focus.
  for (const key of ['Enter', ' ', 'ArrowLeft', 'F2', 'Delete']) {
    const untouched = [fakeRow('A'), fakeRow('B')];
    assert.equal(focusKey(untouched, 'A', key), false, key);
    assert.deepEqual(untouched.flatMap(row => row.calls), [], key);
  }
  for (const options of [
    { composing: true },
    { modifiers: { ctrl: true } },
    { modifiers: { alt: true } },
    { modifiers: { meta: true } },
    { modifiers: { shift: true } },
    { guards: { renaming: true } },
    { guards: { confirming: true } },
    { guards: { menuOpen: true } },
  ]) {
    const untouched = [fakeRow('A'), fakeRow('B')];
    assert.equal(focusKey(untouched, 'A', 'ArrowDown', options), false, JSON.stringify(options));
    assert.deepEqual(untouched.flatMap(row => row.calls), []);
  }

  // No enabled buttons, or a target that became disabled, never throws or
  // focuses a disabled row.
  assert.equal(focusKey([], 'A', 'ArrowDown'), true);
  const mixed = [fakeRow('A'), fakeRow('B', true), fakeRow('C')];
  assert.equal(focusKey(mixed, 'A', 'ArrowDown'), true);
  assert.deepEqual(mixed.flatMap(row => row.calls), []);
  assert.equal(focusKey(mixed, 'B', 'ArrowDown'), true);
  assert.deepEqual(mixed[2].calls, ['C']);
  // The glue never hand-clicks a row.
  for (const row of mixed) assert.equal('click' in row, false);
});

test('the panel wires navigation to the enabled row main buttons only', async () => {
  const source = await readModule('domains/concept/ConceptScenesPanel.tsx');
  const dataHook = await readModule('domains/concept/useScenesPanelData.ts');
  const actions = await readModule('domains/concept/ScenesPanelActions.tsx');
  const row = await readModule('domains/concept/ScenePanelRow.tsx');
  const focus = await readModule('domains/concept/scene-row-focus.ts');
  const playback = await readModule('domains/concept/useScenesPlayback.ts');
  const menuHook = await readModule('domains/concept/useScenePanelMenu.ts');
  const renameHook = await readModule('domains/concept/useScenePanelRename.ts');

  assert.ok(source.includes("import { sceneRowFocusByKey } from './scene-row-focus.ts';"));

  const navStart = source.indexOf('const navigateRow =');
  const navEnd = source.indexOf('// F2/Delete on a focused scene row', navStart);
  assert.ok(navStart > 0 && navEnd > navStart, 'navigateRow handler exists');
  const handler = source.slice(navStart, navEnd);
  assert.ok(handler.includes('event.defaultPrevented || event.target !== event.currentTarget'));
  assert.ok(handler.includes("event.currentTarget.closest('.concept-scenespanel__list')"));
  assert.ok(handler.includes("'button.concept-scenespanel__scene:not(:disabled)'"));
  assert.ok(handler.includes('sceneRowFocusByKey('));
  assert.ok(handler.includes('event.nativeEvent.isComposing || event.keyCode === 229'));
  assert.ok(handler.includes('{ ctrl: event.ctrlKey, alt: event.altKey, meta: event.metaKey, shift: event.shiftKey }'));
  assert.ok(handler.includes('{ renaming: renaming !== null, confirming: confirmDelete !== null, menuOpen: menu !== null }'));
  assert.ok(handler.includes('if (!handled) return false;'));
  assert.ok(handler.includes('event.preventDefault(); event.stopPropagation();'));
  assert.ok(handler.indexOf('if (!handled) return false;') < handler.indexOf('event.preventDefault();'),
    'unhandled or guarded keys never default-prevent');
  // Only arrow/Home/End reach the glue; Enter/Space are never intercepted
  // here or hand-clicked, and no scene command or state changes from a focus key.
  assert.ok(!handler.includes("event.key === 'Enter'"));
  assert.ok(!handler.includes("event.key === ' '"));
  assert.ok(!handler.includes('submitAction'));
  assert.ok(!handler.includes('submitCommand'));
  assert.ok(!handler.includes('runCommand'));
  assert.ok(!handler.includes('invoke'));
  assert.ok(!handler.includes('shell.'));
  assert.ok(!/\.click\s*\(/.test(handler), 'never hand-writes a click');
  assert.ok(!handler.includes('setRenaming'));
  assert.ok(!handler.includes('setConfirmDelete'));
  assert.ok(!handler.includes('setMenu'));
  assert.ok(!handler.includes('setActiveScene'));
  assert.ok(!handler.includes('setProblem'));
  assert.ok(!handler.includes('replaceState'));
  assert.ok(!handler.includes('fetch('));

  // The focus glue reads the button names, asks the pure helper, consumes
  // only handled keys and focuses only an enabled target.
  assert.ok(focus.includes('sceneRowNavigation(names, current, key, composing, modifiers, guards)'));
  assert.ok(focus.includes("buttons.map(button => button.dataset.sceneName ?? '')"));
  assert.ok(focus.includes('if (!navigation.handled) return false;'));
  assert.ok(focus.includes('if (navigation.target === null) return true;'));
  assert.ok(focus.includes("buttons.find(button => (button.dataset.sceneName ?? '') === navigation.target)"));
  assert.ok(focus.includes('if (next !== undefined && !next.disabled) next.focus();'));
  assert.ok(focus.indexOf('if (!navigation.handled) return false;') < focus.indexOf('next.focus()'),
    'guarded keys never move focus');
  assert.ok(focus.indexOf('event.preventDefault') < 0, 'the panel consumes the key, not the glue');
  for (const forbidden of [
    'submitAction', 'submitCommand', 'runCommand', 'invoke', 'shell.',
    'setRenaming', 'setConfirmDelete', 'setMenu', 'setActiveScene', 'setProblem',
    'localStorage', 'sessionStorage', 'addEventListener', 'cad_command',
  ]) {
    assert.ok(!focus.includes(forbidden), `focus glue must not ${forbidden}`);
  }
  assert.ok(!/\.click\s*\(/.test(focus), 'never hand-writes a click');
  assert.ok(!focus.includes("'Enter'"));
  assert.ok(!focus.includes("' '"));

  // The existing row handler runs navigation first and keeps F2/Delete.
  const rowStart = source.indexOf('const rowKeyDown =');
  const rowEnd = source.indexOf('const problemText =', rowStart);
  const rowHandler = source.slice(rowStart, rowEnd);
  assert.ok(rowHandler.includes('if (navigateRow(rowName, event)) return;'));
  assert.ok(rowHandler.includes("if (event.key !== 'F2' && event.key !== 'Delete') return;"));
  assert.ok(rowHandler.indexOf('navigateRow(rowName, event)')
    < rowHandler.indexOf("if (event.key !== 'F2' && event.key !== 'Delete') return;"));
  assert.ok(rowHandler.includes("if (event.key === 'F2') {"));
  assert.ok(rowHandler.includes('beginRename(rowName);'));
  assert.ok(rowHandler.includes('requestDeleteConfirm(rowName);'));
  assert.equal(rowHandler.split('event.preventDefault();').length - 1, 2);
  assert.equal(rowHandler.split('event.stopPropagation();').length - 1, 2);
  assert.equal(source.split('navigateRow').length - 1, 2,
    'handler definition plus one call from the row key handler');

  // The main button carries the row name, the arrow shortcut list and the same
  // single key binding; native activation stays untouched (no extra onClick,
  // no click dispatch).
  const buttonStart = row.indexOf('className="concept-scenespanel__scene"');
  const buttonEnd = row.indexOf('className="concept-scenespanel__delete"', buttonStart);
  assert.ok(buttonStart > 0 && buttonEnd > buttonStart);
  const button = row.slice(buttonStart, buttonEnd);
  assert.ok(button.includes('data-scene-name={name}'));
  assert.ok(button.includes('disabled={restoreDisabled}'));
  assert.ok(button.includes('title={canScene ? t(\'concept.scenes.restore\') : unavailableTitle}'));
  assert.ok(button.includes("aria-keyshortcuts={renameKeyReady ? 'ArrowUp ArrowDown Home End F2 Delete' : deleteKeyReady ? 'Delete' : undefined}"));
  assert.ok(button.includes('onKeyDown={onRowKeyDown}'));
  assert.ok(button.includes('onClick={onRestore}'));
  assert.equal(button.split('onClick=').length - 1, 1);
  assert.equal(button.split('onKeyDown=').length - 1, 1);
  assert.ok(!button.includes('.click('));
  assert.equal(row.split('onRowKeyDown={event => { onRowKeyDown(scene.name, event); }}').length - 1, 1);
  assert.equal(source.split('onRowKeyDown={rowKeyDown}').length - 1, 1);
  assert.ok(source.includes("onRestore={name => { submitAction('restore', name); }}"));

  // The list/row and the row's other controls keep their own keys; delete,
  // confirm, rename and play stay unchanged.
  const listAt = row.indexOf('className="concept-scenespanel__list"');
  const listOpen = row.slice(row.lastIndexOf('<ul', listAt), row.indexOf('>', listAt) + 1);
  assert.ok(!listOpen.includes('onKeyDown'));
  const rowAt = row.indexOf('className="concept-scenespanel__row"');
  const rowOpen = row.slice(row.lastIndexOf('<li', rowAt), row.indexOf('>', rowAt) + 1);
  assert.ok(!rowOpen.includes('onKeyDown'));
  for (const needle of [
    'setActiveScene(documentLabel, current.name);',
    'onDeleteRequest={requestDeleteConfirm}',
    'onConfirmDelete={runDeleteConfirm}',
    'onCancelDelete={cancelDeleteConfirm}',
  ]) {
    assert.ok(source.includes(needle), needle);
  }
  for (const needle of [
    'renameActiveScene(documentLabel, current.name, stored)',
    'syncActiveSceneScenes(documentLabel, answer.scenes.map(scene => scene.name));',
  ]) {
    assert.ok(dataHook.includes(needle), needle);
  }
  assert.ok(
    renameHook.includes("if (submitAction('rename', renaming, target)) setRenameProblem(null);"),
    'rename submission stays in the rename hook',
  );
  for (const needle of [
    'const startPlayback = () => {',
    'const stopPlayback = () => {',
  ]) {
    assert.ok(playback.includes(needle), needle);
  }
  assert.ok(
    actions.includes("{t('concept.scenes.hint')} {t('concept.scenes.row_nav_hint')}"),
    'the keyboard hint renders in the actions view',
  );
  for (const needle of [
    'confirmDelete === scene.name',
    'renaming === scene.name',
    '{confirming ? (',
    '{renaming ? (',
    "const isActive = active === scene.name;",
    "aria-current={isActive ? 'true' : undefined}",
    "data-active={isActive ? 'true' : undefined}",
    'onClick={onDeleteRequest}',
    'onClick={onConfirmDelete}',
    'onClick={onCancelDelete}',
  ]) {
    assert.ok(row.includes(needle), needle);
  }

  // One read site and one command funnel remain; navigation adds no IPC,
  // storage, command or state/ref.
  assert.equal(dataHook.split('readScenes(invoke)').length - 1, 1);
  assert.ok(!source.includes('readScenes(invoke)'), 'the read site lives in the data hook');
  assert.equal(source.split('shell.submitCommand(').length - 1, 1);
  assert.ok(!source.includes("invoke('"));
  assert.ok(!source.includes('cad_command'));
  assert.ok(!source.includes('localStorage'));
  assert.ok(!source.includes('sessionStorage'));
  assert.ok(!source.includes('runCommand'));
  assert.equal((source.match(/\buseState[<(]/g) ?? []).length, 1);
  assert.equal((dataHook.match(/\buseState[<(]/g) ?? []).length, 4);
  assert.equal((menuHook.match(/\buseState[<(]/g) ?? []).length, 2);
  assert.equal((renameHook.match(/\buseState[<(]/g) ?? []).length, 4);
  assert.equal((source.match(/\buseRef[<(]/g) ?? []).length, 1);
  assert.equal((dataHook.match(/\buseRef[<(]/g) ?? []).length, 2);
  const panelLines = source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
  assert.ok(panelLines >= 380 && panelLines <= 450, `panel ${panelLines} lines within 380-450`);
  assert.ok(menuHook.split('\n').length < 1000, 'menu hook stays under the code-file ceiling');
});

test('the navigation hint is bilingual and names no product or development term', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.scenes.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.scenes.')).sort();
  assert.deepEqual(zhKeys, enKeys);

  const forbidden = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bADR\b|\bcontract\b|\bhost\b|宿主|pending|stub/i;
  for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
    const hint = catalog['concept.scenes.row_nav_hint'];
    assert.equal(typeof hint, 'string', `${locale} missing key`);
    assert.ok(hint.trim().length > 0);
    assert.doesNotMatch(hint, forbidden, `${locale} row_nav_hint`);
  }
  assert.match(zh['concept.scenes.row_nav_hint'], /方向键/);
  assert.match(zh['concept.scenes.row_nav_hint'], /Home\/End/);
  assert.match(en['concept.scenes.row_nav_hint'], /Arrow keys/);
  assert.match(en['concept.scenes.row_nav_hint'], /Home and End/);

  const css = await readModule('domains/concept/concept-scenes-panel.css');
  const cssCode = css.replace(/\/\*[\s\S]*?\*\//g, '');
  assert.ok(css.includes('.concept-scenespanel__scene:focus-visible'));
  assert.match(css, /\.concept-scenespanel__scene:focus-visible \{[^}]*outline: 2px solid var\(--focus\)/);
  assert.doesNotMatch(cssCode, /SketchUp|Trimble|2026|2027/i);
});
