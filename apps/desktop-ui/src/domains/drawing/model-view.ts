// The model-document view family: typed command spellings for `VIEWBASE`,
// `VIEWPROJ`, `VIEWDETAIL` and `VIEWSECTION`, plus the payload-free
// `VIEWUPDATE`.
//
// The builders are a syntax layer only: they canonicalise the nine view
// directions, finite numbers and the optional `SCALE`/`ANGLE`/`HIDDEN` tokens
// (in the host's canonical order). The selection, active-sheet, layout,
// parent-view, exact-body, letter and budget refusals stay on the host, and a
// refused or unchanged request never becomes an invented success here.
import type { IconName } from '../../icons.tsx';

/** The nine `VIEWBASE`/`VIEWPROJ` direction tokens, in `DRAWVIEW` order. */
export const MODEL_VIEW_DIRECTIONS = [
  'FRONT', 'BACK', 'LEFT', 'RIGHT', 'TOP', 'BOTTOM', 'ISO', 'DIMETRIC', 'TRIMETRIC',
] as const;

export type ModelViewDirection = (typeof MODEL_VIEW_DIRECTIONS)[number];

/** One direction option of the Model Views panel (direction + catalog key). */
export interface ModelViewDirectionOption {
  readonly direction: ModelViewDirection;
  readonly labelKey: string;
  readonly icon: IconName;
}

/** The nine direction rows with the existing standard-view labels. */
export const MODEL_VIEW_DIRECTION_OPTIONS: readonly ModelViewDirectionOption[] = Object.freeze([
  { direction: 'FRONT', labelKey: 'view.standard.front', icon: 'viewFront' },
  { direction: 'BACK', labelKey: 'view.standard.back', icon: 'viewBack' },
  { direction: 'LEFT', labelKey: 'view.standard.left', icon: 'viewLeft' },
  { direction: 'RIGHT', labelKey: 'view.standard.right', icon: 'viewRight' },
  { direction: 'TOP', labelKey: 'view.standard.top', icon: 'viewTop' },
  { direction: 'BOTTOM', labelKey: 'view.standard.bottom', icon: 'viewBottom' },
  { direction: 'ISO', labelKey: 'view.standard.isometric', icon: 'viewIsometric' },
  { direction: 'DIMETRIC', labelKey: 'view.standard.dimetric', icon: 'viewIsometric' },
  { direction: 'TRIMETRIC', labelKey: 'view.standard.trimetric', icon: 'viewIsometric' },
]);

/** The `SCALE` bound shared with the host (`(0, 1000]`, blank = default 1). */
export const MODEL_VIEW_SCALE_MAX = 1000;

/** The `VIEWDETAIL` radius bound shared with the host (`(0, 10000]`). */
export const MODEL_VIEW_DETAIL_RADIUS_MAX = 10000;

/** The payload-free rebuild command. */
export const MODEL_VIEW_UPDATE_COMMAND = 'VIEWUPDATE';

function finiteNumber(text: string | undefined): number | null {
  if (typeof text !== 'string') return null;
  const trimmed = text.trim();
  if (trimmed === '') return null;
  const value = Number(trimmed);
  return Number.isFinite(value) ? value : null;
}

function directionToken(direction: string): ModelViewDirection | null {
  const normalized = direction.trim().toUpperCase();
  return (MODEL_VIEW_DIRECTIONS as readonly string[]).includes(normalized)
    ? normalized as ModelViewDirection
    : null;
}

/**
 * The optional ` SCALE <factor>` token, `undefined` for a blank field or
 * `null` for an invalid one (non-numeric, non-finite, ≤0 or >1000).
 */
function optionalScale(scaleText: string): string | null | undefined {
  const trimmed = scaleText.trim();
  if (trimmed === '') return undefined;
  const value = Number(trimmed);
  if (!Number.isFinite(value) || value <= 0 || value > MODEL_VIEW_SCALE_MAX) return null;
  return ` SCALE ${String(value)}`;
}

/** Append the canonical `SCALE` then `HIDDEN` tokens; `null` on bad scale. */
function withOptions(base: string, scaleText: string, hidden: boolean): string | null {
  const scale = optionalScale(scaleText);
  if (scale === null) return null;
  return `${base}${scale ?? ''}${hidden ? ' HIDDEN' : ''}`;
}

/**
 * `VIEWBASE <DIRECTION> [SCALE <factor>] [HIDDEN]`.
 *
 * Returns `null` for an unknown direction or invalid scale text; the host
 * still decides whether the selection, sheet and layout allow the base view.
 */
export function modelViewBaseCommand(
  direction: string,
  scaleText = '',
  hidden = false,
): string | null {
  const token = directionToken(direction);
  if (token === null) return null;
  return withOptions(`VIEWBASE ${token}`, scaleText, hidden);
}

/**
 * `VIEWPROJ <DIRECTION> [SCALE <factor>] [HIDDEN]`.
 *
 * Returns `null` for an unknown direction or invalid scale text; the parent
 * view (selection or the sheet's only recorded view) stays a host decision.
 */
export function modelViewProjCommand(
  direction: string,
  scaleText = '',
  hidden = false,
): string | null {
  const token = directionToken(direction);
  if (token === null) return null;
  return withOptions(`VIEWPROJ ${token}`, scaleText, hidden);
}

/**
 * `VIEWDETAIL <x> <y> <radius> [SCALE <factor>] [HIDDEN]`.
 *
 * `x`/`y` are finite numbers in the parent view's projected plane; the radius
 * must be finite and inside `(0, 10000]`. The parent view, disc clipping,
 * letter and budget stay on the host.
 */
export function modelViewDetailCommand(
  xText: string,
  yText: string,
  radiusText: string,
  scaleText = '',
  hidden = false,
): string | null {
  const x = finiteNumber(xText);
  const y = finiteNumber(yText);
  const radius = finiteNumber(radiusText);
  if (x === null || y === null || radius === null) return null;
  if (!(radius > 0 && radius <= MODEL_VIEW_DETAIL_RADIUS_MAX)) return null;
  return withOptions(
    `VIEWDETAIL ${String(x)} ${String(y)} ${String(radius)}`,
    scaleText,
    hidden,
  );
}

/**
 * `VIEWSECTION <x1> <y1> <x2> <y2> [ANGLE <deg>] [SCALE <factor>] [HIDDEN]`.
 *
 * The four coordinates must be finite and the two endpoints distinct; a blank
 * angle adds no `ANGLE` token and a typed angle must be finite (the host
 * normalises it to `[0, 360)`). The parent view, clipping, letter and budget
 * stay on the host.
 */
export function modelViewSectionCommand(
  x1Text: string,
  y1Text: string,
  x2Text: string,
  y2Text: string,
  angleText = '',
  scaleText = '',
  hidden = false,
): string | null {
  const x1 = finiteNumber(x1Text);
  const y1 = finiteNumber(y1Text);
  const x2 = finiteNumber(x2Text);
  const y2 = finiteNumber(y2Text);
  if (x1 === null || y1 === null || x2 === null || y2 === null) return null;
  if (x1 === x2 && y1 === y2) return null;
  let angle = '';
  const angleTrimmed = angleText.trim();
  if (angleTrimmed !== '') {
    const value = Number(angleTrimmed);
    if (!Number.isFinite(value)) return null;
    angle = ` ANGLE ${String(value)}`;
  }
  return withOptions(
    `VIEWSECTION ${String(x1)} ${String(y1)} ${String(x2)} ${String(y2)}${angle}`,
    scaleText,
    hidden,
  );
}
