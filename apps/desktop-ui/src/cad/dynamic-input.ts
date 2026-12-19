// Which halves of the near-cursor dynamic input a status reports.
//
// AutoCAD's `DYNMODE` selects pointer input (the live coordinate) and
// dimensional input (the prompt) independently:
//
//   * `0` — neither;
//   * `1` — pointer coordinates only;
//   * `2` — the prompt only;
//   * `3` — both (the documented default).
//
// `DYNPROMPT` is a separate switch over the prompt half only: `false` hides the
// prompt even at mode 2/3, and never hides the coordinate. Absent status fields
// are the documented defaults, never guessed from a local mirror.
import type { CadStatus } from './cad-status-shape.ts';
import type { CadDynFieldKind } from './cad-status-shape.ts';

export interface DynamicInputVisibility {
  /** Whether the near-cursor prompt text is shown. */
  readonly prompt: boolean;
  /** Whether the near-cursor world coordinate is shown. */
  readonly coordinates: boolean;
}

const DEFAULT_DYN_MODE = 3;

/** The status's real `DYNMODE`, resolved to the closed 0..=3 set. */
export function statusDynMode(status: Pick<CadStatus, 'dynMode'> | null | undefined): number {
  const mode = status?.dynMode;
  return typeof mode === 'number' && Number.isInteger(mode) && mode >= 0 && mode <= 3
    ? mode
    : DEFAULT_DYN_MODE;
}

/** Whether the persisted `DYNPROMPT` switch is on (default on). */
export function statusDynamicPrompt(
  status: Pick<CadStatus, 'dynamicPrompt'> | null | undefined,
): boolean {
  return status?.dynamicPrompt !== false;
}

/** Resolve the two halves from the host status. */
export function dynamicInputVisibility(
  status: Pick<CadStatus, 'dynMode' | 'dynamicPrompt'> | null | undefined,
): DynamicInputVisibility {
  const mode = statusDynMode(status);
  return {
    prompt: statusDynamicPrompt(status) && (mode === 2 || mode === 3),
    coordinates: mode === 1 || mode === 3,
  };
}

/** Whether the pointer-input half (`DYNMODE` bit `1`) is on. */
export function dynPointerInputEnabled(
  status: Pick<CadStatus, 'dynMode'> | null | undefined,
): boolean {
  return (statusDynMode(status) & 1) !== 0;
}

/**
 * The field machine's view of the host's dynamic-input projection, or `null`.
 *
 * `null` means "no field entry is pending": the host omitted the block (no
 * drawing capture, or a host that predates it). Every field is the host's own
 * answer — the chrome neither derives a field set nor a base point.
 */
export interface DynFieldProjection {
  /** The fields the pending step accepts, in the host's cycle order. */
  readonly fields: readonly CadDynFieldKind[];
  /** Whether the pending step takes an entity pick only. */
  readonly pickOnly: boolean;
  /** Whether a relative base point is reported (a direct distance is possible). */
  readonly hasBase: boolean;
}

/** Read the host's projection, or `null` when it reported none. */
export function dynFieldProjection(
  status: Pick<CadStatus, 'dynamicInput'> | null | undefined,
): DynFieldProjection | null {
  const block = status?.dynamicInput;
  if (block == null) return null;
  return {
    fields: Array.isArray(block.fields) ? block.fields : [],
    pickOnly: block.pickOnly === true,
    hasBase: block.base != null,
  };
}

/**
 * The stable signature of one pending field entry.
 *
 * The field machine is restarted when this changes (a new step, a different field
 * set, or a switch to/from a pick step) and kept while it holds, so a lock or a
 * half-typed value survives a status poll that only moved the cursor.
 */
export function dynFieldSignature(projection: DynFieldProjection | null): string {
  if (projection === null) return '';
  return `${projection.fields.join(',')}|${projection.pickOnly ? 'pick' : 'value'}`;
}
