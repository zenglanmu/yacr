// Split out of `dimension-style.test.ts` (piece 3) to keep both files within the 500-line gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { dimStylesOf } from '../src/cad/cad-status-shape.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  DIM_STYLE_BOOLEAN_FIELDS,
  DIM_STYLE_ALL_FIELDS,
  DIM_STYLE_FIELD_VARIABLES,
  DIM_STYLE_FIELDS,
  DIM_STYLE_LIST_FILTERS,
  DIM_STYLE_PREVIEW_FIELDS,
  DIM_STYLE_ARC_LENGTH_SYMBOL_OPTIONS,
  DIM_STYLE_FRACTION_FORMAT_OPTIONS,
  DIM_STYLE_SELECT_FIELDS,
  DIM_STYLE_UNIT_FORMAT_OPTIONS,
  currentDimensionStyle,
  dimensionStyleRows,
  dimStyleApplyCenterMarkKind,
  dimStyleApplyFitOption,
  dimStyleApplyTextAlignment,
  dimStyleCenterMarkKind,
  dimStyleDeleteBlockReason,
  dimStyleDeleteCommand,
  dimStyleDeleteReasonKey,
  dimStyleDraft,
  dimStyleFieldDescriptionKey,
  dimStyleFieldErrorKey,
  dimStyleFieldInputMode,
  dimStyleFieldKind,
  dimStyleFieldLabelKey,
  dimStyleFitOption,
  dimStyleIsStandard,
  dimStyleListFilterPending,
  dimStyleUsageCountsKnown,
  dimStyleModifyCommand,
  dimStyleModifyPlan,
  dimStyleNameErrorKey,
  dimStyleNewCommand,
  dimStyleRenameCommand,
  dimStyleSetCommand,
  dimStyleTextAlignment,
  filterDimStyleRows,
  isDimensionStyleDialogCommand,
} from '../src/properties/dimension-style.ts';
import {
  DIM_STYLE_LAYOUT_FIELDS,
  DIM_STYLE_PENDING_ENTRIES,
  DIM_STYLE_TAB_LAYOUT,
  DIM_STYLE_TABS,
  dimStyleFieldGroup,
  dimStyleFieldTab,
  dimStyleTabFields,
  dimStyleTabLayout,
  dimStyleTabPending,
} from '../src/properties/dimension-style-layout.ts';
import {
  dimStyleCompareDisplayValue,
  dimStyleCompareRows,
  dimStyleCompareText,
} from '../src/properties/dimension-style-compare.ts';

import { baseStatus, en, styleRow, zh } from "./bare-dialog.ts";


test('the seven official tabs keep the official order and map all 77 stored fields once', () => {
  assert.deepEqual(
    DIM_STYLE_TABS.map(tab => tab.id),
    ['lines', 'symbols', 'text', 'fit', 'primaryUnits', 'alternateUnits', 'tolerances'],
  );
  assert.deepEqual(
    DIM_STYLE_TABS.map(tab => en[tab.labelKey]),
    ['Lines', 'Symbols and Arrows', 'Text', 'Fit', 'Primary Units', 'Alternate Units', 'Tolerances'],
  );
  assert.deepEqual(DIM_STYLE_TAB_LAYOUT.map(tab => tab.id), DIM_STYLE_TABS.map(tab => tab.id));
  assert.equal(DIM_STYLE_LAYOUT_FIELDS.length, 77);
  assert.equal(new Set(DIM_STYLE_LAYOUT_FIELDS).size, 77);
  assert.deepEqual([...DIM_STYLE_LAYOUT_FIELDS].sort(), [...DIM_STYLE_ALL_FIELDS].sort());
  for (const field of DIM_STYLE_ALL_FIELDS) {
    assert.ok(DIM_STYLE_FIELD_VARIABLES[field].startsWith('DIM'), field);
    assert.equal(typeof dimStyleFieldTab(field), 'string', field);
    assert.equal(typeof dimStyleFieldGroup(field), 'string', field);
    assert.ok(dimStyleTabFields(dimStyleFieldTab(field)).includes(field), field);
  }
  for (const [field, tab, group] of [
    ['dimLineColor', 'lines', 'dimension_lines'],
    ['dimLineExtension', 'lines', 'dimension_lines'],
    ['dimLineIncrement', 'lines', 'dimension_lines'],
    ['dimLineLinetype', 'lines', 'dimension_lines'],
    ['dimLineLineweight', 'lines', 'dimension_lines'],
    ['suppressDim2', 'lines', 'dimension_lines'],
    ['continueMode', 'lines', 'dimension_lines'],
    ['extLineColor', 'lines', 'extension_lines'],
    ['extLineLineweight', 'lines', 'extension_lines'],
    ['suppressExt1', 'lines', 'extension_lines'],
    ['extBeyond', 'lines', 'extension_lines'],
    ['extOffset', 'lines', 'extension_lines'],
    ['arrowSize', 'symbols', 'arrowheads'],
    ['arrowBlock1', 'symbols', 'arrowheads'],
    ['arrowBlock2', 'symbols', 'arrowheads'],
    ['leaderArrowBlock', 'symbols', 'arrowheads'],
    ['arcLengthSymbol', 'symbols', 'arc_length_symbol'],
    ['centerMark', 'symbols', 'center_marks'],
    ['textStyleName', 'text', 'text_appearance'],
    ['textHeight', 'text', 'text_appearance'],
    ['textFractionScale', 'text', 'text_appearance'],
    ['textColor', 'text', 'text_appearance'],
    ['textVertical', 'text', 'text_placement'],
    ['textJustification', 'text', 'text_placement'],
    ['textGap', 'text', 'text_placement'],
    ['textVerticalPosition', 'text', 'text_placement'],
    ['textInsideHorizontal', 'text', 'text_alignment'],
    ['textOutsideHorizontal', 'text', 'text_alignment'],
    ['textFit', 'fit', 'fit_options'],
    ['textInsideExtensions', 'fit', 'fit_options'],
    ['textOutsideFlowLine', 'fit', 'fine_tuning'],
    ['scale', 'fit', 'dimension_feature_scale'],
    ['linearUnitFormat', 'primaryUnits', 'linear_dimensions'],
    ['decimals', 'primaryUnits', 'linear_dimensions'],
    ['fractionFormat', 'primaryUnits', 'linear_dimensions'],
    ['decimalSeparator', 'primaryUnits', 'linear_dimensions'],
    ['rounding', 'primaryUnits', 'linear_dimensions'],
    ['postfix', 'primaryUnits', 'linear_dimensions'],
    ['linearFactor', 'primaryUnits', 'measurement_scale'],
    ['zeroSuppression', 'primaryUnits', 'zero_suppression'],
    ['fixedLengthExt', 'lines', 'extension_lines'],
    ['fixedLengthExtLength', 'lines', 'extension_lines'],
    ['radiusJogAngle', 'symbols', 'radius_jog'],
    ['textFill', 'text', 'text_appearance'],
    ['textFillColor', 'text', 'text_appearance'],
    ['textDirection', 'text', 'text_placement'],
    ['suppressOutsideArrows', 'fit', 'fit_options'],
    ['textMove', 'fit', 'fit_text_placement'],
    ['placeTextManually', 'fit', 'fine_tuning'],
    ['angularUnitFormat', 'primaryUnits', 'angular_dimensions'],
    ['angularDecimals', 'primaryUnits', 'angular_dimensions'],
    ['angularZeroSuppression', 'primaryUnits', 'angular_zero_suppression'],
    ['displayAlternateUnits', 'alternateUnits', 'alternate_units'],
    ['altUnitFormat', 'alternateUnits', 'alternate_units'],
    ['altDecimals', 'alternateUnits', 'alternate_units'],
    ['altMultiplier', 'alternateUnits', 'alternate_units'],
    ['altRound', 'alternateUnits', 'alternate_units'],
    ['altPost', 'alternateUnits', 'alternate_units'],
    ['altZeroSuppression', 'alternateUnits', 'alternate_zero_suppression'],
    ['toleranceGenerate', 'tolerances', 'tolerance_format'],
    ['toleranceLimits', 'tolerances', 'tolerance_format'],
    ['toleranceDecimals', 'tolerances', 'tolerance_format'],
    ['toleranceUpper', 'tolerances', 'tolerance_format'],
    ['toleranceLower', 'tolerances', 'tolerance_format'],
    ['toleranceVertical', 'tolerances', 'tolerance_format'],
    ['toleranceZeroSuppression', 'tolerances', 'tolerance_zero_suppression'],
    ['altToleranceDecimals', 'tolerances', 'alternate_unit_tolerance'],
    ['altToleranceZeroSuppression', 'tolerances', 'alternate_unit_tolerance'],
    ['extLineLinetype1', 'lines', 'extension_lines'],
    ['extLineLinetype2', 'lines', 'extension_lines'],
    ['annotative', 'fit', 'dimension_feature_scale'],
    ['subUnitsFactor', 'primaryUnits', 'zero_suppression'],
    ['subUnitSuffix', 'primaryUnits', 'zero_suppression'],
    ['altSubUnitsFactor', 'alternateUnits', 'alternate_zero_suppression'],
    ['altSubUnitSuffix', 'alternateUnits', 'alternate_zero_suppression'],
  ]) {
    assert.equal(dimStyleFieldTab(field), tab, field);
    assert.equal(dimStyleFieldGroup(field), group, field);
  }
  assert.deepEqual(
    dimStyleTabLayout('lines').groups.map(group => en[group.labelKey]),
    ['Dimension lines', 'Extension lines'],
  );
  assert.deepEqual(
    dimStyleTabLayout('symbols').groups.map(group => en[group.labelKey]),
    ['Arrowheads', 'Center marks', 'Dimension Break', 'Arc length symbol',
      'Radius jog dimension', 'Linear jog dimension'],
  );
  assert.deepEqual(
    dimStyleTabLayout('text').groups.map(group => en[group.labelKey]),
    ['Text appearance', 'Text placement', 'Text alignment'],
  );
  assert.deepEqual(
    dimStyleTabLayout('fit').groups.map(group => en[group.labelKey]),
    ['Fit options', 'Text placement', 'Scale for dimension features', 'Fine tuning'],
  );
  assert.deepEqual(
    dimStyleTabLayout('primaryUnits').groups.map(group => en[group.labelKey]),
    ['Linear dimensions', 'Measurement scale', 'Zero suppression', 'Angular dimensions', 'Zero suppression'],
  );
  assert.deepEqual(
    dimStyleTabLayout('alternateUnits').groups.map(group => en[group.labelKey]),
    ['Alternate units', 'Zero suppression', 'Placement'],
  );
  assert.deepEqual(
    dimStyleTabLayout('tolerances').groups.map(group => en[group.labelKey]),
    ['Tolerance format', 'Zero suppression', 'Alternate unit tolerance'],
  );
});

test('unmodeled official fields are pending placeholders in official tab order', () => {
  assert.equal(DIM_STYLE_PENDING_ENTRIES.length, 4);
  assert.equal(new Set(DIM_STYLE_PENDING_ENTRIES.map(entry => entry.id)).size, 4);
  for (const entry of DIM_STYLE_PENDING_ENTRIES) {
    assert.equal(typeof entry.labelKey, 'string', entry.id);
    assert.ok(en[entry.labelKey]?.trim().length > 0, `en:${entry.labelKey}`);
    assert.ok(zh[entry.labelKey]?.trim().length > 0, `zh:${entry.labelKey}`);
    assert.ok(['input', 'select', 'checkbox', 'radio', 'radio-group'].includes(entry.control), entry.id);
    if (entry.variable !== undefined) assert.match(entry.variable, /^DIM/, entry.id);
    for (const option of entry.options ?? []) {
      assert.ok(en[option.labelKey]?.trim().length > 0, option.labelKey);
      assert.ok(zh[option.labelKey]?.trim().length > 0, option.labelKey);
    }
  }
  assert.deepEqual(
    dimStyleTabPending('lines').map(entry => entry.id),
    [],
  );
  assert.deepEqual(
    dimStyleTabPending('text').map(entry => entry.id),
    [],
  );
  assert.deepEqual(
    dimStyleTabPending('fit').map(entry => entry.id),
    [],
  );
  assert.deepEqual(
    dimStyleTabPending('symbols').map(entry => entry.id),
    ['breakSize', 'linearJogHeight'],
  );
  assert.equal(dimStyleTabPending('primaryUnits').length, 0);
  assert.equal(dimStyleTabPending('alternateUnits').length, 1);
  assert.equal(dimStyleTabPending('tolerances').length, 1);
  assert.deepEqual(
    dimStyleTabPending('alternateUnits').map(entry => entry.id),
    ['altPlacement'],
  );
  assert.deepEqual(dimStyleTabPending('tolerances').map(entry => entry.id), ['toleranceAlignment']);
  // The A2 controls are real edits now, not pending placeholders.
  for (const gone of [
    'displayAlternateUnits', 'altUnitFormat', 'altPrecision', 'altMultiplier', 'altRound',
    'altPostfix', 'altZeroLeading', 'altZeroTrailing', 'altZeroFeet', 'altZeroInches',
    'toleranceMethod', 'tolerancePrecision', 'toleranceUpper', 'toleranceLower',
    'toleranceVertical', 'tolZeroLeading', 'tolZeroTrailing', 'tolZeroFeet', 'tolZeroInches',
    'altTolerancePrecision', 'altTolZeroLeading', 'altTolZeroTrailing', 'altTolZeroFeet',
    'altTolZeroInches',
    'extLineLinetype1', 'extLineLinetype2', 'annotative', 'scaleToLayout',
    'subUnitsFactor', 'subUnitSuffix', 'altSubUnitsFactor', 'altSubUnitSuffix',
  ]) {
    assert.equal(DIM_STYLE_PENDING_ENTRIES.some(entry => entry.id === gone), false, gone);
  }
  assert.equal(DIM_STYLE_PENDING_ENTRIES.some(entry => entry.id === 'altPrefix' || entry.id === 'altSuffix'), false,
    'one DIMAPOST template replaces the two nonexistent prefix/suffix variables');
  const pendingVariables = DIM_STYLE_PENDING_ENTRIES
    .map(entry => entry.variable)
    .filter((variable): variable is string => typeof variable === 'string');
  for (const drifted of ['DIMALUNIT', 'DIMALTPRE', 'DIMALTPOST']) {
    assert.equal(pendingVariables.includes(drifted), false, drifted);
  }
  assert.equal(pendingVariables.includes('DIMBREAK'), false,
    'DIMBREAK is a command, not a DIMSTYLE variable');
  assert.equal(DIM_STYLE_PENDING_ENTRIES.find(entry => entry.id === 'breakSize')?.variable, undefined);
});

test('Delete is blocked for Standard, current and in-use rows in host order', () => {
  const row = { name: 'Detail', current: false, inUse: false };
  assert.equal(dimStyleDeleteBlockReason(null), null);
  assert.equal(dimStyleDeleteBlockReason(undefined), null);
  assert.equal(dimStyleDeleteBlockReason(row), null);
  assert.equal(dimStyleDeleteBlockReason({ ...row, name: 'standard' }), 'standard');
  assert.equal(dimStyleDeleteBlockReason({ ...row, name: 'Standard', current: true, inUse: true }), 'standard',
    'Standard wins over current and in-use');
  assert.equal(dimStyleDeleteBlockReason({ ...row, current: true }), 'current');
  assert.equal(dimStyleDeleteBlockReason({ ...row, current: true, inUse: true }), 'current',
    'current wins over in-use');
  assert.equal(dimStyleDeleteBlockReason({ ...row, inUse: true }), 'inUse');
  assert.equal(dimStyleDeleteBlockReason({ ...row, inUse: undefined }), null,
    'an older host without usage counts is not guessed');
  assert.equal(dimStyleDeleteReasonKey('standard'), 'dim_style.standard_undeletable');
  assert.equal(dimStyleDeleteReasonKey('current'), 'dim_style.current_undeletable');
  assert.equal(dimStyleDeleteReasonKey('inUse'), 'dim_style.in_use_undeletable');
  for (const catalog of [zh, en]) {
    for (const key of ['dim_style.standard_undeletable', 'dim_style.current_undeletable',
      'dim_style.in_use_undeletable']) {
      assert.ok(catalog[key]?.trim().length > 0, key);
    }
  }
});

test('derived official radios map to real host variables without losing stored values', () => {
  const base = dimStyleDraft(styleRow);
  assert.equal(dimStyleTextAlignment(base), 'horizontal');
  assert.equal(dimStyleTextAlignment({ ...base, textInsideHorizontal: 'false', textOutsideHorizontal: 'false' }), 'aligned');
  assert.equal(dimStyleTextAlignment({ ...base, textInsideHorizontal: 'false', textOutsideHorizontal: 'true' }), 'iso');
  assert.equal(dimStyleTextAlignment({ ...base, textInsideHorizontal: 'true', textOutsideHorizontal: 'false' }), 'mixed');
  assert.equal(dimStyleApplyTextAlignment(base, 'aligned').textInsideHorizontal, 'false');
  assert.equal(dimStyleApplyTextAlignment(base, 'aligned').textOutsideHorizontal, 'false');
  assert.equal(dimStyleApplyTextAlignment(base, 'iso').textInsideHorizontal, 'false');
  assert.equal(dimStyleApplyTextAlignment(base, 'iso').textOutsideHorizontal, 'true');
  assert.equal(dimStyleApplyTextAlignment(base, 'horizontal').textInsideHorizontal, 'true');
  assert.equal(dimStyleApplyTextAlignment(base, 'horizontal').textOutsideHorizontal, 'true');

  assert.equal(dimStyleFitOption(base), 'either');
  assert.equal(dimStyleFitOption({ ...base, textFit: '0' }), 'both');
  assert.equal(dimStyleFitOption({ ...base, textFit: '1' }), 'arrows');
  assert.equal(dimStyleFitOption({ ...base, textFit: '2' }), 'text');
  assert.equal(dimStyleFitOption({ ...base, textFit: '7' }), 'custom');
  assert.equal(dimStyleFitOption({ ...base, textInsideExtensions: 'true' }), 'between');
  assert.equal(dimStyleApplyFitOption(base, 'both').textFit, '0');
  assert.equal(dimStyleApplyFitOption(base, 'arrows').textFit, '1');
  assert.equal(dimStyleApplyFitOption(base, 'text').textFit, '2');
  assert.equal(dimStyleApplyFitOption(base, 'either').textFit, '3');
  assert.equal(dimStyleApplyFitOption(base, 'both').textInsideExtensions, 'false');
  assert.equal(dimStyleApplyFitOption(base, 'between').textInsideExtensions, 'true');

  assert.equal(dimStyleCenterMarkKind(base), 'none');
  assert.equal(dimStyleCenterMarkKind({ ...base, centerMark: '2.5' }), 'mark');
  assert.equal(dimStyleCenterMarkKind({ ...base, centerMark: '-2.5' }), 'line');
  assert.equal(dimStyleApplyCenterMarkKind(base, 'mark').centerMark, '2.5');
  assert.equal(dimStyleApplyCenterMarkKind({ ...base, centerMark: '3' }, 'line').centerMark, '-3');
  assert.equal(dimStyleApplyCenterMarkKind({ ...base, centerMark: '-3' }, 'mark').centerMark, '3');
  assert.equal(dimStyleApplyCenterMarkKind({ ...base, centerMark: '-3' }, 'none').centerMark, '0');

  assert.equal(dimStyleFieldKind('textHeight'), 'number');
  assert.equal(dimStyleFieldKind('suppressExt1'), 'boolean');
  assert.equal(dimStyleFieldKind('postfix'), 'text');
  assert.equal(dimStyleFieldKind('textVertical'), 'select');
  assert.equal(dimStyleFieldKind('textStyleName'), 'select');
  assert.equal(dimStyleFieldInputMode('decimals'), 'numeric');
  assert.equal(dimStyleFieldInputMode('textHeight'), 'decimal');
  assert.equal(dimStyleFieldInputMode('postfix'), 'text');
  assert.deepEqual(DIM_STYLE_UNIT_FORMAT_OPTIONS, ['1', '2', '3', '4', '5']);
  assert.deepEqual(DIM_STYLE_PREVIEW_FIELDS, ['textHeight', 'arrowSize', 'scale', 'decimals', 'textStyleName']);
});

test('List filter uses real usage counts and stays pending on an older host', () => {
  assert.deepEqual(DIM_STYLE_LIST_FILTERS.map(filter => filter.id), ['all', 'inUse']);
  assert.equal(en[DIM_STYLE_LIST_FILTERS[0].labelKey], 'All styles');
  assert.equal(en[DIM_STYLE_LIST_FILTERS[1].labelKey], 'Styles in use');
  const legacy = [styleRow, { ...styleRow, name: 'Detail', current: false }];
  assert.equal(dimStyleUsageCountsKnown(legacy), false);
  assert.equal(dimStyleListFilterPending('all', legacy), false);
  assert.equal(dimStyleListFilterPending('inUse', legacy), true);
  assert.equal(filterDimStyleRows(legacy, 'all').length, 2);
  assert.equal(filterDimStyleRows(legacy, 'inUse').length, 2, 'older host filter is a pending no-op');
  const rows = [
    { ...styleRow, name: 'CurrentOnly', current: true, inUse: false, usageCount: 0 },
    { ...styleRow, name: 'Standard', current: false, inUse: false, usageCount: 0 },
    { ...styleRow, name: 'Detail', current: false, inUse: true, usageCount: 2 },
  ];
  assert.equal(dimStyleUsageCountsKnown(rows), true);
  assert.equal(dimStyleListFilterPending('inUse', rows), false);
  assert.deepEqual(filterDimStyleRows(rows, 'all').map(row => row.name),
    ['CurrentOnly', 'Standard', 'Detail']);
  assert.deepEqual(filterDimStyleRows(rows, 'inUse').map(row => row.name), ['Detail'],
    'current/default flags are not treated as usage');
});

test('Compare Dimension Styles lists only differing real variables and formats a clipboard report', () => {
  const detail = {
    ...styleRow, name: 'Detail', current: false,
    textHeight: 3.5, arrowSize: 4, suppressExt1: true,
  };
  const rows = dimStyleCompareRows(detail, styleRow);
  assert.deepEqual(rows.map(row => row.variable), ['DIMASZ', 'DIMSE1', 'DIMTXT']);
  assert.deepEqual(rows.map(row => row.field), ['arrowSize', 'suppressExt1', 'textHeight']);
  assert.equal(rows[0].compareValue, '4');
  assert.equal(rows[0].withValue, '2.5');
  assert.equal(rows[1].descriptionKey, 'dim_style.desc.suppressExt1');
  assert.equal(dimStyleCompareDisplayValue('suppressExt1', 'true'), 'ON');
  assert.equal(dimStyleCompareDisplayValue('suppressExt1', 'false'), 'OFF');
  assert.equal(dimStyleCompareDisplayValue('textHeight', '3.5'), '3.5');
  assert.deepEqual(dimStyleCompareRows(styleRow, styleRow), []);
  assert.deepEqual(
    dimStyleCompareRows(styleRow, { ...styleRow, textFit: 3, zeroSuppression: 8 }),
    [],
    'omitted optional fields compare equal to their defaults',
  );

  const translate = (key, params) => (params ? `${key}(${JSON.stringify(params)})` : key);
  const report = dimStyleCompareText('Detail', 'Standard', rows, translate);
  const lines = report.split('\n');
  assert.ok(lines[0].includes('dim_style.compare.heading') && lines[0].includes('Detail'));
  assert.ok(lines[1].includes('dim_style.compare.with') && lines[1].includes('Standard'));
  assert.equal(lines[2], 'dim_style.compare.description\tdim_style.compare.variable\tDetail\tStandard');
  assert.equal(lines[3], 'dim_style.desc.arrowSize\tDIMASZ\t4\t2.5');
  assert.equal(lines[4], 'dim_style.desc.suppressExt1\tDIMSE1\tON\tOFF');
  assert.equal(lines[5], 'dim_style.desc.textHeight\tDIMTXT\t3.5\t2.5');
  const empty = dimStyleCompareText('Standard', 'Standard', [], translate);
  assert.ok(empty.includes('dim_style.compare.no_diff'));
  assert.ok(empty.includes('Standard'));
});

test('manager, modify tabs and compare sources match the official layout contract', async () => {
  const dialog = await readModule('components/DimensionStyleDialog.tsx');
  const modify = await readModule('components/DimensionStyleModify.tsx');
  const compare = await readModule('components/DimensionStyleCompare.tsx');
  const css = await readModule('components/dimension-style.css');
  for (const source of [dialog, modify, compare]) {
    assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'no hardcoded CJK');
  }
  assert.ok(dialog.includes("import { DimensionStyleModify } from './DimensionStyleModify.tsx';"));
  assert.ok(dialog.includes("import { DimensionStyleCompare } from './DimensionStyleCompare.tsx';"));
  assert.ok(dialog.includes("t('dim_style.current_style'"));
  assert.ok(dialog.includes("t('dim_style.set_current')"));
  assert.ok(dialog.includes("t('dim_style.new')"));
  assert.ok(dialog.includes("t('dim_style.modify')"));
  assert.ok(dialog.includes("t('dim_style.override')"));
  assert.ok(dialog.includes("t('dim_style.compare')"));
  assert.ok(dialog.includes('dimStyleDeleteBlockReason'));
  assert.ok(dialog.includes('dimStyleDeleteReasonKey'));
  assert.ok(dialog.includes('deleteBlockReason !== null'));
  assert.ok(dialog.includes("t('dim_style.preview_of'"));
  assert.ok(dialog.includes("t('dim_style.description')"));
  assert.ok(dialog.includes("t('dim_style.list')"));
  assert.ok(dialog.includes('filterDimStyleRows(styles, listFilter)'));
  assert.ok(dialog.includes('dimStyleListFilterPending'));
  assert.ok(dialog.includes("t('dim_style.list_in_use_empty')"));
  assert.ok(dialog.includes("t('dim_style.xrefs')"));
  assert.ok(dialog.includes('data-pending="true"'));
  assert.ok(dialog.includes('dimStyleCompareRows(current, selectedStyle)'));
  assert.ok(dialog.includes('openModify'));
  assert.ok(dialog.includes('linetypeOptions={linetypeOptions}'));
  assert.ok(dialog.includes('lineweightOptions={lineweightOptions}'));
  assert.ok(dialog.includes('blockOptions={blockOptions}'));
  assert.ok(modify.includes('role="tablist"'));
  assert.ok(modify.includes('role="tab"'));
  assert.ok(modify.includes('role="tabpanel"'));
  assert.ok(modify.includes('DIM_STYLE_TABS.map'));
  assert.ok(modify.includes('data-pending="true"'));
  assert.ok(modify.includes('dimStyleApplyTextAlignment'));
  assert.ok(modify.includes('dimStyleApplyFitOption'));
  assert.ok(modify.includes('dimStyleApplyCenterMarkKind'));
  assert.ok(modify.includes('selectChoices'));
  assert.ok(modify.includes("entry.control === 'select'"));
  assert.ok(modify.includes("t('dim_style.arrow.default')"));
  assert.ok(modify.includes("t('dim_style.option.custom'"));
  assert.ok(modify.includes("t('dim_style.ok')"));
  assert.ok(modify.includes("t('dim_style.reset')"));
  assert.ok(modify.includes('onKeyDown={event => onTabKeyDown(event, index)}'));
  assert.ok(compare.includes('dimStyleCompareRows'));
  assert.ok(compare.includes('dimStyleCompareText'));
  assert.ok(compare.includes('navigator.clipboard'));
  assert.ok(compare.includes('clipboard.writeText'));
  assert.ok(compare.includes("t('dim_style.compare.copy_failed'"));
  assert.ok(compare.includes("t('dim_style.compare.description')"));
  assert.ok(compare.includes("t('dim_style.compare.variable')"));
  assert.ok(compare.includes('role="dialog"'));
  assert.equal(compare.includes('submitCommand'), false, 'Compare is read-only');
  assert.ok(css.includes('.dim-style--modify'));
  assert.ok(css.includes('.dim-style--compare'));
  assert.ok(css.includes('.dim-style__tabs'));
  assert.ok(css.includes('.dim-style__pending'));
});
