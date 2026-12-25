// Mechanical heads-up view toolbar drag-out: hiding a row by dragging it off
// the floating toolbar.
//
// Reordering inside the toolbar is owned by `headsup-order-store` and hiding
// rows is owned by `headsup-hidden-store`; this module only decides whether a
// finished drag session may hide the row that started it. It is pure state
// logic: no DOM, React, storage, IPC or command. The toolbar passes the
// toolbar's client rect and the drag pointer's client coordinates.
import { MECHANICAL_HEADSUP_ITEMS } from './headsup.ts';

/** A client-coordinate pointer position. */
export interface HeadsUpPointer {
  readonly x: number;
  readonly y: number;
}

/** The floating toolbar's client rect, as returned by `getBoundingClientRect`. */
export interface HeadsUpToolbarRect {
  readonly left: number;
  readonly top: number;
  readonly right: number;
  readonly bottom: number;
}

/** One finished drag, as the toolbar observed it. */
export interface HeadsUpDragOutSession {
  /** The real row id recorded on drag start, or `null` without a drag. */
  readonly sourceId: string | null;
  /** True when a toolbar button accepted the drop (a reorder/no-op). */
  readonly handled: boolean;
  /** True when the user cancelled the drag (Escape). */
  readonly cancelled: boolean;
  /** True when the pointer moved between drag start and drag end. */
  readonly moved: boolean;
  /** The pointer at drag end, or `null` without finite coordinates. */
  readonly point: HeadsUpPointer | null;
  /** The measured toolbar rect, or `null` when it cannot be measured. */
  readonly toolbarRect: HeadsUpToolbarRect | null;
}

const REAL_IDS: ReadonlySet<string> = new Set(
  MECHANICAL_HEADSUP_ITEMS.map(item => item.id),
);

/** Is `id` one of the 13 registered heads-up row ids? */
export function isHeadsUpDragId(id: string): boolean {
  return REAL_IDS.has(id);
}

/** Build a client-coordinate point, or `null` when either input is not finite. */
export function headsupDragPoint(clientX: number, clientY: number): HeadsUpPointer | null {
  if (!Number.isFinite(clientX) || !Number.isFinite(clientY)) return null;
  return { x: clientX, y: clientY };
}

/** Did the pointer actually move from drag start to drag end? */
export function headsupDragMoved(
  start: HeadsUpPointer | null,
  end: HeadsUpPointer | null,
): boolean {
  if (start === null || end === null) return false;
  return start.x !== end.x || start.y !== end.y;
}

function isFinitePoint(point: HeadsUpPointer): boolean {
  return Number.isFinite(point.x) && Number.isFinite(point.y);
}

function isFiniteRect(rect: HeadsUpToolbarRect): boolean {
  return Number.isFinite(rect.left)
    && Number.isFinite(rect.top)
    && Number.isFinite(rect.right)
    && Number.isFinite(rect.bottom);
}

/** Is `point` on or inside the closed rect? Non-finite inputs are outside. */
export function headsupPointInRect(
  point: HeadsUpPointer,
  rect: HeadsUpToolbarRect,
): boolean {
  if (!isFinitePoint(point) || !isFiniteRect(rect)) return false;
  return point.x >= rect.left && point.x <= rect.right
    && point.y >= rect.top && point.y <= rect.bottom;
}

/**
 * The row id a finished drag should hide, or `null` when it must not hide.
 *
 * A drop handled by another toolbar button (reorder), a cancelled drag, a
 * click/no-drag session, an unknown row, an unmoved pointer, and a pointer
 * still inside (or on the edge of) the toolbar rect never hide. Only an
 * unhandled, moved drag whose pointer is outside the measured toolbar rect
 * returns its real source id. The hidden store still owns the last-visible
 * refusal and the persistence of the choice.
 */
export function headsupDragOutId(session: HeadsUpDragOutSession): string | null {
  if (session.handled || session.cancelled || !session.moved) return null;
  const sourceId = session.sourceId;
  if (sourceId === null || !REAL_IDS.has(sourceId)) return null;
  const point = session.point;
  const rect = session.toolbarRect;
  if (point === null || rect === null) return null;
  if (!isFinitePoint(point) || !isFiniteRect(rect)) return null;
  if (headsupPointInRect(point, rect)) return null;
  return sourceId;
}
