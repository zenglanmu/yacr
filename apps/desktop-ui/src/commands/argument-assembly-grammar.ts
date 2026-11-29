// `INSERTCOMPONENT [<name>] <x> <y>` and `MATE COINCIDENT|PARALLEL|DISTANCE <v>`
// local admission.
//
// Syntax only: the Rust router owns component-block resolution and mate
// semantics. The last two INSERTCOMPONENT tokens must be finite decimals; an
// optional block name is everything before them. A distance mate needs one
// finite, non-negative decimal.
import { isPositiveDecimal } from './argument-clip-grammar.ts';

function isFiniteDecimal(text: string): boolean {
  return /^-?[0-9]+(\.[0-9]+)?$/.test(text);
}

export const ASSEMBLY_ARGUMENT_COMMANDS = Object.freeze({
  MATE: Object.freeze({
    parse: (argument: string) => {
      const parts = argument.trim().split(/\s+/).filter(part => part !== '');
      if (parts.length === 1) {
        return ['COINCIDENT', 'COINCIDENCE', 'PARALLEL'].includes(parts[0].toUpperCase());
      }
      if (parts.length !== 2 || parts[0].toUpperCase() !== 'DISTANCE') return false;
      if (!isFiniteDecimal(parts[1])) return false;
      return Number(parts[1]) >= 0;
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
});
