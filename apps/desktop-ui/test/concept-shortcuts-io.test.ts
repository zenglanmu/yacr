// Preferences > Shortcuts JSON import/export (round 164).
//
// The export document holds only custom bindings (sorted commands, no nulls),
// the importer strictly validates the whole document and replaces the live
// override table atomically, and the page uses real browser file primitives:
// Blob + object URL + a temporary download anchor for export, a hidden
// <input type="file"> + File.text() for import. Plain Node: no DOM; the store
// and pure helpers are exercised directly and the page wiring is a source scan.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  CONCEPT_SHORTCUTS_STORAGE_KEY,
  loadConceptShortcutOverrides,
  replaceShortcutOverrides,
  resetConceptShortcutStoreForTests,
  setConceptShortcutStorageForTests,
  setShortcut,
  shortcutOverridesSnapshot,
  subscribeConceptShortcuts,
  validateShortcutOverrides,
} from '../src/domains/concept/shortcut-overrides.ts';
import {
  CONCEPT_SHORTCUTS_FILE_NAME,
  CONCEPT_SHORTCUTS_FILE_VERSION,
  CONCEPT_SHORTCUTS_IMPORT_MAX_LENGTH,
  parseShortcutImport,
  serializeShortcutExport,
} from '../src/domains/concept/shortcuts-io.ts';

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

test('the export document is stable, readable, sorted and holds only custom bindings', () => {
  assert.equal(CONCEPT_SHORTCUTS_FILE_VERSION, 1);
  assert.equal(CONCEPT_SHORTCUTS_FILE_NAME, 'yacr-shortcuts.json');
  const table = Object.freeze({
    ZOOMOUT: 'y',
    LINE: 'x',
    ERASE: null,
    ORBIT: 'Shift+O',
  });
  const text = serializeShortcutExport(table);
  assert.equal(text, [
    '{',
    '  "version": 1,',
    '  "shortcuts": {',
    '    "LINE": "x",',
    '    "ORBIT": "Shift+O",',
    '    "ZOOMOUT": "y"',
    '  }',
    '}',
    '',
  ].join('\n'));
  assert.equal(serializeShortcutExport(table), text, 'the same table serializes identically');
  assert.equal(serializeShortcutExport({}), '{\n  "version": 1,\n  "shortcuts": {}\n}\n');
  // A cleared default (`null`), a default-equal binding and an invalid value
  // are not custom bindings and never reach the file.
  assert.deepEqual(
    JSON.parse(serializeShortcutExport({ ERASE: null, LINE: 'l', MOVE: '1' })),
    { version: 1, shortcuts: {} },
  );
  // Keys are canonicalized so the file always imports cleanly.
  assert.deepEqual(JSON.parse(serializeShortcutExport({ LINE: 'X' })), {
    version: 1,
    shortcuts: { LINE: 'x' },
  });
});

test('an exported file imports back to the same custom bindings', () => {
  const table = Object.freeze({ LINE: 'x', ERASE: null, ORBIT: 'Shift+O', ZOOMOUT: 'y' });
  const parsed = parseShortcutImport(serializeShortcutExport(table));
  assert.deepEqual(parsed, { ok: true, overrides: { LINE: 'x', ORBIT: 'Shift+O', ZOOMOUT: 'y' } });
  const empty = parseShortcutImport(serializeShortcutExport({}));
  assert.deepEqual(empty, { ok: true, overrides: {} });
  // A hand-written file may still clear a default with null.
  assert.deepEqual(parseShortcutImport('{"version":1,"shortcuts":{"LINE":null}}'), {
    ok: true,
    overrides: { LINE: null },
  });
});

test('import rejects malformed documents, unknown fields and unsupported versions', () => {
  assert.equal(CONCEPT_SHORTCUTS_IMPORT_MAX_LENGTH, 65536);
  for (const raw of [null, 7, {}, []]) {
    assert.deepEqual(parseShortcutImport(raw), { ok: false, error: 'invalid_format' }, String(raw));
  }
  for (const raw of ['', '   ', '\n', '{', '###', '{"shortcuts":']) {
    assert.deepEqual(parseShortcutImport(raw), { ok: false, error: 'invalid_json' }, JSON.stringify(raw));
  }
  for (const raw of [
    'null', '[]', 'true', '1', '"text"',
    '{"version":1}',
    '{"version":1,"shortcuts":[]}',
    '{"version":1,"shortcuts":null}',
    '{"version":1,"shortcuts":"{}"}',
    '{"version":1,"shortcuts":{},"extra":true}',
    '{"version":1,"shortcuts":{},"name":"x"}',
  ]) {
    assert.deepEqual(parseShortcutImport(raw), { ok: false, error: 'invalid_format' }, raw);
  }
  for (const raw of [
    '{"version":2,"shortcuts":{}}',
    '{"version":0,"shortcuts":{}}',
    '{"version":"1","shortcuts":{}}',
    '{"version":null,"shortcuts":{}}',
  ]) {
    assert.deepEqual(parseShortcutImport(raw), { ok: false, error: 'unsupported_version' }, raw);
  }
  assert.deepEqual(parseShortcutImport('{"version":1,"shortcuts":{}}'), { ok: true, overrides: {} });
  assert.deepEqual(parseShortcutImport('{"shortcuts":{}}'), { ok: true, overrides: {} },
    'version is optional when absent');
  assert.deepEqual(
    parseShortcutImport(` ${' '.repeat(CONCEPT_SHORTCUTS_IMPORT_MAX_LENGTH)}`),
    { ok: false, error: 'too_large' },
  );
});

test('import rejects unknown commands, non-string values, invalid keys and key conflicts', () => {
  for (const command of ['NOPE', 'FAKE', 'SELECT']) {
    assert.deepEqual(
      parseShortcutImport(JSON.stringify({ version: 1, shortcuts: { [command]: 'x' } })),
      { ok: false, error: 'unknown_command' },
      command,
    );
  }
  for (const value of [7, true, [], {}, 'Ctrl+L', 'Alt+X', 'Space', '1', '', 'ab', 'Shift']) {
    assert.deepEqual(
      parseShortcutImport(JSON.stringify({ version: 1, shortcuts: { LINE: value } })),
      { ok: false, error: 'invalid_key' },
      String(value),
    );
  }
  // null only clears a default that exists.
  assert.deepEqual(
    parseShortcutImport('{"shortcuts":{"ZOOMOUT":null}}'),
    { ok: false, error: 'invalid_key' },
  );
  // A default key of another command is never overwritten.
  assert.deepEqual(
    parseShortcutImport('{"shortcuts":{"LINE":"e"}}'),
    { ok: false, error: 'conflict' },
  );
  // Two commands may not share one key.
  assert.deepEqual(
    parseShortcutImport('{"shortcuts":{"LINE":"x","MOVE":"x"}}'),
    { ok: false, error: 'conflict' },
  );
  // Two spellings of one command are ambiguous.
  assert.deepEqual(
    parseShortcutImport('{"shortcuts":{"LINE":"x","line":"y"}}'),
    { ok: false, error: 'conflict' },
  );
  // Lowercase command names normalize; own-default keys are not overrides.
  assert.deepEqual(parseShortcutImport('{"shortcuts":{"line":"x","ORBIT":"l"}}'), {
    ok: false,
    error: 'conflict',
  }, 'the second key is LINE default');
  assert.deepEqual(parseShortcutImport('{"shortcuts":{"line":"x","LINE_DEFAULT":"l"}}'), {
    ok: false,
    error: 'unknown_command',
  });
  assert.deepEqual(parseShortcutImport('{"shortcuts":{"line":"x"}}'), {
    ok: true,
    overrides: { LINE: 'x' },
  });
  assert.deepEqual(parseShortcutImport('{"shortcuts":{"LINE":"l"}}'), {
    ok: true,
    overrides: {},
  });
  assert.deepEqual(parseShortcutImport('{"shortcuts":{"ORBIT":"shift+o"}}'), {
    ok: true,
    overrides: { ORBIT: 'Shift+O' },
  });
});

test('validateShortcutOverrides reports the same rules without touching the store', () => {
  freshStore();
  const before = shortcutOverridesSnapshot();
  const events = silence();
  assert.deepEqual(validateShortcutOverrides([]), { ok: false, error: 'invalid_key' });
  assert.deepEqual(validateShortcutOverrides(null), { ok: false, error: 'invalid_key' });
  assert.deepEqual(validateShortcutOverrides({ NOPE: 'x' }), { ok: false, error: 'unknown_command' });
  assert.deepEqual(validateShortcutOverrides({ LINE: 'e' }), { ok: false, error: 'conflict' });
  assert.deepEqual(validateShortcutOverrides({ LINE: 7 }), { ok: false, error: 'invalid_key' });
  assert.deepEqual(validateShortcutOverrides({ LINE: 'x', MOVE: 'x' }), { ok: false, error: 'conflict' });
  assert.deepEqual(validateShortcutOverrides({ ZOOMOUT: null }), { ok: false, error: 'invalid_key' });
  assert.deepEqual(validateShortcutOverrides({}), { ok: true, overrides: {} });
  assert.deepEqual(validateShortcutOverrides({ MOVE: 'y', ERASE: null }), {
    ok: true,
    overrides: { ERASE: null, MOVE: 'y' },
  });
  assert.equal(shortcutOverridesSnapshot(), before);
  assert.equal(events.count(), 0);
  events.off();
});

test('a rejected replace leaves the live table, storage and listeners untouched', () => {
  const storage = freshStore();
  setShortcut('LINE', 'x');
  const before = shortcutOverridesSnapshot();
  const stored = storage.store[CONCEPT_SHORTCUTS_STORAGE_KEY];
  const events = silence();
  for (const input of [
    { NOPE: 'y' },
    { LINE: 'e' },
    { LINE: 'x', MOVE: 'x' },
    { LINE: 7 },
    { ZOOMOUT: null },
    [],
    null,
  ]) {
    const result = replaceShortcutOverrides(input);
    assert.equal(result.ok, false, JSON.stringify(input));
    assert.equal(shortcutOverridesSnapshot(), before, 'the old snapshot is kept');
    assert.equal(storage.store[CONCEPT_SHORTCUTS_STORAGE_KEY], stored, 'storage is kept');
  }
  assert.equal(events.count(), 0);
  events.off();
});

test('a valid replace commits the whole table once and persists version 1 under the same key', () => {
  const storage = freshStore();
  setShortcut('LINE', 'x');
  const events = silence();
  const result = replaceShortcutOverrides({ MOVE: 'y', ERASE: null });
  assert.deepEqual(result, { ok: true, changed: true, persisted: true });
  assert.deepEqual(shortcutOverridesSnapshot(), { ERASE: null, MOVE: 'y' });
  assert.equal(events.count(), 1, 'one notification for the replacement');
  assert.equal(CONCEPT_SHORTCUTS_STORAGE_KEY, 'yacr.concept.shortcuts');
  assert.deepEqual(JSON.parse(storage.store[CONCEPT_SHORTCUTS_STORAGE_KEY]), {
    version: 1,
    overrides: { ERASE: null, MOVE: 'y' },
  });
  assert.deepEqual(loadConceptShortcutOverrides(storage), { ERASE: null, MOVE: 'y' });

  const replaced = shortcutOverridesSnapshot();
  const calls = events.count();
  assert.deepEqual(replaceShortcutOverrides({ MOVE: 'y', ERASE: null }), {
    ok: true,
    changed: false,
    persisted: true,
  });
  assert.equal(shortcutOverridesSnapshot(), replaced, 'an equal table keeps identity');
  assert.equal(events.count(), calls);

  assert.deepEqual(replaceShortcutOverrides({}), { ok: true, changed: true, persisted: true });
  assert.deepEqual(shortcutOverridesSnapshot(), {});
  assert.deepEqual(JSON.parse(storage.store[CONCEPT_SHORTCUTS_STORAGE_KEY]), {
    version: 1,
    overrides: {},
  });
  assert.equal(events.count(), calls + 1);
  events.off();
});

test('the page uses real file download live file input and the atomic replace helper', async () => {
  const page = await readModule('domains/concept/ConceptShortcutsPage.tsx');
  const side = await readModule('domains/concept/ShortcutsSidePanel.tsx');
  const list = await readModule('domains/concept/ShortcutsCommandList.tsx');
  for (const needle of [
    'CONCEPT_SHORTCUTS_FILE_NAME',
    'CONCEPT_SHORTCUTS_IMPORT_MAX_LENGTH',
    'parseShortcutImport',
    'serializeShortcutExport',
    'replaceShortcutOverrides(parsed.overrides)',
    'serializeShortcutExport(overrides)',
    "new Blob([text], { type: 'application/json' })",
    'URL.createObjectURL(blob)',
    'anchor.download = CONCEPT_SHORTCUTS_FILE_NAME',
    'document.body.appendChild(anchor)',
    'anchor.click()',
    'anchor.remove()',
    'URL.revokeObjectURL(url)',
    'fileInputRef.current?.click()',
    'await file.text()',
    "input.value = ''",
    'if (file.size > CONCEPT_SHORTCUTS_IMPORT_MAX_LENGTH)',
    "setIoError('too_large')",
    'parseShortcutImport(text)',
    'if (capturing || busy) return;',
    'setBusy(true)',
    'setBusy(false)',
  ]) {
    assert.ok(page.includes(needle), needle);
  }
  for (const needle of [
    'type="file"',
    'accept=".json,application/json"',
    'ref={fileInputRef}',
    'aria-label={t(\'concept.preferences.shortcuts.import_file\')}',
    'hidden',
    'disabled={busy || capturing}',
    'onChange={event => { void onImportFile(event); }}',
    'role="alert"',
    'data-shortcut-io-error={ioError}',
    'IMPORT_ERROR_KEYS[ioError]',
    'concept.preferences.shortcuts.import_conflict',
    'concept.preferences.shortcuts.import_too_large',
  ]) {
    assert.ok(side.includes(needle), needle);
  }
  assert.equal(side.split('role="alert"').length - 1, 2,
    'edit and import errors both surface as alerts');
  assert.equal(page.split('role="alert"').length - 1, 0);
  assert.equal(side.split('type="file"').length - 1, 1, 'one hidden file input');
  assert.equal(side.split('onChange={event => { void onImportFile(event); }}').length - 1, 1);
  assert.equal(side.split('disabled={busy || capturing}').length - 1, 3,
    'the file input and both file buttons disable while capturing or reading');
  assert.ok(page.indexOf("input.value = ''") < page.indexOf('await file.text()'),
    'the input is cleared before reading so the same file can be chosen again');
  const importStart = page.indexOf('async function onImportFile');
  const importEnd = page.indexOf('function onAddKeyDown', importStart);
  assert.ok(importStart > 0 && importEnd > importStart);
  const importHandler = page.slice(importStart, importEnd);
  assert.ok(
    importHandler.indexOf('replaceShortcutOverrides(parsed.overrides)') < importHandler.indexOf('setCapturing(false)'),
    'a failed import returns before any capture change',
  );
  assert.ok(
    importHandler.indexOf('if (!parsed.ok)') < importHandler.indexOf('replaceShortcutOverrides(parsed.overrides)'),
    'the document is validated before it is applied',
  );
  // No new IPC, command dispatch, direct storage write or dependency in the page.
  for (const forbidden of [
    'localStorage', 'sessionStorage', 'saveConceptShortcutOverrides',
    'invoke(', 'cad_command', 'cad_set_', '@tauri-apps', 'fetch(', 'import(',
  ]) {
    assert.ok(!page.includes(forbidden), `page must not use ${forbidden}`);
  }
  // Existing search, list navigation, capture, clear, reset and aria stay.
  for (const needle of [
    'CONCEPT_SHORTCUT_FUNCTIONS.filter',
    'onRowKeyDown',
    "shortcutKeyFromEvent(event.nativeEvent)",
    'clearShortcut(selectedCommand, activeKey)',
    'resetAllShortcuts()',
  ]) {
    assert.ok(page.includes(needle), needle);
  }
  assert.ok(list.includes('aria-keyshortcuts="ArrowUp ArrowDown Home End"'));
  assert.ok(side.includes('data-shortcut-capture={capturing ? \'true\' : undefined}'));
});

test('the import/export helpers stay pure and the dialog footer placeholders are gone', async () => {
  const io = await readModule('domains/concept/shortcuts-io.ts');
  const ioCode = io
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
  for (const forbidden of [
    'localStorage', 'sessionStorage', 'document.', 'window.', 'Blob',
    'createObjectURL', 'fetch(', 'invoke(', '@tauri-apps', 'addEventListener',
  ]) {
    assert.ok(!ioCode.includes(forbidden), `shortcuts-io must not use ${forbidden}`);
  }
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  assert.doesNotMatch(dialog, /concept\.preferences\.shortcuts\.(import|export)/);
  assert.doesNotMatch(hook, /concept\.preferences\.shortcuts\.(import|export)/);
});

test('the shortcuts catalogs pair the new import/export messages in both languages', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'import', 'export', 'import_file', 'import_invalid', 'import_version',
    'import_unknown_function', 'import_invalid_key', 'import_conflict', 'import_too_large',
  ];
  for (const suffix of keys) {
    const key = `concept.preferences.shortcuts.${suffix}`;
    for (const catalog of [zh, en]) {
      assert.ok(catalog[key] && catalog[key].trim().length > 0, `missing ${key}`);
      assert.doesNotMatch(catalog[key], BANNED, key);
    }
  }
  assert.ok(zh['concept.preferences.shortcuts.import'].endsWith('…'));
  assert.ok(zh['concept.preferences.shortcuts.export'].endsWith('…'));
  assert.ok(en['concept.preferences.shortcuts.import'].endsWith('…'));
  assert.ok(en['concept.preferences.shortcuts.export'].endsWith('…'));
  assert.deepEqual(
    Object.keys(zh).filter(key => key.startsWith('concept.preferences.shortcuts.')).sort(),
    Object.keys(en).filter(key => key.startsWith('concept.preferences.shortcuts.')).sort(),
  );
});

test('the shortcut files, page and CSS stay concise and unbranded', async () => {
  const css = await readModule('domains/concept/concept-preferences.css');
  assert.match(css, /\.concept-preferences__shortcut-io \{[^}]*display:\s*flex/);
  assert.match(css, /\.concept-preferences__shortcut-file \{[^}]*display:\s*none/);
  assert.doesNotMatch(css.replace(/\/\*[\s\S]*?\*\//g, ''), BANNED);
  for (const file of [
    'domains/concept/ConceptShortcutsPage.tsx',
    'domains/concept/ShortcutsCommandList.tsx',
    'domains/concept/ShortcutsSidePanel.tsx',
    'domains/concept/shortcut-overrides.ts',
    'domains/concept/shortcuts-io.ts',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, BANNED, `${file} contains forbidden wording`);
    assert.ok(source.split('\n').length <= 1000, `${file} stays within the size limit`);
  }
});
