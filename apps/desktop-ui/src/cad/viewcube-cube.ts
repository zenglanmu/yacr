// The reference-style orientation cube with compass: the same six standard views,
// projected as quad faces with per-face shading, an inner bevel, upright face
// labels and a decorative compass ring. It is the widget for **every** domain —
// the orientation widget is a cube, never a sphere.
import type { StandardViewName } from './view3d.ts';
import type { Vec3, ViewCubeBasis } from './viewcube.ts';
import { FRONT_DEPTH_EPSILON, SPHERE_DIRECTIONS, boxSize } from './viewcube-sphere.ts';
import type { SphereDirectionId, SphereDrawState, SpherePoint } from './viewcube-sphere.ts';
import { COMPASS_DIRECTIONS, COMPASS_LABEL_RATIO, COMPASS_RADIUS_RATIO, COMPASS_VISIBLE_MIN, CUBE_FACE_CORNERS, CUBE_HALF_RATIO, CUBE_LABELS, CUBE_PALETTE_TOKENS, LABEL_ADVANCE_RATIO, LIGHT_DIRECTION, cubeCorners, distance, drawCompass, faceShade, fitLabelFont, insetPolygon, pickCube, pointInPolygon, projectCompass, projectCube, projectCubeCorners, projectCubeEdges, projectPoint, projectVector, readCubePalette, shortestEdge, strokeWidth, traceRoundedPolygon, worldToScreen } from "./half-ratio.ts";
import type { CompassDirectionId, CompassMarker, CubeDrawState, CubeFace, CubePalette, CubePart } from "./half-ratio.ts";

/**
 * Paint the highlight of one hovered/focused edge or corner.
 *
 * An edge gets an accent line with a soft halo; a corner gets an accent dot.
 * Only a visible part is painted — the caller's picker never produces a hidden
 * one, and a stale state must not paint through the cube.
 */
function drawPartHighlight(
  ctx: CanvasRenderingContext2D,
  part: CubePart,
  basis: ViewCubeBasis,
  size: number,
  palette: CubePalette,
): void {
  if (part.kind === 'face') return;
  if (part.kind === 'edge') {
    const edge = projectCubeEdges(basis, size)
      .find(candidate => candidate.part.id === part.id && candidate.visible);
    if (!edge) return;
    ctx.save();
    ctx.lineCap = 'round';
    ctx.strokeStyle = palette.accent;
    ctx.globalAlpha = 0.32;
    ctx.lineWidth = Math.max(5, size * 0.06);
    ctx.beginPath();
    ctx.moveTo(edge.start.x, edge.start.y);
    ctx.lineTo(edge.end.x, edge.end.y);
    ctx.stroke();
    ctx.globalAlpha = 1;
    ctx.lineWidth = Math.max(2, size * 0.022);
    ctx.beginPath();
    ctx.moveTo(edge.start.x, edge.start.y);
    ctx.lineTo(edge.end.x, edge.end.y);
    ctx.stroke();
    ctx.restore();
    return;
  }
  const corner = projectCubeCorners(basis, size)
    .find(candidate => candidate.part.id === part.id && candidate.visible);
  if (!corner) return;
  ctx.save();
  ctx.beginPath();
  ctx.arc(corner.point.x, corner.point.y, Math.max(3.5, size * 0.04), 0, Math.PI * 2);
  ctx.fillStyle = palette.accent;
  ctx.globalAlpha = 0.9;
  ctx.fill();
  ctx.globalAlpha = 1;
  ctx.lineWidth = Math.max(1, size * 0.012);
  ctx.strokeStyle = palette.bevel;
  ctx.stroke();
  ctx.restore();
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
  const cornerRadius = Math.max(1.5, size * 0.03);
  const baseFont = Math.max(8, Math.min(12, Math.round(size * 0.086)));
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
    // Even after the font shrink, a long localized label stays inside its own
    // face instead of spilling onto a neighbouring face or the compass.
    traceRoundedPolygon(ctx, face.polygon, cornerRadius);
    ctx.clip();
    ctx.font = `700 ${fontSize}px ${fontFamily}`;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillStyle = isDisabled ? palette.textDisabled : palette.text;
    ctx.fillText(label, face.center.x, face.center.y);
    ctx.restore();
  }

  // The hovered/focused edge or corner paints over the faces and their labels,
  // so the target region is never hidden under a face fill.
  for (const part of [state.hoverPart, state.focusPart]) {
    if (part) drawPartHighlight(ctx, part, basis, size, palette);
  }
}
export { COMPASS_LABEL_RATIO, COMPASS_RADIUS_RATIO, COMPASS_VISIBLE_MIN, CUBE_CORNERS, CUBE_EDGES, CUBE_HALF_RATIO, facePart, partStandardView, pickCube, pickCubePart, projectCompass, projectCube, projectCubeCorners, projectCubeEdges, readCubePalette } from "./half-ratio.ts";
export type { CompassDirectionId, CompassMarker, CubeCorner, CubeDrawState, CubeEdge, CubeFace, CubeFacePart, CubePalette, CubePart, ProjectedCubeCorner, ProjectedCubeEdge } from "./half-ratio.ts";
