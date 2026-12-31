// The BIM assembly panel's pure model: validation, command construction and the
// host's assembly-list projection.
//
// The host owns the current selection, the assembly semantics and every
// refusal. These helpers only answer whether an assembly name has a usable
// shape, build the typed line and normalize the host's status rows:
//
//   * `ASSEMBLY <name...>` (the name trimmed, inner whitespace runs collapsed
//     to one space like the host parser's token join, then 1..=64 characters,
//     no control characters 0x00-0x1f or 0x7f-0x9f, never quoted)
//   * `ASSEMBLYDELETE <name...>` (the same collapsed name rules; the row name
//     is only addressable when collapsing leaves it unchanged, so a stored
//     name with a multi-space run is never rewritten into another assembly's
//     name)
//   * `ASSEMBLYVIEW <name...>` (the row's stored name trimmed and kept
//     verbatim, never quoted; the host's rest-join parser owns the name match
//     and creates the named view, so the panel never optimistically adds one)
//   * `ASSEMBLYRENAME <old> <new>` (two whitespace-separated fields; each
//     trimmed field is 1..=64 characters without control characters and keeps
//     its internal whitespace verbatim, matching the host's quoted-field
//     grammar; a field carrying whitespace, `"` or `\` is double quoted with
//     `\"` and `\\` escapes, otherwise it is a bare token; an unchanged
//     name is refused)
//   * `shell.status.assemblies` rows (missing, null or non-array reads as an
//     empty list; non-object entries and unusable names are dropped; the host's
//     order is kept and the stored name is preserved verbatim after trimming;
//     a safe non-negative integer `memberCount` is kept, anything else falls
//     back to 0)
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

/** The i18n key of the per-row create-view action. */
export const ASSEMBLY_VIEW_KEY = 'bim.assembly.view';

/** The i18n key of the inline rename confirm button. */
export const ASSEMBLY_RENAME_APPLY_KEY = 'bim.assembly.rename_apply';

/** The shared cancel key the inline rename editor reuses. */
export const ASSEMBLY_RENAME_CANCEL_KEY = 'tool.cancel';

const RENAME_NEEDS_QUOTES = /[\s"\\]/;

const CONTROL_CHARACTER = /[\u0000-\u001f\u007f-\u009f]/;

/**
 * Validate one assembly name without touching its inner spacing: trim the
 * edges, reject control characters (`0x00-0x1f`, `0x7f-0x9f`) and require
 * 1..=64 code points. A blank or unusable name returns null. This is the
 * quoted `ASSEMBLYRENAME` field rule and the host status row rule.
 */
function trimmedAssemblyName(name: string): string | null {
  const trimmed = name.trim();
  if (trimmed === '') return null;
  if (CONTROL_CHARACTER.test(trimmed)) return null;
  if ([...trimmed].length > ASSEMBLY_NAME_MAX_CHARS) return null;
  return trimmed;
}

/**
 * Normalize one typed `ASSEMBLY` name: trim the edges, reject control
 * characters (`0x00-0x1f`, `0x7f-0x9f`), collapse inner whitespace runs to one
 * space (the host typed parser joins the remaining tokens with single spaces),
 * then require 1..=64 code points. A blank or unusable name returns null; the
 * input case is preserved.
 */
export function normalizedAssemblyName(name: string): string | null {
  const trimmed = name.trim();
  if (trimmed === '') return null;
  if (CONTROL_CHARACTER.test(trimmed)) return null;
  const collapsed = trimmed.split(/\s+/u).join(' ');
  if ([...collapsed].length > ASSEMBLY_NAME_MAX_CHARS) return null;
  return collapsed;
}

/**
 * `ASSEMBLY <name...>`, or null for an unusable name.
 *
 * The line carries the trimmed name with inner whitespace runs collapsed to
 * one space and without quotes, so the host creates the same name the panel
 * validated. The host still owns the authoritative name validation, the
 * selection check and the refusal sentence.
 */
export function assemblyCommand(name: string): string | null {
  const normalized = normalizedAssemblyName(name);
  return normalized === null ? null : `ASSEMBLY ${normalized}`;
}

/**
 * `ASSEMBLYDELETE <name...>`, or null for an unusable name or for a stored
 * name the typed parser cannot address exactly.
 *
 * The host typed parser collapses inner whitespace runs before matching, so
 * this builder only emits the line when trimming/collapsing leaves the name
 * unchanged; otherwise deleting row `A  B` would silently target another
 * assembly named `A B`. Such a row stays disabled (a quoted `ASSEMBLYRENAME`
 * can still rename it to an addressable name first).
 */
export function assemblyDeleteCommand(name: string): string | null {
  const normalized = normalizedAssemblyName(name);
  const exact = trimmedAssemblyName(name);
  if (normalized === null || exact === null || normalized !== exact) return null;
  return `ASSEMBLYDELETE ${exact}`;
}

/**
 * `ASSEMBLYVIEW <name...>`, or null for an unusable name.
 *
 * The row's stored name is trimmed and kept verbatim: inner spacing is not
 * collapsed, nothing is quoted or escaped, and the host's rest-join parser
 * owns the name match. Host-created assembly names are already single-spaced,
 * so an emitted line addresses exactly the row the panel shows; the host still
 * owns the authoritative existence check, the view creation and the refusal.
 */
export function assemblyViewCommand(name: string): string | null {
  const exact = trimmedAssemblyName(name);
  return exact === null ? null : `ASSEMBLYVIEW ${exact}`;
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
 * Both fields are trimmed, must be 1..=64 code points without control
 * characters, and keep their internal whitespace verbatim (the host's quoted
 * rename grammar preserves it); the trimmed values are quoted as needed and
 * separated by one space. The host still owns the authoritative existence
 * check, the duplicate-name refusal and the write.
 */
export function assemblyRenameCommand(oldName: string, newName: string): string | null {
  const oldField = trimmedAssemblyName(oldName);
  const newField = trimmedAssemblyName(newName);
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
 * Coerce one host `memberCount` to a non-negative safe integer. Anything else
 * (missing, null, a string, a fractional number, NaN, Infinity, a negative
 * number or an integer above `Number.MAX_SAFE_INTEGER`) falls back to 0.
 */
function assemblyMemberCount(value: unknown): number {
  if (typeof value !== 'number') return 0;
  if (!Number.isSafeInteger(value) || value < 0) return 0;
  return value === 0 ? 0 : value;
}

/**
 * The panel rows for the host's `shell.status.assemblies` projection.
 *
 * A missing, null or non-array value reads as an empty list. Non-object
 * entries and entries whose `name` is not a string or fails the assembly-name
 * rules are dropped; the host's order and stored inner spacing are preserved.
 * `memberCount` is kept when it is a non-negative safe integer and otherwise
 * falls back to 0.
 */
export function assemblyRows(assemblies: unknown): readonly AssemblyRow[] {
  if (!Array.isArray(assemblies)) return [];
  const rows: AssemblyRow[] = [];
  for (const entry of assemblies as readonly unknown[]) {
    if (typeof entry !== 'object' || entry === null || Array.isArray(entry)) continue;
    const record = entry as { readonly name?: unknown; readonly memberCount?: unknown };
    if (typeof record.name !== 'string') continue;
    const name = trimmedAssemblyName(record.name);
    if (name === null) continue;
    rows.push({ name, memberCount: assemblyMemberCount(record.memberCount) });
  }
  return rows;
}

/**
 * Stable React key for one host assembly row. The host keeps assembly names
 * unique (create and rename refuse duplicates), but an imported document can
 * repeat a name; the occurrence ordinal prefixed before the name keeps every
 * key unique without depending on the row's position when names are unique.
 * Row names never contain control characters and the ordinal never contains a
 * colon, so the first colon delimits the two parts unambiguously.
 */
export function assemblyRowKey(rows: readonly AssemblyRow[], index: number): string {
  const row = rows[index];
  if (row === undefined) return '';
  let ordinal = 0;
  for (let cursor = 0; cursor < index; cursor += 1) {
    if (rows[cursor]?.name === row.name) ordinal += 1;
  }
  return `${ordinal}:${row.name}`;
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
