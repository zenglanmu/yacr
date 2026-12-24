// The AutoCAD-style orientation cube with compass: the same six standard views,
// projected as quad faces with per-face shading, an inner bevel, upright face
// labels and a decorative compass ring. It is the widget for **every** domain —
// AutoCAD's ViewCube is a cube, never a sphere.
import type { StandardViewName } from './view3d.ts';
import type { Vec3, ViewCubeBasis } from './viewcube.ts';
import { FRONT_DEPTH_EPSILON, SPHERE_DIRECTIONS, boxSize } from './viewcube-sphere.ts';
import type { SphereDirectionId, SphereDrawState, SpherePoint } from './viewcube-sphere.ts';

/** Half the cube's edge, in units of the box size. */
export const CUBE_HALF_RATIO = 0.2;

/** The compass ring radius as a share of the box size. */
export const COMPASS_RADIUS_RATIO = 0.44;

/** Where the cardinal labels sit, as a share of the box size (inside the ring). */
export const COMPASS_LABEL_RATIO = 0.4;

/**
 * A cardinal direction needs at least this much in-plane screen projection to
 * be labelled. Zero would draw a label for a direction pointing straight at or
 * away from the viewer (a fully foreshortened, meaningless mark), so it is
 * omitted instead.
 */
export const COMPASS_VISIBLE_MIN = 0.35;

/** Full face labels, the way AutoCAD's ViewCube names its faces. */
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

  // Cardinal letters: upright screen-space text on the projected angle.
  const fontSize = Math.max(7, Math.min(9, Math.round(size * 0.062)));
  ctx.font = `600 ${fontSize}px ${fontFamily}`;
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
 * current path. The rounding softens the cube's corners like AutoCAD's beveled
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
    ctx.font = `600 ${baseFont}px ${fontFamily}`;
    const metrics = ctx.measureText(text);
    if (metrics && typeof metrics.width === 'number' && Number.isFinite(metrics.width)) {
      width = metrics.width;
    }
  }
  if (!(width > 0)) width = text.length * baseFont * LABEL_ADVANCE_RATIO;
  if (width <= maxWidth) return baseFont;
  return Math.max(6, Math.floor(baseFont * (maxWidth / width)));
}

/**
 * Paint the orientation cube with its compass.
 *
 * The compass ring is painted first (behind the cube). Each visible face is
 * filled with a light tone shaded by its screen normal (a lit top, a mid face
 * and a darker side read distinctly), gets a soft inner bevel, crisp dark
 * edges, and an upright 600-weight label centred on the face. Hover/focus uses
 * the accent edge and a highlighted fill; a disabled face keeps its fill but
 * gets a dashed edge and disabled ink. The caller owns the clear and the
 * device-pixel transform; this function draws in CSS px.
 */
export function drawCube(
  ctx: CanvasRenderingContext2D,
  basis: ViewCubeBasis,
  sizePx: number,
  palette: CubePalette,
  state: CubeDrawState,
): void {
  const size = boxSize(sizePx);
  if (size === 0) return;
  const disabled = new Set<SphereDirectionId>(state.disabled ?? []);
  const hovered = state.hover ?? null;
  const focused = state.focus ?? null;
  const fontFamily = state.fontFamily && state.fontFamily.trim() ? state.fontFamily : 'sans-serif';
  drawCompass(ctx, basis, size, palette, fontFamily);

  const faces = projectCube(basis, size);
  const cornerRadius = Math.max(1.5, size * 0.022);
  const baseFont = Math.max(7, Math.min(11, Math.round(size * 0.088)));
  for (const face of faces) {
    if (!face.visible) continue;
    const label = state.labels?.[face.id] ?? face.label;
    const highlighted = face.id === hovered || face.id === focused;
    const isDisabled = disabled.has(face.id);
    const shade = faceShade(face.normal);

    // Face fill: three token tones blended by brightness so the visible faces
    // separate clearly in an isometric view.
    traceRoundedPolygon(ctx, face.polygon, cornerRadius);
    ctx.fillStyle = highlighted ? palette.faceHover : palette.faceSide;
    ctx.fill();
    if (!highlighted) {
      const midAlpha = Math.max(0, Math.min(1, shade * 2));
      if (midAlpha > 0) {
        ctx.save();
        ctx.globalAlpha = midAlpha;
        ctx.fillStyle = palette.face;
        ctx.fill();
        ctx.restore();
      }
      const topAlpha = Math.max(0, Math.min(0.85, (shade - 0.5) * 2));
      if (topAlpha > 0) {
        ctx.save();
        ctx.globalAlpha = topAlpha;
        ctx.fillStyle = palette.faceTop;
        ctx.fill();
        ctx.restore();
      }
    }

    // Soft bevel: a light inset outline clipped to the face.
    ctx.save();
    traceRoundedPolygon(ctx, face.polygon, cornerRadius);
    ctx.clip();
    const inset = insetPolygon(face.polygon, face.center, 0.86);
    traceRoundedPolygon(ctx, inset, Math.max(1, cornerRadius * 0.7));
    ctx.strokeStyle = palette.bevel;
    ctx.lineWidth = strokeWidth(size, 0.011, 0.8);
    ctx.globalAlpha = 0.85;
    ctx.stroke();
    ctx.restore();

    // Crisp outer edge (accent when highlighted, dashed when refused).
    traceRoundedPolygon(ctx, face.polygon, cornerRadius);
    ctx.lineWidth = highlighted ? strokeWidth(size, 0.014, 1.4) : strokeWidth(size, 0.011, 1);
    ctx.strokeStyle = highlighted ? palette.accent : palette.edge;
    ctx.setLineDash(isDisabled ? [3, 2] : []);
    ctx.stroke();
    ctx.setLineDash([]);

    // Screen-space, upright label: never mirrored or upside-down. One label
    // takes the face centre; the font is shrunk only when the face is narrow.
    const maxWidth = shortestEdge(face.polygon) * 0.82;
    const fontSize = fitLabelFont(ctx, label, baseFont, maxWidth, fontFamily);
    ctx.save();
    ctx.font = `600 ${fontSize}px ${fontFamily}`;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillStyle = isDisabled ? palette.textDisabled : palette.text;
    ctx.fillText(label, face.center.x, face.center.y);
    ctx.restore();
  }
}
