// QPMODE/QPLOCATION status contract, Quick Properties automatic display state
// machine and the Drafting Settings Quick Properties / Selection Cycling /
// Dynamic Input page alignment.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  QP_LOCATION_CURSOR,
  QP_LOCATION_STATIC,
  QP_MODE_MAX,
  QP_MODE_MIN,
  qpModeAutoEnabled,
  statusQpLocation,
  statusQpMode,
} from '../src/cad/cad-status-shape.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import {
  initialQuickPropertiesAutoState,
  manualCloseQuickProperties,
  manualOpenQuickProperties,
  quickPropertiesAutoEligible,
  quickPropertiesAutoVisible,
  quickPropertiesSelectionKey,
  quickPropertiesVisible,
  withQuickPropertiesStatus,
} from '../src/properties/quick-properties-auto.ts';
import {
  closeQuickPropertiesPanel,
  openQuickPropertiesPanel,
  quickPropertiesPanelSnapshot,
  resetQuickPropertiesPanel,
  syncQuickPropertiesStatus,
} from '../src/properties/quick-properties-panel.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const empty = {
  documentLabel: null, entityCount: null, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true,
  snapGridEnabled: false, snapSpacing: 10, orthoEnabled: false, iblEnabled: false,
  canSave: false, canPlot: false, canFit: false, backend: null, adapter: null,
  camera: null, importCount: 0, frameCount: 0, cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

const selectionA = {
  count: 1,
  empty: false,
  rows: [
    { key: 'id', value: '1', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] },
    { key: 'type', value: 'AcDbLine', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] },
  ],
  mixedKeys: [],
};

const selectionB = {
  count: 1,
  empty: false,
  rows: [
    { key: 'id', value: '2', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] },
    { key: 'type', value: 'AcDbLine', group: 'entity', mixed: false, editable: false, kind: 'text', options: [] },
  ],
  mixedKeys: [],
};

// The host-owned customization projection shape used by the QPMODE=2 tests:
// AcDbLine is enabled, AcDbCircle is disabled (absent from `types`), and
// AcDbUnknown is outside supportedTypes.
const customization = {
  general: ['layer', 'color', 'linetype', 'lineweight', 'transparency'],
  types: { AcDbLine: ['layer', 'color', 'start', 'end', 'length'] },
  supportedTypes: ['AcDbLine', 'AcDbCircle'],
  candidateKeys: [
    'layer', 'color', 'linetype', 'lineweight', 'transparency',
    'start', 'end', 'center', 'length',
  ],
  generalKeys: ['layer', 'color', 'linetype', 'lineweight', 'transparency'],
  rejected: false,
};

test('statusQpMode and statusQpLocation tolerate older hosts and validate strictly', () => {
  for (const status of [null, undefined, {}, { qpMode: undefined }, { qpMode: null },
    { qpMode: '1' }, { qpMode: 1.5 }, { qpMode: 32768 }, { qpMode: -32769 },
    { qpMode: Number.NaN }, { qpMode: Number.POSITIVE_INFINITY }]) {
    assert.equal(statusQpMode(status), null);
  }
  for (const mode of [QP_MODE_MIN, -5, -1, 0, 1, 2, QP_MODE_MAX]) {
    assert.equal(statusQpMode({ qpMode: mode }), mode);
  }
  for (const status of [null, undefined, {}, { qpLocation: null }, { qpLocation: '0' },
    { qpLocation: 2 }, { qpLocation: -1 }, { qpLocation: 1.5 }]) {
    assert.equal(statusQpLocation(status), null);
  }
  assert.equal(statusQpLocation({ qpLocation: QP_LOCATION_CURSOR }), 0);
  assert.equal(statusQpLocation({ qpLocation: QP_LOCATION_STATIC }), 1);
  // QPMODE 1 and 2 are the auto-eligible positive modes; 2 is additionally
  // gated at runtime by the local customization and the selected object type.
  assert.equal(qpModeAutoEnabled(-1), false);
  assert.equal(qpModeAutoEnabled(0), false);
  assert.equal(qpModeAutoEnabled(1), true);
  assert.equal(qpModeAutoEnabled(2), true);
});

test('parseCadStatus validates cad_status.qpMode and qpLocation strictly and optionally', () => {
  assert.equal(parseCadStatus(empty), empty, 'older host payloads still parse');
  for (const qpMode of [-32768, -1, 0, 1, 2, 32767]) {
    const value = { ...empty, qpMode, qpLocation: qpMode >= 0 ? 1 : 0 };
    const parsed = parseCadStatus(value);
    assert.equal(parsed.qpMode, qpMode);
    assert.equal(parsed.qpLocation, qpMode >= 0 ? 1 : 0);
  }
  for (const qpMode of [-32769, 32768, 1.5, '1', null, Number.NaN,
    Number.POSITIVE_INFINITY]) {
    assert.throws(() => parseCadStatus({ ...empty, qpMode }), /CAD_STATUS_INVALID/,
      `qpMode ${String(qpMode)}`);
  }
  for (const qpLocation of [-1, 2, 0.5, '0', null, Number.NaN]) {
    assert.throws(() => parseCadStatus({ ...empty, qpLocation }), /CAD_STATUS_INVALID/,
      `qpLocation ${String(qpLocation)}`);
  }
  // The additive `uiConfig` block is optional (older hosts omit it) but strict
  // when present.
  const quickProperties = { quadrant: 'top-right', distancePx: 50, autoCollapse: false, minRows: 3 };
  assert.deepEqual(parseCadStatus({ ...empty, uiConfig: { quickProperties } }).uiConfig,
    { quickProperties });
  for (const uiConfig of [
    null, 'x', [], {}, { quickProperties: null }, { quickProperties: { ...quickProperties, quadrant: 'Top-Right' } },
    { quickProperties: { ...quickProperties, distancePx: 401 } },
    { quickProperties: { ...quickProperties, distancePx: -1 } },
    { quickProperties: { ...quickProperties, distancePx: 1.5 } },
    { quickProperties: { ...quickProperties, autoCollapse: 1 } },
    { quickProperties: { ...quickProperties, minRows: 0 } },
    { quickProperties: { ...quickProperties, minRows: 31 } },
  ]) {
    assert.throws(() => parseCadStatus({ ...empty, uiConfig }), /CAD_STATUS_INVALID/,
      JSON.stringify(uiConfig));
  }
  // selectionKey is optional but must be a non-empty string when present.
  assert.equal(parseCadStatus({ ...empty, selectionKey: '1:' }).selectionKey, '1:');
  for (const selectionKey of ['', 1, null, {}, []]) {
    assert.throws(() => parseCadStatus({ ...empty, selectionKey }), /CAD_STATUS_INVALID/,
      `selectionKey ${String(selectionKey)}`);
  }
});

test('the selection key is stable, distinguishes objects and is null without a selection', () => {
  assert.equal(quickPropertiesSelectionKey(null), null);
  assert.equal(quickPropertiesSelectionKey({ count: 0, rows: [] }), null);
  assert.equal(quickPropertiesSelectionKey({ count: -1, rows: [] }), null);
  assert.equal(quickPropertiesSelectionKey({ count: 1.5, rows: [] }), null);
  const a = quickPropertiesSelectionKey(selectionA);
  assert.equal(typeof a, 'string');
  assert.equal(quickPropertiesSelectionKey(selectionA), a, 'same selection is stable');
  const b = quickPropertiesSelectionKey(selectionB);
  assert.notEqual(a, b, 'different entity ids are different selections');
  // The host's selectionKey wins and ignores property value edits.
  const edited = {
    ...selectionA,
    rows: selectionA.rows.map(row => (row.key === 'type' ? { ...row, value: 'circle' } : row)),
  };
  assert.equal(quickPropertiesSelectionKey(selectionA, '1:'), '1:');
  assert.equal(quickPropertiesSelectionKey(edited, '1:'), '1:');
  assert.notEqual(quickPropertiesSelectionKey(edited), a);
});

test('QPMODE > 0 auto-shows on selection, clears with the selection and keeps manual opens', () => {
  let state = initialQuickPropertiesAutoState();
  assert.equal(quickPropertiesVisible(state), false);
  assert.equal(quickPropertiesAutoVisible(state), false);
  // QPMODE <= 0 never auto-shows; manual open still works.
  state = withQuickPropertiesStatus(state, 0, 'A');
  assert.equal(quickPropertiesAutoVisible(state), false);
  assert.equal(quickPropertiesVisible(state), false);
  state = manualOpenQuickProperties(state);
  assert.equal(quickPropertiesVisible(state), true);
  state = withQuickPropertiesStatus(state, 0, null);
  assert.equal(quickPropertiesVisible(state), true, 'manual open survives selection clear');
  state = manualCloseQuickProperties(state);
  assert.equal(quickPropertiesVisible(state), false);
  // Negative QPMODE is stored but behaves as off; QPMODE 2 is stored but does
  // not auto-show without a CUI object list.
  assert.equal(quickPropertiesAutoEligible(-1), false);
  assert.equal(quickPropertiesAutoEligible(1), true);
  // QPMODE 2 without a host customization projection (an older host) stays off.
  assert.equal(quickPropertiesAutoEligible(2), false);
  // With the projection: an enabled type with keys auto-shows; a disabled,
  // unsupported or mixed selection does not.
  assert.equal(quickPropertiesAutoEligible(2, customization, 'AcDbLine', false), true);
  assert.equal(quickPropertiesAutoEligible(2, customization, 'AcDbCircle', false), false);
  assert.equal(quickPropertiesAutoEligible(2, customization, 'AcDbUnknown', false), false);
  assert.equal(quickPropertiesAutoEligible(2, customization, null, true), false);
  assert.equal(quickPropertiesAutoEligible(2, customization, null, false), false);
  assert.equal(quickPropertiesAutoEligible(2, null, 'AcDbLine', false), false);

  // QPMODE 1 with a real selection shows automatically; clearing hides it.
  let auto = withQuickPropertiesStatus(initialQuickPropertiesAutoState(), 1, 'A');
  assert.equal(quickPropertiesAutoVisible(auto), true);
  assert.equal(quickPropertiesVisible(auto), true);
  auto = withQuickPropertiesStatus(auto, 1, null);
  assert.equal(quickPropertiesAutoVisible(auto), false);
  assert.equal(quickPropertiesVisible(auto), false);
  // QPMODE 2 (CUI-supported) cannot be evaluated here and stays off.
  const two = withQuickPropertiesStatus(initialQuickPropertiesAutoState(), 2, 'A');
  assert.equal(quickPropertiesAutoVisible(two), false);
  // With a projection and an enabled type, QPMODE 2 auto-shows.
  const twoEnabled = withQuickPropertiesStatus(
    initialQuickPropertiesAutoState(), 2, 'A',
    { customization, selectionType: 'AcDbLine', selectionTypeMixed: false },
  );
  assert.equal(quickPropertiesAutoVisible(twoEnabled), true);
  // Mixed-type selection (type row mixed, no single type) does not auto-show.
  const twoMixed = withQuickPropertiesStatus(
    initialQuickPropertiesAutoState(), 2, 'A',
    { customization, selectionType: null, selectionTypeMixed: true },
  );
  assert.equal(quickPropertiesAutoVisible(twoMixed), false);
  // Disabling the selected type or dropping its keys hides the automatic palette.
  const disabled = withQuickPropertiesStatus(
    twoEnabled, 2, 'A',
    {
      customization: { ...customization, types: {} },
      selectionType: 'AcDbLine',
      selectionTypeMixed: false,
    },
  );
  assert.equal(quickPropertiesAutoVisible(disabled), false);
  const noKeys = withQuickPropertiesStatus(
    twoEnabled, 2, 'A',
    {
      customization: { ...customization, types: { AcDbLine: [] } },
      selectionType: 'AcDbLine',
      selectionTypeMixed: false,
    },
  );
  assert.equal(quickPropertiesAutoVisible(noKeys), false);
});

test('manual close dismisses only the current selection; a new selection reopens', () => {
  let state = withQuickPropertiesStatus(initialQuickPropertiesAutoState(), 1, 'A');
  assert.equal(quickPropertiesVisible(state), true);
  state = manualCloseQuickProperties(state);
  assert.equal(quickPropertiesVisible(state), false);
  assert.equal(state.dismissedSelectionKey, 'A');
  // An unchanged selection re-syncs without reopening the palette.
  const polled = withQuickPropertiesStatus(state, 1, 'A');
  assert.equal(polled, state, 'unchanged status is a no-op');
  assert.equal(quickPropertiesVisible(polled), false);
  // A new selection clears the dismissal and shows automatically.
  const next = withQuickPropertiesStatus(state, 1, 'B');
  assert.equal(next.dismissedSelectionKey, null);
  assert.equal(quickPropertiesVisible(next), true);
  // Toggling QPMODE off and back on also clears the dismissal.
  const off = withQuickPropertiesStatus(state, 0, 'A');
  assert.equal(off.dismissedSelectionKey, null);
  const on = withQuickPropertiesStatus(off, 1, 'A');
  assert.equal(quickPropertiesVisible(on), true);
});

test('the store folds status into visibility and keeps manual opens independent', () => {
  resetQuickPropertiesPanel();
  assert.equal(quickPropertiesPanelSnapshot(), false);
  // QPMODE 1 + non-empty real selection -> auto visible.
  syncQuickPropertiesStatus({ qpMode: 1, selection: selectionA });
  assert.equal(quickPropertiesPanelSnapshot(), true);
  // Clearing the selection hides the automatic palette.
  syncQuickPropertiesStatus({ qpMode: 1, selection: empty.selection });
  assert.equal(quickPropertiesPanelSnapshot(), false);
  // QPMODE 2 does not auto-show without a CUI object list; manual open works.
  syncQuickPropertiesStatus({ qpMode: 2, selection: selectionA });
  assert.equal(quickPropertiesPanelSnapshot(), false);
  // QPMODE 2 with the host customization projection auto-shows for the
  // enabled, single AcDbLine type.
  syncQuickPropertiesStatus({
    qpMode: 2, selection: selectionA,
    uiConfig: { quickPropertiesCustomization: customization },
  });
  assert.equal(quickPropertiesPanelSnapshot(), true);
  // Clearing the selection hides the automatic palette again.
  syncQuickPropertiesStatus({
    qpMode: 2, selection: empty.selection,
    uiConfig: { quickPropertiesCustomization: customization },
  });
  assert.equal(quickPropertiesPanelSnapshot(), false);
  resetQuickPropertiesPanel();
  openQuickPropertiesPanel();
  assert.equal(quickPropertiesPanelSnapshot(), true);
  closeQuickPropertiesPanel();
  assert.equal(quickPropertiesPanelSnapshot(), false);
  // QPMODE 1 auto-shows; manual close is keyed to the selection.
  syncQuickPropertiesStatus({ qpMode: 1, selection: selectionA });
  assert.equal(quickPropertiesPanelSnapshot(), true);
  // Manual close is keyed to the selection: same selection stays closed,
  // another selection opens automatically.
  closeQuickPropertiesPanel();
  assert.equal(quickPropertiesPanelSnapshot(), false);
  syncQuickPropertiesStatus({ qpMode: 1, selection: selectionA });
  assert.equal(quickPropertiesPanelSnapshot(), false);
  syncQuickPropertiesStatus({ qpMode: 1, selection: selectionB });
  assert.equal(quickPropertiesPanelSnapshot(), true);
  // QPMODE 0 with no selection: manual open still works and is not hidden by
  // a selection clear.
  syncQuickPropertiesStatus({ qpMode: 0, selection: empty.selection });
  assert.equal(quickPropertiesPanelSnapshot(), false);
  openQuickPropertiesPanel();
  assert.equal(quickPropertiesPanelSnapshot(), true);
  syncQuickPropertiesStatus({ qpMode: 0, selection: empty.selection });
  assert.equal(quickPropertiesPanelSnapshot(), true);
  closeQuickPropertiesPanel();
  assert.equal(quickPropertiesPanelSnapshot(), false);
  // An older host without qpMode never auto-shows.
  resetQuickPropertiesPanel();
  syncQuickPropertiesStatus({ selection: selectionA });
  assert.equal(quickPropertiesPanelSnapshot(), false);
  resetQuickPropertiesPanel();
});

test('a property edit on the same host selection identity keeps a keyed dismissal', () => {
  resetQuickPropertiesPanel();
  syncQuickPropertiesStatus({ qpMode: 1, selection: selectionA, selectionKey: '1:' });
  assert.equal(quickPropertiesPanelSnapshot(), true);
  closeQuickPropertiesPanel();
  assert.equal(quickPropertiesPanelSnapshot(), false);
  // Same selection identity with edited property rows must not reopen.
  const edited = {
    qpMode: 1,
    selection: {
      ...selectionA,
      rows: selectionA.rows.map(row => (row.key === 'type' ? { ...row, value: 'circle' } : row)),
    },
    selectionKey: '1:',
  };
  syncQuickPropertiesStatus(edited);
  assert.equal(quickPropertiesPanelSnapshot(), false);
  // A different entity identity is a new selection and shows automatically.
  syncQuickPropertiesStatus({ qpMode: 1, selection: selectionB, selectionKey: '2:' });
  assert.equal(quickPropertiesPanelSnapshot(), true);
  resetQuickPropertiesPanel();
});

test('the Quick Properties page wires real QPMODE controls and disables unmodelled fields', async () => {
  const component = [
    await readModule('components/DraftingSettingsDialog.tsx'),
    await readModule('components/drafting-settings-quick-properties-tab.tsx'),
  ].join('\n');
  // Real writes only through the command funnel.
  assert.ok(component.includes("shell.canCommand('SETVAR QPMODE 0')"));
  assert.ok(component.includes('`SETVAR QPMODE ${next ? 1 : 0}`'));
  assert.ok(component.includes("await runCommand('SETVAR QPMODE 1')"));
  assert.ok(component.includes('statusQpMode(status)'));
  assert.ok(component.includes('statusQpLocation(status)'));
  assert.ok(component.includes('checked={qpOn}'));
  assert.ok(component.includes('checked={qpMode === 1}'));
  assert.ok(component.includes('checked={qpMode === 2}'));
  assert.ok(component.includes('checked={qpLocation === 0}'));
  assert.ok(component.includes('checked={qpLocation === 1}'));
  assert.ok(component.includes('drafting-settings__group-box'));
  assert.ok(component.includes("t('drafting_settings.qp.palette_behavior')"));
  // Only objects with specified properties is a real QPMODE 2 writer now,
  // gated by the host's local customization projection rather than pending.
  assert.ok(component.includes('statusQuickPropertiesCustomization(status)'));
  assert.ok(component.includes("await runCommand('SETVAR QPMODE 2')"));
  assert.ok(component.includes('qpSpecifiedDisabled'));
  // Palette Display is disabled while the palette display switch is off;
  // the specified-objects option also needs the customization projection.
  assert.ok(component.includes('disabled={qpDisabled || !qpOn}'));
  assert.ok(component.includes('qpSpecifiedDisabled = qpDisabled || !qpOn || qpCustomization === null'));
  // Palette Location: Cursor-dependent and Static are live QPLOCATION
  // writers; Quadrant and Distance in pixels stay disabled placeholders.
  assert.ok(component.includes("shell.canCommand('SETVAR QPLOCATION 0')"));
  assert.ok(component.includes('`SETVAR QPLOCATION ${location}`'));
  assert.ok(component.includes('selectQuickPropertiesLocation(location)'));
  assert.ok(component.includes('onSelectLocation(0)'));
  assert.ok(component.includes('onSelectLocation(1)'));
  assert.ok(component.includes('checked={qpLocation === 0}'));
  assert.ok(component.includes('checked={qpLocation === 1}'));
  assert.ok(component.includes('id="drafting-settings-qp-cursor-dependent"'));
  assert.ok(component.includes('id="drafting-settings-qp-static"'));
  assert.ok(component.includes('id="drafting-settings-qp-quadrant"'));
  assert.ok(component.includes('id="drafting-settings-qp-distance"'));
  assert.ok(component.includes('QUICK_PROPERTIES_QUADRANT_OPTIONS.map'));
  assert.ok(component.includes('DEFAULT_QUICK_PROPERTIES_CONFIG.quadrant'));
  assert.ok(component.includes('id="drafting-settings-qp-collapse"'));
  assert.ok(component.includes('id="drafting-settings-qp-min-rows"'));
  assert.ok(component.includes("'qpQuadrant'"));
  assert.ok(component.includes("'qpDistancePx'"));
  assert.ok(component.includes("'qpAutoCollapse'"));
  assert.ok(component.includes("'qpMinRows'"));
  // The Selection Cycling page is a separate real control now; the Quick
  // Properties page still owns no SELECTIONCYCLING write of its own.
  assert.equal(component.includes('selectionCyclingAllowCommand'), true);
  // Official QP field order.
  const qpOrder = [
    'drafting_settings.qp.display_on_selection',
    'drafting_settings.qp.palette_display',
    'drafting_settings.qp.all_objects',
    'drafting_settings.qp.specified_properties',
    'drafting_settings.qp.palette_location',
    'drafting_settings.qp.cursor_dependent',
    'drafting_settings.qp.quadrant',
    'drafting_settings.qp.distance_pixels',
    'drafting_settings.qp.static',
    'drafting_settings.qp.palette_behavior',
    'drafting_settings.qp.collapse_automatically',
    'drafting_settings.qp.minimum_rows',
  ];
  const qpPositions = qpOrder.map(key => component.indexOf(`'${key}'`));
  assert.equal(qpPositions.every(index => index >= 0), true, 'every QP field is rendered');
  assert.deepEqual(qpPositions, [...qpPositions].sort((a, b) => a - b),
    'Quick Properties page keeps the official order');
});

test('Selection Cycling has one real Allow switch and the official pending fields', async () => {
  const component = [
    await readModule('components/DraftingSettingsDialog.tsx'),
    await readModule('components/drafting-settings-selection-cycling-tab.tsx'),
  ].join('\n');
  const order = [
    'drafting_settings.sc.allow',
    'drafting_settings.sc.group',
    'drafting_settings.sc.list_box',
    'drafting_settings.sc.cursor_dependent',
    'drafting_settings.sc.quadrant',
    'drafting_settings.sc.distance_pixels',
    'drafting_settings.sc.static',
    'drafting_settings.sc.show_title_bar',
  ];
  const positions = order.map(key => component.indexOf(`'${key}'`));
  assert.equal(positions.every(index => index >= 0), true, 'every SC field is rendered');
  assert.deepEqual(positions, [...positions].sort((a, b) => a - b));
  assert.ok(component.includes('id="drafting-settings-sc-allow"'));
  // The Allow switch is real: its checked state is the host-reported value and
  // its change writes the ordinary `SETVAR SELECTIONCYCLING` line.
  assert.ok(component.includes('checked={scOn}'));
  assert.ok(component.includes('selectionCyclingAllowCommand(selectionCycling.value, next)'));
  // The list box, its placement and the title bar stay disabled placeholders.
  assert.ok(component.includes('id="drafting-settings-sc-list-box"'));
  assert.ok(component.includes('id="drafting-settings-sc-title-bar"'));
  assert.ok(component.includes('defaultValue="bottom-right"'));
  assert.ok(component.includes('value="25"'));
  assert.ok(component.includes('drafting-settings__group-box'));
  assert.ok(component.includes("t('drafting_settings.unavailable')"));
  assert.ok(component.includes('disabled'));
  assert.ok(component.includes('data-pending="true"'));
  assert.ok(component.includes('title={reason}'));
  assert.equal(component.includes('sc.status'), false);
  assert.equal(component.includes('pending_behavior'), false);
});

test('Dynamic Input keeps the three real switches and renders official placeholders in order', async () => {
  const component = [
    await readModule('components/DraftingSettingsDialog.tsx'),
    await readModule('components/drafting-settings-dynamic-input-tab.tsx'),
  ].join('\n');
  assert.ok(component.includes('checked={pointerInput}'));
  assert.ok(component.includes('checked={dimensionInput}'));
  assert.ok(component.includes('checked={dynamicPrompt}'));
  assert.ok(component.includes("writeInteraction('dynMode'"));
  assert.ok(component.includes("writeInteraction('dynamicPrompt'"));
  const order = [
    'drafting_settings.dynamic_pointer',
    'drafting_settings.dynamic_dimension',
    'drafting_settings.dyn.pointer_preview',
    'drafting_settings.dyn.dimension_preview',
    'drafting_settings.dyn.dynamic_prompts',
    'drafting_settings.dynamic_prompts',
    'drafting_settings.dyn.additional_tips',
    'drafting_settings.dyn.tooltip_appearance',
  ];
  const positions = order.map(key => component.indexOf(`'${key}'`));
  assert.equal(positions.every(index => index >= 0), true, 'every DI field is rendered');
  assert.deepEqual(positions, [...positions].sort((a, b) => a - b),
    'Dynamic Input keeps the official field order');
  assert.ok(component.includes('id="drafting-settings-dyn-tips"'));
  assert.ok(component.includes("t('drafting_settings.dyn.settings')"));
  assert.ok(component.includes('data-pending="true"'));
  assert.ok(component.includes('drafting-settings__two-columns'));
  assert.ok(component.includes('drafting-settings__preview'));
  assert.ok(component.includes("t('drafting_settings.unavailable')"));
  assert.equal(component.includes('dyn.pending'), false);
});

test('the new Quick Properties/Drafting Settings keys exist in both catalogs', async () => {
  const component = [
    await readModule('components/DraftingSettingsDialog.tsx'),
    await readModule('components/drafting-settings-fields.ts'),
    await readModule('components/drafting-settings-quick-properties-tab.tsx'),
    await readModule('components/drafting-settings-selection-cycling-tab.tsx'),
    await readModule('components/drafting-settings-dynamic-input-tab.tsx'),
  ].join('\n');
  const keys = [
    'drafting_settings.qp.unavailable',
    'drafting_settings.qp.display_on_selection',
    'drafting_settings.qp.palette_display',
    'drafting_settings.qp.all_objects',
    'drafting_settings.qp.specified_properties',
    'drafting_settings.qp.palette_location',
    'drafting_settings.qp.cursor_dependent',
    'drafting_settings.qp.quadrant',
    'drafting_settings.qp.distance_pixels',
    'drafting_settings.qp.static',
    'drafting_settings.qp.palette_behavior',
    'drafting_settings.qp.collapse_automatically',
    'drafting_settings.qp.minimum_rows',
    'drafting_settings.qp.quadrant.top_right',
    'drafting_settings.qp.quadrant.top_left',
    'drafting_settings.qp.quadrant.bottom_right',
    'drafting_settings.qp.quadrant.bottom_left',
    'drafting_settings.error.qp_distance_invalid',
    'drafting_settings.error.qp_min_rows_invalid',
    'drafting_settings.sc.allow',
    'drafting_settings.sc.group',
    'drafting_settings.sc.list_box',
    'drafting_settings.sc.cursor_dependent',
    'drafting_settings.sc.quadrant',
    'drafting_settings.sc.distance_pixels',
    'drafting_settings.sc.static',
    'drafting_settings.sc.show_title_bar',
    'drafting_settings.dyn.pointer_preview',
    'drafting_settings.dyn.dimension_preview',
    'drafting_settings.dyn.dynamic_prompts',
    'drafting_settings.dyn.settings',
    'drafting_settings.dyn.additional_tips',
    'drafting_settings.dyn.tooltip_appearance',
  ];
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh empty ${key}`);
    assert.ok(component.includes(key), `component does not reference ${key}`);
  }
  assert.equal(en['drafting_settings.qp.display_on_selection'],
    'Display the Quick Properties Palette on selection (CTRL+SHIFT+P)');
  assert.equal(en['drafting_settings.qp.all_objects'], 'All objects');
  assert.equal(en['drafting_settings.qp.cursor_dependent'], 'Cursor-dependent');
  assert.equal(en['drafting_settings.qp.static'], 'Static');
  assert.equal(en['drafting_settings.sc.allow'], 'Allow selection cycling');
  assert.equal(en['drafting_settings.sc.show_title_bar'], 'Show title bar');
  assert.equal(en['drafting_settings.dyn.tooltip_appearance'], 'Drafting Tooltip Appearance...');
});

test('the automatic display modules carry no hardcoded CJK and Workspace mounts the hook', async () => {
  for (const module of [
    'components/DraftingSettingsDialog.tsx',
    'components/drafting-settings-dynamic-input-tab.tsx',
    'components/drafting-settings-quick-properties-tab.tsx',
    'components/drafting-settings-selection-cycling-tab.tsx',
    'properties/quick-properties-auto.ts',
    'properties/use-quick-properties-auto.ts',
    'properties/quick-properties-panel.ts',
  ]) {
    const source = await readModule(module);
    assert.equal(/[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/.test(source), false, module);
  }
  const workspace = await readModule('components/Workspace.tsx');
  assert.ok(workspace.includes('useQuickPropertiesAuto(shell.status)'));
  assert.ok(workspace.includes("from '../properties/use-quick-properties-auto.ts'"));
  assert.ok(workspace.includes('useQuickPropertiesOpen()'));
  const hook = await readModule('properties/use-quick-properties-auto.ts');
  assert.ok(hook.includes('syncQuickPropertiesStatus(status)'));
});
