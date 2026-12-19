// The grip square size row (`GRIPSIZE`): one persisted logical-pixel value the
// host derives **both** the drawn handle marker and the press hit region from.
//
// The contract pinned here is the one that makes the option real instead of
// cosmetic: the `cad_settings.gripSize` field, the `cad_set_setting` key and the
// text label all name the same thing, the range is the host's own `1..=255`
// (0 refused: a zero-size square would draw nothing and be unhittable), a write
// is a real JSON number, and the row is seeded from the host snapshot rather
// than from a frontend default.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  SETTINGS_ERROR,
  applyPayload,
  dirtyFields,
  draftFromSettings,
  entryVisible,
  fieldById,
  fieldsForTab,
  validateField,
  writeAll,
} from '../src/options/options.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

function recordingInvoke(answer) {
  const calls = [];
  const invoke = async (command, args) => {
    calls.push(args === undefined ? { command } : { command, args });
    if (answer instanceof Error) throw answer;
    return answer;
  };
  return { invoke, calls };
}

test('the grip size is a generic pixel row on the Selection page, written through cad_set_setting', () => {
  const field = fieldById('gripSize');
  assert.equal(field.kind, 'number');
  assert.equal(field.tab, 'selection');
  // It sits with the other pointer-feedback rows, right after the grip display
  // limit it shares a preference block with, and before the 2D drag scheme.
  const selection = fieldsForTab('selection').map(entry => entry.id);
  assert.equal(selection.indexOf('gripSize'), selection.indexOf('gripObjLimit') + 1);
  assert.equal(selection.indexOf('leftDragPans'), selection.indexOf('gripSize') + 1);
  // The `cad_settings` field and the `cad_set_setting` key are the same
  // camelCase spelling; the persisted leaf is `view.grip.size` (host side).
  assert.equal(field.wire, 'gripSize');
  assert.equal(field.key, 'gripSize');
  // The host's own range: 1 (a one-pixel square) to 255.
  assert.equal(field.min, 1);
  assert.equal(field.max, 255);
  // A pixel count: the same unit suffix the pickbox and aperture rows carry.
  assert.equal(field.unitKey, 'options.unit.pixel');
  assert.equal(field.labelKey, 'options.field.gripSize');
  assert.equal(field.helpKey, 'options.help.gripSize');
});

test('the grip size row seeds from the host snapshot and writes a JSON number', async () => {
  // A real snapshot value is editable text, and an unchanged one is not dirty.
  const five = { gripSize: 5 };
  assert.equal(draftFromSettings(five).gripSize, '5');
  assert.deepEqual(dirtyFields(draftFromSettings(five), five), []);
  // The default the host reports is what the row shows: there is no frontend
  // default of its own for a host that answered.
  assert.equal(draftFromSettings({ gripSize: 1 }).gripSize, '1');
  assert.equal(draftFromSettings({ gripSize: 255 }).gripSize, '255');

  // Both ends are legal; 0 (not a size), a fraction and a non-number are refused
  // and nothing is clamped.
  for (const value of ['1', '5', '255', 1, 255]) {
    assert.equal(validateField('gripSize', value), null, `${String(value)} must be legal`);
  }
  for (const value of ['0', '256', '-1', '2.5', '', 'abc', 0]) {
    assert.equal(validateField('gripSize', value), SETTINGS_ERROR.invalidValue, `${String(value)} must be refused`);
  }

  // A host that does not report it stays absent: never dirty, never written, and
  // never silently defaulted to the host's initial value.
  assert.equal(draftFromSettings({}).gripSize, null);
  assert.deepEqual(dirtyFields(draftFromSettings({}), {}), []);
  assert.deepEqual(applyPayload(draftFromSettings({}), {}), []);

  // Enlarging the square stages exactly one typed integer write.
  const enlarged = { ...draftFromSettings(five), gripSize: '18' };
  assert.deepEqual(applyPayload(enlarged, five), [
    { field: 'gripSize', key: 'gripSize', value: 18 },
  ]);
  const granted = recordingInvoke({ accepted: true });
  assert.deepEqual(await writeAll(granted.invoke, applyPayload(enlarged, five)), { kind: 'accepted' });
  assert.deepEqual(granted.calls, [
    { command: 'cad_set_setting', args: { key: 'gripSize', value: 18 } },
  ]);
  // A refusal keeps the host's stable code and names the field it came from.
  const refused = recordingInvoke(
    new Error('settings.invalid_value: grip size must be an integer pixel count from 1 to 255'),
  );
  assert.deepEqual(await writeAll(refused.invoke, applyPayload(enlarged, five)), {
    kind: 'failed',
    field: 'gripSize',
    key: 'gripSize',
    code: 'settings.invalid_value',
  });
  // The re-read check recognises the written size, so it cannot look lost.
  const entry = { field: 'gripSize', key: 'gripSize', value: 18 };
  assert.equal(entryVisible({ gripSize: 18 }, entry), true);
  assert.equal(entryVisible({ gripSize: 5 }, entry), false);
  assert.equal(entryVisible({ gripSize: 0 }, entry), false);
});

test('both catalogs carry the grip size copy and name the real range and default', () => {
  const field = fieldById('gripSize');
  assert.equal(zh[field.labelKey], '夹点大小');
  assert.equal(en[field.labelKey], 'Grip size');
  assert.equal(zh[field.unitKey], 'px');
  assert.equal(en[field.unitKey], 'px');
  for (const catalog of [zh, en]) {
    const help = catalog[field.helpKey];
    assert.match(help, /1/);
    assert.match(help, /255/);
    // The copy states what the size really decides: the square that is drawn and
    // grabbed, not just a cosmetic marker.
    assert.match(help, /5/);
  }
  // No reference-product branding in user-visible copy.
  for (const text of [zh[field.labelKey], zh[field.helpKey], en[field.labelKey], en[field.helpKey]]) {
    assert.ok(!/AutoCAD|2024/i.test(text), `no reference-product name in copy: ${text}`);
  }
});

test('the options dialog renders the grip size through the shared integer editor', async () => {
  // No bespoke control: the row is the same `number` editor every other integer
  // setting uses, with the shared unit suffix.
  const dialog = [
    await readModule('components/OptionsDialog.tsx'),
    await readModule('components/OptionsFields.tsx'),
    await readModule('components/OptionControl.tsx'),
  ].join('\n');
  assert.ok(!dialog.includes('gripSize'), 'no special case for this field');
  assert.ok(dialog.includes("case 'number':"), 'the integer editor renders this row');
  assert.ok(dialog.includes('t(field.unitKey)'));
});
