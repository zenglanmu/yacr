// Two-finger gesture arbitration: one gesture is either a pure pan or a pure
// dolly, never both at once.
//
// Why this exists: in 3D a one-finger drag orbits (`cad-host`'s pointer path),
// so a two-finger drag is the only pan entry. Applying the centroid delta **and**
// the distance ratio on every sample — the three.js `DOLLY_PAN` / map behaviour
// the host already accepts — makes every real pinch slide the model: two fingers
// never move perfectly symmetrically, so the centroid drifts and that drift is
// indistinguishable from an intentional pan. The wire already separates the two
// channels (a pure pan is `scale: 1`; a pure zoom is `dx: 0, dy: 0`), so the
// decision belongs here, before the lane, and the host needs no change.
//
// The same lock applies in 2D for one muscle memory across view modes: one
// finger already pans there, so a two-finger pan is redundant, but the lock is
// what keeps a 2D pinch from sliding the drawing while it zooms.
//
// The decision is **cumulative from the gesture baseline**, not per sample.
// Browsers deliver one `pointermove` per finger, so the first event of either a
// symmetric pinch or a parallel pan momentarily looks like the other gesture
// (one finger moved, the other has not). The arbiter therefore waits until both
// contacts have moved at least [`PINCH_ARM_PX`] before deciding; a small sample
// cap covers a deliberately one-finger-anchored pinch, where the other contact
// never moves. Once decided, the channel is locked until every finger lifts:
// that is what keeps the gesture predictable and is how CAD apps separate
// "two-finger pan" from "pinch zoom". The host's Options can relax the lock
// ([`PinchOptions.switchChannel`]) so a clearly dominant opposite motion
// re-commits mid-gesture.
//
// Pure and DOM-free, like `dom-pinch.ts` and `metrics.ts`, so the arithmetic is
// unit-testable under `node --test`.

/** One contact's position in CSS pixels. */
export interface PinchGeometry {
  readonly x: number;
  readonly y: number;
}

/** A two-finger wire sample: channel-specific fields, never both channels. */
export interface PinchSample {
  /** Screen position the host anchors the sample at (CSS px). */
  readonly x: number;
  readonly y: number;
  /** Centroid delta for a pan sample; `0, 0` for a zoom sample. */
  readonly dx: number;
  readonly dy: number;
  /** Distance ratio for a zoom sample; `1` for a pan sample. */
  readonly scale: number;
}

/** Which channel a two-finger gesture has committed to. */
export type PinchChannel = 'undecided' | 'pan' | 'zoom';

/** The narrowest deadzone the host accepts (CSS px). */
export const PINCH_DEADZONE_MIN_PX = 2;

/** The widest deadzone the host accepts (CSS px). */
export const PINCH_DEADZONE_MAX_PX = 48;

/**
 * Centroid travel (CSS px) that commits a gesture to pan, by default.
 *
 * 8 px is about one fingertip's jitter: below it a touchscreen pinch's midpoint
 * wobble must not move the camera. The Options setting can raise or lower it
 * inside [`PINCH_DEADZONE_MIN_PX`]..=[`PINCH_DEADZONE_MAX_PX`].
 */
export const PINCH_PAN_DEADZONE_PX = 8;

/**
 * Finger-distance change (CSS px) that commits a gesture to zoom, by default.
 *
 * The same 8 px as the pan deadzone so neither channel wins merely because its
 * unit is smaller; a real pinch changes the distance by far more.
 */
export const PINCH_ZOOM_DEADZONE_PX = 8;

/** Per-contact travel (CSS px) that counts as "this finger moved". */
export const PINCH_ARM_PX = 2;

/**
 * Samples to wait for the second contact before deciding anyway.
 *
 * A normal two-finger pan/pinch reports both contacts within one or two move
 * events. A one-finger-anchored pinch never moves the other contact, so without
 * this cap it would stay undecided forever; three events is roughly 25–50 ms at
 * a 60–120 Hz input rate.
 */
export const PINCH_ARM_SAMPLES = 3;

/**
 * The tunable gesture policy the Options dialog persists.
 *
 * All three are plain host preferences (`interaction.pinch*`), read by the
 * pointer binding from `cad_status.navigation`; the host itself only stores and
 * reports them. A value outside the host's ranges is normalised to the default
 * rather than trusted, so a hand-edited preference can never wedge the gesture.
 */
export interface PinchOptions {
  /** Centroid travel (CSS px) that commits pan, `2..=48`. */
  readonly panDeadzonePx: number;
  /** Finger-distance change (CSS px) that commits zoom, `2..=48`. */
  readonly zoomDeadzonePx: number;
  /** Whether a committed gesture may switch channel mid-gesture. */
  readonly switchChannel: boolean;
}

/** The documented defaults (`8`/`8`/locked). */
export const DEFAULT_PINCH_OPTIONS: PinchOptions = Object.freeze({
  panDeadzonePx: PINCH_PAN_DEADZONE_PX,
  zoomDeadzonePx: PINCH_ZOOM_DEADZONE_PX,
  switchChannel: false,
});

/** Clamp a reported deadzone to the host's accepted integer range. */
function normalizeDeadzone(value: unknown, fallback: number): number {
  return typeof value === 'number' && Number.isFinite(value)
    && value >= PINCH_DEADZONE_MIN_PX && value <= PINCH_DEADZONE_MAX_PX
    ? Math.round(value)
    : fallback;
}

/** Fill a partial policy from the defaults, refusing unusable values. */
export function normalizePinchOptions(options: Partial<PinchOptions> | null | undefined): PinchOptions {
  return {
    panDeadzonePx: normalizeDeadzone(options?.panDeadzonePx, DEFAULT_PINCH_OPTIONS.panDeadzonePx),
    zoomDeadzonePx: normalizeDeadzone(options?.zoomDeadzonePx, DEFAULT_PINCH_OPTIONS.zoomDeadzonePx),
    switchChannel: options?.switchChannel === true,
  };
}

/** Whether a contact position is usable (finite). */
function finitePoint(point: PinchGeometry): boolean {
  return Number.isFinite(point.x) && Number.isFinite(point.y);
}

function centroid(first: PinchGeometry, second: PinchGeometry): { x: number; y: number } {
  return { x: (first.x + second.x) / 2, y: (first.y + second.y) / 2 };
}

function separation(first: PinchGeometry, second: PinchGeometry): number {
  return Math.hypot(second.x - first.x, second.y - first.y);
}

function travel(from: PinchGeometry, to: PinchGeometry): number {
  return Math.hypot(to.x - from.x, to.y - from.y);
}

/**
 * Locks one two-finger gesture to a single navigation channel.
 *
 * Call [`begin`] with both contact positions when the second finger lands, then
 * [`sample`] on every move of either contact. `sample` returns the wire fields to
 * push, or `null` while the gesture is still inside the deadzone (and therefore
 * must not move the camera). [`reset`] forgets everything when the pair ends or
 * changes.
 */
export class PinchArbiter {
  #first: PinchGeometry | null = null;
  #second: PinchGeometry | null = null;
  #baseCentroid = { x: 0, y: 0 };
  #baseDistance = 0;
  #previousCentroid = { x: 0, y: 0 };
  #previousDistance = 0;
  /** The screen point a zoom sample is anchored at (never the moving midpoint). */
  #anchorCentroid = { x: 0, y: 0 };
  #samples = 0;
  #channel: PinchChannel = 'undecided';
  #options: PinchOptions;

  constructor(options: Partial<PinchOptions> = {}) {
    this.#options = normalizePinchOptions(options);
  }

  /** The committed channel (`undecided` inside the deadzone). */
  get channel(): PinchChannel {
    return this.#channel;
  }

  /** The policy in force for the next sample. */
  get options(): PinchOptions {
    return this.#options;
  }

  /** Replace the policy; a live gesture keeps the channel it already chose. */
  configure(options: Partial<PinchOptions>): void {
    this.#options = normalizePinchOptions(options);
  }

  /** Record the gesture's starting contact positions; invalid input resets. */
  begin(first: PinchGeometry, second: PinchGeometry): void {
    if (!finitePoint(first) || !finitePoint(second)) {
      this.reset();
      return;
    }
    this.#first = { x: first.x, y: first.y };
    this.#second = { x: second.x, y: second.y };
    this.#baseCentroid = centroid(first, second);
    this.#baseDistance = separation(first, second);
    this.#previousCentroid = { ...this.#baseCentroid };
    this.#previousDistance = this.#baseDistance;
    this.#anchorCentroid = { ...this.#baseCentroid };
    this.#samples = 0;
    this.#channel = 'undecided';
  }

  /** Forget the gesture; the next [`begin`] starts undecided again. */
  reset(): void {
    this.#first = null;
    this.#second = null;
    this.#baseCentroid = { x: 0, y: 0 };
    this.#baseDistance = 0;
    this.#previousCentroid = { x: 0, y: 0 };
    this.#previousDistance = 0;
    this.#anchorCentroid = { x: 0, y: 0 };
    this.#samples = 0;
    this.#channel = 'undecided';
  }

  /**
   * One move sample for both contacts.
   *
   * Returns `null` when the gesture is still undecided, the delta is empty, or a
   * zoom ratio is unsupported (a zero baseline distance). A returned sample is
   * either pan-only (`scale: 1`) or zoom-only (`dx: 0, dy: 0`).
   */
  sample(first: PinchGeometry, second: PinchGeometry): PinchSample | null {
    const baseFirst = this.#first;
    const baseSecond = this.#second;
    if (baseFirst === null || baseSecond === null) return null;
    if (!finitePoint(first) || !finitePoint(second)) return null;

    const at = centroid(first, second);
    const distance = separation(first, second);
    this.#samples += 1;

    if (this.#channel === 'undecided') {
      const panTravel = travel(this.#baseCentroid, at);
      const zoomTravel = Math.abs(distance - this.#baseDistance);
      const panReady = panTravel >= this.#options.panDeadzonePx;
      const zoomReady = zoomTravel >= this.#options.zoomDeadzonePx;
      if (!panReady && !zoomReady) {
        this.#previousCentroid = at;
        this.#previousDistance = distance;
        return null;
      }
      // Wait for the second contact so a parallel pan is not mistaken for a
      // pinch (the first finger's event alone changes the distance). A
      // one-finger-anchored pinch is genuinely both, so after the cap it goes to
      // zoom, the channel the user's finger distance actually expresses.
      const bothMoved = travel(baseFirst, first) >= PINCH_ARM_PX
        && travel(baseSecond, second) >= PINCH_ARM_PX;
      if (!bothMoved && this.#samples < PINCH_ARM_SAMPLES) {
        this.#previousCentroid = at;
        this.#previousDistance = distance;
        return null;
      }
      this.#channel = zoomTravel >= panTravel ? 'zoom' : 'pan';
      this.#anchorCentroid = this.#channel === 'zoom' ? { ...this.#baseCentroid } : { ...at };
      const committed = this.#channel === 'pan'
        ? {
          x: at.x,
          y: at.y,
          dx: at.x - this.#baseCentroid.x,
          dy: at.y - this.#baseCentroid.y,
          scale: 1,
        }
        : {
          x: this.#anchorCentroid.x,
          y: this.#anchorCentroid.y,
          dx: 0,
          dy: 0,
          scale: this.#baseDistance > 0 ? distance / this.#baseDistance : 1,
        };
      this.#previousCentroid = at;
      this.#previousDistance = distance;
      return committed;
    }

    const panStep = travel(this.#previousCentroid, at);
    const zoomStep = Math.abs(distance - this.#previousDistance);

    // Optional mid-gesture switch: a clearly dominant opposite motion (the
    // non-active channel's step is at least its deadzone and larger than the
    // active one's) re-commits and applies that step. Ties stay in the active
    // channel, so jitter cannot ping-pong the camera.
    if (this.#options.switchChannel) {
      if (this.#channel === 'pan'
        && zoomStep >= this.#options.zoomDeadzonePx && zoomStep > panStep) {
        return this.#switchToZoom(at, distance);
      }
      if (this.#channel === 'zoom'
        && panStep >= this.#options.panDeadzonePx && panStep > zoomStep) {
        return this.#switchToPan(at, distance);
      }
    }

    if (this.#channel === 'pan') {
      const dx = at.x - this.#previousCentroid.x;
      const dy = at.y - this.#previousCentroid.y;
      this.#previousCentroid = at;
      this.#previousDistance = distance;
      if (dx === 0 && dy === 0) return null;
      return { x: at.x, y: at.y, dx, dy, scale: 1 };
    }

    // Zoom: the anchor stays at the baseline (or switch) centroid. Anchoring at
    // the current midpoint would re-introduce exactly the centroid drift this
    // module exists to remove (zooming about a moving point translates content).
    const previous = this.#previousDistance;
    this.#previousCentroid = at;
    this.#previousDistance = distance;
    if (!(previous > 0) || !(distance > 0)) return null;
    const scale = distance / previous;
    if (scale === 1) return null;
    return { x: this.#anchorCentroid.x, y: this.#anchorCentroid.y, dx: 0, dy: 0, scale };
  }

  /** Re-commit to zoom and apply the step since the last sample. */
  #switchToZoom(at: PinchGeometry, distance: number): PinchSample | null {
    const previous = this.#previousDistance;
    this.#channel = 'zoom';
    // Switch anchoring uses the current midpoint: the gesture already travelled
    // while panned, so jumping back to the original baseline would move content.
    this.#anchorCentroid = { x: at.x, y: at.y };
    this.#previousCentroid = { x: at.x, y: at.y };
    this.#previousDistance = distance;
    if (!(previous > 0) || !(distance > 0)) return null;
    const scale = distance / previous;
    return scale === 1 ? null : { x: at.x, y: at.y, dx: 0, dy: 0, scale };
  }

  /** Re-commit to pan and apply the step since the last sample. */
  #switchToPan(at: PinchGeometry, distance: number): PinchSample | null {
    const dx = at.x - this.#previousCentroid.x;
    const dy = at.y - this.#previousCentroid.y;
    this.#channel = 'pan';
    this.#previousCentroid = { x: at.x, y: at.y };
    this.#previousDistance = distance;
    if (dx === 0 && dy === 0) return null;
    return { x: at.x, y: at.y, dx, dy, scale: 1 };
  }
}
