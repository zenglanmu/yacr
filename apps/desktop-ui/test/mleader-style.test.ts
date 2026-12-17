// Multileader Style Manager model + bare MLEADERSTYLE selector contract.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { mleaderStylesOf } from '../src/cad/cad-status-shape.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  MLEADER_STYLE_FIELDS,
  currentMLeaderStyle,
  isMLeaderStyleDialogCommand,
  mleaderStyleDeleteCommand,
  mleaderStyleDraft,
  mleaderStyleFieldErrorKey,
  mleaderStyleIsStandard,
  mleaderStyleModifyCommand,
  mleaderStyleModifyPlan,
  mleaderStyleNameErrorKey,
  mleaderStyleNewCommand,
  mleaderStyleOptionKey,
  mleaderStyleRenameCommand,
  mleaderStyleRows,
  mleaderStyleSetCommand,
} from '../src/properties/mleader-style.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const styleRow = {
  name: 'Standard',
  current: true,
  pathType: 'STRAIGHT',
  contentType: 2,
  textHeight: 0.18,
  arrowheadSize: 0.18,
  landingGap: 0.09,
  doglegLength: 0.36,
  textStyleName: 'Standard',
  leftAttachment: 1,
  textAngleType: 'HORIZONTAL',
};

const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('bare MLEADERSTYLE is the dialog selector while typed forms stay argument commands', () => {
  assert.equal(isMLeaderStyleDialogCommand('MLEADERSTYLE'), true);
  assert.equal(isMLeaderStyleDialogCommand(' mleaderstyle '), true);
  assert.equal(isMLeaderStyleDialogCommand('MLEADERSTYLE NEW Detail Standard'), false);
  assert.equal(isMLeaderStyleDialogCommand('MLEADERSTYLE ?'), false);
  assert.deepEqual(localSelectorFor('MLEADERSTYLE', 'desktop'), { kind: 'multileaderStyle' });
  assert.deepEqual(localSelectorFor(' mleaderstyle ', 'mobile'), { kind: 'multileaderStyle' });
  assert.equal(localSelectorFor('MLEADERSTYLE NEW Detail', 'desktop'), null);
  for (const argument of [
    '?', 'LIST', 'NEW Detail', 'NEW Detail Standard', 'RENAME Detail Dash',
    'DELETE Detail', 'SET Standard', 'MODIFY Detail TEXT_HEIGHT 3.5 PATH_TYPE SPLINE',
  ]) {
    assert.equal(ARGUMENT_COMMANDS.MLEADERSTYLE.parse(argument), true, argument);
  }
  assert.equal(ARGUMENT_COMMANDS.MLEADERSTYLE.parse(''), false);
  assert.equal(ARGUMENT_COMMANDS.MLEADERSTYLE.parse('NEW'), false);
  assert.equal(ARGUMENT_COMMANDS.MLEADERSTYLE.parse('MODIFY Detail TEXT_HEIGHT'), false);
  assert.equal(ARGUMENT_COMMANDS.MLEADERSTYLE.parse('SET'), false);
  const typed = 'MLEADERSTYLE NEW Detail Standard';
  assert.equal(commandTextForHost(splitCommandText(typed), typed), typed, 'style names keep typed case');
});

test('multileader style name validation and command builders mirror the host grammar', () => {
  assert.equal(mleaderStyleNameErrorKey('', []), 'mleader_style.error.required');
  assert.equal(mleaderStyleNameErrorKey('a"b', []), 'mleader_style.error.invalid_name');
  assert.equal(mleaderStyleNameErrorKey('standard', ['Standard']), 'mleader_style.error.duplicate');
  assert.equal(mleaderStyleNameErrorKey('Standard', ['Standard'], 'Standard'), null);
  assert.equal(mleaderStyleSetCommand(' Standard '), 'MLEADERSTYLE SET Standard');
  assert.equal(mleaderStyleSetCommand('My Style'), 'MLEADERSTYLE SET "My Style"');
  assert.equal(mleaderStyleNewCommand('Detail', 'Standard'), 'MLEADERSTYLE NEW Detail Standard');
  assert.equal(mleaderStyleNewCommand('My Style', 'Standard'), 'MLEADERSTYLE NEW "My Style" Standard');
  assert.equal(mleaderStyleNewCommand('Detail'), 'MLEADERSTYLE NEW Detail');
  assert.equal(mleaderStyleRenameCommand('Detail', 'Dash'), 'MLEADERSTYLE RENAME Detail Dash');
  assert.equal(mleaderStyleRenameCommand('My Style', 'Dash Copy'), 'MLEADERSTYLE RENAME "My Style" "Dash Copy"');
  assert.equal(mleaderStyleDeleteCommand('Detail'), 'MLEADERSTYLE DELETE Detail');
  assert.equal(mleaderStyleDeleteCommand('a"b'), null);
  assert.equal(mleaderStyleIsStandard('standard'), true);
  assert.equal(mleaderStyleIsStandard('Callout'), false);
});

test('mleaderStyleModifyPlan emits only changed variables and reports invalid fields', () => {
  const style = { ...styleRow };
  const draft = mleaderStyleDraft(style);
  assert.deepEqual(mleaderStyleModifyPlan(style, draft), { assignments: [], errorKey: null, changed: false });
  const changed = mleaderStyleModifyPlan(style, {
    ...draft,
    textHeight: '1.5',
    pathType: 'SPLINE',
    contentType: '1',
    leftAttachment: '4',
    textAngleType: 'OPTIMIZED',
  });
  assert.equal(changed.errorKey, null);
  assert.equal(changed.changed, true);
  assert.deepEqual(changed.assignments, [
    ['TEXT_HEIGHT', '1.5'], ['LEFT_ATTACHMENT', '4'], ['PATH_TYPE', 'SPLINE'],
    ['CONTENT_TYPE', '1'], ['TEXT_ANGLE_TYPE', 'OPTIMIZED'],
  ]);
  assert.equal(
    mleaderStyleModifyCommand('Standard', changed.assignments),
    'MLEADERSTYLE MODIFY Standard TEXT_HEIGHT 1.5 LEFT_ATTACHMENT 4 PATH_TYPE SPLINE CONTENT_TYPE 1 TEXT_ANGLE_TYPE OPTIMIZED',
  );
  assert.equal(mleaderStyleModifyCommand('My Style', [['TEXT_HEIGHT', '1']]),
    'MLEADERSTYLE MODIFY "My Style" TEXT_HEIGHT 1');
  assert.equal(mleaderStyleModifyCommand('Standard', []), null);
  for (const [field, value, key] of [
    ['textHeight', '0', 'mleader_style.error.positive'],
    ['arrowheadSize', '-1', 'mleader_style.error.positive'],
    ['landingGap', '-0.1', 'mleader_style.error.nonnegative'],
    ['doglegLength', '-1', 'mleader_style.error.nonnegative'],
    ['leftAttachment', '11', 'mleader_style.error.integer_range'],
    ['leftAttachment', '2.5', 'mleader_style.error.integer'],
    ['textHeight', 'abc', 'mleader_style.error.number'],
    ['pathType', 'CURVED', 'mleader_style.error.option'],
    ['contentType', '9', 'mleader_style.error.option'],
    ['textAngleType', 'VERTICAL', 'mleader_style.error.option'],
  ]) {
    assert.equal(mleaderStyleFieldErrorKey(field, value), key, `${field}=${value}`);
  }
  assert.equal(MLEADER_STYLE_FIELDS.length, 9);
  const textStylePlan = mleaderStyleModifyPlan(style, { ...draft, textStyleName: 'Notes' });
  assert.deepEqual(textStylePlan.assignments, [['TEXT_STYLE', 'Notes']]);
  assert.equal(mleaderStyleFieldErrorKey('textStyleName', ''), 'mleader_style.error.text_style');
  assert.equal(mleaderStyleFieldErrorKey('textStyleName', 'a"b'), 'mleader_style.error.text_style');
  assert.equal(mleaderStyleOptionKey('pathType', 'SPLINE'), 'mleader_style.path.spline');
  assert.equal(mleaderStyleOptionKey('contentType', '2'), 'mleader_style.content.mtext');
  assert.equal(mleaderStyleOptionKey('textAngleType', 'OPTIMIZED'), 'mleader_style.angle.optimized');
});

test('mleaderStyles status rows parse strictly and keep current selection readable', () => {
  const status = parseCadStatus({
    ...baseStatus,
    mleaderStyles: [styleRow, { ...styleRow, name: 'Callout', current: false, pathType: 'SPLINE' }],
  });
  assert.equal(mleaderStylesOf(status).length, 2);
  assert.equal(currentMLeaderStyle(mleaderStylesOf(status))?.name, 'Standard');
  assert.equal(mleaderStyleRows({ mleaderStyles: [styleRow] }).length, 1);
  assert.equal(mleaderStyleRows(null).length, 0);
  assert.equal(mleaderStylesOf(parseCadStatus({ ...baseStatus })).length, 0);
  for (const bad of [
    { ...styleRow, pathType: 'CURVED' },
    { ...styleRow, textAngleType: 'VERTICAL' },
    { ...styleRow, leftAttachment: 11 },
    { ...styleRow, contentType: -1 },
    { ...styleRow, textHeight: '0.18' },
    { ...styleRow, current: 'yes' },
  ]) {
    assert.throws(() => parseCadStatus({ ...baseStatus, mleaderStyles: [bad] }), /CAD_STATUS_INVALID/);
  }
});

test('the Multileader Style Manager mounts through the shared chrome surface and keys exist', async () => {
  const dialog = await readModule('components/MultileaderStyleDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('mleaderStyleRows(shell.status)'));
  assert.ok(dialog.includes('mleaderStyleModifyPlan(selectedStyle, draftValues)'));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes("import './mleader-style.css'"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly multileaderStyle: boolean'));
  assert.ok(surfaces.includes('export function openMultileaderStyle()'));
  assert.ok(surfaces.includes('export function closeMultileaderStyle()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('{state.multileaderStyle ? <MultileaderStyleDialog onClose={closeMultileaderStyle} /> : null}'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openMultileaderStyle,'));
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'multileaderStyle': openMultileaderStyle(); break;"));
  for (const catalog of [zh, en]) {
    for (const key of ['mleader_style.title', 'mleader_style.hint', 'mleader_style.styles',
      'mleader_style.current', 'mleader_style.set_current', 'mleader_style.new',
      'mleader_style.rename', 'mleader_style.delete', 'mleader_style.delete_confirm',
      'mleader_style.standard_undeletable', 'mleader_style.new_name', 'mleader_style.base_style',
      'mleader_style.create', 'mleader_style.rename_name', 'mleader_style.apply_rename',
      'mleader_style.text_style', 'mleader_style.apply', 'mleader_style.reset',
      'mleader_style.no_document', 'mleader_style.empty', 'mleader_style.error.required',
      'mleader_style.error.invalid_name', 'mleader_style.error.duplicate', 'mleader_style.error.number',
      'mleader_style.error.positive', 'mleader_style.error.nonnegative', 'mleader_style.error.integer',
      'mleader_style.error.integer_range', 'mleader_style.error.option', 'mleader_style.error.failed',
      'draw.kind.mleaderstyle.hint']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
    for (const field of MLEADER_STYLE_FIELDS) {
      const key = `mleader_style.field.${field}`;
      assert.equal(typeof catalog[key], 'string', key);
    }
    for (const key of [
      'mleader_style.path.invisible', 'mleader_style.path.straight', 'mleader_style.path.spline',
      'mleader_style.content.none', 'mleader_style.content.block', 'mleader_style.content.mtext',
      'mleader_style.content.tolerance', 'mleader_style.angle.parallel',
      'mleader_style.angle.horizontal', 'mleader_style.angle.optimized',
      'mleader_style.field.textStyleName', 'mleader_style.error.text_style',
    ]) {
      assert.equal(typeof catalog[key], 'string', key);
    }
  }
});
