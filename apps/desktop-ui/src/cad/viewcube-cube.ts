// The SolidWorks-style orientation cube: the same six views, projected as quad
// faces and painted in screen space.
import type { StandardViewName } from './view3d.ts';
import type { Vec3, ViewCubeBasis } from './viewcube.ts';
import { FRONT_DEPTH_EPSILON, SPHERE_DIRECTIONS, boxSize } from './viewcube-sphere.ts';
import type { SphereDirectionId, SphereDrawState, SpherePalette, SpherePoint } from './viewcube-sphere.ts';

// --- SolidWorks-style orientation cube ------------------------------------
//
// The mechanical profile shows SolidWorks' cube instead of the AutoCAD-style
// sphere. It is the same six standard views and the same camera basis; only the
// projected geometry changes: six quad faces, back-face culled, labelled in
// screen space. The sphere remains the drafting/BIM/concept widget.

/** Half the cube's edge, in units of the box size. */
export const CUBE_HALF_RATIO = 0.27;

/** Full face labels, the way SolidWorks' cube names its faces. */
const CUBE_LABELS: Readonly<Record<SphereDirectionId, string>> = Object.freeze({
  front: 'FRONT',
  back: 'BACK',
  right: 'RIGHT',
  left: 'LEFT',
  top: 'TOP',
  bottom: 'BOTTOM',
});

/** One projected cube face. */
export interface CubeFace {
  readonly id: SphereDirectionId;
  readonly view: StandardViewName;
  readonly label: string;
  /** Depth toward the viewer (`+` is nearer). */
  readonly depth: number;
  readonly visible: boolean;
  /** Four projected corners in CSS px, in perimeter order. */
  readonly polygon: readonly SpherePoint[];
  readonly center: SpherePoint;
}

/** Cube-local corners: `-h/+h` on each axis, low index bit = u, next = v, last = w. */
function cubeCorners(half: number): readonly Vec3[] {
  const corners: Vec3[] = [];
  for (const w of [-half, half]) {
    for (const v of [-half, half]) {
      for (const u of [-half, half]) corners.push([u, v, w]);
    }
  }
  return corners;
}

/** Corner indices for each face, in perimeter order. */
const CUBE_FACE_CORNERS: Readonly<Record<SphereDirectionId, readonly [number, number, number, number]>> =
  Object.freeze({
    // index = u + 2v + 4w, with u/v/w in {-h,+h}.
    front: [4, 5, 7, 6],
    back: [1, 0, 2, 3],
    right: [5, 1, 3, 7],
    left: [0, 4, 6, 2],
    top: [0, 1, 5, 4],
    bottom: [6, 7, 3, 2],
  });

function projectPoint(
  point: Vec3,
  axes: ViewCubeBasis['axes'],
  centre: number,
): { readonly screen: SpherePoint; readonly depth: number } {
  const [axisU, axisV, axisW] = axes;
  return {
    screen: {
      x: centre + point[0] * axisU[0] + point[1] * axisV[0] + point[2] * axisW[0],
      y: centre + point[0] * axisU[1] + point[1] * axisV[1] + point[2] * axisW[1],
    },
    depth: point[0] * axisU[2] + point[1] * axisV[2] + point[2] * axisW[2],
  };
}

/**
 * Project the cube's faces, sorted back-to-front.
 *
 * Only faces whose outward side points toward the viewer are `visible`; the
 * painter and picker use those. A degenerate or zero box returns an empty list.
 */
export function projectCube(basis: ViewCubeBasis, sizePx: number): readonly CubeFace[] {
  const size = boxSize(sizePx);
  if (size === 0) return [];
  const half = CUBE_HALF_RATIO * size;
  const corners = cubeCorners(half);
  const centre = size / 2;
  const projected = corners.map(corner => projectPoint(corner, basis.axes, centre));
  const faces: CubeFace[] = SPHERE_DIRECTIONS.map(direction => {
    const indices = CUBE_FACE_CORNERS[direction.id];
    const polygon = indices.map(index => projected[index].screen);
    const depth = indices.reduce((sum, index) => sum + projected[index].depth, 0) / 4;
    const center = {
      x: polygon.reduce((sum, point) => sum + point.x, 0) / 4,
      y: polygon.reduce((sum, point) => sum + point.y, 0) / 4,
    };
    return {
      id: direction.id,
      view: direction.view,
      label: CUBE_LABELS[direction.id],
      depth,
      visible: depth > FRONT_DEPTH_EPSILON,
      polygon,
      center,
    };
  });
  faces.sort((left, right) => left.depth - right.depth);
  return faces;
}

/** Whether `point` lies inside one projected face polygon (ray crossing). */
function pointInPolygon(point: SpherePoint, polygon: readonly SpherePoint[]): boolean {
  let inside = false;
  for (let index = 0, previous = polygon.length - 1; index < polygon.length; previous = index++) {
    const a = polygon[index];
    const b = polygon[previous];
    const crosses = (a.y > point.y) !== (b.y > point.y)
      && point.x < ((b.x - a.x) * (point.y - a.y)) / (b.y - a.y) + a.x;
    if (crosses) inside = !inside;
  }
  return inside;
}

/**
 * The visible cube face under `point`, or `null`.
 *
 * The nearest visible face wins when two projected quads overlap (rare at a
 * steep angle). A point outside every face is nothing, never a guessed view.
 */
export function pickCube(
  basis: ViewCubeBasis,
  point: SpherePoint,
  sizePx: number,
): SphereDirectionId | null {
  if (!Number.isFinite(point.x) || !Number.isFinite(point.y)) return null;
  const faces = projectCube(basis, sizePx).filter(face => face.visible);
  let hit: CubeFace | null = null;
  for (const face of faces) {
    if (!pointInPolygon(point, face.polygon)) continue;
    if (!hit || face.depth > hit.depth) hit = face;
  }
  return hit?.id ?? null;
}

/**
 * Paint the orientation cube.
 *
 * Faces use the palette's surface/hover fills, the rim as the edge, and the
 * accent while hovered or focused. Labels are upright in screen space. A
 * disabled face keeps its fill but gets a dashed edge and disabled ink. The
 * caller owns the clear and the device-pixel transform.
 */
export function drawCube(
  ctx: CanvasRenderingContext2D,
  basis: ViewCubeBasis,
  sizePx: number,
  palette: SpherePalette,
  state: SphereDrawState,
): void {
  const size = boxSize(sizePx);
  if (size === 0) return;
  const disabled = new Set<SphereDirectionId>(state.disabled ?? []);
  const hovered = state.hover ?? null;
  const focused = state.focus ?? null;
  const fontFamily = state.fontFamily && state.fontFamily.trim() ? state.fontFamily : 'sans-serif';
  const faces = projectCube(basis, size);
  for (const face of faces) {
    if (!face.visible) continue;
    const highlighted = face.id === hovered || face.id === focused;
    const isDisabled = disabled.has(face.id);
    ctx.save();
    ctx.beginPath();
    ctx.moveTo(face.polygon[0].x, face.polygon[0].y);
    for (let index = 1; index < face.polygon.length; index += 1) {
      ctx.lineTo(face.polygon[index].x, face.polygon[index].y);
    }
    ctx.closePath();
    ctx.fillStyle = highlighted ? palette.hover : palette.cap;
    ctx.fill();
    ctx.lineWidth = highlighted ? 1.8 : 1.1;
    ctx.strokeStyle = highlighted ? palette.accent : palette.rim;
    ctx.setLineDash(isDisabled ? [3, 2] : []);
    ctx.stroke();
    ctx.restore();

    // Screen-space, upright label: never mirrored or upside-down.
    const fontSize = Math.max(6, Math.min(8, Math.round(size * 0.065)));
    ctx.save();
    ctx.font = `600 ${fontSize}px ${fontFamily}`;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillStyle = isDisabled ? palette.textDisabled : palette.text;
    ctx.fillText(face.label, face.center.x, face.center.y);
    ctx.restore();
  }
}
