// Text Style Manager model (pure data, no React/DOM).
//
// AutoCAD's bare STYLE opens the Text Style Manager; the typed table forms
// (`?`/LIST, NEW, RENAME, DELETE, SET <name> FONT|KEYS|ADDKEY|REMOVEKEY <value>)
// are the real host writes. This build stores a style name plus logical font
// resource keys and has no current text-style variable, so the manager edits
// those fields and never invents a current flag.
import type { CadStatus, CadTextStyleStatus } from '../cad/cad-status.ts';

export interface TextStyleModifyPlan {
  readonly keys: readonly string[];
  readonly errorKey: string | null;
  readonly changed: boolean;
}

const CONTROL = /[\u0000-\u001f\u007f]/;
const INVALID_KEY = /[\s,]/;

/** Whether typed text is the bare `STYLE` dialog selector. */
export function isTextStyleDialogCommand(text: unknown): boolean {
  return String(text ?? '').trim().toUpperCase() === 'STYLE';
}

/** The stored text styles, tolerating an older host's omission. */
export function textStyleRows(
  status: Partial<CadStatus> | null | undefined,
): readonly CadTextStyleStatus[] {
  return Array.isArray(status?.textStyles) ? status.textStyles : [];
}

/** Local validation key for a style name, or `null` when it can be sent. */
export function textStyleNameErrorKey(
  rawName: unknown,
  existingNames: readonly string[],
  allowSame: string | null = null,
): string | null {
  const name = String(rawName ?? '').trim();
  if (name.length === 0) return 'text_style.error.required';
  if (CONTROL.test(name) || name.includes('"')) return 'text_style.error.invalid_name';
  const lower = name.toLowerCase();
  const same = allowSame === null ? null : allowSame.trim().toLowerCase();
  for (const existing of existingNames) {
    const candidate = existing.trim().toLowerCase();
    if (candidate !== lower) continue;
    if (same !== null && candidate === same) continue;
    return 'text_style.error.duplicate';
  }
  return null;
}

/** One token for the host's quoted-token parser (names with spaces are quoted). */
export function textStyleNameToken(rawName: unknown): string | null {
  const name = String(rawName ?? '').trim();
  if (name.length === 0 || CONTROL.test(name) || name.includes('"')) return null;
  return /\s/.test(name) ? `"${name}"` : name;
}

/** `STYLE NEW <name> [<base>]`. */
export function textStyleNewCommand(rawName: unknown, rawBase: unknown = null): string | null {
  const name = textStyleNameToken(rawName);
  if (name === null) return null;
  if (rawBase === null || rawBase === undefined || String(rawBase).trim() === '') {
    return `STYLE NEW ${name}`;
  }
  const base = textStyleNameToken(rawBase);
  return base === null ? null : `STYLE NEW ${name} ${base}`;
}

/** `STYLE RENAME <old> <new>`. */
export function textStyleRenameCommand(rawOld: unknown, rawNew: unknown): string | null {
  const old = textStyleNameToken(rawOld);
  const next = textStyleNameToken(rawNew);
  return old === null || next === null ? null : `STYLE RENAME ${old} ${next}`;
}

/** `STYLE DELETE <name>`. */
export function textStyleDeleteCommand(rawName: unknown): string | null {
  const name = textStyleNameToken(rawName);
  return name === null ? null : `STYLE DELETE ${name}`;
}

/** Local validation key for one font resource key, or `null` when usable. */
export function textStyleKeyErrorKey(rawKey: unknown): string | null {
  const key = String(rawKey ?? '').trim();
  if (key.length === 0) return 'text_style.error.key_required';
  if (CONTROL.test(key) || INVALID_KEY.test(key)) return 'text_style.error.key_invalid';
  return null;
}

/** Normalize a draft key list (trim, drop blanks, preserve first occurrence). */
export function normalizeTextStyleKeys(keys: readonly unknown[] | null | undefined): string[] {
  const result: string[] = [];
  for (const raw of Array.isArray(keys) ? keys : []) {
    const key = String(raw ?? '').trim();
    if (key.length === 0 || result.includes(key)) continue;
    result.push(key);
  }
  return result;
}

/** The key-list changes for one selected style, or the first invalid key. */
export function textStyleModifyPlan(
  style: CadTextStyleStatus,
  keys: readonly unknown[] | null | undefined,
): TextStyleModifyPlan {
  for (const raw of Array.isArray(keys) ? keys : []) {
    const errorKey = textStyleKeyErrorKey(raw);
    if (errorKey !== null) return { keys: [], errorKey, changed: false };
  }
  const next = normalizeTextStyleKeys(keys);
  const current = normalizeTextStyleKeys(style.resourceKeys);
  const changed = next.length !== current.length || next.some((key, index) => key !== current[index]);
  return { keys: next, errorKey: null, changed };
}

/** `STYLE SET <name> KEYS <key1,key2,...>` for a changed key list. */
export function textStyleKeysCommand(
  rawName: unknown,
  keys: readonly unknown[] | null | undefined,
): string | null {
  const name = textStyleNameToken(rawName);
  if (name === null) return null;
  for (const raw of Array.isArray(keys) ? keys : []) {
    if (textStyleKeyErrorKey(raw) !== null) return null;
  }
  const normalized = normalizeTextStyleKeys(keys);
  const value = normalized.length === 0 ? '""' : normalized.join(',');
  return `STYLE SET ${name} KEYS ${value}`;
}
