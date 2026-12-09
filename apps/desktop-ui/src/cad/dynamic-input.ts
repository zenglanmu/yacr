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
