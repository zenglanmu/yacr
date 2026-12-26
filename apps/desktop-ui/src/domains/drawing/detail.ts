// The `DETAILVIEW` write line used by the panel and its tests.
export function detailViewCommand(
  cx: string | number,
  cy: string | number,
  radius: string | number,
): string | null {
  const center = [cx, cy].map(value => (typeof value === 'number' ? value : Number(value)));
  const r = typeof radius === 'number' ? radius : Number(radius);
  if (center.some(value => !Number.isFinite(value))) return null;
  if (!Number.isFinite(r) || r <= 0) return null;
  return `DETAILVIEW ${center[0]} ${center[1]} ${r}`;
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
): string | null {
  const minX = modelNumber(x1);
  const minY = modelNumber(y1);
  const maxX = modelNumber(x2);
  const maxY = modelNumber(y2);
  if (minX === null || minY === null || maxX === null || maxY === null) return null;
  if (!(minX < maxX) || !(minY < maxY)) return null;
  return `DETAILVIEW RECT ${minX} ${minY} ${maxX} ${maxY}`;
}

// The polygonal `DETAILVIEW POLY x1 y1 x2 y2 …` write line: whitespace
// separates the model-coordinate tokens, every token must be a finite number,
// and at least three (x, y) vertices (six numbers, an even count) are required.
// Numbers print like the circle and rectangle lines (plain JS number formatting)
// and all whitespace collapses to single spaces.
export function detailPolyCommand(text: string): string | null {
  const tokens = text.split(/\s+/).filter(token => token !== '');
  if (tokens.length < 6 || tokens.length % 2 !== 0) return null;
  const numbers: number[] = [];
  for (const token of tokens) {
    const parsed = modelNumber(token);
    if (parsed === null) return null;
    numbers.push(parsed);
  }
  return `DETAILVIEW POLY ${numbers.join(' ')}`;
}
