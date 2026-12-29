// Pure screen-space projection for the live work-plane grid overlay.
//
// The source is the host's own `cad_status.ucs` block (the active viewport's
// authoritative `work_plane` plus the `WORKPLANESHOW` visibility flag), the
// live camera orientation (`cad_status.view`) and, for a 2D plan, the
// orthographic `cad_status.camera` (`center`/`scale`). No UI-side copy of the
// plane exists: the grid is regenerated from the plane's world origin and
// orthonormal U/V axes every frame.
//
// Projection rules:
//
// * 2D plan (`view.mode === '2d'` with a finite camera): the exact 2D mapping
//   `screenX = width/2 + (worldX - centerX)/scale`,
//   `screenY = height/2 - (worldY - centerY)/scale`.
// * Otherwise, when a camera orientation is reported: an orthographic
//   projection on the live camera basis (`right = normalize(cross(forward,
//   up))`, `cameraUp = normalize(cross(right, forward))`), centered on the
//   camera target. A finite `camera.scale` is used when present; otherwise the
//   grid is fitted to the viewport so the overlay stays visible.
// * With no usable view/camera: world X/Y screen axes and the plane origin at
//   the viewport center (the same honest fallback as the UCS icon).
//
// A plane seen edge-on projects to a line (or a point for lines parallel to
// the view direction); it is never rotated into a fake face-on grid.
import type {
  CadCamera,
  CadUcs,
  CadViewOrientation,
  WorldPoint,
} from './cad-status.ts';

/** Number of cells along each side of the centered work-plane grid. */
export const WORK_PLANE_GRID_CELLS = 10;
/** Default world size of one grid cell. */
export const WORK_PLANE_GRID_CELL_SIZE = 1;
/** Upper bound on requested cells (keeps the SVG node count bounded). */
export const WORK_PLANE_GRID_MAX_CELLS = 64;
/** Fraction of the smaller viewport dimension the fitted grid may occupy. */
const FIT_FRACTION = 0.42;
/** Target on-screen size of one grid cell in the 2D plan (CSS px). */
const TARGET_CELL_PIXELS = 32;

type Vec3 = readonly [number, number, number];

/** The minimal `cad_status.ucs` shape the projection reads. */
export interface WorkPlaneUcsSource {
  readonly origin: WorldPoint;
  readonly xAxis: WorldPoint;
  readonly yAxis: WorldPoint;
  readonly zAxis: WorldPoint;
  readonly workPlaneVisible?: boolean;
}

/** One projected grid segment in SVG/CSS pixel coordinates. */
export interface WorkPlaneGridLine {
  readonly key: string;
  readonly x1: number;
  readonly y1: number;
  readonly x2: number;
  readonly y2: number;
  /** True for the two grid lines through the plane origin (the plane axes). */
  readonly major: boolean;
}

/** Which projection path produced the grid. */
export type WorkPlaneProjectionBasis = '2d' | 'camera' | 'xy' | 'none';

/** The projected grid geometry. */
export interface WorkPlaneGridProjection {
  /** Whether the host reports `workPlaneVisible` and the plane is finite. */
  readonly visible: boolean;
  readonly lines: readonly WorkPlaneGridLine[];
  /** Projected plane origin, or `null` when hidden/not projectable. */
  readonly origin: readonly [number, number] | null;
  readonly basis: WorkPlaneProjectionBasis;
  /** True when no view/camera was usable and the XY fallback was used. */
  readonly fallback: boolean;
}

/** One projection request. */
export interface WorkPlaneGridInput {
  readonly ucs?: WorkPlaneUcsSource | null;
  readonly view?: CadViewOrientation | null;
  readonly camera?: CadCamera | null;
  /** Viewport CSS width in pixels. */
  readonly width: number;
  /** Viewport CSS height in pixels. */
  readonly height: number;
  readonly cells?: number;
  readonly cellSize?: number;
}

const WORLD_X: Vec3 = [1, 0, 0];
const WORLD_Y: Vec3 = [0, 1, 0];
const WORLD_Z: Vec3 = [0, 0, 1];
const HIDDEN: WorkPlaneGridProjection = Object.freeze({
  visible: false,
  lines: Object.freeze([]),
  origin: null,
  basis: 'none',
  fallback: false,
});

function finiteVec(value: unknown): value is Vec3 {
  return Array.isArray(value)
    && value.length === 3
    && value.every(component => typeof component === 'number' && Number.isFinite(component));
}

function clean(value: number): number {
  return value === 0 ? 0 : value;
}

function subtract(a: Vec3, b: Vec3): Vec3 {
  return [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
}

function addScaled(a: Vec3, b: Vec3, scale: number): Vec3 {
  return [a[0] + b[0] * scale, a[1] + b[1] * scale, a[2] + b[2] * scale];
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
}

function cameraBasis(view: CadViewOrientation): ScreenBasis | null {
  const { eye, target, up } = view;
  if (!finiteVec(eye) || !finiteVec(target) || !finiteVec(up)) return null;
  const forward = normalize(subtract(target, eye));
  if (!forward) return null;
  let right = normalize(cross(forward, up));
  if (!right) {
    const auxiliary: Vec3 = Math.abs(forward[2]) < 0.9 ? WORLD_Z : WORLD_Y;
    right = normalize(cross(forward, auxiliary));
  }
  if (!right) return null;
  const cameraUp = normalize(cross(right, forward));
  if (!cameraUp) return null;
  return { right, cameraUp };
}

interface Projector {
  readonly basis: Exclude<WorkPlaneProjectionBasis, 'none'>;
  readonly fallback: boolean;
  project(point: Vec3): readonly [number, number];
}

function finiteCamera(camera: CadCamera | null | undefined): CadCamera | null {
  if (!camera) return null;
  const center = camera.center;
  if (!Array.isArray(center)
    || center.length !== 2
    || !center.every(value => typeof value === 'number' && Number.isFinite(value))
    || typeof camera.scale !== 'number'
    || !Number.isFinite(camera.scale)
    || !(camera.scale > 0)) {
    return null;
  }
  return camera;
}

/**
 * Choose a readable 1/2/5 × 10^n world cell size for the current 2D zoom, so
 * the 10×10 grid stays visible instead of shrinking to sub-pixel lines when
 * zoomed out (or covering the whole plan when zoomed in). Without a finite
 * camera scale the default world unit is used.
 */
export function workPlaneGridCellSize(
  camera: CadCamera | null | undefined,
): number {
  const finite = finiteCamera(camera);
  if (!finite) return WORK_PLANE_GRID_CELL_SIZE;
  const raw = finite.scale * TARGET_CELL_PIXELS;
  if (!(Number.isFinite(raw) && raw > 0)) return WORK_PLANE_GRID_CELL_SIZE;
  const power = 10 ** Math.floor(Math.log10(raw));
  const fraction = raw / power;
  const nice = fraction < 1.5 ? 1 : fraction < 3.5 ? 2 : fraction < 7.5 ? 5 : 10;
  const size = nice * power;
  return Number.isFinite(size) && size > 0 ? size : WORK_PLANE_GRID_CELL_SIZE;
}

function planProjector(
  camera: CadCamera,
  width: number,
  height: number,
): Projector {
  const [cx, cy] = camera.center;
  const scale = camera.scale;
  return {
    basis: '2d',
    fallback: false,
    project(point) {
      return [
        clean(width / 2 + (point[0] - cx) / scale),
        clean(height / 2 - (point[1] - cy) / scale),
      ];
    },
  };
}

function basisProjector(
  basis: ScreenBasis,
  anchor: Vec3,
  width: number,
  height: number,
  worldPerPx: number,
): Projector {
  return {
    basis: 'camera',
    fallback: false,
    project(point) {
      const relative = subtract(point, anchor);
      return [
        clean(width / 2 + dot(relative, basis.right) / worldPerPx),
        clean(height / 2 - dot(relative, basis.cameraUp) / worldPerPx),
      ];
    },
  };
}

function fallbackProjector(
  origin: Vec3,
  width: number,
  height: number,
  worldPerPx: number,
): Projector {
  return {
    basis: 'xy',
    fallback: true,
    project(point) {
      const relative = subtract(point, origin);
      return [
        clean(width / 2 + relative[0] / worldPerPx),
        clean(height / 2 - relative[1] / worldPerPx),
      ];
    },
  };
}

function gridLineCount(cells: number): number {
  return cells + 1;
}

function planeCorners(
  origin: Vec3,
  u: Vec3,
  v: Vec3,
  half: number,
  cellSize: number,
): Vec3[] {
  const extent = half * cellSize;
  return [
    origin,
    addScaled(addScaled(origin, u, extent), v, extent),
    addScaled(addScaled(origin, u, extent), v, -extent),
    addScaled(addScaled(origin, u, -extent), v, extent),
    addScaled(addScaled(origin, u, -extent), v, -extent),
  ];
}

function fitWorldPerPx(
  points: readonly Vec3[],
  anchor: Vec3,
  basis: ScreenBasis,
  width: number,
  height: number,
): number {
  let maxAbs = 0;
  for (const point of points) {
    const relative = subtract(point, anchor);
    const px = Math.abs(dot(relative, basis.right));
    const py = Math.abs(dot(relative, basis.cameraUp));
    if (px > maxAbs) maxAbs = px;
    if (py > maxAbs) maxAbs = py;
  }
  const target = FIT_FRACTION * Math.min(width, height);
  if (!(maxAbs > 1e-9) || !(target > 1e-9)) return 1;
  const scale = maxAbs / target;
  return Number.isFinite(scale) && scale > 0 ? scale : 1;
}

/**
 * Project the centered `cells × cells` work-plane grid to screen pixels.
 *
 * A hidden plane, a non-finite/absent `ucs` block or a non-positive viewport
 * size returns the frozen `HIDDEN` result — nothing is fabricated.
 */
export function projectWorkPlaneGrid(input: WorkPlaneGridInput): WorkPlaneGridProjection {
  const { ucs, view, camera: rawCamera, width, height } = input;
  if (!ucs
    || ucs.workPlaneVisible !== true
    || !finiteVec(ucs.origin)
    || !finiteVec(ucs.xAxis)
    || !finiteVec(ucs.yAxis)
    || !finiteVec(ucs.zAxis)
    || !(Number.isFinite(width) && width > 0)
    || !(Number.isFinite(height) && height > 0)) {
    return HIDDEN;
  }
  const requestedCells = input.cells;
  const cells = typeof requestedCells === 'number' && Number.isFinite(requestedCells)
    ? Math.max(1, Math.min(WORK_PLANE_GRID_MAX_CELLS, Math.floor(requestedCells)))
    : WORK_PLANE_GRID_CELLS;
  const requestedCellSize = input.cellSize;
  const cellSize = typeof requestedCellSize === 'number'
    && Number.isFinite(requestedCellSize)
    && requestedCellSize > 0
    ? requestedCellSize
    : WORK_PLANE_GRID_CELL_SIZE;
  const origin: Vec3 = ucs.origin;
  const u: Vec3 = ucs.xAxis;
  const v: Vec3 = ucs.yAxis;
  const half = cells / 2;
  const corners = planeCorners(origin, u, v, half, cellSize);
  const camera = finiteCamera(rawCamera);
  const basis = view ? cameraBasis(view) : null;
  let projector: Projector;
  if (camera && (!view || view.mode === '2d')) {
    projector = planProjector(camera, width, height);
  } else if (view && basis) {
    const anchor: Vec3 = view.target;
    const worldPerPx = camera
      ? camera.scale
      : fitWorldPerPx(corners, anchor, basis, width, height);
    projector = basisProjector(basis, anchor, width, height, worldPerPx);
  } else {
    // No usable camera orientation: world X right / Y up, grid centered on the
    // plane origin. This matches the UCS icon fallback and never invents a
    // rotated view.
    const xyBasis: ScreenBasis = { right: WORLD_X, cameraUp: WORLD_Y };
    const worldPerPx = fitWorldPerPx(corners, origin, xyBasis, width, height);
    projector = fallbackProjector(origin, width, height, worldPerPx);
  }

  const lines: WorkPlaneGridLine[] = [];
  const lineCount = gridLineCount(cells);
  const extent = half * cellSize;
  for (let index = 0; index < lineCount; index += 1) {
    const position = (-half + index) * cellSize;
    const alongUStart = projector.project(addScaled(addScaled(origin, u, position), v, -extent));
    const alongUEnd = projector.project(addScaled(addScaled(origin, u, position), v, extent));
    const alongVStart = projector.project(addScaled(addScaled(origin, v, position), u, -extent));
    const alongVEnd = projector.project(addScaled(addScaled(origin, v, position), u, extent));
    const major = Math.abs(position) <= cellSize * 1e-9;
    lines.push({
      key: `u:${index}`,
      x1: alongUStart[0],
      y1: alongUStart[1],
      x2: alongUEnd[0],
      y2: alongUEnd[1],
      major,
    });
    lines.push({
      key: `v:${index}`,
      x1: alongVStart[0],
      y1: alongVStart[1],
      x2: alongVEnd[0],
      y2: alongVEnd[1],
      major,
    });
  }
  const projectedOrigin = projector.project(origin);
  return {
    visible: true,
    lines,
    origin: [projectedOrigin[0], projectedOrigin[1]],
    basis: projector.basis,
    fallback: projector.fallback,
  };
}

/** Whether a `cad_status.ucs` value should draw the work-plane overlay. */
export function workPlaneOverlayVisible(
  ucs: Pick<CadUcs, 'workPlaneVisible'> | null | undefined,
): boolean {
  return ucs?.workPlaneVisible === true;
}
