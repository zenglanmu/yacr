// Mechanical CommandManager custom tabs: one versioned localStorage preference.
//
// The Customize dialog creates/renames/deletes custom tabs and fills them with
// catalog commands; the mechanical band appends them to the right of the
// registered tabs. That data is chrome-local presentation state remembered
// across restarts under one versioned key `yacr.mechanical.customTabs` holding
// `{ "version": 1, "tabs": [ { "id": "custom-1", "name": "...",
//    "commands": ["LINE", "..."] } ],
//    "additions": { "mechanical.sketch": ["LINE", "..."] } }`.
// `additions` is an additive optional field: payloads written before it existed
// hydrate with no additions, and a payload carrying only `additions` is valid.
// It is not a document property, not a CAD command and never sent over IPC. No
// other storage key is read, written or removed.
//
// The module hydrates that key safely at load: absent or blocked storage
// (private mode), malformed JSON, a mismatched version, a non-object, a
// non-array `tabs`, too many tabs, a wrong field type, an invalid/generated
// id, a duplicate id, a name the pure validator refuses, a non-string command
// or too many commands all fall back to the default empty snapshot. Unknown
// extra fields are ignored and duplicate commands inside one tab are collapsed
// while hydrating. Hydration never writes back.
//
// Publication is immutable: every change publishes a new frozen snapshot, and
// the previous snapshot keeps its value. `setCustomTabs` copies its input so a
// caller cannot mutate the published state, and repeating the current state
// publishes and writes nothing. `resetCustomTabs` removes the stored entry and
// returns to the empty default. Every storage access is wrapped, so a blocked
// or full store leaves the in-memory session behaviour intact and never throws.
//
// Deliberate boundary: custom tabs live in the chrome only. There is no host
// tab model, no document serialization and no per-document custom layout. No
// DOM, IPC, command or React is referenced here; the only host surface touched
// is `localStorage`.
import {
  BUILT_IN_TAB_COMMANDS_MAX,
  CUSTOM_TAB_COMMANDS_MAX,
  CUSTOM_TABS_MAX_COUNT,
  customTabNameErrorKey,
  emptyCustomTabs,
  isCustomTabCommandToken,
  isCustomTabId,
} from './custom-tabs.ts';
import type { CustomTab, CustomTabsState } from './custom-tabs.ts';

/** The single browser-storage key for the custom-tab preference. */
export const CUSTOM_TABS_STORAGE_KEY = 'yacr.mechanical.customTabs';

/** The persisted schema version written by this module. */
export const CUSTOM_TABS_STORAGE_VERSION = 1;

/** The `Storage` surface this module needs. */
export interface CustomTabsStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

/** `undefined` = use the host storage; `null` = disabled; object = injected. */
let storageOverride: CustomTabsStorage | null | undefined;

/** Refuse absurdly large payloads instead of parsing them. */
const MAX_RAW_LENGTH = 131072;

let snapshot: CustomTabsState = emptyCustomTabs();
const LISTENERS = new Set<() => void>();

function publish(next: CustomTabsState): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/**
 * The page's `localStorage`, or `null` when it is absent or blocked.
 *
 * Reading the property itself can throw in some privacy modes, so the read is
 * inside the `try` rather than only the method calls.
 */
function activeStorage(): CustomTabsStorage | null {
  if (storageOverride !== undefined) return storageOverride;
  try {
    const storage = (globalThis as { readonly localStorage?: CustomTabsStorage }).localStorage;
    return storage ?? null;
  } catch {
    return null;
  }
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function parseCustomTab(value: unknown): CustomTab | null {
  if (!isRecord(value)) return null;
  const id = value.id;
  const name = value.name;
  const commands = value.commands;
  if (typeof id !== 'string' || !isCustomTabId(id)) return null;
  if (typeof name !== 'string' || customTabNameErrorKey(name) !== null) return null;
  if (!Array.isArray(commands) || commands.length > CUSTOM_TAB_COMMANDS_MAX) return null;
  const parsedCommands: string[] = [];
  for (const command of commands) {
    if (typeof command !== 'string' || !isCustomTabCommandToken(command)) return null;
    if (!parsedCommands.includes(command)) parsedCommands.push(command);
  }
  return Object.freeze({ id, name, commands: Object.freeze(parsedCommands) });
}

function parseBuiltInAdditions(
  value: unknown,
): Readonly<Record<string, readonly string[]>> | null {
  if (value === undefined) return Object.freeze({});
  if (!isRecord(value)) return null;
  const result: Record<string, readonly string[]> = {};
  for (const tabId of Object.keys(value)) {
    if (typeof tabId !== 'string' || tabId.length === 0 || isCustomTabId(tabId)) return null;
    const commands = value[tabId];
    if (!Array.isArray(commands) || commands.length > BUILT_IN_TAB_COMMANDS_MAX) return null;
    const parsed: string[] = [];
    for (const command of commands) {
      if (typeof command !== 'string' || !isCustomTabCommandToken(command)) return null;
      if (!parsed.includes(command)) parsed.push(command);
    }
    if (parsed.length > 0) result[tabId] = Object.freeze(parsed);
  }
  return Object.freeze(result);
}

/**
 * Parse a raw stored payload into a real custom-tab state.
 *
 * Returns `null` when the payload is absent, unreadable, another version, of
 * the wrong shape, carries a wrong field type, an invalid or duplicate tab id,
 * an invalid name or too many tabs/commands (the store then keeps the empty
 * default). Extra unknown fields are ignored. Hydration never writes back.
 */
export function parseCustomTabsStorage(raw: unknown): CustomTabsState | null {
  if (typeof raw !== 'string' || raw.length === 0 || raw.length > MAX_RAW_LENGTH) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return null;
  }
  if (!isRecord(parsed)) return null;
  if (parsed.version !== CUSTOM_TABS_STORAGE_VERSION) return null;
  const tabs = parsed.tabs;
  if (!Array.isArray(tabs) || tabs.length > CUSTOM_TABS_MAX_COUNT) return null;
  const result: CustomTab[] = [];
  const ids = new Set<string>();
  for (const value of tabs) {
    const tab = parseCustomTab(value);
    if (tab === null || ids.has(tab.id)) return null;
    ids.add(tab.id);
    result.push(tab);
  }
  const additions = parseBuiltInAdditions(parsed.additions);
  if (additions === null) return null;
  return Object.freeze({ tabs: Object.freeze(result), additions });
}

function readPersisted(storage: CustomTabsStorage | null): CustomTabsState | null {
  if (storage === null) return null;
  try {
    return parseCustomTabsStorage(storage.getItem(CUSTOM_TABS_STORAGE_KEY));
  } catch {
    return null;
  }
}

function serializeCustomTabs(state: CustomTabsState): string {
  const additions: Record<string, string[]> = {};
  for (const tabId of Object.keys(state.additions ?? {})) {
    const commands = state.additions[tabId];
    if (!Array.isArray(commands) || commands.length === 0) continue;
    additions[tabId] = [...commands];
  }
  return JSON.stringify({
    version: CUSTOM_TABS_STORAGE_VERSION,
    tabs: state.tabs.map(tab => ({ id: tab.id, name: tab.name, commands: [...tab.commands] })),
    additions,
  });
}

function persistCustomTabs(state: CustomTabsState): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.setItem(CUSTOM_TABS_STORAGE_KEY, serializeCustomTabs(state));
  } catch {
    // Blocked or full storage: the in-memory session behaviour still applies.
  }
}

function clearPersistedCustomTabs(): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.removeItem(CUSTOM_TABS_STORAGE_KEY);
  } catch {
    // Same as persist: a blocked store is not an error the user must see.
  }
}

function copyState(state: CustomTabsState): CustomTabsState {
  const additions: Record<string, readonly string[]> = {};
  for (const tabId of Object.keys(state.additions ?? {})) {
    const commands = state.additions[tabId];
    if (!Array.isArray(commands) || commands.length === 0) continue;
    additions[tabId] = Object.freeze([...commands]);
  }
  return Object.freeze({
    tabs: Object.freeze(state.tabs.map(tab => Object.freeze({
      id: tab.id,
      name: tab.name,
      commands: Object.freeze([...tab.commands]),
    }))),
    additions: Object.freeze(additions),
  });
}

function sameState(a: CustomTabsState, b: CustomTabsState): boolean {
  if (a === b) return true;
  if (a.tabs.length !== b.tabs.length) return false;
  const tabsEqual = a.tabs.every((tab, index) => {
    const other = b.tabs[index];
    return tab.id === other.id
      && tab.name === other.name
      && tab.commands.length === other.commands.length
      && tab.commands.every((command, at) => command === other.commands[at]);
  });
  if (!tabsEqual) return false;
  const aAdditions = a.additions ?? {};
  const bAdditions = b.additions ?? {};
  const aKeys = Object.keys(aAdditions);
  const bKeys = Object.keys(bAdditions);
  if (aKeys.length !== bKeys.length) return false;
  return aKeys.every(tabId => {
    const left = aAdditions[tabId];
    const right = bAdditions[tabId];
    if (!Array.isArray(left) || !Array.isArray(right)) return false;
    return left.length === right.length
      && left.every((command, index) => command === right[index]);
  });
}

/** The current custom-tab state (referentially stable until something changes). */
export function customTabsSnapshot(): CustomTabsState {
  return snapshot;
}

/** Subscribe to custom-tab changes; returns the unsubscribe function. */
export function subscribeCustomTabs(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Replace the whole custom-tab state.
 *
 * The input is copied and frozen, so the store owns its state; the previous
 * snapshot keeps what it published. The caller builds a valid state through
 * the pure helpers in `custom-tabs.ts`. Repeating the current state publishes
 * nothing and writes nothing.
 */
export function setCustomTabs(next: CustomTabsState): void {
  if (!next || !Array.isArray(next.tabs)) return;
  const frozen = copyState(next);
  if (sameState(frozen, snapshot)) return;
  persistCustomTabs(frozen);
  publish(frozen);
}

/**
 * Load the persisted custom tabs into the published snapshot.
 *
 * Called once at module load; exported as the test seam for simulating a
 * restart with a stored preference. Absent, unreadable or invalid values fall
 * back to the empty default without writing or removing storage. Hydration
 * publishes only when the state actually changes.
 */
export function hydrateCustomTabs(): void {
  const persisted = readPersisted(activeStorage());
  const next = persisted ?? emptyCustomTabs();
  if (sameState(next, snapshot)) return;
  publish(next);
}

/**
 * Restore the empty default and remove the stored entry. Clearing happens even
 * when the session is already empty (stale entries are removed); listeners are
 * notified only when the state changed, and the empty default is never written
 * back.
 */
export function resetCustomTabs(): void {
  clearPersistedCustomTabs();
  const changed = snapshot.tabs.length > 0 || Object.keys(snapshot.additions ?? {}).length > 0;
  snapshot = emptyCustomTabs();
  if (!changed) return;
  for (const listener of [...LISTENERS]) listener();
}

/**
 * Test hook: point the store at an injected storage and forget the cached
 * snapshot. `undefined` returns to the page's own storage; `null` disables
 * persistence for the session.
 */
export function setCustomTabsStorageForTests(
  storage: CustomTabsStorage | null | undefined,
): void {
  storageOverride = storage;
  snapshot = emptyCustomTabs();
  hydrateCustomTabs();
}

/** Test hook: re-read the active storage as a fresh launch would. */
export function reloadCustomTabsForTests(): void {
  snapshot = emptyCustomTabs();
  hydrateCustomTabs();
}

hydrateCustomTabs();
