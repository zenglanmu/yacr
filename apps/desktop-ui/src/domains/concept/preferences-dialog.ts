// Open flag and selected sidebar page for the concept profile's Preferences
// window.
//
// `panel-actions.ts` maps the Window > Preferences and Shortcuts action tokens
// to this module; `ConceptPreferencesDialog` subscribes and renders the window
// itself. Plain module state (no React) so a menu row and a store test can
// drive the same transition without a DOM. A deep link names one sidebar page;
// with no page, or an unknown one, an already open window keeps its current
// page and a fresh open starts at General. Opening an already open window on
// the same page, and closing an already closed one, do not notify. Closing
// returns to General so a plain open keeps its start page.

/** The sidebar page tokens the Preferences window can show, in sidebar order. */
export type ConceptPreferencesPageId =
  | 'accessibility'
  | 'applications'
  | 'compatibility'
  | 'drawing'
  | 'files'
  | 'general'
  | 'graphics'
  | 'shortcuts'
  | 'template'
  | 'workspace';

/** The same tokens as data, for validation and source-order tests. */
export const CONCEPT_PREFERENCES_PAGE_IDS: readonly ConceptPreferencesPageId[] = Object.freeze([
  'accessibility',
  'applications',
  'compatibility',
  'drawing',
  'files',
  'general',
  'graphics',
  'shortcuts',
  'template',
  'workspace',
]);

/** The page a plain open starts on. */
export const DEFAULT_CONCEPT_PREFERENCES_PAGE: ConceptPreferencesPageId = 'general';

const VALID_PAGES: ReadonlySet<string> = new Set(CONCEPT_PREFERENCES_PAGE_IDS);

/** Resolve one deep-link token to a sidebar page, or null when it is not one. */
export function resolveConceptPreferencesPageId(value: unknown): ConceptPreferencesPageId | null {
  if (typeof value !== 'string' || !VALID_PAGES.has(value)) return null;
  return value as ConceptPreferencesPageId;
}

const LISTENERS = new Set<() => void>();
let preferencesOpen = false;
let preferencesPage: ConceptPreferencesPageId = DEFAULT_CONCEPT_PREFERENCES_PAGE;

function publish(nextOpen: boolean, nextPage: ConceptPreferencesPageId): void {
  if (preferencesOpen === nextOpen && preferencesPage === nextPage) return;
  preferencesOpen = nextOpen;
  preferencesPage = nextPage;
  for (const listener of [...LISTENERS]) listener();
}

/** Whether the Preferences window is currently shown. */
export function conceptPreferencesDialogOpen(): boolean {
  return preferencesOpen;
}

/** The sidebar page the Preferences window currently shows. */
export function conceptPreferencesDialogPage(): ConceptPreferencesPageId {
  return preferencesPage;
}

/** Subscribe to open/close and page changes; returns the unsubscribe function. */
export function subscribeConceptPreferencesDialog(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Open the Preferences window, optionally selecting one sidebar page.
 *
 * A valid page selects that page, even while the window is already open. With
 * no page or an unknown token, a fresh open starts at General (the existing
 * plain-open behaviour) and an already open window keeps its current page.
 */
export function openConceptPreferencesDialog(page?: unknown): void {
  const requested = resolveConceptPreferencesPageId(page);
  const nextPage = requested ?? (preferencesOpen ? preferencesPage : DEFAULT_CONCEPT_PREFERENCES_PAGE);
  publish(true, nextPage);
}

/** Select one sidebar page while the window is open; unknown tokens are ignored. */
export function selectConceptPreferencesPage(page: unknown): void {
  if (!preferencesOpen) return;
  const resolved = resolveConceptPreferencesPageId(page);
  if (resolved === null) return;
  publish(true, resolved);
}

/** Close the Preferences window; already closed is a no-op and the page returns to General. */
export function closeConceptPreferencesDialog(): void {
  publish(false, DEFAULT_CONCEPT_PREFERENCES_PAGE);
}
