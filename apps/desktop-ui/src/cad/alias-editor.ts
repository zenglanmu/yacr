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
