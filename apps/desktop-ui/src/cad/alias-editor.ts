// Command alias editor model (pure data, no React/DOM).
//
// AutoCAD's ALIASEDIT opens the Alias Editor; this build's host keeps a durable
// runtime alias table (persisted through the host preference, never acad.pgp)
// consulted before the shipped aliases. Bare ALIASEDIT opens the chrome dialog;
// typed `ALIASEDIT LIST`, `ALIASEDIT ADD <alias> <target>` and
// `ALIASEDIT REMOVE <alias>` stay the real host commands. The shipped alias
// table stays read-only and cannot be removed from here.
import type { CadRuntimeAlias, CadStatus } from './cad-status.ts';

export const ALIAS_MAX_LEN = 20;
export const ALIAS_PATTERN = /^[A-Za-z0-9\-_?*+]+$/;
export const CONTROL_CHARS = /[\u0000-\u001f\u007f]/;
/** Host `ESSENTIAL_COMMANDS`: these names can never be shadowed by an alias. */
export const ESSENTIAL_ALIAS_NAMES: readonly string[] = Object.freeze([
  'ALIASEDIT', 'CANCEL', 'OPEN', 'REDEFINE', 'SAVE', 'UNDEFINE',
]);

/** Whether typed text is the bare `ALIASEDIT` dialog selector. */
export function isAliasEditorDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'ALIASEDIT';
}

/** The durable runtime alias rows, tolerating an older host's omission. */
export function aliasEditorRows(
  status: Partial<CadStatus> | null | undefined,
): readonly CadRuntimeAlias[] {
  return Array.isArray(status?.runtimeAliases) ? status.runtimeAliases : [];
}

function aliasShapeErrorKey(rawAlias: unknown): string | null {
  const alias = String(rawAlias ?? '').trim();
  if (alias.length === 0) return 'alias_editor.error.alias_required';
  if (alias.length > ALIAS_MAX_LEN) return 'alias_editor.error.alias_too_long';
  if (!ALIAS_PATTERN.test(alias)) return 'alias_editor.error.alias_invalid';
  return null;
}

/**
 * Local validation key for a new runtime alias, or `null` when usable.
 * Mirrors the host's name shape, essential set, runtime duplicates and shipped
 * alias conflicts (the host remains the final authority).
 */
export function aliasNameErrorKey(
  rawAlias: unknown,
  runtimeRows: readonly CadRuntimeAlias[] = [],
  shippedAliases: readonly string[] = [],
): string | null {
  const shape = aliasShapeErrorKey(rawAlias);
  if (shape !== null) return shape;
  const key = String(rawAlias ?? '').trim().toUpperCase();
  if (ESSENTIAL_ALIAS_NAMES.includes(key)) return 'alias_editor.error.alias_essential';
  if (runtimeRows.some(row => row.alias.toUpperCase() === key)) return 'alias_editor.error.duplicate';
  if (shippedAliases.some(alias => String(alias ?? '').trim().toUpperCase() === key)) {
    return 'alias_editor.error.shipped_conflict';
  }
  return null;
}

/** Local validation key for an add target or a remove alias shape. */
export function aliasTargetErrorKey(
  rawTarget: unknown,
  knownTargets: readonly string[] = [],
): string | null {
  const target = String(rawTarget ?? '').trim();
  if (target.length === 0) return 'alias_editor.error.target_required';
  if (CONTROL_CHARS.test(target)) return 'alias_editor.error.target_invalid';
  if (knownTargets.length > 0
    && !knownTargets.some(name => name.trim().toUpperCase() === target.toUpperCase())) {
    return 'alias_editor.error.unknown_target';
  }
  return null;
}

/** `ALIASEDIT ADD <alias> <target>`, or `null` when the local shape is invalid. */
export function aliasAddCommand(rawAlias: unknown, rawTarget: unknown): string | null {
  if (aliasShapeErrorKey(rawAlias) !== null) return null;
  if (aliasTargetErrorKey(rawTarget) !== null) return null;
  const alias = String(rawAlias ?? '').trim().toUpperCase();
  return `ALIASEDIT ADD ${alias} ${String(rawTarget ?? '').trim().toUpperCase()}`;
}

/** `ALIASEDIT REMOVE <alias>`, or `null` when the local shape is invalid. */
export function aliasRemoveCommand(rawAlias: unknown): string | null {
  if (aliasShapeErrorKey(rawAlias) !== null) return null;
  return `ALIASEDIT REMOVE ${String(rawAlias ?? '').trim().toUpperCase()}`;
}

/**
 * The official Alias Editor tabs. `command_aliases` is the real runtime alias
 * table; `shell_commands` (DOS/Shell alias + command + prompt) has no host
 * model and stays a disabled placeholder.
 */
export type AliasEditorTab = 'command_aliases' | 'shell_commands';

export const ALIAS_EDITOR_TABS: readonly AliasEditorTab[] = Object.freeze([
  'command_aliases', 'shell_commands',
]);

/** Catalog key for one Alias Editor tab label. */
export function aliasEditorTabLabelKey(tab: AliasEditorTab): string {
  return `alias_editor.tab.${tab}`;
}

/**
 * The official Shell Commands tab fields (DOS alias + command + prompt). The
 * host has no DOS/Shell alias model, so the dialog renders these labels as
 * disabled `Not modelled` placeholders.
 */
export const ALIAS_EDITOR_SHELL_FIELDS: readonly { readonly id: string; readonly labelKey: string }[] = Object.freeze([
  Object.freeze({ id: 'alias', labelKey: 'alias_editor.shell.alias' }),
  Object.freeze({ id: 'command', labelKey: 'alias_editor.shell.command' }),
  Object.freeze({ id: 'prompt', labelKey: 'alias_editor.shell.prompt' }),
]);

export interface AliasEditDraft {
  readonly alias: string;
  readonly target: string;
}

export interface AliasEditPlan {
  /** True when the draft differs from the selected row (or is invalid). */
  readonly changed: boolean;
  /** Ordered real host commands: REMOVE the old row, then ADD the new one. */
  readonly lines: readonly string[];
  /** Local validation key, or `null` when the edit can run. */
  readonly errorKey: string | null;
  /** Command that restores the old row if the ADD after REMOVE fails. */
  readonly restoreLine: string | null;
  /** The alias the host will hold after a successful edit. */
  readonly nextAlias: string;
}

/**
 * Plan one Edit submission.
 *
 * The host has no rename/patch form: `ALIASEDIT` accepts `ADD <alias> <target>`
 * and `REMOVE <alias>` (plus `LIST`) and persists each command atomically. An
 * edit is therefore always **REMOVE the old alias, then ADD the new
 * alias/target**, in that order: removing first frees the name when the alias
 * is unchanged or renamed, and adding first would be refused as a duplicate.
 * `restoreLine` re-adds the old row if the ADD step fails after the REMOVE
 * already committed. Validation excludes the edited row from the duplicate
 * check (keeping its own name is not a duplicate) while the host remains the
 * final authority.
 */
export function aliasEditPlan(
  current: CadRuntimeAlias,
  draft: AliasEditDraft,
  runtimeRows: readonly CadRuntimeAlias[] = [],
  shippedAliases: readonly string[] = [],
  knownTargets: readonly string[] = [],
): AliasEditPlan {
  const oldAlias = String(current?.alias ?? '').trim();
  const oldTarget = String(current?.command ?? '').trim();
  const nextAlias = String(draft?.alias ?? '').trim().toUpperCase();
  const nextTarget = String(draft?.target ?? '').trim().toUpperCase();
  const restoreLine = aliasAddCommand(oldAlias, oldTarget);
  if (nextAlias === oldAlias.toUpperCase() && nextTarget === oldTarget.toUpperCase()) {
    return { changed: false, lines: [], errorKey: null, restoreLine, nextAlias };
  }
  const others = (Array.isArray(runtimeRows) ? runtimeRows : [])
    .filter(row => String(row?.alias ?? '').trim().toUpperCase() !== oldAlias.toUpperCase());
  const nameError = aliasNameErrorKey(draft?.alias, others, shippedAliases);
  if (nameError !== null) {
    return { changed: true, lines: [], errorKey: nameError, restoreLine, nextAlias };
  }
  const targetError = aliasTargetErrorKey(draft?.target, knownTargets);
  if (targetError !== null) {
    return { changed: true, lines: [], errorKey: targetError, restoreLine, nextAlias };
  }
  const removeLine = aliasRemoveCommand(oldAlias);
  const addLine = aliasAddCommand(draft?.alias, draft?.target);
  if (removeLine === null || addLine === null) {
    return {
      changed: true,
      lines: [],
      errorKey: removeLine === null
        ? 'alias_editor.error.alias_invalid'
        : 'alias_editor.error.target_invalid',
      restoreLine,
      nextAlias,
    };
  }
  return { changed: true, lines: [removeLine, addLine], errorKey: null, restoreLine, nextAlias };
}
