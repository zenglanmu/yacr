// The BIM architecture/framing typed-argument grammars.
//
// These are **syntax** gates only: the host parses the same line and owns every
// semantic refusal (a zero wall thickness, an unselected column profile, a
// missing solid modeler). Keeping the local shape permissive (signed decimals,
// optional trailing name) means the user sees the host's named refusal instead of
// a local "unsupported".
//
// * `WALL <x1> <y1> <x2> <y2> <thickness> <height> [name]`
// * `FLOOR|ROOF [thickness]`
// * `DOOR <offset> <width> <height>`
// * `WINDOW <offset> <width> <height> <sill>`
// * `LEVEL <elevation> [name]`
// * `GRIDLINE <x1> <y1> <x2> <y2> [name]`
// * `ROOM <name>`
// * `ELEVATION <name> <FRONT|BACK|LEFT|RIGHT|TOP|PLAN>`
// * `BEAM|BRACE <x1> <y1> <z1> <x2> <y2> <z2> <width> <height> [name]`
// * `COLUMN <height> [name]`
import { isSignedDecimal, tokens } from './argument-clip-grammar.ts';
import type { ArgumentSpec } from './argument-spec.ts';

/** The first `count` tokens are all decimal shapes. */
function numericPrefix(parts: readonly string[], count: number): boolean {
  return parts.length >= count && parts.slice(0, count).every(isSignedDecimal);
}

const ELEVATION_DIRECTIONS = new Set(['FRONT', 'BACK', 'LEFT', 'RIGHT', 'TOP', 'PLAN']);

/** The architecture/framing selectors that take a typed argument. */
export const ARCHITECTURE_ARGUMENT_COMMANDS: Readonly<Record<string, ArgumentSpec>> = Object.freeze({
  WALL: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 6) }),
  FLOOR: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 1 && isSignedDecimal(parts[0]);
    },
  }),
  ROOF: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 1 && isSignedDecimal(parts[0]);
    },
  }),
  DOOR: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 3 && parts.every(isSignedDecimal);
    },
  }),
  WINDOW: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 4 && parts.every(isSignedDecimal);
    },
  }),
  LEVEL: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 1) }),
  GRIDLINE: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 4) }),
  ROOM: Object.freeze({ parse: (argument: string) => argument.trim().length > 0 }),
  ELEVATION: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 2 && ELEVATION_DIRECTIONS.has(parts[1].toUpperCase());
    },
  }),
  BEAM: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 8) }),
  BRACE: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 8) }),
  COLUMN: Object.freeze({ parse: (argument: string) => numericPrefix(tokens(argument), 1) }),
});
