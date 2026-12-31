// Split out of `viewcube-cube.ts` (piece 2) to keep both files within the 500-line gate.
import type { StandardViewName } from './view3d.ts';
import type { Vec3, ViewCubeBasis } from './viewcube.ts';
import { FRONT_DEPTH_EPSILON, SPHERE_DIRECTIONS, boxSize } from './viewcube-sphere.ts';
import type { SphereDirectionId, SphereDrawState, SpherePoint } from './viewcube-sphere.ts';


/** Half the cube's edge, in units of the box size. */
export const CUBE_HALF_RATIO = 0.2;

/** The compass ring radius as a share of the box size. */
export const COMPASS_RADIUS_RATIO = 0.4;

/** Where the cardinal labels sit, as a share of the box size (inside the ring). */
export const COMPASS_LABEL_RATIO = 0.37;

/**
 * A cardinal direction needs at least this much in-plane screen projection to
 * be labelled. Zero would draw a label for a direction pointing straight at or
 * away from the viewer (a fully foreshortened, meaningless mark), so it is
 * omitted instead.
 */
export const COMPASS_VISIBLE_MIN = 0.35;

/** Full face labels, the way the reference orientation cube names its faces. */
const CUBE_LABELS: Readonly<Record<SphereDirectionId, string>> = Object.freeze({
  front: 'FRONT',
  back: 'BACK',
  right: 'RIGHT',
  left: 'LEFT',
  top: 'TOP',
  bottom: 'BOTTOM',
});

/** The colours the cube and compass renderer needs, read from the CSS tokens. */
export interface CubePalette {
  /** Base face fill (mid tone). */
  readonly face: string;
  /** Brightest face fill (lit faces). */
  readonly faceTop: string;
  /** Darkest face fill (faces turned away from the light). */
  readonly faceSide: string;
  /** Hover/focus face fill. */
  readonly faceHover: string;
  /** Inner bevel highlight. */
  readonly bevel: string;
  /** Crisp cube edge ink. */
  readonly edge: string;
  /** Upright face label ink. */
  readonly text: string;
  /** Disabled face label ink. */
  readonly textDisabled: string;
  /** Hover/focus edge accent. */
  readonly accent: string;
  /** Thin compass ring and tick marks. */
  readonly compass: string;
  /** Compass cardinal letters. */
  readonly compassLabel: string;
}

/** Hover/focus/disabled styling and face labels for one paint. */
export interface CubeDrawState extends SphereDrawState {
  /**
   * Localized face labels keyed by direction. A missing entry falls back to the
   * default `CUBE_LABELS`, so callers that pass no labels keep the English
   * geometry labels and the component can override just the six faces.
   */
  readonly labels?: Partial<Record<SphereDirectionId, string>>;
  /** The edge or corner under the pointer, or `null`/absent. */
  readonly hoverPart?: CubePart | null;
  /** The edge or corner whose hidden button has keyboard focus, or `null`/absent. */
  readonly focusPart?: CubePart | null;
}

/** The token each cube palette entry comes from (documented, not re-derived). */
const CUBE_PALETTE_TOKENS: Readonly<Record<keyof CubePalette, string>> = Object.freeze({
  face: '--cube-face',
  faceTop: '--cube-face-top',
  faceSide: '--cube-face-side',
  faceHover: '--cube-face-hover',
  bevel: '--cube-bevel',
  edge: '--cube-edge',
  text: '--cube-text',
  textDisabled: '--cube-text-disabled',
  accent: '--accent',
  compass: '--cube-compass',
  compassLabel: '--cube-compass-label',
});

/**
 * Read the cube palette from a CSS-token reader.
 *
 * A missing/blank token returns `null` instead of a guessed colour: the caller
 * shows the explicit "render unavailable" state, so the cube can never paint
 * with a stale or invented fill.
 */
export function readCubePalette(get: (token: string) => string): CubePalette | null {
  const entries = Object.entries(CUBE_PALETTE_TOKENS) as [keyof CubePalette, string][];
  const values: Partial<Record<keyof CubePalette, string>> = {};
  for (const [key, token] of entries) {
    const value = get(token).trim();
    if (!value) return null;
    values[key] = value;
  }
  return values as CubePalette;
}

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
  /** Outward face normal in screen space: `[right, down, toward viewer]`. */
  readonly normal: Vec3;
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

/** Project a cube-local vector into screen space `[right, down, depth]`. */
function projectVector(vector: Vec3, axes: ViewCubeBasis['axes']): Vec3 {
  const [axisU, axisV, axisW] = axes;
  return [
    vector[0] * axisU[0] + vector[1] * axisV[0] + vector[2] * axisW[0],
    vector[0] * axisU[1] + vector[1] * axisV[1] + vector[2] * axisW[1],
    vector[0] * axisU[2] + vector[1] * axisV[2] + vector[2] * axisW[2],
  ];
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
      normal: projectVector(direction.normal, basis.axes),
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

// --- Clickable edges and corners -------------------------------------------

/** A face part: one cube face. */
export interface CubeFacePart {
  readonly kind: 'face';
  readonly faces: readonly [SphereDirectionId];
  readonly id: string;
}

/** An edge shared by two adjacent faces. */
export interface CubeEdge {
  readonly kind: 'edge';
  readonly faces: readonly [SphereDirectionId, SphereDirectionId];
  /** The two cube corner indices (see `cubeCorners`) the edge joins. */
  readonly corners: readonly [number, number];
  readonly id: string;
}

/** A corner where three faces meet. */
export interface CubeCorner {
  readonly kind: 'corner';
  readonly faces: readonly [SphereDirectionId, SphereDirectionId, SphereDirectionId];
  /** The corner index (see `cubeCorners`). */
  readonly corner: number;
  readonly id: string;
}

/** One clickable part of the cube: a face, an edge or a corner. */
export type CubePart = CubeFacePart | CubeEdge | CubeCorner;

/** The part identity of a face. */
export function facePart(face: SphereDirectionId): CubeFacePart {
  return { kind: 'face', faces: [face], id: `face:${face}` };
}

function buildCubeEdges(): readonly CubeEdge[] {
  const edges: CubeEdge[] = [];
  for (let first = 0; first < SPHERE_DIRECTIONS.length; first += 1) {
    for (let second = first + 1; second < SPHERE_DIRECTIONS.length; second += 1) {
      const a = SPHERE_DIRECTIONS[first];
      const b = SPHERE_DIRECTIONS[second];
      if (!a || !b) continue;
      // Adjacent faces share exactly two corners; opposite faces share none.
      const shared = CUBE_FACE_CORNERS[a.id].filter(corner => CUBE_FACE_CORNERS[b.id].includes(corner));
      if (shared.length !== 2) continue;
      const start = shared[0];
      const end = shared[1];
      edges.push({
        kind: 'edge',
        faces: [a.id, b.id],
        corners: [start, end],
        id: `edge:${a.id}+${b.id}`,
      });
    }
  }
  return Object.freeze(edges);
}

/** The twelve cube edges, each joining two adjacent faces. */
export const CUBE_EDGES: readonly CubeEdge[] = buildCubeEdges();

function buildCubeCorners(): readonly CubeCorner[] {
  const corners: CubeCorner[] = [];
  for (let corner = 0; corner < 8; corner += 1) {
    const faces = SPHERE_DIRECTIONS
      .filter(direction => CUBE_FACE_CORNERS[direction.id].includes(corner))
      .map(direction => direction.id);
    if (faces.length !== 3) continue;
    const first = faces[0];
    const second = faces[1];
    const third = faces[2];
    corners.push({
      kind: 'corner',
      faces: [first, second, third],
      corner,
      id: `corner:${first}+${second}+${third}`,
    });
  }
  return Object.freeze(corners);
}

/** The eight cube corners, each joining three faces. */
export const CUBE_CORNERS: readonly CubeCorner[] = buildCubeCorners();

/** One projected cube edge in CSS px, with its depth and visibility. */
export interface ProjectedCubeEdge {
  readonly part: CubeEdge;
  readonly start: SpherePoint;
  readonly end: SpherePoint;
  readonly depth: number;
  readonly visible: boolean;
}

/** One projected cube corner in CSS px, with its depth and visibility. */
export interface ProjectedCubeCorner {
  readonly part: CubeCorner;
  readonly point: SpherePoint;
  readonly depth: number;
  readonly visible: boolean;
}

function visibleFaceSet(basis: ViewCubeBasis, size: number): Set<SphereDirectionId> {
  return new Set(projectCube(basis, size).filter(face => face.visible).map(face => face.id));
}

function projectedCornerPoints(
  basis: ViewCubeBasis,
  size: number,
): readonly { readonly screen: SpherePoint; readonly depth: number }[] {
  const half = CUBE_HALF_RATIO * size;
  return cubeCorners(half).map(corner => projectPoint(corner, basis.axes, size / 2));
}

/** Project the twelve edges; an edge is visible when either adjacent face is. */
export function projectCubeEdges(basis: ViewCubeBasis, sizePx: number): readonly ProjectedCubeEdge[] {
  const size = boxSize(sizePx);
  if (size === 0) return [];
  const points = projectedCornerPoints(basis, size);
  const visible = visibleFaceSet(basis, size);
  const edges: ProjectedCubeEdge[] = [];
  for (const part of CUBE_EDGES) {
    const [startIndex, endIndex] = part.corners;
    const start = points[startIndex];
    const end = points[endIndex];
    if (!start || !end) continue;
    edges.push({
      part,
      start: start.screen,
      end: end.screen,
      depth: (start.depth + end.depth) / 2,
      visible: part.faces.some(face => visible.has(face)),
    });
  }
  return edges;
}

/** Project the eight corners; a corner is visible when any adjacent face is. */
export function projectCubeCorners(basis: ViewCubeBasis, sizePx: number): readonly ProjectedCubeCorner[] {
  const size = boxSize(sizePx);
  if (size === 0) return [];
  const points = projectedCornerPoints(basis, size);
  const visible = visibleFaceSet(basis, size);
  const corners: ProjectedCubeCorner[] = [];
  for (const part of CUBE_CORNERS) {
    const point = points[part.corner];
    if (!point) continue;
    corners.push({
      part,
      point: point.screen,
      depth: point.depth,
      visible: part.faces.some(face => visible.has(face)),
    });
  }
  return corners;
}

/** Corner pick radius as a share of the box (clamped to a usable target). */
const CORNER_PICK_RATIO = 0.075;
/** Edge pick half-width as a share of the box. */
const EDGE_PICK_RATIO = 0.06;
const PART_PICK_MIN_PX = 5;
const PART_PICK_MAX_PX = 11;

function cornerPickPx(size: number): number {
  return Math.max(PART_PICK_MIN_PX, Math.min(PART_PICK_MAX_PX, size * CORNER_PICK_RATIO));
}

function edgePickPx(size: number): number {
  return Math.max(PART_PICK_MIN_PX, Math.min(PART_PICK_MAX_PX, size * EDGE_PICK_RATIO));
}

function pointToSegment(point: SpherePoint, start: SpherePoint, end: SpherePoint): number {
  const dx = end.x - start.x;
  const dy = end.y - start.y;
  const lengthSq = dx * dx + dy * dy;
  if (!(lengthSq > 1e-12)) return Math.hypot(point.x - start.x, point.y - start.y);
  const t = Math.max(0, Math.min(1, ((point.x - start.x) * dx + (point.y - start.y) * dy) / lengthSq));
  return Math.hypot(point.x - (start.x + t * dx), point.y - (start.y + t * dy));
}

/**
 * The visible edge or corner under `point`, or `null`.
 *
 * Corners win over edges, and both win over faces (the caller falls back to
 * `pickCube` when this returns `null`). Only parts incident to a visible face
 * are targets, so a hidden edge can never be clicked through the cube.
 */
export function pickCubePart(
  basis: ViewCubeBasis,
  point: SpherePoint,
  sizePx: number,
): CubeEdge | CubeCorner | null {
  const size = boxSize(sizePx);
  if (size === 0 || !Number.isFinite(point.x) || !Number.isFinite(point.y)) return null;
  let hitCorner: CubeCorner | null = null;
  let nearestCorner = Number.POSITIVE_INFINITY;
  const cornerRange = cornerPickPx(size);
  for (const corner of projectCubeCorners(basis, size)) {
    if (!corner.visible) continue;
    const away = Math.hypot(point.x - corner.point.x, point.y - corner.point.y);
    if (away <= cornerRange && away < nearestCorner) {
      hitCorner = corner.part;
      nearestCorner = away;
    }
  }
  if (hitCorner) return hitCorner;
  let hitEdge: CubeEdge | null = null;
  let nearestEdge = Number.POSITIVE_INFINITY;
  const edgeRange = edgePickPx(size);
  for (const edge of projectCubeEdges(basis, size)) {
    if (!edge.visible) continue;
    const away = pointToSegment(point, edge.start, edge.end);
    if (away <= edgeRange && away < nearestEdge) {
      hitEdge = edge.part;
      nearestEdge = away;
    }
  }
  return hitEdge;
}

const FACE_NORMALS: ReadonlyMap<SphereDirectionId, Vec3> = new Map(
  SPHERE_DIRECTIONS.map(direction => [direction.id, direction.normal] as const),
);

/**
 * Each standard view as an outward direction in the cube-local frame, in the
 * standard-view panel order so a tie resolves to the earlier view.
 */
const STANDARD_VIEW_AXES: readonly {
  readonly view: StandardViewName;
  readonly direction: Vec3;
  readonly face: SphereDirectionId | null;
}[] = Object.freeze([
  { view: 'top', direction: [0, -1, 0], face: 'top' },
  { view: 'bottom', direction: [0, 1, 0], face: 'bottom' },
  { view: 'front', direction: [0, 0, 1], face: 'front' },
  { view: 'back', direction: [0, 0, -1], face: 'back' },
  { view: 'left', direction: [-1, 0, 0], face: 'left' },
  { view: 'right', direction: [1, 0, 0], face: 'right' },
  { view: 'isometric', direction: [1 / Math.sqrt(3), -1 / Math.sqrt(3), 1 / Math.sqrt(3)], face: null },
]);

/**
 * The existing standard view nearest to `part`.
 *
 * A face maps to its own view. An edge or corner maps to the supported view
 * whose direction is closest to the sum of the part's face normals (the
 * multi-face isometric view normally wins for the three visible faces). When
 * views tie, a face of the part that is not currently visible is preferred, so
 * the click turns toward the side the user cannot see; otherwise the earlier
 * standard view wins. Only the seven existing view names can be returned.
 */
export function partStandardView(
  part: CubePart,
  visibleFaces: readonly SphereDirectionId[] = [],
): StandardViewName {
  const sum: [number, number, number] = [0, 0, 0];
  for (const face of part.faces) {
    const normal = FACE_NORMALS.get(face);
    if (!normal) continue;
    sum[0] += normal[0];
    sum[1] += normal[1];
    sum[2] += normal[2];
  }
  const length = Math.hypot(sum[0], sum[1], sum[2]);
  if (!(length > 1e-9)) return 'isometric';
  const ideal: Vec3 = [sum[0] / length, sum[1] / length, sum[2] / length];
  const visible = new Set<SphereDirectionId>(visibleFaces);
  const scored = STANDARD_VIEW_AXES.map(candidate => ({
    candidate,
    score: ideal[0] * candidate.direction[0]
      + ideal[1] * candidate.direction[1]
      + ideal[2] * candidate.direction[2],
  }));
  const best = Math.max(...scored.map(entry => entry.score));
  const ties = scored.filter(entry => best - entry.score < 1e-9);
  const preferred = ties.find(entry => {
    const face = entry.candidate.face;
    return face !== null && part.faces.includes(face) && !visible.has(face);
  });
  return (preferred ?? ties[0]).candidate.view;
}

// --- Compass ---------------------------------------------------------------

export type CompassDirectionId = 'N' | 'E' | 'S' | 'W';

/** One cardinal direction projected around the compass ring. */
export interface CompassMarker {
  readonly id: CompassDirectionId;
  readonly label: CompassDirectionId;
  /** Screen angle in radians (`0` = +x right, positive grows downward). */
  readonly angle: number;
  /** Where the letter sits, in CSS px inside the box. */
  readonly center: SpherePoint;
  /** In-plane projected length of the unit world direction (`0..1`). */
  readonly magnitude: number;
  /** Whether the direction is near the ring plane and worth labelling. */
  readonly visible: boolean;
}

/** World cardinal directions: N = +Y, E = +X, S = -Y, W = -X (Z is up). */
const COMPASS_DIRECTIONS: readonly { readonly id: CompassDirectionId; readonly world: Vec3 }[] =
  Object.freeze([
    { id: 'N', world: [0, 1, 0] },
    { id: 'E', world: [1, 0, 0] },
    { id: 'S', world: [0, -1, 0] },
    { id: 'W', world: [-1, 0, 0] },
  ]);

/**
 * Map a world direction into cube-local coordinates and project it.
 *
 * The cube's local frame is: `local +X = world +X`, `local +Y = world -Z`,
 * `local +Z = world -Y` (see `cad/viewcube.ts`). Therefore world `[x, y, z]`
 * is local `[x, -z, -y]`, and the basis axes carry it onto the screen.
 */
function worldToScreen(world: Vec3, axes: ViewCubeBasis['axes']): Vec3 {
  const local: Vec3 = [world[0], -world[2], -world[1]];
  return projectVector(local, axes);
}

/**
 * Project the four cardinal directions around the compass ring.
 *
 * The ring itself is a circle in screen space; each letter is placed at the
 * screen angle of its world direction so it rotates with the camera. A
 * direction pointing nearly at/away from the viewer has no usable screen angle:
 * it is returned with `visible: false` and never drawn.
 */
export function projectCompass(basis: ViewCubeBasis, sizePx: number): readonly CompassMarker[] {
  const size = boxSize(sizePx);
  if (size === 0) return [];
  const centre = size / 2;
  const radius = COMPASS_LABEL_RATIO * size;
  return COMPASS_DIRECTIONS.map(({ id, world }) => {
    const screen = worldToScreen(world, basis.axes);
    const magnitude = Math.hypot(screen[0], screen[1]);
    const visible = magnitude >= COMPASS_VISIBLE_MIN;
    const unit = magnitude > 1e-9 ? magnitude : 1;
    const unitX = magnitude > 1e-9 ? screen[0] / unit : 0;
    const unitY = magnitude > 1e-9 ? screen[1] / unit : 0;
    return {
      id,
      label: id,
      angle: Math.atan2(unitY, unitX),
      center: { x: centre + radius * unitX, y: centre + radius * unitY },
      magnitude,
      visible,
    };
  });
}

/** Scale a decorative stroke with the box, keeping a readable floor. */
function strokeWidth(size: number, ratio: number, floor: number): number {
  return Math.max(floor, size * ratio);
}

/** The compass ring, its tick marks and its rotated cardinal letters. */
function drawCompass(
  ctx: CanvasRenderingContext2D,
  basis: ViewCubeBasis,
  size: number,
  palette: CubePalette,
  fontFamily: string,
): void {
  const centre = size / 2;
  const radius = COMPASS_RADIUS_RATIO * size;
  ctx.save();
  ctx.strokeStyle = palette.compass;
  ctx.lineWidth = strokeWidth(size, 0.008, 0.9);
  ctx.beginPath();
  ctx.arc(centre, centre, radius, 0, Math.PI * 2);
  ctx.stroke();

  // Tick marks around the ring: 24 small ticks, the four quarter points longer.
  const ticks = 24;
  ctx.beginPath();
  for (let index = 0; index < ticks; index += 1) {
    const angle = (index / ticks) * Math.PI * 2;
    const major = index % 6 === 0;
    const outer = radius;
    const inner = radius - size * (major ? 0.035 : 0.018);
    const cosine = Math.cos(angle);
    const sine = Math.sin(angle);
    ctx.moveTo(centre + cosine * outer, centre + sine * outer);
    ctx.lineTo(centre + cosine * inner, centre + sine * inner);
  }
  ctx.stroke();

  // Cardinal letters: upright screen-space text on the projected angle. The
  // reference compass letters are noticeably larger than the face labels, so
  // they take a heavier weight and a taller cap ratio than the cube text.
  const fontSize = Math.max(8, Math.min(13, Math.round(size * 0.095)));
  ctx.font = `700 ${fontSize}px ${fontFamily}`;
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  ctx.fillStyle = palette.compassLabel;
  for (const marker of projectCompass(basis, size)) {
    if (!marker.visible) continue;
    ctx.fillText(marker.label, marker.center.x, marker.center.y);
  }
  ctx.restore();
}

// --- Painting --------------------------------------------------------------

/** A unit lighting direction in screen space: from the upper-left, toward the viewer. */
const LIGHT_DIRECTION: Vec3 = (() => {
  const length = Math.hypot(-0.45, -0.65, 0.61);
  return [-0.45 / length, -0.65 / length, 0.61 / length];
})();

/** Per-face brightness in `0..1`, from the face's screen normal and the light. */
function faceShade(normal: Vec3): number {
  const lambert = normal[0] * LIGHT_DIRECTION[0]
    + normal[1] * LIGHT_DIRECTION[1]
    + normal[2] * LIGHT_DIRECTION[2];
  return Math.max(0, Math.min(1, (lambert - 0.1) / 0.75));
}

function distance(a: SpherePoint, b: SpherePoint): number {
  return Math.hypot(b.x - a.x, b.y - a.y);
}

/** Shortest projected edge of a face, in CSS px. */
function shortestEdge(polygon: readonly SpherePoint[]): number {
  let shortest = Number.POSITIVE_INFINITY;
  for (let index = 0; index < polygon.length; index += 1) {
    const next = polygon[(index + 1) % polygon.length];
    const length = distance(polygon[index], next);
    if (length < shortest) shortest = length;
  }
  return Number.isFinite(shortest) ? shortest : 0;
}

/** Scale a polygon about its centre (the inner bevel highlight). */
function insetPolygon(
  polygon: readonly SpherePoint[],
  centre: SpherePoint,
  factor: number,
): readonly SpherePoint[] {
  return polygon.map(point => ({
    x: centre.x + (point.x - centre.x) * factor,
    y: centre.y + (point.y - centre.y) * factor,
  }));
}

/**
 * Trace a slightly rounded quadrilateral (or any convex-ish polygon) in the
 * current path. The rounding softens the cube's corners like the reference's beveled
 * ViewCube without changing the projected geometry the picker uses.
 */
function traceRoundedPolygon(
  ctx: CanvasRenderingContext2D,
  polygon: readonly SpherePoint[],
  radius: number,
): void {
  const count = polygon.length;
  ctx.beginPath();
  if (count === 0) return;
  if (count < 3 || !(radius > 0)) {
    ctx.moveTo(polygon[0].x, polygon[0].y);
    for (let index = 1; index < count; index += 1) {
      ctx.lineTo(polygon[index].x, polygon[index].y);
    }
    ctx.closePath();
    return;
  }
  const cornerRadius = (index: number): number => {
    const current = polygon[index];
    const previous = polygon[(index - 1 + count) % count];
    const next = polygon[(index + 1) % count];
    return Math.min(radius, distance(current, previous) * 0.45, distance(current, next) * 0.45);
  };
  const toward = (from: SpherePoint, to: SpherePoint, amount: number): SpherePoint => {
    const dx = to.x - from.x;
    const dy = to.y - from.y;
    const length = Math.hypot(dx, dy) || 1;
    return { x: from.x + (dx / length) * amount, y: from.y + (dy / length) * amount };
  };
  const start = toward(polygon[0], polygon[count - 1], cornerRadius(0));
  ctx.moveTo(start.x, start.y);
  for (let index = 0; index < count; index += 1) {
    const current = polygon[index];
    const previous = polygon[(index - 1 + count) % count];
    const next = polygon[(index + 1) % count];
    const r = cornerRadius(index);
    const enter = toward(current, previous, r);
    const exit = toward(current, next, r);
    if (index > 0) ctx.lineTo(enter.x, enter.y);
    ctx.quadraticCurveTo(current.x, current.y, exit.x, exit.y);
  }
  ctx.closePath();
}

/** The approximate advance of one label glyph, used when `measureText` is absent. */
const LABEL_ADVANCE_RATIO = 0.62;

/** Shrink the label font so the text fits inside the projected face. */
function fitLabelFont(
  ctx: CanvasRenderingContext2D,
  text: string,
  baseFont: number,
  maxWidth: number,
  fontFamily: string,
): number {
  if (!(maxWidth > 0)) return baseFont;
  let width = 0;
  if (typeof ctx.measureText === 'function') {
    ctx.font = `700 ${baseFont}px ${fontFamily}`;
    const metrics = ctx.measureText(text);
    if (metrics && typeof metrics.width === 'number' && Number.isFinite(metrics.width)) {
      width = metrics.width;
    }
  }
  if (!(width > 0)) width = text.length * baseFont * LABEL_ADVANCE_RATIO;
  if (width <= maxWidth) return baseFont;
  return Math.max(6, Math.floor(baseFont * (maxWidth / width)));
}
export { COMPASS_DIRECTIONS, CUBE_FACE_CORNERS, CUBE_LABELS, CUBE_PALETTE_TOKENS, LABEL_ADVANCE_RATIO, LIGHT_DIRECTION, cubeCorners, distance, drawCompass, faceShade, fitLabelFont, insetPolygon, pointInPolygon, projectPoint, projectVector, shortestEdge, strokeWidth, traceRoundedPolygon, worldToScreen };
