// Compare Dimension Styles model (pure data, read-only).
//
// Each row is one stored host variable whose normalized value differs between
// the two style rows. The official dialog exposes only the fields the host
// stores (the same 77 variables the Modify tabs edit; the 12 minor-71 Batch A1,
// 16 minor-73 Batch A2 and 7 minor-75 Batch A3 fields are stored-only).
import type { CadDimStyleStatus } from '../cad/cad-status.ts';
import {
  DIM_STYLE_ALL_FIELDS,
  DIM_STYLE_FIELD_VARIABLES,
  dimStyleDraft,
  dimStyleFieldDescriptionKey,
  dimStyleFieldKind,
} from './dimension-style.ts';
import type { DimStyleField } from './dimension-style.ts';

export interface DimStyleCompareRow {
  readonly field: DimStyleField;
  readonly variable: string;
  readonly descriptionKey: string;
  readonly compareValue: string;
  readonly withValue: string;
}

/** Differing stored variables between two styles, ordered by variable name. */
export function dimStyleCompareRows(
  compareStyle: CadDimStyleStatus,
  withStyle: CadDimStyleStatus,
): readonly DimStyleCompareRow[] {
  const compareDraft = dimStyleDraft(compareStyle);
  const withDraft = dimStyleDraft(withStyle);
  const rows: DimStyleCompareRow[] = [];
  for (const field of DIM_STYLE_ALL_FIELDS) {
    const compareValue = String(compareDraft[field] ?? '');
    const withValue = String(withDraft[field] ?? '');
    if (compareValue === withValue) continue;
    rows.push({
      field,
      variable: DIM_STYLE_FIELD_VARIABLES[field],
      descriptionKey: dimStyleFieldDescriptionKey(field),
      compareValue,
      withValue,
    });
  }
  rows.sort((left, right) => (left.variable < right.variable ? -1 : left.variable > right.variable ? 1 : 0));
  return rows;
}

/** Display one stored value in the compare table/clipboard (booleans as ON/OFF). */
export function dimStyleCompareDisplayValue(field: DimStyleField, value: string): string {
  if (dimStyleFieldKind(field) === 'boolean') return value === 'true' ? 'ON' : 'OFF';
  return value;
}

export type DimStyleTranslate = (key: string, params?: Readonly<Record<string, string>>) => string;

/** Plain-text (tab-separated) report copied by `Copy to Clipboard`. */
export function dimStyleCompareText(
  compareName: string,
  withName: string,
  rows: readonly DimStyleCompareRow[],
  translate: DimStyleTranslate,
  formatValue: (field: DimStyleField, value: string) => string = dimStyleCompareDisplayValue,
): string {
  const lines: string[] = [
    `${translate('dim_style.compare.heading')} ${compareName}`,
    `${translate('dim_style.compare.with')} ${withName}`,
  ];
  if (rows.length === 0) {
    lines.push(translate('dim_style.compare.no_diff', { compare: compareName, with: withName }));
    return lines.join('\n');
  }
  const sameName = compareName === withName;
  const header = [
    translate('dim_style.compare.description'),
    translate('dim_style.compare.variable'),
    compareName,
  ];
  if (!sameName) header.push(withName);
  lines.push(header.join('\t'));
  for (const row of rows) {
    const cells = [translate(row.descriptionKey), row.variable, formatValue(row.field, row.compareValue)];
    if (!sameName) cells.push(formatValue(row.field, row.withValue));
    lines.push(cells.join('\t'));
  }
  return lines.join('\n');
}
