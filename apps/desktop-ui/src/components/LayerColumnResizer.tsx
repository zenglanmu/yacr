// One column's right-hand drag handle in the Layer Properties Manager header
// (AutoCAD 2024's draggable column boundary).
//
// This is a pure view affordance. It owns the pointer-capture session and the
// keyboard resolution (role="separator" + Left/Right arrows, an accessibility
// addition over AutoCAD's drag) and reports every candidate width to the
// palette through `onResize`; the palette keeps the width in local session
// state via `layer-columns.ts`. Nothing here talks to the host: no IPC, no
// layer-table write, no persistence.
import { useEffect, useRef, useState } from 'react';
import type { KeyboardEvent as ReactKeyboardEvent, PointerEvent as ReactPointerEvent } from 'react';
import { clampLayerColumnWidth } from '../layers/layer-columns.ts';

export interface LayerColumnResizerProps {
  /** Which layer column this handle resizes (for `data-column` and tests). */
  readonly column: string;
  /** The stored pixel width, or `null` while the column keeps its default track. */
  readonly width: number | null;
  /** Numeric fallback for a default track when the DOM cannot be measured. */
  readonly fallbackWidth: number;
  readonly minWidth: number;
  readonly maxWidth: number;
  /** Keyboard step in px (Left/Right arrows). */
  readonly step: number;
  /** Accessible name, e.g. "Resize Color column". */
  readonly resizeLabel: string;
  /** Tooltip / hint text explaining drag + arrow keys and the local-only scope. */
  readonly hint: string;
  readonly onResize: (width: number) => void;
  /** Reports drag start/end so the palette can show its resizing cursor state. */
  readonly onDragChange?: (dragging: boolean) => void;
}

interface DragSession {
  readonly pointerId: number;
  readonly startX: number;
  readonly originWidth: number;
}

export function LayerColumnResizer({
  column,
  width,
  fallbackWidth,
  minWidth,
  maxWidth,
  step,
  resizeLabel,
  hint,
  onResize,
  onDragChange,
}: LayerColumnResizerProps) {
  const handleRef = useRef<HTMLDivElement | null>(null);
  const sessionRef = useRef<DragSession | null>(null);
  const dragChangeRef = useRef(onDragChange);
  dragChangeRef.current = onDragChange;
  const [dragging, setDragging] = useState(false);
  // The measured default track (for aria-valuenow while `width` is null).
  const [measured, setMeasured] = useState<number | null>(null);

  /** The live width of the header cell this handle sits in, when it has layout. */
  const readRenderedWidth = (): number | null => {
    const parent = handleRef.current?.parentElement ?? null;
    const rendered = parent ? Math.round(parent.getBoundingClientRect().width) : 0;
    return rendered > 0 ? rendered : null;
  };

  const finishDrag = (pointerId?: number, releaseCapture = true) => {
    const session = sessionRef.current;
    if (!session) return;
    if (pointerId !== undefined && session.pointerId !== pointerId) return;
    sessionRef.current = null;
    if (releaseCapture) {
      const handle = handleRef.current;
      if (handle && handle.hasPointerCapture?.(session.pointerId)) {
        handle.releasePointerCapture(session.pointerId);
      }
    }
    setDragging(false);
    dragChangeRef.current?.(false);
  };

  // If the column is hidden mid-drag (or the palette unmounts), drop the
  // session and clear the palette's cursor state.
  useEffect(() => () => {
    if (!sessionRef.current) return;
    sessionRef.current = null;
    dragChangeRef.current?.(false);
  }, []);

  const onPointerDown = (event: ReactPointerEvent<HTMLDivElement>) => {
    if (event.button !== 0) return;
    // Never let the press reach the sort button or select row/header text.
    event.preventDefault();
    event.stopPropagation();
    const originWidth = readRenderedWidth() ?? width ?? fallbackWidth;
    const handle = event.currentTarget;
    // A synthetic pointer event (probes, tests) has no active pointer to
    // capture, and the browser throws rather than ignoring it; the drag session
    // below still tracks pointermove on the handle either way.
    try {
      handle.setPointerCapture?.(event.pointerId);
    } catch {
      /* capture is best-effort; the session still owns the drag */
    }
    handle.focus?.({ preventScroll: true });
    sessionRef.current = { pointerId: event.pointerId, startX: event.clientX, originWidth };
    setMeasured(originWidth);
    setDragging(true);
    dragChangeRef.current?.(true);
  };

  const onPointerMove = (event: ReactPointerEvent<HTMLDivElement>) => {
    const session = sessionRef.current;
    if (!session || session.pointerId !== event.pointerId) return;
    event.preventDefault();
    const next = clampLayerColumnWidth(session.originWidth + (event.clientX - session.startX));
    onResize(next);
  };

  const onPointerUp = (event: ReactPointerEvent<HTMLDivElement>) => {
    finishDrag(event.pointerId);
  };

  const onPointerCancel = (event: ReactPointerEvent<HTMLDivElement>) => {
    finishDrag(event.pointerId);
  };

  const onLostPointerCapture = (event: ReactPointerEvent<HTMLDivElement>) => {
    finishDrag(event.pointerId, false);
  };

  const onKeyDown = (event: ReactKeyboardEvent<HTMLDivElement>) => {
    if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
    event.preventDefault();
    event.stopPropagation();
    const base = width ?? readRenderedWidth() ?? fallbackWidth;
    const delta = event.key === 'ArrowRight' ? step : -step;
    onResize(clampLayerColumnWidth(base + delta));
  };

  const onFocus = () => {
    setMeasured(readRenderedWidth() ?? width ?? fallbackWidth);
  };

  const effectiveWidth = clampLayerColumnWidth(width ?? measured ?? fallbackWidth);
  const className = ['layers__resizer', dragging ? 'is-dragging' : ''].filter(Boolean).join(' ');

  return (
    <div
      ref={handleRef}
      className={className}
      role="separator"
      aria-orientation="vertical"
      aria-label={resizeLabel}
      aria-valuemin={minWidth}
      aria-valuemax={maxWidth}
      aria-valuenow={Math.round(effectiveWidth)}
      title={hint}
      data-column={column}
      tabIndex={0}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={onPointerUp}
      onPointerCancel={onPointerCancel}
      onLostPointerCapture={onLostPointerCapture}
      onKeyDown={onKeyDown}
      onFocus={onFocus}
      onBlur={() => finishDrag()}
    />
  );
}
