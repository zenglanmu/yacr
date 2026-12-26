// `GEOMCONSTRAINT` / `DIMCONSTRAINT` local admission.
//
// The Rust router owns the driving-dimension semantics; this predicate only
// admits one positive decimal in drawing units and refuses everything else, so
// the command line never fabricates a default value.
import test from 'node:test';
import assert from 'node:assert/strict';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';

const parseGeom = ARGUMENT_COMMANDS.GEOMCONSTRAINT?.parse;
const parse = ARGUMENT_COMMANDS.DIMCONSTRAINT?.parse;

test('GEOMCONSTRAINT admits the host relation vocabulary including CONCENTRIC, TANGENT, MIDPOINT, SYMMETRIC and FIX', () => {
  assert.equal(typeof parseGeom, 'function');
  for (const value of [
    'COINCIDENT', 'coincidental', 'CONCENTRIC', 'conc', ' concentric ',
    'TANGENT', 'tangent', 'TAN', 'tan',
    'MIDPOINT', 'midpoint', 'MID', 'mid',
    'SYMMETRIC', 'symmetric', 'SYM', 'sym',
    'FIX', 'fix', 'FIXED', 'fixed',
    'PIERCE', 'pierce', 'Pierce',
    'HORIZONTAL', 'h', 'VERTICAL', 'v', 'PARALLEL', 'par',
    'PERPENDICULAR', 'perp', 'EQUAL', 'eq', 'LENGTH', 'DIMENSION', 'dim',
  ]) {
    assert.equal(parseGeom?.(value), true, value);
  }
  for (const value of [
    '', 'COLLINEAR', 'FIX 10', 'PIERCE 2', 'SMOOTH', 'TANGENT 2', 'CONCENTRIC 2', 'MIDPOINT 2',
  ]) {
    assert.equal(parseGeom?.(value), false, value);
  }
});

test('DIMCONSTRAINT admits a positive length and an angular degree form', () => {
  assert.equal(typeof parse, 'function');
  for (const value of [
    '1', '12.5', '0.25', ' 80 ', 'LENGTH 12.5', 'LEN 3', 'ANGULAR 45', 'angle 179.9',
    'RADIUS 5', 'rad 2.5', 'DIAMETER 10', 'dia 4',
    'HDIST 9', 'VDIST 6', 'COORDX -4', 'COORDY 7', 'COORDXEND 30', 'YEND -5', 'COORDXPOINT 42', 'YPCOORD -8',
  ]) {
    assert.equal(parse?.(value), true, value);
  }
  for (const value of ['', '0', '-5', '12,5', 'abc', '1e3', 'LENGTH', 'ANGULAR', 'ANGULAR 180', 'ANGLE 200', 'RADIUS 0']) {
    assert.equal(parse?.(value), false, value);
  }
});
