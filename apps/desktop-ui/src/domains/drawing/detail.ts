/** Largest accepted `DETAILVIEW ... SCALE <factor>`. */
export const DETAIL_SCALE_MAX = 1000;

/**
 * The optional scale suffix token: undefined, blank or whitespace means no
 * `SCALE` clause (the automatic fit); a finite factor in `(0, 1000]` prints
 * as a plain JS number; anything else is invalid (`null`).
 */
export function detailScale(value?: string | number): string | null {
  if (value === undefined) return '';
  if (typeof value === 'string') {
    const trimmed = value.trim();
    if (trimmed === '') return '';
    const parsed = Number(trimmed);
    if (!Number.isFinite(parsed) || parsed <= 0 || parsed > DETAIL_SCALE_MAX) return null;
    return String(parsed);
  }
  if (!Number.isFinite(value) || value <= 0 || value > DETAIL_SCALE_MAX) return null;
  return String(value);
}

// The `DETAILVIEW` write line used by the panel and its tests.
export function detailViewCommand(
  cx: string | number,
  cy: string | number,
  radius: string | number,
  scale?: string | number,
): string | null {
  const center = [cx, cy].map(value => (typeof value === 'number' ? value : Number(value)));
  const r = typeof radius === 'number' ? radius : Number(radius);
  if (center.some(value => !Number.isFinite(value))) return null;
  if (!Number.isFinite(r) || r <= 0) return null;
  const suffix = detailScale(scale);
  if (suffix === null) return null;
  return `DETAILVIEW ${center[0]} ${center[1]} ${r}${suffix === '' ? '' : ` SCALE ${suffix}`}`;
}

/** A finite model coordinate from a typed field; blank or non-numeric is unusable. */
function modelNumber(value: string | number): number | null {
  if (typeof value === 'number') return Number.isFinite(value) ? value : null;
  const trimmed = value.trim();
  if (trimmed === '') return null;
  const parsed = Number(trimmed);
  return Number.isFinite(parsed) ? parsed : null;
}

// The axis-aligned `DETAILVIEW RECT x1 y1 x2 y2` write line: both spans must
// increase. Numbers print like the circle line (plain JS number formatting).
export function detailRectCommand(
  x1: string | number,
  y1: string | number,
  x2: string | number,
  y2: string | number,
  scale?: string | number,
): string | null {
  const minX = modelNumber(x1);
  const minY = modelNumber(y1);
  const maxX = modelNumber(x2);
  const maxY = modelNumber(y2);
  if (minX === null || minY === null || maxX === null || maxY === null) return null;
  if (!(minX < maxX) || !(minY < maxY)) return null;
  const suffix = detailScale(scale);
  if (suffix === null) return null;
  return `DETAILVIEW RECT ${minX} ${minY} ${maxX} ${maxY}${suffix === '' ? '' : ` SCALE ${suffix}`}`;
}

// The polygonal `DETAILVIEW POLY x1 y1 x2 y2 …` write line: whitespace
// separates the model-coordinate tokens, every token must be a finite number,
// and at least three (x, y) vertices (six numbers, an even count) are required.
// Numbers print like the circle and rectangle lines (plain JS number formatting)
// and all whitespace collapses to single spaces.
export function detailPolyCommand(text: string, scale?: string | number): string | null {
  const tokens = text.split(/\s+/).filter(token => token !== '');
  if (tokens.length < 6 || tokens.length % 2 !== 0) return null;
  const numbers: number[] = [];
  for (const token of tokens) {
    const parsed = modelNumber(token);
    if (parsed === null) return null;
    numbers.push(parsed);
  }
  const suffix = detailScale(scale);
  if (suffix === null) return null;
  return `DETAILVIEW POLY ${numbers.join(' ')}${suffix === '' ? '' : ` SCALE ${suffix}`}`;
}

// The elliptical `DETAILVIEW ELLIPSE cx cy rx ry [angle-deg]` write line: a
// finite center and positive semi-axes, an optional finite rotation angle in
// degrees (undefined or blank prints no angle, the host's default 0) and the
// shared SCALE suffix. Numbers print like the other boundary lines (plain JS
// number formatting).
export function detailEllipseCommand(
  cx: string | number,
  cy: string | number,
  rx: string | number,
  ry: string | number,
  angle?: string | number,
  scale?: string | number,
): string | null {
  const centerX = modelNumber(cx);
  const centerY = modelNumber(cy);
  const radiusX = modelNumber(rx);
  const radiusY = modelNumber(ry);
  if (centerX === null || centerY === null || radiusX === null || radiusY === null) return null;
  if (!(radiusX > 0) || !(radiusY > 0)) return null;
  let rotation = '';
  if (angle !== undefined) {
    if (typeof angle === 'string' && angle.trim() === '') {
      rotation = '';
    } else {
      const parsed = modelNumber(angle);
      if (parsed === null) return null;
      rotation = ` ${parsed}`;
    }
  }
  const suffix = detailScale(scale);
  if (suffix === null) return null;
  return `DETAILVIEW ELLIPSE ${centerX} ${centerY} ${radiusX} ${radiusY}${rotation}${suffix === '' ? '' : ` SCALE ${suffix}`}`;
}
