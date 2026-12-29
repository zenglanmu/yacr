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
import { baseStatus, en, fullBorder, style, styled, zh } from "./bare-opens-dialog-typed.ts";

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
