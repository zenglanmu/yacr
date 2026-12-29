// Which halves of the near-cursor dynamic input a status reports.
//
// `DYNMODE` selects pointer input (the live coordinate / X-Y fields) and
// dimensional input (the distance/angle fields) independently:
//
//   * `0` — neither;
//   * `1` — pointer input only;
//   * `2` — dimensional input only;
//   * `3` — both (the documented default).
//
// `DYNPROMPT` is a separate switch over the prompt text only: when it is on, the
// prompt is displayed while dynamic input is on (mode 1, 2 or 3), and `false`
// hides the prompt without hiding the coordinate or the value fields. A negative
// stored `DYNMODE` means "off, but the setting is remembered"; this build's wire
// carries the closed `0..=3` set, and a negative payload resolves to off (`0`)
// rather than being guessed as on. Absent status fields are the documented
// defaults, never guessed from a local mirror.
import type { CadStatus } from './cad-status-shape.ts';
import type { CadDynDelta, CadDynFieldKind, CadDynLock } from './cad-status-shape.ts';
import type { DynField, DynFieldKind, DynFieldState } from './dyn-field.ts';
import { formatAngle, formatLength } from './units-format.ts';
import type { UnitsFormat } from './units-format.ts';
import { DEFAULT_DYN_MODE, DYN_FIELD_LABEL_KEYS, NO_HOST_LOCKS, NO_ROWS, PLACEHOLDER_GLYPH, dynDimensionalInputEnabled, dynFieldHostLocks, dynFieldLabelKey, dynFieldProjection, dynFieldSignature, dynInputFieldsEnabled, dynOrdinateText, dynPointerFormat, dynPointerInputEnabled, dynPointerInputVisible, dynamicInputVisibility, entryMatchesProjection, entryRow, entryRows, hostRow, statusDynMode, statusDynPiCoords, statusDynPiFormat, statusDynPiVis, statusDynamicPrompt } from "./visibility-status.ts";
import type { DynFieldHostLock, DynFieldProjection, DynFieldRow, DynFieldRowInput, DynFieldRowSource, DynPointerFormat, DynPointerInputContext, DynamicInputVisibility } from "./visibility-status.ts";

/**
 * The overlay's field rows for one status poll and one local entry.
 *
 * An absent block, an entity-pick step and a step with no editable field all
 * render **no** row (there is nothing to own and nothing to show). A pick is not
 * a zero-valued entry: the overlay stays absent rather than drawing empty boxes
 * for a step that accepts no value.
 */
export function dynFieldRows(input: DynFieldRowInput): readonly DynFieldRow[] {
  const projection = input.projection;
  if (projection === null || projection.pickOnly || projection.fields.length === 0) return NO_ROWS;
  const hostLocked = input.hostLocked ?? NO_HOST_LOCKS;
  const entry = input.entry;
  if (entry !== null && entryMatchesProjection(projection.fields, entry)) {
    return entryRows(entry, input.units, hostLocked);
  }
  const ordinates = dynOrdinateText(input.ordinateText);
  // One row per host-projected field: a `[distance]` prompt (CIRCLE's radius)
  // shows only its distance box; an `angle` box exists only when the host really
  // projected the dimensional `[distance, angle]` pair. No row or value is
  // appended or defaulted to `0` on the chrome's side.
  //
  // The second/next-point pointer format (`DYNPIFORMAT`/`DYNPICOORDS`) changes
  // how the existing pointer pair is read out: relative-polar shows the host's
  // distance/angle delta, absolute shows the host's absolute ordinates, and
  // relative-cartesian keeps the honest empty per-axis boxes. The field set
  // itself is still the host's projection.
  const format = input.format ?? 'relative-cartesian';
  let kinds: readonly CadDynFieldKind[] = projection.fields;
  let absolute = false;
  if (
    projection.hasBase
    && projection.fields.length === 2
    && projection.fields[0] === 'x'
    && projection.fields[1] === 'y'
  ) {
    if (format === 'relative-polar') kinds = ['distance', 'angle'];
    else if (format === 'absolute') absolute = true;
  }
  return Object.freeze(kinds.map(kind => hostRow(kind, input, ordinates, absolute)));
}

// ---------------------------------------------------------------------------
// The one shared piece of local state the overlay may read
// ---------------------------------------------------------------------------
//
// The field machine itself lives in the command line (`use-command-line.ts`),
// which owns the entry in a ref so one step's draft/lock survives a status poll.
// The overlay is a sibling component and must not grow a second machine, so the
// only shared piece is this **publication**: the command line may publish the
// entry it currently holds (keyed by `dynFieldSignature`) and the overlay reads
// it back. Nothing is published today — the command line is outside this
// module's ownership — so the overlay renders the honest `pending` state: field
// labels and host values, no focus, no lock, and a read-only marker.

/** One published local entry, keyed by the step signature it belongs to. */
export interface DynFieldEntrySnapshot {
  /** The `dynFieldSignature` of the step the entry was started for. */
  readonly signature: string;
  /** The machine's entry, or `null` when it holds none for that step. */
  readonly state: DynFieldState | null;
}

/** The minimal external store (`useSyncExternalStore` contract). */
export interface DynFieldEntryStore {
  getSnapshot(): DynFieldEntrySnapshot;
  subscribe(listener: () => void): () => void;
  /** Publish the entry for `signature`; a different signature replaces it. */
  publish(signature: string, state: DynFieldState | null): void;
  /** Drop the entry (the step ended, or the command line owns the draft again). */
  clear(): void;
}

/** A store for the near-cursor entry (one per window in the running shell). */
export function createDynFieldEntryStore(): DynFieldEntryStore {
  let snapshot: DynFieldEntrySnapshot = Object.freeze({ signature: '', state: null });
  const listeners = new Set<() => void>();
  const notify = (): void => {
    for (const listener of listeners) listener();
  };
  return {
    getSnapshot: () => snapshot,
    subscribe(listener: () => void): () => void {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },
    publish(signature: string, state: DynFieldState | null): void {
      // An entry without a step signature belongs to no step, so it can never be
      // matched back to one: publishing it would hand the overlay a focus and a
      // lock that this poll's field set does not own.
      if (state !== null && signature === '') return;
      if (snapshot.signature === signature && snapshot.state === state) return;
      snapshot = Object.freeze({ signature, state });
      notify();
    },
    clear(): void {
      if (snapshot.signature === '' && snapshot.state === null) return;
      snapshot = Object.freeze({ signature: '', state: null });
      notify();
    },
  };
}

/** The single instance the running shell uses (one shell per window). */
export const dynFieldEntryStore: DynFieldEntryStore = createDynFieldEntryStore();

/**
 * The published entry for `signature`, or `null`.
 *
 * A stale publication (another step's signature) is never reused: a lock or a
 * half-typed value belongs to exactly the field set it was entered for.
 */
export function dynFieldEntryFor(
  snapshot: DynFieldEntrySnapshot,
  signature: string,
): DynFieldState | null {
  if (signature === '' || snapshot.signature !== signature) return null;
  return snapshot.state;
}
export { dynDimensionalInputEnabled, dynFieldHostLocks, dynFieldLabelKey, dynFieldProjection, dynFieldSignature, dynInputFieldsEnabled, dynOrdinateText, dynPointerFormat, dynPointerInputEnabled, dynPointerInputVisible, dynamicInputVisibility, statusDynMode, statusDynPiCoords, statusDynPiFormat, statusDynPiVis, statusDynamicPrompt } from "./visibility-status.ts";
export type { DynFieldHostLock, DynFieldProjection, DynFieldRow, DynFieldRowInput, DynFieldRowSource, DynPointerFormat, DynPointerInputContext, DynamicInputVisibility } from "./visibility-status.ts";
