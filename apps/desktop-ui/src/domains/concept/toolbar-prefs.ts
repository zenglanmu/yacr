// Toolbar visibility and display preferences for the concept profile.
//
// Pure chrome-local state: the document is never touched and the host has no
// part in it. The state is persisted in one versioned `localStorage` entry;
// a blocked store or a corrupt value falls back to defaults and the session
// keeps working in memory. Components subscribe through
// `subscribeConceptToolbarPrefs`; the Toolbars window is one writer and the
// tool column surfaces read the same snapshot.
import {
  CONCEPT_TOOLBAR_PREFS_STORAGE_KEY,
  defaultConceptToolbarStorage,
  parseConceptToolbarEnvelope,
  readConceptToolbarEnvelope,
  serializeConceptToolbarEnvelope,
  writeConceptToolbarEnvelope,
} from './concept-toolbar-storage.ts';
import type { ConceptToolbarStorage } from './concept-toolbar-storage.ts';

export type ConceptToolbarId =
  | 'gettingStarted'
  | 'largeToolSet'
  | 'concept.drawing'
  | 'concept.edit'
  | 'concept.construction'
  | 'concept.camera'
  | 'concept.views'
  | 'concept.solid'
  | 'concept.standard';

export interface ConceptToolbarPrefs {
  readonly hidden: readonly ConceptToolbarId[];
  readonly largeIcons: boolean;
  readonly tooltips: boolean;
}

export interface ConceptToolbarChoice {
  readonly id: ConceptToolbarId;
  readonly labelKey: string;
}

// The list order follows the desktop Toolbars window: the group names in
// alphabetical order, with the two fixed tool sets at their documented places.
const CHOICE_ORDER: readonly ConceptToolbarId[] = Object.freeze([
  'concept.camera',
  'concept.construction',
  'concept.drawing',
  'concept.edit',
  'gettingStarted',
  'largeToolSet',
  'concept.solid',
  'concept.standard',
  'concept.views',
]);

const CHOICE_LABELS: Readonly<Record<ConceptToolbarId, string>> = Object.freeze({
  gettingStarted: 'concept.toolbar.getting_started',
  largeToolSet: 'concept.toolbars.large_tool_set',
  'concept.drawing': 'concept.toolbar.drawing',
  'concept.edit': 'concept.toolbar.edit',
  'concept.construction': 'concept.toolbar.construction',
  'concept.camera': 'concept.toolbar.camera',
  'concept.views': 'concept.toolbar.views',
  'concept.solid': 'concept.toolbar.solid',
  'concept.standard': 'concept.toolbar.standard',
});

/** The rows the Toolbars window lists; every row toggles one real surface. */
export const CONCEPT_TOOLBAR_CHOICES: readonly ConceptToolbarChoice[] = Object.freeze(
  CHOICE_ORDER.map(id => Object.freeze({ id, labelKey: CHOICE_LABELS[id] })),
);

const DEFAULT_PREFS: ConceptToolbarPrefs = Object.freeze({
  hidden: Object.freeze([]),
  largeIcons: false,
  tooltips: true,
});

/** The default preferences object; returned for absent or unusable stored data. */
export function defaultConceptToolbarPrefs(): ConceptToolbarPrefs {
  return DEFAULT_PREFS;
}

function normalizedHidden(value: unknown): readonly ConceptToolbarId[] {
  if (!Array.isArray(value)) return Object.freeze([]);
  const hidden = new Set<ConceptToolbarId>();
  for (const entry of value) {
    if (typeof entry === 'string' && isChoice(entry)) hidden.add(entry);
  }
  if (hidden.size === 0) return Object.freeze([]);
  return Object.freeze(CHOICE_ORDER.filter(id => hidden.has(id)));
}

/**
 * Coerce any stored or partial value into the preference shape.
 *
 * Each field falls back independently, so a bad boolean never discards the
 * visibility list and a stale id never hides a real toolbar. Unknown ids are
 * dropped and the list returns to the canonical toolbar order.
 */
export function normalizeConceptToolbarPrefs(value: unknown): ConceptToolbarPrefs {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) return DEFAULT_PREFS;
  const record = value as Record<string, unknown>;
  const hidden = normalizedHidden(record.hidden);
  const largeIcons = typeof record.largeIcons === 'boolean'
    ? record.largeIcons
    : DEFAULT_PREFS.largeIcons;
  const tooltips = typeof record.tooltips === 'boolean'
    ? record.tooltips
    : DEFAULT_PREFS.tooltips;
  if (hidden.length === 0
    && largeIcons === DEFAULT_PREFS.largeIcons
    && tooltips === DEFAULT_PREFS.tooltips) {
    return DEFAULT_PREFS;
  }
  return Object.freeze({ hidden, largeIcons, tooltips });
}

/** Parse a raw stored string (versioned envelope) into validated preferences. */
export function parseConceptToolbarPrefs(raw: unknown): ConceptToolbarPrefs {
  return normalizeConceptToolbarPrefs(parseConceptToolbarEnvelope(raw));
}

/** Serialize validated preferences in the versioned envelope. */
export function serializeConceptToolbarPrefs(preferences: ConceptToolbarPrefs): string {
  return serializeConceptToolbarEnvelope(normalizeConceptToolbarPrefs(preferences));
}

/** Read validated preferences; absent, corrupt or blocked storage yields defaults. */
export function loadConceptToolbarPrefs(
  storage: ConceptToolbarStorage | null = defaultConceptToolbarStorage(),
): ConceptToolbarPrefs {
  try {
    if (storage === null) return DEFAULT_PREFS;
    return normalizeConceptToolbarPrefs(
      readConceptToolbarEnvelope(storage, CONCEPT_TOOLBAR_PREFS_STORAGE_KEY),
    );
  } catch {
    return DEFAULT_PREFS;
  }
}

/** Persist validated preferences. `false` when storage is absent or refused the write. */
export function saveConceptToolbarPrefs(
  preferences: ConceptToolbarPrefs,
  storage: ConceptToolbarStorage | null = defaultConceptToolbarStorage(),
): boolean {
  return writeConceptToolbarEnvelope(
    storage,
    CONCEPT_TOOLBAR_PREFS_STORAGE_KEY,
    normalizeConceptToolbarPrefs(preferences),
  );
}

let prefs: ConceptToolbarPrefs = DEFAULT_PREFS;
let loaded = false;
let storageOverride: ConceptToolbarStorage | null | undefined;
const LISTENERS = new Set<() => void>();

function activeStorage(): ConceptToolbarStorage | null {
  return storageOverride === undefined ? defaultConceptToolbarStorage() : storageOverride;
}

function ensureLoaded(): void {
  if (loaded) return;
  loaded = true;
  prefs = loadConceptToolbarPrefs(activeStorage());
}

function publish(next: ConceptToolbarPrefs): void {
  prefs = next;
  saveConceptToolbarPrefs(prefs, activeStorage());
  for (const listener of [...LISTENERS]) listener();
}

function isChoice(id: string): id is ConceptToolbarId {
  return CHOICE_ORDER.includes(id as ConceptToolbarId);
}

/** The current preferences. The returned object stays the same until a change. */
export function conceptToolbarPrefsSnapshot(): ConceptToolbarPrefs {
  ensureLoaded();
  return prefs;
}

/** Subscribe to preference changes; returns the unsubscribe function. */
export function subscribeConceptToolbarPrefs(listener: () => void): () => void {
  ensureLoaded();
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/** Whether the identified toolbar is currently shown. */
export function conceptToolbarVisible(id: ConceptToolbarId): boolean {
  ensureLoaded();
  return !prefs.hidden.includes(id);
}

/** Show or hide one toolbar. Unknown ids and no-op writes do not notify. */
export function setConceptToolbarVisible(id: ConceptToolbarId, visible: boolean): void {
  ensureLoaded();
  if (!isChoice(id)) return;
  const hidden = new Set(prefs.hidden);
  if (visible) {
    if (!hidden.delete(id)) return;
  } else {
    if (hidden.has(id)) return;
    hidden.add(id);
  }
  const ordered = CHOICE_ORDER.filter(choice => hidden.has(choice));
  publish(Object.freeze({ ...prefs, hidden: Object.freeze(ordered) }));
}

/** Restore every toolbar to its default visible state. */
export function resetConceptToolbarVisibility(): void {
  ensureLoaded();
  if (prefs.hidden.length === 0) return;
  publish(Object.freeze({ ...prefs, hidden: Object.freeze([]) }));
}

/** Use large toolbar icons (`true`) or the default small icons (`false`). */
export function setConceptToolbarLargeIcons(value: boolean): void {
  ensureLoaded();
  if (prefs.largeIcons === value) return;
  publish(Object.freeze({ ...prefs, largeIcons: value }));
}

/** Show tooltips on toolbar buttons (`true`, default) or hide them (`false`). */
export function setConceptToolbarTooltips(value: boolean): void {
  ensureLoaded();
  if (prefs.tooltips === value) return;
  publish(Object.freeze({ ...prefs, tooltips: value }));
}

/**
 * Test hook: point the store at an injected storage and forget the cached
 * snapshot. `undefined` returns to the page's own storage; `null` disables
 * persistence for the session.
 */
export function setConceptToolbarPrefsStorageForTests(
  storage: ConceptToolbarStorage | null | undefined,
): void {
  storageOverride = storage;
  loaded = false;
  prefs = DEFAULT_PREFS;
}

/** Test hook: re-read the active storage as a fresh launch would (no notification). */
export function reloadConceptToolbarPrefsForTests(): void {
  loaded = false;
  prefs = DEFAULT_PREFS;
  ensureLoaded();
}
