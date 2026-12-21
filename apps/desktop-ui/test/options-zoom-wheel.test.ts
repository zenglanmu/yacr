// The 3D Modeling > 3D Navigation > Reverse Mouse Wheel Zoom row (`ZOOMWHEEL`):
// the one real boolean control inside the grouped 3D Modeling page.
//
// The wire value is the boolean `zoomWheel` (true = ZOOMWHEEL `1`, wheel
// forward zooms out; false = the documented `0`, wheel forward zooms in). It is
// a registry-style preference persisted in `preference.json`, never a drawing
// value. Seeding is strict: only a real host boolean is accepted, an older host
// that omits the key leaves the row "not reported" (never dirty, never written),
// and a malformed value is never coerced.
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
  normalizeValue,
  optionsErrorView,
  tabById,
  validateField,
  writeAll,
} from '../src/options/options.ts';
import { pendingTab } from '../src/options/options-pending.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

function recordingInvoke(handler) {
  const calls = [];
  const invoke = async (command, args) => {
    calls.push(args === undefined ? { command } : { command, args });
    const answer = typeof handler === 'function' ? handler(command, args, calls.length) : handler;
    if (answer instanceof Error) throw answer;
    return answer;
  };
  return { invoke, calls };
}

test('zoomWheel is one generic boolean row on the 3D Modeling page', async () => {
  const field = fieldById('zoomWheel');
  assert.ok(field, 'the row exists');
  assert.equal(field.id, 'zoomWheel');
  assert.equal(field.tab, 'modeling3d');
  assert.equal(field.kind, 'bool');
  // Snapshot field, write key and persisted leaf are the same camelCase name.
  assert.equal(field.wire, 'zoomWheel');
  assert.equal(field.key, 'zoomWheel');
  assert.equal(field.labelKey, 'options.field.zoomWheel');
  assert.equal(field.helpKey, 'options.help.zoomWheel');
  assert.deepEqual(fieldsForTab('modeling3d').map(entry => entry.id), ['zoomWheel']);

  // The page is grouped: not a pending shell, and the real row sits inside the
  // official 3D Navigation group while the other groups are disabled rows.
  assert.equal(tabById('modeling3d').pending, undefined);
  const entry = pendingTab('modeling3d');
  assert.ok(entry, 'the 3D Modeling page has a grouped layout');
  const page = entry.page;
  assert.equal(page.columns.length, 2, 'two official group-box columns');
  assert.deepEqual(page.groups.map(group => group.id), [
    'crosshairs_3d', 'display_tools_in_viewport', 'objects_3d', 'navigation_3d', 'dynamic_input',
  ]);
  const navigation = page.groups.find(group => group.id === 'navigation_3d');
  assert.ok(navigation, '3D Navigation group exists');
  assert.deepEqual(navigation.fields[0], { id: 'zoomWheel', kind: 'real', fieldId: 'zoomWheel' });
  assert.equal(
    page.groups.filter(group => group.fields.some(
      field => field.kind === 'real' && field.fieldId === 'zoomWheel',
    )).length,
    1,
    'the real row is placed exactly once',
  );
  // The old text-only omitted notice and its catalog keys are gone.
  assert.equal(en['options.omitted.modeling3d.note'], undefined);
  assert.equal(zh['options.omitted.modeling3d.note'], undefined);
  assert.equal(Object.keys(en).some(key => key.startsWith('options.omitted.')), false);
  assert.equal(Object.keys(zh).some(key => key.startsWith('options.omitted.')), false);

  // Both catalogs carry the row's copy, with no reference product name/year.
  assert.equal(en[field.labelKey], 'Reverse Mouse Wheel Zoom');
  assert.equal(zh[field.labelKey], '反转鼠标滚轮缩放');
  for (const catalog of [zh, en]) {
    assert.ok(catalog[field.helpKey].trim().length > 0, field.helpKey);
    assert.equal(/autocad|2024/i.test(catalog[field.labelKey]), false, field.labelKey);
    assert.equal(/autocad|2024/i.test(catalog[field.helpKey]), false, field.helpKey);
  }

  // Rendered by the shared bool editor: no per-field branch in the dialog.
  const dialog = [
    await readModule('components/OptionsDialog.tsx'),
    await readModule('components/OptionsFields.tsx'),
    await readModule('components/OptionControl.tsx'),
  ].join('\n');
  assert.ok(!dialog.includes('zoomWheel'), 'no special case for this field');
  assert.ok(dialog.includes("case 'bool':"));
});

test('zoomWheel seeding is strict boolean and an old host stays not-reported', () => {
  assert.equal(draftFromSettings({ zoomWheel: true }).zoomWheel, true);
  assert.equal(draftFromSettings({ zoomWheel: false }).zoomWheel, false);
  // Old host: the key is absent, so the row is "not reported" — never seeded
  // from this client's own default, and never written.
  assert.equal(draftFromSettings({}).zoomWheel, null);
  // Only a real boolean is a host value: numbers, strings and null are not
  // coerced (`1` is not `true`, `"1"` is not `0`/`1`).
  for (const bad of [1, 0, '1', '0', 'true', 'false', null]) {
    assert.equal(draftFromSettings({ zoomWheel: bad }).zoomWheel, null, String(bad));
  }
  assert.equal(validateField('zoomWheel', true), null);
  assert.equal(validateField('zoomWheel', false), null);
  for (const bad of [1, 0, '1', '0', 'true', 'false', null]) {
    assert.equal(validateField('zoomWheel', bad), SETTINGS_ERROR.invalidValue, String(bad));
  }
  assert.equal(normalizeValue('zoomWheel', true), true);
  assert.equal(normalizeValue('zoomWheel', false), false);
  assert.equal(normalizeValue('zoomWheel', 1), null);
  assert.equal(normalizeValue('zoomWheel', 'true'), null);
  assert.equal(normalizeValue('zoomWheel', undefined), null);

  // An old host's snapshot is clean and empty: no write is staged for a row it
  // never reported.
  const oldWire = {};
  assert.deepEqual(dirtyFields(draftFromSettings(oldWire), oldWire), []);
  assert.deepEqual(applyPayload(draftFromSettings(oldWire), oldWire), []);
});

test('zoomWheel stages one boolean write and reads it back through cad_settings', async () => {
  const wire = { zoomWheel: false };
  const draft = { ...draftFromSettings(wire), zoomWheel: true };
  assert.deepEqual(dirtyFields(draft, wire), ['zoomWheel']);
  const payload = applyPayload(draft, wire);
  assert.deepEqual(payload, [{ field: 'zoomWheel', key: 'zoomWheel', value: true }]);

  const granted = recordingInvoke({ accepted: true });
  assert.deepEqual(await writeAll(granted.invoke, payload), { kind: 'accepted' });
  assert.deepEqual(granted.calls, [
    { command: 'cad_set_setting', args: { key: 'zoomWheel', value: true } },
  ]);
  // Read-back: only the host's settled boolean is visible, not the example
  // default. A host that still reports the old value is not claimed applied.
  const entry = payload[0];
  assert.equal(entryVisible({ zoomWheel: true }, entry), true);
  assert.equal(entryVisible({ zoomWheel: false }, entry), false);
  assert.equal(entryVisible({}, entry), false);

  // A host refusal stops the staged payload on the exact field and keeps the
  // stable code; the UI maps it through the catalog instead of showing a code.
  const refused = recordingInvoke(new Error('settings.not_persisted: disk is read-only'));
  const failed = await writeAll(refused.invoke, payload);
  assert.deepEqual(failed, {
    kind: 'failed', field: 'zoomWheel', key: 'zoomWheel', code: 'settings.not_persisted',
  });
  const view = optionsErrorView(failed.code, key => (key === 'options.error.settings.not_persisted'
    ? en[key]
    : key));
  assert.equal(view.code, 'settings.not_persisted');
  assert.ok(view.text.trim().length > 0);
});
