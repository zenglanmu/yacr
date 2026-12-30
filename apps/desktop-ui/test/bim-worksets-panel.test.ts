// The BIM worksets panel: pure command construction + component source contract.
//
// The host owns workset storage, the configured-workset check and every
// semantic refusal. These tests pin only the lines the panel emits, the name
// gate, the always-clickable sync/reload buttons and the source-level facts a
// UI edit could otherwise break.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  WORKSETS_INVALID_KEY,
  WORKSETS_NAME_MAX_CHARS,
  normalizedWorksetsName,
  worksetsCommand,
  worksetsNameError,
  worksetsReloadCommand,
  worksetsSyncCommand,
} from '../src/domains/bim/worksets-model.ts';
import { readModule } from './helpers.ts';

test('WORKSETS <name> without the assign tick', () => {
  assert.equal(worksetsCommand({ name: 'Architecture', assign: false }), 'WORKSETS Architecture');
  assert.equal(worksetsCommand({ name: 'New Workset', assign: false }), 'WORKSETS New Workset');
  assert.equal(worksetsCommand({ name: '  Architecture  ', assign: false }), 'WORKSETS Architecture');
  assert.equal(worksetsCommand({ name: 'MEP-HVAC', assign: false }), 'WORKSETS MEP-HVAC');
  // Input case is preserved, not normalized to a canonical spelling.
  assert.equal(worksetsCommand({ name: 'mep', assign: false }), 'WORKSETS mep');
  assert.equal(
    worksetsCommand({ name: 'a'.repeat(WORKSETS_NAME_MAX_CHARS), assign: false }),
    `WORKSETS ${'a'.repeat(WORKSETS_NAME_MAX_CHARS)}`,
  );
});

test('WORKSETS <name> ASSIGN with the assign tick', () => {
  assert.equal(worksetsCommand({ name: 'Architecture', assign: true }), 'WORKSETS Architecture ASSIGN');
  assert.equal(worksetsCommand({ name: 'New Workset', assign: true }), 'WORKSETS New Workset ASSIGN');
  assert.equal(worksetsCommand({ name: '  mep  ', assign: true }), 'WORKSETS mep ASSIGN');
});

test('a trailing ASSIGN token is only sent when the assign tick is on', () => {
  // The host parser treats the last whitespace token as the assign flag, so an
  // unticked name ending in ASSIGN would misread the name as an assign request.
  assert.equal(worksetsCommand({ name: 'Team ASSIGN', assign: false }), null);
  assert.equal(worksetsCommand({ name: 'Team assign', assign: false }), null);
  assert.equal(worksetsCommand({ name: 'ASSIGN', assign: false }), null);
  assert.equal(worksetsNameError('Team ASSIGN'), WORKSETS_INVALID_KEY);
  assert.equal(worksetsNameError('Team assign'), WORKSETS_INVALID_KEY);
  // Ticked, the doubled flag keeps the name intact: the host strips exactly one.
  assert.equal(worksetsCommand({ name: 'Team ASSIGN', assign: true }), 'WORKSETS Team ASSIGN ASSIGN');
  assert.equal(worksetsCommand({ name: '  Team assign  ', assign: true }), 'WORKSETS Team assign ASSIGN');
  assert.equal(worksetsNameError('Team ASSIGN', true), null);
  // A merely similar trailing word is an ordinary name.
  assert.equal(worksetsCommand({ name: 'Team ASSIGNED', assign: false }), 'WORKSETS Team ASSIGNED');
  assert.equal(worksetsNameError('Team ASSIGNED'), null);
});

test('invalid workset names yield no command, checked or not', () => {
  const bad = [
    '',
    '   ',
    '\t\n',
    'a'.repeat(WORKSETS_NAME_MAX_CHARS + 1),
    'bad\nname',
    'bad\tname',
    'bad\u0000name',
    'bad\u0001name',
    'bad\u001fname',
    'bad\u007fname',
    'bad\u0080name',
    'bad\u009fname',
  ];
  for (const name of bad) {
    assert.equal(worksetsCommand({ name, assign: false }), null, JSON.stringify(name));
    assert.equal(worksetsCommand({ name, assign: true }), null, JSON.stringify(name));
    assert.equal(normalizedWorksetsName(name), null, JSON.stringify(name));
  }
});

test('name length is counted in characters, inner spaces kept', () => {
  assert.equal(normalizedWorksetsName('  Shared - Level 1  '), 'Shared - Level 1');
  assert.equal(
    normalizedWorksetsName('\u56fe'.repeat(WORKSETS_NAME_MAX_CHARS)),
    '\u56fe'.repeat(WORKSETS_NAME_MAX_CHARS),
  );
  assert.equal(normalizedWorksetsName('\u56fe'.repeat(WORKSETS_NAME_MAX_CHARS + 1)), null);
  assert.equal(normalizedWorksetsName('\u{1F600}'.repeat(WORKSETS_NAME_MAX_CHARS)),
    '\u{1F600}'.repeat(WORKSETS_NAME_MAX_CHARS));
  assert.equal(normalizedWorksetsName('\u{1F600}'.repeat(WORKSETS_NAME_MAX_CHARS + 1)), null);
  assert.equal(WORKSETS_NAME_MAX_CHARS, 64);
});

test('the invalid name key is the panel gate', () => {
  assert.equal(worksetsNameError('Architecture'), null);
  assert.equal(worksetsNameError('  Architecture  '), null);
  assert.equal(worksetsNameError(''), WORKSETS_INVALID_KEY);
  assert.equal(worksetsNameError('   '), WORKSETS_INVALID_KEY);
  assert.equal(worksetsNameError('bad\nname'), WORKSETS_INVALID_KEY);
  assert.equal(worksetsNameError('a'.repeat(WORKSETS_NAME_MAX_CHARS + 1)), WORKSETS_INVALID_KEY);
  assert.equal(WORKSETS_INVALID_KEY, 'bim.worksets.invalid');
});

test('sync and reload are bare, name-independent commands', () => {
  assert.equal(worksetsSyncCommand(), 'SYNC');
  assert.equal(worksetsReloadCommand(), 'RELOADLATEST');
});

test('the panel dispatches all three commands through useShell', async () => {
  const source = await readModule('domains/bim/BimWorksets.tsx');
  assert.match(source, /export function BimWorksetsBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  // Exactly three command dispatches: apply, sync, reload.
  assert.equal((source.match(/shell\.runCommand\(/g) ?? []).length, 3);
  assert.match(source, /shell\.runCommand\(command\)/);
  assert.match(source, /worksetsCommand\(\{\s*name,\s*assign,?\s*\}\)/);
  assert.match(source, /worksetsNameError\(name, assign\)/);
  assert.match(source, /shell\.runCommand\(worksetsSyncCommand\(\)\)/);
  assert.match(source, /shell\.runCommand\(worksetsReloadCommand\(\)\)/);
});

test('the panel has the name field, assign checkbox and three action buttons', async () => {
  const source = await readModule('domains/bim/BimWorksets.tsx');
  assert.match(source, /type="text"/);
  assert.match(source, /value=\{name\}/);
  assert.match(source, /setName\(event\.currentTarget\.value\)/);
  assert.match(source, /type="checkbox"/);
  assert.match(source, /checked=\{assign\}/);
  assert.match(source, /setAssign\(event\.currentTarget\.checked\)/);
  assert.equal((source.match(/<button\b/g) ?? []).length, 3);
});

test('only the apply button is gated on a valid name', async () => {
  const source = await readModule('domains/bim/BimWorksets.tsx');
  assert.match(source, /disabled=\{command === null\}/);
  // Sync and reload stay clickable: the host checks whether a workset exists.
  assert.equal((source.match(/\bdisabled=/g) ?? []).length, 1);
  assert.match(source, /if \(command !== null\) shell\.runCommand\(command\)/);
});

test('the component and model use the seven contracted i18n keys', async () => {
  const source = await readModule('domains/bim/BimWorksets.tsx');
  const model = await readModule('domains/bim/worksets-model.ts');
  const keys = [
    'bim.worksets.hint',
    'bim.worksets.name',
    'bim.worksets.assign',
    'bim.worksets.apply',
    'bim.worksets.sync',
    'bim.worksets.reload',
    'bim.worksets.invalid',
  ];
  const combined = `${source}\n${model}`;
  for (const key of keys) {
    assert.ok(combined.includes(`'${key}'`), `missing i18n key ${key}`);
  }
  for (const key of keys.slice(0, 6)) {
    assert.ok(source.includes(`'${key}'`), `component missing i18n key ${key}`);
  }
  assert.ok(model.includes("'bim.worksets.invalid'"));
  assert.match(source, /role="alert"/);
  assert.match(source, /\{t\(error\)\}/);
});

test('the panel has no hard-coded copy, product name, I/O or local state', async () => {
  const source = await readModule('domains/bim/BimWorksets.tsx');
  const model = await readModule('domains/bim/worksets-model.ts');
  for (const text of [source, model]) {
    assert.doesNotMatch(text, /[\u4e00-\u9fff]/);
    assert.doesNotMatch(text, /revit|autocad|yacr|solidworks|archicad/i);
    assert.doesNotMatch(text, /shell\.status/);
    assert.doesNotMatch(text, /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage/);
    assert.doesNotMatch(text, /@tauri-apps/);
  }
  // The model is pure: no imports, no I/O, no store.
  assert.doesNotMatch(model, /from ['"]|require\s*\(/);
  assert.doesNotMatch(model, /readFile|writeFile|node:fs/);
  // The component carries no persisted/local workset state and no fake success.
  assert.doesNotMatch(source, /readFile|writeFile|node:fs|useEffect/);
});

test('the worksets stylesheet targets the panel root', async () => {
  const css = await readModule('domains/bim/worksets.css');
  assert.match(css, /\.bim-worksets\b/);
});
