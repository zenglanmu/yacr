// Multiline style model (pure data, no React/DOM).
//
// AutoCAD's Multiline Style dialog edits named multiline styles; this build's
// host models a bounded MLSTYLE table (name + spacing, at most 16 entries) that
// feeds MLINE and is saved with the drawing (`.ymodel` `document.json` →
// `variables.multiline_styles`; the default STANDARD table writes no block).
// Bare MLSTYLE opens the dialog; typed
// `MLSTYLE LIST` and `MLSTYLE SET <name> <spacing>` keep their real host
// commands. Element tables, caps/joins and DWG records are not modelled and the
// dialog never fabricates them.
import type { CadMultilineStyleStatus, CadStatus } from './cad-status.ts';

const CONTROL = /[\u0000-\u001f\u007f]/;
const SPACING = /^\d+(?:\.\d+)?$/;
export const MULTILINE_STYLE_CAP = 16;
export const MULTILINE_NAME_MAX_CHARS = 64;

/** Whether typed text is the bare `MLSTYLE` dialog selector. */
export function isMultilineStyleDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'MLSTYLE';
}

/** The document's stored multiline styles, tolerating an older host's omission. */
export function multilineStyleRows(
  status: Partial<CadStatus> | null | undefined,
): readonly CadMultilineStyleStatus[] {
  return Array.isArray(status?.multilineStyles) ? status.multilineStyles : [];
}

/** The row flagged current, or `null` when none is reported. */
export function currentMultilineStyle(
  rows: readonly CadMultilineStyleStatus[],
): CadMultilineStyleStatus | null {
  return rows.find(row => row.current) ?? null;
}

/**
 * Local validation key for a multiline style name, or `null` when the typed
 * `MLSTYLE SET` grammar can carry it. The host store allows spaces internally,
 * but the typed command is one token, so whitespace is refused here with an
 * explicit sentence instead of splitting the command. An existing name is not
 * an error: `SET` updates it and makes it current (case-insensitively).
 */
export function multilineStyleNameErrorKey(
  rawName: unknown,
  existingNames: readonly string[] = [],
  cap: number = MULTILINE_STYLE_CAP,
): string | null {
  const name = String(rawName ?? '').trim();
  if (name.length === 0) return 'ml_style.error.name_required';
  if (CONTROL.test(name) || /\s/.test(name)) return 'ml_style.error.name_whitespace';
  if ([...name].length > MULTILINE_NAME_MAX_CHARS) return 'ml_style.error.name_too_long';
  const key = name.toLowerCase();
  const exists = existingNames.some(existing => existing.toLowerCase() === key);
  if (!exists && existingNames.length >= cap) return 'ml_style.error.capacity';
  return null;
}

/**
 * Create New validation: the same typed-grammar checks as
 * `multilineStyleNameErrorKey`, but an existing name is refused instead of
 * silently updating that style (Modify owns updates; New creates a new row).
 */
export function multilineStyleNewNameErrorKey(
  rawName: unknown,
  existingNames: readonly string[] = [],
  cap: number = MULTILINE_STYLE_CAP,
): string | null {
  const base = multilineStyleNameErrorKey(rawName, existingNames, cap);
  if (base !== null) return base;
  const name = String(rawName ?? '').trim();
  if (existingNames.some(existing => existing.toLowerCase() === name.toLowerCase())) {
    return 'ml_style.error.name_exists';
  }
  return null;
}

/** Local validation key for a spacing value, or `null` when valid. */
export function multilineStyleSpacingErrorKey(raw: unknown): string | null {
  const text = String(raw ?? '').trim();
  if (text.length === 0) return 'ml_style.error.spacing_required';
  if (!SPACING.test(text)) return 'ml_style.error.spacing_number';
  const value = Number(text);
  if (!Number.isFinite(value)) return 'ml_style.error.spacing_number';
  if (value <= 0) return 'ml_style.error.spacing_positive';
  return null;
}

/** `MLSTYLE SET <name> <spacing>`, or `null` when the local grammar refuses it. */
export function multilineStyleSetCommand(rawName: unknown, rawSpacing: unknown): string | null {
  if (multilineStyleNameErrorKey(rawName) !== null) return null;
  if (multilineStyleSpacingErrorKey(rawSpacing) !== null) return null;
  return `MLSTYLE SET ${String(rawName ?? '').trim()} ${String(rawSpacing ?? '').trim()}`;
}

/** Format one stored spacing for display (six significant places). */
export function formatMultilineSpacing(value: number | null | undefined): string {
  if (typeof value !== 'number' || !Number.isFinite(value)) return '—';
  if (Object.is(value, -0)) return '0';
  return String(Number(value.toPrecision(6)));
}
