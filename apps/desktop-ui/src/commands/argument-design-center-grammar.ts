// `ADCINSERT "<path>" <kind> "<name>"` local admission.
//
// Mirrors the host's quote-aware parser for the build extension that copies one
// source block definition and its dependencies into the current drawing: exactly
// three non-empty tokens, no control characters, any kind token accepted at the
// grammar level (the host refuses non-`BLOCK` kinds with
// `adcinsert.kind_unsupported`). The path/name spelling is preserved by
// `CASE_PRESERVING_ARGUMENTS`; semantics stay on the host.
import { splitQuotedTokens } from './argument-extras-grammar.ts';
import type { ArgumentSpec } from './argument-spec.ts';

export function isDesignCenterInsertArgument(argument: string): boolean {
  const trimmed = argument.trim();
  if (trimmed === '' || /[\u0000-\u001f\u007f-\u009f]/.test(trimmed)) return false;
  const parts = splitQuotedTokens(trimmed);
  if (parts === null || parts.length !== 3) return false;
  return parts.every(part => {
    const value = part.trim();
    return value.length > 0 && !/[\u0000-\u001f\u007f-\u009f]/.test(value);
  });
}

export const DESIGN_CENTER_INSERT_ARGUMENT_COMMANDS: Readonly<Record<string, ArgumentSpec>> =
  Object.freeze({
    ADCINSERT: Object.freeze({ parse: isDesignCenterInsertArgument }),
  });
