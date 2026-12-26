// `INSERTCOMPONENT [<name>] <x> <y> [Z <z>] [ROTATE <deg>] [SCALE <factor>]`,
// `EXPLODEASSEMBLY <dx> <dy> <dz>`, `MIRRORCOMPONENT <X|Y|Z> [<offset>]` and
// `MATE COINCIDENT|PARALLEL|PERPENDICULAR|LOCK|LOCKROTATION|CONCENTRIC|
// TANGENT|SYMMETRIC|DISTANCE <v>|ANGLE <degrees>` local admission.
//
// Syntax only: the Rust router owns component-block resolution and mate
// semantics. The trailing `Z`/`ROTATE`/`SCALE` keyword pairs are optional
// (each at most once, any order) and take one finite decimal; after stripping
// them the last two INSERTCOMPONENT tokens must be finite decimals and an
// optional block name is everything before them. The positive SCALE semantics
// live in the host (`insertcomponent.scale`), like the rotation bound. A
// distance mate needs one finite, non-negative decimal; an angle mate one
// finite decimal in [0, 180]; the other eight kinds take no value.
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
          'SYMMETRIC',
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
      let end = parts.length;
      let zSeen = false;
      let rotationSeen = false;
      let scaleSeen = false;
      while (end >= 2) {
        const keyword = parts[end - 2].toUpperCase();
        if (keyword !== 'Z' && keyword !== 'ROTATE' && keyword !== 'SCALE') break;
        if (!isFiniteDecimal(parts[end - 1])) return false;
        if (keyword === 'Z') {
          if (zSeen) return false;
          zSeen = true;
        } else if (keyword === 'ROTATE') {
          if (rotationSeen) return false;
          rotationSeen = true;
        } else {
          if (scaleSeen) return false;
          scaleSeen = true;
        }
        end -= 2;
      }
      if (end < 2) return false;
      return isFiniteDecimal(parts[end - 2]) && isFiniteDecimal(parts[end - 1]);
    },
  }),
  // The whole trimmed tail is the target block name; the host validates the
  // name, resolves the block and owns every assembly refusal.
  REPLACECOMPONENT: Object.freeze({
    parse: (argument: string) => argument.trim().length > 0,
  }),
  // `EXPLODEASSEMBLY <dx> <dy> <dz>`: the explicit world-direction form of the
  // assembly explode. Exactly three finite signed decimals; the zero vector is
  // admitted here and refused by the host as `explode.direction_invalid`.
  EXPLODEASSEMBLY: Object.freeze({
    parse: (argument: string) => {
      const parts = argument.trim().split(/\s+/).filter(part => part !== '');
      return parts.length === 3 && parts.every(isFiniteDecimal);
    },
  }),
  // `MIRRORCOMPONENT <X|Y|Z> [<offset>]`: mirrored copies of the selected
  // top-level components across the world plane `axis = offset` (offset default
  // 0). The axis is case-insensitive; an optional offset is one plain signed
  // decimal and must stay finite. Other planes, extra tokens, exponents and
  // non-decimal/non-finite offsets are refused locally.
  MIRRORCOMPONENT: Object.freeze({
    parse: (argument: string) => {
      const parts = argument.trim().split(/\s+/).filter(part => part !== '');
      if (parts.length < 1 || parts.length > 2) return false;
      if (!['X', 'Y', 'Z'].includes(parts[0].toUpperCase())) return false;
      if (parts.length === 1) return true;
      if (!/^[+-]?[0-9]+(\.[0-9]+)?$/.test(parts[1])) return false;
      return Number.isFinite(Number(parts[1]));
    },
  }),
});
