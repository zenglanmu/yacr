// The BIM phasing panel: pure command construction + component source contract.
//
// The host owns the stored setting (`tables/phases.json`) and every semantic
// refusal. These tests pin only the line the panel emits, the invalid input
// gate and the source-level facts a UI edit could otherwise break.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  PHASING_INVALID_KEY,
  PHASING_NAME_MAX_CHARS,
  normalizedPhasingName,
  phasingCommand,
  phasingInputError,
} from '../src/domains/bim/phasing-model.ts';
import { readModule } from './helpers.ts';

test('the phasing panel emits PHASING <name>', () => {
  assert.equal(phasingCommand('Existing'), 'PHASING Existing');
  assert.equal(phasingCommand('New Construction'), 'PHASING New Construction');
  assert.equal(phasingCommand('  Existing  '), 'PHASING Existing');
  assert.equal(phasingCommand('As-Built'), 'PHASING As-Built');
  assert.equal(phasingCommand('a'.repeat(PHASING_NAME_MAX_CHARS)), `PHASING ${'a'.repeat(PHASING_NAME_MAX_CHARS)}`);
  for (const bad of [
    '', '   ', '\t\n', 'a'.repeat(PHASING_NAME_MAX_CHARS + 1), 'bad\nname', 'bad\u0001name',
    'bad\u007fname', 'bad\u0080name', 'bad\u009fname',
  ]) {
    assert.equal(phasingCommand(bad), null, JSON.stringify(bad));
  }
});

test('phase names normalize like the host validation', () => {
  assert.equal(normalizedPhasingName('  Existing  '), 'Existing');
  assert.equal(normalizedPhasingName('New Construction'), 'New Construction');
  assert.equal(normalizedPhasingName(''), null);
  assert.equal(normalizedPhasingName('   '), null);
  assert.equal(normalizedPhasingName('bad\nname'), null);
  assert.equal(normalizedPhasingName('bad\u007fname'), null);
  assert.equal(normalizedPhasingName('bad\u0080name'), null);
  assert.equal(normalizedPhasingName('bad\u009fname'), null);
  assert.equal(normalizedPhasingName('a'.repeat(PHASING_NAME_MAX_CHARS + 1)), null);
});

test('the invalid message key is the panel gate', () => {
  assert.equal(phasingInputError('Existing'), null);
  assert.equal(phasingInputError('   '), PHASING_INVALID_KEY);
  assert.equal(phasingInputError('bad\nname'), PHASING_INVALID_KEY);
  assert.equal(PHASING_INVALID_KEY, 'bim.phasing.invalid');
});

test('the panel dispatches through useShell and uses the contracted i18n keys', async () => {
  const source = await readModule('domains/bim/BimPhasing.tsx');
  assert.match(source, /export function BimPhasingBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  assert.match(source, /shell\.runCommand\(command\)/);
  for (const key of [
    'bim.phasing.hint',
    'bim.phasing.name',
    'bim.phasing.apply',
  ]) {
    assert.match(source, new RegExp(key.replace(/\./g, '\\.')));
  }
  // The component carries no hard-coded copy and no invented stored value.
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(source, /shell\.status/);
  const model = await readModule('domains/bim/phasing-model.ts');
  assert.doesNotMatch(model, /from ['"]/);
  assert.doesNotMatch(model, /invoke\(|fetch\(/);
  const css = await readModule('domains/bim/phasing.css');
  assert.match(css, /\.bim-phasing\b/);
});
