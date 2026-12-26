// The mechanical simple vertical Hole command line.
//
// `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
// CSINK <diameter> <angle>] [THREAD <nominal>]` is the already-typed host
// command: it cuts one
// vertical cylinder from the selected body's top display bound along world -Z,
// preceded by an optional wider, shallower counterbore cylinder or a tapered
// countersink cone. The `POINT` form (`HOLE POINT <diameter> <depth|THROUGH>
// [...]`) takes the centre from the one selected sketch point and always
// carries `HOLE POINT` instead of an explicit `(x, y)`. The `FACE` form
// (`HOLE FACE <diameter> <depth|THROUGH> [CBORE ... | CSINK ...]`) takes the
// centre (the planar face centroid) and cut direction (the inward face normal)
// from one selected planar face and accepts the same optional CBORE/CSINK pair
// as the point form. This module only builds that line and refuses what the
// host grammar cannot carry: a finite centre when one is used, a positive
// diameter, either a positive blind depth or the THROUGH word, positive finite
// counterbore values when one is requested, and a positive finite countersink
// diameter with an angle strictly between 0 and 180 degrees.
// An optional `thread` appends ` THREAD <nominal>` after the CBORE/CSINK pair
// (or as the only option) and requires a finite positive nominal larger than
// the main hole diameter; an empty/absent value leaves the old line untouched.
// `THREAD` only appends a cosmetic construction circle on the host.
// Whether a document is open, whether a body (and for the point form, a sketch
// point; for the face form, one planar face) is selected, whether the centre
// is inside the body and the cross-value counterbore/countersink rules (wider
// than the main hole, shallower than a blind hole) stay host decisions. CBORE
// and CSINK are mutually exclusive. This is the simple hole feature, not a
// full Hole Wizard.

function finite(value: string | number): number | null {
  if (typeof value === 'string' && value.trim() === '') return null;
  const number = typeof value === 'number' ? value : Number(value);
  return Number.isFinite(number) ? number : null;
}

/**
 * Build the typed `HOLE <x> <y> <diameter> <depth|THROUGH>` line, or `null`
 * when the centre is not finite, the diameter is not finite/positive, or a
 * blind depth is missing/not finite/not positive. With
 * `useSelectedPoint = true` the line is `HOLE POINT <diameter>
 * <depth|THROUGH>`: `x` and `y` are ignored (not even parsed), so invalid
 * centre fields cannot block a point-mode command. With `useSelectedFace = true`
 * (and `useSelectedPoint = false`) the line is `HOLE FACE <diameter>
 * <depth|THROUGH> [CBORE ... | CSINK ...]`: `x` and `y` are ignored, and a
 * `counterbore`/`countersink` is validated and appended exactly like the
 * point form. The point form wins if both flags are true; the panel keeps them
 * mutually exclusive. A non-null `counterbore` appends ` CBORE <diameter>
 * <depth>` after the base line and requires both
 * values to be finite and positive; a non-null `countersink` appends
 * ` CSINK <diameter> <angle>` and requires a finite positive diameter and an
 * angle strictly inside `(0, 180)` degrees. Giving both appends nothing and
 * returns `null`. An optional `thread` (empty/whitespace, `null` or `undefined`
 * means no thread) appends ` THREAD <nominal>` after any CBORE/CSINK suffix and
 * requires a finite positive nominal larger than the main hole diameter.
 */
export function holeCommand(
  x: string | number,
  y: string | number,
  diameter: string | number,
  depth: string | number,
  through: boolean,
  counterbore?: { diameter: string | number; depth: string | number } | null,
  countersink?: { diameter: string | number; angle: string | number } | null,
  useSelectedPoint = false,
  useSelectedFace = false,
  thread?: string | number | null,
): string | null {
  const d = finite(diameter);
  if (d === null || d <= 0) return null;
  let prefix: string;
  const faceForm = useSelectedFace && !useSelectedPoint;
  if (useSelectedPoint) {
    prefix = 'HOLE POINT';
  } else if (faceForm) {
    prefix = 'HOLE FACE';
  } else {
    const cx = finite(x);
    const cy = finite(y);
    if (cx === null || cy === null) return null;
    prefix = `HOLE ${cx} ${cy}`;
  }
  let line: string;
  if (through) {
    line = `${prefix} ${d} THROUGH`;
  } else {
    const z = finite(depth);
    if (z === null || z <= 0) return null;
    line = `${prefix} ${d} ${z}`;
  }
  if (
    counterbore !== undefined && counterbore !== null
    && countersink !== undefined && countersink !== null
  ) return null;
  let suffix = '';
  if (counterbore !== undefined && counterbore !== null) {
    const cboreDiameter = finite(counterbore.diameter);
    const cboreDepth = finite(counterbore.depth);
    if (cboreDiameter === null || cboreDiameter <= 0) return null;
    if (cboreDepth === null || cboreDepth <= 0) return null;
    suffix = ` CBORE ${cboreDiameter} ${cboreDepth}`;
  } else if (countersink !== undefined && countersink !== null) {
    const sinkDiameter = finite(countersink.diameter);
    const sinkAngle = finite(countersink.angle);
    if (sinkDiameter === null || sinkDiameter <= 0) return null;
    if (sinkAngle === null || sinkAngle <= 0 || sinkAngle >= 180) return null;
    suffix = ` CSINK ${sinkDiameter} ${sinkAngle}`;
  }
  if (thread !== undefined && thread !== null && String(thread).trim() !== '') {
    const nominal = finite(thread);
    if (nominal === null || nominal <= 0 || nominal <= d) return null;
    suffix += ` THREAD ${nominal}`;
  }
  return `${line}${suffix}`;
}
