// Local syntax gates for the concept-domain typed selectors.
//
// These mirror the host parsers (`commands/{scene,display,soften,block}_grammar.rs`
// in `cad-ui-core`, plus the Make2D argument) so a line a concept panel builds is
// not refused before IPC. The **host remains the authority** for semantics: a name
// that does not exist, an out-of-range value, a refused environment and every
// other domain rule are answered there, never pre-empted here.
//
// The predicates only decide whether the token shape belongs to one of the
// admitted forms. A malformed shape keeps the shared `command.unsupported`
// refusal and never reaches `cad_command`.

import type { ArgumentSpec } from './argument-spec.ts';

function tokens(argument: string): readonly string[] {
  return argument.trim().split(/\s+/).filter(part => part.length > 0);
}

/** A finite plain decimal in the spelling the host's `f64::from_str` accepts. */
function isFiniteNumber(token: string): boolean {
  return token !== '' && Number.isFinite(Number(token));
}

/** A `u8` decimal (no sign, no fraction, 0..=255). */
function isChannel(token: string): boolean {
  return /^\d{1,3}$/.test(token) && Number(token) <= 255;
}

/**
 * `SCENE SAVE <name>|RESTORE <name>|DELETE <name>|LIST|RENAME <old> <new>`.
 *
 * A name is the whole trimmed remainder and may contain spaces; the keyword is
 * case-insensitive. `RENAME` takes exactly two quote-aware tokens (quoted names
 * escape `\"` and `\\`). Bare `SCENE` is not an argument form (the selector's
 * name-only funnel is unchanged).
 */
export function isSceneArgument(argument: string): boolean {
  const text = argument.trim();
  // The host parser splits the keyword from the name on **space or tab only**
  // (a scene name may contain spaces), so a newline is part of the keyword
  // there. Mirroring that exactly keeps the local gate from admitting
  // `SCENE SAVE\nA`, which the host would refuse as an invalid option.
  const match = /^([^ \t]+)(?:[ \t]+([\s\S]*))?$/.exec(text);
  if (match === null) return false;
  const keyword = match[1].toUpperCase();
  const rest = (match[2] ?? '').trim();
  if (keyword === 'LIST') return rest === '';
  if (keyword === 'RENAME') return rest !== '' && sceneRenameTokens(rest) !== null;
  return (keyword === 'SAVE' || keyword === 'RESTORE' || keyword === 'DELETE') && rest !== '';
}

/** Split a RENAME remainder into exactly two names, mirroring the host parser. */
function sceneRenameTokens(text: string): readonly string[] | null {
  // The host refuses every control character in a RENAME remainder except the
  // separating tab.
  if (/[\u0000-\u0008\u000a-\u001f\u007f-\u009f]/.test(text)) return null;
  const tokens: string[] = [];
  let index = 0;
  const isSpace = (ch: string | undefined): boolean => ch !== undefined && /\s/.test(ch);
  while (index < text.length) {
    while (index < text.length && isSpace(text[index])) index += 1;
    if (index >= text.length) break;
    let token = '';
    if (text[index] === '"') {
      index += 1;
      let closed = false;
      while (index < text.length) {
        const ch = text[index];
        index += 1;
        if (ch === '"') {
          closed = true;
          break;
        }
        if (ch === '\\') {
          const next = text[index];
          index += 1;
          if (next === '"' || next === '\\') token += next;
          else return null;
        } else if (/[\u0000-\u001f\u007f-\u009f]/.test(ch)) {
          return null;
        } else {
          token += ch;
        }
      }
      if (!closed || (index < text.length && !isSpace(text[index]))) return null;
    } else {
      while (index < text.length && !isSpace(text[index])) {
        const ch = text[index];
        if (ch === '"' || /[\u0000-\u001f\u007f-\u009f]/.test(ch)) return null;
        token += ch;
        index += 1;
      }
    }
    if (token === '') return null;
    tokens.push(token);
    if (tokens.length > 2) return null;
  }
  return tokens.length === 2 ? tokens : null;
}

/**
 * `SHADOWS ON|OFF|CAST ON|OFF|SUN <azimuth> <elevation>`.
 *
 * The host stores both angles as degrees and re-validates them in the domain; the
 * local gate only requires two finite numbers.
 */
export function isShadowsArgument(argument: string): boolean {
  const parts = tokens(argument);
  const keyword = (parts[0] ?? '').toUpperCase();
  if (keyword === 'ON' || keyword === 'OFF') return parts.length === 1;
  if (keyword === 'CAST') {
    return parts.length === 2 && ['ON', 'OFF'].includes(parts[1].toUpperCase());
  }
  if (keyword === 'SUN') {
    return parts.length === 3 && isFiniteNumber(parts[1]) && isFiniteNumber(parts[2]);
  }
  return false;
}

/** `FOG ON|OFF|RANGE <start> <end>|COLOR|COLOUR <r> <g> <b>`. */
export function isFogArgument(argument: string): boolean {
  const parts = tokens(argument);
  const keyword = (parts[0] ?? '').toUpperCase();
  if (keyword === 'ON' || keyword === 'OFF') return parts.length === 1;
  if (keyword === 'RANGE') {
    return parts.length === 3 && isFiniteNumber(parts[1]) && isFiniteNumber(parts[2]);
  }
  if (keyword === 'COLOR' || keyword === 'COLOUR') {
    return parts.length === 4 && parts.slice(1).every(isChannel);
  }
  return false;
}

/** `SOFTENEDGES <angle>`: one finite angle in `0..=180` degrees. */
export function isSoftenEdgesArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length !== 1 || !isFiniteNumber(parts[0])) return false;
  const angle = Number(parts[0]);
  return angle >= 0 && angle <= 180;
}

/**
 * `MAKE2D [TOP|BOTTOM|FRONT|BACK|RIGHT|LEFT] [CUT <coordinate>]
 * [VISIBLE|HIDDEN|BOTH]`.
 *
 * The host grammar is order-insensitive and lets a later token override an
 * earlier one, so the gate only checks that every token is one of those shapes
 * and that `CUT` carries one finite coordinate.
 */
export function isMake2dArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length === 0) return false;
  let index = 0;
  while (index < parts.length) {
    const token = parts[index].toUpperCase();
    if (['TOP', 'BOTTOM', 'FRONT', 'BACK', 'RIGHT', 'LEFT'].includes(token)
      || token === 'VISIBLE' || token === 'HIDDEN' || token === 'BOTH') {
      index += 1;
      continue;
    }
    if (token === 'CUT') {
      if (index + 1 >= parts.length || !isFiniteNumber(parts[index + 1])) return false;
      index += 2;
      continue;
    }
    return false;
  }
  return true;
}

/** `INSERT <name>` / `BLOCK <name>`: one trimmed, non-empty, single-line name. */
export function isBlockNameArgument(argument: string): boolean {
  const name = argument.trim();
  return name !== '' && !name.includes('\r') && !name.includes('\n');
}

/**
 * The concept selectors whose typed form the chrome must admit before IPC.
 *
 * Every one of these host parsers existed while the React argument table had no
 * row, so a concept-panel button answered `command.unsupported` locally. The
 * rows are appended last so no shipped row moves.
 */
export const CONCEPT_ARGUMENT_COMMANDS: Readonly<Record<string, ArgumentSpec>> = Object.freeze({
  SCENE: Object.freeze({ parse: isSceneArgument }),
  SHADOWS: Object.freeze({ parse: isShadowsArgument }),
  FOG: Object.freeze({ parse: isFogArgument }),
  SOFTENEDGES: Object.freeze({ parse: isSoftenEdgesArgument }),
  MAKE2D: Object.freeze({ parse: isMake2dArgument }),
  INSERT: Object.freeze({ parse: isBlockNameArgument }),
  BLOCK: Object.freeze({ parse: isBlockNameArgument }),
});
