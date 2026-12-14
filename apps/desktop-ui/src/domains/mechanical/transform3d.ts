// The pure 3D mirror/rotate command lines used by the Transform3D panel.
//
// `MIRROR3D <X|Y|Z>` reflects the current selection across a world coordinate
// plane and keeps the original; `ROTATE3D <X|Y|Z> <degrees>` turns it about a
// world axis through the base point. The host owns the geometry and every
// selection/angle refusal; these builders only carry the typed line.

const AXES = ['X', 'Y', 'Z'];

function axisToken(axis: string): string | null {
  const token = axis.trim().toUpperCase();
  return AXES.includes(token) ? token : null;
}

/** `MIRROR3D <axis>`, or `null` when the axis is not one of X/Y/Z. */
export function mirror3dCommand(axis: string): string | null {
  const token = axisToken(axis);
  return token === null ? null : `MIRROR3D ${token}`;
}

/**
 * `ROTATE3D <axis> <degrees>`, or `null` when the axis is not X/Y/Z or the
 * angle is empty/non-finite.
 */
export function rotate3dCommand(axis: string, angle: string | number): string | null {
  const token = axisToken(axis);
  if (token === null) return null;
  if (typeof angle === 'string' && angle.trim() === '') return null;
  const degrees = typeof angle === 'number' ? angle : Number(angle);
  if (!Number.isFinite(degrees)) return null;
  return `ROTATE3D ${token} ${degrees}`;
}
