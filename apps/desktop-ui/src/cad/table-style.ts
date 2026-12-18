// Table Style editor model (pure data, no React/DOM).
//
// AutoCAD's TABLESTYLE edits the selected TABLE's style snapshot. This build
// projects that snapshot from the one selected table (`cad_status.tableStyle`)
// and writes the exposed fields through the existing typed
// `TABLESTYLE [<name>] [DESC ...] [MARGIN ...] [ROW ...] [TITLE|HEADER ...]`
// command. Per-row colours, fills, border colour/lineweight and double-line
// spacing stay on the host model and typed grammar; this dialog does not invent
// maps for them. A style-name change starts from the host's named defaults, so
// the plan resends every exposed field to preserve the draft.
import { tableStyleOf } from './cad-status.ts';
import type { CadStatus, CadTableStyleRowStatus, CadTableStyleStatus } from './cad-status.ts';

export type TableRowKey = 'data' | 'title' | 'header';
export type TableAlignmentCode = 'TL' | 'TC' | 'TR' | 'ML' | 'MC' | 'MR' | 'BL' | 'BC' | 'BR';

export const TABLE_ALIGNMENT_CODES: readonly TableAlignmentCode[] = Object.freeze([
  'TL', 'TC', 'TR', 'ML', 'MC', 'MR', 'BL', 'BC', 'BR',
]);

export const TABLE_ROW_KEYS: readonly TableRowKey[] = Object.freeze(['data', 'title', 'header']);

export interface TableRowDraft {
  readonly textHeight: string;
  readonly textStyleName: string;
  readonly alignment: TableAlignmentCode;
}

export interface TableStyleDraft {
  readonly name: string;
  readonly description: string;
  readonly horizontalMargin: string;
  readonly verticalMargin: string;
  readonly titleShown: boolean;
  readonly headerShown: boolean;
  readonly rows: Readonly<Record<TableRowKey, TableRowDraft>>;
}

export interface TableStylePlan {
  readonly command: string | null;
  readonly errorKey: string | null;
  readonly changed: boolean;
}

const CONTROL_CHARS = /[\u0000-\u001f\u007f]/;
const DECIMAL = /^\d+(?:\.\d+)?$/;

/** Whether typed text is the bare `TABLESTYLE` dialog selector. */
export function isTableStyleDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'TABLESTYLE';
}

/** The selected TABLE's style snapshot, or `null` when none is reported. */
export function tableStyleState(
  status: Partial<CadStatus> | null | undefined,
): CadTableStyleStatus | null {
  return tableStyleOf(status);
}

/** Format one stored decimal for an input without trailing noise. */
export function formatTableNumber(value: number): string {
  if (!Number.isFinite(value)) return '';
  const clean = Object.is(value, -0) ? 0 : value;
  return String(Number(clean.toPrecision(12)));
}

function rowDraft(row: CadTableStyleRowStatus): TableRowDraft {
  return {
    textHeight: formatTableNumber(row.textHeight),
    textStyleName: row.textStyleName,
    alignment: (TABLE_ALIGNMENT_CODES.find(code => code === row.alignment) ?? 'MC'),
  };
}

/** The effective row values for a kind (title/header inherit data when linked). */
export function effectiveTableRow(
  style: CadTableStyleStatus,
  kind: TableRowKey,
): CadTableStyleRowStatus {
  if (kind === 'title') return style.titleRow ?? style.dataRow;
  if (kind === 'header') return style.headerRow ?? style.dataRow;
  return style.dataRow;
}

/** Whether a title/header row currently inherits the data row values. */
export function tableRowLinked(style: CadTableStyleStatus, kind: TableRowKey): boolean {
  if (kind === 'title') return style.titleRow === undefined || style.titleRow === null;
  if (kind === 'header') return style.headerRow === undefined || style.headerRow === null;
  return false;
}

/** Seed the dialog draft from the selected table's real style snapshot. */
export function tableStyleDraft(style: CadTableStyleStatus): TableStyleDraft {
  return {
    name: style.name,
    description: style.description,
    horizontalMargin: formatTableNumber(style.horizontalMargin),
    verticalMargin: formatTableNumber(style.verticalMargin),
    titleShown: !style.titleSuppressed,
    headerShown: !style.headerSuppressed,
    rows: {
      data: rowDraft(style.dataRow),
      title: rowDraft(effectiveTableRow(style, 'title')),
      header: rowDraft(effectiveTableRow(style, 'header')),
    },
  };
}

function parseNonNegative(raw: unknown): number | null {
  const text = String(raw ?? '').trim();
  if (!DECIMAL.test(text)) return null;
  const value = Number(text);
  return Number.isFinite(value) && value >= 0 ? value : null;
}

function parsePositive(raw: unknown): number | null {
  const value = parseNonNegative(raw);
  return value !== null && value > 0 ? value : null;
}

/** Local validation key for the draft, or `null` when every field is usable. */
export function tableStyleDraftErrorKey(
  style: CadTableStyleStatus,
  draft: TableStyleDraft,
): string | null {
  const name = draft.name.trim();
  if (name.length === 0) return 'table_style.error.name_required';
  if (CONTROL_CHARS.test(name) || /\s/.test(name)) return 'table_style.error.name_invalid';
  const description = draft.description.trim();
  if (CONTROL_CHARS.test(description)) return 'table_style.error.description_invalid';
  const nameChanged = name !== style.name;
  if (!nameChanged && description.length === 0 && style.description.trim().length > 0) {
    return 'table_style.error.description_clear_unsupported';
  }
  for (const margin of [draft.horizontalMargin, draft.verticalMargin]) {
    const text = String(margin ?? '').trim();
    if (text.length === 0) return 'table_style.error.margin_required';
    if (/^-\d+(?:\.\d+)?$/.test(text)) return 'table_style.error.margin_negative';
    if (!DECIMAL.test(text) || !Number.isFinite(Number(text))) {
      return 'table_style.error.margin_invalid';
    }
  }
  for (const kind of TABLE_ROW_KEYS) {
    const row = draft.rows[kind];
    const height = String(row.textHeight ?? '').trim();
    if (height.length === 0) return 'table_style.error.height_required';
    if (!DECIMAL.test(height) || !Number.isFinite(Number(height))) {
      return 'table_style.error.height_invalid';
    }
    if (Number(height) <= 0) return 'table_style.error.height_positive';
    const textStyle = row.textStyleName.trim();
    if (textStyle.length === 0) return 'table_style.error.text_style_required';
    if (CONTROL_CHARS.test(textStyle) || /\s/.test(textStyle)) {
      return 'table_style.error.text_style_invalid';
    }
    if (!TABLE_ALIGNMENT_CODES.includes(row.alignment)) return 'table_style.error.alignment_invalid';
  }
  return null;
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
  const titleSuppressed = !draft.titleShown;
  if (forceAll || titleSuppressed !== style.titleSuppressed) {
    fields.push(`TITLE ${titleSuppressed ? 'OFF' : 'ON'}`);
  }
  const headerSuppressed = !draft.headerShown;
  if (forceAll || headerSuppressed !== style.headerSuppressed) {
    fields.push(`HEADER ${headerSuppressed ? 'OFF' : 'ON'}`);
  }
  for (const kind of TABLE_ROW_KEYS) {
    const baseline = effectiveTableRow(style, kind);
    const row = draft.rows[kind];
    const height = parsePositive(row.textHeight) as number;
    const textStyle = row.textStyleName.trim();
    const differs = height !== baseline.textHeight
      || textStyle !== baseline.textStyleName
      || row.alignment !== baseline.alignment;
    if (forceAll || differs) {
      fields.push(
        `ROW ${kind.toUpperCase()} HEIGHT ${row.textHeight.trim()} TEXTSTYLE ${textStyle} ALIGN ${row.alignment}`,
      );
    }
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
