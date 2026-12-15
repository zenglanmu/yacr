// Orbit: the free-drag camera gesture, its host admission, and the coalescer that
// turns a burst of `pointermove` events into at most one IPC per animation frame.
//
// `cad_orbit { yaw, pitch, phase }` is the typed channel (radians, finite). The
// reply `{accepted: true}` is **admission only**: the host applies the rotation on
// its own tick, and a real refusal (a 2D view, a modal popup, a full queue) arrives
// later through `cad_status.error`. Nothing in this module may claim a camera
// moved.
//
// # The ViewCube drag boundary (`phase`)
//
// A drag sends `phase: 'begin'` with its first delta, `'update'` on later frames,
// and a terminal `'end'` frame when the pointer is released or the gesture is
// cancelled. The host treats `End` as the navigation-step boundary (it ignores the
// angles), so two consecutive drags are two `VIEWBACK`/`VIEWFORWARD` history steps
// instead of one merged step. Only this typed ViewCube channel has the boundary;
// pinch and the native surface pointer gesture still send no phase and keep their
// old merge-until-another-command behaviour.
//
// # The gesture mirrors the host
//
// `crates/cad-host/src/input/pointer.rs` maps a drag delta to radians with one
// base rate, `yaw = -dx * K`, `pitch = +dy * K` (yaw about world +Z, pitch about
// the view's right axis), where
// `K = ORBIT_RADIANS_PER_PIXEL * orbitSensitivityPercent / 100`. The same base
// rate, multiplier and signs live here so a drag on the ViewCube and a drag on
// the native surface rotate the same way, at the speed chosen in Options.
// Non-finite input yields `(0, 0)` instead of poisoning a camera.
//
// # Carrier capability: `cad_status.hostProfile.orbit`
//
// `false` means the carrier declares it cannot orbit at all (the 2D-only
// `dom-canvas` wasm session); `null`/absent is "undeclared" and keeps the
// desktop rule (allowed once a 3D drawing is open). `true` is an explicit yes.
// The toolbar can therefore disable the gesture for the same reason the six
// faces are disabled, instead of letting the click reach a transport that will
// throw `unsupported-runtime: cad_orbit`.
import { NO_DOCUMENT_KEY } from '../commands/commands.ts';
import type { Translator } from '../i18n.ts';
import type { Invoke } from './view3d.ts';

/**
 * Radians of orbit per CSS pixel of drag at **100 %** sensitivity — the host's
 * own base rate (`cad-host/src/input/pointer.rs`). 0.0035 rad/px is about
 * 0.20°/px, so a full-width desktop drag (≈1200 px) turns about 240° — under a
 * full turn — and a thumb-length phone swipe (≈380 px) about 76°.
 *
 * The user's `orbitSensitivityPercent` multiplies this base rate on **both**
 * surfaces (`orbitRadiansPerPixel`), so this stays the one base value the host
 * also uses; it is a mirror, not a second tuning knob.
 */
export const ORBIT_RADIANS_PER_PIXEL = 0.0035;

/** The sensitivity the host applies when it was never changed (100 %). */
export const ORBIT_SENSITIVITY_DEFAULT_PERCENT = 100;
/** The slowest rate the host accepts (a quarter of the base rate). */
export const ORBIT_SENSITIVITY_MIN_PERCENT = 25;
/** The fastest rate the host accepts (twice the base rate). */
export const ORBIT_SENSITIVITY_MAX_PERCENT = 200;

/**
 * The base rate scaled by the user's sensitivity (`25..=200` percent).
 *
 * The value is a comfort setting, not a capability: a non-finite or
 * out-of-range percentage falls back to [`ORBIT_SENSITIVITY_DEFAULT_PERCENT`]
 * instead of making every delta non-finite (which the coalescer would drop
 * silently, leaving the gesture looking dead). An older host that omits the
 * status field is handled the same way by the caller (`?? 100`).
 */
export function orbitRadiansPerPixel(percent: number): number {
  const chosen = Number.isFinite(percent)
    && percent >= ORBIT_SENSITIVITY_MIN_PERCENT
    && percent <= ORBIT_SENSITIVITY_MAX_PERCENT
    ? percent
    : ORBIT_SENSITIVITY_DEFAULT_PERCENT;
  // Divide first so 100 % is *exactly* the base constant (`100 / 100 === 1`),
  // not a re-rounded multiply-then-divide.
  return ORBIT_RADIANS_PER_PIXEL * (chosen / 100);
}

/** A refused request whose angles were not finite; never sent. */
export const CAD_ORBIT_NOT_FINITE = 'CAD_ORBIT_NOT_FINITE';
/** A refused request the host did not admit (`{accepted:false}` or no object). */
export const CAD_ORBIT_NOT_ACCEPTED = 'CAD_ORBIT_NOT_ACCEPTED';
/** A missing result (the caller dropped the answer) is a named refusal, not a success. */
export const CAD_ORBIT_NO_RESULT = 'CAD_ORBIT_NO_RESULT';

/**
 * The boundary phase of one ViewCube drag.
 *
 * `begin` rides the first delta, `update` the later frames, and `end` is the
 * terminal frame (angles are `0`; the host ignores them and only closes the
 * navigation step). A legacy caller that omits the phase on the wire is treated as
 * `update` by the host.
 */
export type OrbitPhase = 'begin' | 'update' | 'end';

/** The carrier declared it cannot orbit at all (`hostProfile.orbit === false`). */
export const ORBIT_UNAVAILABLE_KEY = 'view.orbit_unavailable';
/**
 * Orbit needs a 3D view; the host is in 2D.
 *
 * This reuses the catalog's existing `view.orbit.needs_3d` sentence (the ribbon's
 * disabled Orbit item shows the same line) rather than adding a second wording of
 * the same state.
 */
export const ORBIT_NEEDS_3D_KEY = 'view.orbit.needs_3d';

/**
 * The shell/status fields the orbit admission rules read.
 *
 * Structural and permissive, like the standard-view context: before the first
 * `cad_status` answer the field may be absent, and an older host may omit the
 * whole `hostProfile` block. `view` is the **live** orientation when the caller
 * has it (the ViewCube reads the per-frame volatile store); `status.view` is only
 * the last full snapshot and may lag a 2D/3D switch.
 */
export interface OrbitContext {
  readonly status?: {
    readonly loading?: unknown;
    readonly view?: { readonly mode?: unknown } | null;
    readonly hostProfile?: { readonly orbit?: unknown } | null;
  } | null;
  readonly documentOpen?: unknown;
  /** The live orientation, overriding `status.view` when present. */
  readonly view?: { readonly mode?: unknown } | null;
}

/** Whether the carrier declared `hostProfile.orbit === false`. */
function carrierRefusesOrbit(status: OrbitContext['status']): boolean {
  // Only a real `false` is a declaration; `null`/absent/`true` all keep the
  // desktop rule. `cad_status` has already rejected any other type.
  return status?.hostProfile?.orbit === false;
}

/** The live (or last-known) view is a 3D one. */
function is3d(view: { readonly mode?: unknown } | null | undefined): boolean {
  return view?.mode === '3d';
}

/**
 * The catalog key for why free orbit cannot start right now.
 *
 * Order: no loaded status answers the generic key (the host has not said
 * anything yet); a declared carrier refusal is a carrier limitation (a drawing
 * *is* open on `dom-canvas`, so "no drawing is open" would be a lie); no drawing
 * is the catalog's existing sentence; a 2D view needs 3D. A ready session still
 * returns `command.unsupported`, mirroring the standard-view helper.
 */
export function orbitUnavailableReasonKey(
  { status = null, documentOpen = false, view }: OrbitContext = {},
): string {
  if (!status || status.loading) return 'command.unsupported';
  if (carrierRefusesOrbit(status)) return ORBIT_UNAVAILABLE_KEY;
  if (!documentOpen) return NO_DOCUMENT_KEY;
  if (!is3d(view ?? status.view)) return ORBIT_NEEDS_3D_KEY;
  return 'command.unsupported';
}

/**
 * Whether the chrome may start a drag-orbit at all.
 *
 * Exactly the host support check: a loaded status, an open drawing, a 3D view and
 * no carrier refusal. A pending command is not a reason to block — the gesture
 * has its own coalescer.
 */
export function orbitAvailable({ status = null, documentOpen = false, view }: OrbitContext = {}): boolean {
  if (!(Boolean(status) && !status?.loading && Boolean(documentOpen))) return false;
  if (carrierRefusesOrbit(status)) return false;
  return is3d(view ?? status?.view);
}

/**
 * The outcome of one `cad_orbit` request: admission only, never completion.
 */
export type OrbitResult =
  | { readonly kind: 'accepted' }
  | { readonly kind: 'refused'; readonly error: string };

/** Whether an ack is the host's `{ accepted: true }` answer. */
function ackAccepted(ack: unknown): boolean {
  if (ack === null || typeof ack !== 'object') return false;
  return (ack as { readonly accepted?: unknown }).accepted === true;
}

/**
 * One `cad_orbit { yaw, pitch, phase }` request.
 *
 * Non-finite angles are refused **before** IPC with [`CAD_ORBIT_NOT_FINITE`]: they
 * are a programming error (the coalescer drops them), and sending them could
 * poison the host camera. `phase` defaults to `update`, the legacy wire meaning.
 * A rejected invoke keeps the host's own reason verbatim so the banner names it.
 */
export async function requestOrbit(
  invoke: Invoke,
  yaw: number,
  pitch: number,
  phase: OrbitPhase = 'update',
): Promise<OrbitResult> {
  if (!Number.isFinite(yaw) || !Number.isFinite(pitch)) {
    return { kind: 'refused', error: CAD_ORBIT_NOT_FINITE };
  }
  try {
    const ack = await invoke('cad_orbit', { yaw, pitch, phase });
    if (!ackAccepted(ack)) throw Error(CAD_ORBIT_NOT_ACCEPTED);
    return { kind: 'accepted' };
  } catch (error) {
    return { kind: 'refused', error: String(error) };
  }
}

/**
 * The banner line for a request that was not admitted, or `''` when it was.
 *
 * A refusal keeps the host's own reason verbatim and goes through the shared
 * `command.failed` line, exactly like a refused standard view.
 */
export function orbitFailure(result: OrbitResult | null | undefined, t: Translator): string {
  if (result && result.kind === 'accepted') return '';
  return t('command.failed', { error: result?.error ?? CAD_ORBIT_NO_RESULT });
}

/** What [`submitOrbit`] needs from the chrome. */
export interface OrbitSubmission {
  readonly invoke: Invoke;
  readonly yaw: number;
  readonly pitch: number;
  /** The drag boundary; omitted defaults to `update` (the legacy wire meaning). */
  readonly phase?: OrbitPhase;
  readonly t: Translator;
  /** The error banner; a refusal is reported through it. */
  readonly report?: (message: string) => void;
}

/**
 * Run one request and report its failure through `report` (the error banner).
 *
 * An admission reports nothing — the camera has not moved yet. The banner is
 * **not** cleared first, either: a drag emits one request per animation frame and
 * clearing on each would erase an unrelated error the user just triggered. A
 * refusal is reported once (the coalescer then stops the gesture).
 */
export async function submitOrbit({
  invoke,
  yaw,
  pitch,
  phase = 'update',
  t,
  report,
}: OrbitSubmission): Promise<OrbitResult> {
  const result = await requestOrbit(invoke, yaw, pitch, phase);
  const failure = orbitFailure(result, t);
  if (failure && typeof report === 'function') report(failure);
  return result;
}

/**
 * The radians a drag from `from` to `to` should orbit by (host signs).
 *
 * `radiansPerPixel` defaults to the base rate; the ViewCube passes the user's
 * `orbitRadiansPerPixel(...)` so the cube drag respects the sensitivity setting.
 * A non-finite or non-positive rate falls back to the base rate: otherwise every
 * delta would be non-finite and the coalescer would drop it silently.
 */
export function orbitDelta(
  from: readonly [number, number],
  to: readonly [number, number],
  radiansPerPixel: number = ORBIT_RADIANS_PER_PIXEL,
): { readonly yaw: number; readonly pitch: number } {
  const dx = to[0] - from[0];
  const dy = to[1] - from[1];
  if (!Number.isFinite(dx) || !Number.isFinite(dy)) return { yaw: 0, pitch: 0 };
  const rate = Number.isFinite(radiansPerPixel) && radiansPerPixel > 0
    ? radiansPerPixel
    : ORBIT_RADIANS_PER_PIXEL;
  // `dx === 0` keeps the result a real `0`, never `-0`: the value is compared
  // (and serialised) downstream, and `-0` is noise from `-dx * K`.
  return {
    yaw: dx === 0 ? 0 : -dx * rate,
    pitch: dy === 0 ? 0 : dy * rate,
  };
}

/** Schedule one coalescing frame (injectable so tests need no real rAF). */
export type OrbitSchedule = (callback: () => void) => number;
/** Cancel a scheduled frame. */
export type OrbitCancel = (handle: number) => void;

/** What [`OrbitDrag`] needs: one send, and a scheduler (real rAF by default). */
export interface OrbitDragOptions {
  readonly send: (yaw: number, pitch: number, phase: OrbitPhase) => Promise<OrbitResult>;
  readonly schedule?: OrbitSchedule;
  readonly cancel?: OrbitCancel;
}

/** The real scheduler pair, or a macrotask fallback where rAF is absent. */
function framePair(): { schedule: OrbitSchedule; cancel: OrbitCancel } {
  if (typeof requestAnimationFrame === 'function' && typeof cancelAnimationFrame === 'function') {
    return {
      schedule: callback => requestAnimationFrame(callback),
      cancel: handle => cancelAnimationFrame(handle),
    };
  }
  // A WebView without rAF (or a test double) still gets coalescing, just on a
  // timer-based frame instead of a painted one.
  return {
    schedule: callback => setTimeout(callback, 16) as unknown as number,
    cancel: handle => clearTimeout(handle),
  };
}

/**
 * Coalesces a drag's deltas into one summed `cad_orbit` per animation frame.
 *
 * Rules, all deliberate:
 *
 * - deltas accumulate; a scheduled frame sends their **sum**, then clears them;
 * - the first sent frame of a drag is `begin`, later frames are `update`, and
 *   `end()` sends the terminal `end` frame (zero angles) at most once;
 * - at most one rotation request is in flight — a push during a request waits for
 *   its answer instead of queueing a second request (backpressure);
 * - `flush()` sends now (the frame callback uses it, and `pointerup` can drain
 *   the last movement before `end()`);
 * - a refused answer stops this gesture: nothing more is sent, including no fake
 *   `end`, so a refusal cannot flood the banner once per frame;
 * - zero and non-finite deltas are dropped rather than sent;
 * - `end()` cancels a scheduled frame and never sends a rotation again.
 *
 * `send` reports the transport outcome; the class never claims a camera moved.
 */
export class OrbitDrag {
  #send: (yaw: number, pitch: number, phase: OrbitPhase) => Promise<OrbitResult>;
  #schedule: OrbitSchedule;
  #cancel: OrbitCancel;
  #yaw = 0;
  #pitch = 0;
  #frame: number | null = null;
  #inFlight = false;
  #stopped = false;
  #ended = false;
  /** Whether a `begin` frame was sent (the drag really started on the wire). */
  #began = false;
  /** `end()` was called while a request was still in flight. */
  #endRequested = false;
  /** The terminal frame was already sent (it is never sent twice). */
  #endSent = false;

  constructor({ send, schedule, cancel }: OrbitDragOptions) {
    const pair = framePair();
    this.#send = send;
    this.#schedule = schedule ?? pair.schedule;
    this.#cancel = cancel ?? pair.cancel;
  }

  /** The summed radians waiting for the next frame. */
  get pending(): readonly [number, number] {
    return [this.#yaw, this.#pitch];
  }

  /** Whether a refusal stopped this gesture. */
  get stopped(): boolean {
    return this.#stopped;
  }

  /** Accumulate one pointer delta (radians); ignored once stopped/ended. */
  push(yaw: number, pitch: number): void {
    if (this.#ended || this.#stopped) return;
    if (!Number.isFinite(yaw) || !Number.isFinite(pitch)) return;
    if (yaw === 0 && pitch === 0) return;
    this.#yaw += yaw;
    this.#pitch += pitch;
    this.#scheduleFrame();
  }

  /** Send the accumulated sum now, if nothing is already in flight. */
  flush(): void {
    if (this.#frame !== null) {
      // A manual flush supersedes the scheduled frame (cancelling an id that has
      // already fired is a no-op).
      this.#cancel(this.#frame);
      this.#frame = null;
    }
    if (this.#ended || this.#stopped) {
      this.#yaw = 0;
      this.#pitch = 0;
      return;
    }
    if (this.#inFlight) return;
    const yaw = this.#yaw;
    const pitch = this.#pitch;
    this.#yaw = 0;
    this.#pitch = 0;
    if (yaw === 0 && pitch === 0) return;
    // The first frame of this drag opens the host's navigation step; later
    // frames continue it. `end()` closes it explicitly.
    const phase: OrbitPhase = this.#began ? 'update' : 'begin';
    this.#began = true;
    this.#inFlight = true;
    const settle = (result: OrbitResult | null): void => {
      this.#inFlight = false;
      if (this.#ended) {
        // The pointer may have been released while this frame was in flight. Only
        // an accepted frame proves the host opened the step, so only then is the
        // terminal frame sent — a refused/absent host gets no fabricated boundary.
        if (this.#endRequested && result?.kind === 'accepted') this.#sendEnd();
        return;
      }
      if (!result || result.kind !== 'accepted') {
        this.#stopped = true;
        this.#yaw = 0;
        this.#pitch = 0;
        return;
      }
      this.#scheduleFrame();
    };
    let pending: Promise<OrbitResult>;
    try {
      pending = this.#send(yaw, pitch, phase);
    } catch {
      settle(null);
      return;
    }
    void pending.then(result => settle(result), () => settle(null));
  }

  /**
   * End the gesture: cancel the frame, send one terminal `end` frame, and never
   * send a rotation again.
   *
   * The `end` frame carries zero angles (the host ignores them and only closes the
   * navigation step). It is **not** sent when no `begin` frame was ever sent, nor
   * after a refusal, so an absent/refused host never receives a fabricated
   * boundary.
   */
  end(): void {
    if (this.#ended) return;
    this.#ended = true;
    if (this.#frame !== null) {
      this.#cancel(this.#frame);
      this.#frame = null;
    }
    this.#yaw = 0;
    this.#pitch = 0;
    if (!this.#began || this.#stopped || this.#endSent) return;
    if (this.#inFlight) {
      // Defer until the in-flight rotation settles: an accepted answer sends the
      // boundary, a refused one does not (never a fake end for a refused host).
      this.#endRequested = true;
      return;
    }
    this.#sendEnd();
  }

  /** Send the one terminal `end` frame (zero angles; never a rotation request). */
  #sendEnd(): void {
    if (this.#endSent || this.#stopped) return;
    this.#endSent = true;
    try {
      // The host treats `End` as the boundary; it is not a rotation request, so a
      // transport refusal here has nothing to report and must not escape.
      void this.#send(0, 0, 'end').catch(() => {});
    } catch {
      // A synchronous transport failure must not escape `end()`; nothing moved and
      // the step simply stays open until the next command closes it.
    }
  }

  /** Schedule one frame when there is work and nothing else pending. */
  #scheduleFrame(): void {
    if (this.#ended || this.#stopped || this.#inFlight) return;
    if (this.#frame !== null) return;
    if (this.#yaw === 0 && this.#pitch === 0) return;
    this.#frame = this.#schedule(() => { this.flush(); });
  }
}
