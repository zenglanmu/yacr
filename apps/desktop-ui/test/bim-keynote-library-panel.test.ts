// The BIM keynote library panel: pure validation/command construction +
// component source contract.
//
// The host owns the keynote key/text table and every semantic refusal. These
// tests pin only the command lines the panel emits, the key/text gates, the
// host list read, the pick-to-fill behavior and the source-level facts a UI
// edit could otherwise break.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  KEYNOTE_LIBRARY_INVALID_KEY,
  KEYNOTE_LIBRARY_KEY_MAX_CHARS,
  KEYNOTE_LIBRARY_TEXT_MAX_CHARS,
  keynoteEntryText,
  keynoteKeyAddCommand,
  keynoteKeyDeleteCommand,
  keynoteKeyEntry,
  keynoteKeyError,
  normalizedKeynoteKey,
  normalizedKeynoteText,
} from '../src/domains/bim/keynote-library-model.ts';
import { readModule } from './helpers.ts';

test('keynote keys are one non-whitespace token of 1..=64 characters', () => {
  assert.equal(KEYNOTE_LIBRARY_KEY_MAX_CHARS, 64);
  assert.equal(normalizedKeynoteKey('Wall'), 'Wall');
  assert.equal(normalizedKeynoteKey('  Wall  '), 'Wall');
  assert.equal(normalizedKeynoteKey('A-1_b.2'), 'A-1_b.2');
  assert.equal(normalizedKeynoteKey('A=B'), 'A=B');
  // Input case is preserved, not normalized to a canonical spelling.
  assert.equal(normalizedKeynoteKey('wall'), 'wall');
  assert.equal(
    normalizedKeynoteKey('a'.repeat(KEYNOTE_LIBRARY_KEY_MAX_CHARS)),
    'a'.repeat(KEYNOTE_LIBRARY_KEY_MAX_CHARS),
  );
  // Length is counted in characters, not UTF-16 code units.
  assert.equal(
    normalizedKeynoteKey('\u56fe'.repeat(KEYNOTE_LIBRARY_KEY_MAX_CHARS)),
    '\u56fe'.repeat(KEYNOTE_LIBRARY_KEY_MAX_CHARS),
  );
  assert.equal(
    normalizedKeynoteKey('\u{1F600}'.repeat(KEYNOTE_LIBRARY_KEY_MAX_CHARS)),
    '\u{1F600}'.repeat(KEYNOTE_LIBRARY_KEY_MAX_CHARS),
  );
  const bad = [
    '',
    '   ',
    '\t\n',
    'a'.repeat(KEYNOTE_LIBRARY_KEY_MAX_CHARS + 1),
    '\u56fe'.repeat(KEYNOTE_LIBRARY_KEY_MAX_CHARS + 1),
    '\u{1F600}'.repeat(KEYNOTE_LIBRARY_KEY_MAX_CHARS + 1),
    'a b',
    ' a\tb',
    'a\nb',
    'a\rb',
    'a\u00a0b',
    'a\u3000b',
    'bad\u0000key',
    'bad\u0001key',
    'bad\u001fkey',
    'bad\u007fkey',
    'bad\u0080key',
    'bad\u009fkey',
  ];
  for (const key of bad) {
    assert.equal(normalizedKeynoteKey(key), null, JSON.stringify(key));
  }
});

test('keynote text trims, collapses inner whitespace runs and caps at 128 characters', () => {
  assert.equal(KEYNOTE_LIBRARY_TEXT_MAX_CHARS, 128);
  assert.equal(normalizedKeynoteText('Exterior wall'), 'Exterior wall');
  assert.equal(normalizedKeynoteText('  Exterior wall  '), 'Exterior wall');
  // Inner whitespace runs collapse to one space, matching the host parser
  // joining the remainder tokens with single spaces.
  assert.equal(normalizedKeynoteText('a   b'), 'a b');
  assert.equal(
    normalizedKeynoteText('x'.repeat(KEYNOTE_LIBRARY_TEXT_MAX_CHARS)),
    'x'.repeat(KEYNOTE_LIBRARY_TEXT_MAX_CHARS),
  );
  assert.equal(
    normalizedKeynoteText('\u56fe'.repeat(KEYNOTE_LIBRARY_TEXT_MAX_CHARS)),
    '\u56fe'.repeat(KEYNOTE_LIBRARY_TEXT_MAX_CHARS),
  );
  assert.equal(
    normalizedKeynoteText('\u{1F600}'.repeat(KEYNOTE_LIBRARY_TEXT_MAX_CHARS)),
    '\u{1F600}'.repeat(KEYNOTE_LIBRARY_TEXT_MAX_CHARS),
  );
  const bad = [
    '',
    '   ',
    '\t\n',
    'x'.repeat(KEYNOTE_LIBRARY_TEXT_MAX_CHARS + 1),
    '\u56fe'.repeat(KEYNOTE_LIBRARY_TEXT_MAX_CHARS + 1),
    '\u{1F600}'.repeat(KEYNOTE_LIBRARY_TEXT_MAX_CHARS + 1),
    'bad\ntext',
    'bad\ttext',
    'bad\rtext',
    'bad\u0000text',
    'bad\u0001text',
    'bad\u001ftext',
    'bad\u007ftext',
    'bad\u0080text',
    'bad\u009ftext',
  ];
  for (const text of bad) {
    assert.equal(normalizedKeynoteText(text), null, JSON.stringify(text));
  }
});

test('KEYNOTEKEY ADD <key> <text...> builds only for a valid key and text', () => {
  assert.equal(
    keynoteKeyAddCommand('Wall', 'Exterior wall'),
    'KEYNOTEKEY ADD Wall Exterior wall',
  );
  assert.equal(
    keynoteKeyAddCommand('  Wall  ', '  Exterior wall  '),
    'KEYNOTEKEY ADD Wall Exterior wall',
  );
  assert.equal(
    keynoteKeyAddCommand('A-1', 'a   b'),
    'KEYNOTEKEY ADD A-1 a b',
  );
  assert.equal(
    keynoteKeyAddCommand('K', 'x'.repeat(KEYNOTE_LIBRARY_TEXT_MAX_CHARS)),
    `KEYNOTEKEY ADD K ${'x'.repeat(KEYNOTE_LIBRARY_TEXT_MAX_CHARS)}`,
  );
  for (const key of [
    '',
    '   ',
    'bad key',
    'bad\nkey',
    'a'.repeat(KEYNOTE_LIBRARY_KEY_MAX_CHARS + 1),
  ]) {
    assert.equal(keynoteKeyAddCommand(key, 'Exterior wall'), null, JSON.stringify(key));
  }
  for (const text of [
    '',
    '   ',
    'bad\ntext',
    'bad\ttext',
    'bad\u0000text',
    'x'.repeat(KEYNOTE_LIBRARY_TEXT_MAX_CHARS + 1),
  ]) {
    assert.equal(keynoteKeyAddCommand('Wall', text), null, JSON.stringify(text));
  }
});

test('KEYNOTEKEY DELETE <key> gates on the key alone', () => {
  assert.equal(keynoteKeyDeleteCommand('Wall'), 'KEYNOTEKEY DELETE Wall');
  assert.equal(keynoteKeyDeleteCommand('  Wall  '), 'KEYNOTEKEY DELETE Wall');
  assert.equal(keynoteKeyDeleteCommand('A=B'), 'KEYNOTEKEY DELETE A=B');
  for (const key of [
    '',
    '   ',
    'bad key',
    'bad\nkey',
    'bad\u0000key',
    'a'.repeat(KEYNOTE_LIBRARY_KEY_MAX_CHARS + 1),
  ]) {
    assert.equal(keynoteKeyDeleteCommand(key), null, JSON.stringify(key));
  }
});

test('the invalid key is the panel gate for key and text', () => {
  assert.equal(KEYNOTE_LIBRARY_INVALID_KEY, 'bim.keynotelib.invalid');
  assert.equal(keynoteKeyError('Wall', 'Exterior wall'), null);
  assert.equal(keynoteKeyError('  Wall  ', '  Exterior wall  '), null);
  assert.equal(keynoteKeyError('', 'Exterior wall'), KEYNOTE_LIBRARY_INVALID_KEY);
  assert.equal(keynoteKeyError('bad key', 'Exterior wall'), KEYNOTE_LIBRARY_INVALID_KEY);
  assert.equal(keynoteKeyError('Wall', ''), KEYNOTE_LIBRARY_INVALID_KEY);
  assert.equal(keynoteKeyError('Wall', '   '), KEYNOTE_LIBRARY_INVALID_KEY);
  assert.equal(keynoteKeyError('Wall', 'bad\ntext'), KEYNOTE_LIBRARY_INVALID_KEY);
  assert.equal(keynoteKeyError('', ''), KEYNOTE_LIBRARY_INVALID_KEY);
  // A key-only caller checks the key without requiring the display text.
  assert.equal(keynoteKeyError('Wall'), null);
  assert.equal(keynoteKeyError('  Wall  '), null);
  assert.equal(keynoteKeyError(''), KEYNOTE_LIBRARY_INVALID_KEY);
  assert.equal(keynoteKeyError('bad key'), KEYNOTE_LIBRARY_INVALID_KEY);
});

test('list entries parse the key before = and the display text after it', () => {
  assert.equal(keynoteKeyEntry('Wall = Exterior wall'), 'Wall');
  assert.equal(keynoteKeyEntry('  Wall  =  Exterior wall  '), 'Wall');
  assert.equal(keynoteKeyEntry('Wall=Exterior wall'), 'Wall');
  assert.equal(keynoteKeyEntry('Area = Width = Height'), 'Area');
  // Without = the whole trimmed entry falls back to the key.
  assert.equal(keynoteKeyEntry('Wall'), 'Wall');
  assert.equal(keynoteKeyEntry('  Wall  '), 'Wall');
  for (const entry of [
    '',
    '   ',
    ' = Exterior wall',
    'bad key = Exterior wall',
    'bad\nkey = Exterior wall',
    `${'a'.repeat(KEYNOTE_LIBRARY_KEY_MAX_CHARS + 1)} = Exterior wall`,
  ]) {
    assert.equal(keynoteKeyEntry(entry), null, JSON.stringify(entry));
  }
  assert.equal(keynoteEntryText('Wall = Exterior wall'), 'Exterior wall');
  assert.equal(keynoteEntryText('Wall =  Exterior   wall  '), 'Exterior   wall');
  assert.equal(keynoteEntryText('Wall = a = b'), 'a = b');
  assert.equal(keynoteEntryText('Wall = '), null);
  assert.equal(keynoteEntryText('Wall'), null);
  assert.equal(keynoteEntryText('Wall = bad\ntext'), null);
  assert.equal(keynoteEntryText(''), null);
});

test('the panel dispatches two commands through useShell', async () => {
  const source = await readModule('domains/bim/BimKeynoteLibrary.tsx');
  assert.match(source, /export function BimKeynoteLibraryBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  // Exactly two dispatches: add/update and delete.
  assert.equal((source.match(/shell\.runCommand\(/g) ?? []).length, 2);
  assert.match(source, /const addCommand = keynoteKeyAddCommand\(key, text\)/);
  assert.match(source, /const deleteCommand = keynoteKeyDeleteCommand\(key\)/);
  assert.match(source, /if \(addCommand !== null\) shell\.runCommand\(addCommand\)/);
  assert.match(source, /if \(deleteCommand !== null\) shell\.runCommand\(deleteCommand\)/);
  assert.equal((source.match(/keynoteKeyAddCommand\(/g) ?? []).length, 1);
  assert.equal((source.match(/keynoteKeyDeleteCommand\(/g) ?? []).length, 1);
});

test('the panel has key and text fields and two gated action buttons', async () => {
  const source = await readModule('domains/bim/BimKeynoteLibrary.tsx');
  // Two text fields: key and display text.
  assert.equal((source.match(/type="text"/g) ?? []).length, 2);
  assert.match(source, /value=\{key\}/);
  assert.match(source, /setKey\(event\.currentTarget\.value\)/);
  assert.match(source, /value=\{text\}/);
  assert.match(source, /setText\(event\.currentTarget\.value\)/);
  assert.match(source, /t\('bim\.keynotelib\.key'\)/);
  assert.match(source, /t\('bim\.keynotelib\.text'\)/);
  // Three literal buttons: the list-row pick plus add/update and delete.
  assert.equal((source.match(/<button\b/g) ?? []).length, 3);
  assert.match(source, /className="bim-keynotelib__pick"/);
  assert.match(source, /className="concept-panel__action bim-keynotelib__add"/);
  assert.match(source, /className="concept-panel__action bim-keynotelib__delete"/);
  // Each action button is disabled until its command is constructible.
  assert.equal((source.match(/\bdisabled=/g) ?? []).length, 2);
  assert.match(source, /disabled=\{addCommand === null\}/);
  assert.match(source, /disabled=\{deleteCommand === null\}/);
  assert.match(source, /t\('bim\.keynotelib\.add'\)/);
  assert.match(source, /t\('bim\.keynotelib\.delete'\)/);
});

test('the panel reads the host list, fills key and text and never writes status', async () => {
  const source = await readModule('domains/bim/BimKeynoteLibrary.tsx');
  // Host projection: the keynote library list only.
  assert.match(source, /shell\.status\?\.keynoteLibrary/);
  assert.match(source, /Array\.isArray\(rawEntries\)/);
  assert.match(
    source,
    /typeof entry === 'string' && entry\.trim\(\) !== ''/,
  );
  // The entry is displayed verbatim (title + text), never rewritten.
  assert.match(source, /title=\{entry\}/);
  assert.match(source, /\{entry\}/);
  // Clicking a row fills the key before = and the display text after it.
  assert.match(source, /keynoteKeyEntry\(entry\)/);
  assert.match(source, /if \(picked !== null\)/);
  assert.match(source, /setKey\(picked\)/);
  assert.match(source, /setText\(keynoteEntryText\(entry\) \?\? ''\)/);
  assert.match(source, /onClick=\{\(\) => \{/);
  // Empty list renders the empty hint instead of an invented list.
  assert.match(source, /entries\.length === 0/);
  assert.match(source, /t\('bim\.keynotelib\.empty'\)/);
  // No local copy of the list, no optimistic status write, no local success.
  assert.doesNotMatch(source, /setStatus\s*\(|setEntries\s*\(|setKeynoteLibrary\s*\(/);
  assert.doesNotMatch(source, /shell\.status\s*(\?\.)?[\w.]*\s*=[^=]/);
  assert.doesNotMatch(source, /shell\.status\[[^\]]+\]\s*=[^=]/);
  assert.doesNotMatch(source, /Object\.assign\(shell\.status/);
  // No LIST command is dispatched from the panel; status carries the list.
  assert.doesNotMatch(source, /KEYNOTEKEY LIST/);
  assert.doesNotMatch(source, /keynoteKeyListCommand/);
});

test('the component and model use the eight contracted i18n keys', async () => {
  const source = await readModule('domains/bim/BimKeynoteLibrary.tsx');
  const model = await readModule('domains/bim/keynote-library-model.ts');
  const keys = [
    'bim.keynotelib.title',
    'bim.keynotelib.hint',
    'bim.keynotelib.key',
    'bim.keynotelib.text',
    'bim.keynotelib.add',
    'bim.keynotelib.delete',
    'bim.keynotelib.empty',
    'bim.keynotelib.invalid',
  ];
  const combined = `${source}\n${model}`;
  for (const key of keys) {
    assert.ok(combined.includes(`'${key}'`), `missing i18n key ${key}`);
  }
  for (const key of keys.slice(0, 7)) {
    assert.ok(source.includes(`'${key}'`), `component missing i18n key ${key}`);
  }
  assert.ok(model.includes("'bim.keynotelib.invalid'"));
  assert.match(source, /role="alert"/);
  assert.match(source, /\{t\(error\)\}/);
  assert.match(source, /aria-label=\{t\('bim\.keynotelib\.title'\)\}/);
});

test('the panel has no hard-coded copy, product name, I/O or local list state', async () => {
  const source = await readModule('domains/bim/BimKeynoteLibrary.tsx');
  const model = await readModule('domains/bim/keynote-library-model.ts');
  for (const text of [source, model]) {
    assert.doesNotMatch(text, /[\u4e00-\u9fff]/);
    assert.doesNotMatch(text, /revit|autocad|yacr|solidworks|archicad/i);
    assert.doesNotMatch(text, /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage/);
    assert.doesNotMatch(text, /@tauri-apps/);
  }
  // The model is pure: no imports, no I/O, no store.
  assert.doesNotMatch(model, /from ['"]|require\s*\(/);
  assert.doesNotMatch(model, /readFile|writeFile|node:fs/);
  assert.doesNotMatch(model, /document\.|window\./);
  // The component carries no persisted/local keynote state and no fake success.
  assert.doesNotMatch(source, /readFile|writeFile|node:fs|useEffect/);
  assert.doesNotMatch(source, /useState<[^>]*\[\]>/);
});

test('the keynote library stylesheet stays scoped to the panel root', async () => {
  const css = await readModule('domains/bim/keynote-library.css');
  const stripped = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const selectors = [];
  for (const chunk of stripped.split('}')) {
    const brace = chunk.indexOf('{');
    if (brace < 0) continue;
    const head = chunk.slice(0, brace).trim();
    if (head === '' || head.startsWith('@')) continue;
    for (const part of head.split(',')) selectors.push(part.trim());
  }
  assert.ok(selectors.length > 0);
  for (const selector of selectors) {
    assert.ok(
      selector.startsWith('.bim-keynotelib'),
      `unscoped selector ${selector}`,
    );
  }
  assert.match(stripped, /\.bim-keynotelib__pick/);
  assert.match(stripped, /\.bim-keynotelib__error/);
});
