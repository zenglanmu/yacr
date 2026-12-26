// `MAKEDRAWING [A4|A3|A2|A1|A0]` / `NEWSHEET [A4|A3|A2|A1|A0]`: optional single
// sheet-format token. Syntax only; the host owns sheet creation, the frame and
// title-block geometry, and the `drawing.sheet_payload` refusal. A bare line
// stays the name-only command (default A4), so neither row sets
// `requiresArgument`.
const SHEET_FORMATS = ['A4', 'A3', 'A2', 'A1', 'A0'];

function isSheetFormatArgument(argument: string): boolean {
  const parts = argument.trim().split(/\s+/).filter(part => part !== '');
  return parts.length === 1 && SHEET_FORMATS.includes(parts[0].toUpperCase());
}

export const DRAWING_SHEET_ARGUMENT_COMMANDS = Object.freeze({
  MAKEDRAWING: Object.freeze({ parse: isSheetFormatArgument }),
  NEWSHEET: Object.freeze({ parse: isSheetFormatArgument }),
});
