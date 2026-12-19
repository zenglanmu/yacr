// Typed input while a draw tool owns the command line.
//
// AutoCAD reads a coordinate, a bare distance/radius and a tool option at the
// active prompt. The chrome keeps that routing pure: this module decides what a
// typed line means from the host's real tool key and captured-point count, and
// the command funnel performs exactly that request. No capture state is mirrored
// here.
import type { CadStatus } from '../cad/cad-status.ts';

/** One typed tool input the shell can send on its dedicated lane. */
export type ToolInput =
  | { readonly kind: 'point'; readonly x: number; readonly y: number; readonly z: number; readonly relative: boolean }
  | { readonly kind: 'option'; readonly option: 'close' | 'undo' }
  | { readonly kind: 'value'; readonly number: number }
  | { readonly kind: 'method'; readonly command: 'CIRCLE TTR' };

const DECIMAL = String.raw`[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?`;
const COORDINATE = new RegExp(`^\\s*([#@])?\\s*(${DECIMAL})\\s*,\\s*(${DECIMAL})(?:\\s*,\\s*(${DECIMAL}))?\\s*$`);
const SCALAR = new RegExp(`^\\s*(${DECIMAL})\\s*$`);

function toolOf(status: Partial<CadStatus> | null | undefined) {
  const tool = status?.tool;
  if (tool == null || typeof tool.key !== 'string' || tool.key === '') return null;
  const points = Number.isSafeInteger(tool.points) && (tool.points as number) >= 0 ? tool.points as number : 0;
  return { key: tool.key, points };
}

/**
 * What one typed line means at the active tool prompt, or `null` when the line
 * is not tool input and must go through ordinary command admission.
 *
 * * `#x,y[,z]` is absolute, `@x,y[,z]` is relative.
 * * A bare coordinate is absolute before the first point and relative after it
 *   (the dynamic-input convention). This keeps the first picked point exact and
 *   makes a following `2,1` an offset.
 * * `C`/`Close` and `U`/`Undo` are LINE's next-point options, only while a LINE
 *   capture is live.
 * * `U`/`Undo` is also HATCH's *Pick points* undo — the official `-HATCH`
 *   prompt's `Undo` keyword (`Pick internal point or [Select objects/Undo/
 *   settings]`) — so it removes the last picked internal point on the same
 *   tool-option lane. No new command is invented for it.
 * * A bare positive number at CIRCLE's radius prompt is the typed radius.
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
  const coordinate = COORDINATE.exec(line);
  if (coordinate) {
    const [, marker, xText, yText, zText] = coordinate;
    const x = Number(xText);
    const y = Number(yText);
    const z = zText === undefined ? 0 : Number(zText);
    if (![x, y, z].every(Number.isFinite)) return null;
    const relative = marker === '@' || (marker === undefined && tool.points >= 1);
    return { kind: 'point', x, y, z, relative };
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
  }
  return null;
}
