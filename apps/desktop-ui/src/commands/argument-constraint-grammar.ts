// The `GEOMCONSTRAINT <kind>` / `DIMCONSTRAINT` argument vocabulary.
//
// Local admission only: the Rust router owns selection/solve semantics. The
// words are the same closed set the shared solver command accepts, and the
// dimension value is one positive decimal in drawing units.
import { isPositiveDecimal } from './argument-clip-grammar.ts';

export const CONSTRAINT_ARGUMENT_COMMANDS = Object.freeze({
  GEOMCONSTRAINT: Object.freeze({
    parse: (argument: string) => [
      'COINCIDENT', 'COINCIDENTAL',
      'HORIZONTAL', 'H',
      'VERTICAL', 'V',
      'PARALLEL', 'PAR',
      'PERPENDICULAR', 'PERP',
      'EQUAL', 'EQ',
      'CONCENTRIC', 'CONC',
      'TANGENT', 'TAN',
      'MIDPOINT', 'MID',
      'SYMMETRIC', 'SYM',
      'FIX', 'FIXED',
      'PIERCE',
      'LENGTH', 'DIMENSION', 'DIM',
    ].includes(argument.trim().toUpperCase()),
  }),
  DIMCONSTRAINT: Object.freeze({
    parse: isDimConstraintArgument,
  }),
});

/** `DIMCONSTRAINT [LENGTH] <positive>` / `DIMCONSTRAINT ANGULAR <0..180>`. */
function isFiniteDecimal(text: string): boolean {
  return /^-?[0-9]+(\.[0-9]+)?$/.test(text);
}

function isDimConstraintArgument(argument: string): boolean {
  const parts = argument.trim().split(/\s+/).filter(part => part !== '');
  if (parts.length === 1) return isPositiveDecimal(parts[0]);
  if (parts.length !== 2) return false;
  const head = parts[0].toUpperCase();
  if (head === 'LENGTH' || head === 'LEN' || head === 'RADIUS' || head === 'RAD'
    || head === 'DIAMETER' || head === 'DIA' || head === 'HDIST' || head === 'VDIST'
    || head === 'HORIZONTAL_DISTANCE' || head === 'VERTICAL_DISTANCE') {
    return isPositiveDecimal(parts[1]);
  }
  if (head === 'COORDX' || head === 'COORDY' || head === 'XCOORD' || head === 'YCOORD'
    || head === 'COORDXEND' || head === 'COORDYEND' || head === 'XEND' || head === 'YEND'
    || head === 'COORDXPOINT' || head === 'COORDYPOINT' || head === 'XPCOORD' || head === 'YPCOORD') {
    return isFiniteDecimal(parts[1]);
  }
  if (head !== 'ANGULAR' && head !== 'ANGLE') return false;
  return isPositiveDecimal(parts[1]) && Number(parts[1]) < 180;
}
