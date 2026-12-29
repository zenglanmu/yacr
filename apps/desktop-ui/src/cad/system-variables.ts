// System Variables dialog model (pure data, no React/DOM).
//
// AutoCAD's SYSVDLG opens the System Variables dialog. This build projects the
// closed `MODELLED_SYSTEM_VARIABLES` set from `cad_status.systemVariables[]`
// (live value + kind, or an explicit absent reason) and edits it through the
// existing `SYSVDLG <name> <value>` command. Watching toggles the session-only
// `SYSVARMONITOR ADD|REMOVE <name>` set. Drawing-saved variables persist with
// the drawing (`.ymodel` document header `variables`); the registry-reference
// and not-saved variables stay session-scoped. Variables outside the modelled
// set, `.svf` files and file save/restore dialogs are not invented here.
import type { CadStatus, CadSystemVariableStatus } from './cad-status.ts';
import { SYSTEM_VARIABLE_METADATA, SYSVAR_CONTROL, systemVariableMetadata, systemVariableReferenceSavedInKey, systemVariableSavedInKey } from "./sysvar-control.ts";
import type { SystemVariableMetadata, SystemVariableReferenceSavedIn, SystemVariableSavedIn, SystemVariableTextResolver } from "./sysvar-control.ts";

/**
 * Localized `Saved In` display for one variable: where the current value is
 * stored (with the drawing or for the current session).
 */
export function systemVariableSavedInLabel(
  metadata: Pick<SystemVariableMetadata, 'savedIn' | 'referenceSavedIn'>,
  translate: SystemVariableTextResolver,
): string {
  return translate(systemVariableSavedInKey(metadata.savedIn));
}

function metadataSearchText(name: unknown, translate?: SystemVariableTextResolver): string[] {
  const metadata = systemVariableMetadata(name);
  if (metadata === null) return [];
  const parts: string[] = [
    metadata.initial ?? '',
    metadata.savedIn,
    metadata.aliasOf ?? '',
    metadata.referenceName ?? '',
  ];
  if (metadata.referenceSavedIn !== null) parts.push(metadata.referenceSavedIn);
  if (translate !== undefined) {
    parts.push(translate(metadata.descriptionKey));
    parts.push(translate(systemVariableSavedInKey(metadata.savedIn)));
    if (metadata.referenceSavedIn !== null) {
      parts.push(translate(systemVariableReferenceSavedInKey(metadata.referenceSavedIn)));
    }
  }
  return parts;
}

/** Whether typed text is the bare `SYSVDLG` dialog selector. */
export function isSystemVariablesDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'SYSVDLG';
}

/** Whether typed text is the bare `SYSVARMONITOR` monitor-dialog selector. */
export function isSystemVariableMonitorDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'SYSVARMONITOR';
}

/** The modelled system-variable rows, tolerating an older host's omission. */
export function systemVariableRows(
  status: Partial<CadStatus> | null | undefined,
): readonly CadSystemVariableStatus[] {
  return Array.isArray(status?.systemVariables) ? status.systemVariables : [];
}

/** The watched rows only (the monitor's default scope). */
export function watchedSystemVariableRows(
  rows: readonly CadSystemVariableStatus[],
): readonly CadSystemVariableStatus[] {
  return rows.filter(row => row.watched);
}

/**
 * Case-insensitive local filter over name, kind, value, absent reason and the
 * reference metadata (initial value, saved-in class, alias/reference name and,
 * when a resolver is supplied, the localized description and labels).
 */
export function filterSystemVariables(
  rows: readonly CadSystemVariableStatus[],
  query: unknown,
  translate?: SystemVariableTextResolver,
): readonly CadSystemVariableStatus[] {
  const needle = String(query ?? '').trim().toLowerCase();
  if (needle.length === 0) return rows;
  return rows.filter(row => [
    row.name, row.kind ?? '', row.value ?? '', row.absent ?? '',
    ...metadataSearchText(row.name, translate),
  ].some(text => text.toLowerCase().includes(needle)));
}

/** Local validation key for an edited value, or `null` when usable. */
export function systemVariableValueErrorKey(rawValue: unknown): string | null {
  const value = String(rawValue ?? '').trim();
  if (value.length === 0) return 'system_variables.error.value_required';
  if (SYSVAR_CONTROL.test(value)) return 'system_variables.error.value_invalid';
  return null;
}

/** `SYSVDLG <name> <value>`, or `null` when the local shape is invalid. */
export function systemVariableSetCommand(rawName: unknown, rawValue: unknown): string | null {
  const name = String(rawName ?? '').trim().toUpperCase();
  if (name.length === 0) return null;
  if (systemVariableValueErrorKey(rawValue) !== null) return null;
  return `SYSVDLG ${name} ${String(rawValue ?? '').trim()}`;
}

/** `SYSVARMONITOR ADD|REMOVE <name>` for the row's opposite watch state. */
export function systemVariableWatchCommand(rawName: unknown, watched: boolean): string | null {
  const name = String(rawName ?? '').trim().toUpperCase();
  if (name.length === 0) return null;
  return `SYSVARMONITOR ${watched ? 'REMOVE' : 'ADD'} ${name}`;
}
export { SYSTEM_VARIABLE_METADATA, SYSVAR_CONTROL, systemVariableMetadata, systemVariableReferenceSavedInKey, systemVariableSavedInKey } from "./sysvar-control.ts";
export type { SystemVariableMetadata, SystemVariableReferenceSavedIn, SystemVariableSavedIn, SystemVariableTextResolver } from "./sysvar-control.ts";
