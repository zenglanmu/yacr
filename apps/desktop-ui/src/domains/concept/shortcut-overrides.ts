// Chrome-local custom shortcut bindings for the concept profile.
//
// The defaults live in `shortcut-defaults.ts`; this module stores only the
// user's changes, keyed by command. One custom entry per command:
//
//   * a key string replaces that command's default binding (the default key
//     stops firing while the custom key is active);
//   * `null` clears the default binding without assigning a replacement;
//   * removing the entry restores the default.
//
// Assigning a key that is already a default key of another command, or the
// custom key of another command, is rejected as `conflict`; defaults are never
// silently overwritten. A command can bind back to its own default key, which
// restores the default. Keys are limited to a single letter or Shift+letter so
// Ctrl/Alt/Meta chords stay with the desktop and the Space select state stays
// reserved.
//
// Persistence is one versioned `localStorage` entry (`yacr.concept.shortcuts`):
// `{ "version": 1, "overrides": { "LINE": "x" } }`. Corrupt, wrong-version or
// unavailable storage falls back to the defaults; a failed save never rolls
// back the in-memory change.
import {
  CONCEPT_DEFAULT_SHORTCUTS,
  defaultKeyForCommand,
} from './shortcut-defaults.ts';
import {
  isBindableConceptCommand,
  normalizeShortcutCommand,
} from './shortcut-commands.ts';
import type { RibbonItem } from '../../ribbon/ribbon-model.ts';

export const CONCEPT_SHORTCUTS_STORAGE_KEY = 'yacr.concept.shortcuts';
export const CONCEPT_SHORTCUTS_VERSION = 1;

/** User overrides keyed by canonical command token. `null` clears a default. */
export type ConceptShortcutOverrides = Readonly<Record<string, string | null>>;

/** An empty override table, shared so unchanged snapshots keep identity. */
export const EMPTY_CONCEPT_SHORTCUT_OVERRIDES: ConceptShortcutOverrides = Object.freeze({});

export type ShortcutEditError = 'unknown_command' | 'invalid_key' | 'conflict';

export type ShortcutEditResult =
  | { readonly ok: true; readonly changed: boolean; readonly persisted: boolean }
  | { readonly ok: false; readonly error: ShortcutEditError };

/** A fully validated override table, or the first edit error found. */
export type ShortcutOverrideValidation =
  | { readonly ok: true; readonly overrides: ConceptShortcutOverrides }
  | { readonly ok: false; readonly error: ShortcutEditError };

/** Structural storage slice; a real `Storage` fits and tests pass fakes. */
export interface ConceptShortcutStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}

let testStorage: ConceptShortcutStorage | null | undefined;

function defaultStorage(): ConceptShortcutStorage | null {
  if (testStorage !== undefined) return testStorage;
  try {
    return typeof localStorage === 'undefined' ? null : localStorage;
  } catch {
    return null;
  }
}

const LETTER = /^[a-zA-Z]$/;

/** Canonicalize a bindable key (`"e"`, `"Shift+Z"`), or `null` when invalid. */
export function normalizeShortcutKey(input: unknown): string | null {
  if (typeof input !== 'string') return null;
  const text = input.trim();
  if (text.length === 0) return null;
  const parts = text.split('+');
  if (parts.length === 1) {
    return LETTER.test(text) ? text.toLowerCase() : null;
  }
  if (parts.length !== 2) return null;
  if (parts[0].trim().toLowerCase() !== 'shift') return null;
  const letter = parts[1].trim();
  return LETTER.test(letter) ? `Shift+${letter.toUpperCase()}` : null;
}

/** The bindable key for a keyboard event, or `null` when it is not one. */
export function shortcutKeyFromEvent(event: {
  readonly key?: string;
  readonly shiftKey?: boolean;
  readonly ctrlKey?: boolean;
  readonly altKey?: boolean;
  readonly metaKey?: boolean;
  readonly isComposing?: boolean;
  readonly keyCode?: number;
} = {}): string | null {
  if (event.isComposing === true || event.keyCode === 229) return null;
  if (event.ctrlKey === true || event.metaKey === true || event.altKey === true) return null;
  const key = typeof event.key === 'string' ? event.key : '';
  if (!LETTER.test(key)) return null;
  return event.shiftKey === true ? `Shift+${key.toUpperCase()}` : key.toLowerCase();
}

function hasOwn(record: object, key: string): boolean {
  return Object.prototype.hasOwnProperty.call(record, key);
}

function sameOverrides(a: ConceptShortcutOverrides, b: ConceptShortcutOverrides): boolean {
  const aKeys = Object.keys(a);
  const bKeys = Object.keys(b);
  if (aKeys.length !== bKeys.length) return false;
  for (const key of aKeys) {
    if (!hasOwn(b, key) || b[key] !== a[key]) return false;
  }
  return true;
}

function freezeEntries(entries: readonly (readonly [string, string | null])[]): ConceptShortcutOverrides {
  const record: Record<string, string | null> = {};
  for (const [command, key] of entries) record[command] = key;
  return Object.freeze(record);
}

/**
 * Strictly validate and canonicalize an override table against the real
 * command vocabulary and the default key table, without touching the store.
 *
 * Every key must name a bindable concept command, every value must be a valid
 * key or `null` (only when the command has a default to clear), keys may not
 * repeat or collide with another command's default key, and two spellings of
 * the same command are rejected. A binding back to the command's own default
 * key is not an override and is dropped, mirroring `setShortcut`. Unlike the
 * lenient storage parser this reports the first problem instead of skipping
 * entries, so callers can apply the whole table atomically or keep the old one.
 */
export function validateShortcutOverrides(raw: unknown): ShortcutOverrideValidation {
  if (typeof raw !== 'object' || raw === null || Array.isArray(raw)) {
    return { ok: false, error: 'invalid_key' };
  }
  const record = raw as Record<string, unknown>;
  const entries: (readonly [string, string | null])[] = [];
  const usedKeys = new Set<string>();
  const seenCommands = new Set<string>();
  for (const rawCommand of Object.keys(record)) {
    const command = normalizeShortcutCommand(rawCommand);
    if (command === null || !isBindableConceptCommand(command)) {
      return { ok: false, error: 'unknown_command' };
    }
    if (seenCommands.has(command)) return { ok: false, error: 'conflict' };
    seenCommands.add(command);
    const value = record[rawCommand];
    if (value === null) {
      if (defaultKeyForCommand(command) === null) return { ok: false, error: 'invalid_key' };
      entries.push([command, null]);
      continue;
    }
    if (typeof value !== 'string') return { ok: false, error: 'invalid_key' };
    const key = normalizeShortcutKey(value);
    if (key === null) return { ok: false, error: 'invalid_key' };
    if (defaultKeyForCommand(command) === key) continue;
    const defaultOwner = CONCEPT_DEFAULT_SHORTCUTS[key];
    if (defaultOwner !== undefined && defaultOwner !== command) {
      return { ok: false, error: 'conflict' };
    }
    if (usedKeys.has(key)) return { ok: false, error: 'conflict' };
    usedKeys.add(key);
    entries.push([command, key]);
  }
  entries.sort((a, b) => (a[0] < b[0] ? -1 : a[0] > b[0] ? 1 : 0));
  return {
    ok: true,
    overrides: entries.length === 0 ? EMPTY_CONCEPT_SHORTCUT_OVERRIDES : freezeEntries(entries),
  };
}

function sanitizeOverrides(raw: unknown): ConceptShortcutOverrides {
  if (typeof raw !== 'object' || raw === null || Array.isArray(raw)) {
    return EMPTY_CONCEPT_SHORTCUT_OVERRIDES;
  }
  const record = raw as Record<string, unknown>;
  const entries: (readonly [string, string | null])[] = [];
  const customKeys = new Set<string>();
  for (const rawCommand of Object.keys(record).sort()) {
    const command = normalizeShortcutCommand(rawCommand);
    if (command === null || !isBindableConceptCommand(command)) continue;
    const value = record[rawCommand];
    if (value === null) {
      if (defaultKeyForCommand(command) !== null) entries.push([command, null]);
      continue;
    }
    const key = normalizeShortcutKey(value);
    if (key === null) continue;
    const defaultKey = defaultKeyForCommand(command);
    if (defaultKey === key) continue;
    const defaultOwner = CONCEPT_DEFAULT_SHORTCUTS[key];
    if (defaultOwner !== undefined && defaultOwner !== command) continue;
    if (customKeys.has(key)) continue;
    customKeys.add(key);
    entries.push([command, key]);
  }
  return entries.length === 0 ? EMPTY_CONCEPT_SHORTCUT_OVERRIDES : freezeEntries(entries);
}

/** Parse raw stored JSON; anything unreadable is the default table. */
export function parseConceptShortcutOverrides(raw: unknown): ConceptShortcutOverrides {
  if (typeof raw !== 'string' || raw.trim() === '') return EMPTY_CONCEPT_SHORTCUT_OVERRIDES;
  let data: unknown;
  try {
    data = JSON.parse(raw);
  } catch {
    return EMPTY_CONCEPT_SHORTCUT_OVERRIDES;
  }
  if (typeof data !== 'object' || data === null || Array.isArray(data)) {
    return EMPTY_CONCEPT_SHORTCUT_OVERRIDES;
  }
  const record = data as Record<string, unknown>;
  if (record.version !== CONCEPT_SHORTCUTS_VERSION) return EMPTY_CONCEPT_SHORTCUT_OVERRIDES;
  return sanitizeOverrides(record.overrides);
}

function serializeOverrides(overrides: ConceptShortcutOverrides): string {
  const sorted: Record<string, string | null> = {};
  for (const command of Object.keys(overrides).sort()) sorted[command] = overrides[command];
  return JSON.stringify({ version: CONCEPT_SHORTCUTS_VERSION, overrides: sorted });
}

/** Read the persisted overrides (never throws; missing storage = defaults). */
export function loadConceptShortcutOverrides(
  storage: ConceptShortcutStorage | null = defaultStorage(),
): ConceptShortcutOverrides {
  try {
    return parseConceptShortcutOverrides(storage?.getItem(CONCEPT_SHORTCUTS_STORAGE_KEY));
  } catch {
    return EMPTY_CONCEPT_SHORTCUT_OVERRIDES;
  }
}

/** Persist the overrides; `false` when storage refused the write. */
export function saveConceptShortcutOverrides(
  overrides: ConceptShortcutOverrides,
  storage: ConceptShortcutStorage | null = defaultStorage(),
): boolean {
  if (storage === null) return false;
  try {
    storage.setItem(CONCEPT_SHORTCUTS_STORAGE_KEY, serializeOverrides(overrides));
    return true;
  } catch {
    return false;
  }
}

let current: ConceptShortcutOverrides | null = null;
const listeners = new Set<() => void>();

/** The live override table (lazy-loaded from storage once). */
export function shortcutOverridesSnapshot(): ConceptShortcutOverrides {
  if (current === null) current = loadConceptShortcutOverrides();
  return current;
}

export function subscribeConceptShortcuts(listener: () => void): () => void {
  listeners.add(listener);
  return () => { listeners.delete(listener); };
}

function notify(): void {
  for (const listener of [...listeners]) listener();
}

function commit(next: ConceptShortcutOverrides): boolean {
  current = next;
  const persisted = saveConceptShortcutOverrides(next);
  notify();
  return persisted;
}

function changed(next: ConceptShortcutOverrides): ShortcutEditResult {
  return { ok: true, changed: true, persisted: commit(next) };
}

function unchanged(): ShortcutEditResult {
  return { ok: true, changed: false, persisted: true };
}

function withOverride(
  table: ConceptShortcutOverrides,
  command: string,
  value: string | null,
): ConceptShortcutOverrides {
  const entries: (readonly [string, string | null])[] = [];
  for (const [name, existing] of Object.entries(table)) {
    if (name !== command) entries.push([name, existing]);
  }
  entries.push([command, value]);
  return freezeEntries(entries);
}

function withoutOverride(
  table: ConceptShortcutOverrides,
  command: string,
): ConceptShortcutOverrides {
  const entries: (readonly [string, string | null])[] = [];
  for (const [name, existing] of Object.entries(table)) {
    if (name !== command) entries.push([name, existing]);
  }
  return freezeEntries(entries);
}

/**
 * Assign a command its key. Rejects unknown commands, invalid keys and keys
 * already assigned to another command (including every default key). Rebinding
 * a command to its own default key removes its custom entry.
 */
export function setShortcut(commandInput: unknown, keyInput: unknown): ShortcutEditResult {
  const command = normalizeShortcutCommand(commandInput);
  if (command === null || !isBindableConceptCommand(command)) {
    return { ok: false, error: 'unknown_command' };
  }
  const key = normalizeShortcutKey(keyInput);
  if (key === null) return { ok: false, error: 'invalid_key' };
  const table = shortcutOverridesSnapshot();
  const hasOverride = hasOwn(table, command);
  const override = hasOverride ? table[command] : undefined;
  for (const [other, value] of Object.entries(table)) {
    if (other !== command && value === key) return { ok: false, error: 'conflict' };
  }
  const defaultOwner = CONCEPT_DEFAULT_SHORTCUTS[key];
  if (defaultOwner !== undefined && defaultOwner !== command) {
    return { ok: false, error: 'conflict' };
  }
  if (defaultKeyForCommand(command) === key) {
    if (!hasOverride) return unchanged();
    return changed(withoutOverride(table, command));
  }
  if (override === key) return unchanged();
  const next = withOverride(table, command, key);
  if (sameOverrides(table, next)) return unchanged();
  return changed(next);
}

/** Alias of `setShortcut` for callers that read "add a binding". */
export const addShortcut = setShortcut;

/**
 * Clear a binding.
 *
 * With no key, remove the command's custom entry (restoring its default).
 * With a key: a custom key removes the entry and restores the default; a
 * default key with no custom entry clears that default; anything else is a
 * no-op.
 */
export function clearShortcut(commandInput: unknown, keyInput?: unknown): ShortcutEditResult {
  const command = normalizeShortcutCommand(commandInput);
  if (command === null || !isBindableConceptCommand(command)) {
    return { ok: false, error: 'unknown_command' };
  }
  const table = shortcutOverridesSnapshot();
  const hasOverride = hasOwn(table, command);
  const override = hasOverride ? table[command] : undefined;
  if (keyInput === undefined) {
    if (!hasOverride) return unchanged();
    return changed(withoutOverride(table, command));
  }
  const key = normalizeShortcutKey(keyInput);
  if (key === null) return { ok: false, error: 'invalid_key' };
  if (typeof override === 'string' && override === key) {
    return changed(withoutOverride(table, command));
  }
  if (!hasOverride && defaultKeyForCommand(command) === key) {
    return changed(withOverride(table, command, null));
  }
  return unchanged();
}

/** Restore every command's default binding. */
export function resetAllShortcuts(): ShortcutEditResult {
  const table = shortcutOverridesSnapshot();
  if (Object.keys(table).length === 0) return unchanged();
  return changed(EMPTY_CONCEPT_SHORTCUT_OVERRIDES);
}

/**
 * Replace the whole live override table after strict validation. Nothing is
 * committed unless every entry is acceptable; an invalid table returns the
 * same errors as `setShortcut` and leaves the snapshot, storage and listeners
 * untouched. A valid table commits once (one save, one notification), exactly
 * like the other edits; an equal table is a no-op.
 */
export function replaceShortcutOverrides(input: unknown): ShortcutEditResult {
  const checked = validateShortcutOverrides(input);
  if (!checked.ok) return checked;
  const table = shortcutOverridesSnapshot();
  if (sameOverrides(table, checked.overrides)) return unchanged();
  return changed(checked.overrides);
}

/** The key a command currently listens to (custom, default, or `null`). */
export function activeShortcutForCommand(commandInput: unknown): string | null {
  const command = normalizeShortcutCommand(commandInput);
  if (command === null || !isBindableConceptCommand(command)) return null;
  const table = shortcutOverridesSnapshot();
  if (hasOwn(table, command)) return table[command];
  return defaultKeyForCommand(command);
}

/**
 * Resolve a command's active key against an explicit override table, using the
 * same precedence as `activeShortcutForCommand`: a user entry (a custom key or
 * `null` for a disabled default) wins, otherwise the default table. Unknown or
 * unbound commands resolve to `null`.
 */
export function activeShortcutForCommandIn(
  overrides: ConceptShortcutOverrides,
  commandInput: unknown,
): string | null {
  const command = normalizeShortcutCommand(commandInput);
  if (command === null || !isBindableConceptCommand(command)) return null;
  if (hasOwn(overrides, command)) return overrides[command];
  return defaultKeyForCommand(command);
}

/** Display text for a canonical key: `"l"` → `"L"`, `"Shift+Z"` unchanged. */
export function shortcutKeyLabel(keyInput: unknown): string | null {
  const key = normalizeShortcutKey(keyInput);
  if (key === null) return null;
  return key.length === 1 ? key.toUpperCase() : key;
}

/**
 * The shortcut hint a menu row should draw for one item, using an override
 * table the caller already read from the live store. Only a real command token
 * resolves: an action, standard view or set-view row carries no command and
 * never invents one. A command with no default and no user entry stays
 * unlabelled, and a disabled (`null`) binding shows no suffix either.
 */
export function itemShortcutLabel(
  overrides: ConceptShortcutOverrides,
  item: RibbonItem,
): string | undefined {
  const command = 'command' in item && typeof item.command === 'string' ? item.command : null;
  if (command === null) return undefined;
  return shortcutKeyLabel(activeShortcutForCommandIn(overrides, command)) ?? undefined;
}

/** The command a canonical key resolves to (custom first, then default). */
export function shortcutCommandForKey(keyInput: unknown): string | null {
  const key = normalizeShortcutKey(keyInput);
  if (key === null) return null;
  const table = shortcutOverridesSnapshot();
  for (const [command, value] of Object.entries(table)) {
    if (value === key) return isBindableConceptCommand(command) ? command : null;
  }
  const defaultCommand = CONCEPT_DEFAULT_SHORTCUTS[key];
  if (defaultCommand === undefined) return null;
  if (hasOwn(table, defaultCommand)) return null;
  return defaultCommand;
}

/** Test hook: inject storage (or `undefined` for the global lookup). */
export function setConceptShortcutStorageForTests(
  storage: ConceptShortcutStorage | null | undefined,
): void {
  testStorage = storage;
  current = null;
}

/** Test hook: forget the cached table so the next read reloads storage. */
export function resetConceptShortcutStoreForTests(): void {
  current = null;
}
