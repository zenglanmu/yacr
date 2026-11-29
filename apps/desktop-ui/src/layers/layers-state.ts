// The palette's empty state, the queued-write read delay and the store knobs.
import type { LayersState } from './layers-wire.ts';

/**
 * The palette's state before anything was read.
 *
 * `phase` is the panel's state word: `idle`/`loading` (first read, skeleton),
 * `ready` (rows), `empty` (the host really answered "no layers"), `waiting` (the
 * host has no session yet — `cad_waiting`, never rendered as an empty drawing) and
 * `error` (a first read failed, so there is nothing to show). `error` on a panel
 * that already has rows is an *inline* note above the list, not a different phase:
 * a failed re-read must never blank what the user is looking at.
 */
export const EMPTY_LAYERS_STATE: LayersState = Object.freeze({
  phase: 'idle',
  layers: [],
  active: null,
  overridden: 0,
  busy: false,
  error: null,
});

/**
 * How long to wait before reading a **queued** mutation back.
 *
 * `{accepted:true}` only means the write is queued: the host drains the queue and
 * re-mirrors the layer projection on its own owner tick, which runs at a ~16 ms
 * frame cadence. A read in the same turn would therefore hand back the
 * pre-mutation rows, so the read waits two frames.
 */
export const LAYER_READ_DELAY_MS = 32;

/**
 * The bounded wait before a read-back. Injectable through
 * [`createLayersStore`] so the store's tests never depend on wall time.
 */
export function nextTick(): Promise<void> {
  return new Promise<void>(resolve => { setTimeout(resolve, LAYER_READ_DELAY_MS); });
}

/** The knobs [`createLayersStore`] accepts (the wait is a test seam). */
export interface LayersStoreOptions {
  wait?: () => Promise<unknown>;
}
