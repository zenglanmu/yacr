// The BIM cover panel: pure command construction + component source contract.
//
// The host owns the stored setting (`tables/rebar-cover.json`) and every
// semantic refusal. These tests pin only the line the panel emits, the invalid
// input gate and the source-level facts a UI edit could otherwise break.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  COVER_INVALID_KEY,
  COVER_MAX_DISTANCE,
  coverCommand,
  coverInputError,
  parseCoverDistance,
} from '../src/domains/bim/cover-model.ts';
import { readModule } from './helpers.ts';

test('the cover panel emits COVER <distance> [name]', () => {
  assert.equal(coverCommand({ distance: 30, name: 'Concrete' }), 'COVER 30 Concrete');
  assert.equal(coverCommand({ distance: 30, name: '' }), 'COVER 30');
  assert.equal(coverCommand({ distance: 30, name: '   ' }), 'COVER 30');
  assert.equal(coverCommand({ distance: 30 }), 'COVER 30');
  assert.equal(coverCommand({ distance: '25.5', name: ' Concrete ' }), 'COVER 25.5 Concrete');
  assert.equal(coverCommand({ distance: ' 3.5 ' }), 'COVER 3.5');
  assert.equal(coverCommand({ distance: 1e6, name: 'Max' }), 'COVER 1000000 Max');
  for (const bad of [0, -1, NaN, Infinity, -Infinity, 1_000_001, '', '   ', 'abc', 'NaN', 'Infinity', '0x10']) {
    assert.equal(coverCommand({ distance: bad, name: 'Concrete' }), null, String(bad));
  }
  assert.equal(coverCommand({ distance: 30, name: 'a'.repeat(65) }), null);
  assert.equal(coverCommand({ distance: 30, name: 'bad\nname' }), null);
  assert.equal(coverCommand({ distance: 30, name: 'bad\u007fname' }), null);
  assert.equal(coverCommand({ distance: 30, name: 'bad\u0080name' }), null);
  assert.equal(coverCommand({ distance: 30, name: 'bad\u009fname' }), null);
  // The host counts Unicode characters, so 64 emoji are a usable name even
  // though their UTF-16 length is 128 code units.
  assert.equal(
    coverCommand({ distance: 30, name: '\u{1F600}'.repeat(64) }),
    `COVER 30 ${'\u{1F600}'.repeat(64)}`,
  );
  assert.equal(coverCommand({ distance: 30, name: '\u{1F600}'.repeat(65) }), null);
});

test('distance parsing is finite, positive and bounded like the host', () => {
  assert.equal(parseCoverDistance('30'), 30);
  assert.equal(parseCoverDistance(' 3.5 '), 3.5);
  assert.equal(parseCoverDistance(30), 30);
  assert.equal(parseCoverDistance(COVER_MAX_DISTANCE), COVER_MAX_DISTANCE);
  for (const bad of ['', '  ', '0', '-1', 'abc', 'NaN', 'Infinity', '.', '1e999']) {
    assert.equal(parseCoverDistance(bad), null, bad);
  }
  assert.equal(parseCoverDistance(COVER_MAX_DISTANCE + 0.5), null);
});

test('the invalid message key is the panel gate', () => {
  assert.equal(coverInputError({ distance: 30, name: 'Concrete' }), null);
  assert.equal(coverInputError({ distance: 30 }), null);
  assert.equal(coverInputError({ distance: 0, name: 'Concrete' }), COVER_INVALID_KEY);
  assert.equal(coverInputError({ distance: -1 }), COVER_INVALID_KEY);
  assert.equal(coverInputError({ distance: NaN }), COVER_INVALID_KEY);
  assert.equal(COVER_INVALID_KEY, 'bim.cover.invalid');
});

test('the panel dispatches through useShell and uses the contracted i18n keys', async () => {
  const source = await readModule('domains/bim/BimCover.tsx');
  assert.match(source, /export function BimCoverBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  assert.match(source, /shell\.runCommand\(command\)/);
  for (const key of [
    'bim.cover.hint',
    'bim.cover.distance',
    'bim.cover.name',
    'bim.cover.apply',
  ]) {
    assert.match(source, new RegExp(key.replace(/\./g, '\\.')));
  }
  // The component carries no hard-coded copy and no invented stored value.
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(source, /shell\.status/);
  const model = await readModule('domains/bim/cover-model.ts');
  assert.doesNotMatch(model, /from ['"]/);
  assert.doesNotMatch(model, /invoke\(|fetch\(/);
  const css = await readModule('domains/bim/cover.css');
  assert.match(css, /\.bim-cover\b/);
});
