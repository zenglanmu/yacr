// The documented default single-key table for the concept profile.
//
// Plain keys: Select = Spacebar, Paint Bucket = B, Eraser = E, Line = L,
// Rectangle = R, Circle = C, 2 Point Arc = A, Move = M, Push/Pull = P,
// Rotate = Q, Scale = S, Offset = F, Tape Measure = T, Orbit = O, Pan = H,
// Zoom In = Z, Zoom Extents = Shift+Z and Make Component = G. Other
// documented defaults (Lasso Select Shift+Space, Image Igloo I, Back Edges K,
// Search Shift+S) have no real command in this build, so they stay unbound
// instead of becoming dead keys.
//
// The tables are pure data: the shortcut store overlays the user's custom
// bindings on top of them, and `shortcuts.ts` exposes the resolution entry
// point. `CONCEPT_SHORTCUTS` keeps its historical lowercase-key shape because
// existing readers and tests pin that exact object.

/** The command a plain key means (lowercase key → command). */
export const CONCEPT_SHORTCUTS: Readonly<Record<string, string>> = Object.freeze({
  e: 'ERASE',
  l: 'LINE',
  r: 'RECTANG',
  c: 'CIRCLE',
  a: 'ARC2POINT',
  m: 'MOVE',
  p: 'PRESSPULL',
  q: 'ROTATE',
  s: 'SCALE',
  f: 'OFFSET',
  t: 'DIST',
  o: 'ORBIT',
  h: 'PAN',
  z: 'ZOOMIN',
  b: 'MATERIALS',
  g: 'BLOCK',
});

/** The command a Shift+letter chord means (lowercase letter → command). */
export const CONCEPT_SHIFTED_SHORTCUTS: Readonly<Record<string, string>> = Object.freeze({
  z: 'FIT',
});

/**
 * Every default binding keyed by its canonical shortcut key: plain letters are
 * lowercase (`"e"`), shifted letters are `"Shift+Z"`.
 */
export const CONCEPT_DEFAULT_SHORTCUTS: Readonly<Record<string, string>> = Object.freeze({
  ...Object.fromEntries(
    Object.entries(CONCEPT_SHORTCUTS).map(([letter, command]) => [letter, command]),
  ),
  ...Object.fromEntries(
    Object.entries(CONCEPT_SHIFTED_SHORTCUTS).map(([letter, command]) => [
      `Shift+${letter.toUpperCase()}`,
      command,
    ]),
  ),
});

const DEFAULT_KEY_BY_COMMAND: Readonly<Record<string, string>> = Object.freeze(
  Object.fromEntries(
    Object.entries(CONCEPT_DEFAULT_SHORTCUTS).map(([key, command]) => [command, key]),
  ),
);

/** The default key for a command, or `null` when it has no default binding. */
export function defaultKeyForCommand(command: unknown): string | null {
  if (typeof command !== 'string') return null;
  return DEFAULT_KEY_BY_COMMAND[command] ?? null;
}

/** The command a canonical key triggers by default, or `null`. */
export function defaultCommandForKey(key: unknown): string | null {
  if (typeof key !== 'string') return null;
  return CONCEPT_DEFAULT_SHORTCUTS[key] ?? null;
}
