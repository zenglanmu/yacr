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
  effectiveTableRow,
  isTableStyleDialogCommand,
  tableRowLinked,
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
    'TABLESTYLE Report MARGIN 0.2 0.3 TITLE ON HEADER OFF ROW DATA HEIGHT 2.5 TEXTSTYLE Standard ALIGN MC '
    + 'ROW TITLE HEIGHT 6 TEXTSTYLE Standard ALIGN TL ROW HEADER HEIGHT 2.5 TEXTSTYLE Standard ALIGN MC '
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

test('tableStyle status parses strictly and is optional for older hosts', () => {
  const status = parseCadStatus({ ...baseStatus, tableStyle: style });
  assert.equal(tableStyleOf(status)?.name, 'Standard');
  assert.equal(tableStyleOf(parseCadStatus({ ...baseStatus })), null);
  const distinct = { ...style, titleRow: { textHeight: 6, textStyleName: 'Standard', alignment: 'TL' }, titleSuppressed: true };
  assert.equal(tableStyleOf(parseCadStatus({ ...baseStatus, tableStyle: distinct }))?.titleRow?.textHeight, 6);
  for (const bad of [
    { ...style, tableId: '' },
    { ...style, name: '' },
    { ...style, horizontalMargin: -1 },
    { ...style, dataRow: { ...style.dataRow, alignment: 'XX' } },
    { ...style, dataRow: { ...style.dataRow, textHeight: 0 } },
    { ...style, titleRow: { textHeight: '6', textStyleName: 'Standard', alignment: 'TL' } },
    { ...style, headerSuppressed: 'no' },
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
  // The preview's row-visibility answers are separate unbreakable clauses so the
  // narrow Modify column wraps between them instead of inside a label.
  assert.ok(dialog.includes('table-style__summary-clause'), 'the summary clauses are itemised');
  const css = await readModule('components/table-style.css');
  const clause = css.slice(css.indexOf('.table-style__summary-clause'));
  assert.ok(clause.includes('white-space: nowrap'), 'a clause never breaks inside a label');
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
      'draw.kind.tablestyle', 'draw.kind.tablestyle.hint']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  assert.match(en['draw.kind.tablestyle.hint'], /Table Style dialog/i);
  assert.doesNotMatch(en['draw.kind.tablestyle.hint'], /not implemented/i);
});
