// Typed input while a draw tool owns the command line.
//
// AutoCAD reads a coordinate, a bare distance/radius and a tool option at the
// active prompt. The chrome keeps that routing pure: this module decides what a
// typed line means from the host's real tool key, captured-point count and the
// additive `dynamicInput` projection, and the command funnel performs exactly that
// request. No capture state is mirrored here.
//
// The vocabulary is the documented one:
//
// | form | example | meaning |
// |---|---|---|
// | `#x,y[,z]` | `#3.5,5,-1` | absolute |
// | `@x,y[,z]` | `@3.5,5` | relative to the last point |
// | `*x,y[,z]` | `*3.5,5` | absolute in the **WCS** |
// | `d<a` | `3.5<45`, `-1.25<60` | relative polar (`@d<a` is the explicit form) |
// | `x,y` | `2,1` | absolute before the first point, relative after it |
// | bare `d` | `25` | direct distance (point prompt with a base) or CIRCLE radius |
//
// The `#`/`@` markers are the documented per-entry overrides of the coordinate
// default, and `*` is the WCS form. The typed lane carries **no** UCS flag, so
// this build resolves `*` as an absolute coordinate in the active UCS: on the
// world UCS (the default) it is exactly the documented WCS meaning, and under a
// rotated/translated UCS the two differ. That difference is a known P0 boundary,
// not a silent redefinition — the host still applies the one absolute path.
import type { CadStatus } from '../cad/cad-status.ts';
import { statusDynPiCoords } from '../cad/dynamic-input.ts';
import { DYN_DECIMAL_SOURCE as DECIMAL } from '../cad/dyn-field.ts';

/**
 * Every keyword the active tool prompt accepts on the option lane: LINE's
 * Close/Undo, HATCH pick-points Undo, and SLICE's cutting-plane options
 * (`3points`/`XY`/`YZ`/`ZX`/`Zaxis`/`View`/`Object`/`Surface`). Whether the
 * live capture accepts a keyword at this step is the host's answer.
 */
export type ToolInputOption =
  | 'close'
  | 'undo'
  | '3points'
  | 'xy'
  | 'yz'
  | 'zx'
  | 'zaxis'
  | 'view'
  | 'object'
  | 'surface';

/** One typed tool input the shell can send on its dedicated lane. */
export type ToolInput =
  | { readonly kind: 'point'; readonly x: number; readonly y: number; readonly z: number; readonly relative: boolean }
  | { readonly kind: 'option'; readonly option: ToolInputOption }
  | { readonly kind: 'value'; readonly number: number }
  | { readonly kind: 'method'; readonly command: 'CIRCLE TTR' };

const POLAR = new RegExp(`^\\s*([#@*])?\\s*(${DECIMAL})\\s*<\\s*(${DECIMAL})\\s*$`);

/**
 * Normalise a computed component: `Math.cos`/`Math.sin` can produce `-0`
 * (`-1<0` gives `y = -0`), which is numerically zero but serialises as `-0`. The
 * value is unchanged; only the spelling is.
 */
function component(value: number): number {
  return value === 0 ? 0 : value;
}
const COORDINATE = new RegExp(`^\\s*([#@*])?\\s*(${DECIMAL})\\s*,\\s*(${DECIMAL})(?:\\s*,\\s*(${DECIMAL}))?\\s*$`);
const SCALAR = new RegExp(`^\\s*(${DECIMAL})\\s*$`);

function toolOf(status: Partial<CadStatus> | null | undefined) {
  const tool = status?.tool;
  if (tool == null || typeof tool.key !== 'string' || tool.key === '') return null;
  const points = Number.isSafeInteger(tool.points) && (tool.points as number) >= 0 ? tool.points as number : 0;
  return { key: tool.key, points };
}

/**
 * Whether the host projects a live **direct distance** prompt: a free-point field
 * with a base point to measure from.
 *
 * The projection is the authority — a bare number at a first point (no base) or at
 * an entity pick is not a length, and the chrome must not guess one from
 * `tool.points`. Without the additive block (an older host) no direct distance is
 * offered at all, rather than a length whose direction the host would have to
 * invent.
 */
function directDistancePrompt(status: Partial<CadStatus> | null | undefined): boolean {
  // `DYNPICOORDS 1` (absolute coordinates) disables direct distance entry: a
  // bare number can no longer be interpreted as an offset from the base point.
  if (statusDynPiCoords(status) === 1) return false;
  const block = status?.dynamicInput;
  if (block == null || block.pickOnly === true) return false;
  if (block.base == null) return false;
  // Pointer input projects `[x, y]`; dimensional input projects
  // `[distance, angle]` for the same free point. Both accept a bare direct
  // distance, so the gate must not reject the dimensional pair. The distance-only
  // CIRCLE radius prompt is handled on its own lane before this check.
  if (block.fields.includes('x')) return true;
  return block.fields.includes('distance') && block.fields.includes('angle');
}

/**
 * What one typed line means at the active tool prompt, or `null` when the line
 * is not tool input and must go through ordinary command admission.
 *
 * * `#x,y[,z]` is absolute, `@x,y[,z]` is relative and `*x,y[,z]` is the WCS
 *   absolute form (resolved in the active UCS, see the module note).
 * * A bare coordinate is absolute before the first point and relative after it
 *   while `DYNPICOORDS` is `0` (the default); `DYNPICOORDS 1` makes the bare
 *   coordinate after the first point absolute as well. Explicit `@`/`#`/`*`
 *   still override the default. This keeps the first picked point exact and
 *   makes a following `2,1` an offset in the default mode.
 * * `d<a` (and `@d<a`) is polar: the offset is `(d·cos a, d·sin a)` in the active
 *   UCS plane, submitted on the same relative-point lane, so the host still owns
 *   the UCS mapping. A **negative** distance is the documented opposite ray. The
 *   absolute prefixes are not an accepted polar form (`#d<a`/`*d<a` are refused),
 *   because the host has no absolute-polar lane to send them on.
 * * A bare positive number at a free-point prompt with a base is the direct
 *   distance while `DYNPICOORDS` is `0`; with absolute pointer coordinates
 *   (`DYNPICOORDS 1`) it is not a direct distance at all.
 * * `C`/`Close` and `U`/`Undo` are LINE's next-point options, only while a LINE
 *   capture is live.
 * * `U`/`Undo` is also HATCH's *Pick points* undo — the official `-HATCH`
 *   prompt's `Undo` keyword (`Pick internal point or [Select objects/Undo/
 *   settings]`) — so it removes the last picked internal point on the same
 *   tool-option lane. No new command is invented for it.
 * * A bare positive number at CIRCLE's radius prompt is the typed radius; at any
 *   other free-point prompt with a base it is the **direct distance**, applied by
 *   the host along the live cursor direction (`apply_typed_tool_value`).
 */
export function toolInputFor(
  status: Partial<CadStatus> | null | undefined,
  text: unknown,
): ToolInput | null {
  const tool = toolOf(status);
  if (tool === null || typeof text !== 'string') return null;
  const line = text.trim();
  if (line === '') return null;
  if (tool.key === 'draw.line') {
    if (/^(c|close)$/i.test(line)) return { kind: 'option', option: 'close' };
    if (/^(u|undo)$/i.test(line)) return { kind: 'option', option: 'undo' };
  }
  // HATCH's *Pick points* capture offers the same `Undo` keyword while internal
  // points are being picked: it drops the last one (the capture keeps every other
  // seed, and Enter applies whatever remains). The host owns the capture state
  // and refuses an empty capture by name, so nothing is mirrored here.
  if (tool.key === 'draw.hatchpick' && /^(u|undo)$/i.test(line)) {
    return { kind: 'option', option: 'undo' };
  }
  // SLICE's cutting-plane prompt accepts the official plane options as typed
  // keywords. The host owns whether the option is valid at this step: a choice
  // after the first plane point/pick or a non-SLICE capture comes back as the
  // named `slice.option` refusal instead of being reinterpreted here.
  if (tool.key === 'draw.slice') {
    // A bare `3` is the official `3points` alias only before the first plane
    // point; after a point it must stay ordinary numeric input (direct
    // distance), so the keyword spelling is required there.
    if (
      /^(3p|3points)$/i.test(line)
      || (tool.points === 0 && /^3$/.test(line))
    ) return { kind: 'option', option: '3points' };
    if (/^xy$/i.test(line)) return { kind: 'option', option: 'xy' };
    if (/^yz$/i.test(line)) return { kind: 'option', option: 'yz' };
    if (/^zx$/i.test(line)) return { kind: 'option', option: 'zx' };
    if (/^(z|zaxis)$/i.test(line)) return { kind: 'option', option: 'zaxis' };
    if (/^(v|view)$/i.test(line)) return { kind: 'option', option: 'view' };
    if (/^(o|object)$/i.test(line)) return { kind: 'option', option: 'object' };
    if (/^(s|surface)$/i.test(line)) return { kind: 'option', option: 'surface' };
  }
  const coordinate = COORDINATE.exec(line);
  if (coordinate) {
    const [, marker, xText, yText, zText] = coordinate;
    const x = Number(xText);
    const y = Number(yText);
    const z = zText === undefined ? 0 : Number(zText);
    if (![x, y, z].every(Number.isFinite)) return null;
    // A bare coordinate follows `DYNPICOORDS` after the first point: `0`
    // relative (the default), `1` absolute. The explicit `@`/`#`/`*` prefixes
    // keep overriding that default, and the setting applies only to the second
    // or next point (the first point is always absolute).
    const relative = marker === '@'
      || (marker === undefined && tool.points >= 1 && statusDynPiCoords(status) === 0);
    return { kind: 'point', x, y, z, relative };
  }
  const polar = POLAR.exec(line);
  if (polar) {
    const [, marker, distanceText, angleText] = polar;
    // Absolute polar is not a form this build's point lane can carry.
    if (marker === '#' || marker === '*') return null;
    const distance = Number(distanceText);
    const angle = Number(angleText);
    if (!Number.isFinite(distance) || !Number.isFinite(angle)) return null;
    const radians = (angle * Math.PI) / 180;
    return {
      kind: 'point',
      x: component(distance * Math.cos(radians)),
      y: component(distance * Math.sin(radians)),
      z: 0,
      relative: true,
    };
  }
  if (tool.key === 'draw.circle' && /^(ttr|t)$/i.test(line)) {
    return { kind: 'method', command: 'CIRCLE TTR' };
  }
  if (tool.key === 'draw.circle' && tool.points >= 1) {
    const scalar = SCALAR.exec(line);
    if (scalar) {
      const number = Number(scalar[1]);
      if (Number.isFinite(number) && number > 0) {
        return { kind: 'value', number };
      }
    }
    return null;
  }
  if (directDistancePrompt(status)) {
    const scalar = SCALAR.exec(line);
    if (scalar) {
      const number = Number(scalar[1]);
      // A length is strictly positive: zero or negative names no distance, and the
      // host refuses it by name rather than committing a degenerate point.
      if (Number.isFinite(number) && number > 0) {
        return { kind: 'value', number };
      }
    }
  }
  return null;
}
