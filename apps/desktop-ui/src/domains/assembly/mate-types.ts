// The assembly PropertyManager's mate-type selector.
//
// This build implements nine mate kinds: coincident, parallel, perpendicular,
// distance, angle, lock, concentric, tangent and symmetric (`MATE COINCIDENT`,
// `MATE PARALLEL`, `MATE PERPENDICULAR`, `MATE DISTANCE <v>`, `MATE ANGLE
// <deg>`, `MATE LOCK`, `MATE CONCENTRIC`, `MATE TANGENT`, `MATE SYMMETRIC`).
// The host owns the authoritative refusal — selection arity, geometry
// compatibility, face/edge lock, concentric on axes/axis-sphere-centre/
// sphere-centre-sphere-centre, tangent on planes, cylinders, cones and
// spheres (see the host validator for the exact supported pairs), and
// face/plane-only symmetric — so this module only names the real commands and
// never grows a row for a kind the backend cannot execute.
import type { MateKindToken } from './mate-kind.ts';

/** One implemented mate kind as the panel renders it. */
export interface MateTypeCommand {
  readonly id: MateKindToken;
  readonly labelKey: string;
  /** The command base; the panel appends the numeric value when `value` is set. */
  readonly command: string;
  /** Which numeric input the panel must append to `command`, if any. */
  readonly value: 'distance' | 'angle' | null;
}

/** The nine implemented mate kinds, in the panel's presentation order. */
export const MATE_TYPE_COMMANDS: readonly MateTypeCommand[] = Object.freeze([
  {
    id: 'coincident',
    labelKey: 'assembly.mates.apply_coincident',
    command: 'MATE COINCIDENT',
    value: null,
  },
  {
    id: 'parallel',
    labelKey: 'assembly.mates.apply_parallel',
    command: 'MATE PARALLEL',
    value: null,
  },
  {
    id: 'perpendicular',
    labelKey: 'assembly.mates.apply_perpendicular',
    command: 'MATE PERPENDICULAR',
    value: null,
  },
  {
    id: 'distance',
    labelKey: 'assembly.mates.apply_distance',
    command: 'MATE DISTANCE',
    value: 'distance',
  },
  {
    id: 'angle',
    labelKey: 'assembly.mates.apply_angle',
    command: 'MATE ANGLE',
    value: 'angle',
  },
  {
    id: 'lock',
    labelKey: 'assembly.mates.apply_lock',
    command: 'MATE LOCK',
    value: null,
  },
  {
    id: 'concentric',
    labelKey: 'assembly.item.mate_concentric',
    command: 'MATE CONCENTRIC',
    value: null,
  },
  {
    id: 'tangent',
    labelKey: 'assembly.item.mate_tangent',
    command: 'MATE TANGENT',
    value: null,
  },
  {
    id: 'symmetric',
    labelKey: 'assembly.item.mate_symmetric',
    command: 'MATE SYMMETRIC',
    value: null,
  },
] as const);

/** The mate-type rows the panel exposes; one table, one order. */
export function mateTypeCommands(): readonly MateTypeCommand[] {
  return MATE_TYPE_COMMANDS;
}

/**
 * Mate kinds this build does not implement.
 *
 * The panel states these as one pending sentence and renders no button for
 * them: naming a type without a command would be a fake affordance.
 */
export const PENDING_MATE_KINDS: readonly string[] = Object.freeze([] as string[]);
