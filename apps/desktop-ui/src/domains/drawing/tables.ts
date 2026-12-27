// The typed drawing-table write lines used by the Drawing Tables panel and its
// tests.
//
// `WELDCUTLIST <x> <y>`, `SHEETLIST <x> <y>`, `MATLIST <x> <y>` and
// `REVISIONTABLE <x> <y>` place a paper table at a finite sheet coordinate.
// This module only builds the line and
// refuses a non-finite coordinate; whether a paper sheet is active and whether
// the drawing has rows to fill stay host decisions (`drawing.tables.*`
// refusals), so nothing is clamped here.
//
// `WELDCUTLISTEXPORT <path.csv>` is the CSV export of the same cut-list rows.
// Its builder mirrors the host's path grammar: the whole trimmed tail is one
// opaque path (it may contain spaces) ending in `.csv` (case-insensitive);
// control characters and an empty path are refused locally. Every semantic
// refusal (no weldment rows, no filesystem, write failure) stays the host's.
// `MATLISTEXPORT <path.csv>`, `SHEETLISTEXPORT <path.csv>` and
// `REVISIONTABLEEXPORT <path.csv>` share the same path grammar and export the
// paper `MATLIST` / `SHEETLIST` / `REVISIONTABLE` rows.

/** The paper-table selectors this build writes (the revision table shares the coordinate grammar). */
export type PaperTableCommand = 'WELDCUTLIST' | 'SHEETLIST' | 'MATLIST' | 'REVISIONTABLE';

const COMMANDS: readonly PaperTableCommand[] = Object.freeze([
  'WELDCUTLIST',
  'SHEETLIST',
  'MATLIST',
  'REVISIONTABLE',
]);

function finite(value: string | number): number | null {
  if (typeof value === 'string' && value.trim() === '') return null;
  const number = typeof value === 'number' ? value : Number(value);
  return Number.isFinite(number) ? number : null;
}

/**
 * Build one `<command> <x> <y>` table placement, or `null` for an unknown
 * command or a non-finite coordinate.
 */
export function paperTableCommand(
  command: PaperTableCommand,
  x: string | number,
  y: string | number,
): string | null {
  if (!COMMANDS.includes(command)) return null;
  const px = finite(x);
  const py = finite(y);
  if (px === null || py === null) return null;
  return `${command} ${px} ${py}`;
}

function exportPathValid(path: string): boolean {
  const trimmed = path.trim();
  if (trimmed === '') return false;
  if (/[\u0000-\u001f\u007f-\u009f]/.test(trimmed)) return false;
  return trimmed.toLowerCase().endsWith('.csv');
}

/** Whether a typed destination is inside the `WELDCUTLISTEXPORT` path grammar. */
export function weldCutListExportPathValid(path: string): boolean {
  return exportPathValid(path);
}

/**
 * The typed `WELDCUTLISTEXPORT <path.csv>` line, or `null` outside the grammar.
 *
 * The tail keeps the spelling the user typed (the command-text table preserves
 * the `WELDCUTLISTEXPORT` path tail), so a case-sensitive filesystem path is
 * not upper-cased on the way to the host.
 */
export function weldCutListExportCommand(path: string): string | null {
  const trimmed = path.trim();
  return weldCutListExportPathValid(trimmed) ? `WELDCUTLISTEXPORT ${trimmed}` : null;
}

/** Whether a typed destination is inside the `MATLISTEXPORT` path grammar. */
export function matListExportPathValid(path: string): boolean {
  return exportPathValid(path);
}

/**
 * The typed `MATLISTEXPORT <path.csv>` line, or `null` outside the grammar.
 * The `MATLISTEXPORT` path tail is preserved by `command-text.ts`.
 */
export function matListExportCommand(path: string): string | null {
  const trimmed = path.trim();
  return matListExportPathValid(trimmed) ? `MATLISTEXPORT ${trimmed}` : null;
}

/** Whether a typed destination is inside the `SHEETLISTEXPORT` path grammar. */
export function sheetListExportPathValid(path: string): boolean {
  return exportPathValid(path);
}

/**
 * The typed `SHEETLISTEXPORT <path.csv>` line, or `null` outside the grammar.
 * The `SHEETLISTEXPORT` path tail is preserved by `command-text.ts`.
 */
export function sheetListExportCommand(path: string): string | null {
  const trimmed = path.trim();
  return sheetListExportPathValid(trimmed) ? `SHEETLISTEXPORT ${trimmed}` : null;
}

/** Whether a typed destination is inside the `REVISIONTABLEEXPORT` path grammar. */
export function revisionTableExportPathValid(path: string): boolean {
  return exportPathValid(path);
}

/**
 * The typed `REVISIONTABLEEXPORT <path.csv>` line, or `null` outside the grammar.
 * The `REVISIONTABLEEXPORT` path tail is preserved by `command-text.ts`.
 */
export function revisionTableExportCommand(path: string): string | null {
  const trimmed = path.trim();
  return revisionTableExportPathValid(trimmed) ? `REVISIONTABLEEXPORT ${trimmed}` : null;
}
