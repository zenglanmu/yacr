// Pure input validation and command construction for the Shadows, Fog and
// Soften Edges panels.
//
// The panel components own only local draft text; every write is one of the
// existing typed command lines (`SHADOWS ...` / `FOG ...` / `SOFTENEDGES ...`).
// Keeping the ranges and the line builders here lets the panels disable a
// meaningless click without duplicating the host grammar, and lets Node tests
// exercise the exact strings without a DOM.

/** Azimuth accepted by `SHADOWS SUN` is `[0, 360)`; the slider stops at 359. */
export const SHADOWS_AZIMUTH_RANGE = Object.freeze({ min: 0, max: 359.9 });
/** Elevation accepted by `SHADOWS SUN` is `[0, 90]`. */
export const SHADOWS_ELEVATION_RANGE = Object.freeze({ min: 0, max: 90 });
/** The sun sliders are whole degrees; the numeric fields accept decimals. */
export const SHADOWS_SLIDER_MAX_AZIMUTH = 359;
/** Soften angle accepted by `SOFTENEDGES` is `[0, 180]`. */
export const SOFTEN_ANGLE_RANGE = Object.freeze({ min: 0, max: 180 });

/** Read one trimmed finite number from a panel field, or `null`. */
export function parsePanelNumber(text: string): number | null {
  const trimmed = text.trim();
  if (trimmed === '') return null;
  const value = Number(trimmed);
  return Number.isFinite(value) ? value : null;
}

/** `SHADOWS ON|OFF`. */
export function shadowsToggleCommand(enabled: boolean): string {
  return `SHADOWS ${enabled ? 'ON' : 'OFF'}`;
}

/** `SHADOWS CAST ON|OFF` (the persisted cast request). */
export function shadowsCastCommand(enabled: boolean): string {
  return `SHADOWS CAST ${enabled ? 'ON' : 'OFF'}`;
}

/** The validated sun angles, or `null` when either field is out of range. */
export function shadowsSunValues(
  azimuthText: string,
  elevationText: string,
): { readonly azimuth: number; readonly elevation: number } | null {
  const azimuth = parsePanelNumber(azimuthText);
  const elevation = parsePanelNumber(elevationText);
  if (azimuth === null || elevation === null) return null;
  if (azimuth < SHADOWS_AZIMUTH_RANGE.min || azimuth >= 360) return null;
  if (elevation < SHADOWS_ELEVATION_RANGE.min || elevation > SHADOWS_ELEVATION_RANGE.max) return null;
  return { azimuth, elevation };
}

/** `SHADOWS SUN <azimuth> <elevation>`, or `null` for an invalid form. */
export function shadowsSunCommand(azimuthText: string, elevationText: string): string | null {
  const values = shadowsSunValues(azimuthText, elevationText);
  if (values === null) return null;
  return `SHADOWS SUN ${values.azimuth} ${values.elevation}`;
}

/** `FOG ON|OFF`. */
export function fogToggleCommand(enabled: boolean): string {
  return `FOG ${enabled ? 'ON' : 'OFF'}`;
}

/** The validated fog band, or `null` when `0 <= start < end` does not hold. */
export function fogRangeValues(
  startText: string,
  endText: string,
): { readonly start: number; readonly end: number } | null {
  const start = parsePanelNumber(startText);
  const end = parsePanelNumber(endText);
  if (start === null || end === null) return null;
  if (start < 0) return null;
  if (end <= start) return null;
  return { start, end };
}

/** `FOG RANGE <start> <end>`, or `null` for an invalid band. */
export function fogRangeCommand(startText: string, endText: string): string | null {
  const values = fogRangeValues(startText, endText);
  if (values === null) return null;
  return `FOG RANGE ${values.start} ${values.end}`;
}

/** The `#rrggbb` value a colour input shows for the record's sRGB bytes. */
export function fogColorHex(color: readonly number[]): string {
  const bytes = [0, 1, 2].map(index => Math.min(255, Math.max(0, Math.round(color[index] ?? 0))));
  return `#${bytes.map(value => value.toString(16).padStart(2, '0')).join('')}`;
}

/** `FOG COLOR <r> <g> <b>` from a `#rrggbb` colour input value, or `null`. */
export function fogColorCommand(hex: string): string | null {
  if (!/^#[0-9a-fA-F]{6}$/.test(hex)) return null;
  const channels = [1, 3, 5].map(index => Number.parseInt(hex.slice(index, index + 2), 16));
  if (!channels.every(channel => Number.isInteger(channel) && channel >= 0 && channel <= 255)) {
    return null;
  }
  return `FOG COLOR ${channels.join(' ')}`;
}

/** The validated soften angle, or `null` when it is not a number in `[0, 180]`. */
export function softenAngleValue(angleText: string): number | null {
  const angle = parsePanelNumber(angleText);
  if (angle === null) return null;
  if (angle < SOFTEN_ANGLE_RANGE.min || angle > SOFTEN_ANGLE_RANGE.max) return null;
  return angle;
}

/** `SOFTENEDGES <angle>`, or `null` for an invalid angle. */
export function softenEdgesCommand(angleText: string): string | null {
  const angle = softenAngleValue(angleText);
  if (angle === null) return null;
  return `SOFTENEDGES ${angle}`;
}
