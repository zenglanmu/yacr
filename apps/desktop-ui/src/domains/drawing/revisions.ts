// The typed drawing revision command builders used by the Drawing Tables panel
// and its tests.
//
// `REVISION ADD <description>`, `REVISION DELETE <label>` and `REVISION CLEAR`
// edit the document-level revision rows; `REVISIONTABLE <x> <y>` writes the
// static paper table. Only syntax is checked here: whether a label exists,
// whether the row cap is reached and whether a paper sheet is active stay host
// decisions (`drawing.revision.*` / `drawing.revisions_empty` /
// `drawing.no_sheet`).
import { paperTableCommand } from './tables.ts';

const CONTROL = /[\u0000-\u001f\u007f-\u009f]/;

/** `REVISION ADD <description>`, or `null` for an empty/control-bearing text. */
export function revisionAddCommand(text: string): string | null {
  const trimmed = text.trim();
  if (trimmed === '' || CONTROL.test(trimmed)) return null;
  return `REVISION ADD ${trimmed}`;
}

/** `REVISION DELETE <label>`, or `null` for an empty/multi-token/control label. */
export function revisionDeleteCommand(label: string): string | null {
  const trimmed = label.trim();
  if (trimmed === '' || /\s/.test(trimmed) || CONTROL.test(trimmed)) return null;
  return `REVISION DELETE ${trimmed.toUpperCase()}`;
}

/** The fixed `REVISION CLEAR` line. */
export function revisionClearCommand(): string {
  return 'REVISION CLEAR';
}

/** `REVISIONTABLE <x> <y>`, reusing the paper-table finite-coordinate check. */
export function revisionTableCommand(
  xText: string | number,
  yText: string | number,
): string | null {
  return paperTableCommand('REVISIONTABLE', xText, yText);
}
