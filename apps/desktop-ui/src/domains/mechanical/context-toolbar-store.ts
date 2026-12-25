// Mechanical context toolbar preferences: one versioned localStorage entry.
//
// The mechanical context toolbars (the selection toolbar beside the
// breadcrumbs and the selected FeatureManager row's floating toolbar) honor
// five real preferences: the reference's `Show on selection` option decides
// whether those toolbars are shown while an object/feature is selected,
// `Show quick configurations` decides whether the selection toolbar shows its
// Quick Configurations control (and menu), `Show in shortcut menu` decides
// whether the same selection toolbar appears at the top of the CAD shortcut
// menu, `Show quick mates` decides whether the selection toolbar shows its
// Quick Mates control (and menu), and
// `Show flip alignment and lock rotation after quick mates` decides whether
// the Quick Mates control shows the Flip Alignment and Lock Rotation follow-up
// buttons after a quick mate is dispatched. The CommandManager Customize dialog
// reads and writes all five through its `Context Toolbar` section.
//
// This is presentation state only: not a document property, not a command and
// never sent over IPC. It is remembered in one versioned `localStorage` entry
// (`yacr.mechanical.contextToolbar`, JSON
// `{version:1,showOnSelection:boolean,showQuickConfigurations:boolean,
// showInShortcutMenu:boolean,showQuickMates:boolean,
// showFlipAlignmentLockRotation:boolean}`) so a
// restart restores all five choices, mirroring the other mechanical preferences
// (Task Pane pin, DisplayManager page, ...). No other key or browser storage
// is touched.
//
// The module hydrates that key safely at load: absent or blocked storage, bad
// JSON, another version, a non-object payload, a missing/unknown-typed field
// all fall back to the defaults (`true`/`true`/`true`/`true`/`true`) without
// writing or removing storage; unknown extra fields are ignored. A v1 payload
// written before `showInShortcutMenu`, `showQuickMates` or
// `showFlipAlignmentLockRotation` existed is accepted and each missing field
// defaults to `true` (backward compatible); a present but non-boolean value or
// any other missing/bad field rejects the whole payload.
// A real change writes the single versioned entry for all five current values;
// a repeated or invalid value is a no-op that writes nothing.
// `resetContextToolbar` restores all five defaults and removes the key even
// when the in-memory state is
// already at the defaults (a stale entry is cleaned), notifying subscribers
// only on a real change. Every storage access (the property read, getItem,
// setItem and removeItem) is wrapped, so a blocked or full store leaves the
// in-memory behaviour intact.
//
// Publication is immutable: every change publishes a new frozen snapshot, and
// the default snapshot is frozen too. No storage-DOM-IPC-command-React binding
// is referenced beyond `globalThis.localStorage`; the module owns no React
// hook and no window/document reference.

/** The single storage key owned by the context toolbar preferences. */
export const CONTEXT_TOOLBAR_STORAGE_KEY = 'yacr.mechanical.contextToolbar';

/** Bump when the stored shape changes; other versions fall back to the defaults. */
export const CONTEXT_TOOLBAR_STORAGE_VERSION = 1;

/** Refuse absurdly large payloads instead of parsing them. */
const MAX_RAW_LENGTH = 4096;

/** A storage slice (a real `Storage` fits; tests inject fakes). */
export interface ContextToolbarStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

/** `undefined` = use the host storage; `null` = disabled; object = injected. */
let storageOverride: ContextToolbarStorage | null | undefined;

/** The published context toolbar preferences. */
export interface ContextToolbarSnapshot {
  /** Whether both mechanical context toolbars are shown on selection (default true). */
  readonly showOnSelection: boolean;
  /** Whether the selection toolbar shows the Quick Configurations control (default true). */
  readonly showQuickConfigurations: boolean;
  /** Whether the selection toolbar is shown at the top of the CAD shortcut menu (default true). */
  readonly showInShortcutMenu: boolean;
  /** Whether the selection toolbar shows the Quick Mates control (default true). */
  readonly showQuickMates: boolean;
  /** Whether the Quick Mates control shows its Flip Alignment and Lock Rotation follow-ups after a quick mate (default true). */
  readonly showFlipAlignmentLockRotation: boolean;
}

const DEFAULT_SNAPSHOT: ContextToolbarSnapshot = Object.freeze({
  showOnSelection: true,
  showQuickConfigurations: true,
  showInShortcutMenu: true,
  showQuickMates: true,
  showFlipAlignmentLockRotation: true,
});

let snapshot: ContextToolbarSnapshot = DEFAULT_SNAPSHOT;
const LISTENERS = new Set<() => void>();

/** The page's `localStorage`, or `null` when it is absent or blocked. */
function activeStorage(): ContextToolbarStorage | null {
  if (storageOverride !== undefined) return storageOverride;
  try {
    const holder = globalThis as unknown as {
      readonly [name: string]: ContextToolbarStorage | undefined;
    };
    const storage = holder.localStorage;
    return storage ?? null;
  } catch {
    // Private modes may throw on property access: no persisted state.
    return null;
  }
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/**
 * Parse a raw stored payload into a real preference snapshot.
 *
 * Returns `null` when the payload is absent, unreadable, another version, not
 * an object, or a required preference is missing or not a boolean (the store
 * then keeps the defaults and never writes back). `showInShortcutMenu`,
 * `showQuickMates` and `showFlipAlignmentLockRotation` are the
 * backward-compatible extensions: a v1 payload from before one existed defaults
 * the missing field to `true`, while a present non-boolean value rejects the
 * whole payload. Unknown extra fields are ignored.
 */
export function parseContextToolbarStorage(raw: unknown): ContextToolbarSnapshot | null {
  if (typeof raw !== 'string' || raw.length === 0 || raw.length > MAX_RAW_LENGTH) return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return null;
  }
  if (!isRecord(parsed)) return null;
  if (parsed.version !== CONTEXT_TOOLBAR_STORAGE_VERSION) return null;
  const showOnSelection = parsed.showOnSelection;
  const showQuickConfigurations = parsed.showQuickConfigurations;
  if (typeof showOnSelection !== 'boolean' || typeof showQuickConfigurations !== 'boolean') return null;
  const showInShortcutMenu = parsed.showInShortcutMenu === undefined ? true : parsed.showInShortcutMenu;
  if (typeof showInShortcutMenu !== 'boolean') return null;
  const showQuickMates = parsed.showQuickMates === undefined ? true : parsed.showQuickMates;
  if (typeof showQuickMates !== 'boolean') return null;
  const showFlipAlignmentLockRotation = parsed.showFlipAlignmentLockRotation === undefined
    ? true
    : parsed.showFlipAlignmentLockRotation;
  if (typeof showFlipAlignmentLockRotation !== 'boolean') return null;
  return Object.freeze({
    showOnSelection,
    showQuickConfigurations,
    showInShortcutMenu,
    showQuickMates,
    showFlipAlignmentLockRotation,
  });
}

function readStored(storage: ContextToolbarStorage | null): ContextToolbarSnapshot | null {
  if (storage === null) return null;
  try {
    return parseContextToolbarStorage(storage.getItem(CONTEXT_TOOLBAR_STORAGE_KEY));
  } catch {
    return null;
  }
}

/** Serialize only the version and the five real preferences. */
function serialize(state: ContextToolbarSnapshot): string {
  return JSON.stringify({
    version: CONTEXT_TOOLBAR_STORAGE_VERSION,
    showOnSelection: state.showOnSelection,
    showQuickConfigurations: state.showQuickConfigurations,
    showInShortcutMenu: state.showInShortcutMenu,
    showQuickMates: state.showQuickMates,
    showFlipAlignmentLockRotation: state.showFlipAlignmentLockRotation,
  });
}

function persist(state: ContextToolbarSnapshot): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.setItem(CONTEXT_TOOLBAR_STORAGE_KEY, serialize(state));
  } catch {
    // Quota/private mode: keep the in-memory state, skip persistence.
  }
}

function clearPersisted(): void {
  const storage = activeStorage();
  if (storage === null) return;
  try {
    storage.removeItem(CONTEXT_TOOLBAR_STORAGE_KEY);
  } catch {
    // A refused clear leaves the entry; the session keeps its default state.
  }
}

/**
 * Load the persisted preferences into the published snapshot.
 *
 * Called once at module load; exported as the test seam for simulating a
 * restart with a stored preference. An absent or invalid value falls back to
 * the defaults without writing or removing storage. Notification happens only
 * when the in-memory state really changes.
 */
export function hydrateContextToolbar(): void {
  const stored = readStored(activeStorage());
  const next = stored === null ? DEFAULT_SNAPSHOT : stored;
  if (
    next.showOnSelection === snapshot.showOnSelection
    && next.showQuickConfigurations === snapshot.showQuickConfigurations
    && next.showInShortcutMenu === snapshot.showInShortcutMenu
    && next.showQuickMates === snapshot.showQuickMates
    && next.showFlipAlignmentLockRotation === snapshot.showFlipAlignmentLockRotation
  ) return;
  publish(next);
}

function publish(next: ContextToolbarSnapshot): void {
  snapshot = Object.freeze(next);
  for (const listener of [...LISTENERS]) listener();
}

/** The current preference state (referentially stable until something changes). */
export function contextToolbarSnapshot(): ContextToolbarSnapshot {
  return snapshot;
}

/** Subscribe to preference changes; returns the unsubscribe function. */
export function subscribeContextToolbar(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Show or hide the mechanical context toolbars on selection.
 *
 * The Customize dialog's `Show context toolbar on selection` checkbox sets the
 * state from its checked value. Repeating the current state or passing a
 * non-boolean value is a no-op that publishes and writes nothing. A real change
 * writes all current preferences under the single versioned key, preserving the
 * Quick Configurations, shortcut-menu and Quick Mates preferences. A hidden
 * context toolbar leaves the breadcrumbs trail, the FeatureManager tree
 * selection, its right-click menu and the More menu untouched. A blocked or
 * full storage keeps the in-memory change.
 */
export function setShowOnSelection(showOnSelection: boolean): void {
  if (typeof showOnSelection !== 'boolean') return;
  if (snapshot.showOnSelection === showOnSelection) return;
  const next: ContextToolbarSnapshot = { ...snapshot, showOnSelection };
  persist(next);
  publish(next);
}

/**
 * Show or hide the selection toolbar's Quick Configurations control.
 *
 * The Customize dialog's `Show quick configurations` checkbox sets the state
 * from its checked value. Repeating the current state or passing a non-boolean
 * value is a no-op that publishes and writes nothing. A real change writes all
 * current preferences under the single versioned key, preserving the
 * `Show on selection`, shortcut-menu and Quick Mates preferences. A hidden
 * control keeps the rest of the selection toolbar intact. A blocked or full
 * storage keeps the in-memory change.
 */
export function setShowQuickConfigurations(showQuickConfigurations: boolean): void {
  if (typeof showQuickConfigurations !== 'boolean') return;
  if (snapshot.showQuickConfigurations === showQuickConfigurations) return;
  const next: ContextToolbarSnapshot = { ...snapshot, showQuickConfigurations };
  persist(next);
  publish(next);
}

/**
 * Show or hide the selection context toolbar in the CAD shortcut menu.
 *
 * The Customize dialog's `Show in shortcut menu` checkbox sets the state from
 * its checked value. Repeating the current state or passing a non-boolean value
 * is a no-op that publishes and writes nothing. A real change writes all five
 * current preferences under the single versioned key, preserving the other
 * four.
 * Hiding it leaves the selection toolbar beside the breadcrumbs, the
 * FeatureManager floating toolbar, the shortcut menu's own items and the
 * breadcrumbs trail untouched. A blocked or full storage keeps the in-memory
 * change.
 */
export function setShowInShortcutMenu(showInShortcutMenu: boolean): void {
  if (typeof showInShortcutMenu !== 'boolean') return;
  if (snapshot.showInShortcutMenu === showInShortcutMenu) return;
  const next: ContextToolbarSnapshot = { ...snapshot, showInShortcutMenu };
  persist(next);
  publish(next);
}

/**
 * Show or hide the selection toolbar's Quick Mates control.
 *
 * The Customize dialog's `Show quick mates` checkbox sets the state from its
 * checked value. Repeating the current state or passing a non-boolean value is
 * a no-op that publishes and writes nothing. A real change writes all five
 * current preferences under the single versioned key, preserving the other
 * four. Hiding it leaves the rest of the selection toolbar intact. A blocked
 * or full storage keeps the in-memory change.
 */
export function setShowQuickMates(showQuickMates: boolean): void {
  if (typeof showQuickMates !== 'boolean') return;
  if (snapshot.showQuickMates === showQuickMates) return;
  const next: ContextToolbarSnapshot = { ...snapshot, showQuickMates };
  persist(next);
  publish(next);
}

/**
 * Show or hide the Quick Mates control's Flip Alignment and Lock Rotation
 * follow-up buttons after a quick mate.
 *
 * The Customize dialog's `Show flip alignment and lock rotation after quick
 * mates` checkbox sets the state from its checked value. Repeating the current
 * state or passing a non-boolean value is a no-op that publishes and writes
 * nothing. A real change writes all five current preferences under the single
 * versioned key, preserving the other four. Hiding the follow-ups leaves the
 * Quick Mates control, its menu and the rest of the selection toolbar intact.
 * A blocked or full storage keeps the in-memory change.
 */
export function setShowFlipAlignmentLockRotation(showFlipAlignmentLockRotation: boolean): void {
  if (typeof showFlipAlignmentLockRotation !== 'boolean') return;
  if (snapshot.showFlipAlignmentLockRotation === showFlipAlignmentLockRotation) return;
  const next: ContextToolbarSnapshot = { ...snapshot, showFlipAlignmentLockRotation };
  persist(next);
  publish(next);
}

/**
 * Restore all five defaults (`true`) and remove the stored entry.
 *
 * Cleaning happens even when the in-memory state is already at the defaults
 * (stale entries are removed); listeners are notified only when a preference
 * actually changed. The Customize dialog's Reset to Defaults calls this.
 */
export function resetContextToolbar(): void {
  clearPersisted();
  if (
    snapshot.showOnSelection === DEFAULT_SNAPSHOT.showOnSelection
    && snapshot.showQuickConfigurations === DEFAULT_SNAPSHOT.showQuickConfigurations
    && snapshot.showInShortcutMenu === DEFAULT_SNAPSHOT.showInShortcutMenu
    && snapshot.showQuickMates === DEFAULT_SNAPSHOT.showQuickMates
    && snapshot.showFlipAlignmentLockRotation === DEFAULT_SNAPSHOT.showFlipAlignmentLockRotation
  ) return;
  snapshot = DEFAULT_SNAPSHOT;
  for (const listener of [...LISTENERS]) listener();
}

/**
 * Test hook: point the store at an injected storage and forget the cached
 * snapshot. `undefined` returns to the page's own storage; `null` disables
 * persistence for the session.
 */
export function setContextToolbarStorageForTests(
  storage: ContextToolbarStorage | null | undefined,
): void {
  storageOverride = storage;
  snapshot = DEFAULT_SNAPSHOT;
  hydrateContextToolbar();
}

/** Test hook: re-read the active storage as a fresh launch would. */
export function reloadContextToolbarForTests(): void {
  snapshot = DEFAULT_SNAPSHOT;
  hydrateContextToolbar();
}

hydrateContextToolbar();
