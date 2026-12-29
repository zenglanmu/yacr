// The BIM worksets panel: pure command construction + component source
// contract.
//
// The host owns the stored worksets (`tables/worksets.json`) and every semantic
// refusal. These tests pin only the lines the panel emits, the invalid input
// gate and the source-level facts a UI edit could otherwise break.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  WORKSETS_INVALID_KEY,
  WORKSETS_NAME_MAX_CHARS,
  WORKSETS_RELOAD_COMMAND,
  WORKSETS_SYNC_COMMAND,
  normalizedWorksetsName,
  worksetsCommand,
  worksetsInputError,
} from '../src/domains/bim/worksets-model.ts';
import { readModule } from './helpers.ts';

test('the worksets panel emits WORKSETS <name> and WORKSETS <name> ASSIGN', () => {
  assert.equal(worksetsCommand('Main Model', false), 'WORKSETS Main Model');
  assert.equal(worksetsCommand('Main Model', true), 'WORKSETS Main Model ASSIGN');
  assert.equal(worksetsCommand('  Architecture  ', false), 'WORKSETS Architecture');
  assert.equal(worksetsCommand('  Architecture  ', true), 'WORKSETS Architecture ASSIGN');
  assert.equal(
    worksetsCommand('a'.repeat(WORKSETS_NAME_MAX_CHARS), false),
    `WORKSETS ${'a'.repeat(WORKSETS_NAME_MAX_CHARS)}`,
  );
  for (const bad of [
    '',
    '   ',
    '\t\n',
    'bad\nname',
    'bad\u0001name',
    'a'.repeat(WORKSETS_NAME_MAX_CHARS + 1),
  ]) {
    assert.equal(worksetsCommand(bad, false), null, JSON.stringify(bad));
    assert.equal(worksetsCommand(bad, true), null, JSON.stringify(bad));
  }
  assert.equal(WORKSETS_SYNC_COMMAND, 'SYNC');
  assert.equal(WORKSETS_RELOAD_COMMAND, 'RELOADLATEST');
});

test('workset names normalize like the host validation', () => {
  assert.equal(normalizedWorksetsName('  Main Model  '), 'Main Model');
  assert.equal(normalizedWorksetsName('Architecture'), 'Architecture');
  assert.equal(normalizedWorksetsName(''), null);
  assert.equal(normalizedWorksetsName('   '), null);
  assert.equal(normalizedWorksetsName('bad\nname'), null);
  assert.equal(normalizedWorksetsName('a'.repeat(WORKSETS_NAME_MAX_CHARS + 1)), null);
});

test('the invalid message key is the panel gate', () => {
  assert.equal(worksetsInputError('Main Model'), null);
  assert.equal(worksetsInputError('   '), WORKSETS_INVALID_KEY);
  assert.equal(worksetsInputError('bad\nname'), WORKSETS_INVALID_KEY);
  assert.equal(WORKSETS_INVALID_KEY, 'bim.worksets.invalid');
});

test('the panel dispatches through useShell and uses the contracted i18n keys', async () => {
  const source = await readModule('domains/bim/BimWorksets.tsx');
  assert.match(source, /export function BimWorksetsBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  assert.match(source, /shell\.runCommand\(command\)/);
  assert.match(source, /shell\.runCommand\(WORKSETS_SYNC_COMMAND\)/);
  assert.match(source, /shell\.runCommand\(WORKSETS_RELOAD_COMMAND\)/);
  for (const key of [
    'bim.worksets.hint',
    'bim.worksets.name',
    'bim.worksets.assign',
    'bim.worksets.apply',
    'bim.worksets.sync',
    'bim.worksets.reload',
  ]) {
    assert.match(source, new RegExp(key.replace(/\./g, '\\.')));
  }
  // The component carries no hard-coded copy and no invented stored value.
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(source, /shell\.status/);
  const model = await readModule('domains/bim/worksets-model.ts');
  assert.doesNotMatch(model, /from ['"]/);
  assert.doesNotMatch(model, /invoke\(|fetch\(/);
  assert.doesNotMatch(model, /[\u4e00-\u9fff]/);
  const css = await readModule('domains/bim/worksets.css');
  assert.match(css, /\.bim-worksets\b/);
});
