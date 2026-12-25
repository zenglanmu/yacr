// Mechanical heads-up view toolbar drag-in: showing a hidden row by dragging it
// back from the Customize dialog onto the floating toolbar.
//
// Hiding rows is owned by `headsup-hidden-store`; this module only decides
// whether a drop from the dialog may show the row that started it. It is pure
// state logic: no DOM, React, storage, IPC or command. The dialog passes the
// hidden id set, the drop pointer's client coordinates and the measured
// `.sw-headsup` toolbar rect.
import { MECHANICAL_HEADSUP_ITEMS } from './headsup.ts';
import { headsupPointInRect } from './headsup-drag-out.ts';
import type { HeadsUpPointer, HeadsUpToolbarRect } from './headsup-drag-out.ts';

/** One drop observed by the Customize dialog. */
export interface HeadsUpDragInSession {
  /** The real row id written to `dataTransfer` on drag start, or `null` without a drag. */
  readonly sourceId: string | null;
  /** The real row ids currently hidden in the existing hidden-row store. */
  readonly hiddenIds: ReadonlySet<string>;
  /** The pointer at drop, or `null` without finite coordinates. */
  readonly point: HeadsUpPointer | null;
  /** The measured toolbar rect, or `null` when it cannot be measured. */
  readonly toolbarRect: HeadsUpToolbarRect | null;
}

const REAL_IDS: ReadonlySet<string> = new Set(
  MECHANICAL_HEADSUP_ITEMS.map(item => item.id),
);

/**
 * The row id a dialog drag should show again, or `null` when it must not.
 *
 * Only a real registered row that is currently hidden and released on or inside
 * the closed measured toolbar rect shows. Unknown ids, rows that are already
 * visible, missing or non-finite coordinates or rects, and drops outside the
 * rect never show. The hidden store still owns the persistence of the choice.
 */
export function headsupDragInId(session: HeadsUpDragInSession): string | null {
  const sourceId = session.sourceId;
  if (sourceId === null || !REAL_IDS.has(sourceId)) return null;
  if (!session.hiddenIds.has(sourceId)) return null;
  const point = session.point;
  const rect = session.toolbarRect;
  if (point === null || rect === null) return null;
  if (!headsupPointInRect(point, rect)) return null;
  return sourceId;
}
