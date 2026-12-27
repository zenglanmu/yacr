// The `SECTIONVIEW` write line used by the panel and its tests.
//
// The cut line is given in model coordinates and an optional hatch angle in
// degrees (`ANGLE <deg>`). The host owns the geometric checks (axis alignment,
// plane inside the body); the panel only rejects non-finite or degenerate
// input so a typo never reaches the command line. An omitted or blank angle
// keeps the host default (45°).
export function sectionViewCommand(
  x1: string | number,
  y1: string | number,
  x2: string | number,
  y2: string | number,
  angle?: string | number,
): string | null {
  const values = [x1, y1, x2, y2].map(value => (typeof value === 'number' ? value : Number(value)));
  if (values.some(value => !Number.isFinite(value))) return null;
  if (values[0] === values[2] && values[1] === values[3]) return null;
  let suffix = '';
  if (angle !== undefined && !(typeof angle === 'string' && angle.trim() === '')) {
    const degrees = typeof angle === 'number' ? angle : Number(angle);
    if (!Number.isFinite(degrees)) return null;
    suffix = ` ANGLE ${degrees}`;
  }
  return `SECTIONVIEW ${values.join(' ')}${suffix}`;
}
