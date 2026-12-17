// Pure screen-space projection for the live UCS icon overlay.
//
// The camera basis comes from `cad_status.view` (`eye`/`target`/`up`). In host
// camera terms:
//
//   forward  = normalize(target - eye)
//   right    = normalize(cross(forward, up))
//   cameraUp = normalize(cross(right, forward))
//
// A world vector `v` projects to `[dot(v, right), -dot(v, cameraUp)]`: SVG x
// grows right, SVG y grows **down**. A missing or degenerate view falls back to
// world XY as the screen axes (X right, Y up) instead of fabricating a rotated
// camera. An axis nearly parallel to the view direction projects to almost zero
// length; that is exposed as `edgeOn` so the component draws a dot/square (the
// classic top-view Z marker) instead of a zero-length arrow.
import type { CadUcs, CadViewOrientation, WorldPoint } from './cad-status.ts';

/** The fixed SVG viewBox side (CSS px at the default size). */
export const UCS_ICON_SIZE = 72;
/** The icon origin in the SVG viewBox. */
export const UCS_ICON_CENTER: readonly [number, number] = Object.freeze([36, 36]);
/** Drawn axis shaft length in SVG units. */
export const UCS_ICON_AXIS_LENGTH = 18;
/** Label distance from the icon origin in SVG units. */
export const UCS_ICON_LABEL_RADIUS = 25;
/** Projected-length ratio below which an axis is drawn as edge-on. */
export const UCS_ICON_EDGE_ON_EPSILON = 0.02;

/** The three axis ids/labels the indicator renders. */
export type UcsAxisId = 'x' | 'y' | 'z';

/** The minimal axis source a projection needs. */
export interface UcsAxesSource {
  readonly xAxis?: WorldPoint;
  readonly yAxis?: WorldPoint;
  readonly zAxis?: WorldPoint;
}

/** One projected axis direction in SVG screen space. */
export interface UcsAxisDirection {
  readonly id: UcsAxisId;
  readonly label: 'X' | 'Y' | 'Z';
  /** Unit 2D screen direction, or `[0, 0]` when `edgeOn`. */
  readonly direction: readonly [number, number];
  /** Raw `[dot(v, right), -dot(v, cameraUp)]` projection. */
  readonly projected: readonly [number, number];
  /** Length of `projected` (the projected foreshortening factor for a unit axis). */
  readonly length: number;
  /** Whether the axis points nearly along the view direction. */
  readonly edgeOn: boolean;
}

/** One deterministic label placement in the SVG viewBox. */
export interface UcsLabelLine {
  readonly id: UcsAxisId;
  readonly text: 'X' | 'Y' | 'Z';
  readonly x: number;
  readonly y: number;
}

/** The projected icon geometry: three axes and their label positions. */
export interface UcsIconProjection {
  readonly axes: readonly [UcsAxisDirection, UcsAxisDirection, UcsAxisDirection];
  readonly labels: readonly [UcsLabelLine, UcsLabelLine, UcsLabelLine];
  readonly center: readonly [number, number];
  /** True when the view was absent/degenerate and XY world axes were used. */
  readonly fallback: boolean;
}

type Vec3 = WorldPoint;

const WORLD_X: Vec3 = [1, 0, 0];
const WORLD_Y: Vec3 = [0, 1, 0];
const WORLD_Z: Vec3 = [0, 0, 1];

function finitePoint(value: unknown): value is Vec3 {
  return Array.isArray(value)
    && value.length === 3
    && value.every((component: unknown) => typeof component === 'number' && Number.isFinite(component));
}

function clean(value: number): number {
  return value === 0 ? 0 : value;
}

function subtract(a: Vec3, b: Vec3): Vec3 {
  return [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
}

function cross(a: Vec3, b: Vec3): Vec3 {
  return [
    a[1] * b[2] - a[2] * b[1],
    a[2] * b[0] - a[0] * b[2],
    a[0] * b[1] - a[1] * b[0],
  ];
}

function dot(a: Vec3, b: Vec3): number {
  return a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
}

function normalize(v: Vec3): Vec3 | null {
  const length = Math.hypot(v[0], v[1], v[2]);
  if (!Number.isFinite(length) || length < 1e-9) return null;
  return [clean(v[0] / length), clean(v[1] / length), clean(v[2] / length)];
}

interface ScreenBasis {
  readonly right: Vec3;
  readonly cameraUp: Vec3;
  readonly fallback: boolean;
}

/** The fallback screen basis: world X right, world Y up (SVG y is -Y). */
const FALLBACK_BASIS: ScreenBasis = Object.freeze({
  right: WORLD_X,
  cameraUp: WORLD_Y,
  fallback: true,
});

/** Resolve the camera's screen basis, or the XY fallback when unusable. */
function screenBasis(view: CadViewOrientation | null | undefined): ScreenBasis {
  if (!view) return FALLBACK_BASIS;
  const { eye, target, up } = view;
  if (![eye, target, up].every(finitePoint)) return FALLBACK_BASIS;
  const forward = normalize(subtract(target, eye));
  if (!forward) return FALLBACK_BASIS;
  let right = normalize(cross(forward, up));
  if (!right) {
    // `up` is parallel to the view direction: choose a non-collinear auxiliary
    // up so the basis stays finite instead of collapsing to zero.
    const auxiliary: Vec3 = Math.abs(forward[2]) < 0.9 ? WORLD_Z : WORLD_Y;
    right = normalize(cross(forward, auxiliary));
  }
  if (!right) return FALLBACK_BASIS;
  const cameraUp = normalize(cross(right, forward)) ?? WORLD_Y;
  return { right, cameraUp, fallback: false };
}

function isViewOrientationLike(value: unknown): value is CadViewOrientation {
  return Boolean(value) && typeof value === 'object' && !Array.isArray(value)
    && 'eye' in (value as Record<string, unknown>)
    && 'target' in (value as Record<string, unknown>)
    && 'up' in (value as Record<string, unknown>);
}

function projectAxis(
  id: UcsAxisId,
  label: 'X' | 'Y' | 'Z',
  input: unknown,
  fallback: Vec3,
  basis: ScreenBasis,
): UcsAxisDirection {
  const axis = finitePoint(input) ? input : fallback;
  const magnitude = Math.hypot(axis[0], axis[1], axis[2]);
  const px = clean(dot(axis, basis.right));
  const py = clean(-dot(axis, basis.cameraUp));
  const length = clean(Math.hypot(px, py));
  const ratio = magnitude > 0 ? length / magnitude : 0;
  const edgeOn = !(ratio >= UCS_ICON_EDGE_ON_EPSILON);
  const direction: readonly [number, number] = edgeOn || length < 1e-12
    ? [0, 0]
    : [clean(px / length), clean(py / length)];
  return {
    id,
    label,
    direction,
    projected: [px, py],
    length,
    edgeOn,
  };
}

function labelFor(axis: UcsAxisDirection, center: readonly [number, number]): UcsLabelLine {
  const dx = axis.edgeOn ? Math.SQRT1_2 : axis.direction[0];
  const dy = axis.edgeOn ? Math.SQRT1_2 : axis.direction[1];
  return {
    id: axis.id,
    text: axis.label,
    x: clean(center[0] + dx * UCS_ICON_LABEL_RADIUS),
    y: clean(center[1] + dy * UCS_ICON_LABEL_RADIUS),
  };
}

/** Project the UCS axes and label lines into the fixed SVG viewBox. */
export function ucsIconGeometry(
  source: UcsAxesSource | CadViewOrientation | null | undefined,
  view?: CadViewOrientation | null,
): UcsIconProjection {
  // Convenience overload: `ucsIconGeometry(view)` projects the world axes from
  // that view. With two arguments the first is the UCS axes source.
  const viewOnly = view === undefined && isViewOrientationLike(source);
  const axesSource = viewOnly ? null : (source as UcsAxesSource | null | undefined);
  const orientation = viewOnly ? (source as CadViewOrientation) : view;
  const basis = screenBasis(orientation);
  const axes: [UcsAxisDirection, UcsAxisDirection, UcsAxisDirection] = [
    projectAxis('x', 'X', axesSource?.xAxis, WORLD_X, basis),
    projectAxis('y', 'Y', axesSource?.yAxis, WORLD_Y, basis),
    projectAxis('z', 'Z', axesSource?.zAxis, WORLD_Z, basis),
  ];
  const center = UCS_ICON_CENTER;
  const labels: [UcsLabelLine, UcsLabelLine, UcsLabelLine] = [
    labelFor(axes[0], center),
    labelFor(axes[1], center),
    labelFor(axes[2], center),
  ];
  return { axes, labels, center, fallback: basis.fallback };
}

/** Alias with a projection-oriented name for callers/tests. */
export const projectUcsIcon = ucsIconGeometry;

/** Type-only reference kept so `CadUcs` remains the documented source shape. */
export type UcsIconSource = Pick<CadUcs, 'xAxis' | 'yAxis' | 'zAxis'>;
