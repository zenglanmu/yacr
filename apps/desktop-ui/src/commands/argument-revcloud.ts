// REVCLOUD's typed-argument grammar (AutoCAD 2026).
//
// Admission only: the Rust parser is the authority for semantics and every
// refusal stays the host's named sentence. This module exists so a coordinate
// construction form can be admitted **before** IPC while the bare/OBJECT/MODIFY
// forms keep the one-object selection gate.
//
// Grammar (keywords ASCII case-insensitive):
//   OBJECT
//   ARC <positive decimal>
//   RECT|RECTANGULAR
//   RECT|RECTANGULAR <x1,y1> <x2,y2> [ARC <positive decimal>]
//   POLY|POLYGONAL
//   POLY|POLYGONAL <x1,y1> <x2,y2> [<x3,y3> …] [CLOSE] [ARC <positive decimal>]
//   FREEHAND
//   FREEHAND <x1,y1> <x2,y2> [<x3,y3> …] [CLOSE] [ARC <positive decimal>]
//   STYLE NORMAL|CALLIGRAPHY
//   MODIFY
import { isPositiveDecimal, tokens } from './argument-clip-grammar.ts';
import { isCoordinatePair } from './argument-command-predicates.ts';

function isRectRest(rest: readonly string[]): boolean {
  if (rest.length === 0) return true;
  if (rest.length < 2 || !rest.slice(0, 2).every(isCoordinatePair)) return false;
  if (rest.length === 2) return true;
  return rest.length === 4
    && rest[2].toUpperCase() === 'ARC'
    && isPositiveDecimal(rest[3]);
}

function isRunRest(rest: readonly string[]): boolean {
  if (rest.length === 0) return true;
  let index = 0;
  while (index < rest.length && isCoordinatePair(rest[index])) index += 1;
  if (index < 2) return false;
  if (index === rest.length) return true;
  if (rest[index].toUpperCase() === 'CLOSE') {
    index += 1;
    if (index === rest.length) return true;
  }
  return index + 2 === rest.length
    && rest[index].toUpperCase() === 'ARC'
    && isPositiveDecimal(rest[index + 1]);
}

/** Whether `argument` is one admitted `REVCLOUD` argument form. */
export function isRevCloudArgument(argument: string): boolean {
  const [word, ...rest] = tokens(argument);
  if (!word) return false;
  switch (word.toUpperCase()) {
    case 'OBJECT':
    case 'MODIFY':
      return rest.length === 0;
    case 'ARC':
      return rest.length === 1 && isPositiveDecimal(rest[0]);
    case 'STYLE':
      return rest.length === 1 && ['NORMAL', 'CALLIGRAPHY'].includes(rest[0].toUpperCase());
    case 'RECT':
    case 'RECTANGULAR':
      return isRectRest(rest);
    case 'POLY':
    case 'POLYGONAL':
    case 'FREEHAND':
      return isRunRest(rest);
    default:
      return false;
  }
}

/**
 * Whether this argument builds its path from typed coordinates, so it must be
 * admitted with no current selection. Bare `RECT`/`POLY`/`FREEHAND` (no
 * coordinates) and `OBJECT`/`ARC`/`MODIFY`/`STYLE` still read the selection or
 * carry no geometry, so they keep the one-object gate.
 */
export function revCloudArgumentBuildsFromPoints(argument: string | null): boolean {
  if (argument === null) return false;
  const parts = tokens(argument);
  const word = (parts[0] ?? '').toUpperCase();
  if (word !== 'RECT' && word !== 'RECTANGULAR' && word !== 'POLY'
    && word !== 'POLYGONAL' && word !== 'FREEHAND') {
    return false;
  }
  // No coordinates is the selection-derived form.
  return parts.length > 1 && isRevCloudArgument(argument);
}
