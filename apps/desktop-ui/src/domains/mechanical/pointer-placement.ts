// The reference's D-key placement for the mechanical overlays.
//
// When the Confirmation Corner or the selection breadcrumbs are on screen, the
// reference moves that overlay to the pointer on `D` and returns it to its
// fixed slot on the next `D`. This module owns that behaviour for both
// overlays: the pure anchor math (no DOM) and one shared React hook (the latest
// pointer sample stays in a ref, so moving the mouse never re-renders).
//
// Placement is transient UI state only. It writes no document, command or
// storage; turning the overlay off resets it, and re-enabling never restores
// the pointer position on its own.
import { useEffect, useRef, useState } from 'react';
import type { CSSProperties, RefObject } from 'react';
import { isTextEntryTarget } from '../../defaults.ts';

/** Gap between the pointer and the overlay's top-left corner, in CSS px. */
export const POINTER_PLACEMENT_OFFSET = 12;

export interface PointerPoint {
  readonly x: number;
  readonly y: number;
}

export interface ViewportSize {
  readonly width: number;
  readonly height: number;
}

export interface ElementSize {
  readonly width: number;
  readonly height: number;
}

export interface PointerAnchor {
  readonly left: number;
  readonly top: number;
}

export interface PointerPlacementState {
  readonly atPointer: boolean;
  readonly left: number | null;
  readonly top: number | null;
}

export interface PointerPlacementOptions {
  /** Whether the overlay is actually on screen and may be moved. */
  readonly enabled: boolean;
  /** A live dialog (or another popup) owns the keyboard; no placement. */
  readonly blocked?: boolean;
}

export interface PointerPlacement<T extends HTMLElement = HTMLElement> {
  /** Attach to the overlay's root node; its measured size feeds the clamp. */
  readonly ref: RefObject<T | null>;
  /** Fixed-position style while at the pointer; `undefined` restores CSS. */
  readonly style: CSSProperties | undefined;
  /** Whether this overlay is currently parked at the pointer. */
  readonly atPointer: boolean;
}

const IDLE_PLACEMENT: PointerPlacementState = Object.freeze({
  atPointer: false,
  left: null,
  top: null,
});

function finite(value: unknown, fallback: number): number {
  return typeof value === 'number' && Number.isFinite(value) ? value : fallback;
}

/**
 * Place an overlay at `pointer + offset`, clamped inside the viewport.
 *
 * The overlay's size is subtracted from the viewport so its right/bottom edge
 * never leaves the screen; an overlay larger than the viewport pins to 0.
 * Every non-finite input falls back to a safe value (0 for coordinates,
 * viewport and size; the default offset for an invalid gap) and negative
 * sizes/gaps are treated as 0. No DOM is read here.
 */
export function clampPointerAnchor(
  clientX: number,
  clientY: number,
  viewport: ViewportSize,
  size: ElementSize,
  offset: number = POINTER_PLACEMENT_OFFSET,
): PointerAnchor {
  const x = finite(clientX, 0);
  const y = finite(clientY, 0);
  const viewportWidth = Math.max(0, finite(viewport?.width, 0));
  const viewportHeight = Math.max(0, finite(viewport?.height, 0));
  const elementWidth = Math.max(0, finite(size?.width, 0));
  const elementHeight = Math.max(0, finite(size?.height, 0));
  const gap = Math.max(0, finite(offset, POINTER_PLACEMENT_OFFSET));
  const maxLeft = Math.max(0, viewportWidth - elementWidth);
  const maxTop = Math.max(0, viewportHeight - elementHeight);
  return {
    left: Math.min(Math.max(0, x + gap), maxLeft),
    top: Math.min(Math.max(0, y + gap), maxTop),
  };
}

/**
 * The fields of a keydown event that decide whether it is the placement key.
 * `defaultPrevented` is checked so a key another handler already consumed is
 * not toggled a second time.
 */
export interface PointerPlacementKeyEvent {
  readonly key?: string;
  readonly ctrlKey?: boolean;
  readonly altKey?: boolean;
  readonly metaKey?: boolean;
  readonly shiftKey?: boolean;
  readonly repeat?: boolean;
  readonly defaultPrevented?: boolean;
  readonly isComposing?: boolean;
}

/** Whether an event is a plain, first `D`/`d` press. */
export function isPointerPlacementKey(
  event: PointerPlacementKeyEvent | null | undefined,
): boolean {
  if (event === null || event === undefined) return false;
  if (event.defaultPrevented === true) return false;
  if (event.repeat === true) return false;
  if (event.isComposing === true) return false;
  if (event.ctrlKey === true || event.altKey === true || event.metaKey === true) return false;
  if (event.shiftKey === true) return false;
  return event.key === 'd' || event.key === 'D';
}

/**
 * Toggle the placement state. At the pointer, the anchor is recomputed from
 * the latest pointer sample, the measured overlay size and the viewport;
 * back at the fixed slot, the anchor fields are cleared.
 */
export function nextPointerPlacement(
  atPointer: boolean,
  point: PointerPoint,
  viewport: ViewportSize,
  size: ElementSize,
  offset: number = POINTER_PLACEMENT_OFFSET,
): PointerPlacementState {
  if (atPointer) {
    return { atPointer: false, left: null, top: null };
  }
  const anchor = clampPointerAnchor(point.x, point.y, viewport, size, offset);
  return { atPointer: true, left: anchor.left, top: anchor.top };
}

function measuredSize(element: HTMLElement | null): ElementSize {
  if (element === null) return { width: 0, height: 0 };
  const rect = element.getBoundingClientRect();
  return { width: rect.width, height: rect.height };
}

/**
 * Shared D-key pointer placement for the mechanical overlays.
 *
 * Hook order is unconditional: the effect resets the state when the overlay is
 * off or blocked, and otherwise subscribes to the window's `pointermove` (ref
 * update only) and `keydown` (the D toggle). Both listeners are removed on
 * cleanup. The keydown runs in the capture phase and consumes the handled key,
 * because the command line's type-ahead also listens for printable keys.
 */
export function usePointerPlacement<T extends HTMLElement = HTMLElement>({
  enabled,
  blocked = false,
}: PointerPlacementOptions): PointerPlacement<T> {
  const ref = useRef<T | null>(null);
  const pointerRef = useRef<{ x: number; y: number }>({
    x: Number.NaN,
    y: Number.NaN,
  });
  const placementRef = useRef<PointerPlacementState>(IDLE_PLACEMENT);
  const [placement, setPlacement] = useState<PointerPlacementState>(IDLE_PLACEMENT);

  useEffect(() => {
    if (!enabled || blocked) {
      placementRef.current = IDLE_PLACEMENT;
      setPlacement(IDLE_PLACEMENT);
      return undefined;
    }
    const onPointerMove = (event: PointerEvent): void => {
      // The latest sample lives in the ref only: no re-render per pointer move.
      pointerRef.current.x = event.clientX;
      pointerRef.current.y = event.clientY;
    };
    const onKeyDown = (event: KeyboardEvent): void => {
      if (!isPointerPlacementKey(event)) return;
      if (isTextEntryTarget(event.target) || isTextEntryTarget(document.activeElement)) return;
      const next = nextPointerPlacement(
        placementRef.current.atPointer,
        pointerRef.current,
        { width: window.innerWidth, height: window.innerHeight },
        measuredSize(ref.current),
      );
      event.preventDefault();
      event.stopPropagation();
      placementRef.current = next;
      setPlacement(next);
    };
    window.addEventListener('pointermove', onPointerMove);
    window.addEventListener('keydown', onKeyDown, true);
    return () => {
      window.removeEventListener('pointermove', onPointerMove);
      window.removeEventListener('keydown', onKeyDown, true);
    };
  }, [enabled, blocked]);

  const style: CSSProperties | undefined = placement.atPointer
    && placement.left !== null
    && placement.top !== null
    ? { position: 'fixed', left: placement.left, top: placement.top, right: 'auto' }
    : undefined;
  return { ref, style, atPointer: placement.atPointer };
}
