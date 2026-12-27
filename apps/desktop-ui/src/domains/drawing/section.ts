// The `SECTIONVIEW` write line used by the panel and its tests.
//
// The cut line is given in model coordinates, an optional hatch angle in
// degrees (`ANGLE <deg>`) and an optional hatch spacing scale factor
// (`SCALE <factor>`). The host owns the geometric checks (axis alignment,
// plane inside the body); the panel only rejects non-finite or degenerate
// input so a typo never reaches the command line. An omitted or blank angle
// keeps the host default (45°); an omitted or blank scale keeps 1.0.
export const SECTION_HATCH_SCALE_MAX = 1000;

export function sectionViewCommand(
  x1: string | number,
  y1: string | number,
  x2: string | number,
  y2: string | number,
  angle?: string | number,
  scale?: string | number,
): string | null {
  const values = [x1, y1, x2, y2].map(value => (typeof value === 'number' ? value : Number(value)));
  if (values.some(value => !Number.isFinite(value))) return null;
  if (values[0] === values[2] && values[1] === values[3]) return null;
  let suffix = '';
  if (angle !== undefined && !(typeof angle === 'string' && angle.trim() === '')) {
    const degrees = typeof angle === 'number' ? angle : Number(angle);
    if (!Number.isFinite(degrees)) return null;
    suffix += ` ANGLE ${degrees}`;
  }
  if (scale !== undefined && !(typeof scale === 'string' && scale.trim() === '')) {
    const factor = typeof scale === 'number' ? scale : Number(scale);
    if (!(Number.isFinite(factor) && factor > 0 && factor <= SECTION_HATCH_SCALE_MAX)) return null;
    suffix += ` SCALE ${factor}`;
  }
  return `SECTIONVIEW ${values.join(' ')}${suffix}`;
}
