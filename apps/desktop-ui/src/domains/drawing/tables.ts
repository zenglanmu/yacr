// The typed drawing-table write lines used by the Drawing Tables panel and its
// tests.
//
// `WELDCUTLIST <x> <y>`, `SHEETLIST <x> <y>` and `MATLIST <x> <y>` place a paper
// table at a finite sheet coordinate. This module only builds the line and
// refuses a non-finite coordinate; whether a paper sheet is active and whether
// the drawing has rows to fill stay host decisions (`drawing.tables.*`
// refusals), so nothing is clamped here.

/** The three paper-table selectors this build writes. */
export type PaperTableCommand = 'WELDCUTLIST' | 'SHEETLIST' | 'MATLIST';

const COMMANDS: readonly PaperTableCommand[] = Object.freeze(['WELDCUTLIST', 'SHEETLIST', 'MATLIST']);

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
