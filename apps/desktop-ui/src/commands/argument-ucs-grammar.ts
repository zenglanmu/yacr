// Local syntax gate for the UCS family (`UCS`, `UCSMAN`, `PLAN`, `UCSICON`).
//
// This mirrors the host's typed argument grammar only as far as admission is
// concerned: the host remains the authority for the active work plane, the named
// UCS table, the view camera and every semantic refusal (`ucs.*`,
// `ucsman.*`, `plan.*`, `ucsicon.*`).
import { isSignedDecimal, tokens } from './argument-clip-grammar.ts';

/** The UCS-family option words that take no further tokens. */
const UCS_STANDALONE = new Set(['WORLD', 'W', 'LIST', '?', 'PREVIOUS', 'P']);
/** The `UCS` option words whose tail is a non-empty trimmed name. */
const UCS_NAMED = new Set(['SAVE', 'S', 'RESTORE', 'R', 'DELETE', 'D', 'DEL']);
/** The `UCSMAN` option words whose tail is a non-empty trimmed name. */
const UCSMAN_NAMED = new Set(['RESTORE', 'R', 'DELETE', 'D', 'DEL']);
/** The one-word `PLAN` options (bare `PLAN` stays the current-UCS plan). */
const PLAN_WORDS = new Set(['CURRENT', 'C', 'UCS', 'U', 'WORLD', 'W']);
/** The one-word `UCSICON` options (bare `UCSICON` keeps the toggle). */
const UCSICON_WORDS = new Set(['ON', 'OFF', 'TOGGLE', 'T']);

/** Whether the tail after the option word is a non-empty name. */
function hasNameTail(parts: readonly string[]): boolean {
  return parts.length >= 2 && parts.slice(1).join(' ').trim().length > 0;
}

/**
 * `UCS WORLD|W`, `UCS ORIGIN|O <x> <y> [<z>]`, `UCS 3POINT|3 <9 decimals>`,
 * `UCS X|Y|Z <angle>`, `UCS SAVE|S <name>`, `UCS RESTORE|R <name>`,
 * `UCS DELETE|D|DEL <name>`, `UCS LIST|?`, `UCS PREVIOUS|P`.
 */
export function isUcsArgument(argument: string): boolean {
  const parts = tokens(argument);
  const head = parts[0];
  if (!head) return false;
  const word = head.toUpperCase();
  if (UCS_STANDALONE.has(word)) return parts.length === 1;
  if (word === 'ORIGIN' || word === 'O') {
    return (parts.length === 3 || parts.length === 4)
      && parts.slice(1).every(isSignedDecimal);
  }
  if (word === '3POINT' || word === '3') {
    return parts.length === 10 && parts.slice(1).every(isSignedDecimal);
  }
  if (word === 'X' || word === 'Y' || word === 'Z') {
    return parts.length === 2 && isSignedDecimal(parts[1]);
  }
  if (UCS_NAMED.has(word)) return hasNameTail(parts);
  return false;
}

/** `UCSMAN LIST|?`, `UCSMAN RESTORE|R <name>`, `UCSMAN DELETE|D|DEL <name>`. */
export function isUcsmanArgument(argument: string): boolean {
  const parts = tokens(argument);
  const word = (parts[0] ?? '').toUpperCase();
  if (!word) return false;
  if (word === 'LIST' || word === '?') return parts.length === 1;
  if (UCSMAN_NAMED.has(word)) return hasNameTail(parts);
  return false;
}

/** `PLAN CURRENT|C|UCS|U|WORLD|W`: exactly one option word. */
export function isPlanArgument(argument: string): boolean {
  const parts = tokens(argument);
  return parts.length === 1 && PLAN_WORDS.has(parts[0].toUpperCase());
}

/** `UCSICON ON|OFF|TOGGLE|T`: exactly one option word. */
export function isUcsIconArgument(argument: string): boolean {
  const parts = tokens(argument);
  return parts.length === 1 && UCSICON_WORDS.has(parts[0].toUpperCase());
}

/**
 * The UCS-family admission rows. Each base selector already exists in the host
 * catalog; these predicates only reject locally malformed tails before IPC.
 */
export const UCS_ARGUMENT_COMMANDS = Object.freeze({
  UCS: Object.freeze({ parse: isUcsArgument }),
  UCSMAN: Object.freeze({ parse: isUcsmanArgument }),
  PLAN: Object.freeze({ parse: isPlanArgument }),
  UCSICON: Object.freeze({ parse: isUcsIconArgument }),
});
