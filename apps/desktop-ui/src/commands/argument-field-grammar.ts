// `FIELD` typed-argument grammar (`FIELD <category> <name> [FORMAT <fmt>] AT <x> <y> [HEIGHT <h>]`).
//
// This is the local **admission** aid only: it mirrors the host parser's token
// shape so a malformed line is refused before IPC, while the host keeps every
// semantic refusal (`field.unsupported_category`, `field.unsupported_evaluator`,
// `field.unsupported_format`, `field.needs_point`, `field.invalid_height`).
// The bare word is intercepted by the chrome to open the Field dialog.
import { splitQuotedTokens } from './argument-extras-grammar.ts';

function finiteFieldToken(token: string): boolean {
  const trimmed = token.trim();
  if (trimmed === '') return false;
  return Number.isFinite(Number(trimmed));
}

/** Whether `argument` has the token shape of one typed `FIELD` line. */
export function isFieldArgument(argument: string): boolean {
  const tokens = splitQuotedTokens(argument);
  if (tokens === null || tokens.length < 2) return false;
  if (tokens[0].trim() === '' || tokens[1].trim() === '') return false;
  let formatSeen = false;
  let atSeen = false;
  let heightSeen = false;
  let index = 2;
  while (index < tokens.length) {
    const word = tokens[index].trim().toUpperCase();
    if (word === 'FORMAT') {
      if (formatSeen || index + 1 >= tokens.length) return false;
      formatSeen = true;
      index += 2;
    } else if (word === 'AT') {
      if (atSeen || index + 2 >= tokens.length) return false;
      if (!finiteFieldToken(tokens[index + 1]) || !finiteFieldToken(tokens[index + 2])) {
        return false;
      }
      atSeen = true;
      index += 3;
    } else if (word === 'HEIGHT') {
      if (heightSeen || index + 1 >= tokens.length) return false;
      if (!finiteFieldToken(tokens[index + 1])) return false;
      heightSeen = true;
      index += 2;
    } else {
      return false;
    }
  }
  return true;
}

/** The `FIELD` admission row spread into `ARGUMENT_COMMANDS`. */
export const FIELD_ARGUMENT_COMMANDS = Object.freeze({
  FIELD: Object.freeze({ parse: isFieldArgument }),
});
