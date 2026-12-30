// The BIM assembly panel's pure model: validation, command construction and the
// host's assembly-list projection.
//
// The host owns the current selection, the assembly semantics and every
// refusal. These helpers only answer whether an assembly name has a usable
// shape, build the typed line and normalize the host's status rows:
//
//   * `ASSEMBLY <name...>` (the name trimmed, 1..=64 characters, no control
//     characters 0x00-0x1f or 0x7f-0x9f, spaces kept verbatim, never quoted)
//   * `ASSEMBLYDELETE <name...>` (the same name rules; the whole trimmed name
//     is the argument, inner spaces kept verbatim and never quoted)
//   * `ASSEMBLYRENAME <old> <new>` (two whitespace-separated fields; each
//     trimmed field is 1..=64 characters without control characters; a field
//     carrying whitespace, `"` or `\` is double quoted with `\"` and `\\`
//     escapes, otherwise it is a bare token; an unchanged name is refused)
//   * `shell.status.assemblies` rows (missing, null or non-array reads as an
//     empty list; non-object entries and unusable names are dropped; the host's
//     order is kept; a non-negative integer `memberCount` is kept, anything
//     else falls back to 0)
//
// No DOM, no React, no I/O, no local selection or status store and no command
// parser import.

/** Longest assembly name the host accepts, in characters. */
export const ASSEMBLY_NAME_MAX_CHARS = 64;

/** The i18n key shown when the assembly name is unusable. */
export const ASSEMBLY_INVALID_KEY = 'bim.assembly.invalid';

/** One row of the document assembly list. */
export interface AssemblyRow {
  readonly name: string;
  readonly memberCount: number;
}

/** The i18n key of the per-row delete action. */
export const ASSEMBLY_DELETE_KEY = 'bim.assembly.delete';

/** The i18n key shown when the document has no assemblies. */
export const ASSEMBLY_EMPTY_KEY = 'bim.assembly.empty';

/** The i18n key of the member count template (`{count}`). */
export const ASSEMBLY_MEMBERS_KEY = 'bim.assembly.members';

/** The i18n key of the per-row rename action and its editor label. */
export const ASSEMBLY_RENAME_KEY = 'bim.assembly.rename';

/** The i18n key of the inline rename confirm button. */
export const ASSEMBLY_RENAME_APPLY_KEY = 'bim.assembly.rename_apply';

/** The shared cancel key the inline rename editor reuses. */
export const ASSEMBLY_RENAME_CANCEL_KEY = 'tool.cancel';

const RENAME_NEEDS_QUOTES = /[\s"\\]/;

/**
 * Normalize one assembly name: trim the edges, then require 1..=64 characters
 * without control characters (`0x00-0x1f`, `0x7f-0x9f`). A blank or unusable
 * name returns null; inner spaces and the input case are preserved.
 */
export function normalizedAssemblyName(name: string): string | null {
  const trimmed = name.trim();
  if (trimmed === '') return null;
  if ([...trimmed].length > ASSEMBLY_NAME_MAX_CHARS) return null;
  for (const char of trimmed) {
    const code = char.codePointAt(0) ?? 0;
    if (code < 0x20 || (code >= 0x7f && code <= 0x9f)) return null;
  }
  return trimmed;
}

/**
 * `ASSEMBLY <name...>`, or null for an unusable name.
 *
 * The line carries the trimmed name without quotes. The host still owns the
 * authoritative name validation, the selection check and the refusal sentence.
 */
export function assemblyCommand(name: string): string | null {
  const normalized = normalizedAssemblyName(name);
  return normalized === null ? null : `ASSEMBLY ${normalized}`;
}

/**
 * `ASSEMBLYDELETE <name...>`, or null for an unusable name.
 *
 * The line carries the trimmed name without quotes; a name with spaces is the
 * whole trailing argument and the host still validates it.
 */
export function assemblyDeleteCommand(name: string): string | null {
  const normalized = normalizedAssemblyName(name);
  return normalized === null ? null : `ASSEMBLYDELETE ${normalized}`;
}

/**
 * Quote one field for `ASSEMBLYRENAME`'s two-field tail.
 *
 * The field is kept verbatim: a non-empty field with no whitespace, `"` or `\`
 * stays a bare token; anything else (including the empty field) is wrapped in
 * double quotes, where `"` becomes `\"` and `\` becomes `\\` -- the only two
 * escapes the host grammar defines. No trimming happens here; the command
 * builder validates and trims its fields before quoting them.
 */
export function quoteAssemblyRenameField(name: string): string {
  if (name !== '' && !RENAME_NEEDS_QUOTES.test(name)) return name;
  let quoted = '"';
  for (const char of name) {
    if (char === '"' || char === '\\') quoted += `\\${char}`;
    else quoted += char;
  }
  return `${quoted}"`;
}

/**
 * `ASSEMBLYRENAME <old> <new>`, or null when either field is unusable or the
 * two trimmed names are identical.
 *
 * Both fields follow the assembly name rules (trimmed 1..=64 characters, no
 * control characters); the trimmed values are quoted as needed and separated
 * by one space. The host still owns the authoritative existence check, the
 * duplicate-name refusal and the write.
 */
export function assemblyRenameCommand(oldName: string, newName: string): string | null {
  const oldField = normalizedAssemblyName(oldName);
  const newField = normalizedAssemblyName(newName);
  if (oldField === null || newField === null) return null;
  if (oldField === newField) return null;
  return `ASSEMBLYRENAME ${quoteAssemblyRenameField(oldField)} ${quoteAssemblyRenameField(newField)}`;
}

/** The i18n key for an unusable or unchanged rename, or null when usable. */
export function assemblyRenameInputError(oldName: string, newName: string): string | null {
  return assemblyRenameCommand(oldName, newName) === null ? ASSEMBLY_INVALID_KEY : null;
}

/** The i18n key for an unusable name, or null when the name is usable. */
export function assemblyInputError(name: string): string | null {
  return assemblyCommand(name) === null ? ASSEMBLY_INVALID_KEY : null;
}

/**
 * Coerce one host `memberCount` to a non-negative integer. Anything else
 * (missing, null, a string, a fractional number, NaN, Infinity, a negative
 * number) falls back to 0.
 */
function assemblyMemberCount(value: unknown): number {
  if (typeof value !== 'number') return 0;
  if (!Number.isInteger(value) || value < 0) return 0;
  return value === 0 ? 0 : value;
}

/**
 * The panel rows for the host's `shell.status.assemblies` projection.
 *
 * A missing, null or non-array value reads as an empty list. Non-object
 * entries and entries whose `name` is not a string or fails the assembly-name
 * rules are dropped; the host's order is preserved. `memberCount` is kept when
 * it is a non-negative integer and otherwise falls back to 0.
 */
export function assemblyRows(assemblies: unknown): readonly AssemblyRow[] {
  if (!Array.isArray(assemblies)) return [];
  const rows: AssemblyRow[] = [];
  for (const entry of assemblies as readonly unknown[]) {
    if (typeof entry !== 'object' || entry === null || Array.isArray(entry)) continue;
    const record = entry as { readonly name?: unknown; readonly memberCount?: unknown };
    if (typeof record.name !== 'string') continue;
    const name = normalizedAssemblyName(record.name);
    if (name === null) continue;
    rows.push({ name, memberCount: assemblyMemberCount(record.memberCount) });
  }
  return rows;
}

/** A template key + count pair; the component calls `t(key, { count })`. */
export interface AssemblyMembersLabel {
  readonly key: typeof ASSEMBLY_MEMBERS_KEY;
  readonly count: number;
}

/**
 * The member-count template input for one row: the `bim.assembly.members` key
 * and a sanitized non-negative integer count. No localized text is built here.
 */
export function assemblyMembersText(count: unknown): AssemblyMembersLabel {
  return { key: ASSEMBLY_MEMBERS_KEY, count: assemblyMemberCount(count) };
}
