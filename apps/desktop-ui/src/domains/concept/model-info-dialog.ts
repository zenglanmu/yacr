// Open flag and selected sidebar category for the concept profile's Model Info
// window.
//
// Plain module state with no React dependency: the status-bar entries, the
// window component and the tests all read and change the same state. A deep
// link names one of the eleven sidebar categories; with no category, or an
// unknown one, the window's current category stays selected (initially
// Animation). Opening an already open window on the same category, and closing
// an already closed one, do not notify.
import {
  DEFAULT_CONCEPT_MODEL_INFO_CATEGORY,
  resolveConceptModelInfoCategory,
} from './model-info.ts';
import type { ConceptModelInfoCategoryId } from './model-info.ts';

const LISTENERS = new Set<() => void>();
let windowOpen = false;
let activeCategory: ConceptModelInfoCategoryId = DEFAULT_CONCEPT_MODEL_INFO_CATEGORY;

function publish(nextOpen: boolean, nextCategory: ConceptModelInfoCategoryId): void {
  if (windowOpen === nextOpen && activeCategory === nextCategory) return;
  windowOpen = nextOpen;
  activeCategory = nextCategory;
  for (const listener of [...LISTENERS]) listener();
}

/** Whether the Model Info window is currently shown. */
export function conceptModelInfoDialogOpen(): boolean {
  return windowOpen;
}

/** The sidebar category the Model Info window currently shows. */
export function conceptModelInfoDialogCategory(): ConceptModelInfoCategoryId {
  return activeCategory;
}

/** Subscribe to open/close and category changes; returns the unsubscribe function. */
export function subscribeConceptModelInfoDialog(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * Open the Model Info window, optionally selecting one sidebar category.
 *
 * The category is one of the eleven sidebar ids (`geo_location` is accepted as
 * the alias of `geo-location`). With no category or an unknown one the current
 * category stays selected; reopening after a close therefore keeps the last
 * category, and an already open window on that category is a no-op.
 */
export function openConceptModelInfoDialog(category?: unknown): void {
  publish(true, resolveConceptModelInfoCategory(category) ?? activeCategory);
}

/** Select one sidebar category while the window is open; unknown tokens are ignored. */
export function selectConceptModelInfoCategory(category: unknown): void {
  if (!windowOpen) return;
  const resolved = resolveConceptModelInfoCategory(category);
  if (resolved === null) return;
  publish(true, resolved);
}

/** Close the Model Info window; already closed is a no-op and the category stays. */
export function closeConceptModelInfoDialog(): void {
  publish(false, activeCategory);
}
