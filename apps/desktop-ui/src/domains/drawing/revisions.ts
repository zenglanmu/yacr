// The typed drawing revision command builders used by the Drawing Tables panel
// and its tests.
//
// `REVISION ADD <description> [DATE <date>] [APPROVED <name>]`,
// `REVISION DELETE <label>` and `REVISION CLEAR` edit the document-level
// revision rows; `REVISIONTABLE <x> <y>` writes the static paper table. Only
// syntax is checked here: whether a label exists, whether the row cap is reached,
// whether a date/approver token passes the host's rules and whether a paper sheet
// is active stay host decisions (`drawing.revision.*` / `drawing.revisions_empty`
// / `drawing.no_sheet`). The date/approver length is checked in UTF-8 bytes here
// to match the host's 32-byte bound; the host remains the authority.
import { paperTableCommand } from './tables.ts';

const CONTROL = /[\u0000-\u001f\u007f-\u009f]/;
const WHITESPACE = /\s/;
const DETAIL_MAX_BYTES = 32;

/** Whether a date/approver field is empty or one valid detail token. */
export function isRevisionDetailValid(text: string): boolean {
  const trimmed = text.trim();
  if (trimmed === '') return true;
  if (CONTROL.test(trimmed) || WHITESPACE.test(trimmed)) return false;
  return new TextEncoder().encode(trimmed).length <= DETAIL_MAX_BYTES;
}

/**
 * `REVISION ADD <description> [DATE <date>] [APPROVED <name>]`, or `null` when
 * the description is empty/control-bearing or a detail token is malformed. An
 * empty (or whitespace-only) date/approver is omitted; a non-empty one is
 * appended as ` DATE <date>` then ` APPROVED <name>`.
 */
export function revisionAddCommand(
  text: string,
  date = '',
  approved = '',
): string | null {
  const trimmed = text.trim();
  if (trimmed === '' || CONTROL.test(trimmed)) return null;
  if (!isRevisionDetailValid(date) || !isRevisionDetailValid(approved)) return null;
  const dateText = date.trim();
  const approvedText = approved.trim();
  let command = `REVISION ADD ${trimmed}`;
  if (dateText !== '') command += ` DATE ${dateText}`;
  if (approvedText !== '') command += ` APPROVED ${approvedText}`;
  return command;
}

/**
 * The local i18n key for an invalid add, or `null` when the input is valid.
 * Description problems win over date problems, which win over approver problems.
 */
export function revisionAddError(
  text: string,
  date = '',
  approved = '',
): string | null {
  const trimmed = text.trim();
  if (trimmed === '' || CONTROL.test(trimmed)) return 'drawing.revisions.invalid_description';
  if (!isRevisionDetailValid(date)) return 'drawing.revisions.invalid_date';
  if (!isRevisionDetailValid(approved)) return 'drawing.revisions.invalid_approved';
  return null;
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
