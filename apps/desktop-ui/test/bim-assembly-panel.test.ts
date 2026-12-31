// The BIM assembly tools panel: pure command construction (create, delete,
// create view and inline rename) + component source contract + CSS scoping +
// tray/fixture wiring.
//
// The host owns the current selection, assembly semantics and every refusal.
// These tests pin only the line the panel emits, the invalid-input gate, the
// source-level facts a UI edit could otherwise break and the wiring tables.
// The i18n catalog keys are registered separately, so this suite never asserts
// catalog key counts or catalog contents.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import {
  ASSEMBLY_DELETE_KEY,
  ASSEMBLY_EMPTY_KEY,
  ASSEMBLY_INVALID_KEY,
  ASSEMBLY_MEMBERS_KEY,
  ASSEMBLY_NAME_MAX_CHARS,
  ASSEMBLY_RENAME_APPLY_KEY,
  ASSEMBLY_RENAME_CANCEL_KEY,
  ASSEMBLY_RENAME_KEY,
  ASSEMBLY_VIEW_KEY,
  assemblyCommand,
  assemblyDeleteCommand,
  assemblyInputError,
  assemblyMembersText,
  assemblyRenameCommand,
  assemblyRenameInputError,
  assemblyRowKey,
  assemblyRows,
  assemblyViewCommand,
  normalizedAssemblyName,
  quoteAssemblyRenameField,
} from '../src/domains/bim/assembly-tools-model.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import { readModule } from './helpers.ts';

const FIXTURE = new URL('./fixtures/revit-2024-bim.json', import.meta.url);

test('the assembly panel emits ASSEMBLY <name...> with the trimmed name unquoted', () => {
  assert.equal(assemblyCommand('Assembly 1'), 'ASSEMBLY Assembly 1');
  assert.equal(assemblyCommand('Curtain Wall Assembly'), 'ASSEMBLY Curtain Wall Assembly');
  assert.equal(assemblyCommand('  Assembly 1  '), 'ASSEMBLY Assembly 1');
  assert.equal(assemblyCommand('As-Built'), 'ASSEMBLY As-Built');
  assert.equal(assemblyCommand('图元 装配'), 'ASSEMBLY 图元 装配');
  assert.equal(
    assemblyCommand('a'.repeat(ASSEMBLY_NAME_MAX_CHARS)),
    `ASSEMBLY ${'a'.repeat(ASSEMBLY_NAME_MAX_CHARS)}`,
  );
  // The line never introduces quotes around a name with spaces, and inner
  // whitespace runs collapse to the single-space token join the host parser
  // applies to the typed argument.
  assert.doesNotMatch(assemblyCommand('A  B'), /["']/);
  assert.equal(assemblyCommand('A  B'), 'ASSEMBLY A B');
});

test('assembly names normalize to 1..=64 characters and reject blanks/overlong text', () => {
  assert.equal(normalizedAssemblyName('  Existing  '), 'Existing');
  assert.equal(normalizedAssemblyName('New Assembly'), 'New Assembly');
  assert.equal(normalizedAssemblyName('  Me  You  '), 'Me You');
  assert.equal(normalizedAssemblyName('A  B'), 'A B');
  // The host collapses before its 64-code-point check, so a long raw name
  // that collapses to 64 is accepted while 65 collapsed characters are not.
  assert.equal(
    normalizedAssemblyName(`${'a'.repeat(31)}${' '.repeat(10)}${'b'.repeat(32)}`),
    `${'a'.repeat(31)} ${'b'.repeat(32)}`,
  );
  assert.equal(normalizedAssemblyName(`${'a'.repeat(32)} ${'b'.repeat(32)}`), null);
  assert.equal(normalizedAssemblyName(''), null);
  assert.equal(normalizedAssemblyName('   '), null);
  assert.equal(normalizedAssemblyName('\t\n'), null);
  assert.equal(normalizedAssemblyName('a'.repeat(ASSEMBLY_NAME_MAX_CHARS)), 'a'.repeat(ASSEMBLY_NAME_MAX_CHARS));
  assert.equal(normalizedAssemblyName('a'.repeat(ASSEMBLY_NAME_MAX_CHARS + 1)), null);
  // Length counts characters (code points), not UTF-16 code units.
  assert.equal(
    normalizedAssemblyName('\u56fe'.repeat(ASSEMBLY_NAME_MAX_CHARS)),
    '\u56fe'.repeat(ASSEMBLY_NAME_MAX_CHARS),
  );
  assert.equal(normalizedAssemblyName('\u56fe'.repeat(ASSEMBLY_NAME_MAX_CHARS + 1)), null);
  assert.equal(
    normalizedAssemblyName('\u{1F600}'.repeat(ASSEMBLY_NAME_MAX_CHARS)),
    '\u{1F600}'.repeat(ASSEMBLY_NAME_MAX_CHARS),
  );
  assert.equal(normalizedAssemblyName('\u{1F600}'.repeat(ASSEMBLY_NAME_MAX_CHARS + 1)), null);
});

test('assembly names reject every control character range', () => {
  const bad = [
    'bad\nname',
    'bad\tname',
    'bad\rname',
    'bad\u0000name',
    'bad\u0001name',
    'bad\u001fname',
    'bad\u007fname',
    'bad\u0080name',
    'bad\u0085name',
    'bad\u009fname',
  ];
  for (const name of bad) {
    assert.equal(normalizedAssemblyName(name), null, JSON.stringify(name));
    assert.equal(assemblyCommand(name), null, JSON.stringify(name));
    assert.equal(assemblyInputError(name), ASSEMBLY_INVALID_KEY, JSON.stringify(name));
  }
  // Empty and overlong names refuse the same way.
  for (const name of ['', '   ', '\t\n', 'a'.repeat(ASSEMBLY_NAME_MAX_CHARS + 1)]) {
    assert.equal(assemblyCommand(name), null, JSON.stringify(name));
    assert.equal(assemblyInputError(name), ASSEMBLY_INVALID_KEY, JSON.stringify(name));
  }
});

test('the invalid message key is the panel gate', () => {
  assert.equal(assemblyInputError('Assembly 1'), null);
  assert.equal(assemblyInputError('  Assembly 1  '), null);
  assert.equal(assemblyInputError('a'.repeat(ASSEMBLY_NAME_MAX_CHARS)), null);
  assert.equal(assemblyInputError(''), ASSEMBLY_INVALID_KEY);
  assert.equal(assemblyInputError('   '), ASSEMBLY_INVALID_KEY);
  assert.equal(assemblyInputError('bad\nname'), ASSEMBLY_INVALID_KEY);
  assert.equal(ASSEMBLY_INVALID_KEY, 'bim.assembly.invalid');
  assert.equal(ASSEMBLY_NAME_MAX_CHARS, 64);
});

test('assembly delete emits ASSEMBLYDELETE <name...> with the trimmed name unquoted', () => {
  assert.equal(assemblyDeleteCommand('Assembly 1'), 'ASSEMBLYDELETE Assembly 1');
  assert.equal(assemblyDeleteCommand('Curtain Wall Assembly'), 'ASSEMBLYDELETE Curtain Wall Assembly');
  assert.equal(assemblyDeleteCommand('  Assembly 1  '), 'ASSEMBLYDELETE Assembly 1');
  assert.equal(assemblyDeleteCommand('As-Built'), 'ASSEMBLYDELETE As-Built');
  assert.equal(assemblyDeleteCommand('Figure Assembly'), 'ASSEMBLYDELETE Figure Assembly');
  assert.equal(
    assemblyDeleteCommand('a'.repeat(ASSEMBLY_NAME_MAX_CHARS)),
    `ASSEMBLYDELETE ${'a'.repeat(ASSEMBLY_NAME_MAX_CHARS)}`,
  );
  // The whole trailing name is the argument and is never quoted. A stored
  // name whose inner whitespace would be collapsed by the host parser is not
  // addressable by ASSEMBLYDELETE and must not be rewritten into another
  // assembly's name (for example deleting "A  B" must not target "A B").
  assert.equal(assemblyDeleteCommand('A B'), 'ASSEMBLYDELETE A B');
  assert.equal(assemblyDeleteCommand('A  B'), null);
  assert.equal(assemblyDeleteCommand('A\tB'), null);
});

test('assembly delete rejects blanks, overlong names and every control range', () => {
  for (const name of [
    '',
    '   ',
    '\t\n',
    'a'.repeat(ASSEMBLY_NAME_MAX_CHARS + 1),
    'bad\nname',
    'bad\tname',
    'bad\rname',
    'bad\u0000name',
    'bad\u001fname',
    'bad\u007fname',
    'bad\u0085name',
    'bad\u009fname',
  ]) {
    assert.equal(assemblyDeleteCommand(name), null, JSON.stringify(name));
  }
});

test('assembly view emits ASSEMBLYVIEW <name...> with the stored name unquoted', () => {
  assert.equal(assemblyViewCommand('Assembly 1'), 'ASSEMBLYVIEW Assembly 1');
  assert.equal(assemblyViewCommand('Tower A'), 'ASSEMBLYVIEW Tower A');
  assert.equal(assemblyViewCommand('Curtain Wall Assembly'), 'ASSEMBLYVIEW Curtain Wall Assembly');
  assert.equal(assemblyViewCommand('  Assembly 1  '), 'ASSEMBLYVIEW Assembly 1');
  assert.equal(assemblyViewCommand('As-Built'), 'ASSEMBLYVIEW As-Built');
  assert.equal(
    assemblyViewCommand('a'.repeat(ASSEMBLY_NAME_MAX_CHARS)),
    `ASSEMBLYVIEW ${'a'.repeat(ASSEMBLY_NAME_MAX_CHARS)}`,
  );
  // The stored name is passed verbatim: no quotes are added and inner spacing
  // is not collapsed (host-created assemblies are already single-spaced; the
  // host's rest-join parser owns the name match).
  assert.equal(assemblyViewCommand('A  B'), 'ASSEMBLYVIEW A  B');
  assert.equal(assemblyViewCommand('A"B'), 'ASSEMBLYVIEW A"B');
  assert.doesNotMatch(assemblyViewCommand('Tower A'), /["']/);
  assert.equal(ASSEMBLY_VIEW_KEY, 'bim.assembly.view');
});

test('assembly view rejects blanks, overlong names and every control range', () => {
  for (const name of [
    '',
    '   ',
    '\t\n',
    'a'.repeat(ASSEMBLY_NAME_MAX_CHARS + 1),
    'bad\nname',
    'bad\tname',
    'bad\rname',
    'bad\u0000name',
    'bad\u001fname',
    'bad\u007fname',
    'bad\u0085name',
    'bad\u009fname',
  ]) {
    assert.equal(assemblyViewCommand(name), null, JSON.stringify(name));
  }
});

test('assembly rename quoting keeps bare tokens and escapes only quoted fields', () => {
  assert.equal(quoteAssemblyRenameField('Plain'), 'Plain');
  assert.equal(quoteAssemblyRenameField('图元装配'), '图元装配');
  assert.equal(quoteAssemblyRenameField('Assembly 1'), '"Assembly 1"');
  assert.equal(quoteAssemblyRenameField('图元 装配'), '"图元 装配"');
  assert.equal(quoteAssemblyRenameField('A"B'), '"A\\"B"');
  assert.equal(quoteAssemblyRenameField('A\\B'), '"A\\\\B"');
  assert.equal(quoteAssemblyRenameField('  padded  '), '"  padded  "');
  assert.equal(quoteAssemblyRenameField('a'.repeat(ASSEMBLY_NAME_MAX_CHARS)), 'a'.repeat(ASSEMBLY_NAME_MAX_CHARS));
  assert.equal(quoteAssemblyRenameField(''), '""');
  assert.equal(quoteAssemblyRenameField('tab\tname'), '"tab\tname"');
});

test('assembly rename emits ASSEMBLYRENAME <old> <new> with exact field quoting', () => {
  assert.equal(
    assemblyRenameCommand('Assembly 1', 'Assembly 2'),
    'ASSEMBLYRENAME "Assembly 1" "Assembly 2"',
  );
  assert.equal(assemblyRenameCommand('Plain', 'Renamed'), 'ASSEMBLYRENAME Plain Renamed');
  assert.equal(assemblyRenameCommand('  Old  ', '  New  '), 'ASSEMBLYRENAME Old New');
  assert.equal(
    assemblyRenameCommand('图元 装配', '图元 装配 2'),
    'ASSEMBLYRENAME "图元 装配" "图元 装配 2"',
  );
  assert.equal(
    assemblyRenameCommand('图元装配', '图元装配2'),
    'ASSEMBLYRENAME 图元装配 图元装配2',
  );
  assert.equal(
    assemblyRenameCommand('A"B', 'C:\\D'),
    'ASSEMBLYRENAME "A\\"B" "C:\\\\D"',
  );
  assert.equal(
    assemblyRenameCommand('a'.repeat(ASSEMBLY_NAME_MAX_CHARS), 'b'.repeat(ASSEMBLY_NAME_MAX_CHARS)),
    `ASSEMBLYRENAME ${'a'.repeat(ASSEMBLY_NAME_MAX_CHARS)} ${'b'.repeat(ASSEMBLY_NAME_MAX_CHARS)}`,
  );
  const longSpaced = `${'a'.repeat(31)} ${'b'.repeat(32)}`;
  assert.equal(
    assemblyRenameCommand(longSpaced, 'Short'),
    `ASSEMBLYRENAME "${longSpaced}" Short`,
  );
  // The quoted rename grammar preserves inner whitespace verbatim (unlike the
  // ASSEMBLY/ASSEMBLYDELETE token join), and the panel emits it unchanged.
  assert.equal(
    assemblyRenameCommand('A  B', 'New  Name'),
    'ASSEMBLYRENAME "A  B" "New  Name"',
  );

  assert.equal(ASSEMBLY_RENAME_KEY, 'bim.assembly.rename');
  assert.equal(ASSEMBLY_RENAME_APPLY_KEY, 'bim.assembly.rename_apply');
  // The cancel button reuses the shared tool.cancel key.
  assert.equal(ASSEMBLY_RENAME_CANCEL_KEY, 'tool.cancel');
});

test('assembly rename rejects blanks, overlong names, controls and unchanged names', () => {
  const cases = [
    ['', 'New'],
    ['   ', 'New'],
    ['Old', ''],
    ['Old', '   '],
    ['Old', 'bad\nname'],
    ['Old', 'bad\tname'],
    ['Old', 'bad\rname'],
    ['Old', 'bad\u0000name'],
    ['Old', 'bad\u001fname'],
    ['Old', 'bad\u007fname'],
    ['Old', 'bad\u0085name'],
    ['Old', 'bad\u009fname'],
    ['Old', 'a'.repeat(ASSEMBLY_NAME_MAX_CHARS + 1)],
    ['a'.repeat(ASSEMBLY_NAME_MAX_CHARS + 1), 'New'],
    ['Old', 'Old'],
    ['  Old  ', 'Old'],
    ['bad\nname', 'New'],
    ['图'.repeat(ASSEMBLY_NAME_MAX_CHARS + 1), 'New'],
  ];
  for (const [oldName, newName] of cases) {
    const label = `${JSON.stringify(oldName)} -> ${JSON.stringify(newName)}`;
    assert.equal(assemblyRenameCommand(oldName, newName), null, label);
    assert.equal(assemblyRenameInputError(oldName, newName), ASSEMBLY_INVALID_KEY, label);
  }
  assert.equal(assemblyRenameInputError('Old', 'New'), null);
  assert.equal(assemblyRenameInputError('  Old  ', '  New  '), null);
  assert.equal(
    assemblyRenameInputError('图'.repeat(ASSEMBLY_NAME_MAX_CHARS), 'New'),
    null,
  );
});

test('assembly rows keep valid host entries in order and drop unusable ones', () => {
  assert.equal(ASSEMBLY_DELETE_KEY, 'bim.assembly.delete');
  assert.equal(ASSEMBLY_EMPTY_KEY, 'bim.assembly.empty');
  assert.equal(ASSEMBLY_MEMBERS_KEY, 'bim.assembly.members');

  for (const raw of [undefined, null, 'assemblies', 42, {}, { length: 1 }]) {
    assert.deepEqual(assemblyRows(raw), [], JSON.stringify(raw));
  }
  const host = [
    { name: 'Second Assembly', memberCount: 3 },
    null,
    'not an object',
    42,
    [],
    { name: '', memberCount: 4 },
    { name: '   ', memberCount: 5 },
    { name: 'bad\nname', memberCount: 6 },
    { name: 'x'.repeat(ASSEMBLY_NAME_MAX_CHARS + 1), memberCount: 7 },
    { name: 12, memberCount: 8 },
    { memberCount: 9 },
    { name: '  Trimmed Name  ', memberCount: 2 },
    { name: 'First Assembly' },
    { name: 'Unsafe Count', memberCount: -1 },
    { name: 'Fractional Count', memberCount: 1.5 },
    { name: 'String Count', memberCount: '3' },
    { name: 'NaN Count', memberCount: Number.NaN },
    { name: 'Infinite Count', memberCount: Number.POSITIVE_INFINITY },
    { name: 'Zero Count', memberCount: 0 },
    { name: 'Huge Count', memberCount: Number.MAX_SAFE_INTEGER + 1 },
    { name: 'Inner  Space', memberCount: 1 },
  ];
  const snapshot = JSON.stringify(host);
  assert.deepEqual(assemblyRows(host), [
    { name: 'Second Assembly', memberCount: 3 },
    { name: 'Trimmed Name', memberCount: 2 },
    { name: 'First Assembly', memberCount: 0 },
    { name: 'Unsafe Count', memberCount: 0 },
    { name: 'Fractional Count', memberCount: 0 },
    { name: 'String Count', memberCount: 0 },
    { name: 'NaN Count', memberCount: 0 },
    { name: 'Infinite Count', memberCount: 0 },
    { name: 'Zero Count', memberCount: 0 },
    { name: 'Huge Count', memberCount: 0 },
    { name: 'Inner  Space', memberCount: 1 },
  ]);
  // The host's array is read-only input: rows never mutate it.
  assert.equal(JSON.stringify(host), snapshot);
});

test('assembly row keys are name-derived and stay unique for duplicate names', () => {
  const rows = [
    { name: 'Tower', memberCount: 1 },
    { name: 'Tower', memberCount: 2 },
    { name: '1:Tower', memberCount: 0 },
  ];
  assert.equal(assemblyRowKey(rows, 0), '0:Tower');
  assert.equal(assemblyRowKey(rows, 1), '1:Tower');
  assert.equal(assemblyRowKey(rows, 2), '0:1:Tower');
  assert.notEqual(assemblyRowKey(rows, 0), assemblyRowKey(rows, 2));
  // Removing an unrelated earlier row leaves the remaining key unchanged
  // (a bare array index key would have shifted).
  const afterDelete = [rows[0], rows[2]];
  assert.equal(assemblyRowKey(afterDelete, 1), '0:1:Tower');
  assert.equal(assemblyRowKey([], 0), '');
});

test('assembly member labels return the key and a sanitized count only', () => {
  assert.deepEqual(assemblyMembersText(4), { key: 'bim.assembly.members', count: 4 });
  assert.deepEqual(assemblyMembersText(0), { key: 'bim.assembly.members', count: 0 });
  assert.deepEqual(assemblyMembersText(-2), { key: 'bim.assembly.members', count: 0 });
  assert.deepEqual(assemblyMembersText(2.5), { key: 'bim.assembly.members', count: 0 });
  assert.deepEqual(assemblyMembersText(undefined), { key: 'bim.assembly.members', count: 0 });
  assert.deepEqual(assemblyMembersText('7'), { key: 'bim.assembly.members', count: 0 });
});

test('the panel dispatches through useShell and uses the contracted i18n keys', async () => {
  const source = await readModule('domains/bim/BimAssemblyTools.tsx');
  assert.match(source, /export function BimAssemblyToolsBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  assert.match(source, /shell\.runCommand\(command\)/);
  for (const key of [
    'bim.assembly.hint',
    'bim.assembly.name',
    'bim.assembly.create',
    'bim.assembly.delete',
    'bim.assembly.view',
    'bim.assembly.rename',
    'bim.assembly.rename_apply',
    'bim.assembly.empty',
    'bim.assembly.members',
    'tool.cancel',
  ]) {
    assert.ok(source.includes(`'${key}'`), `missing i18n key ${key}`);
  }
  const model = await readModule('domains/bim/assembly-tools-model.ts');
  assert.ok(model.includes("'bim.assembly.invalid'"), 'missing i18n key bim.assembly.invalid');
  // The model is pure: no imports, no I/O, no store.
  assert.doesNotMatch(model, /from ['"]|require\s*\(/);
  assert.doesNotMatch(model, /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage/);
  assert.doesNotMatch(model, /readFile|writeFile|node:fs/);
});

test('the panel renders the name input, create button, disabled gate and invalid alert', async () => {
  const source = await readModule('domains/bim/BimAssemblyTools.tsx');
  assert.match(source, /className="bim-assembly"/);
  assert.match(source, /className="bim-schedule__input bim-assembly__name"/);
  assert.match(source, /<input[\s\S]*?type="text"/);
  assert.match(source, /value=\{name\}/);
  assert.match(source, /aria-label=\{t\('bim\.assembly\.name'\)\}/);
  assert.match(source, /setName\(event\.currentTarget\.value\)/);
  assert.match(source, /className="concept-panel__action bim-assembly__create"/);
  assert.match(source, /disabled=\{command === null\}/);
  assert.match(source, /role="alert"/);
  assert.match(source, /t\(error\)/);
  // Create plus the per-row rename/view/delete and apply/cancel buttons.
  assert.equal((source.match(/<button\b/g) ?? []).length, 6);
  assert.match(source, /if \(command !== null\) shell\.runCommand\(command\)/);
});

test('each assembly row creates a named view through ASSEMBLYVIEW and shell.runCommand', async () => {
  const source = await readModule('domains/bim/BimAssemblyTools.tsx');
  assert.match(source, /import \{[\s\S]*?assemblyViewCommand[\s\S]*?\} from '\.\/assembly-tools-model\.ts'/);
  // The row builder emits `ASSEMBLYVIEW <stored name>` verbatim.
  assert.match(source, /const viewCommand = assemblyViewCommand\(row\.name\)/);
  assert.match(source, /className="bim-assembly__view"/);
  assert.match(source, /title=\{t\('bim\.assembly\.view'\)\}/);
  assert.match(source, /aria-label=\{t\('bim\.assembly\.view'\)\}/);
  assert.match(source, /disabled=\{viewCommand === null\}/);
  assert.match(source, /if \(viewCommand !== null\) shell\.runCommand\(viewCommand\)/);
  assert.doesNotMatch(source, /runCommand\(`ASSEMBLYVIEW/);
  // No optimistic view paint, no new status/read channel, no local state.
  assert.doesNotMatch(source, /setView|setViews|setViewRows|\bviews\b/);
  assert.doesNotMatch(source, /shell\.status\?\.views|shell\.status\.views/);
  assert.doesNotMatch(source, /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage/);
});

test('each assembly row renames inline through ASSEMBLYRENAME and shell.runCommand', async () => {
  const source = await readModule('domains/bim/BimAssemblyTools.tsx');
  assert.match(source, /import \{[\s\S]*?assemblyRenameCommand[\s\S]*?\} from '\.\/assembly-tools-model\.ts'/);
  assert.match(source, /import \{[\s\S]*?assemblyRenameInputError[\s\S]*?\} from '\.\/assembly-tools-model\.ts'/);
  // One inline editor at a time, keyed by the stable host row key.
  assert.match(source, /const \[renameTarget, setRenameTarget\] = useState<string \| null>\(null\)/);
  assert.match(source, /const \[renameDraft, setRenameDraft\] = useState\(''\)/);
  assert.match(source, /const rowKey = assemblyRowKey\(rows, index\)/);
  assert.match(source, /const editing = renameTarget === rowKey/);
  assert.match(source, /const renameCommand = assemblyRenameCommand\(row\.name, renameDraft\)/);
  assert.match(source, /const renameError = assemblyRenameInputError\(row\.name, renameDraft\)/);
  // The row rename button prefills the draft with the current host name.
  assert.match(source, /className="bim-assembly__rename"/);
  assert.match(source, /title=\{t\('bim\.assembly\.rename'\)\}/);
  assert.match(source, /aria-label=\{t\('bim\.assembly\.rename'\)\}/);
  assert.match(source, /setRenameTarget\(rowKey\)/);
  assert.match(source, /setRenameDraft\(row\.name\)/);
  // Editor input, guarded apply dispatch, cancel restore and Enter/Escape.
  assert.match(source, /className="bim-assembly__rename-input"/);
  assert.match(source, /type="text"[\s\S]*?value=\{renameDraft\}/);
  assert.match(source, /autoFocus/);
  assert.match(source, /onChange=\{event => setRenameDraft\(event\.currentTarget\.value\)\}/);
  assert.match(source, /className="bim-assembly__rename-apply"/);
  assert.match(source, /disabled=\{renameCommand === null\}/);
  assert.match(source, /shell\.runCommand\(renameCommand\)/);
  assert.match(source, /className="bim-assembly__rename-cancel"/);
  assert.match(source, /onClick=\{cancelRename\}/);
  assert.match(source, /setRenameTarget\(null\)/);
  assert.match(source, /event\.key === 'Enter'/);
  assert.match(source, /event\.key === 'Escape'/);
  // Invalid text shows the shared alert (unchanged stays quiet); no optimistic name paint.
  assert.match(source, /className="concept-panel__hint bim-assembly__rename-error" role="alert">\{t\(renameError\)\}/);
  assert.doesNotMatch(source, />\{renameDraft\}</);
  // Normal rows still render name, members, rename and delete; create stays.
  assert.match(source, /<span className="bim-assembly__name" title=\{row\.name\}>\{row\.name\}<\/span>/);
  assert.match(source, /const deleteCommand = assemblyDeleteCommand\(row\.name\)/);
  assert.match(source, /className="bim-assembly__delete"/);
  assert.match(source, /if \(deleteCommand !== null\) shell\.runCommand\(deleteCommand\)/);
  assert.match(source, /className="concept-panel__action bim-assembly__create"/);
  // No local status writes, optimistic row/name state or I/O.
  assert.doesNotMatch(source, /setRows|setAssemblies|setSelection/);
  assert.doesNotMatch(source, /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage/);
});

test('the panel lists shell.status.assemblies rows and deletes through shell.runCommand', async () => {
  const source = await readModule('domains/bim/BimAssemblyTools.tsx');
  assert.match(source, /import \{[\s\S]*?assemblyDeleteCommand[\s\S]*?\} from '\.\/assembly-tools-model\.ts'/);
  assert.match(source, /import \{[\s\S]*?assemblyRows[\s\S]*?\} from '\.\/assembly-tools-model\.ts'/);
  assert.match(source, /const rows = assemblyRows\(shell\.status\?\.assemblies\)/);
  // Empty and invalid/missing status shows the empty copy, not a crash.
  assert.match(source, /rows\.length === 0/);
  assert.match(source, /<p className="concept-panel__hint bim-assembly__empty">\{t\('bim\.assembly\.empty'\)\}<\/p>/);
  // Each host row renders its name, member count and delete action.
  assert.match(source, /<ul className="bim-assembly__list">/);
  assert.match(source, /rows\.map\(\(row, index\) =>/);
  assert.match(source, /<li className="bim-assembly__item" key=\{rowKey\}>/);
  assert.match(source, /<span className="bim-assembly__name" title=\{row\.name\}>\{row\.name\}<\/span>/);
  assert.match(source, /<span className="bim-assembly__members">/);
  assert.match(source, /t\('bim\.assembly\.members', \{ count: row\.memberCount \}\)/);
  assert.match(source, /const deleteCommand = assemblyDeleteCommand\(row\.name\)/);
  assert.match(source, /className="bim-assembly__delete"/);
  assert.match(source, /disabled=\{deleteCommand === null\}/);
  assert.match(source, /if \(deleteCommand !== null\) shell\.runCommand\(deleteCommand\)/);
  assert.match(source, /t\('bim\.assembly\.delete'\)/);
  // The create flow stays intact beside the list.
  assert.match(source, /const command = assemblyCommand\(name\)/);
  assert.match(source, /className="concept-panel__action bim-assembly__create"/);
  assert.match(source, /disabled=\{command === null\}/);
  // No local status writes, optimistic removal or I/O.
  assert.doesNotMatch(source, /setRows|setAssemblies|setAssembly|setSelection/);
  assert.doesNotMatch(source, /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage/);
  assert.doesNotMatch(source, /readFile|writeFile|node:fs/);
});

test('the panel and model carry no hard-coded copy, product name, I/O or status writes', async () => {
  const source = await readModule('domains/bim/BimAssemblyTools.tsx');
  const model = await readModule('domains/bim/assembly-tools-model.ts');
  for (const text of [source, model]) {
    assert.doesNotMatch(text, /[\u4e00-\u9fff]/);
    assert.doesNotMatch(text, /revit|autocad|autodesk|yacr|solidworks|archicad/i);
    assert.doesNotMatch(text, /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage/);
    assert.doesNotMatch(text, /@tauri-apps/);
    assert.doesNotMatch(text, /shell\.status\s*(\?\.)?[\w.]*\s*=[^=]/);
    assert.doesNotMatch(text, /shell\.status\[[^\]]+\]\s*=[^=]/);
    assert.doesNotMatch(text, /Object\.assign\(shell\.status/);
    assert.doesNotMatch(text, /setStatus\s*\(/);
  }
  assert.doesNotMatch(source, /readFile|writeFile|node:fs/);
  // No optimistic paint: the dispatch is the last statement of the click.
  assert.doesNotMatch(source, /runCommand\(command\);\s*set/);
  // The host owns selection creation; the panel never writes an assembly locally.
  assert.doesNotMatch(source, /setAssembly|setSelection/);
});

test('the assembly stylesheet stays scoped to the panel root', async () => {
  const css = await readModule('domains/bim/assembly-tools.css');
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
    assert.ok(selector.startsWith('.bim-assembly'), `unscoped selector ${selector}`);
  }
  assert.match(stripped, /\.bim-assembly__name\b/);
  assert.match(stripped, /\.bim-assembly__fields\b/);
  for (const block of ['list', 'item', 'name', 'members', 'delete', 'view', 'empty']) {
    assert.match(stripped, new RegExp(`\\.bim-assembly__${block}\\b`), `missing .bim-assembly__${block}`);
  }
  for (const block of ['rename', 'rename-editor', 'rename-input', 'rename-apply', 'rename-cancel', 'rename-error']) {
    assert.match(stripped, new RegExp(`\\.bim-assembly__${block}\\b`), `missing .bim-assembly__${block}`);
  }
  // The delete target stays at least 22px in both directions.
  const deleteRule = /\.bim-assembly__delete\s*\{([\s\S]*?)\}/.exec(stripped);
  assert.ok(deleteRule, 'missing .bim-assembly__delete block');
  assert.match(deleteRule[1], /min-width:\s*(?:2[2-9]|[3-9]\d)px/);
  assert.match(deleteRule[1], /min-height:\s*(?:2[2-9]|[3-9]\d)px/);
  // The create-view target also stays at least 22px in both directions and
  // wraps inside a narrow tray instead of overflowing.
  const viewRule = /\.bim-assembly__view\s*\{([\s\S]*?)\}/.exec(stripped);
  assert.ok(viewRule, 'missing .bim-assembly__view block');
  assert.match(viewRule[1], /min-width:\s*(?:2[2-9]|[3-9]\d)px/);
  assert.match(viewRule[1], /min-height:\s*(?:2[2-9]|[3-9]\d)px/);
  assert.match(viewRule[1], /max-width:\s*100%/);
  assert.match(viewRule[1], /overflow-wrap:\s*anywhere/);
  // Rename buttons and the input also stay at least 22px, and the editor wraps.
  const renameButtons = /\.bim-assembly__rename,\s*\.bim-assembly__rename-apply,\s*\.bim-assembly__rename-cancel\s*\{([\s\S]*?)\}/.exec(stripped);
  assert.ok(renameButtons, 'missing rename button block');
  assert.match(renameButtons[1], /min-width:\s*(?:2[2-9]|[3-9]\d)px/);
  assert.match(renameButtons[1], /min-height:\s*(?:2[2-9]|[3-9]\d)px/);
  const renameInput = /\.bim-assembly__rename-input\s*\{([\s\S]*?)\}/.exec(stripped);
  assert.ok(renameInput, 'missing .bim-assembly__rename-input block');
  assert.match(renameInput[1], /min-width:\s*0/);
  assert.match(renameInput[1], /min-height:\s*(?:2[2-9]|[3-9]\d)px/);
  const renameEditor = /\.bim-assembly__rename-editor\s*\{([\s\S]*?)\}/.exec(stripped);
  assert.ok(renameEditor, 'missing .bim-assembly__rename-editor block');
  assert.match(renameEditor[1], /flex-wrap:\s*wrap/);
});

test('the BIM tray registers assembly and the fixture follows it', async () => {
  const matches = BIM_TRAY.filter(panel => panel.id === 'bim.assembly');
  assert.equal(matches.length, 1, 'bim.assembly appears once in BIM_TRAY');
  const panel = matches[0];
  assert.equal(panel.kind, 'bimAssembly');
  assert.equal(panel.titleKey, 'bim.assembly.title');
  assert.equal(panel.pendingKey, undefined);
  const ids = BIM_TRAY.map(entry => entry.id);
  assert.ok(ids.indexOf('bim.families') < ids.indexOf('bim.assembly'), 'assembly follows families');
  assert.ok(ids.indexOf('bim.assembly') < ids.indexOf('bim.phasing'), 'assembly precedes phasing');

  const fixture = JSON.parse(await readFile(FIXTURE, 'utf8'));
  assert.deepEqual(fixture.tray, ids, 'fixture tray follows BIM_TRAY');
  assert.deepEqual(fixture.pendingTools, [], 'fixture pendingTools stays empty');
});

test('the tray kind, registry and body dispatcher accept bimAssembly', async () => {
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.ok(body.includes("import { BimAssemblyToolsBody } from '../bim/BimAssemblyTools.tsx';"));
  assert.ok(body.includes("case 'bimAssembly': return <BimAssemblyToolsBody />;"));
  const slots = await readModule('domains/ui/slots.ts');
  assert.ok(slots.includes("'bimAssembly'"), 'TrayPanelKind includes bimAssembly');
  const registry = await readModule('domains/ui/registry.ts');
  assert.ok(registry.includes("'bimAssembly'"), 'registry accepts bimAssembly');
});
