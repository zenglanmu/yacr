// Table Cell Format dialog contract.
//
// The host is the authority: the dialog reads the real
// `cad_status.tableCell.format` triple, mirrors the implemented
// `TableCellFormat::render` subset for its preview, and assembles the existing
// `TABLEDIT FORMAT <row> <col> DATATYPE … UNIT … FMT …` line for OK/Apply.
// Unsupported data types stay storable and say why they do not render; fields
// with no model (symbol, negative format, Point X-Y-Z) stay disabled; a locked
// or read-only format disables the write. This suite pins the pure model, the
// strict status parse, the chrome-surface wiring and the bilingual copy.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import {
  DEFAULT_DECIMAL_FORMAT,
  DEFAULT_WHOLE_FORMAT,
  TABLE_CELL_DATA_TYPES,
  TABLE_CELL_DATA_TYPE_LABEL_KEYS,
  TABLE_CELL_PRECISIONS,
  TABLE_CELL_UNIT_LABEL_KEYS,
  TABLE_CELL_UNIT_TYPES,
  TABLE_ZERO_SUPPRESSIONS,
  TABLE_ZERO_SUPPRESSION_LABEL_KEYS,
  allowedUnitsForDataType,
  buildNumericFormatString,
  parseNumericFormat,
  parseTableCellDataType,
  parseTableUnitType,
  tableCellDataTypeAllowsUnit,
  tableCellDataTypeRendersHere,
  tableCellFormatDraft,
  tableCellFormatDraftErrorKey,
  tableCellFormatEditableSpec,
  tableCellFormatFieldState,
  tableCellFormatLockState,
  tableCellFormatLockedReasonKey,
  tableCellFormatPlan,
  tableCellFormatPreview,
  tableCellFormatResetFormat,
  tableCellFormatSetConversionFactor,
  tableCellFormatSetDataType,
  tableCellFormatSetDecimalSeparator,
  tableCellFormatSetFormatString,
  tableCellFormatSetListSeparator,
  tableCellFormatSetPrefix,
  tableCellFormatSetPrecision,
  tableCellFormatSetSuffix,
  tableCellFormatSetUnit,
  tableCellFormatSetZeroSuppression,
  tableCellFormatState,
  tableFormatReasonKey,
} from '../src/cad/table-cell-format.ts';
import type { TableCellFormatDraft } from '../src/cad/table-cell-format.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import {
  chromeSurfaceSnapshot,
  closeTableCellFormatDialog,
  openTableCellFormatDialog,
  openTableStyleDialog,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';
import { ADDRESS, CJK, PRODUCT, baseStatus, draftOf, en, zh } from "./state-seeded.ts";

test('plan refuses malformed drafts, incompatible units and bad addresses locally', () => {
  const base = { dataType: 'General', unitType: 'Unitless', formatString: '' };
  const changed = tableCellFormatSetDataType(tableCellFormatDraft(base), 'Decimal Number');
  for (const [draft, key] of [
    [draftOf('Custom', 'Unitless', ''), 'table_cell_format.error.unknown_data_type'],
    [draftOf('Decimal Number', 'Furlong', '%lu2%pr2'), 'table_cell_format.error.unknown_unit_type'],
    [draftOf('General', 'Distance', ''), 'table_cell_format.error.unit_mismatch'],
    [draftOf('Decimal Number', 'Unitless', '%lu1%pr2'), tableFormatReasonKey('unsupported_format_code')],
    [draftOf('General', 'Unitless', 'raw'), tableFormatReasonKey('format_not_allowed')],
    [draftOf('Decimal Number', 'Unitless', ' %lu2%pr2'), 'table_cell_format.error.format_invalid'],
    [draftOf('Decimal Number', 'Unitless', '%lu2%pr2\nX'), 'table_cell_format.error.format_invalid'],
    [draftOf('Percentage', 'Percentage', '%lu2%pr2%zs4%ct8[0]'), null],
  ] as const) {
    const errorKey = tableCellFormatDraftErrorKey(draft);
    assert.equal(errorKey, key, JSON.stringify(draft));
    const plan = tableCellFormatPlan(base, draft, ADDRESS);
    if (key !== null) {
      assert.equal(plan.command, null, JSON.stringify(draft));
      assert.equal(plan.errorKey, key, JSON.stringify(draft));
    }
  }
  assert.equal(tableCellFormatPlan(base, changed, { row: 0, col: 1 }).errorKey,
    'table_cell_format.error.no_cell');
  assert.equal(tableCellFormatPlan(base, changed, { row: 1, col: -2 }).errorKey,
    'table_cell_format.error.no_cell');
});

test('format lock and read-only states block the write, content locks do not', () => {
  assert.equal(tableCellFormatLockState(undefined), 'editable');
  assert.equal(tableCellFormatLockState(0), 'editable');
  assert.equal(tableCellFormatLockState(0x01), 'editable', 'content lock is a different class');
  assert.equal(tableCellFormatLockState(0x02), 'editable', 'content read-only is a different class');
  assert.equal(tableCellFormatLockState(0x10), 'locked');
  assert.equal(tableCellFormatLockState(0x20), 'read_only');
  assert.equal(tableCellFormatLockState(0x30), 'locked');
  assert.equal(tableCellFormatLockedReasonKey(0x10), 'table_cell_format.error.format_locked');
  assert.equal(tableCellFormatLockedReasonKey(0x20), 'table_cell_format.error.format_read_only');
  assert.equal(tableCellFormatLockedReasonKey(0x01), null);

  const base = { dataType: 'General', unitType: 'Unitless', formatString: '' };
  const draft = tableCellFormatSetDataType(tableCellFormatDraft(base), 'Decimal Number');
  const locked = tableCellFormatPlan(base, draft, ADDRESS, 0x10);
  assert.equal(locked.command, null);
  assert.equal(locked.errorKey, 'table_cell_format.error.format_locked');
  const readOnly = tableCellFormatPlan(base, draft, ADDRESS, 0x20);
  assert.equal(readOnly.command, null);
  assert.equal(readOnly.errorKey, 'table_cell_format.error.format_read_only');
  // Format edits stay admissible under a content lock, exactly like the host.
  const contentLocked = tableCellFormatPlan(base, draft, ADDRESS, 0x01);
  assert.equal(contentLocked.errorKey, null);
  assert.equal(contentLocked.command,
    'TABLEDIT FORMAT 4 2 DATATYPE Decimal Number UNIT Unitless FMT %lu2%pr2');
  // An unchanged draft opens no write even while the format is locked.
  const unchanged = tableCellFormatPlan(base, tableCellFormatDraft(base), ADDRESS, 0x10);
  assert.deepEqual(unchanged, { command: null, changed: false, errorKey: null });
});

test('the dialog mounts through the shared chrome surface and uses the real funnel', async () => {
  const dialog = await readModule('components/TableCellFormatDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('tableCellFormatState(shell.status)'));
  assert.ok(dialog.includes('tableCellFormatPreview(values, sample)'));
  assert.ok(dialog.includes('await shell.submitCommand(plan.command)'));
  assert.ok(dialog.includes("import './table-cell-format.css'"));
  assert.equal(CJK.test(dialog), false, 'no hardcoded CJK');
  assert.equal(PRODUCT.test(dialog), false, 'does not name the reference product');

  const actions = await readModule('ribbon/actions.ts');
  assert.ok(actions.includes("tableCellFormat: 'tableCellFormat'"));
  const panelActions = await readModule('chrome/panel-actions.ts');
  assert.ok(panelActions.includes('openTableCellFormatDialog'));
  assert.ok(panelActions.includes('tableCellFormat: openTableCellFormatDialog'));
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('readonly tableCellFormat: boolean'));
  assert.ok(surfaces.includes('export function openTableCellFormatDialog()'));
  assert.ok(surfaces.includes('export function closeTableCellFormatDialog()'));
  const chrome = await readModule('components/ChromeSurfaces.tsx');
  assert.ok(chrome.includes(
    '{state.tableCellFormat ? <TableCellFormatDialog onClose={closeTableCellFormatDialog} /> : null}',
  ));

  resetChromeSurfaces();
  assert.equal(chromeSurfaceSnapshot().tableCellFormat, false);
  openTableStyleDialog();
  assert.equal(chromeSurfaceSnapshot().tableStyle, true);
  openTableCellFormatDialog();
  assert.equal(chromeSurfaceSnapshot().tableCellFormat, true);
  assert.equal(chromeSurfaceSnapshot().tableStyle, false, 'opening closes the other chrome float');
  closeTableCellFormatDialog();
  assert.equal(chromeSurfaceSnapshot().tableCellFormat, false);
  closeTableCellFormatDialog();
  assert.equal(chromeSurfaceSnapshot().tableCellFormat, false, 'closing twice is a success');
  resetChromeSurfaces();
});

test('the new dialog copy exists in both languages and names no reference product', () => {
  const keys = new Set<string>([
    'table_cell_format.title',
    'table_cell_format.hint',
    'table_cell_format.no_document',
    'table_cell_format.no_cell',
    'table_cell_format.target',
    'table_cell_format.section.general',
    'table_cell_format.section.additional',
    'table_cell_format.section.symbol',
    'table_cell_format.section.xyz',
    'table_cell_format.section.examples',
    'table_cell_format.field.data_type',
    'table_cell_format.field.unit',
    'table_cell_format.field.format',
    'table_cell_format.field.precision',
    'table_cell_format.field.zero_suppression',
    'table_cell_format.field.decimal_separator',
    'table_cell_format.field.list_separator',
    'table_cell_format.field.conversion_factor',
    'table_cell_format.field.prefix',
    'table_cell_format.field.suffix',
    'table_cell_format.field.symbol',
    'table_cell_format.field.negative',
    'table_cell_format.field.xyz_x',
    'table_cell_format.field.xyz_y',
    'table_cell_format.field.xyz_z',
    'table_cell_format.field.example_value',
    'table_cell_format.format_placeholder',
    'table_cell_format.note.format_disabled',
    'table_cell_format.note.parse_error',
    'table_cell_format.note.stored_only',
    'table_cell_format.note.symbol_pending',
    'table_cell_format.note.negative_pending',
    'table_cell_format.note.xyz_pending',
    'table_cell_format.note.locked_hint',
    'table_cell_format.preview',
    'table_cell_format.preview_ok',
    'table_cell_format.preview_fallback',
    'table_cell_format.reset',
    'table_cell_format.pending.title',
    'table_cell_format.pending.note',
    'table_cell_format.applied',
    'table_cell_format.error.failed',
    'table_cell_format.error.unknown_data_type',
    'table_cell_format.error.unknown_unit_type',
    'table_cell_format.error.unit_mismatch',
    'table_cell_format.error.format_invalid',
    'table_cell_format.error.format_locked',
    'table_cell_format.error.format_read_only',
    'table_cell_format.error.no_cell',
    'ribbon.table.pending.data_format_unreported',
  ]);
  for (const [dataType, labelKey] of Object.entries(TABLE_CELL_DATA_TYPE_LABEL_KEYS)) {
    keys.add(labelKey);
    assert.equal(typeof labelKey, 'string', dataType);
  }
  for (const labelKey of Object.values(TABLE_CELL_UNIT_LABEL_KEYS)) keys.add(labelKey);
  for (const labelKey of Object.values(TABLE_ZERO_SUPPRESSION_LABEL_KEYS)) keys.add(labelKey);
  for (const reason of [
    'unknown_data_type', 'unknown_unit_type', 'type_unit_mismatch', 'format_not_allowed',
    'unknown_format_code', 'unsupported_format_code', 'code_not_allowed_for_type',
    'malformed_format_code', 'duplicate_format_code', 'unexpected_literal',
    'missing_linear_code', 'missing_precision_code', 'invalid_precision',
    'invalid_zero_suppression', 'invalid_separator', 'invalid_conversion_factor',
    'non_finite_value', 'value_not_renderable', 'unsupported_data_type',
  ] as const) {
    keys.add(tableFormatReasonKey(reason));
  }
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, key);
    assert.ok(en[key].trim().length > 0, key);
    assert.equal(PRODUCT.test(zh[key]), false, key);
    assert.equal(PRODUCT.test(en[key]), false, key);
    assert.equal(CJK.test(en[key]), false, `${key}: en has no CJK`);
    const placeholders = (text: string) => [...text.matchAll(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g)]
      .map(match => match[1]).sort();
    assert.deepEqual(placeholders(zh[key]), placeholders(en[key]), `${key} placeholders`);
  }
  // Every `table_cell_format.*` key added in both catalogs is non-empty and free
  // of the reference product name; there are no one-sided entries.
  const zhDialogKeys = Object.keys(zh).filter(key => key.startsWith('table_cell_format.'));
  const enDialogKeys = Object.keys(en).filter(key => key.startsWith('table_cell_format.'));
  assert.deepEqual(zhDialogKeys.sort(), enDialogKeys.sort());
  assert.ok(zhDialogKeys.length >= 79, 'the dialog copy is complete');
  for (const key of zhDialogKeys) {
    assert.equal(PRODUCT.test(zh[key]), false, key);
    assert.equal(PRODUCT.test(en[key]), false, key);
    assert.equal(CJK.test(en[key]), false, `${key}: en has no CJK`);
  }
  assert.match(en['table_cell_format.hint'], /TABLEDIT FORMAT/);
  assert.doesNotMatch(en['table_cell_format.hint'], /not implemented/i);
});
