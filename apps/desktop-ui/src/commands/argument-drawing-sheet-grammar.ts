// `MAKEDRAWING [A4|A3|A2|A1|A0|ANSI_A|ANSI_B|ANSI_C|ANSI_D|ANSI_E]` /
// `NEWSHEET [A4|A3|A2|A1|A0|ANSI_A|ANSI_B|ANSI_C|ANSI_D|ANSI_E]`: optional
// single sheet-format token (never `ALL`).
// `SHEETFORMAT <A4|A3|A2|A1|A0|ANSI_A|ANSI_B|ANSI_C|ANSI_D|ANSI_E> [ALL]`: the
// same token, required by the host command, with an optional trailing `ALL`
// keyword (case-insensitive) that migrates every drawing layout; the bare
// spelling stays the name-only funnel and the host refuses the missing payload
// with `drawing.sheet_format_payload`.
// Syntax only; the host owns sheet creation, the frame and title-block
// geometry, the format migration and the `drawing.sheet_payload` /
// `drawing.sheet_format_payload` refusals. Neither row sets `requiresArgument`.
const SHEET_FORMATS = [
  'A4',
  'A3',
  'A2',
  'A1',
  'A0',
  'ANSI_A',
  'ANSI_B',
  'ANSI_C',
  'ANSI_D',
  'ANSI_E',
];

function isSheetFormatArgument(argument: string): boolean {
  const parts = argument.trim().split(/\s+/).filter(part => part !== '');
  return parts.length === 1 && SHEET_FORMATS.includes(parts[0].toUpperCase());
}

function isSheetFormatCommandArgument(argument: string): boolean {
  const parts = argument.trim().split(/\s+/).filter(part => part !== '');
  if (parts.length === 1) return SHEET_FORMATS.includes(parts[0].toUpperCase());
  return (
    parts.length === 2 &&
    SHEET_FORMATS.includes(parts[0].toUpperCase()) &&
    parts[1].toUpperCase() === 'ALL'
  );
}

// `MATLISTEXPORT <path.csv>` / `SHEETLISTEXPORT <path.csv>` /
// `REVISIONTABLEEXPORT <path.csv>`: the whole trimmed tail is one opaque
// host-written path (it may contain spaces and keeps its typed case through
// `CASE_PRESERVING_ARGUMENTS`). Only an empty path, control characters or a
// non-`.csv` extension are refused locally; the rows, file write and every
// semantic refusal stay with the host.
function isCsvExportPathArgument(argument: string): boolean {
  const path = argument.trim();
  if (path === '') return false;
  if (/[\u0000-\u001f\u007f-\u009f]/.test(path)) return false;
  return path.toLowerCase().endsWith('.csv');
}

export const DRAWING_SHEET_ARGUMENT_COMMANDS = Object.freeze({
  MAKEDRAWING: Object.freeze({ parse: isSheetFormatArgument }),
  NEWSHEET: Object.freeze({ parse: isSheetFormatArgument }),
  SHEETFORMAT: Object.freeze({ parse: isSheetFormatCommandArgument }),
  MATLISTEXPORT: Object.freeze({ parse: isCsvExportPathArgument }),
  SHEETLISTEXPORT: Object.freeze({ parse: isCsvExportPathArgument }),
  REVISIONTABLEEXPORT: Object.freeze({ parse: isCsvExportPathArgument }),
});
