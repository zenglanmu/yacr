// Drawing scale list model (pure data, no React/DOM).
//
// AutoCAD's bare SCALELISTEDIT opens the Edit Drawing Scales dialog; this build
// projects the drawing's real ACAD_SCALELIST rows and CANNOSCALE header value
// and edits the table through the existing typed `SCALELISTEDIT ADD/RENAME/
// DELETE` commands. The host stays the authority for name uniqueness, ratio
// validity, reference cascades and the delete refusal; this module only shapes
// the local draft and the typed command lines.
import type { CadActiveScaleStatus, CadScaleStatus, CadStatus } from './cad-status.ts';

const CONTROL = /[\u0000-\u001f\u007f]/;
const RATIO = /^[+-]?\d+(?:\.\d+)?$/;

/** Whether typed text is the bare `SCALELISTEDIT` dialog selector. */
export function isScaleListDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'SCALELISTEDIT';
}

/** The drawing's stored scale rows, tolerating an older host's omission. */
export function scaleListRows(
  status: Partial<CadStatus> | null | undefined,
): readonly CadScaleStatus[] {
  return Array.isArray(status?.scales) ? status.scales : [];
}

/** The drawing's active CANNOSCALE block, or `null` when unset/omitted. */
export function activeScaleStatus(
  status: Partial<CadStatus> | null | undefined,
): CadActiveScaleStatus | null {
  return status?.activeScale ?? null;
}

/**
 * Local validation key for a scale name, or `null` when the typed grammar can
 * carry it. Mirrors the host rules that are friendly to check first: non-empty,
 * single line, unique case-insensitively (the `keepName` row does not compete
 * with itself), and no double quote because the typed tokenizer has no escape.
 * The host remains the final authority.
 */
export function scaleNameErrorKey(
  rawName: unknown,
  existingNames: readonly string[] = [],
  keepName: string | null = null,
): string | null {
  const name = String(rawName ?? '').trim();
  if (name.length === 0) return 'scale_list.error.required';
  if (CONTROL.test(name)) return 'scale_list.error.invalid_name';
  if (name.includes('"')) return 'scale_list.error.quote_name';
  const key = name.toLowerCase();
  const conflict = existingNames.some(existing =>
    existing.toLowerCase() === key && existing !== keepName);
  if (conflict) return 'scale_list.error.duplicate';
  return null;
}

/** Local validation key for one ratio component, or `null` when valid. */
export function scaleRatioErrorKey(raw: unknown): string | null {
  const text = String(raw ?? '').trim();
  if (text.length === 0) return 'scale_list.error.ratio_required';
  if (!RATIO.test(text)) return 'scale_list.error.ratio_number';
  const value = Number(text);
  if (!Number.isFinite(value)) return 'scale_list.error.ratio_number';
  if (value <= 0) return 'scale_list.error.ratio_positive';
  return null;
}

/**
 * One quoted token for the typed grammar, or `null` when the name cannot be
 * spelled there (empty, control character or double quote).
 */
export function scaleToken(rawName: unknown): string | null {
  const name = String(rawName ?? '').trim();
  if (name.length === 0 || CONTROL.test(name) || name.includes('"')) return null;
  return /\s/.test(name) ? `"${name}"` : name;
}

/** Whether a stored scale can be addressed by the typed edit commands. */
export function scaleTypedEditable(rawName: unknown): boolean {
  return scaleToken(rawName) !== null;
}

/** `SCALELISTEDIT ADD <name> <paper_units> <drawing_units>`, or `null`. */
export function scaleAddCommand(rawName: unknown, paper: unknown, drawing: unknown): string | null {
  const token = scaleToken(rawName);
  if (token === null) return null;
  const paperText = String(paper ?? '').trim();
  const drawingText = String(drawing ?? '').trim();
  if (scaleRatioErrorKey(paperText) !== null || scaleRatioErrorKey(drawingText) !== null) return null;
  return `SCALELISTEDIT ADD ${token} ${paperText} ${drawingText}`;
}

/** `SCALELISTEDIT RENAME <old> <new>`, or `null` when a token is unspellable. */
export function scaleRenameCommand(oldName: unknown, newName: unknown): string | null {
  const oldToken = scaleToken(oldName);
  const newToken = scaleToken(newName);
  if (oldToken === null || newToken === null) return null;
  return `SCALELISTEDIT RENAME ${oldToken} ${newToken}`;
}

/** `SCALELISTEDIT DELETE <name>`, or `null` when the name is unspellable. */
export function scaleDeleteCommand(rawName: unknown): string | null {
  const token = scaleToken(rawName);
  return token === null ? null : `SCALELISTEDIT DELETE ${token}`;
}

/** The stored row the active CANNOSCALE name resolves to, if any. */
export function activeScaleRow(
  rows: readonly CadScaleStatus[],
  active: CadActiveScaleStatus | null | undefined,
): CadScaleStatus | null {
  const name = active?.name?.trim().toLowerCase();
  if (!name) return null;
  return rows.find(row => row.name.trim().toLowerCase() === name) ?? null;
}

/** Format one stored number for the dialog (six significant places). */
export function formatScaleNumber(value: number | null | undefined): string {
  if (typeof value !== 'number' || !Number.isFinite(value)) return '—';
  if (Object.is(value, -0)) return '0';
  return String(Number(value.toPrecision(6)));
}

/** Format the stored paper:drawing ratio. */
export function scaleRatioText(row: Pick<CadScaleStatus, 'paperUnits' | 'drawingUnits'>): string {
  return `${formatScaleNumber(row.paperUnits)}:${formatScaleNumber(row.drawingUnits)}`;
}
