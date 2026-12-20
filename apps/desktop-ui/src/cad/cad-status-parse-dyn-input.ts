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
  validateLockedFields(block, fields);
  if (block.delta === null) return;
  if (!isRecord(block.delta)) throw Error('CAD_STATUS_INVALID');
  const { distance, angleDegrees } = block.delta;
  if (typeof distance !== 'number' || !Number.isFinite(distance) || distance <= 0
    || typeof angleDegrees !== 'number' || !Number.isFinite(angleDegrees)
    || angleDegrees < 0 || angleDegrees >= 360) {
    throw Error('CAD_STATUS_INVALID');
  }
}

/** The closed set of lockable field keys (`x`/`y`/`distance`/`angle`). */
const DYN_LOCK_FIELDS: readonly string[] = Object.freeze(['x', 'y', 'distance', 'angle']);

/**
 * Validate the additive `locked` array of a dynamic-input block.
 *
 * `locked` is optional (an older host omits it, and an unlocked step omits it so
 * the wire shape stays unchanged). When present it must be an array of
 * `{field, value}` entries with closed field keys, unique fields, finite values
 * (strictly positive for `distance`), all inside one coordinate family, and each
 * applicable to the projected field set/base exactly like the host's own lock
 * write:
 *
 * * a pick step or a fieldless step reports no lock at all;
 * * `x`/`y` need the pointer pair; `distance`/`angle` need a base and either the
 *   dimensional/distance field or the pointer pair (the field machine's `<`
 *   polar form);
 * * mixing `x`/`y` with `distance`/`angle` is refused (the host refuses it).
 */
function validateLockedFields(block: Record<string, unknown>, fields: readonly unknown[]): void {
  if (block.locked === undefined) return;
  if (!Array.isArray(block.locked)) throw Error('CAD_STATUS_INVALID');
  const locked = block.locked;
  if (locked.length === 0) return;
  if (fields.length === 0 || block.pickOnly === true) throw Error('CAD_STATUS_INVALID');
  const has = (kind: string): boolean => fields.includes(kind);
  const hasBase = block.base !== null && block.base !== undefined;
  const seen = new Set<string>();
  let hasXy = false;
  let hasPolar = false;
  for (const entry of locked) {
    if (!isRecord(entry)) throw Error('CAD_STATUS_INVALID');
    const { field, value } = entry;
    if (typeof field !== 'string' || !DYN_LOCK_FIELDS.includes(field)) {
      throw Error('CAD_STATUS_INVALID');
    }
    if (seen.has(field)) throw Error('CAD_STATUS_INVALID');
    seen.add(field);
    if (typeof value !== 'number' || !Number.isFinite(value)) {
      throw Error('CAD_STATUS_INVALID');
    }
    if (field === 'x' || field === 'y') {
      if (!has(field)) throw Error('CAD_STATUS_INVALID');
      hasXy = true;
    } else {
      if (!hasBase || !(has(field) || has('x'))) throw Error('CAD_STATUS_INVALID');
      if (field === 'distance' && value <= 0) throw Error('CAD_STATUS_INVALID');
      hasPolar = true;
    }
  }
  if (hasXy && hasPolar) throw Error('CAD_STATUS_INVALID');
}
