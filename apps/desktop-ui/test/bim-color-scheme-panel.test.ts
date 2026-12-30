// The BIM color scheme panel: pure command construction + component source
// contract.
//
// The host owns the stored scheme (`tables/color-schemes.json`) and every
// semantic refusal. These tests pin only the line the panel emits, the invalid
// input gate and the source-level facts a UI edit could otherwise break.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  COLOR_SCHEME_INVALID_KEY,
  COLOR_SCHEME_LABEL_MAX_CHARS,
  COLOR_SCHEME_MAX_AREA,
  colorSchemeCommand,
  colorSchemeInputError,
  normalizedColorSchemeColor,
  normalizedColorSchemeLabel,
} from '../src/domains/bim/color-scheme-model.ts';
import { readModule } from './helpers.ts';

test('the color scheme panel emits COLORSCHEME <label> <min> <max> <color>', () => {
  assert.equal(
    colorSchemeCommand({ label: 'Small', min: '0', max: '10', color: '#3c6e9a' }),
    'COLORSCHEME Small 0 10 #3C6E9A',
  );
  assert.equal(
    colorSchemeCommand({ label: '  Large  ', min: '10', max: '100', color: 'ff0000' }),
    'COLORSCHEME Large 10 100 #FF0000',
  );
  assert.equal(
    colorSchemeCommand({ label: 'Room', min: '0.5', max: '1e2', color: '#00ff00' }),
    'COLORSCHEME Room 0.5 100 #00FF00',
  );
});

test('rule labels, bounds and colors normalize like the host validation', () => {
  assert.equal(normalizedColorSchemeLabel('  Small  '), 'Small');
  assert.equal(normalizedColorSchemeLabel('a'.repeat(COLOR_SCHEME_LABEL_MAX_CHARS)), 'a'.repeat(COLOR_SCHEME_LABEL_MAX_CHARS));
  for (const bad of [
    '', '   ', 'bad\nlabel', 'bad\u0001label',
    'bad\u007flabel', 'bad\u0080label', 'bad\u009flabel',
    'a'.repeat(COLOR_SCHEME_LABEL_MAX_CHARS + 1),
  ]) {
    assert.equal(normalizedColorSchemeLabel(bad), null, JSON.stringify(bad));
  }
  assert.equal(normalizedColorSchemeColor('#3c6e9a'), '#3C6E9A');
  assert.equal(normalizedColorSchemeColor('3C6E9A'), '#3C6E9A');
  assert.equal(normalizedColorSchemeColor(' #abcdef '), '#ABCDEF');
  for (const bad of ['', 'blue', '#12345', '#GGGGGG', '1234567', '#1234567']) {
    assert.equal(normalizedColorSchemeColor(bad), null, JSON.stringify(bad));
  }
});

test('the invalid input gate rejects unusable rules', () => {
  const base = { label: 'Small', min: '0', max: '10', color: '#3C6E9A' };
  assert.equal(colorSchemeCommand(base), 'COLORSCHEME Small 0 10 #3C6E9A');
  assert.equal(colorSchemeInputError(base), null);
  for (const bad of [
    { ...base, label: '   ' },
    { ...base, min: '-1' },
    { ...base, max: '0' },
    { ...base, min: '10', max: '10' },
    { ...base, min: '11', max: '10' },
    { ...base, min: '' },
    { ...base, max: 'NaN' },
    { ...base, max: 'Infinity' },
    { ...base, max: String(COLOR_SCHEME_MAX_AREA + 1) },
    { ...base, color: 'blue' },
  ]) {
    assert.equal(colorSchemeCommand(bad), null, JSON.stringify(bad));
    assert.equal(colorSchemeInputError(bad), COLOR_SCHEME_INVALID_KEY, JSON.stringify(bad));
  }
  assert.equal(
    colorSchemeCommand({ ...base, min: '0', max: String(COLOR_SCHEME_MAX_AREA) }),
    `COLORSCHEME Small 0 ${COLOR_SCHEME_MAX_AREA} #3C6E9A`,
  );
  assert.equal(COLOR_SCHEME_INVALID_KEY, 'bim.colorscheme.invalid');
});

test('the panel dispatches through useShell and uses the contracted i18n keys', async () => {
  const source = await readModule('domains/bim/BimColorScheme.tsx');
  assert.match(source, /export function BimColorSchemeBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  assert.match(source, /shell\.runCommand\(command\)/);
  for (const key of [
    'bim.colorscheme.hint',
    'bim.colorscheme.label',
    'bim.colorscheme.min',
    'bim.colorscheme.max',
    'bim.colorscheme.color',
    'bim.colorscheme.apply',
  ]) {
    assert.match(source, new RegExp(key.replace(/\./g, '\\.')));
  }
  // The component carries no hard-coded copy and no invented stored value.
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/);
  assert.doesNotMatch(source, /shell\.status/);
  const model = await readModule('domains/bim/color-scheme-model.ts');
  assert.doesNotMatch(model, /from ['"]/);
  assert.doesNotMatch(model, /invoke\(|fetch\(/);
  assert.doesNotMatch(model, /[\u4e00-\u9fff]/);
  const css = await readModule('domains/bim/color-scheme.css');
  assert.match(css, /\.bim-colorscheme\b/);
});
