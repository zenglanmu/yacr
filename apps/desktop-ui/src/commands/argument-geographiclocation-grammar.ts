// `GEOGRAPHICLOCATION [REPORT|RESET|CLEAR|SET ...]` local syntax mirror only;
// the host (`cad-ui-core::session::geographiclocation` + `cad-app::
// app_geographiclocation`) stays the authority for field domains, the Viewer
// refusal and the whole-slot write. The predicate mirrors the host tokenizer
// (`split_quoted_tokens`) and option arity, so a CRS name with spaces travels
// as one double-quoted token. No projection or GIS lookup exists here.
import type { ArgumentSpec } from './argument-spec.ts';
import { isSignedDecimal } from './argument-clip-grammar.ts';
import { splitQuotedTokens } from './split-quoted.ts';

const OPTION_ARITY: Readonly<Record<string, number>> = {
  EPSG: 1,
  KIND: 1,
  UNIT: 1,
  AXES: 2,
  NORTH: 1,
  UP: 3,
  DESIGN: 3,
  REFERENCE: 3,
  SCALE: 1,
};

const NUMERIC_OPTIONS = new Set(['NORTH', 'UP', 'DESIGN', 'REFERENCE', 'SCALE']);

/** Whether the tail is one admitted `GEOGRAPHICLOCATION` argument. */
export function isGeographicLocationArgument(argument: string): boolean {
  const parts = splitQuotedTokens(argument);
  if (parts === null || parts.length === 0) return false;
  const head = parts[0].toUpperCase();
  if (head === 'REPORT' || head === 'RESET' || head === 'CLEAR') return parts.length === 1;
  if (head !== 'SET') return false;
  if (parts.length < 2) return false;
  const seen = new Set<string>();
  let index = 2;
  while (index < parts.length) {
    const option = parts[index].toUpperCase();
    const arity = OPTION_ARITY[option];
    if (arity === undefined || seen.has(option)) return false;
    const values = parts.slice(index + 1, index + 1 + arity);
    if (values.length !== arity) return false;
    if (option === 'EPSG' && !/^[0-9]+$/.test(values[0])) return false;
    if (NUMERIC_OPTIONS.has(option) && !values.every(isSignedDecimal)) return false;
    seen.add(option);
    index += 1 + arity;
  }
  return true;
}

/** The `GEOGRAPHICLOCATION` row spread into `ARGUMENT_COMMANDS`. */
export const GEOGRAPHICLOCATION_ARGUMENT_COMMANDS: Readonly<Record<string, ArgumentSpec>> = Object.freeze({
  GEOGRAPHICLOCATION: Object.freeze({ parse: isGeographicLocationArgument }),
});
