// The import edge-segment budget row (`import.maxMeshEdges`).
//
// One generic numeric control on the files tab: it seeds from `cad_settings`,
// stages through the shared diff and writes the host's camelCase key. The host
// re-validates the range; this test mirrors the same inclusive bounds so an
// illegal count never leaves the dialog.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  SETTINGS_ERROR,
  applyPayload,
  dirtyFields,
  draftFromSettings,
  fieldById,
  fieldsForTab,
  validateDraft,
} from '../src/options/options.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const BASELINE = 16_000_000;

test('the import edge budget is a generic numeric row on the Open and Save tab', async () => {
  const field = fieldById('importMaxMeshEdges');
  assert.equal(field.kind, 'number');
  assert.equal(field.tab, 'openSave');
  assert.equal(field.wire, 'importMaxMeshEdges');
  assert.equal(field.key, 'importMaxMeshEdges');
  assert.equal(field.min, 100_000);
  assert.equal(field.max, 100_000_000);
  assert.equal(field.unitKey, 'options.unit.segments');
  assert.equal(field.labelKey, 'options.field.importMaxMeshEdges');
  assert.equal(field.helpKey, 'options.help.importMaxMeshEdges');
  assert.ok(fieldsForTab('openSave').includes(field));

  // No bespoke editor: the shared number row renders it like every other count.
  const dialog = [
    await readModule('components/OptionsDialog.tsx'),
    await readModule('components/OptionsFields.tsx'),
    await readModule('components/OptionControl.tsx'),
  ].join('\n');
  assert.ok(!dialog.includes('importMaxMeshEdges'), 'no special case for this field');
  assert.ok(dialog.includes("case 'number':"));

  // Both catalogs carry the copy the descriptor points at.
  assert.equal(zh[field.labelKey], '导入边段上限');
  assert.equal(en[field.labelKey], 'Import edge segment limit');
  assert.match(zh[field.helpKey], /100000/);
  assert.match(en[field.helpKey], /100000/);
  assert.match(en[field.helpKey], /next open/i);
});

test('the import budget seeds, diffs and writes through cad_set_setting', () => {
  const wire = { importMaxMeshEdges: BASELINE };
  const draft = draftFromSettings(wire, 'en');
  assert.equal(draft.importMaxMeshEdges, String(BASELINE));

  const edited = { ...draft, importMaxMeshEdges: '2500000' };
  assert.deepEqual(dirtyFields(edited, wire, 'en'), ['importMaxMeshEdges']);
  assert.deepEqual(applyPayload(edited, wire), [
    { field: 'importMaxMeshEdges', key: 'importMaxMeshEdges', value: 2_500_000 },
  ]);

  // An untouched row is never sent, even though every other field is unknown.
  assert.deepEqual(dirtyFields(draft, wire, 'en'), []);
  assert.deepEqual(applyPayload(draft, wire), []);
});

test('the import budget rejects counts outside the host range', () => {
  const field = fieldById('importMaxMeshEdges');
  assert.deepEqual(validateDraft({ importMaxMeshEdges: '100000' }), {});
  assert.deepEqual(validateDraft({ importMaxMeshEdges: '100000000' }), {});
  for (const value of ['99999', '100000001', '0', '-1', '8.5', 'abc', '']) {
    assert.deepEqual(
      validateDraft({ importMaxMeshEdges: value }),
      { importMaxMeshEdges: SETTINGS_ERROR.invalidValue },
      `${JSON.stringify(value)} must not be staged`,
    );
  }
  // A host that never reports the row leaves it "not reported" (null), which is
  // not an error and not a write.
  assert.deepEqual(validateDraft(draftFromSettings({}, 'en')), {});
  assert.equal(field.min, 100_000);
});
