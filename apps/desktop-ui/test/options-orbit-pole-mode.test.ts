// The 3D orbit pole-behaviour row: a closed-token select staged through the same
// `cad_set_setting` path as every other control.
//
// The contract is narrow and easy to "simplify" the wrong way: the choices are
// numbered 1/2/3 in the catalog copy, but the **wire values** stay the semantic
// tokens (`clamp`/`free`/`roll`) — never `'1'`/`'2'`/`'3'`. The host persists the
// token under `interaction.orbitPoleMode`; the dialog only reports and writes it.
//
// The wire object below is deliberately minimal: `draftFromSettings` and
// `normalizeValue` only touch the row's own `wire` key, so a one-field snapshot
// is the honest fixture here.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  ORBIT_POLE_FIELDS,
  ORBIT_POLE_MODES,
  SETTINGS_ERROR,
  draftFromSettings,
  fieldById,
  fieldsForTab,
  normalizeValue,
  validateField,
} from '../src/options/options.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('the orbit pole mode is one closed-token select on the drafting tab', async () => {
  const field = fieldById('orbitPoleMode');
  assert.ok(field, 'the row exists');
  assert.deepEqual(ORBIT_POLE_FIELDS.map(entry => entry.id), ['orbitPoleMode']);
  // The snapshot field and the write key are the same camelCase spelling.
  assert.equal(field.wire, 'orbitPoleMode');
  assert.equal(field.key, 'orbitPoleMode');
  assert.equal(field.tab, 'drafting');
  assert.equal(field.kind, 'select');
  // Exactly the host's closed token set, in the host's display order. The
  // numbers live in the copy, never in the wire.
  assert.deepEqual(field.choices, ['clamp', 'free', 'roll']);
  assert.deepEqual(ORBIT_POLE_MODES, ['clamp', 'free', 'roll']);
  assert.equal(field.choiceKeyPrefix, 'options.orbitPoleMode');
  assert.equal(field.labelKey, 'options.field.orbitPoleMode');
  assert.equal(field.helpKey, 'options.help.orbitPoleMode');
  // It sits directly after the orbit sensitivity: both are orbit-behaviour rows.
  const drafting = fieldsForTab('drafting').map(entry => entry.id);
  assert.equal(drafting.indexOf('orbitPoleMode'), drafting.indexOf('orbitSensitivity') + 1);

  // Seeded under the host's own closed set: a reported token seeds as itself and
  // an unknown one stays "not reported" instead of being folded onto a default.
  assert.equal(draftFromSettings({ orbitPoleMode: 'free' }).orbitPoleMode, 'free');
  assert.equal(draftFromSettings({ orbitPoleMode: 'clamp' }).orbitPoleMode, 'clamp');
  assert.equal(draftFromSettings({ orbitPoleMode: 'nope' }).orbitPoleMode, null);
  assert.equal(draftFromSettings({}).orbitPoleMode, null);

  // `clamp` and `roll` are legal; anything outside the set is the host's generic
  // invalid value (never clamped to the default), and the numbered copy is not a
  // wire token.
  assert.equal(validateField('orbitPoleMode', 'clamp'), null);
  assert.equal(validateField('orbitPoleMode', 'roll'), null);
  assert.equal(validateField('orbitPoleMode', 'nope'), SETTINGS_ERROR.invalidValue);
  assert.equal(validateField('orbitPoleMode', '1'), SETTINGS_ERROR.invalidValue);
  assert.equal(validateField('orbitPoleMode', 1), SETTINGS_ERROR.invalidValue);

  // The canonical diff form is the token itself; an unknown token normalises to
  // `null`, so it is never dirty and never written.
  assert.equal(normalizeValue('orbitPoleMode', 'free'), 'free');
  assert.equal(normalizeValue('orbitPoleMode', 'roll'), 'roll');
  assert.equal(normalizeValue('orbitPoleMode', 'nope'), null);
  assert.equal(normalizeValue('orbitPoleMode', undefined), null);

  // Both catalogs carry the row's copy and one numbered choice per token, so the
  // selector can never render a raw token id.
  for (const catalog of [zh, en]) {
    assert.ok(catalog[field.labelKey], field.labelKey);
    assert.ok(catalog[field.helpKey], field.helpKey);
    for (const token of ORBIT_POLE_MODES) {
      assert.ok(catalog[`${field.choiceKeyPrefix}.${token}`], token);
    }
  }
  // The copy is numbered 1/2/3 while the tokens stay semantic.
  assert.match(zh['options.orbitPoleMode.clamp'], /^1/);
  assert.match(en['options.orbitPoleMode.free'], /^2/);
  assert.match(zh['options.orbitPoleMode.roll'], /^3/);

  // Rendered by the shared select editor, not a bespoke control.
  // The generic field editors split out of the dialog (`OptionControl.tsx`,
  // re-exported through `OptionsFields.tsx`).
  const dialog = [
    await readModule('components/OptionsDialog.tsx'),
    await readModule('components/OptionsFields.tsx'),
    await readModule('components/OptionControl.tsx'),
  ].join('\n');
  assert.ok(!dialog.includes('orbitPoleMode'), 'no special case for this field');
  assert.ok(dialog.includes("case 'select':"), 'the select editor renders this row');
  assert.ok(dialog.includes('field.choiceKeyPrefix'), 'choices are catalog copy');
});
