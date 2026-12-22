// Local Quick Properties customization: projection parsing, draft operations,
// palette filtering and the Customize dialog contract. This is a local
// preference model, not a CUIx editor.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  defaultQuickPropertiesCustomizationDraft,
  parseQuickPropertiesCustomization,
  quickPropertiesCustomizationConfig,
  quickPropertiesCustomizationDraft,
  quickPropertiesCustomizationFromSettings,
  quickPropertiesCustomizationPayload,
  quickPropertiesTypeEnabled,
  quickPropertiesTypeLabelKey,
  resetQuickPropertiesGeneralOverrides,
  restoreDefaultQuickPropertiesDraft,
  sameQuickPropertiesCustomizationConfig,
  toggleQuickPropertiesGeneral,
  toggleQuickPropertiesType,
  toggleQuickPropertiesTypeKey,
} from '../src/properties/quick-properties-custom.ts';
import {
  QUICK_PROPERTY_KEYS,
  QUICK_PROPERTY_LIMIT,
  quickPropertiesView,
} from '../src/properties/quick-properties.ts';
import {
  parseUiConfigBlock,
  statusQuickPropertiesCustomization,
} from '../src/cad/quick-properties-config.ts';
import { quickPropertiesSelectionType } from '../src/properties/quick-properties-auto.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const candidateKeys = [...QUICK_PROPERTY_KEYS];
const generalKeys = ['layer', 'color', 'linetype', 'lineweight', 'transparency'];
const supportedTypes = ['AcDbLine', 'AcDbCircle', 'AcDbBlockReference'];

function projection(extra = {}) {
  return {
    general: [...generalKeys],
    types: {
      AcDbLine: ['layer', 'color', 'start', 'end', 'length'],
      AcDbCircle: ['layer', 'color', 'center', 'radius'],
    },
    supportedTypes: [...supportedTypes],
    candidateKeys: [...candidateKeys],
    generalKeys: [...generalKeys],
    rejected: false,
    ...extra,
  };
}

test('the host projection parser is strict and optional', () => {
  const valid = projection();
  assert.deepEqual(parseQuickPropertiesCustomization(valid), valid);
  assert.equal(quickPropertiesCustomizationFromSettings(null), null);
  assert.equal(quickPropertiesCustomizationFromSettings({}), null);
  assert.equal(quickPropertiesCustomizationFromSettings({ quickPropertiesCustomization: null }), null);
  assert.deepEqual(
    quickPropertiesCustomizationFromSettings({ quickPropertiesCustomization: valid }),
    valid,
  );
  for (const bad of [
    null, undefined, 'x', [], {},
    { ...valid, extra: true },
    { ...valid, supportedTypes: 'AcDbLine' },
    { ...valid, candidateKeys: ['layer', 'layer'] },
    { ...valid, generalKeys: ['start'] },
    { ...valid, general: ['start'] },
    { ...valid, general: ['layer', 'layer'] },
    { ...valid, rejected: 'false' },
    { ...valid, types: [] },
    { ...valid, types: { NoSuchType: ['layer'] } },
    { ...valid, types: { AcDbLine: ['bogus'] } },
    { ...valid, types: { AcDbLine: ['layer', 'layer'] } },
    { ...valid, types: { AcDbLine: 'layer' } },
  ]) {
    assert.equal(parseQuickPropertiesCustomization(bad), null, JSON.stringify(bad));
  }
  // The status block treats a present malformed customization as invalid, but
  // an older host that omits it stays accepted.
  const quickProperties = { quadrant: 'top-right', distancePx: 50, autoCollapse: false, minRows: 3 };
  assert.doesNotThrow(() => parseUiConfigBlock({ uiConfig: { quickProperties } }));
  assert.doesNotThrow(() => parseUiConfigBlock({
    uiConfig: { quickProperties, quickPropertiesCustomization: valid },
  }));
  assert.throws(
    () => parseUiConfigBlock({
      uiConfig: { quickProperties, quickPropertiesCustomization: { ...valid, types: [] } },
    }),
    /CAD_STATUS_INVALID/,
  );
  assert.deepEqual(
    statusQuickPropertiesCustomization({
      uiConfig: { quickProperties, quickPropertiesCustomization: valid },
    }),
    valid,
  );
  assert.equal(statusQuickPropertiesCustomization({ uiConfig: { quickProperties } }), null);
});

test('the draft enables types, filters keys and applies Reset Overrides and Restore Default', () => {
  const p = projection();
  // Only the types present in `types` are enabled; a disabled type keeps the
  // default candidate selection so re-enabling it is predictable.
  const draft = quickPropertiesCustomizationDraft(p);
  assert.deepEqual(draft.types.map(entry => entry.type), supportedTypes);
  assert.equal(draft.types.find(entry => entry.type === 'AcDbLine').enabled, true);
  assert.equal(draft.types.find(entry => entry.type === 'AcDbCircle').enabled, true);
  assert.equal(draft.types.find(entry => entry.type === 'AcDbBlockReference').enabled, false);
  assert.deepEqual(
    draft.types.find(entry => entry.type === 'AcDbBlockReference').keys,
    candidateKeys,
  );
  assert.deepEqual(draft.general, generalKeys);

  // Toggle one property key on AcDbLine and check the payload order.
  let next = toggleQuickPropertiesTypeKey(p, draft, 'AcDbLine', 'radius', true);
  assert.ok(next.types.find(entry => entry.type === 'AcDbLine').keys.includes('radius'));
  // Disable AcDbCircle: the payload omits it entirely.
  next = toggleQuickPropertiesType(p, next, 'AcDbCircle', false);
  const config = quickPropertiesCustomizationConfig(p, next);
  assert.equal(Object.prototype.hasOwnProperty.call(config.types, 'AcDbCircle'), false);
  const parsedPayload = JSON.parse(quickPropertiesCustomizationPayload(p, next));
  assert.deepEqual(parsedPayload, config);
  assert.equal(parsedPayload.types.AcDbLine.includes('radius'), true);

  // Shared General list: uncheck color and linetype; Reset Overrides makes
  // every type follow that shared state while keeping each type's own keys.
  next = toggleQuickPropertiesGeneral(p, next, 'color', false);
  next = toggleQuickPropertiesGeneral(p, next, 'linetype', false);
  next = resetQuickPropertiesGeneralOverrides(p, next);
  for (const entry of next.types) {
    assert.equal(entry.keys.includes('color'), false, entry.type);
    assert.equal(entry.keys.includes('linetype'), false, entry.type);
    assert.equal(entry.keys.includes('layer'), true, entry.type);
  }
  assert.ok(next.types.find(entry => entry.type === 'AcDbLine').keys.includes('start'));
  assert.ok(next.types.find(entry => entry.type === 'AcDbCircle').keys.includes('radius'));

  // Restore Default returns every supported type with every candidate key and
  // the full shared General list.
  const restored = restoreDefaultQuickPropertiesDraft(p);
  assert.deepEqual(restored, defaultQuickPropertiesCustomizationDraft(p));
  assert.equal(restored.types.every(entry => entry.enabled), true);
  assert.deepEqual(restored.general, generalKeys);
  assert.deepEqual(restored.types[0].keys, candidateKeys);

  // Disabling every type produces the empty types object the host refuses with
  // settings.invalid_value (the dialog shows the host's refusal).
  let allDisabled = draft;
  for (const entry of draft.types) {
    allDisabled = toggleQuickPropertiesType(p, allDisabled, entry.type, false);
  }
  assert.deepEqual(quickPropertiesCustomizationConfig(p, allDisabled).types, {});

  // Order-independent config comparison for the read-back check.
  assert.equal(sameQuickPropertiesCustomizationConfig(
    { general: ['layer'], types: { AcDbLine: ['layer', 'start'] } },
    { general: ['layer'], types: { AcDbLine: ['layer', 'start'] } },
  ), true);
  assert.equal(sameQuickPropertiesCustomizationConfig(
    { general: ['layer'], types: { AcDbLine: ['layer'] } },
    { general: ['layer'], types: { AcDbLine: ['layer', 'start'] } },
  ), false);
});

test('QPMODE=2 eligibility is a single enabled supported type with at least one key', () => {
  const p = projection();
  assert.equal(quickPropertiesTypeEnabled(p, 'AcDbLine', false), true);
  assert.equal(quickPropertiesTypeEnabled(p, 'AcDbCircle', false), true);
  assert.equal(quickPropertiesTypeEnabled(p, 'AcDbBlockReference', false), false);
  assert.equal(quickPropertiesTypeEnabled(p, 'AcDbUnknown', false), false);
  assert.equal(quickPropertiesTypeEnabled(p, 'AcDbLine', true), false);
  assert.equal(quickPropertiesTypeEnabled(p, null, false), false);
  assert.equal(
    quickPropertiesTypeEnabled({ ...p, types: { ...p.types, AcDbLine: [] } }, 'AcDbLine', false),
    false,
  );
});

test('quickPropertiesView filters by the type list, mixed General list and keeps legacy defaults', () => {
  const row = (key, extra = {}) => ({
    key, group: 'entity', label: key, kind: 'text', editable: false, mixed: false,
    rawValue: 'v', value: 'v', mixedText: null, mixedHelp: null, options: [], editor: 'value',
    range: null, ...extra,
  });
  const typeRow = value => row('type', { value, rawValue: value });
  const view = {
    kind: 'single',
    count: 1,
    countLabel: null,
    mixedHelp: null,
    contextLabel: 'AcDbLine',
    sections: [
      { group: 'entity', label: 'Entity', rows: [row('id'), typeRow('AcDbLine'), row('layer')] },
      { group: 'geometry', label: 'Geometry', rows: [row('start'), row('end'), row('length'), row('radius')] },
      { group: 'display', label: 'Display', rows: [row('color'), row('linetype'), row('lineweight'), row('transparency')] },
    ],
  };
  // A configured type shows only its listed keys, in the full view's order.
  const p = projection();
  const filtered = quickPropertiesView(view, QUICK_PROPERTY_LIMIT, p);
  assert.deepEqual(
    filtered.sections.flatMap(section => section.rows.map(item => item.key)),
    ['layer', 'start', 'end', 'length', 'color'],
  );
  // A type with no configured entry (disabled/unsupported) uses the candidate
  // default list, not the General-only list.
  const disabledView = {
    ...view,
    sections: view.sections.map(section => ({
      ...section,
      rows: section.rows.map(item => (item.key === 'type' ? typeRow('AcDbArc') : item)),
    })),
  };
  const disabledKeys = quickPropertiesView(disabledView, QUICK_PROPERTY_LIMIT, p)
    .sections.flatMap(section => section.rows.map(item => item.key));
  assert.deepEqual(disabledKeys, [
    'layer', 'start', 'end', 'length', 'radius', 'color', 'linetype', 'lineweight',
  ]);
  // A mixed type row shows only the shared General list.
  const mixedView = {
    ...view,
    kind: 'multi',
    sections: view.sections.map(section => ({
      ...section,
      rows: section.rows.map(item => (
        item.key === 'type' ? row('type', { mixed: true, value: null, rawValue: null }) : item
      )),
    })),
  };
  const mixedKeys = quickPropertiesView(mixedView, QUICK_PROPERTY_LIMIT, p)
    .sections.flatMap(section => section.rows.map(item => item.key));
  assert.deepEqual(mixedKeys, [
    'layer', 'color', 'linetype', 'lineweight', 'transparency',
  ]);
  // An explicit empty property list yields an empty palette (no unrelated
  // fallback rows). The legacy path (no customization) keeps its fallback.
  const emptyConfigured = projection({ types: { AcDbLine: [] } });
  assert.deepEqual(
    quickPropertiesView(view, QUICK_PROPERTY_LIMIT, emptyConfigured).sections,
    [],
  );
  const legacy = {
    ...view,
    sections: [{ group: 'entity', label: 'Entity', rows: [row('id'), row('handle'), row('status')] }],
  };
  assert.deepEqual(
    quickPropertiesView(legacy).sections.flatMap(section => section.rows.map(item => item.key)),
    ['id', 'handle', 'status'],
  );
  // Selection type facts: single readable type, mixed, absent.
  assert.deepEqual(quickPropertiesSelectionType({
    count: 1,
    rows: [{ key: 'type', value: 'AcDbLine', mixed: false }],
  }), { type: 'AcDbLine', mixed: false });
  assert.deepEqual(quickPropertiesSelectionType({
    count: 2,
    rows: [{ key: 'type', value: null, mixed: true }],
  }), { type: null, mixed: true });
  assert.deepEqual(quickPropertiesSelectionType({ count: 1, rows: [] }), { type: null, mixed: false });
});

test('the Customize dialog reads, writes, reads back and keeps real boundaries neutral', async () => {
  const dialog = await readModule('components/QuickPropertiesCustomizeDialog.tsx');
  assert.ok(dialog.includes('readSettings(invoke)'));
  assert.ok(dialog.includes('writeSetting(invoke, QUICK_PROPERTIES_CUSTOMIZATION_SETTING, payload)'));
  assert.ok(dialog.includes('quickPropertiesCustomizationPayload(projection, draft)'));
  assert.ok(dialog.includes('sameQuickPropertiesCustomizationConfig(intended, saved)'));
  assert.ok(dialog.includes('quickPropertiesCustomizationFromSettings(read.settings)'));
  assert.ok(dialog.includes('resetQuickPropertiesGeneralOverrides(projection, draft)'));
  assert.ok(dialog.includes('restoreDefaultQuickPropertiesDraft(projection)'));
  assert.ok(dialog.includes('quickPropertiesCustomizationDraft'));
  // Failure keeps the dialog open and shows the host's text.
  assert.ok(dialog.includes("t('quick_properties.customize.save_failed', { reason: result.code })"));
  assert.ok(dialog.includes('setError('));
  assert.ok(dialog.includes('role="alert"'));
  // Unmodelled items stay disabled with only the short neutral tooltip; the
  // implementation notes and long pending paragraphs are gone from the body.
  assert.ok(dialog.includes('data-unavailable="true"'));
  assert.ok(dialog.includes("title={t('quick_properties.customize.unavailable')}"));
  assert.equal(dialog.includes('data-pending'), false);
  assert.equal(dialog.includes("t('quick_properties.customize.note')"), false);
  assert.equal(dialog.includes("t('quick_properties.customize.block_custom_pending')"), false);
  assert.equal(dialog.includes("t('quick_properties.customize.sync_pending')"), false);
  assert.equal(dialog.includes("t('quick_properties.customize.cui_pending')"), false);
  assert.ok(dialog.includes('<input type="checkbox" disabled />'));
  assert.equal(dialog.includes('CUILOAD'), false);
  // Edit Object Type List dialog: real supported types, OK/Cancel.
  assert.ok(dialog.includes("t('quick_properties.customize.edit_object_type_list')"));
  assert.ok(dialog.includes('data-testid="quick-properties-object-types"'));
  assert.ok(dialog.includes('applyObjectTypes'));
  assert.ok(dialog.includes("t('dialog.options.ok')"));
  // Restore Default is the two-choice confirmation with the always-restore
  // checkbox left disabled (no persistence model is invented).
  assert.ok(dialog.includes('data-testid="quick-properties-restore"'));
  assert.ok(dialog.includes("t('quick_properties.customize.restore_title')"));
  assert.ok(dialog.includes("t('quick_properties.customize.restore_confirm_yes')"));
  assert.ok(dialog.includes("t('quick_properties.customize.restore_confirm_no')"));
  assert.ok(dialog.includes("t('quick_properties.customize.restore_always')"));
  assert.ok(dialog.includes('restoreDefaultQuickPropertiesDraft(projection)'));
  const css = await readModule('components/quick-properties-customize.css');
  assert.ok(css.includes('quick-properties-customize__backdrop'));
  assert.ok(css.includes('quick-properties-object-types'));
  assert.ok(css.includes('quick-properties-restore'));
  // The palette mounts the dialog and no longer disables Customize.
  const palette = await readModule('components/PropertiesPalette.tsx');
  assert.ok(palette.includes("statusQuickPropertiesCustomization(shell.status)"));
  assert.ok(palette.includes('quickPropertiesView(fullView, quickRowLimit, quickCustomization)'));
  assert.ok(palette.includes('setQuickCustomizeOpen(true)'));
  // No hardcoded CJK in the new/changed UI modules.
  for (const module of [
    'components/QuickPropertiesCustomizeDialog.tsx',
    'properties/quick-properties-custom.ts',
    'properties/quick-properties-auto.ts',
    'properties/quick-properties.ts',
    'properties/quick-properties-panel.ts',
  ]) {
    const source = await readModule(module);
    assert.equal(/[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/.test(source), false, module);
  }
});

test('the new Quick Properties customization keys exist in both catalogs and avoid forbidden vendor copy', async () => {
  const keys = [
    'quick_properties.customize.title',
    'quick_properties.customize.objects',
    'quick_properties.customize.edit_object_type_list',
    'quick_properties.customize.no_object_types',
    'quick_properties.customize.properties',
    'quick_properties.customize.general',
    'quick_properties.customize.general_note',
    'quick_properties.customize.reset_overrides',
    'quick_properties.customize.restore_default',
    'quick_properties.customize.restore_title',
    'quick_properties.customize.restore_confirm',
    'quick_properties.customize.restore_confirm_yes',
    'quick_properties.customize.restore_confirm_no',
    'quick_properties.customize.restore_lost_note',
    'quick_properties.customize.restore_always',
    'quick_properties.customize.block_custom_title',
    'quick_properties.customize.sync_rollover',
    'quick_properties.customize.unavailable',
    'quick_properties.customize.loading',
    'quick_properties.customize.rejected',
    'quick_properties.customize.save',
    'quick_properties.customize.save_failed',
    'quick_properties.customize.readback_mismatch',
  ];
  for (const key of keys) {
    for (const [name, catalog] of [['en', en], ['zh-CN', zh]]) {
      assert.equal(typeof catalog[key], 'string', `${name} missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${name} empty ${key}`);
      assert.equal(/AutoCAD|2024/.test(catalog[key]), false, `${name} ${key} has forbidden copy`);
      assert.equal(
        /this build|本构建|CUIx|preference\.json|not modelled|未建模|reference implementation|参考实现/i
          .test(catalog[key]),
        false,
        `${name} ${key} has development commentary`,
      );
    }
  }
  // Keys removed with the development notes are gone from both catalogs.
  for (const key of [
    'quick_properties.customize.note',
    'quick_properties.customize.block_custom_pending',
    'quick_properties.customize.sync_pending',
    'quick_properties.customize.cui_pending',
    'quick_properties.customize.edit_properties',
    'quick_properties.customize_short',
    'quick_properties.customize_pending',
  ]) {
    assert.equal(en[key], undefined, key);
    assert.equal(zh[key], undefined, key);
  }
  // Every supported type in the host projection has a localized label in both
  // catalogs; an unknown type stays raw (no invented label).
  for (const type of supportedTypes) {
    const key = quickPropertiesTypeLabelKey(type);
    assert.ok(key !== null, type);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
  }
  assert.equal(quickPropertiesTypeLabelKey('NoSuchEntity'), null);
  const dialogCopyKeys = [
    'quick_properties.customize.unavailable',
    'quick_properties.customize.restore_confirm',
    'quick_properties.customize.restore_title',
  ];
  for (const key of dialogCopyKeys) {
    assert.equal(/AutoCAD|2024/.test(en[key]), false, key);
    assert.equal(/AutoCAD|2024/.test(zh[key]), false, key);
  }
  // The short neutral status word stays short.
  assert.equal(en['quick_properties.customize.unavailable'], 'Unavailable');
  assert.equal(zh['quick_properties.customize.unavailable'], '当前不可用');
});

test('QPMODE and QPLOCATION descriptions describe saved user preferences, not implementation', () => {
  for (const key of ['system_variables.desc.qpmode', 'system_variables.desc.qplocation']) {
    for (const [name, catalog] of [['en', en], ['zh-CN', zh]]) {
      assert.equal(typeof catalog[key], 'string', `${name} missing ${key}`);
      assert.equal(/AutoCAD|2024/.test(catalog[key]), false, `${name} ${key}`);
      assert.equal(
        /registry|session-only|reference implementation|本构建|注册表|参考实现|会话级|仅会话/i
          .test(catalog[key]),
        false,
        `${name} ${key} has stale implementation copy`,
      );
    }
  }
  assert.match(en['system_variables.desc.qpmode'], /Saved with your user preferences/);
  assert.match(zh['system_variables.desc.qpmode'], /随用户偏好保存/);
  assert.match(en['system_variables.desc.qpmode'], /-32768 to 32767/);
  assert.match(zh['system_variables.desc.qpmode'], /-32768 至 32767/);
  assert.match(en['system_variables.desc.qplocation'], /Saved with your user preferences/);
  assert.match(zh['system_variables.desc.qplocation'], /随用户偏好保存/);
});
