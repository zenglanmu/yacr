// The `SECTIONVIEW` write line used by the panel and its tests.
//
// The cut line is given in model coordinates, an optional hatch angle in
// degrees (`ANGLE <deg>`), an optional hatch spacing scale factor
// (`SCALE <factor>`) and an optional section view scale factor
// (`VIEWSCALE <factor>`). The host owns the geometric checks (axis alignment,
// plane inside the body); the panel only rejects non-finite or degenerate
// input so a typo never reaches the command line. An omitted or blank angle
// keeps the host default (45°); an omitted or blank scale keeps 1.0; an
// omitted or blank view scale keeps the automatic fit.
export const SECTION_HATCH_SCALE_MAX = 1000;
export const SECTION_VIEW_SCALE_MAX = 1000;

function scaledSuffix(
  suffix: string,
  keyword: 'SCALE' | 'VIEWSCALE',
  value: string | number | undefined,
  max: number,
): string | null {
  if (value === undefined || (typeof value === 'string' && value.trim() === '')) return suffix;
  const factor = typeof value === 'number' ? value : Number(value);
  if (!(Number.isFinite(factor) && factor > 0 && factor <= max)) return null;
  return `${suffix} ${keyword} ${factor}`;
}

export function sectionViewCommand(
  x1: string | number,
  y1: string | number,
  x2: string | number,
  y2: string | number,
  angle?: string | number,
  scale?: string | number,
  viewScale?: string | number,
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
  const hatchSuffix = scaledSuffix(suffix, 'SCALE', scale, SECTION_HATCH_SCALE_MAX);
  if (hatchSuffix === null) return null;
  const viewSuffix = scaledSuffix(hatchSuffix, 'VIEWSCALE', viewScale, SECTION_VIEW_SCALE_MAX);
  if (viewSuffix === null) return null;
  return `SECTIONVIEW ${values.join(' ')}${viewSuffix}`;
}
