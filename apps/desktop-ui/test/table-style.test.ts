// Table Style dialog model + bare TABLESTYLE selector + tableStyle status.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { tableStyleOf } from '../src/cad/cad-status-shape.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import { isTableStyleArgument } from '../src/commands/argument-command-predicates.ts';
import {
  TABLE_ALIGNMENT_CODES,
  TABLE_BORDER_DEFAULT_DOUBLE_SPACING,
  TABLE_BORDER_EDGES,
  TABLE_LINEWEIGHT_OPTIONS,
  effectiveTableRow,
  isTableStyleDialogCommand,
  tableBorderButtonPatch,
  tableBorderButtonPressed,
  tableRowBorderSpacing,
  tableRowDoubleLine,
  tableRowLinked,
  tableRowSetBorderSpacing,
  tableRowSetDoubleLine,
  tableStyleDraft,
  tableStyleDraftErrorKey,
  tableStylePlan,
  tableStyleState,
} from '../src/cad/table-style.ts';
import type { CadTableStyleStatus, TableStyleDraft } from '../src/cad/table-style.ts';

setCommandCatalog([...HOST_NAMES]);

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const style: CadTableStyleStatus = {
  tableId: '7',
  name: 'Standard',
  description: '',
  horizontalMargin: 0.06,
  verticalMargin: 0.06,
  dataRow: { textHeight: 2.5, textStyleName: 'Standard', alignment: 'MC' },
  titleSuppressed: false,
  headerSuppressed: false,
};

const fullBorder = (overrides = {}) => ({
  visible: true,
  doubleSpacing: 0.25,
  color: { rgb: [0, 0, 255] as const, aci: 5 },
  lineweightHundredths: 50,
  ...overrides,
});

/** A snapshot carrying every additive appearance field the host projects. */
const styled: CadTableStyleStatus = {
  ...style,
  dataRow: {
    textHeight: 2.5,
    textStyleName: 'Standard',
    alignment: 'MC',
    textColor: { rgb: [255, 0, 0], aci: 1 },
    fillColor: { rgb: [255, 255, 0], aci: 2 },
    borders: {
      top: fullBorder(),
      right: fullBorder(),
      bottom: fullBorder(),
      left: fullBorder(),
    },
  },
};
const baseStatus = {
  documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('bare TABLESTYLE opens the dialog while typed forms stay argument commands', () => {
  assert.equal(isTableStyleDialogCommand('TABLESTYLE'), true);
  assert.equal(isTableStyleDialogCommand(' tablestyle '), true);
  assert.equal(isTableStyleDialogCommand('TABLESTYLE Report MARGIN 0.2 0.3'), false);
  assert.deepEqual(localSelectorFor('TABLESTYLE', 'desktop'), { kind: 'tableStyle' });
  assert.deepEqual(localSelectorFor(' tablestyle ', 'mobile'), { kind: 'tableStyle' });
  assert.equal(localSelectorFor('TABLESTYLE Report MARGIN 0.2 0.3', 'desktop'), null);
  const doc = { documentLabel: 'plan.dwg', loading: false };
  const report = 'TABLESTYLE Report DESC Bill of materials MARGIN 0.2 0.1';
  assert.equal(isTableStyleArgument('Report DESC Bill of materials MARGIN 0.2 0.1'), true);
  assert.equal(isTableStyleArgument(''), false);
  assert.equal(isTableStyleArgument('MARGIN -1 2'), false);
  assert.equal(isTableStyleArgument('BORDER TOP SINGLE 2'), false);
  assert.equal(isTableStyleArgument('ROW DATA ALIGN XX'), false);
  assert.equal(admitCommandText(report, { status: doc }).kind, 'admitted');
  assert.equal(commandTextForHost(splitCommandText(report), report), report, 'description keeps case');
});

test('the draft maps the live style and emits only changed TABLESTYLE fields', () => {
  assert.deepEqual(tableStyleState({ tableStyle: style }), style);
  assert.equal(tableStyleState({ tableStyle: null }), null);
  assert.equal(tableStyleState({}), null);
  const draft = tableStyleDraft(style);
  assert.equal(draft.name, 'Standard');
  assert.equal(draft.horizontalMargin, '0.06');
  assert.deepEqual(tableStylePlan(style, draft), { command: null, errorKey: null, changed: false });

  const rowData = { ...draft, rows: { ...draft.rows, data: { ...draft.rows.data, textHeight: '4', alignment: 'TC' as const } } };
  assert.equal(tableStylePlan(style, rowData).command, 'TABLESTYLE ROW DATA HEIGHT 4 TEXTSTYLE Standard ALIGN TC');
  assert.equal(
    tableStylePlan(style, { ...draft, horizontalMargin: '0.2', verticalMargin: '0.1' }).command,
    'TABLESTYLE MARGIN 0.2 0.1',
  );
  assert.equal(tableStylePlan(style, { ...draft, titleShown: false }).command, 'TABLESTYLE TITLE OFF');
  assert.equal(tableStylePlan(style, { ...draft, headerShown: false }).command, 'TABLESTYLE HEADER OFF');
  assert.equal(tableStylePlan(style, { ...draft, description: 'Bill of materials' }).command, 'TABLESTYLE DESC Bill of materials');
  const titleRow = {
    ...draft,
    rows: { ...draft.rows, title: { ...draft.rows.title, textHeight: '6', alignment: 'TL' as const } },
  };
  assert.equal(tableStylePlan(style, titleRow).command, 'TABLESTYLE ROW TITLE HEIGHT 6 TEXTSTYLE Standard ALIGN TL');

  const renamed = {
    ...titleRow,
    name: 'Report',
    description: 'BOM style',
    horizontalMargin: '0.2',
    verticalMargin: '0.3',
    headerShown: false,
  };
  assert.equal(
    tableStylePlan(style, renamed).command,
    'TABLESTYLE Report MARGIN 0.2 0.3 DIRECTION DOWN TITLE ON HEADER OFF '
    + 'ROW DATA HEIGHT 2.5 TEXTSTYLE Standard ALIGN MC FORMAT DATATYPE General UNIT Unitless COLOR BYLAYER FILL NONE BORDERCOLOR BYLAYER '
    + 'LINEWEIGHT BYLAYER BORDER TOP SINGLE BORDER RIGHT SINGLE BORDER BOTTOM SINGLE BORDER LEFT SINGLE '
    + 'ROW TITLE HEIGHT 6 TEXTSTYLE Standard ALIGN TL FORMAT DATATYPE General UNIT Unitless COLOR BYLAYER FILL NONE BORDERCOLOR BYLAYER '
    + 'LINEWEIGHT BYLAYER BORDER TOP SINGLE BORDER RIGHT SINGLE BORDER BOTTOM SINGLE BORDER LEFT SINGLE '
    + 'ROW HEADER HEIGHT 2.5 TEXTSTYLE Standard ALIGN MC FORMAT DATATYPE General UNIT Unitless COLOR BYLAYER FILL NONE BORDERCOLOR BYLAYER '
    + 'LINEWEIGHT BYLAYER BORDER TOP SINGLE BORDER RIGHT SINGLE BORDER BOTTOM SINGLE BORDER LEFT SINGLE '
    + 'DESC BOM style',
  );
  assert.equal(tableStylePlan(style, renamed).changed, true);
});

test('linked title/header rows inherit data until edited; invalid drafts are refused locally', () => {
  assert.equal(tableRowLinked(style, 'title'), true);
  assert.deepEqual(effectiveTableRow(style, 'title'), style.dataRow);
  const distinct: CadTableStyleStatus = {
    ...style,
    titleRow: { textHeight: 6, textStyleName: 'Standard', alignment: 'TL' },
  };
  assert.equal(tableRowLinked(distinct, 'title'), false);
  assert.equal(effectiveTableRow(distinct, 'title').textHeight, 6);
  const distinctDraft = tableStyleDraft(distinct);
  assert.equal(distinctDraft.rows.title.textHeight, '6');
  assert.equal(tableStylePlan(distinct, distinctDraft).changed, false);

  const draft = tableStyleDraft(style);
  for (const [patch, key] of [
    [{ name: '' }, 'table_style.error.name_required'],
    [{ name: 'Two Words' }, 'table_style.error.name_invalid'],
    [{ description: 'a\nb' }, 'table_style.error.description_invalid'],
    [{ horizontalMargin: '' }, 'table_style.error.margin_required'],
    [{ horizontalMargin: '-1' }, 'table_style.error.margin_negative'],
    [{ horizontalMargin: 'abc' }, 'table_style.error.margin_invalid'],
    [{ rows: { ...draft.rows, data: { ...draft.rows.data, textHeight: '' } } }, 'table_style.error.height_required'],
    [{ rows: { ...draft.rows, data: { ...draft.rows.data, textHeight: '0' } } }, 'table_style.error.height_positive'],
    [{ rows: { ...draft.rows, data: { ...draft.rows.data, textHeight: 'x' } } }, 'table_style.error.height_invalid'],
    [{ rows: { ...draft.rows, data: { ...draft.rows.data, textStyleName: '' } } }, 'table_style.error.text_style_required'],
    [{ rows: { ...draft.rows, data: { ...draft.rows.data, textStyleName: 'Bad Name' } } }, 'table_style.error.text_style_invalid'],
    [{ rows: { ...draft.rows, data: { ...draft.rows.data, alignment: 'XX' as never } } }, 'table_style.error.alignment_invalid'],
    [{ rows: { ...draft.rows, data: { ...draft.rows.data, textColor: 'aci:0' } } }, 'table_style.error.color_invalid'],
    [{ rows: { ...draft.rows, data: { ...draft.rows.data, fillColor: 'aci:256' } } }, 'table_style.error.color_invalid'],
    [{ rows: { ...draft.rows, data: { ...draft.rows.data, fillColor: 'NOPE' } } }, 'table_style.error.color_invalid'],
    [{ rows: { ...draft.rows, data: { ...draft.rows.data, borderColor: 'MIXED' } } }, 'table_style.error.color_invalid'],
    [{ rows: { ...draft.rows, data: { ...draft.rows.data, lineweight: '0.37' } } }, 'table_style.error.lineweight_invalid'],
    [{ rows: { ...draft.rows, data: { ...draft.rows.data, borders: { ...draft.rows.data.borders, top: { visible: true, spacing: '' } } } } }, 'table_style.error.spacing_required'],
    [{ rows: { ...draft.rows, data: { ...draft.rows.data, borders: { ...draft.rows.data.borders, top: { visible: true, spacing: '-1' } } } } }, 'table_style.error.spacing_negative'],
    [{ rows: { ...draft.rows, data: { ...draft.rows.data, borders: { ...draft.rows.data.borders, top: { visible: true, spacing: 'abc' } } } } }, 'table_style.error.spacing_invalid'],
  ] as const) {
    const bad = { ...draft, ...patch } as TableStyleDraft;
    assert.equal(tableStyleDraftErrorKey(style, bad), key, JSON.stringify(patch));
    assert.equal(tableStylePlan(style, bad).command, null);
  }
  const withDescription: CadTableStyleStatus = { ...style, description: 'Existing' };
  assert.equal(
    tableStyleDraftErrorKey(withDescription, tableStyleDraft(withDescription)),
    null,
  );
  assert.equal(
    tableStyleDraftErrorKey(withDescription, { ...tableStyleDraft(withDescription), description: '' }),
    'table_style.error.description_clear_unsupported',
  );
  assert.equal(TABLE_ALIGNMENT_CODES.length, 9);
});

test('the draft maps the modelled row appearance and emits only changed TABLESTYLE fields', () => {
  const draft = tableStyleDraft(styled);
  assert.equal(draft.rows.data.textColor, 'aci:1');
  assert.equal(draft.rows.data.fillColor, 'aci:2');
  assert.equal(draft.rows.data.borderColor, 'aci:5');
  assert.equal(draft.rows.data.lineweight, '0.50');
  assert.equal(draft.rows.data.borders.top.visible, true);
  assert.equal(draft.rows.data.borders.top.spacing, '0.25');
  assert.equal(tableRowDoubleLine(draft.rows.data), true);
  assert.equal(tableRowBorderSpacing(draft.rows.data), '0.25');
  assert.deepEqual(tableStylePlan(styled, draft), { command: null, errorKey: null, changed: false });

  const changed = {
    ...draft,
    rows: {
      ...draft.rows,
      data: {
        ...draft.rows.data,
        textColor: 'aci:3',
        fillColor: 'NONE',
        borderColor: 'BYLAYER',
        lineweight: '0.25',
        borders: {
          ...draft.rows.data.borders,
          top: { visible: false, spacing: '0.25' },
        },
      },
    },
  };
  assert.equal(
    tableStylePlan(styled, changed).command,
    'TABLESTYLE ROW DATA COLOR 3 FILL NONE BORDERCOLOR BYLAYER LINEWEIGHT 0.25 BORDER TOP OFF',
  );
  // Clearing a fill sends the symbolic `NONE` and clearing a colour `BYLAYER`.
  const cleared = {
    ...draft,
    rows: { ...draft.rows, data: { ...draft.rows.data, fillColor: 'NONE', textColor: 'BYLAYER' } },
  };
  assert.equal(
    tableStylePlan(styled, cleared).command,
    'TABLESTYLE ROW DATA COLOR BYLAYER FILL NONE',
  );
  // A new double-line spacing on a visible edge is sent with its value.
  const spaced = {
    ...draft,
    rows: {
      ...draft.rows,
      data: {
        ...draft.rows.data,
        borders: {
          ...draft.rows.data.borders,
          top: { visible: true, spacing: '0.4' },
        },
      },
    },
  };
  assert.equal(
    tableStylePlan(styled, spaced).command,
    'TABLESTYLE ROW DATA BORDER TOP DOUBLE 0.4',
  );
  // Hiding an edge with a stored double spacing and changing that spacing in
  // one write keeps the spacing: the plan states it before `OFF`.
  const hiddenSpaced = {
    ...draft,
    rows: {
      ...draft.rows,
      data: {
        ...draft.rows.data,
        borders: {
          ...draft.rows.data.borders,
          top: { visible: false, spacing: '0.4' },
        },
      },
    },
  };
  assert.equal(
    tableStylePlan(styled, hiddenSpaced).command,
    'TABLESTYLE ROW DATA BORDER TOP DOUBLE 0.4 BORDER TOP OFF',
  );
});

test('double-line and border-pattern helpers update all four edges or one edge', () => {
  const draft = tableStyleDraft(style);
  const row = draft.rows.data;
  assert.equal(TABLE_BORDER_EDGES.length, 4);
  assert.equal(TABLE_BORDER_EDGES.every(edge => row.borders[edge].visible), true);
  assert.equal(tableBorderButtonPressed(row, 'all'), true);
  assert.equal(tableBorderButtonPressed(row, 'none'), false);

  const none = { ...row, ...tableBorderButtonPatch(row, 'none') };
  assert.equal(TABLE_BORDER_EDGES.every(edge => !none.borders[edge].visible), true);
  assert.equal(tableBorderButtonPressed(none, 'none'), true);
  assert.equal(tableBorderButtonPressed(none, 'all'), false);
  const top = { ...none, ...tableBorderButtonPatch(none, 'top') };
  assert.equal(top.borders.top.visible, true);
  assert.equal(top.borders.right.visible, false);
  assert.equal(tableBorderButtonPressed(top, 'top'), true);
  const all = { ...top, ...tableBorderButtonPatch(top, 'all') };
  assert.equal(TABLE_BORDER_EDGES.every(edge => all.borders[edge].visible), true);
  assert.deepEqual(tableBorderButtonPatch(row, 'outside'), {});
  assert.deepEqual(tableBorderButtonPatch(row, 'inside'), {});
  assert.equal(tableBorderButtonPressed(row, 'outside'), false);

  const off = { ...row, ...tableRowSetDoubleLine(row, false) };
  assert.equal(tableRowDoubleLine(off), false);
  assert.equal(TABLE_BORDER_EDGES.every(edge => off.borders[edge].spacing === '0'), true);
  const on = { ...off, ...tableRowSetDoubleLine(off, true) };
  assert.equal(tableRowDoubleLine(on), true);
  assert.equal(
    TABLE_BORDER_EDGES.every(edge => on.borders[edge].spacing === TABLE_BORDER_DEFAULT_DOUBLE_SPACING),
    true,
  );
  const overridden = { ...on, ...tableRowSetBorderSpacing(on, '0.3') };
  assert.equal(TABLE_BORDER_EDGES.every(edge => overridden.borders[edge].spacing === '0.3'), true);
  assert.equal(tableRowBorderSpacing(overridden), '0.3');
  assert.equal(TABLE_LINEWEIGHT_OPTIONS.includes('0.25'), true);
  assert.equal(TABLE_LINEWEIGHT_OPTIONS.includes('0.37'), false);
});

test('stored true colours and per-edge differences are kept until replaced, and blocked on rename', () => {
  const trueColor: CadTableStyleStatus = {
    ...styled,
    dataRow: {
      ...styled.dataRow,
      textColor: { rgb: [12, 34, 56] },
      borders: {
        ...styled.dataRow.borders,
        top: { ...styled.dataRow.borders.top, color: { rgb: [12, 34, 56] } },
      },
    },
  };
  const draft = tableStyleDraft(trueColor);
  assert.equal(draft.rows.data.textColor, '#0c2238');
  assert.equal(draft.rows.data.borderColor, 'MIXED');
  assert.equal(tableStylePlan(trueColor, draft).changed, false);

  // Changing another field leaves the true colour and mixed border colour alone.
  const heightOnly = {
    ...draft,
    rows: { ...draft.rows, data: { ...draft.rows.data, textHeight: '4' } },
  };
  assert.equal(
    tableStylePlan(trueColor, heightOnly).command,
    'TABLESTYLE ROW DATA HEIGHT 4 TEXTSTYLE Standard ALIGN MC',
  );
  // A palette pick replaces the true colour through the typed field.
  const palette = {
    ...heightOnly,
    rows: { ...heightOnly.rows, data: { ...heightOnly.rows.data, textColor: 'aci:7' } },
  };
  assert.equal(
    tableStylePlan(trueColor, palette).command,
    'TABLESTYLE ROW DATA HEIGHT 4 TEXTSTYLE Standard ALIGN MC COLOR 7',
  );
  // A non-writable token cannot be written on its own.
  const badPick = {
    ...draft,
    rows: { ...draft.rows, data: { ...draft.rows.data, textColor: '#112233' } },
  };
  assert.equal(tableStylePlan(trueColor, badPick).errorKey, 'table_style.error.color_invalid');
  // Renaming cannot preserve a true colour or a mixed border colour.
  assert.equal(
    tableStylePlan(trueColor, { ...draft, name: 'Report' }).errorKey,
    'table_style.error.appearance_unexpressible',
  );
  // Once every row set's values are writable, the rename plan resends every field.
  const fixed = { ...draft.rows.data, textColor: 'aci:7', borderColor: 'aci:5' };
  const unified = {
    ...draft,
    name: 'Report',
    rows: {
      ...draft.rows,
      data: fixed,
      title: { ...draft.rows.title, textColor: 'aci:7', borderColor: 'aci:5' },
      header: { ...draft.rows.header, textColor: 'aci:7', borderColor: 'aci:5' },
    },
  };
  const copy = tableStylePlan(trueColor, unified);
  assert.equal(copy.errorKey, null);
  assert.ok(copy.command?.startsWith('TABLESTYLE Report '));
  assert.ok(copy.command?.includes('COLOR 7'));
  assert.ok(copy.command?.includes('BORDERCOLOR 5'));
});

test('tableStyle status parses strictly and is optional for older hosts', () => {
  const status = parseCadStatus({ ...baseStatus, tableStyle: style });
  assert.equal(tableStyleOf(status)?.name, 'Standard');
  assert.equal(tableStyleOf(parseCadStatus({ ...baseStatus })), null);
  const distinct = { ...style, titleRow: { textHeight: 6, textStyleName: 'Standard', alignment: 'TL' }, titleSuppressed: true };
  assert.equal(tableStyleOf(parseCadStatus({ ...baseStatus, tableStyle: distinct }))?.titleRow?.textHeight, 6);
  // The additive appearance fields parse strictly when present.
  const parsed = parseCadStatus({ ...baseStatus, tableStyle: styled });
  assert.equal(tableStyleOf(parsed)?.dataRow.textColor?.aci, 1);
  assert.equal(tableStyleOf(parsed)?.dataRow.fillColor?.rgb[2], 0);
  assert.equal(tableStyleOf(parsed)?.dataRow.borders?.top.lineweightHundredths, 50);
  assert.equal(tableStyleOf(parsed)?.dataRow.borders?.left.doubleSpacing, 0.25);
  // A true colour has no canonical ACI index and is still a valid colour.
  const trueColor = { ...styled, dataRow: { ...styled.dataRow, textColor: { rgb: [12, 34, 56], aci: null } } };
  assert.equal(tableStyleOf(parseCadStatus({ ...baseStatus, tableStyle: trueColor }))?.dataRow.textColor?.rgb[1], 34);
  for (const bad of [
    { ...style, tableId: '' },
    { ...style, name: '' },
    { ...style, horizontalMargin: -1 },
    { ...style, dataRow: { ...style.dataRow, alignment: 'XX' } },
    { ...style, dataRow: { ...style.dataRow, textHeight: 0 } },
    { ...style, titleRow: { textHeight: '6', textStyleName: 'Standard', alignment: 'TL' } },
    { ...style, headerSuppressed: 'no' },
    { ...styled, dataRow: { ...styled.dataRow, textColor: { rgb: [255, 0] } } },
    { ...styled, dataRow: { ...styled.dataRow, textColor: { rgb: [255, 0, 0.5], aci: 1 } } },
    { ...styled, dataRow: { ...styled.dataRow, textColor: { rgb: [255, 0, 0], aci: 0 } } },
    { ...styled, dataRow: { ...styled.dataRow, fillColor: { rgb: [256, 0, 0], aci: 1 } } },
    { ...styled, dataRow: { ...styled.dataRow, fillColor: { rgb: [255, 255, 0], aci: 256 } } },
    { ...styled, dataRow: { ...styled.dataRow, textColor: { rgb: [0, 0, 0], aci: 1 } } },
    { ...styled, dataRow: { ...styled.dataRow, borders: { top: fullBorder(), right: fullBorder(), bottom: fullBorder() } } },
    { ...styled, dataRow: { ...styled.dataRow, borders: { ...styled.dataRow.borders, top: fullBorder({ visible: 'yes' }) } } },
    { ...styled, dataRow: { ...styled.dataRow, borders: { ...styled.dataRow.borders, top: fullBorder({ doubleSpacing: -0.1 }) } } },
    { ...styled, dataRow: { ...styled.dataRow, borders: { ...styled.dataRow.borders, top: fullBorder({ color: { rgb: [0, 0, 255], aci: 999 } }) } } },
    { ...styled, dataRow: { ...styled.dataRow, borders: { ...styled.dataRow.borders, top: fullBorder({ lineweightHundredths: 1.5 }) } } },
    { ...styled, dataRow: { ...styled.dataRow, borders: { ...styled.dataRow.borders, top: fullBorder({ lineweightHundredths: -1 }) } } },
    { ...styled, dataRow: { ...styled.dataRow, borders: { ...styled.dataRow.borders, top: fullBorder({ lineweightHundredths: 70000 }) } } },
  ]) {
    assert.throws(() => parseCadStatus({ ...baseStatus, tableStyle: bad }), /CAD_STATUS_INVALID/);
  }
});

test('the Table Style dialog mounts through the shared chrome surface and keys exist', async () => {
  const dialog = await readModule('components/TableStyleDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('tableStyleState(shell.status)'));
  assert.ok(dialog.includes('await shell.submitCommand(plan.command)'));
  assert.ok(dialog.includes("import './table-style.css'"));
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(dialog), false, 'no hardcoded CJK');
  // The preview draws the table from the real draft rows (visible Title/Header/
  // Data row sets, alignment, colours and border edges) instead of a summary
  // list, and keeps the reference "Preview of: <name>" heading.
  assert.ok(dialog.includes('data-preview-table="true"'));
  assert.ok(dialog.includes('table-style__preview-row'));
  assert.ok(dialog.includes('table-style__preview-cell'));
  assert.ok(dialog.includes('table-style__preview-cell--title'));
  assert.ok(dialog.includes('data-direction={draft.direction}'));
  assert.equal(dialog.includes('table-style__summary-clause'), false);
  assert.equal(dialog.includes('data-preview-summary'), false);
  assert.equal(dialog.includes("t('table_style.preview_note')"), false);
  assert.equal(dialog.includes("t('table_style.hint')"), false);
  assert.equal(dialog.includes('table-style__badge'), false);
  const css = await readModule('components/table-style.css');
  assert.ok(css.includes('width: min(521px, calc(100vw - 32px))'),
    'the Manager targets the reference width');
  assert.ok(css.includes('min-height: min(359px, calc(100vh - 32px))'));
  assert.ok(css.includes(".table-style[data-mode='modify']"));
  assert.ok(css.includes('.table-style[data-mode=\'create\']'));
  assert.equal(css.includes('min(780px'), false, 'the old 780px width is gone');
  assert.ok(css.includes('.table-style__preview-cell'));
  assert.ok(css.includes('grid-template-columns: repeat(3, minmax(0, 1fr))'));
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly tableStyle: boolean'));
  assert.ok(surfaces.includes('export function openTableStyleDialog()'));
  assert.ok(surfaces.includes('export function closeTableStyleDialog()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes('{state.tableStyle ? <TableStyleDialog onClose={closeTableStyleDialog} /> : null}'));
  const app = await readModule('App.tsx');
  assert.ok(app.includes('openTableStyleDialog,'));
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'tableStyle': openTableStyleDialog(); break;"));
  for (const catalog of [zh, en]) {
    for (const key of ['table_style.title', 'table_style.hint', 'table_style.no_document',
      'table_style.no_table', 'table_style.general_section', 'table_style.name',
      'table_style.description', 'table_style.margins_section', 'table_style.margin_horizontal',
      'table_style.margin_vertical', 'table_style.titles_section', 'table_style.title_shown',
      'table_style.header_shown', 'table_style.rows_section', 'table_style.row.data',
      'table_style.row.title', 'table_style.row.header', 'table_style.row_linked',
      'table_style.row_height', 'table_style.row_text_style', 'table_style.row_alignment',
      'table_style.boundary_section', 'table_style.boundary_note', 'table_style.apply',
      'table_style.reset', 'table_style.error.name_required', 'table_style.error.name_invalid',
      'table_style.current_style', 'table_style.styles', 'table_style.list', 'table_style.list.all_styles',
      'table_style.preview_of', 'table_style.preview_note', 'table_style.set_current',
      'table_style.new', 'table_style.modify', 'table_style.delete', 'table_style.close',
      'table_style.help', 'table_style.help_pending', 'table_style.ok', 'table_style.cancel',
      'table_style.continue', 'table_style.create_title', 'table_style.new_style_name',
      'table_style.start_with', 'table_style.modify_title', 'table_style.tab.general',
      'table_style.tab.text', 'table_style.tab.borders', 'table_style.pending.field',
      'table_style.error.name_exists',
      'table_style.error.description_invalid', 'table_style.error.description_clear_unsupported',
      'table_style.error.margin_required', 'table_style.error.margin_invalid',
      'table_style.error.margin_negative', 'table_style.error.height_required',
      'table_style.error.height_invalid', 'table_style.error.height_positive',
      'table_style.error.text_style_required', 'table_style.error.text_style_invalid',
      'table_style.error.alignment_invalid', 'table_style.error.failed',
      'table_style.mixed', 'table_style.error.spacing_required',
      'table_style.error.spacing_invalid', 'table_style.error.spacing_negative',
      'table_style.error.color_invalid', 'table_style.error.lineweight_invalid',
      'table_style.error.appearance_unexpressible',
      'table_style.note.color_palette', 'table_style.note.border_color_palette',
      'table_style.note.border_lineweight', 'table_style.note.border_spacing',
      'table_style.pending.border_buttons',
      'draw.kind.tablestyle', 'draw.kind.tablestyle.hint']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  assert.match(en['draw.kind.tablestyle.hint'], /Table Style dialog/i);
  assert.doesNotMatch(en['draw.kind.tablestyle.hint'], /not implemented/i);
});

test('table direction and row data format are real draft fields and typed TABLESTYLE writes', () => {
  const upFormat: CadTableStyleStatus = {
    ...style,
    direction: 'up',
    dataRow: {
      ...style.dataRow,
      format: { dataType: 'Decimal Number', unitType: 'Unitless', formatString: '%lu2%pr2' },
    },
  };
  const draft = tableStyleDraft(upFormat);
  assert.equal(draft.direction, 'up');
  assert.deepEqual(draft.rows.data.format, {
    dataType: 'Decimal Number',
    unitType: 'Unitless',
    formatString: '%lu2%pr2',
  });
  assert.deepEqual(tableStylePlan(upFormat, draft), { command: null, errorKey: null, changed: false });

  assert.equal(
    tableStylePlan(upFormat, { ...draft, direction: 'down' }).command,
    'TABLESTYLE DIRECTION DOWN',
  );
  const whole = {
    ...draft,
    rows: {
      ...draft.rows,
      data: {
        ...draft.rows.data,
        format: { dataType: 'Whole Number', unitType: 'Unitless', formatString: '%lu2' },
      },
    },
  };
  assert.equal(
    tableStylePlan(upFormat, whole).command,
    'TABLESTYLE ROW DATA FORMAT DATATYPE Whole Number UNIT Unitless FMT %lu2',
  );
  // Clearing the format string omits FMT; the host defaults it to empty.
  const cleared = {
    ...draft,
    rows: {
      ...draft.rows,
      data: {
        ...draft.rows.data,
        format: { dataType: 'General', unitType: 'Unitless', formatString: '' },
      },
    },
  };
  assert.equal(
    tableStylePlan(upFormat, cleared).command,
    'TABLESTYLE ROW DATA FORMAT DATATYPE General UNIT Unitless',
  );
  // An invalid data-type/unit pair is refused before any command is assembled.
  const invalid = {
    ...draft,
    rows: {
      ...draft.rows,
      data: {
        ...draft.rows.data,
        format: { dataType: 'General', unitType: 'Distance', formatString: '' },
      },
    },
  };
  assert.equal(tableStylePlan(upFormat, invalid).errorKey, 'table_cell_format.error.unit_mismatch');
});
