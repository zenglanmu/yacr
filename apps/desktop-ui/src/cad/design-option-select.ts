// Active-design-option selector helpers for the shared domain status bar.
//
// The option list and active name are host projections:
// `cad_status.designOptions` and `cad_status.activeDesignOption` come from the
// document's `tables/design-options.json` record. This module derives the
// `<select>` choices and the exact `DESIGNOPTIONS <name>` line without keeping
// state or touching the host status.
//
// The host parses `DESIGNOPTIONS <name> [ASSIGN]`: a name whose last whitespace
// token is `ASSIGN` (case-insensitive) would be read as the `ASSIGN` flag, so it
// cannot be activated through this line. Such an option stays visible verbatim
// but is disabled; the existing `bim.designoptions.hint` catalog row is its
// tooltip (no new i18n key). Names are otherwise used verbatim (inner spaces
// included) and the host still owns the authoritative validation and refusal.

import { normalizedDesignOptionName } from '../domains/bim/design-options-model.ts';

/** One design option derived from the host's stored list. */
export interface DesignOptionSelectOption {
  readonly name: string;
  readonly selected: boolean;
  readonly disabled: boolean;
  readonly command: string | null;
  /** Existing catalog key for a disabled row, or null when selectable. */
  readonly titleKey: string | null;
}

/** The subset of `cad_status` the design-option selector reads. */
export interface DesignOptionSelectStatus {
  readonly activeDesignOption?: string | null;
  readonly designOptions?: readonly string[] | null;
}

/**
 * True when `DESIGNOPTIONS <name>` would be parsed as the
 * `DESIGNOPTIONS <name> ASSIGN` form: the name's last whitespace-separated
 * token is `ASSIGN` (case-insensitive, matching the host parser).
 */
export function designOptionNameIsAssignAmbiguous(name: string | null | undefined): boolean {
  if (typeof name !== 'string') return false;
  const tokens = name.trim().split(/\s+/).filter(token => token.length > 0);
  return tokens.length > 0 && tokens[tokens.length - 1].toUpperCase() === 'ASSIGN';
}

/**
 * The exact `DESIGNOPTIONS <name>` line for a selectable stored name, or null
 * when the name is empty, carries control characters, is longer than the host
 * limit, or ends with the reserved `ASSIGN` token.
 */
export function designOptionSwitchCommand(name: string | null | undefined): string | null {
  if (typeof name !== 'string') return null;
  const normalized = normalizedDesignOptionName(name);
  if (normalized === null) return null;
  return `DESIGNOPTIONS ${normalized}`;
}

/**
 * The dropdown choices in the host's stored order, or an empty list when the
 * bar must not render a dropdown (no active name, or no stored non-empty list
 * — the caller then keeps the static active readout or renders nothing).
 */
export function designOptionSelectOptions(
  status: DesignOptionSelectStatus | null | undefined,
): readonly DesignOptionSelectOption[] {
  const active = status?.activeDesignOption;
  if (typeof active !== 'string' || active.length === 0) return [];
  const list = status?.designOptions;
  if (list === null || list === undefined || !Array.isArray(list) || list.length === 0) {
    return [];
  }
  const options: DesignOptionSelectOption[] = [];
  for (const entry of list) {
    if (typeof entry !== 'string') continue;
    const command = designOptionSwitchCommand(entry);
    options.push({
      name: entry,
      selected: entry === active,
      disabled: command === null,
      command,
      titleKey: command === null ? 'bim.designoptions.hint' : null,
    });
  }
  return options;
}
