// Strict validation for the additive `cad_status.dynamicInput` block.
//
// Split out of `cad-status-parse.ts` for the code-size gate, like the polar and
// grip blocks. The block is the host's own projection of the near-cursor value
// fields, so a malformed payload is a contract violation rather than a value to
// coerce: the field machine would otherwise take key ownership from a guessed
// field set and could swallow keystrokes the host would refuse.
//
// What is accepted:
//
//   * an **absent** block (an older host, or a session with no drawing capture);
//   * a present block whose `fields` is one of the host's declared field sets (in
//     cycle order): `[]`, `['x', 'y']`, `['distance']`, or
//     `['distance', 'angle']`; whose `base` is `null` or a finite `[x, y, z]`,
//     whose `delta` is `null` or a finite positive distance with an angle in
//     `[0, 360)`, and whose `pickOnly` is a real boolean.
//
// An empty `fields` list with `pickOnly: false` is valid and meaningful: it is a
// step whose entry is not a value field (a ready capture), and the field machine
// then owns nothing. An `angle` field is only valid as the second member of the
// dimensional pair: a lone `['angle']` would promise a direction with no
// distance, so it is rejected rather than coerced.

/** The field sets the host may project, in cycle order (empty is fieldless). */
const DYN_FIELD_SETS: readonly (readonly string[])[] = Object.freeze([
  [],
  ['x', 'y'],
  ['distance'],
  ['distance', 'angle'],
]);

function isRecord(value: unknown): value is Record<string, unknown> {
  return Boolean(value) && typeof value === 'object' && !Array.isArray(value);
}

function isFiniteTuple(value: unknown, length: number): boolean {
  return Array.isArray(value)
    && value.length === length
    && value.every(item => typeof item === 'number' && Number.isFinite(item));
}

/**
 * Validate the optional dynamic-input block of one status payload.
 *
 * Throws `CAD_STATUS_INVALID` for a malformed block; an absent block is accepted
 * and the readers then report "no fields" rather than a guessed projection.
 */
export function parseDynamicInputBlock(status: Record<string, unknown>): void {
  const block = status.dynamicInput;
  if (block === undefined) return;
  if (!isRecord(block)) throw Error('CAD_STATUS_INVALID');
  const fields = block.fields;
  if (!Array.isArray(fields)
    || !DYN_FIELD_SETS.some(
      set => set.length === fields.length && set.every((kind, at) => kind === fields[at]),
    )) {
    throw Error('CAD_STATUS_INVALID');
  }
  if (block.base !== null && !isFiniteTuple(block.base, 3)) throw Error('CAD_STATUS_INVALID');
  if (block.pickOnly !== true && block.pickOnly !== false) throw Error('CAD_STATUS_INVALID');
  if (block.delta === null) return;
  if (!isRecord(block.delta)) throw Error('CAD_STATUS_INVALID');
  const { distance, angleDegrees } = block.delta;
  if (typeof distance !== 'number' || !Number.isFinite(distance) || distance <= 0
    || typeof angleDegrees !== 'number' || !Number.isFinite(angleDegrees)
    || angleDegrees < 0 || angleDegrees >= 360) {
    throw Error('CAD_STATUS_INVALID');
  }
}
