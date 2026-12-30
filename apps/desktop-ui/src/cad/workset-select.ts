// Active-workset selector helpers for the shared domain status bar.
//
// The workset list and active name are host projections: `cad_status.worksets`
// and `cad_status.activeWorkset` come from the document's `tables/worksets.json`
// record. This module derives the `<select>` choices and the exact
// `WORKSETS <name>` line without keeping state or touching the host status.
//
// The host parses `WORKSETS <name> [ASSIGN]`: a name whose last whitespace
// token is `ASSIGN` (ASCII case-insensitive) would be read as the `ASSIGN`
// flag, so it cannot be activated through this line. Such an option stays
// visible verbatim but is disabled; the existing `bim.worksets.assign` catalog
// row is its tooltip (no new i18n key).

/** One workset option derived from the host's stored list. */
export interface WorksetSelectOption {
  readonly name: string;
  readonly selected: boolean;
  readonly disabled: boolean;
  readonly command: string | null;
  /** Existing catalog key for a disabled row, or null when selectable. */
  readonly titleKey: string | null;
}

/** The subset of `cad_status` the workset selector reads. */
export interface WorksetSelectStatus {
  readonly activeWorkset?: string | null;
  readonly worksets?: readonly string[] | null;
}

/**
 * True when `WORKSETS <name>` would be parsed as the `WORKSETS <name> ASSIGN`
 * form: the name's last whitespace-separated token is `ASSIGN` (ASCII
 * case-insensitive, matching the host parser).
 */
export function worksetNameIsAssignAmbiguous(name: string | null | undefined): boolean {
  if (typeof name !== 'string') return false;
  const tokens = name.trim().split(/\s+/).filter(token => token.length > 0);
  return tokens.length > 0 && tokens[tokens.length - 1].toUpperCase() === 'ASSIGN';
}

/**
 * The exact `WORKSETS <name>` line for a selectable stored name, or null when
 * the name is empty, carries control characters, or ends with the reserved
 * `ASSIGN` token (see `worksetNameIsAssignAmbiguous`).
 */
export function worksetSwitchCommand(name: string | null | undefined): string | null {
  if (typeof name !== 'string') return null;
  const trimmed = name.trim();
  if (trimmed.length === 0) return null;
  if (/[\u0000-\u001f\u007f]/.test(trimmed)) return null;
  if (worksetNameIsAssignAmbiguous(trimmed)) return null;
  return `WORKSETS ${trimmed}`;
}

/**
 * The dropdown choices in the host's stored order, or an empty list when the
 * bar must not render a dropdown (no active name, or no stored non-empty
 * list — the caller then keeps the static active readout or renders nothing).
 */
export function worksetSelectOptions(
  status: WorksetSelectStatus | null | undefined,
): readonly WorksetSelectOption[] {
  const active = status?.activeWorkset;
  if (typeof active !== 'string' || active.length === 0) return [];
  const list = status?.worksets;
  if (list === null || list === undefined || !Array.isArray(list) || list.length === 0) {
    return [];
  }
  const options: WorksetSelectOption[] = [];
  for (const entry of list) {
    if (typeof entry !== 'string') continue;
    const command = worksetSwitchCommand(entry);
    options.push({
      name: entry,
      selected: entry === active,
      disabled: command === null,
      command,
      titleKey: command === null ? 'bim.worksets.assign' : null,
    });
  }
  return options;
}
