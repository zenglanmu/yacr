// Split out of `input.ts` (piece 2) to keep both files within the 500-line gate.
import { isReportableRect, metricsKey, pointerPosition, rectFromElement } from './metrics.ts';
import type { PartitionRect, PointerPositionEvent } from './metrics.ts';
import { GesturePinch, wheelPinchScale } from './dom-pinch.ts';
import type { WebKitGestureEvent } from './dom-pinch.ts';
import { deviceField, modifierFields, pinchPair } from './input-fields.ts';
import type { InputDevice } from './input-fields.ts';
import { PinchArbiter } from './pinch-intent.ts';
import type { PinchGeometry, PinchOptions } from './pinch-intent.ts';
import type { InputLane, QueueInput } from './input-lane.ts';
import {
  GESTURE_WHEEL_GUARD_MS,
  MOVE_FLUSH_FALLBACK_MS,
  RESIZE_FLUSH_FALLBACK_MS,
  RESIZE_RECONCILE_DELAY_MS,
  eventNow,
} from './input-timing.ts';


/** One pressed contact tracked by [`bindProbeInput`]. */
interface Contact {
  x: number;
  y: number;
  device?: InputDevice;
}

/**
 * The window surface [`bindProbeInput`] needs. Structural, so the real `window`
 * and the fake environments the tests pass both fit.
 */
export interface ProbeEnv {
  readonly devicePixelRatio: number;
  readonly innerHeight: number;
  readonly ResizeObserver: typeof ResizeObserver;
  requestAnimationFrame(callback: FrameRequestCallback): number;
  cancelAnimationFrame(handle: number): void;
  setTimeout(handler: () => void, timeout?: number): number;
  clearTimeout(handle: number): void;
  matchMedia(query: string): MediaQueryList;
  addEventListener(type: string, listener: EventListener): void;
  removeEventListener(type: string, listener: EventListener): void;
}

/** The live binding, as `App.jsx` holds it. */
export interface ProbeInputBinding {
  /** Stop (or resume) forwarding; suspending cancels any gesture in flight. */
  suspend(value: boolean): void;
  /** Detach every listener and observer. */
  dispose(): void;
}

/**
 * The current two-finger gesture policy, read when a pinch begins.
 *
 * A provider (not a value) because the carrier's settings arrive after the
 * binding mounts and may change while it lives; the binding must not re-create
 * itself (and cancel a gesture) just because an option was edited.
 */
export type PinchOptionsProvider = () => (Partial<PinchOptions> | null | undefined);
export type { Contact };
