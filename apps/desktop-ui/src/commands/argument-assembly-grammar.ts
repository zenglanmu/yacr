// `INSERTCOMPONENT [<name>] <x> <y>` and `MATE COINCIDENT|PARALLEL|
// PERPENDICULAR|LOCK|LOCKROTATION|CONCENTRIC|TANGENT|DISTANCE <v>|ANGLE <degrees>`
// local admission.
//
// Syntax only: the Rust router owns component-block resolution and mate
// semantics. The last two INSERTCOMPONENT tokens must be finite decimals; an
// optional block name is everything before them. A distance mate needs one
// finite, non-negative decimal; an angle mate one finite decimal in [0, 180];
// the other seven kinds take no value.
import { isPositiveDecimal } from './argument-clip-grammar.ts';

function isFiniteDecimal(text: string): boolean {
  return /^-?[0-9]+(\.[0-9]+)?$/.test(text);
}

export const ASSEMBLY_ARGUMENT_COMMANDS = Object.freeze({
  MATE: Object.freeze({
    parse: (argument: string) => {
      const parts = argument.trim().split(/\s+/).filter(part => part !== '');
      if (parts.length === 1) {
        return [
          'COINCIDENT',
          'COINCIDENCE',
          'PARALLEL',
          'PERPENDICULAR',
          'LOCK',
          'LOCKROTATION',
          'CONCENTRIC',
          'TANGENT',
        ].includes(parts[0].toUpperCase());
      }
      if (parts.length !== 2) return false;
      if (!isFiniteDecimal(parts[1])) return false;
      const value = Number(parts[1]);
      if (parts[0].toUpperCase() === 'DISTANCE') return value >= 0;
      if (parts[0].toUpperCase() === 'ANGLE') return value >= 0 && value <= 180;
      return false;
    },
  }),
  INSERTCOMPONENT: Object.freeze({
    parse: (argument: string) => {
      const parts = argument.trim().split(/\s+/).filter(part => part !== '');
      if (parts.length < 2) return false;
      const y = parts[parts.length - 1];
      const x = parts[parts.length - 2];
      if (!isFiniteDecimal(x) || !isFiniteDecimal(y)) return false;
      return parts.length === 2 || parts.slice(0, -2).every(part => part !== '');
    },
  }),
  // The whole trimmed tail is the target block name; the host validates the
  // name, resolves the block and owns every assembly refusal.
  REPLACECOMPONENT: Object.freeze({
    parse: (argument: string) => argument.trim().length > 0,
  }),
});
