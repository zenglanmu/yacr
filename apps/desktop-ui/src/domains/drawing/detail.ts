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
