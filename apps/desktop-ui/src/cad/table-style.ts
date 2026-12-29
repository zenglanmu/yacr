// Table Style editor model (pure data, no React/DOM).
//
// The Table Style dialog edits the selected TABLE's style snapshot. This build
// projects that snapshot from the one selected table (`cad_status.tableStyle`)
// and writes every modelled field through the existing typed
// `TABLESTYLE [<name>] [DESC ...] [MARGIN ...] [ROW <kind> HEIGHT ... TEXTSTYLE
// ... ALIGN ... COLOR ... FILL ... BORDERCOLOR ... LINEWEIGHT ... BORDER <edge>
// ...] [TITLE|HEADER ...]` command: text height/style/alignment, text colour,
// fill, four-edge border colour/lineweight, per-edge visibility/double-line
// spacing and the three row value sets. A style-name change starts from the
// host's named defaults, so the plan resends every exposed field to preserve
// the draft.
//
// Colour and lineweight draft tokens are the wire spellings the shared
// `ColorField` chooser emits (`BYLAYER`/`aci:N`/`#rrggbb`, or `NONE` for a fill)
// plus `MIXED`/`BYLAYER` sentinels for the uniform row fields:
//
//   * a stored true colour (`#rrggbb`, no canonical ACI index) is shown and
//     kept verbatim while unchanged — the typed grammar cannot write it, so a
//     pick of a palette colour is what replaces it;
//   * per-edge border colours/lineweights that differ across the four edges
//     show as `MIXED`; the `BORDERCOLOR`/`LINEWEIGHT` fields address all four
//     edges at once, so nothing is written until the user picks one value;
//   * renaming resends every modelled field, so a draft that still carries a
//     non-writable stored value (true colour, mixed edges or a non-canonical
//     lineweight) is refused locally instead of silently losing it.
import { tableStyleOf } from './cad-status.ts';
import type {
  CadStatus,
  CadTableStyleBorderStatus,
  CadTableStyleColorStatus,
  CadTableStyleRowStatus,
  CadTableStyleStatus,
} from './cad-status.ts';
import {
  parseTableCellDataType,
  parseTableUnitType,
  tableCellFormatDraftErrorKey,
} from './table-cell-format.ts';
import type { TableCellFormatDraft } from './table-cell-format.ts';
import { ACI_TOKEN, CONTROL_CHARS, DECIMAL, TABLE_ALIGNMENT_CODES, TABLE_BORDER_DEFAULT_DOUBLE_SPACING, TABLE_BORDER_EDGES, TABLE_LINEWEIGHT_OPTIONS, TABLE_ROW_KEYS, aciIndexOf, borderDraft, colorCommandToken, colorFieldErrorKey, defaultTableRowFormat, effectiveTableRow, formatTableNumber, isTableStyleDialogCommand, lineweightFieldErrorKey, lineweightToken, mapBorders, parseNonNegative, parsePositive, rgbHex, rowAppearance, rowDraft, rowFormatDraft, sameRowFormat, spacingErrorKey, spacingNumber, statusColorToken, tableBorderButtonPatch, tableBorderButtonPressed, tableRowBorderSpacing, tableRowDoubleLine, tableRowLinked, tableRowSetBorderSpacing, tableRowSetDoubleLine, tableStyleDraft, tableStyleDraftErrorKey, tableStyleState } from "./row-key.ts";
import type { ColorField, TableAlignmentCode, TableBorderButtonId, TableBorderDraft, TableBorderEdge, TableBordersDraft, TableRowAppearance, TableRowDraft, TableRowKey, TableStyleDirection, TableStyleDraft, TableStylePlan } from "./row-key.ts";

function borderFieldsFor(
  edge: TableBorderEdge,
  draftEdge: TableBorderDraft,
  baseEdge: TableBorderDraft,
  forceAll: boolean,
): string[] {
  const draftSpacing = parseNonNegative(draftEdge.spacing) as number;
  const baseSpacing = parseNonNegative(baseEdge.spacing) ?? 0;
  const visibleChanged = draftEdge.visible !== baseEdge.visible;
  const spacingChanged = draftSpacing !== baseSpacing;
  if (!forceAll && !visibleChanged && !spacingChanged) return [];
  const edgeWord = edge.toUpperCase();
  const spacingText = draftEdge.spacing.trim();
  if (!draftEdge.visible) {
    const fields: string[] = [];
    if (forceAll || spacingChanged) {
      // `OFF` alone keeps a stored spacing, so state the spacing explicitly
      // before hiding when the style is re-sent or the spacing changed.
      fields.push(draftSpacing > 0
        ? `BORDER ${edgeWord} DOUBLE ${spacingText}`
        : `BORDER ${edgeWord} SINGLE`);
    }
    fields.push(`BORDER ${edgeWord} OFF`);
    return fields;
  }
  return [draftSpacing > 0
    ? `BORDER ${edgeWord} DOUBLE ${spacingText}`
    : `BORDER ${edgeWord} SINGLE`];
}

/** Build the one real `TABLESTYLE` write for the draft's changed fields. */
export function tableStylePlan(
  style: CadTableStyleStatus,
  draft: TableStyleDraft,
): TableStylePlan {
  const errorKey = tableStyleDraftErrorKey(style, draft);
  if (errorKey !== null) return { command: null, errorKey, changed: false };
  const name = draft.name.trim();
  const nameChanged = name !== style.name;
  const forceAll = nameChanged;
  const fields: string[] = [];

  const horizontal = parseNonNegative(draft.horizontalMargin) as number;
  const vertical = parseNonNegative(draft.verticalMargin) as number;
  if (forceAll || horizontal !== style.horizontalMargin || vertical !== style.verticalMargin) {
    fields.push(`MARGIN ${draft.horizontalMargin.trim()} ${draft.verticalMargin.trim()}`);
  }
  const baselineDirection: TableStyleDirection = style.direction === 'up' ? 'up' : 'down';
  if (forceAll || draft.direction !== baselineDirection) {
    fields.push(`DIRECTION ${draft.direction === 'up' ? 'UP' : 'DOWN'}`);
  }
  const titleSuppressed = !draft.titleShown;
  if (forceAll || titleSuppressed !== style.titleSuppressed) {
    fields.push(`TITLE ${titleSuppressed ? 'OFF' : 'ON'}`);
  }
  const headerSuppressed = !draft.headerShown;
  if (forceAll || headerSuppressed !== style.headerSuppressed) {
    fields.push(`HEADER ${headerSuppressed ? 'OFF' : 'ON'}`);
  }
  for (const kind of TABLE_ROW_KEYS) {
    const baselineRow = effectiveTableRow(style, kind);
    const baseline = rowAppearance(baselineRow);
    const row = draft.rows[kind];
    const height = parsePositive(row.textHeight) as number;
    const textStyle = row.textStyleName.trim();
    const rowFields: string[] = [];
    const differs = height !== baselineRow.textHeight
      || textStyle !== baselineRow.textStyleName
      || row.alignment !== baselineRow.alignment;
    if (forceAll || differs) {
      rowFields.push(
        `HEIGHT ${row.textHeight.trim()} TEXTSTYLE ${textStyle} ALIGN ${row.alignment}`,
      );
    }
    const baselineFormat = rowFormatDraft(baselineRow);
    if (forceAll || !sameRowFormat(row.format, baselineFormat)) {
      const dataType = parseTableCellDataType(row.format.dataType);
      const unitType = parseTableUnitType(row.format.unitType);
      if (dataType === null || unitType === null) {
        return { command: null, errorKey: 'table_cell_format.error.unknown_data_type', changed: false };
      }
      const formatFields = [`FORMAT DATATYPE ${dataType} UNIT ${unitType}`];
      if (row.format.formatString !== '') formatFields.push(`FMT ${row.format.formatString}`);
      rowFields.push(...formatFields);
    }
    if (forceAll || row.textColor !== baseline.textColor) {
      const token = colorCommandToken('textColor', row.textColor);
      if (token === null) {
        return { command: null, errorKey: 'table_style.error.color_invalid', changed: false };
      }
      rowFields.push(`COLOR ${token}`);
    }
    if (forceAll || row.fillColor !== baseline.fillColor) {
      const token = colorCommandToken('fillColor', row.fillColor);
      if (token === null) {
        return { command: null, errorKey: 'table_style.error.color_invalid', changed: false };
      }
      rowFields.push(`FILL ${token}`);
    }
    if (forceAll || row.borderColor !== baseline.borderColor) {
      const token = colorCommandToken('borderColor', row.borderColor);
      if (token === null) {
        return { command: null, errorKey: 'table_style.error.color_invalid', changed: false };
      }
      rowFields.push(`BORDERCOLOR ${token}`);
    }
    if (forceAll || row.lineweight !== baseline.lineweight) {
      const token = row.lineweight === 'BYLAYER' || TABLE_LINEWEIGHT_OPTIONS.includes(row.lineweight)
        ? row.lineweight
        : null;
      if (token === null) {
        return {
          command: null,
          errorKey: 'table_style.error.lineweight_invalid',
          changed: false,
        };
      }
      rowFields.push(`LINEWEIGHT ${token}`);
    }
    for (const edge of TABLE_BORDER_EDGES) {
      rowFields.push(...borderFieldsFor(edge, row.borders[edge], baseline.borders[edge], forceAll));
    }
    if (rowFields.length > 0) fields.push(`ROW ${kind.toUpperCase()}`, ...rowFields);
  }
  const description = draft.description.trim();
  const descriptionChanged = description !== style.description.trim();
  const writeDescription = description.length > 0 && (forceAll || descriptionChanged);
  const changed = nameChanged || fields.length > 0 || writeDescription;
  if (!changed) return { command: null, errorKey: null, changed: false };
  const parts = ['TABLESTYLE'];
  if (nameChanged) parts.push(name);
  parts.push(...fields);
  if (writeDescription) parts.push(`DESC ${description}`);
  return { command: parts.join(' '), errorKey: null, changed: true };
}

/**
 * Default name for the Create New form's copy. The typed `TABLESTYLE` grammar
 * takes the style name as one whitespace-delimited token, so the reference
 * `Copy of <base>` wording is rendered with an underscore instead of spaces.
 */
export function tableStyleCopyName(base: unknown): string {
  const clean = String(base ?? '').trim();
  return `${clean.length > 0 ? clean : 'Standard'}_Copy`;
}

/**
 * Create New plan: copy the selected table's style snapshot into a new style
 * name and assign it to the selected table through the same `TABLESTYLE` write.
 * A name that already matches the snapshot case-insensitively would be a rename
 * to itself, so it is refused locally as an existing name.
 */
export function tableStyleCreatePlan(
  style: CadTableStyleStatus,
  rawName: unknown,
): TableStylePlan {
  const name = String(rawName ?? '').trim();
  const draft: TableStyleDraft = { ...tableStyleDraft(style), name };
  return tableStyleNewDraftPlan(style, draft);
}

/**
 * Plan for the two-stage Create New flow's New Table Style form: the draft is
 * editable (name and fields), but the name still has to differ from the
 * snapshot's style name case-insensitively — otherwise the write would modify
 * the existing style instead of creating a new one.
 */
export function tableStyleNewDraftPlan(
  style: CadTableStyleStatus,
  draft: TableStyleDraft,
): TableStylePlan {
  if (draft.name.trim().toLowerCase() === style.name.toLowerCase()) {
    return { command: null, errorKey: 'table_style.error.name_exists', changed: false };
  }
  return tableStylePlan(style, draft);
}
export { TABLE_ALIGNMENT_CODES, TABLE_BORDER_DEFAULT_DOUBLE_SPACING, TABLE_BORDER_EDGES, TABLE_LINEWEIGHT_OPTIONS, TABLE_ROW_KEYS, defaultTableRowFormat, effectiveTableRow, formatTableNumber, isTableStyleDialogCommand, tableBorderButtonPatch, tableBorderButtonPressed, tableRowBorderSpacing, tableRowDoubleLine, tableRowLinked, tableRowSetBorderSpacing, tableRowSetDoubleLine, tableStyleDraft, tableStyleDraftErrorKey, tableStyleState } from "./row-key.ts";
export type { TableAlignmentCode, TableBorderButtonId, TableBorderDraft, TableBorderEdge, TableBordersDraft, TableRowDraft, TableRowKey, TableStyleDirection, TableStyleDraft, TableStylePlan } from "./row-key.ts";
