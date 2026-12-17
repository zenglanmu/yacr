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
  DIM_STYLE_FIELDS,
  currentDimensionStyle,
  dimensionStyleRows,
  dimStyleDeleteCommand,
  dimStyleDraft,
  dimStyleFieldErrorKey,
  dimStyleIsStandard,
  dimStyleModifyCommand,
  dimStyleModifyPlan,
  dimStyleNameErrorKey,
  dimStyleNewCommand,
  dimStyleRenameCommand,
  dimStyleSetCommand,
  isDimensionStyleDialogCommand,
} from '../src/properties/dimension-style.ts';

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
    postfix: ' mm',
    textStyleName: 'Notes',
    suppressExt1: 'true',
    suppressDim2: 'true',
  });
  assert.equal(extra.errorKey, null);
  assert.deepEqual(extra.assignments, [
    ['DIMTAD', '2'], ['DIMPOST', '" mm"'], ['DIMTXSTY', 'Notes'],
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
    ['scale', '0', 'dim_style.error.positive'],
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
  assert.equal(DIM_STYLE_FIELDS.length, 21);
  assert.equal(DIM_STYLE_BOOLEAN_FIELDS.length, 9);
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
});

test('dimStyles status rows parse strictly and keep current selection readable', () => {
  const status = parseCadStatus({ ...baseStatus, dimStyles: [styleRow, { ...styleRow, name: 'Detail', current: false }] });
  assert.equal(dimStylesOf(status).length, 2);
  assert.equal(currentDimensionStyle(dimStylesOf(status))?.name, 'Standard');
  assert.equal(dimensionStyleRows({ dimStyles: [styleRow] }).length, 1);
  assert.equal(dimensionStyleRows(null).length, 0);
  const older = parseCadStatus({ ...baseStatus });
  assert.equal(dimStylesOf(older).length, 0);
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
    for (const key of ['dim_style.title', 'dim_style.hint', 'dim_style.styles', 'dim_style.current',
      'dim_style.set_current', 'dim_style.new', 'dim_style.rename', 'dim_style.delete',
      'dim_style.delete_confirm', 'dim_style.standard_undeletable', 'dim_style.new_name',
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
