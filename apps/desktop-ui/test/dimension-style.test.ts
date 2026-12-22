// Dimension Style Manager model + bare DIMSTYLE selector + status projection.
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

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const styleRow = {
  name: 'Standard',
  current: true,
  textHeight: 2.5,
  arrowSize: 2.5,
  extOffset: 0.625,
  extBeyond: 1.25,
  textGap: 0.625,
  scale: 1,
  decimals: 4,
  centerMark: 0,
  linearFactor: 1,
  rounding: 0,
  textStyleName: 'Standard',
  textVertical: 1,
  postfix: '',
  suppressExt1: false,
  suppressExt2: false,
  suppressDim1: false,
  suppressDim2: false,
};

const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('bare DIMSTYLE is the dialog selector while typed forms stay argument commands', () => {
  assert.equal(isDimensionStyleDialogCommand('DIMSTYLE'), true);
  assert.equal(isDimensionStyleDialogCommand(' dimstyle '), true);
  assert.equal(isDimensionStyleDialogCommand('DIMSTYLE SET Standard'), false);
  assert.equal(isDimensionStyleDialogCommand('-DIMSTYLE'), false);
  assert.deepEqual(localSelectorFor('DIMSTYLE', 'desktop'), { kind: 'dimensionStyle' });
  assert.deepEqual(localSelectorFor(' dimstyle ', 'mobile'), { kind: 'dimensionStyle' });
  assert.equal(localSelectorFor('DIMSTYLE SET Standard', 'desktop'), null);
  assert.equal(ARGUMENT_COMMANDS.DIMSTYLE.parse('SET Standard'), true);
  assert.equal(ARGUMENT_COMMANDS.DIMSTYLE.parse('MODIFY Standard DIMTXT 3.5'), true);
  assert.equal(ARGUMENT_COMMANDS.DIMSTYLE.parse(''), false);
  assert.equal(ARGUMENT_COMMANDS['-DIMSTYLE'].parse('NEW Detail Standard'), true);
  const typed = 'DIMSTYLE NEW Detail Standard';
  assert.equal(commandTextForHost(splitCommandText(typed), typed), typed,
    'style names keep their typed case');
});

test('dimension style name validation and command builders mirror the host grammar', () => {
  assert.equal(dimStyleNameErrorKey('', []), 'dim_style.error.required');
  assert.equal(dimStyleNameErrorKey('  ', []), 'dim_style.error.required');
  assert.equal(dimStyleNameErrorKey('a"b', []), 'dim_style.error.invalid_name');
  assert.equal(dimStyleNameErrorKey('a\nb', []), 'dim_style.error.invalid_name');
  assert.equal(dimStyleNameErrorKey('standard', ['Standard']), 'dim_style.error.duplicate');
  assert.equal(dimStyleNameErrorKey('Standard', ['Standard'], 'Standard'), null);
  assert.equal(dimStyleNameErrorKey('Detail', ['Standard']), null);
  assert.equal(dimStyleSetCommand(' Standard '), 'DIMSTYLE SET Standard');
  assert.equal(dimStyleSetCommand('My Style'), 'DIMSTYLE SET My Style');
  assert.equal(dimStyleSetCommand(''), null);
  assert.equal(dimStyleNewCommand('Detail', 'Standard'), 'DIMSTYLE NEW Detail Standard');
  assert.equal(dimStyleNewCommand('My Style', 'Standard'), 'DIMSTYLE NEW "My Style" Standard');
  assert.equal(dimStyleNewCommand('Detail'), 'DIMSTYLE NEW Detail');
  assert.equal(dimStyleNewCommand('', 'Standard'), null);
  assert.equal(dimStyleRenameCommand('Detail', 'Dash'), 'DIMSTYLE RENAME Detail Dash');
  assert.equal(dimStyleRenameCommand('My Style', 'Dash Copy'), 'DIMSTYLE RENAME "My Style" "Dash Copy"');
  assert.equal(dimStyleDeleteCommand('Detail'), 'DIMSTYLE DELETE Detail');
  assert.equal(dimStyleDeleteCommand('My Style'), 'DIMSTYLE DELETE "My Style"');
  assert.equal(dimStyleIsStandard('standard'), true);
  assert.equal(dimStyleIsStandard('Detail'), false);
});

test('dimStyleModifyPlan emits only changed variables and reports the first invalid field', () => {
  const style = { ...styleRow, name: 'Standard' };
  const draft = dimStyleDraft(style);
  assert.deepEqual(dimStyleModifyPlan(style, draft), { assignments: [], errorKey: null, changed: false });
  const changed = dimStyleModifyPlan(style, {
    ...draft, textHeight: '3.5', decimals: '2', linearFactor: '2',
  });
  assert.equal(changed.errorKey, null);
  assert.equal(changed.changed, true);
  assert.deepEqual(changed.assignments, [['DIMTXT', '3.5'], ['DIMDEC', '2'], ['DIMLFAC', '2']]);
  assert.equal(dimStyleModifyCommand('Standard', changed.assignments),
    'DIMSTYLE MODIFY Standard DIMTXT 3.5 DIMDEC 2 DIMLFAC 2');
  const extra = dimStyleModifyPlan(style, {
    ...draft,
    textVertical: '2',
    postfix: ' mm<>',
    textStyleName: 'Notes',
    suppressExt1: 'true',
    suppressDim2: 'true',
  });
  assert.equal(extra.errorKey, null);
  assert.deepEqual(extra.assignments, [
    ['DIMTAD', '2'], ['DIMPOST', '" mm<>"'], ['DIMTXSTY', 'Notes'],
    ['DIMSE1', 'ON'], ['DIMSD2', 'ON'],
  ]);
  assert.equal(dimStyleModifyCommand('My Style', [['DIMTXT', '4']]),
    'DIMSTYLE MODIFY "My Style" DIMTXT 4');
  assert.equal(dimStyleModifyCommand('Standard', []), null);
  assert.equal(dimStyleModifyCommand('a"b', [['DIMTXT', '4']]), null);
  for (const [field, value, key] of [
    ['textHeight', '0', 'dim_style.error.positive'],
    ['textHeight', 'abc', 'dim_style.error.number'],
    ['arrowSize', '-1', 'dim_style.error.positive'],
    ['scale', '-1', 'dim_style.error.nonnegative'],
    ['extOffset', '-0.1', 'dim_style.error.nonnegative'],
    ['rounding', '-1', 'dim_style.error.nonnegative'],
    ['decimals', '9', 'dim_style.error.decimals_range'],
    ['decimals', '2.5', 'dim_style.error.integer'],
    ['linearFactor', '0', 'dim_style.error.nonzero'],
    ['textVertical', '5', 'dim_style.error.text_vertical_range'],
    ['textVertical', '1.5', 'dim_style.error.text_vertical_range'],
    ['textStyleName', '', 'dim_style.error.value'],
    ['postfix', 'a"b', 'dim_style.error.value'],
    ['suppressExt1', 'maybe', 'dim_style.error.value'],
    ['textInsideHorizontal', 'yes', 'dim_style.error.value'],
    ['zeroSuppression', 'abc', 'dim_style.error.number'],
    ['zeroSuppression', '3.5', 'dim_style.error.integer'],
    ['textFit', '99999', 'dim_style.error.integer_range'],
    ['dimLineIncrement', '0', 'dim_style.error.positive'],
    ['dimLineExtension', '-1', 'dim_style.error.nonnegative'],
    ['textVerticalPosition', 'x', 'dim_style.error.number'],
  ]) {
    assert.equal(dimStyleFieldErrorKey(field, value), key, `${field}=${value}`);
  }
  assert.equal(dimStyleFieldErrorKey('centerMark', '-2'), null);
  assert.equal(DIM_STYLE_FIELDS.length, 46);
  assert.equal(DIM_STYLE_BOOLEAN_FIELDS.length, 17);
  assert.equal(DIM_STYLE_SELECT_FIELDS.length, 8);
  assert.equal(dimStyleFieldErrorKey('scale', '0'), null,
    'DIMSCALE 0 is the scale-to-layout value');
  const more = dimStyleModifyPlan(style, {
    ...draft,
    textVerticalPosition: '0.5',
    zeroSuppression: '4',
    linearUnitFormat: '3',
    decimalSeparator: '44',
    textJustification: '2',
    textFit: '2',
    dimLineColor: '1',
    extLineColor: '2',
    textColor: '3',
    dimLineExtension: '0.5',
    dimLineIncrement: '5',
    textInsideHorizontal: 'false',
    textOutsideHorizontal: 'false',
    textInsideExtensions: 'true',
    textOutsideFlowLine: 'false',
    continueMode: 'false',
  });
  assert.equal(more.errorKey, null);
  assert.deepEqual(more.assignments, [
    ['DIMTVP', '0.5'], ['DIMZIN', '4'], ['DIMLUNIT', '3'], ['DIMDSEP', '44'],
    ['DIMJUST', '2'], ['DIMATFIT', '2'], ['DIMCLRD', '1'], ['DIMCLRE', '2'],
    ['DIMCLRT', '3'], ['DIMDLE', '0.5'], ['DIMDLI', '5'],
    ['DIMTIH', 'OFF'], ['DIMTOH', 'OFF'], ['DIMTIX', 'ON'],
    ['DIMTOFL', 'OFF'], ['DIMCONTINUEMODE', 'OFF'],
  ]);
  const invalid = dimStyleModifyPlan(style, { ...draft, textHeight: '0', arrowSize: '3' });
  assert.equal(invalid.errorKey, 'dim_style.error.positive');
  assert.equal(invalid.changed, false);
  assert.deepEqual(invalid.assignments, []);

  // The extended variables are real assignments too, quoted where the host
  // grammar needs a token (`DIMBLK1` block names may contain spaces).
  const extended = dimStyleModifyPlan(style, {
    ...draft,
    textFractionScale: '1.5',
    fractionFormat: '2',
    arcLengthSymbol: '1',
    dimLineLinetype: 'DASHED',
    dimLineLineweight: '0.35',
    extLineLineweight: 'ByLayer',
    arrowBlock1: 'My Arrow',
    arrowBlock2: '',
    leaderArrowBlock: 'PART',
  });
  assert.equal(extended.errorKey, null);
  assert.deepEqual(extended.assignments, [
    ['DIMTFAC', '1.5'], ['DIMFRAC', '2'], ['DIMARCSYM', '1'],
    ['DIMLTYPE', 'DASHED'], ['DIMLWD', '0.35'], ['DIMLWE', 'ByLayer'],
    ['DIMBLK1', '"My Arrow"'], ['DIMLDRBLK', 'PART'],
  ]);
  assert.equal(
    dimStyleModifyCommand('Standard', extended.assignments),
    'DIMSTYLE MODIFY Standard DIMTFAC 1.5 DIMFRAC 2 DIMARCSYM 1 DIMLTYPE DASHED DIMLWD 0.35 DIMLWE ByLayer DIMBLK1 "My Arrow" DIMLDRBLK PART',
  );
  for (const [field, value, key] of [
    ['textFractionScale', '0', 'dim_style.error.positive'],
    ['textFractionScale', 'x', 'dim_style.error.number'],
    ['fractionFormat', '5', 'dim_style.error.integer_range'],
    ['fractionFormat', '2.5', 'dim_style.error.integer'],
    ['arcLengthSymbol', '3', 'dim_style.error.integer_range'],
    ['dimLineLinetype', '', 'dim_style.error.value'],
    ['dimLineLineweight', '', 'dim_style.error.value'],
    ['arrowBlock1', 'a"b', 'dim_style.error.value'],
  ]) {
    assert.equal(dimStyleFieldErrorKey(field, value), key, `${field}=${value}`);
  }
  // The empty block name is a real choice (the built-in arrow).
  assert.equal(dimStyleFieldErrorKey('arrowBlock1', ''), null);
  for (const spec of DIM_STYLE_SELECT_FIELDS) {
    assert.equal(dimStyleFieldKind(spec.key), 'select', spec.key);
    assert.equal(dimStyleFieldInputMode(spec.key), 'text', spec.key);
  }
  assert.deepEqual(DIM_STYLE_FRACTION_FORMAT_OPTIONS.map(option => option.value), ['0', '1', '2']);
  assert.deepEqual(DIM_STYLE_ARC_LENGTH_SYMBOL_OPTIONS.map(option => option.value), ['0', '1', '2']);
});

test('dimStyles status rows parse strictly and keep current selection readable', () => {
  const status = parseCadStatus({ ...baseStatus, dimStyles: [styleRow, { ...styleRow, name: 'Detail', current: false }] });
  assert.equal(dimStylesOf(status).length, 2);
  assert.equal(currentDimensionStyle(dimStylesOf(status))?.name, 'Standard');
  assert.equal(dimensionStyleRows({ dimStyles: [styleRow] }).length, 1);
  assert.equal(dimensionStyleRows(null).length, 0);
  const older = parseCadStatus({ ...baseStatus });
  assert.equal(dimStylesOf(older).length, 0);
  // An older host omits the extended keys; the draft resolves the documented
  // defaults instead of inventing an empty name.
  const legacyDraft = dimStyleDraft(styleRow);
  assert.equal(legacyDraft.dimLineLinetype, 'ByBlock');
  assert.equal(legacyDraft.dimLineLineweight, 'ByBlock');
  assert.equal(legacyDraft.extLineLineweight, 'ByBlock');
  assert.equal(legacyDraft.textFractionScale, '1');
  assert.equal(legacyDraft.fractionFormat, '0');
  assert.equal(legacyDraft.arcLengthSymbol, '0');
  assert.equal(legacyDraft.arrowBlock1, '');
  assert.equal(legacyDraft.leaderArrowBlock, '');
  const extendedRow = {
    ...styleRow,
    dimLineLinetype: 'DASHED',
    dimLineLineweight: '0.35',
    extLineLineweight: 'ByLayer',
    textFractionScale: 1.5,
    fractionFormat: 2,
    arcLengthSymbol: 1,
    arrowBlock1: 'PART',
    arrowBlock2: '',
    leaderArrowBlock: 'PART',
  };
  const parsed = parseCadStatus({ ...baseStatus, dimStyles: [extendedRow] });
  assert.equal(dimStylesOf(parsed)[0].dimLineLinetype, 'DASHED');
  assert.equal(dimStylesOf(parsed)[0].fractionFormat, 2);
  assert.equal(dimStylesOf(parsed)[0].arrowBlock2, '');
  // An older host omits the optional usage pair; a newer host carries both
  // fields and they must agree.
  const legacy = parseCadStatus({ ...baseStatus, dimStyles: [styleRow] });
  assert.equal(dimStylesOf(legacy)[0].inUse, undefined);
  assert.equal(dimStylesOf(legacy)[0].usageCount, undefined);
  const counted = parseCadStatus({
    ...baseStatus,
    dimStyles: [{ ...styleRow, inUse: true, usageCount: 2 }],
  });
  assert.equal(dimStylesOf(counted)[0].inUse, true);
  assert.equal(dimStylesOf(counted)[0].usageCount, 2);
  for (const bad of [
    { ...styleRow, inUse: true },
    { ...styleRow, usageCount: 0 },
    { ...styleRow, inUse: 'yes', usageCount: 0 },
    { ...styleRow, inUse: true, usageCount: 0 },
    { ...styleRow, inUse: false, usageCount: 1 },
    { ...styleRow, inUse: true, usageCount: -1 },
    { ...styleRow, inUse: true, usageCount: 1.5 },
  ]) {
    assert.throws(() => parseCadStatus({ ...baseStatus, dimStyles: [bad] }), /CAD_STATUS_INVALID/);
  }
  for (const bad of [
    { ...styleRow, dimLineLinetype: 1 },
    { ...styleRow, dimLineLineweight: null },
    { ...styleRow, textFractionScale: '1' },
    { ...styleRow, fractionFormat: '2' },
    { ...styleRow, arcLengthSymbol: 1.5 },
    { ...styleRow, arrowBlock1: 7 },
  ]) {
    assert.throws(() => parseCadStatus({ ...baseStatus, dimStyles: [bad] }), /CAD_STATUS_INVALID/);
  }
  for (const bad of [
    { ...styleRow, decimals: -1 },
    { ...styleRow, textHeight: '2.5' },
    { ...styleRow, current: 'yes' },
    { ...styleRow, name: '' },
    { ...styleRow, textStyleName: 7 },
  ]) {
    assert.throws(() => parseCadStatus({ ...baseStatus, dimStyles: [bad] }), /CAD_STATUS_INVALID/);
  }
});

test('the Dimension Style Manager mounts through the shared chrome surface and keys exist', async () => {
  const dialog = await readModule('components/DimensionStyleDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('dimensionStyleRows(shell.status)'));
  assert.ok(dialog.includes('dimStyleModifyPlan(selectedStyle, draftValues)'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes("import './dimension-style.css'"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly dimensionStyle: boolean'));
  assert.ok(surfaces.includes('export function openDimensionStyle()'));
  assert.ok(surfaces.includes('export function closeDimensionStyle()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('{state.dimensionStyle ? <DimensionStyleDialog onClose={closeDimensionStyle} /> : null}'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openDimensionStyle,'));
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'dimensionStyle': openDimensionStyle(); break;"));
  for (const catalog of [zh, en]) {
    for (const key of ['dim_style.title', 'dim_style.styles',
      'dim_style.set_current', 'dim_style.new', 'dim_style.rename', 'dim_style.delete',
      'dim_style.delete_confirm', 'dim_style.standard_undeletable',
      'dim_style.current_undeletable', 'dim_style.in_use_undeletable', 'dim_style.new_name',
      'dim_style.base_style', 'dim_style.create', 'dim_style.rename_name', 'dim_style.apply_rename',
      'dim_style.text_style', 'dim_style.apply', 'dim_style.reset', 'dim_style.no_document',
      'dim_style.empty', 'dim_style.error.required', 'dim_style.error.invalid_name',
      'dim_style.error.duplicate', 'dim_style.error.number', 'dim_style.error.positive',
      'dim_style.error.nonnegative', 'dim_style.error.nonzero', 'dim_style.error.integer',
      'dim_style.error.decimals_range', 'dim_style.error.failed', 'draw.kind.dimstyle.hint',
      'dim_style.error.value', 'dim_style.error.text_vertical_range',
      'dim_style.field.textVertical', 'dim_style.field.textStyleName', 'dim_style.field.postfix',
      'dim_style.field.suppressExt1', 'dim_style.field.suppressExt2',
      'dim_style.field.suppressDim1', 'dim_style.field.suppressDim2',
      'dim_style.text_vertical.0', 'dim_style.text_vertical.1', 'dim_style.text_vertical.2',
      'dim_style.text_vertical.3', 'dim_style.text_vertical.4', 'dim_style.error.integer_range',
      'dim_style.field.textVerticalPosition', 'dim_style.field.zeroSuppression',
      'dim_style.field.linearUnitFormat', 'dim_style.field.decimalSeparator',
      'dim_style.field.textJustification', 'dim_style.field.textFit',
      'dim_style.field.dimLineColor', 'dim_style.field.extLineColor', 'dim_style.field.textColor',
      'dim_style.field.dimLineExtension', 'dim_style.field.dimLineIncrement',
      'dim_style.field.textInsideHorizontal', 'dim_style.field.textOutsideHorizontal',
      'dim_style.field.textInsideExtensions', 'dim_style.field.textOutsideFlowLine',
      'dim_style.field.continueMode']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
    for (const field of DIM_STYLE_FIELDS) {
      const key = `dim_style.field.${field.key}`;
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});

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

test('manager and modify follow the official widths, right-click menu and neutral pending state', async () => {
  const dialog = await readModule('components/DimensionStyleDialog.tsx');
  const modify = await readModule('components/DimensionStyleModify.tsx');
  const modifyA2 = await readModule('components/DimensionStyleModifyA2.tsx');
  const compare = await readModule('components/DimensionStyleCompare.tsx');
  const css = await readModule('components/dimension-style.css');
  const layout = await readModule('properties/dimension-style-layout.ts');
  assert.ok(css.includes('.dim-style--manager { width: min(521px, calc(100vw - 32px)); }'));
  assert.ok(css.includes('.dim-style--modify { width: min(566px, calc(100vw - 32px)); }'));
  assert.ok(css.includes('.dim-style--compare { width: min(580px, calc(100vw - 32px)); }'));
  assert.ok(css.includes('overflow-wrap: anywhere'), 'long names and labels wrap in the narrow layout');

  // Rename/Delete live in the row shortcut menu, and both dispatch the real commands.
  assert.ok(dialog.includes("import { ContextMenu } from './ContextMenu.tsx';"));
  assert.ok(dialog.includes('onContextMenu={event => { openRowMenu(style, event); }}'));
  assert.ok(dialog.includes('openRowMenuFromKeyboard'));
  assert.ok(dialog.includes("id: 'rename'"));
  assert.ok(dialog.includes("key: 'dim_style.rename'"));
  assert.ok(dialog.includes("id: 'delete'"));
  assert.ok(dialog.includes("key: 'dim_style.delete'"));
  assert.ok(dialog.includes('pendingKey: dimStyleDeleteReasonKey(reason)'));
  assert.ok(dialog.includes('dimStyleRenameCommand(selectedStyle.name, next)'));
  assert.ok(dialog.includes('dimStyleDeleteCommand(selectedStyle.name)'));
  assert.ok(dialog.includes('dimStyleSetCommand(selectedStyle.name)'));
  assert.ok(dialog.includes('dimStyleNewCommand(name, newBase || null)'));
  assert.ok(dialog.includes('openCompare'));
  assert.equal(dialog.includes('dim-style__actions-secondary'), false,
    'Rename/Delete are no longer permanent list buttons');
  assert.equal(dialog.includes('dim-style__badge'), false, 'the Current badge is gone');
  assert.ok(dialog.includes("t('dim_style.current_style'"), 'the current style name stays visible');
  assert.ok(dialog.includes('aria-haspopup="menu"'));
  assert.ok(dialog.includes('aria-current={style.current ?'));

  // Pending controls stay disabled with a neutral title; no badge, no dev note, no suffix.
  assert.equal(dialog.includes('pending_badge'), false);
  assert.equal(modify.includes('pending_badge'), false);
  assert.ok(dialog.includes("title={t('dim_style.pending_tip')}"));
  assert.ok(modify.includes("title={t('dim_style.pending_tip')}"));
  assert.ok(modify.includes("entry.reference ?? '—'"));
  assert.ok(dialog.includes("const pending = dimStyleListFilterPending(filter.id, styles);"));
  assert.equal(dialog.includes('t(filter.labelKey)} ({'), false, 'filter labels carry no suffix');
  assert.equal(en['dim_style.pending_tip'], 'Unavailable');
  assert.equal(zh['dim_style.pending_tip'], '当前不可用');
  for (const key of ['dim_style.pending_tip']) {
    assert.ok(en[key].length <= 24, key);
    assert.ok(zh[key].length <= 24, key);
    assert.equal(/not model|this build|未建模|本构建|pending/i.test(en[key]), false, key);
  }

  // No visible development notes remain in either view or in the A2 panels.
  for (const source of [dialog, modify, modifyA2, compare, layout]) {
    assert.equal(/AutoCAD|2024/.test(source), false, 'no reference product name');
  }
  for (const key of [
    'dim_style.hint', 'dim_style.current', 'dim_style.preview_note',
    'dim_style.manager_pending_note', 'dim_style.pending_badge', 'dim_style.pending_note',
    'dim_style.new_pending_note', 'dim_style.reset_note', 'dim_style.list_pending',
    'dim_style.center_mark.note', 'dim_style.postfix.note',
  ]) {
    assert.equal([dialog, modify, modifyA2, layout].some(source => source.includes(`'${key}'`)),
      false, key);
    assert.equal(en[key], undefined, `en:${key}`);
    assert.equal(zh[key], undefined, `zh:${key}`);
  }
  assert.deepEqual(Object.keys(en).filter(key => key.startsWith('dim_style.note.')), []);
  assert.deepEqual(Object.keys(zh).filter(key => key.startsWith('dim_style.note.')), []);
  for (const source of [dialog, modify, modifyA2]) {
    assert.equal(/dim_style\.note\./.test(source), false, 'no field development note keys');
    assert.equal(source.includes('dim-style__pending-tag'), false);
    assert.equal(source.includes('dim-style__pending-note'), false);
  }
});

test('dimension style i18n covers official tabs, groups, pending fields and compare keys', () => {
  const required = [
    'dim_style.current_style', 'dim_style.list', 'dim_style.xrefs', 'dim_style.preview_of',
    'dim_style.list_in_use_empty',
    'dim_style.description', 'dim_style.description.current',
    'dim_style.description.other', 'dim_style.description.same', 'dim_style.modify',
    'dim_style.override', 'dim_style.compare', 'dim_style.help',
    'dim_style.pending_tip',
    'dim_style.copy_of', 'dim_style.start_with', 'dim_style.annotative', 'dim_style.use_for',
    'dim_style.use_for_all', 'dim_style.continue', 'dim_style.new_title',
    'dim_style.modify_title', 'dim_style.tabs_label', 'dim_style.ok',
    'dim_style.center_mark.type', 'dim_style.center_mark.none', 'dim_style.center_mark.mark',
    'dim_style.center_mark.line',
    'dim_style.alignment.horizontal', 'dim_style.alignment.aligned', 'dim_style.alignment.iso',
    'dim_style.alignment.mixed', 'dim_style.fit_options.either', 'dim_style.fit_options.arrows',
    'dim_style.fit_options.text', 'dim_style.fit_options.both', 'dim_style.fit_options.between',
    'dim_style.fit_options.custom', 'dim_style.unit_format.custom',
    'dim_style.compare.title', 'dim_style.compare.heading', 'dim_style.compare.with',
    'dim_style.compare.summary', 'dim_style.compare.description', 'dim_style.compare.variable',
    'dim_style.compare.no_diff', 'dim_style.compare.copy', 'dim_style.compare.copied',
    'dim_style.compare.copy_failed', 'dim_style.compare.clipboard_unavailable',
    'dim_style.compare.readonly', 'dim_style.fraction_format.horizontal',
    'dim_style.fraction_format.diagonal', 'dim_style.fraction_format.not_stacked',
    'dim_style.arrow.default', 'dim_style.option.custom',
  ];
  for (const key of required) {
    assert.ok(en[key]?.trim().length > 0, `en:${key}`);
    assert.ok(zh[key]?.trim().length > 0, `zh:${key}`);
  }
  for (const tab of DIM_STYLE_TABS) {
    assert.ok(en[tab.labelKey]?.trim().length > 0, tab.labelKey);
    assert.ok(zh[tab.labelKey]?.trim().length > 0, tab.labelKey);
    for (const group of dimStyleTabLayout(tab.id).groups) {
      assert.ok(en[group.labelKey]?.trim().length > 0, group.labelKey);
      assert.ok(zh[group.labelKey]?.trim().length > 0, group.labelKey);
    }
  }
  for (const field of DIM_STYLE_ALL_FIELDS) {
    const labelKey = dimStyleFieldLabelKey(field);
    const descriptionKey = dimStyleFieldDescriptionKey(field);
    assert.ok(en[labelKey]?.trim().length > 0, labelKey);
    assert.ok(zh[labelKey]?.trim().length > 0, labelKey);
    assert.ok(en[descriptionKey]?.trim().length > 0, descriptionKey);
    assert.ok(zh[descriptionKey]?.trim().length > 0, descriptionKey);
  }
  for (const option of DIM_STYLE_UNIT_FORMAT_OPTIONS) {
    assert.ok(en[`dim_style.unit_format.${option}`]?.trim().length > 0, option);
    assert.ok(zh[`dim_style.unit_format.${option}`]?.trim().length > 0, option);
  }
  for (const option of [...DIM_STYLE_FRACTION_FORMAT_OPTIONS, ...DIM_STYLE_ARC_LENGTH_SYMBOL_OPTIONS]) {
    assert.ok(en[option.labelKey]?.trim().length > 0, `en:${option.labelKey}`);
    assert.ok(zh[option.labelKey]?.trim().length > 0, `zh:${option.labelKey}`);
  }
  const placeholders = text => [...String(text).matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
    .map(match => match[1]).sort();
  for (const key of [
    'dim_style.current_style', 'dim_style.preview_of', 'dim_style.modify_title',
    'dim_style.description.other', 'dim_style.description.same', 'dim_style.copy_of',
    'dim_style.unit_format.custom', 'dim_style.compare.summary',
    'dim_style.compare.no_diff', 'dim_style.compare.copy_failed', 'dim_style.option.custom',
  ]) {
    assert.deepEqual(placeholders(en[key]), placeholders(zh[key]), key);
  }
});
