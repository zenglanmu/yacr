// The units / recovery rows of the Options table (ADR-0037 D9/D12).
//
// Split out of `options.test.ts` so both files stay inside the file-size gate;
// what is pinned here is where the units/recovery rows live after the official
// 2024 split (`user` for units, `openSave` for recovery), the cross-field rule
// the host also enforces, and the copy both catalogs must carry.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createTranslator } from '../src/i18n.ts';
import {
  SETTINGS_ERROR,
  UNIT_TOKENS,
  applyPayload,
  draftFromSettings,
  fieldById,
  fieldsForTab,
  validateDraft,
} from '../src/options/options.ts';
import { readCatalog } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tEn = createTranslator({ 'zh-CN': zh, en }, 'en');

function snapshot(overrides: Record<string, unknown> = {}): Record<string, unknown> {
  return {
    drawingUnit: 'drawing',
    displayUnit: 'drawing',
    importMaxMeshEdges: 16_000_000,
    unitPrecision: 3,
    recoveryInterval: 60,
    ...overrides,
  };
}

test('the units block lives on User Preferences and recovery on Open and Save', () => {
  // Official semantics: Insertion Scale rows belong to User Preferences, while
  // the recovery snapshot interval belongs to Open and Save (File Safety
  // Precautions > Automatic Save).
  assert.deepEqual(
    fieldsForTab('openSave').map(field => [field.id, field.kind, field.wire, field.key]),
    [
      ['dxfVersion', 'select', 'dxfVersion', 'dxfVersion'],
      ['acisVersion', 'select', 'acisVersion', 'acisVersion'],
      ['importMaxMeshEdges', 'number', 'importMaxMeshEdges', 'importMaxMeshEdges'],
      ['recoveryInterval', 'number', 'recoveryInterval', 'recoveryInterval'],
    ],
  );
  assert.deepEqual(
    fieldsForTab('user').map(field => [field.id, field.kind, field.wire, field.key]),
    [
      ['drawingUnit', 'select', 'drawingUnit', 'drawingUnit'],
      ['displayUnit', 'select', 'displayUnit', 'displayUnit'],
      ['unitPrecision', 'number', 'unitPrecision', 'unitPrecision'],
      ['language', 'locale', undefined, undefined],
      ['wgpuBackend', 'select', 'wgpu_backend', 'wgpu_backend'],
      ['formatNoticeEnabled', 'bool', 'formatNoticeEnabled', 'formatNoticeEnabled'],
    ],
  );
  // The fonts block stays on the official Files page.
  assert.deepEqual(
    fieldsForTab('files').map(field => [field.id, field.kind, field.wire, field.key]),
    [
      ['fontsDir', 'path', 'fontsDirOverride', 'fontsDir'],
      ['fontsDirEffective', 'readonly', 'fontsDir', undefined],
    ],
  );
  // Both unit selects carry the schema's closed lowercase token set, default
  // first, and their own copy (the wire spelling is never shown raw).
  for (const id of ['drawingUnit', 'displayUnit']) {
    const field = fieldById(id);
    assert.deepEqual(field.choices, ['drawing', 'mm', 'cm', 'm', 'in', 'ft']);
    assert.deepEqual(field.choices, UNIT_TOKENS);
    assert.equal(field.choiceKeyPrefix, 'options.unitToken');
    assert.equal(field.tab, 'user');
  }
  assert.deepEqual(UNIT_TOKENS, ['drawing', 'mm', 'cm', 'm', 'in', 'ft']);
  // The numeric rows carry the host's own bounds and a unit suffix.
  assert.equal(fieldById('unitPrecision').min, 0);
  assert.equal(fieldById('unitPrecision').max, 8);
  assert.equal(fieldById('unitPrecision').unitKey, 'options.unit.decimal_places');
  assert.equal(fieldById('recoveryInterval').min, 0);
  assert.equal(fieldById('recoveryInterval').max, 3600);
  assert.equal(fieldById('recoveryInterval').unitKey, 'options.unit.seconds');
});

test('a typed display over untyped coordinates is refused before Apply', () => {
  // The one cross-field rule: the host refuses it too, naming
  // `ui.units.displayUnit`.
  assert.equal(validateDraft({ drawingUnit: 'mm', displayUnit: 'cm' }).displayUnit, undefined);
  assert.equal(
    validateDraft({ drawingUnit: 'drawing', displayUnit: 'drawing' }).displayUnit,
    undefined,
  );
  assert.equal(
    validateDraft({ drawingUnit: 'drawing', displayUnit: 'm' }).displayUnit,
    SETTINGS_ERROR.invalidValue,
  );
});

test('the units block seeds, diffs and writes under the shared camelCase keys', () => {
  const host = snapshot();
  const draft = draftFromSettings(host);
  assert.equal(draft.drawingUnit, 'drawing');
  assert.equal(draft.unitPrecision, '3');
  assert.equal(draft.recoveryInterval, '60');
  draft.drawingUnit = 'mm';
  draft.displayUnit = 'cm';
  draft.unitPrecision = '2';
  draft.recoveryInterval = '0';
  assert.deepEqual(
    applyPayload(draft, host).map(entry => [entry.key, entry.value]),
    [
      ['drawingUnit', 'mm'],
      ['displayUnit', 'cm'],
      ['unitPrecision', 2],
      ['recoveryInterval', 0],
    ],
  );
  // An out-of-range value is refused, never clamped.
  assert.equal(validateDraft({ unitPrecision: '9' }).unitPrecision, SETTINGS_ERROR.invalidValue);
  assert.equal(
    validateDraft({ recoveryInterval: '3601' }).recoveryInterval,
    SETTINGS_ERROR.invalidValue,
  );
});

test('the official tabs and every unit token have real copy in both catalogs', () => {
  // The official tab labels are used verbatim (bilingual catalogs).
  assert.equal(zh['options.tab.files'], '文件');
  assert.equal(en['options.tab.files'], 'Files');
  assert.equal(zh['options.tab.openSave'], '打开和保存');
  assert.equal(en['options.tab.openSave'], 'Open and Save');
  assert.equal(zh['options.tab.user'], '用户系统配置');
  assert.equal(en['options.tab.user'], 'User Preferences');
  for (const choice of UNIT_TOKENS) {
    const key = `options.unitToken.${choice}`;
    assert.notEqual(tEn(key), key, 'the raw key must never be rendered');
    assert.ok(zh[key].trim().length > 0, `zh-CN is missing ${key}`);
  }
  for (const field of [...fieldsForTab('user'), ...fieldsForTab('openSave'), ...fieldsForTab('files')]) {
    for (const key of [field.labelKey, field.helpKey, 'unitKey' in field ? field.unitKey : null]) {
      if (!key) continue;
      assert.ok(en[key].trim().length > 0, `en is missing ${key}`);
      assert.ok(zh[key].trim().length > 0, `zh-CN is missing ${key}`);
    }
  }
});
