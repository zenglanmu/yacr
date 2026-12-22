// `ADCINSERT "<path>" <kind> "<name>" [REDEFINE]` local admission.
//
// Mirrors the host's quote-aware parser for the build extension that copies one
// source definition into the current drawing (or redefines an existing block
// when the optional trailing `REDEFINE` is present): three non-empty tokens
// plus an optional fourth `REDEFINE` token (case-insensitive), no control
// characters. Any kind token is accepted at the grammar level; the host
// supports `BLOCK`, `LAYER`, `LINETYPE` and `STYLE` (plus `TEXTSTYLE`/
// `TEXT_STYLE`), refuses other kinds with `adcinsert.kind_unsupported`, and
// refuses non-`BLOCK` kinds with the trailing flag with
// `adcinsert.redefine_unsupported`. The path/name spelling is preserved by
// `CASE_PRESERVING_ARGUMENTS`; semantics stay on the host.
import { splitQuotedTokens } from './argument-extras-grammar.ts';
import type { ArgumentSpec } from './argument-spec.ts';

export function isDesignCenterInsertArgument(argument: string): boolean {
  const trimmed = argument.trim();
  if (trimmed === '' || /[\u0000-\u001f\u007f-\u009f]/.test(trimmed)) return false;
  const parts = splitQuotedTokens(trimmed);
  if (parts === null || (parts.length !== 3 && parts.length !== 4)) return false;
  if (parts.length === 4) {
    const flag = parts[3].trim();
    if (flag.length === 0 || /[\u0000-\u001f\u007f-\u009f]/.test(flag)
      || flag.toLowerCase() !== 'redefine') return false;
  }
  return parts.slice(0, 3).every(part => {
    const value = part.trim();
    return value.length > 0 && !/[\u0000-\u001f\u007f-\u009f]/.test(value);
  });
}

export const DESIGN_CENTER_INSERT_ARGUMENT_COMMANDS: Readonly<Record<string, ArgumentSpec>> =
  Object.freeze({
    ADCINSERT: Object.freeze({ parse: isDesignCenterInsertArgument }),
  });
