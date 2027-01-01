// The HPGAPTOL hatch gap tolerance model (pure data, no React/DOM).
//
// The user-visible HATCH gap-tolerance control — the Hatch Options panel row,
// the Hatch Creation tab's Gap Tolerance row and the Hatch Edit dialog row —
// reads the live value from the host's `cad_status.systemVariables[]` HPGAPTOL
// row (the same modelled 64-variable projection SYSVDLG edits) and writes
// through the existing `SETVAR HPGAPTOL <value>` command on the one command
// funnel. Nothing is mirrored or defaulted here: a host that does not report
// the row disables the control instead of inventing the `0` default.
//
// The local shape check mirrors only the host's value grammar (one unsigned
// plain decimal `digits[.digits]`, finite, no sign and no exponent) so text the
// host would refuse is not sent at all; the host stays the authority for the
// write and its refusal reaches the user through the existing error channel.
import type { CadStatus, CadSystemVariableStatus } from './cad-status.ts';
import { systemVariableRows } from './system-variables.ts';

/** The modelled variable this feature edits (one spelling, every surface). */
export const HPGAPTOL_NAME = 'HPGAPTOL';

/** Catalog keys shared by every gap-tolerance surface. */
export const HATCH_GAP_LABEL_KEY = 'ribbon.hatch.create.gap_tolerance';
export const HATCH_GAP_HINT_KEY = 'hatch_gap.hint';
export const HATCH_GAP_APPLY_KEY = 'hatch_gap.apply';
export const HATCH_GAP_UNAVAILABLE_KEY = 'hatch_gap.unavailable';
export const HATCH_GAP_INVALID_KEY = 'hatch_gap.error.invalid';
export const HATCH_GAP_FAILED_KEY = 'hatch_gap.error.failed';

/**
 * One representative `SETVAR HPGAPTOL` line used to ask the shared admission
 * (`shell.canCommand`) whether the write is allowed right now. `0` is always a
 * valid host value, so the answer is about the command, never the payload.
 */
export const HATCH_GAP_ADMISSION_LINE = `SETVAR ${HPGAPTOL_NAME} 0`;

/** The host-projected `HPGAPTOL` row, or `null` when this host omits it. */
export function hatchGapToleranceRow(
  status: Partial<CadStatus> | null | undefined,
): CadSystemVariableStatus | null {
  return systemVariableRows(status)
    .find(row => String(row.name ?? '').trim().toUpperCase() === HPGAPTOL_NAME) ?? null;
}

/**
 * The live value the control shows, or `null` when no usable value is
 * reported (row missing, `absent` reason present, or an empty/null value).
 * Never a guessed default.
 */
export function hatchGapToleranceValue(
  status: Partial<CadStatus> | null | undefined,
): string | null {
  const row = hatchGapToleranceRow(status);
  if (row === null || row.absent !== null) return null;
  if (typeof row.value !== 'string') return null;
  const value = row.value.trim();
  return value === '' ? null : value;
}

/** Whether the host reports a usable `HPGAPTOL` value. */
export function hatchGapToleranceAvailable(
  status: Partial<CadStatus> | null | undefined,
): boolean {
  return hatchGapToleranceValue(status) !== null;
}

/**
 * Local shape check for typed tolerance text, or `null` when the text matches
 * the host's `HPGAPTOL` grammar. Leading/trailing spaces are trimmed (the host
 * trims too); signs, exponents, a bare `.`/`5.`, inner spaces and text are
 * refused instead of being clamped or rounded.
 */
export function hatchGapToleranceErrorKey(raw: unknown): string | null {
  const text = String(raw ?? '').trim();
  if (!/^\d+(?:\.\d+)?$/.test(text)) return HATCH_GAP_INVALID_KEY;
  if (!Number.isFinite(Number(text))) return HATCH_GAP_INVALID_KEY;
  return null;
}

/** `SETVAR HPGAPTOL <value>`, or `null` when the text fails the local check. */
export function hatchGapToleranceSetCommand(raw: unknown): string | null {
  if (hatchGapToleranceErrorKey(raw) !== null) return null;
  return `SETVAR ${HPGAPTOL_NAME} ${String(raw ?? '').trim()}`;
}

/** Whether a drawing is open and the host reports a usable value. */
export function hatchGapToleranceIsEditable(
  status: Partial<CadStatus> | null | undefined,
): boolean {
  const loading = Boolean(status?.loading);
  return Boolean(status?.documentLabel) && !loading && hatchGapToleranceAvailable(status);
}
