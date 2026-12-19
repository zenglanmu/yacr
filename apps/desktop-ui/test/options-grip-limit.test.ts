// The grip display limit row (`GRIPOBJLIMIT`): the persisted
// `view.grip.objLimit` preference, staged through the same `cad_set_setting`
// path as every other control.
//
// The contract worth pinning on its own is the **0 value**: the system variable
// documents `0` as "grips are always displayed" (no limit), so the row's floor is
// 0 rather than the Options spinner's 1, a stored 0 must seed as an editable
// value and a write of 0 must be a real JSON number — never "not reported".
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

test('the grip limit is a generic number row on the Selection page, written through cad_set_setting', async () => {
  const field = fieldById('gripObjLimit');
  assert.equal(field.kind, 'number');
  assert.equal(field.tab, 'selection');
  // It sits with the other pointer-feedback rows, between the aperture and the
  // grip square size (and then the 2D drag scheme).
  const selection = fieldsForTab('selection').map(entry => entry.id);
  assert.equal(selection.indexOf('gripObjLimit'), selection.indexOf('apertureSize') + 1);
  assert.equal(selection.indexOf('gripSize'), selection.indexOf('gripObjLimit') + 1);
  assert.equal(selection.indexOf('leftDragPans'), selection.indexOf('gripSize') + 1);
  // The `cad_settings` field and the `cad_set_setting` key are the same
  // camelCase spelling; the persisted leaf is `view.grip.objLimit` (host side).
  assert.equal(field.wire, 'gripObjLimit');
  assert.equal(field.key, 'gripObjLimit');
  // The system variable's documented range: 0 (no limit) to 32767.
  assert.equal(field.min, 0);
  assert.equal(field.max, 32767);
  assert.equal(field.unitKey, 'options.unit.objects');
  assert.equal(field.labelKey, 'options.field.gripObjLimit');
  assert.equal(field.helpKey, 'options.help.gripObjLimit');

  // 0 is a real, editable value: it seeds as text and is not "not reported".
  const zero = { gripObjLimit: 0 };
  assert.equal(draftFromSettings(zero).gripObjLimit, '0');
  assert.deepEqual(dirtyFields(draftFromSettings(zero), zero), []);
  const hundred = { gripObjLimit: 100 };
  assert.equal(draftFromSettings(hundred).gripObjLimit, '100');

  // Both ends are legal; everything outside the range and a fraction are not,
  // and nothing is clamped.
  for (const value of ['0', '1', '100', '32767', 0, 32767]) {
    assert.equal(validateField('gripObjLimit', value), null, `${String(value)} must be legal`);
  }
  for (const value of ['32768', '-1', '2.5', '40000', '', 'abc']) {
    assert.equal(validateField('gripObjLimit', value), SETTINGS_ERROR.invalidValue, `${value} must be refused`);
  }

  // A host that does not report it stays absent and is never dirty or written.
  assert.equal(draftFromSettings({}).gripObjLimit, null);
  assert.deepEqual(dirtyFields(draftFromSettings({}), {}), []);
  assert.deepEqual(applyPayload(draftFromSettings({}), {}), []);

  // Turning the limit off stages one typed integer write (a JSON number, never
  // a string the host would read as text and refuse).
  const off = { ...draftFromSettings(hundred), gripObjLimit: '0' };
  assert.deepEqual(applyPayload(off, hundred), [
    { field: 'gripObjLimit', key: 'gripObjLimit', value: 0 },
  ]);
  const granted = recordingInvoke({ accepted: true });
  assert.deepEqual(await writeAll(granted.invoke, applyPayload(off, hundred)), { kind: 'accepted' });
  assert.deepEqual(granted.calls, [
    { command: 'cad_set_setting', args: { key: 'gripObjLimit', value: 0 } },
  ]);
  // A refusal keeps the host's code and names the field it came from.
  const refused = recordingInvoke(
    new Error('settings.invalid_value: grip object limit must be an integer from 0 to 32767'),
  );
  assert.deepEqual(await writeAll(refused.invoke, applyPayload(off, hundred)), {
    kind: 'failed',
    field: 'gripObjLimit',
    key: 'gripObjLimit',
    code: 'settings.invalid_value',
  });
  // The re-read check recognises a written 0, so "no limit" cannot look lost.
  const entry = { field: 'gripObjLimit', key: 'gripObjLimit', value: 0 };
  assert.equal(entryVisible({ gripObjLimit: 0 }, entry), true);
  assert.equal(entryVisible({ gripObjLimit: 100 }, entry), false);

  // Both catalogs carry the row's copy; the help names the range, the 0
  // meaning and the default.
  assert.equal(zh[field.labelKey], '夹点显示上限');
  assert.equal(en[field.labelKey], 'Grip limit');
  assert.equal(zh[field.unitKey], '个对象');
  assert.equal(en[field.unitKey], 'objects');
  for (const catalog of [zh, en]) {
    assert.match(catalog[field.helpKey], /0/);
    assert.match(catalog[field.helpKey], /32767/);
  }
  assert.match(zh[field.helpKey], /100/);
  assert.match(en[field.helpKey], /100/);
  // No reference-product branding in user-visible copy.
  for (const text of [zh[field.labelKey], zh[field.helpKey], en[field.labelKey], en[field.helpKey]]) {
    assert.ok(!/AutoCAD|2024/i.test(text), `no reference-product name in copy: ${text}`);
  }

  // Rendered by the shared integer editor, not a bespoke control: the same row
  // and unit suffix every other number setting uses.
  const dialog = [
    await readModule('components/OptionsDialog.tsx'),
    await readModule('components/OptionsFields.tsx'),
    await readModule('components/OptionControl.tsx'),
  ].join('\n');
  assert.ok(!dialog.includes('gripObjLimit'), 'no special case for this field');
  assert.ok(dialog.includes("case 'number':"), 'the integer editor renders this row');
  assert.ok(dialog.includes('t(field.unitKey)'));
});
