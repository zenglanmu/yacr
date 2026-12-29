// Split out of `mleader-style.test.ts` (piece 2) to keep both files within the 500-line gate.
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
  MLEADER_STYLE_LIST_FILTERS,
  MLEADER_STYLE_MANAGER_ACTIONS,
  currentMLeaderStyle,
  filterMLeaderStyleRows,
  isMLeaderStyleDialogCommand,
  mleaderStyleDeleteBlockKey,
  mleaderStyleDeleteCommand,
  mleaderStyleDraft,
  mleaderStyleFieldErrorKey,
  mleaderStyleIsStandard,
  mleaderStyleListFilterPending,
  mleaderStyleModifyCommand,
  mleaderStyleModifyPlan,
  mleaderStyleNameErrorKey,
  mleaderStyleNewCommand,
  mleaderStyleOptionKey,
  mleaderStylePreviewRows,
  mleaderStyleRenameCommand,
  mleaderStyleRows,
  mleaderStyleUsageCountsKnown,
  mleaderStyleSetCommand,
} from '../src/properties/mleader-style.ts';
import {
  MLEADER_STYLE_TABS,
  mleaderStyleActionRows,
  mleaderStyleGroupRows,
  mleaderStylePendingRows,
  mleaderStyleRealRows,
  mleaderStyleRowDisabled,
  mleaderStyleTab,
  mleaderStyleTabForField,
  mleaderStyleTabRows,
} from '../src/properties/mleader-style-layout.ts';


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

test('the Manager Delete guard protects Standard, the current style and real in-use rows only', () => {
  assert.equal(
    mleaderStyleDeleteBlockKey({ ...styleRow, current: false, name: 'standard' }),
    'mleader_style.standard_undeletable',
    'Standard wins over every other reason',
  );
  assert.equal(
    mleaderStyleDeleteBlockKey({ ...styleRow, current: true, name: 'Callout' }),
    'mleader_style.current_undeletable',
  );
  assert.equal(
    mleaderStyleDeleteBlockKey({ ...styleRow, current: false, name: 'Callout', inUse: true, usageCount: 2 }),
    'mleader_style.in_use_undeletable',
  );
  assert.equal(
    mleaderStyleDeleteBlockKey({ ...styleRow, current: false, name: 'Callout', inUse: false, usageCount: 0 }),
    null,
  );
  assert.equal(
    mleaderStyleDeleteBlockKey({ ...styleRow, current: false, name: 'Callout' }),
    null,
    'an older host that omits the usage pair is not guessed at',
  );
  assert.equal(
    mleaderStyleDeleteBlockKey({ ...styleRow, current: false, name: 'Callout', inUse: true }),
    null,
    'an incomplete usage pair is not trusted',
  );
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
  assert.equal(MLEADER_STYLE_FIELDS.length, 31);
  const textStylePlan = mleaderStyleModifyPlan(style, { ...draft, textStyleName: 'Notes' });
  assert.deepEqual(textStylePlan.assignments, [['TEXT_STYLE', 'Notes']]);
  assert.equal(mleaderStyleFieldErrorKey('textStyleName', ''), 'mleader_style.error.text_style');
  assert.equal(mleaderStyleFieldErrorKey('textStyleName', 'a"b'), 'mleader_style.error.text_style');
  assert.equal(mleaderStyleOptionKey('pathType', 'SPLINE'), 'mleader_style.path.spline');
  assert.equal(mleaderStyleOptionKey('contentType', '2'), 'mleader_style.content.mtext');
  assert.equal(mleaderStyleOptionKey('textAngleType', 'OPTIMIZED'), 'mleader_style.angle.optimized');
  assert.equal(mleaderStyleOptionKey('blockConnection', '1'), 'mleader_style.blockConnection.insertion');
  // Extended fields: validation refuses bad values instead of clamping.
  for (const [field, value, key] of [
    ['breakSize', '-1', 'mleader_style.error.nonnegative'],
    ['maxLeaderPoints', '-1', 'mleader_style.error.integer_nonnegative'],
    ['scaleFactor', '0', 'mleader_style.error.positive'],
    ['blockScale', '0', 'mleader_style.error.positive'],
    ['rightAttachment', '11', 'mleader_style.error.integer_range'],
    ['topAttachment', '2.5', 'mleader_style.error.integer'],
    ['autoLanding', 'yes', 'mleader_style.error.boolean'],
    ['leaderColor', 'Red', 'mleader_style.error.color'],
    ['textColor', '300', 'mleader_style.error.color'],
    ['blockColor', '#12345', 'mleader_style.error.color'],
    ['blockConnection', '2', 'mleader_style.error.option'],
    ['leaderLinetype', '', 'mleader_style.error.text'],
    ['blockName', 'a"b', 'mleader_style.error.text'],
  ]) {
    assert.equal(mleaderStyleFieldErrorKey(field, value), key, `${field}=${value}`);
  }
  const extendedDraft = {
    ...draft,
    leaderColor: '3',
    leaderLinetype: 'DASHED',
    leaderLineweight: '0.50',
    arrowheadBlock: 'ARROW',
    breakSize: '0.25',
    maxLeaderPoints: '4',
    firstSegmentAngle: '15',
    secondSegmentAngle: '30',
    autoLanding: 'false',
    annotative: 'true',
    scaleFactor: '2',
    defaultText: 'A note',
    textColor: '#112233',
    alwaysLeftJustify: 'true',
    frameText: 'true',
    rightAttachment: '2',
    topAttachment: '9',
    bottomAttachment: '10',
    blockName: 'PART',
    blockConnection: '1',
    blockColor: 'ByLayer',
    blockScale: '0.5',
  };
  const extendedPlan = mleaderStyleModifyPlan(style, extendedDraft);
  assert.equal(extendedPlan.errorKey, null);
  assert.deepEqual(extendedPlan.assignments, [
    ['BREAK_SIZE', '0.25'], ['MAX_LEADER_POINTS', '4'],
    ['FIRST_SEGMENT_ANGLE', '15'], ['SECOND_SEGMENT_ANGLE', '30'],
    ['SCALE_FACTOR', '2'], ['RIGHT_ATTACHMENT', '2'],
    ['TOP_ATTACHMENT', '9'], ['BOTTOM_ATTACHMENT', '10'], ['BLOCK_SCALE', '0.5'],
    ['BLOCK_CONNECTION', '1'],
    ['AUTO_LANDING', 'OFF'], ['ANNOTATIVE', 'ON'],
    ['ALWAYS_LEFT_JUSTIFY', 'ON'], ['FRAME_TEXT', 'ON'],
    ['LEADER_COLOR', '3'], ['LEADER_LINETYPE', 'DASHED'],
    ['LEADER_LINEWEIGHT', '0.50'], ['ARROWHEAD_BLOCK', 'ARROW'],
    ['DEFAULT_TEXT', '"A note"'], ['TEXT_COLOR', '#112233'],
    ['BLOCK_NAME', 'PART'], ['BLOCK_COLOR', 'ByLayer'],
  ]);
  assert.equal(
    mleaderStyleModifyPlan({ ...style, annotative: true }, { ...draft, annotative: 'true' }).changed,
    false,
    'an unchanged extended value is not re-sent',
  );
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
  // An older host omits the optional usage pair; a newer host carries both.
  const legacy = parseCadStatus({ ...baseStatus, mleaderStyles: [styleRow] });
  assert.equal(mleaderStylesOf(legacy)[0].inUse, undefined);
  assert.equal(mleaderStylesOf(legacy)[0].usageCount, undefined);
  const counted = parseCadStatus({
    ...baseStatus,
    mleaderStyles: [{ ...styleRow, inUse: true, usageCount: 3 }],
  });
  assert.equal(mleaderStylesOf(counted)[0].inUse, true);
  assert.equal(mleaderStylesOf(counted)[0].usageCount, 3);
  for (const bad of [
    { ...styleRow, pathType: 'CURVED' },
    { ...styleRow, textAngleType: 'VERTICAL' },
    { ...styleRow, leftAttachment: 11 },
    { ...styleRow, contentType: -1 },
    { ...styleRow, textHeight: '0.18' },
    { ...styleRow, current: 'yes' },
    { ...styleRow, inUse: true },
    { ...styleRow, usageCount: 0 },
    { ...styleRow, inUse: true, usageCount: 0 },
    { ...styleRow, inUse: false, usageCount: 2 },
    { ...styleRow, inUse: true, usageCount: 1.25 },
  ]) {
    assert.throws(() => parseCadStatus({ ...baseStatus, mleaderStyles: [bad] }), /CAD_STATUS_INVALID/);
  }
  // Extended minor-70 fields: optional on an older host, strictly validated
  // when present (never defaulted into a write).
  const extended = parseCadStatus({
    ...baseStatus,
    mleaderStyles: [{
      ...styleRow,
      leaderColor: '#112233', leaderLinetype: 'DASHED', leaderLineweight: '0.50',
      arrowheadBlock: 'ARROW', breakSize: 0.25, maxLeaderPoints: 4,
      firstSegmentAngle: 15, secondSegmentAngle: 30, autoLanding: false,
      annotative: true, scaleFactor: 2, defaultText: 'NOTE', textColor: '3',
      alwaysLeftJustify: true, frameText: true, rightAttachment: 2,
      topAttachment: 9, bottomAttachment: 10, blockName: 'PART',
      blockConnection: 1, blockColor: 'ByLayer', blockScale: 0.5,
    }],
  });
  const extendedRow = mleaderStylesOf(extended)[0];
  assert.equal(extendedRow.leaderColor, '#112233');
  assert.equal(extendedRow.autoLanding, false);
  assert.equal(extendedRow.blockConnection, 1);
  assert.equal(extendedRow.textHeight, 0.18, 'base fields stay intact');
  const legacyDraft = mleaderStyleDraft(styleRow);
  assert.equal(legacyDraft.leaderColor, 'ByBlock');
  assert.equal(legacyDraft.autoLanding, 'true');
  assert.equal(legacyDraft.rightAttachment, '1');
  assert.equal(mleaderStyleModifyPlan(styleRow, legacyDraft).changed, false,
    'opening an older host row emits no extended-field write');
  for (const bad of [
    { ...styleRow, leaderColor: 'Red' },
    { ...styleRow, leaderLinetype: '' },
    { ...styleRow, breakSize: -1 },
    { ...styleRow, maxLeaderPoints: -1 },
    { ...styleRow, scaleFactor: 0 },
    { ...styleRow, blockScale: 0 },
    { ...styleRow, autoLanding: 'yes' },
    { ...styleRow, annotative: 1 },
    { ...styleRow, rightAttachment: 11 },
    { ...styleRow, topAttachment: 1.5 },
    { ...styleRow, blockConnection: 2 },
    { ...styleRow, blockColor: '#12345' },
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
      'mleader_style.current_style', 'mleader_style.list', 'mleader_style.list_all',
      'mleader_style.list_in_use', 'mleader_style.list_pending',
      'mleader_style.list_in_use_empty', 'mleader_style.preview_of',
      'mleader_style.preview_summary', 'mleader_style.preview_note', 'mleader_style.modify',
      'mleader_style.rename_extension', 'mleader_style.help', 'mleader_style.help_pending',
      'mleader_style.close', 'mleader_style.create_new_title', 'mleader_style.new_style_name',
      'mleader_style.start_with', 'mleader_style.annotative',
      'mleader_style.annotative_pending', 'mleader_style.continue', 'mleader_style.modify_title',
      'mleader_style.tabs_label', 'mleader_style.ok', 'mleader_style.cancel',
      'mleader_style.pending.field', 'mleader_style.pending.notice',
      'mleader_style.note.dogleg', 'mleader_style.note.landingGap',
      'mleader_style.note.leftAttachment', 'mleader_style.note.textAngle',
      'mleader_style.current_undeletable', 'mleader_style.in_use_undeletable',
      'mleader_style.text_style_button_title',
      'draw.kind.mleaderstyle.hint']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
    assert.equal('mleader_style.use_for' in catalog, false, 'the Create New Use for field is not official');
    assert.equal('mleader_style.use_for_pending' in catalog, false);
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
  const devEn = /not model+ed|in this build|this build|this host|older host|development|official|reference placeholder|reference default|not implemented|not editable|AutoCAD|2024|\bhost\b|placeholder|snapshot/i;
  const devZh = /未建模|本构建|本宿主|开发|官方|参考占位|参考默认|未实现|宿主|AutoCAD|2024|占位|快照/;
  for (const key of Object.keys(en).filter(key => key.startsWith('mleader_style.'))) {
    assert.doesNotMatch(en[key], devEn, key);
    assert.doesNotMatch(zh[key], devZh, key);
  }
});
export { baseStatus, en, styleRow, zh };
