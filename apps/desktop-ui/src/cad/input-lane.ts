// A single ordered IPC lane. Continuous events may merge only at the tail,
// never across a discrete gesture boundary. Capacity reserves terminal events.
import { isReportableRect, metricsKey, pointerPosition, rectFromElement } from './metrics.ts';
import type { PartitionRect, PointerPositionEvent } from './metrics.ts';
import { GesturePinch, wheelPinchScale } from './dom-pinch.ts';
import type { WebKitGestureEvent } from './dom-pinch.ts';

// Upper bound (ms) on how long a coalesced `pointermove` may wait for the
// animation frame. `requestAnimationFrame` is throttled or suspended in an
// occluded/unfocused webview — exactly the last evidence runs — so relying on
// the frame alone can buffer a move forever (until a press/release/leave forces
// a flush). A short timer guarantees delivery within this bound while the rAF
// path stays the preferred flush.
const MOVE_FLUSH_FALLBACK_MS = 8;
// Upper bound (ms) on how long a resize report may wait for the animation frame.
// The same rAF throttling applies; a resize report that never runs leaves the
// host's native CAD surface at its previous rect, which a transparent
// `native-below` window exposes as the desktop showing through the canvas.
const RESIZE_FLUSH_FALLBACK_MS = 120;
// Delay before the one reconciliation re-report of a changed partition rect.
//
// A native host applies the composited surface geometry only for an **accepted**
// report, so one lost report (a throttled frame, a refused IPC, a rejected rect)
// would leave the surface at the old rect forever — and a transparent window
// then shows the desktop through the uncovered canvas. Every real geometry change
// schedules exactly one delayed re-send of the then-current rect, so the steady
// state costs nothing.
const RESIZE_RECONCILE_DELAY_MS = 1500;
// How long after `gestureend` a `ctrl`+wheel is still read as part of the same
// WebKit pinch. WebKit 15+ (macOS Safari/WKWebView) reports one trackpad pinch
// as **both** the `gesturestart/change/end` sequence and `ctrl`+wheel; the
// gesture is authoritative, and this tail covers a wheel that arrives just
// after `gestureend` (the two signals are not ordered). A wheel in that window
// still cancels the page zoom; it just does not zoom CAD a second time.
const GESTURE_WHEEL_GUARD_MS = 500;

/**
 * A monotonic timestamp for the gesture/wheel dedupe window.
 *
 * `performance.now()` is the browser's clock; the fallbacks keep the binding
 * usable in a fake harness (and any non-browser test environment) without
 * changing behaviour, since only elapsed milliseconds matter.
 */
function eventNow(): number {
  return typeof performance !== 'undefined' ? performance.now() : Date.now();
}

/**
 * One queued input message.
 *
 * `kind` is the wire discriminator; every other field is that kind's payload
 * (`x`/`y`, `button`, `shift`, wheel `dx`/`dy`, resize metrics, …) and is
 * forwarded verbatim. `sequence` is assigned by the lane, never by a caller.
 */
export interface QueueInput {
  kind: string;
  sequence?: number;
  dx?: number;
  dy?: number;
  scale?: number;
  /** Optional pinch gesture boundary: `begin` | `update` | `end`. */
  phase?: string;
  [field: string]: unknown;
}

/** The completed-send callback (`cad_command`/`probe_input` style IPC). */
export type SendInput = (input: QueueInput) => unknown;

/** Error sink for a failed send; receives the failure as text. */
export type ReportError = (reason: string) => void;

/** The ordered lane the pointer binding pushes into. */
export interface InputLane {
  /** Whether a new gesture may start (capacity reserved for terminal events). */
  canStart(): boolean;
  /** Enqueue one message; `false` when it was dropped. */
  push(input: QueueInput): boolean;
  /** Messages still queued or in flight. */
  pending(): number;
  /** Drop everything; later pushes are refused and in-flight failures go unreported. */
  dispose(): void;
}

export function createInputLane(send: SendInput, onError: ReportError, capacity = 64): InputLane {
  const queue: QueueInput[] = [];
  let busy = false;
  let sequence = 0;
  let disposed = false;
  const continuous = new Set(['pointer_move', 'wheel', 'pinch']);
  const mergeable = new Set([...continuous, 'resize']);
  async function drain(): Promise<void> {
    if (busy || disposed) return;
    busy = true;
    while (queue.length && !disposed) {
      const input = queue.shift();
      if (input === undefined) break;
      try {
        await send(input);
      } catch (error) {
        // A **disposed** lane never reports. `dispose()` is what a carrier
        // switch (or an unmount) does, and a send that was already in flight
        // rejects *after* it — e.g. a `resize` on a `dom-canvas` host, where
        // `probe_input` is not a command the runtime serves. Surfacing that as
        // a UI error banner reports a refusal nobody asked for any more. A live
        // lane keeps exactly today's behaviour.
        if (!disposed) onError(String(error));
      }
    }
    busy = false;
  }
  return {
    canStart: () => !disposed && queue.length < capacity - 16,
    push(input: QueueInput): boolean {
      if (disposed) return false;
      const tail = queue.at(-1);
      // A terminal (`end`) pinch and a fresh `begin` are gesture boundaries,
      // never merged away. Consecutive samples of one run merge: a `begin` stays
      // `begin` (the merged message still opens the run), later `update`s merge
      // into it, and legacy unphased samples only merge with unphased ones.
      const pinchMerges = input.kind === 'pinch'
        && ((tail?.phase === 'begin' && input.phase === 'update')
          || (tail?.phase === 'update' && input.phase === 'update')
          || (tail?.phase === undefined && input.phase === undefined));
      if (mergeable.has(input.kind) && tail?.kind === input.kind
        && (input.kind !== 'pinch' || pinchMerges)) {
        const next: QueueInput = { ...input, sequence: ++sequence };
        if (input.kind === 'wheel') {
          next.dx = (tail.dx ?? 0) + (input.dx ?? 0);
          next.dy = (tail.dy ?? 0) + (input.dy ?? 0);
        } else if (input.kind === 'pinch') {
          // Two pinch samples describe one cumulative gesture: positions are
          // latest-wins (like a move), incremental deltas add up, and the
          // incremental zoom multipliers compose by multiplication.
          next.dx = (tail.dx ?? 0) + (input.dx ?? 0);
          next.dy = (tail.dy ?? 0) + (input.dy ?? 0);
          next.scale = (tail.scale ?? 1) * (input.scale ?? 1);
          // Keep the first member's boundary: a merged begin/update stays a
          // begin, and an unphased legacy sample carries no `phase` field at all.
          if (tail.phase === undefined) delete next.phase;
          else next.phase = tail.phase;
        }
        queue[queue.length - 1] = next;
        return true;
      }
      const limit = continuous.has(input.kind) ? capacity - 8 : capacity;
      if (queue.length >= limit) {
        if (!continuous.has(input.kind)) onError('IPC_QUEUE_CAPACITY');
        return false;
      }
      queue.push({ ...input, sequence: ++sequence });
      void drain();
      return true;
    },
    pending: () => queue.length + Number(busy),
    dispose(): void { disposed = true; queue.length = 0; },
  };
}

/** The two suspension reasons the CAD pointer lane tracks. */
export type SuspendReason = 'textFocus' | 'popupOpen';

/** The two-reason suspension gate (see [`createSuspendGate`]). */
export interface SuspendGate {
  /** Set one reason; `false` when the argument was not a known reason or a real change. */
  set(reason: string, value: unknown): boolean;
  /** Re-assert the current state onto a freshly bound lane. */
  sync(): boolean;
  /** Whether the lane is suspended right now. */
  isSuspended(): boolean;
  /** A snapshot of both reasons. */
  reasons(): { readonly textFocus: boolean; readonly popupOpen: boolean };
}

/**
 * Two-reason suspension gate for the CAD pointer lane (N5).
 *
 * `textFocus` — the command line owns the keyboard;
 * `popupOpen`  — the host has a modal dialog open.
 *
 * The lane stays suspended while **either** reason holds, and each owner may
 * clear only its own. Before this gate the command line's unconditional
 * `onBlur` (any outside press blurs it) resumed the lane underneath an open
 * popup, so forwarded-but-refused events surfaced as error banners on the main
 * window while the user was looking at the dialog.
 *
 * `apply(suspended)` runs on every real state change, and [`sync`] re-asserts
 * the current state onto a freshly bound lane (a remount must not resume while
 * a reason still holds). `set` reports whether the reason actually changed, so
 * a status poll with the same popup state applies nothing.
 */
export function createSuspendGate(apply: (suspended: boolean) => void = () => {}): SuspendGate {
  const reasons: Record<SuspendReason, boolean> = { textFocus: false, popupOpen: false };
  const suspended = (): boolean => reasons.textFocus || reasons.popupOpen;
  const known = (reason: string): reason is SuspendReason => Object.prototype.hasOwnProperty.call(reasons, reason);
  return {
    set(reason: string, value: unknown): boolean {
      if (!known(reason)) return false;
      // Only a real boolean participates: a truthy/falsy non-boolean is a
      // caller bug, and "not true" must never be read as "release the lane".
      if (typeof value !== 'boolean') return false;
      if (reasons[reason] === value) return false;
      reasons[reason] = value;
      apply(suspended());
      return true;
    },
    /** Re-assert the current state onto a freshly bound lane. */
    sync(): boolean {
      const value = suspended();
      apply(value);
      return value;
    },
    isSuspended: suspended,
    reasons: () => ({ ...reasons }),
  };
}
