// Editable concept shortcuts: default preservation, the chrome-local override
// store, persistence, key resolution, the Preferences page wiring and the
// bilingual catalogs. Plain Node: no DOM, source checks are text scans.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  CONCEPT_SHORTCUTS,
  CONCEPT_SHIFTED_SHORTCUTS,
  CONCEPT_DEFAULT_SHORTCUTS,
  defaultCommandForKey,
  defaultKeyForCommand,
} from '../src/domains/concept/shortcut-defaults.ts';
import {
  CONCEPT_SHORTCUT_COMMANDS,
  isBindableConceptCommand,
} from '../src/domains/concept/shortcut-commands.ts';
import {
  CONCEPT_SHORTCUTS_STORAGE_KEY,
  activeShortcutForCommand,
  addShortcut,
  clearShortcut,
  loadConceptShortcutOverrides,
  normalizeShortcutKey,
  parseConceptShortcutOverrides,
  resetAllShortcuts,
  resetConceptShortcutStoreForTests,
  saveConceptShortcutOverrides,
  setConceptShortcutStorageForTests,
  setShortcut,
  shortcutCommandForKey,
  shortcutKeyFromEvent,
  shortcutOverridesSnapshot,
  subscribeConceptShortcuts,
} from '../src/domains/concept/shortcut-overrides.ts';
import { conceptShortcut } from '../src/domains/concept/shortcuts.ts';
import {
  CONCEPT_PREFERENCES_SHORTCUTS,
  CONCEPT_SHORTCUT_FUNCTIONS,
} from '../src/domains/concept/preferences-shortcuts.ts';
import { commandAllowedInDomain } from '../src/commands/command-domains.ts';

const FIXTURE = new URL('./fixtures/sketchup-2024-concept.json', import.meta.url);
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

function fakeStorage(initial = {}) {
  const store = { ...initial };
  return {
    store,
    getItem(key) {
      return Object.prototype.hasOwnProperty.call(store, key) ? store[key] : null;
    },
    setItem(key, value) {
      store[key] = String(value);
    },
  };
}

function freshStore(initial = {}) {
  const storage = fakeStorage(initial);
  setConceptShortcutStorageForTests(storage);
  resetConceptShortcutStoreForTests();
  return storage;
}

function silence() {
  let calls = 0;
  const off = subscribeConceptShortcuts(() => { calls += 1; });
  return { count: () => calls, off };
}

test('the default shortcut table stays the documented one', async () => {
  const expected = JSON.parse(await readFile(FIXTURE, 'utf8'));
  assert.deepEqual({ ...CONCEPT_SHORTCUTS }, expected.shortcuts);
  assert.deepEqual({ ...CONCEPT_SHIFTED_SHORTCUTS }, { z: 'FIT' });
  assert.equal(defaultKeyForCommand('LINE'), 'l');
  assert.equal(defaultKeyForCommand('FIT'), 'Shift+Z');
  assert.equal(defaultKeyForCommand('ZOOMOUT'), null);
  assert.equal(defaultCommandForKey('Shift+Z'), 'FIT');
  // No real command exists for these documented defaults, so they stay unbound.
  assert.equal(defaultCommandForKey('Shift+Space'), null);
  assert.equal(defaultCommandForKey('i'), null);
  assert.equal(defaultCommandForKey('k'), null);
  assert.equal(defaultCommandForKey('Shift+S'), null);
  assert.deepEqual(Object.keys(CONCEPT_DEFAULT_SHORTCUTS).sort(), [
    ...Object.keys(CONCEPT_SHORTCUTS),
    'Shift+Z',
  ].sort());
});

test('a custom key overrides the command default and clearing restores it', () => {
  const storage = freshStore();
  const events = silence();
  assert.deepEqual(conceptShortcut({ key: 'l' }), { kind: 'command', command: 'LINE' });
  assert.deepEqual(setShortcut('LINE', 'X'), { ok: true, changed: true, persisted: true });
  assert.equal(activeShortcutForCommand('LINE'), 'x');
  assert.deepEqual(conceptShortcut({ key: 'x' }), { kind: 'command', command: 'LINE' });
  assert.deepEqual(conceptShortcut({ key: 'X' }), { kind: 'command', command: 'LINE' });
  assert.deepEqual(conceptShortcut({ key: 'l' }), { kind: 'none' });
  assert.equal(events.count(), 1);
  assert.deepEqual(JSON.parse(storage.store[CONCEPT_SHORTCUTS_STORAGE_KEY]), {
    version: 1,
    overrides: { LINE: 'x' },
  });

  assert.deepEqual(clearShortcut('LINE', 'x'), { ok: true, changed: true, persisted: true });
  assert.equal(activeShortcutForCommand('LINE'), 'l');
  assert.deepEqual(conceptShortcut({ key: 'l' }), { kind: 'command', command: 'LINE' });
  assert.deepEqual(conceptShortcut({ key: 'x' }), { kind: 'none' });
  assert.equal(events.count(), 2);
  assert.deepEqual(JSON.parse(storage.store[CONCEPT_SHORTCUTS_STORAGE_KEY]), {
    version: 1,
    overrides: {},
  });
  events.off();
});

test('a command with no default receives a real alias and can clear it', () => {
  freshStore();
  assert.equal(isBindableConceptCommand('ZOOMOUT'), true);
  assert.deepEqual(setShortcut('ZOOMOUT', 'y'), { ok: true, changed: true, persisted: true });
  assert.equal(activeShortcutForCommand('ZOOMOUT'), 'y');
  assert.deepEqual(conceptShortcut({ key: 'y' }), { kind: 'command', command: 'ZOOMOUT' });
  assert.deepEqual(clearShortcut('ZOOMOUT', 'y'), { ok: true, changed: true, persisted: true });
  assert.equal(activeShortcutForCommand('ZOOMOUT'), null);
  assert.deepEqual(conceptShortcut({ key: 'y' }), { kind: 'none' });
});

test('Shift chords are bindable and normalize deterministically', () => {
  freshStore();
  assert.equal(normalizeShortcutKey('Shift+Z'), 'Shift+Z');
  assert.equal(normalizeShortcutKey('shift+z'), 'Shift+Z');
  assert.equal(normalizeShortcutKey('shift + z'), 'Shift+Z');
  assert.equal(normalizeShortcutKey('E'), 'e');
  assert.deepEqual(conceptShortcut({ key: 'Z', shiftKey: true }), { kind: 'command', command: 'FIT' });
  assert.deepEqual(setShortcut('ORBIT', 'shift+o'), { ok: true, changed: true, persisted: true });
  assert.equal(activeShortcutForCommand('ORBIT'), 'Shift+O');
  assert.deepEqual(conceptShortcut({ key: 'O', shiftKey: true }), { kind: 'command', command: 'ORBIT' });
  assert.deepEqual(conceptShortcut({ key: 'o' }), { kind: 'none' });
  clearShortcut('ORBIT', 'Shift+O');
  assert.deepEqual(conceptShortcut({ key: 'o' }), { kind: 'command', command: 'ORBIT' });

  assert.deepEqual(setShortcut('FIT', 'k'), { ok: true, changed: true, persisted: true });
  assert.deepEqual(conceptShortcut({ key: 'k' }), { kind: 'command', command: 'FIT' });
  assert.deepEqual(conceptShortcut({ key: 'Z', shiftKey: true }), { kind: 'none' });
  clearShortcut('FIT');
  assert.deepEqual(conceptShortcut({ key: 'Z', shiftKey: true }), { kind: 'command', command: 'FIT' });
});

test('conflicting keys are rejected without writing or notifying', () => {
  const storage = freshStore();
  setShortcut('MOVE', 'x');
  const before = shortcutOverridesSnapshot();
  const stored = storage.store[CONCEPT_SHORTCUTS_STORAGE_KEY];
  const events = silence();

  assert.deepEqual(setShortcut('LINE', 'e'), { ok: false, error: 'conflict' });
  assert.equal(shortcutOverridesSnapshot(), before, 'a default key of another command is never overwritten');
  assert.deepEqual(setShortcut('ROTATE', 'x'), { ok: false, error: 'conflict' });
  assert.equal(shortcutOverridesSnapshot(), before, 'a custom key of another command is never overwritten');
  assert.equal(events.count(), 0);
  assert.equal(storage.store[CONCEPT_SHORTCUTS_STORAGE_KEY], stored);
  events.off();

  // The same command may rebind back to its own default.
  assert.equal(setShortcut('LINE', 'l').changed, false);
  assert.equal(setShortcut('LINE', 'l').ok, true);
});

test('unknown commands and invalid keys return errors and leave the snapshot alone', () => {
  const storage = freshStore();
  const before = shortcutOverridesSnapshot();
  const events = silence();
  for (const command of ['NOPE', '', '   ', null, undefined, 7]) {
    assert.deepEqual(setShortcut(command, 'x'), { ok: false, error: 'unknown_command' });
    assert.deepEqual(clearShortcut(command), { ok: false, error: 'unknown_command' });
  }
  for (const key of [
    'Shift', 'Control+L', 'Ctrl+L', 'Alt+L', 'Meta+L', 'Space', ' ', '1',
    'Enter', 'Shift+Space', 'ab', '', null, undefined, 5,
  ]) {
    assert.deepEqual(setShortcut('LINE', key), { ok: false, error: 'invalid_key' });
  }
  assert.deepEqual(clearShortcut('LINE', 'bogus'), { ok: false, error: 'invalid_key' });
  assert.equal(shortcutOverridesSnapshot(), before);
  assert.equal(events.count(), 0);
  assert.equal(storage.store[CONCEPT_SHORTCUTS_STORAGE_KEY], undefined);
  events.off();
});

test('no-change edits keep snapshot identity and do not notify', () => {
  freshStore();
  const events = silence();
  const empty = shortcutOverridesSnapshot();
  assert.deepEqual(resetAllShortcuts(), { ok: true, changed: false, persisted: true });
  assert.equal(shortcutOverridesSnapshot(), empty);
  assert.deepEqual(clearShortcut('LINE'), { ok: true, changed: false, persisted: true });
  assert.equal(shortcutOverridesSnapshot(), empty);
  assert.deepEqual(clearShortcut('LINE', 'q'), { ok: true, changed: false, persisted: true });
  assert.equal(shortcutOverridesSnapshot(), empty);
  assert.equal(events.count(), 0);

  setShortcut('LINE', 'x');
  const changed = shortcutOverridesSnapshot();
  const calls = events.count();
  assert.deepEqual(setShortcut('LINE', 'x'), { ok: true, changed: false, persisted: true });
  assert.equal(shortcutOverridesSnapshot(), changed);
  assert.equal(events.count(), calls);
  events.off();
});

test('clearing a default removes it and Reset All restores every default', () => {
  const storage = freshStore();
  assert.deepEqual(conceptShortcut({ key: 'l' }), { kind: 'command', command: 'LINE' });
  assert.deepEqual(clearShortcut('LINE', 'l'), { ok: true, changed: true, persisted: true });
  assert.equal(activeShortcutForCommand('LINE'), null);
  assert.deepEqual(conceptShortcut({ key: 'l' }), { kind: 'none' });
  assert.deepEqual(JSON.parse(storage.store[CONCEPT_SHORTCUTS_STORAGE_KEY]), {
    version: 1,
    overrides: { LINE: null },
  });
  assert.deepEqual(clearShortcut('LINE', 'l'), { ok: true, changed: false, persisted: true });
  assert.deepEqual(resetAllShortcuts(), { ok: true, changed: true, persisted: true });
  assert.deepEqual(shortcutOverridesSnapshot(), {});
  assert.deepEqual(conceptShortcut({ key: 'l' }), { kind: 'command', command: 'LINE' });
  assert.deepEqual(resetAllShortcuts(), { ok: true, changed: false, persisted: true });
});

test('persistence round-trips through the versioned local storage entry', () => {
  const storage = freshStore();
  setShortcut('LINE', 'x');
  setShortcut('ERASE', 'y');
  assert.equal(CONCEPT_SHORTCUTS_STORAGE_KEY, 'yacr.concept.shortcuts');
  assert.deepEqual(JSON.parse(storage.store[CONCEPT_SHORTCUTS_STORAGE_KEY]), {
    version: 1,
    overrides: { ERASE: 'y', LINE: 'x' },
  });
  resetConceptShortcutStoreForTests();
  assert.deepEqual(shortcutOverridesSnapshot(), { ERASE: 'y', LINE: 'x' });
  assert.deepEqual(conceptShortcut({ key: 'y' }), { kind: 'command', command: 'ERASE' });
  assert.equal(shortcutCommandForKey('x'), 'LINE');

  for (const raw of [
    '###', '', 'null', '[]', 'true',
    JSON.stringify({ version: 2, overrides: { LINE: 'x' } }),
    JSON.stringify({ version: 1, overrides: 'nope' }),
    JSON.stringify({ version: 1, overrides: [] }),
  ]) {
    assert.deepEqual(parseConceptShortcutOverrides(raw), {}, raw);
  }
  const sanitized = parseConceptShortcutOverrides(JSON.stringify({
    version: 1,
    overrides: {
      NOPE: 'x',
      LINE: 'e',
      ERASE: 'x',
      CIRCLE: 'x',
      MOVE: '1',
      ROTATE: null,
      PAN: 'p',
    },
  }));
  assert.deepEqual(sanitized, { CIRCLE: 'x', ROTATE: null });
});

test('unavailable storage falls back to defaults and never rolls back memory', () => {
  const throwing = {
    getItem() { throw new Error('denied'); },
    setItem() { throw new Error('denied'); },
  };
  setConceptShortcutStorageForTests(throwing);
  resetConceptShortcutStoreForTests();
  assert.deepEqual(shortcutOverridesSnapshot(), {});
  const events = silence();
  const result = setShortcut('LINE', 'x');
  assert.deepEqual(result, { ok: true, changed: true, persisted: false });
  assert.deepEqual(shortcutOverridesSnapshot(), { LINE: 'x' });
  assert.deepEqual(conceptShortcut({ key: 'x' }), { kind: 'command', command: 'LINE' });
  assert.equal(events.count(), 1);
  events.off();
  assert.equal(saveConceptShortcutOverrides({ LINE: 'x' }, throwing), false);
  assert.deepEqual(loadConceptShortcutOverrides(throwing), {});
  assert.equal(saveConceptShortcutOverrides({ LINE: 'x' }, null), false);
  assert.deepEqual(loadConceptShortcutOverrides(null), {});
  setConceptShortcutStorageForTests(null);
  resetConceptShortcutStoreForTests();
  assert.deepEqual(setShortcut('ERASE', 'y'), { ok: true, changed: true, persisted: false });
  assert.deepEqual(shortcutOverridesSnapshot(), { ERASE: 'y' });
});

test('keyboard resolution denies typing, popups, text steps, grip drags, IME and modifiers', () => {
  freshStore();
  setShortcut('LINE', 'Shift+X');
  const bound = { key: 'X', shiftKey: true };
  assert.deepEqual(conceptShortcut(bound), { kind: 'command', command: 'LINE' });
  assert.deepEqual(conceptShortcut(bound, { typing: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut(bound, { popupOpen: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut(bound, { textStep: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut(bound, { gripDragActive: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut({ ...bound, isComposing: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut({ ...bound, keyCode: 229 }), { kind: 'none' });
  assert.deepEqual(conceptShortcut({ ...bound, ctrlKey: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut({ ...bound, metaKey: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut({ ...bound, altKey: true }), { kind: 'none' });
  assert.deepEqual(conceptShortcut(bound, { toolActive: true }), { kind: 'command', command: 'LINE' });
  // Space stays the Select state even while a custom letter binding exists.
  assert.deepEqual(conceptShortcut({ key: ' ' }), { kind: 'select' });
  assert.deepEqual(shortcutKeyFromEvent(bound), 'Shift+X');
  assert.equal(shortcutKeyFromEvent({ key: ' ', shiftKey: false }), null);
});

test('the bindable vocabulary is the real concept command surface', () => {
  assert.ok(CONCEPT_SHORTCUT_COMMANDS.length > CONCEPT_PREFERENCES_SHORTCUTS.length);
  assert.equal(isBindableConceptCommand('LINE'), true);
  assert.equal(isBindableConceptCommand('ZOOMOUT'), true);
  assert.equal(isBindableConceptCommand('UCSICON'), true, 'the View > Interface icon toggle is a real command');
  assert.equal(isBindableConceptCommand('BATTMAN'), true, 'Component Attributes is a real BATTMAN command');
  assert.equal(isBindableConceptCommand('NOPE'), false);
  assert.equal(isBindableConceptCommand('SELECT'), false);
  for (const entry of CONCEPT_SHORTCUT_COMMANDS) {
    assert.equal(commandAllowedInDomain(entry.command, 'concept'), true, entry.command);
    assert.ok(entry.labelKey.length > 0, entry.command);
  }
  const ucsIcon = CONCEPT_SHORTCUT_COMMANDS.find(entry => entry.command === 'UCSICON');
  assert.ok(ucsIcon, 'the UCS icon toggle is offered by the Shortcuts editor');
  assert.equal(ucsIcon.labelKey, 'draw.kind.ucsicon');
  const ucsTool = CONCEPT_SHORTCUT_COMMANDS.find(entry => entry.command === 'UCS');
  assert.equal(ucsTool?.labelKey, 'concept.tool.axes', 'the UCS work-plane tool keeps its own label');
  const attributes = CONCEPT_SHORTCUT_COMMANDS.find(entry => entry.command === 'BATTMAN');
  assert.equal(attributes?.labelKey, 'concept.tool.component_attributes');
  const ucsIconFunction = CONCEPT_SHORTCUT_FUNCTIONS.find(row => row.command === 'UCSICON');
  assert.ok(ucsIconFunction, 'the Shortcuts page lists the UCS icon toggle');
  assert.equal(ucsIconFunction.labelKey, 'draw.kind.ucsicon');
  assert.equal(addShortcut, setShortcut);
});

test('the Section Plane toolbar item keeps every real command bindable without duplicates', () => {
  const expected = [
    'SECTIONPLANE',
    'SECTIONPLANE ON',
    'SECTIONPLANE OFF',
    'SECTIONPLANE TOGGLE',
    'SECTIONPLANE LIST',
    'SECTIONPLANE CLEAR',
  ];
  const sectionCommands = CONCEPT_SHORTCUT_COMMANDS
    .filter(entry => entry.command.startsWith('SECTIONPLANE'));
  assert.deepEqual(
    sectionCommands.map(entry => entry.command),
    expected,
    'the shared toolbar + View menu item lists each command once',
  );
  assert.equal(sectionCommands[0].labelKey, 'concept.tool.section_plane');
  for (const command of expected) {
    assert.equal(isBindableConceptCommand(command), true, command);
    assert.equal(commandAllowedInDomain(command, 'concept'), true, command);
  }
  assert.equal(
    CONCEPT_SHORTCUT_COMMANDS.some(entry => entry.command === 'SECTIONPLANE SET'),
    false,
    'the Set dialog action is not a bindable command',
  );
  assert.equal(isBindableConceptCommand('SECTIONPLANE SET'), false);

  const sectionFunctions = CONCEPT_SHORTCUT_FUNCTIONS
    .filter(row => row.command !== null && row.command.startsWith('SECTIONPLANE'));
  assert.deepEqual(sectionFunctions.map(row => row.command), expected);
  for (const row of sectionFunctions) {
    assert.equal(row.labelKey.startsWith('concept.tool.section_plane'), true, row.command);
    assert.equal(row.defaultKey, null, row.command);
  }
});

test('the View UCS icon toggle can be bound and cleared as a real shortcut', () => {
  freshStore();
  assert.equal(defaultKeyForCommand('UCSICON'), null, 'the toggle ships without a default key');
  assert.deepEqual(setShortcut('UCSICON', 'u'), { ok: true, changed: true, persisted: true });
  assert.deepEqual(conceptShortcut({ key: 'u' }), { kind: 'command', command: 'UCSICON' });
  assert.deepEqual(clearShortcut('UCSICON', 'u'), { ok: true, changed: true, persisted: true });
  assert.deepEqual(conceptShortcut({ key: 'u' }), { kind: 'none' });
  resetAllShortcuts();
  resetConceptShortcutStoreForTests();
  setConceptShortcutStorageForTests(undefined);
});

test('the shared Zoom Window row is a real bindable command with no default key', () => {
  freshStore();
  const rows = CONCEPT_SHORTCUT_COMMANDS.filter(entry => entry.command === 'ZOOM WINDOW');
  assert.equal(rows.length, 1, 'toolbar + menu + top bar list the command once');
  assert.equal(rows[0].labelKey, 'toolbar.zoom_window');
  assert.equal(isBindableConceptCommand('ZOOM WINDOW'), true);
  assert.equal(isBindableConceptCommand('zoom window'), true);
  assert.equal(defaultKeyForCommand('ZOOM WINDOW'), null, 'the typed form ships unbound');

  const functions = CONCEPT_SHORTCUT_FUNCTIONS.filter(row => row.command === 'ZOOM WINDOW');
  assert.equal(functions.length, 1);
  assert.equal(functions[0].labelKey, 'toolbar.zoom_window');
  assert.equal(functions[0].defaultKey, null);

  assert.deepEqual(setShortcut('ZOOM WINDOW', 'y'), { ok: true, changed: true, persisted: true });
  assert.equal(activeShortcutForCommand('ZOOM WINDOW'), 'y');
  assert.deepEqual(conceptShortcut({ key: 'y' }), { kind: 'command', command: 'ZOOM WINDOW' });
  assert.deepEqual(clearShortcut('ZOOM WINDOW', 'y'), { ok: true, changed: true, persisted: true });
  assert.equal(activeShortcutForCommand('ZOOM WINDOW'), null);
  assert.deepEqual(conceptShortcut({ key: 'y' }), { kind: 'none' });
  resetAllShortcuts();
  resetConceptShortcutStoreForTests();
  setConceptShortcutStorageForTests(undefined);
});

test('the Preferences function catalog stays in default order and adds real commands', async () => {
  assert.deepEqual(
    CONCEPT_SHORTCUT_FUNCTIONS.slice(0, CONCEPT_PREFERENCES_SHORTCUTS.length).map(row => row.id),
    CONCEPT_PREFERENCES_SHORTCUTS.map(row => row.id),
  );
  assert.ok(CONCEPT_SHORTCUT_FUNCTIONS.some(row => row.command === 'ZOOMOUT'));
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const row of CONCEPT_SHORTCUT_FUNCTIONS) {
    assert.ok(zh[row.labelKey], `zh-CN is missing ${row.labelKey}`);
    assert.ok(en[row.labelKey], `en is missing ${row.labelKey}`);
    if (row.command !== null) {
      assert.equal(isBindableConceptCommand(row.command), true, row.command);
      assert.equal(commandAllowedInDomain(row.command, 'concept'), true, row.command);
    }
  }
  const select = CONCEPT_SHORTCUT_FUNCTIONS.find(row => row.id === 'select');
  assert.equal(select?.command, null);
  assert.equal(select?.defaultKey, null);
  assert.equal(select?.defaultKeysKey, 'concept.preferences.shortcuts.key_space');
  const line = CONCEPT_SHORTCUT_FUNCTIONS.find(row => row.id === 'l');
  assert.equal(line?.defaultKey, 'l');
  assert.equal(CONCEPT_SHORTCUT_FUNCTIONS.find(row => row.id === 'fit')?.defaultKey, 'Shift+Z');
});

test('ConceptShortcuts reads the live store and still uses the shell funnel', async () => {
  const source = await readModule('domains/concept/ConceptShortcuts.tsx');
  assert.match(source, /useSyncExternalStore\(\s*subscribeConceptShortcuts/);
  assert.match(source, /shortcutOverridesSnapshot/);
  assert.match(source, /conceptShortcut\(event/);
  assert.match(source, /canCommand\(result\.command\)/);
  assert.match(source, /submitCommand\(result\.command\)/);
  assert.match(source, /submitCommand\('CANCEL'\)/);
  assert.doesNotMatch(source, /invoke\(|cad_command|cad_set_/);
  const resolver = await readModule('domains/concept/shortcuts.ts');
  assert.match(resolver, /shortcutCommandForKey\(chord\)/);
  assert.doesNotMatch(resolver, /invoke\(|cad_command/);
});

test('the Shortcuts page has real capture, error, clear and reset controls', async () => {
  const page = await readModule('domains/concept/ConceptShortcutsPage.tsx');
  const side = await readModule('domains/concept/ShortcutsSidePanel.tsx');
  const list = await readModule('domains/concept/ShortcutsCommandList.tsx');
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  assert.match(page, /CONCEPT_SHORTCUT_FUNCTIONS\.filter/);
  assert.match(page, /useSyncExternalStore\(\s*subscribeConceptShortcuts/);
  assert.match(page, /shortcutKeyFromEvent\(event\.nativeEvent\)/);
  assert.match(side, /data-shortcut-capture=\{capturing \? 'true' : undefined\}/);
  assert.match(page, /event\.key === 'Escape'/);
  assert.match(page, /setShortcut\(selectedCommand, key\)/);
  assert.match(page, /result\.ok/);
  assert.match(page, /setError\(result\.error\)/);
  assert.match(page, /clearShortcut\(selectedCommand, activeKey\)/);
  assert.match(page, /resetAllShortcuts\(\)/);
  assert.match(side, /role="alert"/);
  assert.match(list, /aria-keyshortcuts="ArrowUp ArrowDown Home End"/);
  assert.match(list, /data-shortcut-row=\{row\.id\}/);
  assert.doesNotMatch(page, /invoke\(|cad_command|cad_set_/);
  // Shortcut edits are immediate: the page never stages them behind OK/Cancel.
  assert.doesNotMatch(page, /closeConceptPreferencesDialog|applyConceptPreferencesToolbarDraft/);
  assert.match(pageContent, /import \{ ConceptShortcutsPage \} from '\.\/ConceptShortcutsPage\.tsx';/);
  assert.match(pageContent, /case 'shortcuts': return <ConceptShortcutsPage t=\{t\} \/>;/);
  assert.match(hook, /dataset\.shortcutCapture === 'true'/);
  assert.doesNotMatch(dialog, /concept\.preferences\.shortcuts\.(import|export)/,
    'the shortcut file actions live on the Shortcuts page, not the footer');
  assert.doesNotMatch(dialog, /resetAllShortcuts/, 'OK/Cancel do not revert immediate shortcut edits');
  assert.doesNotMatch(hook, /concept\.preferences\.shortcuts\.(import|export)/,
    'the shortcut file actions live on the Shortcuts page, not the dialog state hook');
  assert.doesNotMatch(hook, /resetAllShortcuts/, 'OK/Cancel do not revert immediate shortcut edits');
});

test('the Shortcuts CSS keeps the measured fixture and styles the new states', async () => {
  const fixture = JSON.parse(await readFile(
    new URL('./fixtures/sketchup-2026-preferences-dialog.json', import.meta.url),
    'utf8',
  ));
  const css = await readModule('domains/concept/concept-preferences.css');
  assert.match(css, new RegExp(`\\.concept-preferences__list \\{[^}]*?height:\\s*${fixture.list.height}px`));
  assert.match(css, new RegExp(`\\.concept-preferences__list-row \\{[^}]*?height:\\s*${fixture.list.rowHeight}px`));
  assert.match(css, /\.concept-preferences__shortcut-add \.concept-preferences__input\.is-capturing \{/);
  assert.match(css, /\.concept-preferences__shortcut-error \{/);
  assert.match(css, /\.concept-preferences__assigned-empty \{/);
  assert.doesNotMatch(css, BANNED);
});

test('the new shortcuts catalogs are bilingual, complete and unbranded', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'press_key', 'capture_hint', 'error_conflict', 'error_invalid_key',
    'error_unknown_function', 'no_command_hint', 'none', 'clear_custom_hint',
  ];
  for (const suffix of keys) {
    const key = `concept.preferences.shortcuts.${suffix}`;
    assert.ok(zh[key], `zh-CN is missing ${key}`);
    assert.ok(en[key], `en is missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is empty`);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
  }
  const zhShortcutKeys = Object.keys(zh).filter(key => key.startsWith('concept.preferences.shortcuts.')).sort();
  const enShortcutKeys = Object.keys(en).filter(key => key.startsWith('concept.preferences.shortcuts.')).sort();
  assert.deepEqual(zhShortcutKeys, enShortcutKeys);
});

test('the edited shortcut files avoid product branding and development wording', async () => {
  for (const file of [
    'domains/concept/shortcuts.ts',
    'domains/concept/shortcut-defaults.ts',
    'domains/concept/shortcut-commands.ts',
    'domains/concept/shortcut-overrides.ts',
    'domains/concept/preferences-shortcuts.ts',
    'domains/concept/ConceptShortcutsPage.tsx',
    'domains/concept/ShortcutsCommandList.tsx',
    'domains/concept/ShortcutsSidePanel.tsx',
    'domains/concept/ConceptPreferencesDialog.tsx',
    'domains/concept/useConceptPreferencesDialog.ts',
    'domains/concept/ConceptPreferencesPageContent.tsx',
    'domains/concept/ConceptPreferencesChrome.tsx',
    'domains/concept/ConceptPreferencesGeneralPage.tsx',
    'domains/concept/ConceptShortcuts.tsx',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, BANNED, `${file} contains forbidden wording`);
  }
});
