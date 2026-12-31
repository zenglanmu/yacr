// The pointer binding: one ordered IPC lane, coalesced moves, the pinch shapes and
// the partition reports. The lane, the modifier fields and the timing constants
// live in the sibling modules and are re-exported here.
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
import type { Contact, PinchOptionsProvider, ProbeEnv, ProbeInputBinding } from "./probe-env.ts";
export * from './input-lane.ts';
export * from './input-fields.ts';
export * from './input-timing.ts';

export function bindProbeInput(
  element: HTMLElement,
  lane: InputLane,
  env: ProbeEnv = window,
  pinchOptions?: PinchOptionsProvider,
): ProbeInputBinding {
  // Every pressed contact, keyed by `pointerId`. A single entry is exactly the
  // old single `active` pointer; a second touch/pen contact turns the map into a
  // pinch. `mouse` contacts never pair with `mouse` (the old "second press is
  // ignored" behaviour).
  const contacts = new Map<number, Contact>();
  let pinching = false;
  // After a pinch ends, its remaining fingers are held until every one lifts:
  // a late move/up must not become a stray pan, box select or tap.
  let ignoring = false;
  // The two pointer ids that own the pinch. A third contact can lift without
  // changing them; when an owner lifts, the surviving pair re-arms the arbiter.
  let pinchIds: [number, number] | null = null;
  // One two-finger gesture is either a pure pan or a pure zoom (see
  // `pinch-intent.ts`); the host receives only one channel per sample.
  const pinchArbiter = new PinchArbiter();
  let move: QueueInput | null = null;
  let frame: number | null = null;
  let timer: number | null = null;
  let resizeFrame: number | null = null;
  let resizeFallback: number | null = null;
  let reconcileTimer: number | null = null;
  let accepting = true;
  // WebKit 15+ (macOS) sends a trackpad pinch as **both** the `gesture*`
  // sequence and `ctrl`+wheel. These two track that overlap so one pinch stays
  // one CAD zoom: `lastGestureAt` starts at `-Infinity`, so a ctrl+wheel before
  // any gesture is never mistaken for a pinch echo.
  let gestureActive = false;
  let lastGestureAt = Number.NEGATIVE_INFINITY;
  // `button` is the DOM `MouseEvent.button` (0 primary / 1 middle / 2 secondary).
  // It is only meaningful on a press/release, so it rides `pointer_down` and
  // `pointer_up`; a `pointermove` (and a wheel) reports no button change as `-1`,
  // and the wire refuses anything outside `0..=2` — including that `-1` — instead
  // of guessing. Those kinds therefore omit the field entirely (never `null`,
  // `0` or `-1`), leaving the host to treat the omission as the pressed/primary
  // button. Normalizing this DOM quirk here matches the wheel-delta
  // normalization below.
  // Both the pointer handlers and the wheel handler carry a client position, so
  // the shared type is their common base (`PointerEvent`/`WheelEvent` are both
  // `MouseEvent`s). The WebKit gesture event carries `clientX/clientY` too.
  const position = (event: PointerPositionEvent): { x: number; y: number } => pointerPosition(element, event);
  // One layout read for a move: the point and the rect that sizes it come from
  // the same `getBoundingClientRect()`. A pointermove must not force layout twice
  // (50–120 events/s), so continuous moves use this instead of `position` plus
  // `resize`.
  const positionAndRect = (event: MouseEvent): { at: { x: number; y: number }; rect: PartitionRect } => {
    const rect = rectFromElement(element, env.devicePixelRatio || 1);
    return { at: { x: event.clientX - rect.x, y: event.clientY - rect.y }, rect };
  };
  const buttonField = (event: PointerEvent): { button?: number } => (event.button >= 0 ? { button: event.button } : {});
  const flush = (): void => {
    if (frame !== null) env.cancelAnimationFrame(frame);
    frame = null;
    if (timer !== null) env.clearTimeout(timer);
    timer = null;
    if (move) lane.push(move);
    move = null;
  };
  const bufferMove = (input: QueueInput): void => {
    move = input;
    // Preferred flush: one coalescing frame for the whole move burst. The timer
    // is scheduled exactly once per dirty buffer (both handles are cleared by
    // `flush`), so at most one pending flush exists; whichever fires first wins
    // and cancels the other, giving exactly-once, latest-wins delivery even
    // when `requestAnimationFrame` never ticks.
    if (frame === null) frame = env.requestAnimationFrame(() => { frame = null; flush(); });
    if (timer === null) timer = env.setTimeout(flush, MOVE_FLUSH_FALLBACK_MS);
  };
  // One bracketed pinch run: the first committed sample sends `phase: 'begin'`,
  // later samples `phase: 'update'`, and exactly one terminal `phase: 'end'`
  // sample closes the host's navigation-history segment. The three sources
  // (two-finger pointer pinch, WebKit `gesture*`, the `ctrl`+wheel trackpad
  // pinch stream) all go through these two helpers, so every begin is balanced
  // by one end. `lastPinchAt` keeps the last anchor so the end frame carries a
  // finite position the host can validate.
  let pinchRunOpen = false;
  let lastPinchAt: { x: number; y: number } | null = null;
  let ctrlPinchTimer: number | null = null;
  const emitPinchSample = (sample: { x: number; y: number; dx: number; dy: number; scale: number }): void => {
    const phase = pinchRunOpen ? 'update' : 'begin';
    pinchRunOpen = true;
    lastPinchAt = { x: sample.x, y: sample.y };
    lane.push({ kind: 'pinch', ...sample, phase });
  };
  const closePinchRun = (): void => {
    if (ctrlPinchTimer !== null) { env.clearTimeout(ctrlPinchTimer); ctrlPinchTimer = null; }
    if (!pinchRunOpen) return;
    pinchRunOpen = false;
    const at = lastPinchAt ?? { x: 0, y: 0 };
    lastPinchAt = null;
    // `dx`/`dy` 0 and `scale` 1: the end frame never moves the camera; the host
    // only closes the segment (the same rule as `cad_orbit`'s `end` phase).
    lane.push({ kind: 'pinch', x: at.x, y: at.y, dx: 0, dy: 0, scale: 1, phase: 'end' });
  };
  // A `ctrl`+wheel trackpad pinch (WebView2/Chromium) has no DOM end event: a
  // burst of samples is one gesture, closed after the same `GESTURE_WHEEL_GUARD_MS`
  // silence the WebKit echo guard already uses.
  const scheduleCtrlPinchEnd = (): void => {
    if (ctrlPinchTimer !== null) env.clearTimeout(ctrlPinchTimer);
    ctrlPinchTimer = env.setTimeout(() => {
      ctrlPinchTimer = null;
      closePinchRun();
    }, GESTURE_WHEEL_GUARD_MS);
  };
  const release = (id: number): void => {
    if (element.hasPointerCapture(id)) element.releasePointerCapture(id);
  };
  // The two oldest contacts own the pinch; a third contact is tracked (so its
  // release still counts) without becoming part of the midpoint/distance.
  const pair = (): [Contact, Contact] | null => {
    const iterator = contacts.values();
    const first = iterator.next();
    const second = iterator.next();
    if (first.done || second.done) return null;
    return [first.value, second.value];
  };
  const pairIds = (): [number, number] | null => {
    const iterator = contacts.keys();
    const first = iterator.next();
    const second = iterator.next();
    if (first.done || second.done) return null;
    return [first.value, second.value];
  };
  const pinchPoints = (): [PinchGeometry, PinchGeometry] | null => {
    const both = pair();
    if (both === null) return null;
    return [{ x: both[0].x, y: both[0].y }, { x: both[1].x, y: both[1].y }];
  };
  const beginPinch = (): void => {
    // A leftover `ctrl`+wheel pinch run is a different gesture: close it before
    // the two-finger gesture opens its own segment.
    closePinchRun();
    pinching = true;
    ignoring = false;
    pinchIds = pairIds();
    pinchArbiter.configure(pinchOptions?.() ?? {});
    const points = pinchPoints();
    if (points === null) pinchArbiter.reset();
    else pinchArbiter.begin(points[0], points[1]);
  };
  // A surviving pair re-arms the arbiter only when the owning ids actually
  // changed: a third finger lifting leaves the two owners untouched and must
  // not reset a channel that is already committed.
  const rebasePinch = (): void => {
    const ids = pairIds();
    if (ids === null) {
      pinchArbiter.reset();
      return;
    }
    const changed = pinchIds === null || ids[0] !== pinchIds[0] || ids[1] !== pinchIds[1];
    if (!changed) return;
    pinchIds = ids;
    pinchArbiter.configure(pinchOptions?.() ?? {});
    const points = pinchPoints();
    if (points === null) pinchArbiter.reset();
    else pinchArbiter.begin(points[0], points[1]);
  };
  // Ends a pinch without touching the remaining contacts: they stay in the map
  // (and keep their capture) until each lifts, but every event they send is
  // swallowed while `ignoring` is set.
  const endPinch = (): void => {
    pinching = false;
    pinchIds = null;
    pinchArbiter.reset();
    flush();
    // Close the history segment before the cancel the host also receives.
    closePinchRun();
    lane.push({ kind: 'pointer_cancel' });
    ignoring = contacts.size > 0;
  };
  const cancel = (device?: { readonly pointerType?: string }): void => {
    flush();
    // A blur/suspend/pointercancel ends an open pinch segment (keeping whatever
    // it already recorded on the host) before the press is cancelled.
    closePinchRun();
    // A pinch is still a gesture the host owns until it sees its cancel; a
    // post-pinch ignored contact is not, so a later blur must not cancel twice.
    if (pinching || (!ignoring && contacts.size > 0)) {
      lane.push({ kind: 'pointer_cancel', ...deviceField(device) });
    }
    const ids = [...contacts.keys()];
    contacts.clear();
    pinching = false;
    ignoring = false;
    pinchIds = null;
    pinchArbiter.reset();
    for (const id of ids) release(id);
  };
  const down = (event: Event): void => {
    const pointer = event as PointerEvent;
    if (!accepting || ignoring) return;
    const at = position(pointer);
    const device = deviceField(pointer).device;
    if (pinching) {
      // A third finger neither starts a gesture nor joins the pair, but its
      // release is tracked so the post-pinch ignore covers it too.
      contacts.set(pointer.pointerId, { ...at, device });
      return;
    }
    if (contacts.size === 0) {
      if (!lane.canStart()) return;
      resize();
      flush();
      closePinchRun();
      contacts.set(pointer.pointerId, { ...at, device });
      element.setPointerCapture(pointer.pointerId);
      lane.push({ kind: 'pointer_down', ...at, ...buttonField(pointer), ...modifierFields(pointer), ...deviceField(pointer) });
      return;
    }
    const first = contacts.values().next();
    if (first.done || !pinchPair(first.value.device, device)) return;
    // The single-contact gesture/tool ends exactly once, then the two contacts
    // become a pinch. No `pointer_down` is sent for the second finger.
    resize();
    flush();
    contacts.set(pointer.pointerId, { ...at, device });
    element.setPointerCapture(pointer.pointerId);
    lane.push({ kind: 'pointer_cancel' });
    beginPinch();
  };
  const moving = (event: Event): void => {
    const pointer = event as PointerEvent;
    if (!accepting) return;
    const contact = contacts.get(pointer.pointerId);
    const { at, rect } = positionAndRect(pointer);
    if (pinching) {
      if (contact === undefined) return;
      contact.x = at.x;
      contact.y = at.y;
      reportRect(rect);
      const points = pinchPoints();
      if (points === null) return;
      // The arbiter owns the decision: it reports at most one channel, and
      // `null` while the gesture is still inside its deadzone.
      const sample = pinchArbiter.sample(points[0], points[1]);
      if (sample !== null) emitPinchSample(sample);
      return;
    }
    if (ignoring) return;
    if (contact === undefined) {
      // No contact means hover; while a press owns the gesture another pointer's
      // move is not hover and must not tint or drag.
      if (contacts.size > 0) return;
      reportRect(rect);
      bufferMove({ kind: 'pointer_move', ...at, ...deviceField(pointer) });
      return;
    }
    if (contacts.size !== 1) return;
    reportRect(rect);
    bufferMove({ kind: 'pointer_move', ...at, ...deviceField(pointer) });
  };
  const up = (event: Event): void => {
    const pointer = event as PointerEvent;
    const id = pointer.pointerId;
    if (ignoring) {
      if (contacts.delete(id)) release(id);
      if (contacts.size === 0) ignoring = false;
      return;
    }
    if (pinching) {
      if (!contacts.has(id)) return;
      contacts.delete(id);
      release(id);
      if (contacts.size < 2) endPinch();
      else rebasePinch();
      return;
    }
    if (!contacts.has(id)) return;
    resize();
    flush();
    lane.push({ kind: 'pointer_up', ...position(pointer), ...buttonField(pointer), ...modifierFields(pointer), ...deviceField(pointer) });
    contacts.delete(id);
    release(id);
  };
  const cancelled = (event: Event): void => {
    const pointer = event as PointerEvent;
    const id = pointer.pointerId;
    if (ignoring) {
      if (contacts.delete(id)) release(id);
      if (contacts.size === 0) ignoring = false;
      return;
    }
    if (pinching) {
      if (!contacts.has(id)) return;
      contacts.delete(id);
      release(id);
      if (contacts.size < 2) endPinch();
      else rebasePinch();
      return;
    }
    if (contacts.has(id)) cancel(pointer);
  };
  // Leaving the surface clears the host's hover highlight. It carries no
  // position, button or metrics: the host only needs to know the pointer is
  // gone. A press owns the gesture (and a captured pointer should not report a
  // leave mid-capture at all), so an active press is never disturbed here.
  // Any coalesced move is flushed first, exactly like `down`/`up`/`wheel`, so an
  // in-flight move can never arrive *after* the leave and re-tint hover from a
  // stale in-surface position.
  const leave = (): void => {
    if (contacts.size > 0) return;
    flush();
    lane.push({ kind: 'pointer_leave' });
  };
  const wheel = (event: Event): void => {
    const wheelEvent = event as WheelEvent;
    // Unconditional: `ctrl`+wheel is WebView2/Chromium's trackpad-pinch signal,
    // and letting either shape through zooms the page instead of the drawing.
    wheelEvent.preventDefault();
    if (wheelEvent.ctrlKey) {
      // WebKit 15+ reports the same pinch as both a gesture and `ctrl`+wheel;
      // the gesture is authoritative. The page zoom above is still cancelled,
      // this sample is just not a second CAD zoom. (WebView2 only sends the
      // wheel form, and no gesture ever ran, so its path is untouched.)
      if (gestureActive || eventNow() - lastGestureAt < GESTURE_WHEEL_GUARD_MS) return;
    }
    if (!accepting) return;
    resize();
    flush();
    // Wheel deltas are normalized to CSS pixels, including line/page modes.
    const factor = wheelEvent.deltaMode === 1 ? 16 : wheelEvent.deltaMode === 2 ? env.innerHeight : 1;
    const dy = wheelEvent.deltaY * factor;
    if (wheelEvent.ctrlKey) {
      // A ctrl-modified wheel is a trackpad pinch on WebView2/Chromium, not a
      // wheel notch, so it travels as one pinch sample: no midpoint pan and a
      // purely incremental zoom multiplier. Anchored at the pointer, which the
      // host applies about the pinch midpoint (`zoom_continuously`). WebView2
      // quantizes the delta to 120-multiples, so the magnitude is coarse but
      // the sign (and therefore the zoom direction) is exact.
      emitPinchSample({ ...position(wheelEvent), dx: 0, dy: 0, scale: wheelPinchScale(dy) });
      scheduleCtrlPinchEnd();
      return;
    }
    lane.push({
      kind: 'wheel',
      ...position(wheelEvent),
      dx: wheelEvent.deltaX * factor,
      dy,
    });
  };
  // The WebKit gesture sequence (WKWebView/Safari) is the other DOM shape of a
  // trackpad pinch. `defaults.ts` also cancels the page zoom; these listeners
  // are what turn the gesture into a CAD zoom on a `native-below` carrier.
  const gesturePinch = new GesturePinch();
  const gestureStart = (event: Event): void => {
    event.preventDefault();
    // A new WebKit gesture is a new segment: any leftover ctrl+wheel pinch run
    // closes first.
    closePinchRun();
    gestureActive = true;
    gesturePinch.start((event as unknown as WebKitGestureEvent).scale);
  };
  const gestureChange = (event: Event): void => {
    event.preventDefault();
    // Every sample keeps the wheel guard closed, not only the first: WebKit may
    // interleave the two signals for the whole pinch.
    gestureActive = true;
    lastGestureAt = eventNow();
    const gestureEvent = event as unknown as WebKitGestureEvent;
    // The baseline advances even while the lane is suspended, so resuming does
    // not apply a cumulative scale that was already consumed.
    const ratio = gesturePinch.change(gestureEvent.scale);
    if (ratio === null || !accepting) return;
    resize();
    flush();
    emitPinchSample({ ...position(gestureEvent), dx: 0, dy: 0, scale: ratio });
  };
  const gestureEnd = (event: Event): void => {
    event.preventDefault();
    gestureActive = false;
    // Opened here, not closed: the guard stays closed for the tail window so a
    // wheel belonging to this pinch cannot add a second zoom after it ended.
    lastGestureAt = eventNow();
    gesturePinch.end();
    closePinchRun();
  };
  const blur = (): void => { cancel(); lane.push({ kind: 'blur' }); };
  let lastMetrics = '';
  /**
   * Publish a rect the caller already measured (one layout read per move).
   *
   * `force` re-sends an unchanged rect with a fresh lane sequence: the host's
   * layout tracker rejects an equal sequence, so this is what lets the delayed
   * reconciliation heal a report the host never applied.
   */
  const reportRect = (rect: PartitionRect, force = false): void => {
    const data = { kind: 'resize', ...rect };
    if (!isReportableRect(data)) return;
    const key = metricsKey(data);
    if (force || key !== lastMetrics) {
      flush();
      if (lane.push(data) !== false) {
        // The startup report is the host's presenter gate (no rect, no CAD at
        // all), not a geometry *change*; the delayed retry covers changes, so a
        // startup failure stays a visible no-CAD startup rather than a stale
        // surface.
        const initial = lastMetrics === '';
        lastMetrics = key;
        if (!force && !initial) scheduleReconcile();
      }
    }
  };
  const resize = (force = false): void => {
    reportRect(rectFromElement(element, env.devicePixelRatio || 1), force);
  };
  /**
   * Arm the one delayed reconciliation re-report of the current rect.
   *
   * Debounced: an interactive resize re-arms it on every changed rect, so it
   * fires once, `RESIZE_RECONCILE_DELAY_MS` after the layout settles.
   */
  const scheduleReconcile = (): void => {
    if (reconcileTimer !== null) env.clearTimeout(reconcileTimer);
    reconcileTimer = env.setTimeout(() => {
      reconcileTimer = null;
      resize(true);
    }, RESIZE_RECONCILE_DELAY_MS);
  };
  const clearResizeFallback = (): void => {
    if (resizeFallback !== null) {
      env.clearTimeout(resizeFallback);
      resizeFallback = null;
    }
  };
  /**
   * Report the partition on the next animation frame, with a timer fallback.
   *
   * `requestAnimationFrame` is throttled or suspended in an occluded/unfocused
   * webview (the same reason the pointer-move path has a timer). A resize report
   * that never runs would leave the native surface at the previous rect; the
   * timer guarantees delivery within [`RESIZE_FLUSH_FALLBACK_MS`]. Both paths
   * report at most once: whichever runs first clears the other.
   */
  const scheduleResize = (): void => {
    if (resizeFrame === null) {
      resizeFrame = env.requestAnimationFrame(() => {
        clearResizeFallback();
        resizeFrame = null;
        resize();
      });
    }
    if (resizeFallback === null) {
      resizeFallback = env.setTimeout(() => {
        resizeFallback = null;
        if (resizeFrame === null) return;
        env.cancelAnimationFrame(resizeFrame);
        resizeFrame = null;
        resize();
      }, RESIZE_FLUSH_FALLBACK_MS);
    }
  };
  let media: MediaQueryList | null = null;
  const dprChanged = (): void => { scheduleResize(); watchDpr(); };
  function watchDpr(): void {
    media?.removeEventListener('change', dprChanged);
    const query = env.matchMedia(`(resolution: ${env.devicePixelRatio || 1}dppx)`);
    media = query;
    query.addEventListener('change', dprChanged);
  }
  const observer = new env.ResizeObserver(scheduleResize);
  observer.observe(element);
  // Chrome regions can shift the CAD origin or shrink the partition without a
  // pointer event (window resize, ribbon expand/collapse, start column open/close,
  // command history expand, DPR change). Observing every region keeps the host's
  // surface metrics in sync, which is what anchors wheel zoom at the cursor.
  // Floating palettes are deliberately *not* in this list: they are absolute
  // overlays and never move the partition rect.
  const layoutRoot = element.closest?.('.shell') ?? element.parentElement;
  for (const region of layoutRoot?.querySelectorAll('.app-region') ?? []) observer.observe(region);
  // Every handler is registered for one DOM event type; the concrete event class
  // (`PointerEvent`, `WheelEvent`) is the one that slot delivers, and the cast is
  // the only place that mapping is stated.
  // A DOM double-click is a distinct, non-terminal event: the two clicks already
  // ran selection, and the host re-applies the last PressPull distance to the
  // now-selected face/body (SketchUp's double-click repeat).
  const doubleClick = (event: Event): void => {
    if (!accepting) return;
    const { at, rect } = positionAndRect(event as MouseEvent);
    reportRect(rect);
    flush();
    lane.push({ kind: 'pointer_double', ...at, ...deviceField(event as PointerEvent) });
  };
  const handlers: Record<string, (event: Event) => void> = {
    pointerdown: down,
    pointermove: moving,
    pointerup: up,
    pointercancel: cancelled,
    lostpointercapture: cancelled,
    pointerleave: leave,
    dblclick: doubleClick,
    wheel,
    gesturestart: gestureStart,
    gesturechange: gestureChange,
    gestureend: gestureEnd,
  };
  for (const [type, handler] of Object.entries(handlers)) element.addEventListener(type, handler, { passive: false });
  env.addEventListener('blur', blur);
  env.addEventListener('resize', scheduleResize);
  watchDpr();
  resize();
  return {
    suspend(value: boolean): void { accepting = !value; if (value) cancel(); },
    dispose(): void {
      cancel();
      if (resizeFrame !== null) env.cancelAnimationFrame(resizeFrame);
      clearResizeFallback();
      if (reconcileTimer !== null) env.clearTimeout(reconcileTimer);
      observer.disconnect();
      media?.removeEventListener('change', dprChanged);
      env.removeEventListener('blur', blur);
      env.removeEventListener('resize', scheduleResize);
      for (const [type, handler] of Object.entries(handlers)) element.removeEventListener(type, handler);
    },
  };
}
export type { PinchOptionsProvider, ProbeEnv, ProbeInputBinding } from "./probe-env.ts";
