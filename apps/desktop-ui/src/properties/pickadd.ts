// PICKADD control model for the Properties palette top bar.
//
// The host models PICKADD as a session/User-settings system variable and
// projects it in `cad_status.systemVariables[]` (`SETVAR`/`SYSVDLG` read and
// write the same token). The palette toggle is therefore a real editor: it
// reads the live row from the status and writes `SETVAR PICKADD <next>`; the
// next status poll echoes the value back, and no local mirror is kept.
//
// Official value domain (initial value 2): 0 replace (Shift adds), 1 add
// (Shift removes), 2 add and keep objects selected after SELECT (Shift
// removes), 3 replace (Shift adds). The palette button is the documented
// "Toggle Value of PICKADD Sysvar": add mode -> 0, replace mode -> 1.
import type { CadStatus } from '../cad/cad-status.ts';
import { systemVariableRows } from '../cad/system-variables.ts';

export const PICKADD_MIN = 0;
export const PICKADD_MAX = 3;
export const PICKADD_DEFAULT = 2;

/**
 * The host's live `PICKADD` value from the modelled `systemVariables[]` row,
 * or `null` when the host does not report a valid one (older host, no document,
 * absent value or malformed row). Absence disables the control instead of
 * guessing a default.
 */
export function pickAddStatus(
  status: Partial<CadStatus> | null | undefined,
): number | null {
  const row = systemVariableRows(status).find(entry => entry.name === 'PICKADD');
  if (!row || row.kind !== 'integer' || row.value === null || row.absent !== null) return null;
  const text = row.value.trim();
  if (!/^[0-3]$/.test(text)) return null;
  return Number(text);
}

/** Whether the reported value is add mode (`1`/`2`); `0`/`3` replace. */
export function pickAddAdds(value: number): boolean {
  return value === 1 || value === 2;
}

/**
 * The `SETVAR PICKADD <next>` line the top-bar toggle means for the live value,
 * or `null` when the value is unknown/out of domain (the control stays
 * disabled). Add mode writes `0`; replace mode writes `1`, matching the manual
 * toggle ("on (1) or off (0)").
 */
export function pickAddToggleCommand(value: number | null): string | null {
  if (value === null || !Number.isInteger(value)
    || value < PICKADD_MIN || value > PICKADD_MAX) {
    return null;
  }
  return pickAddAdds(value) ? 'SETVAR PICKADD 0' : 'SETVAR PICKADD 1';
}
