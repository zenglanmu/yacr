// Strict validation of the additive `cad_status.views[]` read-back fields.
//
// `views[]` rows have always carried `name`/`is3d`/`space`. The stored camera,
// plan work plane and plan view range are additive keys from a newer host: an
// older host omits them (and the chrome then reports them as not projected),
// while a present key must be a complete, finite, internally consistent value.
// A malformed key is a contract violation, never a guessed camera.
import type { CadViewCameraStatus, CadViewWorkPlaneStatus } from './cad-status-drawing.ts';
import type { CadViewRange, WorldPoint } from './cad-status-types.ts';

function finiteNumber(value: unknown): value is number {
  return typeof value === 'number' && Number.isFinite(value);
}

/** Whether `value` is exactly three finite numbers (a world point/axis). */
function finitePoint(value: unknown): value is WorldPoint {
  return Array.isArray(value)
    && value.length === 3
    && value.every(entry => finiteNumber(entry));
}

/** Whether `value` is the stored camera block. */
function isViewCamera(value: unknown): value is CadViewCameraStatus {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const camera = value as Record<string, unknown>;
  if (!finitePoint(camera.eye) || !finitePoint(camera.target) || !finitePoint(camera.up)) {
    return false;
  }
  const up = camera.up as unknown as readonly number[];
  if (Math.hypot(up[0] ?? 0, up[1] ?? 0, up[2] ?? 0) <= 1e-12) return false;
  const orthoScale = camera.orthoScale;
  const perspectiveFov = camera.perspectiveFovRadians;
  if (camera.projection === 'orthographic') {
    return finiteNumber(orthoScale)
      && orthoScale > 0
      && (perspectiveFov === undefined || perspectiveFov === null);
  }
  if (camera.projection === 'perspective') {
    return finiteNumber(perspectiveFov)
      && perspectiveFov > 0
      && perspectiveFov < Math.PI
      && (orthoScale === undefined || orthoScale === null);
  }
  return false;
}

/** Whether `value` is the stored plan work-plane block. */
function isViewWorkPlane(value: unknown): value is CadViewWorkPlaneStatus {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const plane = value as Record<string, unknown>;
  return finitePoint(plane.origin) && finitePoint(plane.u) && finitePoint(plane.v);
}

/** Whether `value` is the stored plan view range (ordering and crop validated). */
function isViewRange(value: unknown): value is CadViewRange {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const range = value as Record<string, unknown>;
  const { top, cut, bottom, depth } = range;
  if (!finiteNumber(top) || !finiteNumber(cut) || !finiteNumber(bottom) || !finiteNumber(depth)) {
    return false;
  }
  if (!(depth <= bottom && bottom <= cut && cut <= top)) return false;
  if (range.crop === undefined || range.crop === null) return true;
  if (typeof range.crop !== 'object' || Array.isArray(range.crop)) return false;
  const crop = range.crop as Record<string, unknown>;
  if (!finiteNumber(crop.minX) || !finiteNumber(crop.minY)
    || !finiteNumber(crop.maxX) || !finiteNumber(crop.maxY)) {
    return false;
  }
  return crop.maxX > crop.minX && crop.maxY > crop.minY;
}

/** Whether `value` is one well-formed `views[]` row. */
export function isViewStatus(value: unknown): boolean {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const view = value as Record<string, unknown>;
  if (typeof view.name !== 'string'
    || view.name.trim() === ''
    || typeof view.is3d !== 'boolean'
    || (view.space !== 'model' && view.space !== 'paper' && view.space !== 'block')) {
    return false;
  }
  // Absent (or explicit null) keys are the older-host / no-value state.
  if (view.camera !== undefined && view.camera !== null && !isViewCamera(view.camera)) return false;
  if (view.workPlane !== undefined && view.workPlane !== null
    && !isViewWorkPlane(view.workPlane)) return false;
  if (view.viewRange !== undefined && view.viewRange !== null
    && !isViewRange(view.viewRange)) return false;
  return true;
}
