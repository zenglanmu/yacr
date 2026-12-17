// UCS Manager model (pure data, no React/DOM).
//
// AutoCAD's bare UCSMAN opens the UCS dialog; this build projects the active
// UCS and the session-scoped named UCS table, and edits it through the real
// `UCS SAVE <name>`, `UCS WORLD`, `UCSMAN RESTORE <name>` and
// `UCSMAN DELETE <name>` commands. The table is session state and is never
// persisted to `.ymodel`; the manager says so honestly.
import type { CadNamedUcs, CadStatus } from './cad-status.ts';

const CONTROL = /[\u0000-\u001f\u007f]/;

/** Whether typed text is the bare `UCSMAN` dialog selector. */
export function isUcsManagerDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'UCSMAN';
}

/** The saved named UCS rows, tolerating an older host's omission. */
export function ucsManagerRows(
  status: Partial<CadStatus> | null | undefined,
): readonly CadNamedUcs[] {
  return Array.isArray(status?.ucsNamed) ? status.ucsNamed : [];
}

/** Local validation key for a saved UCS name, or `null` when usable. */
export function ucsNameErrorKey(rawName: unknown): string | null {
  const name = String(rawName ?? '').trim();
  if (name.length === 0) return 'ucs_manager.error.required';
  if (CONTROL.test(name) || name.includes('"')) return 'ucs_manager.error.invalid_name';
  return null;
}

/** `UCS SAVE <name>` (the rest of the line is the saved name). */
export function ucsSaveCommand(rawName: unknown): string | null {
  if (ucsNameErrorKey(rawName) !== null) return null;
  return `UCS SAVE ${String(rawName ?? '').trim()}`;
}

/** `UCSMAN RESTORE <name>`. */
export function ucsRestoreCommand(rawName: unknown): string | null {
  if (ucsNameErrorKey(rawName) !== null) return null;
  return `UCSMAN RESTORE ${String(rawName ?? '').trim()}`;
}

/** `UCSMAN DELETE <name>`. */
export function ucsDeleteCommand(rawName: unknown): string | null {
  if (ucsNameErrorKey(rawName) !== null) return null;
  return `UCSMAN DELETE ${String(rawName ?? '').trim()}`;
}

/** `UCS WORLD`: the always-available world coordinate system. */
export function ucsWorldCommand(): string {
  return 'UCS WORLD';
}

/** Format a 3-vector readout for the dialog (six decimals, trailing zeros kept). */
export function formatUcsVector(vector: readonly number[] | null | undefined): string {
  if (!Array.isArray(vector) || vector.length !== 3 || !vector.every(Number.isFinite)) return '—';
  return vector.map(value => (Object.is(value, -0) ? 0 : value).toFixed(6)).join(', ');
}
