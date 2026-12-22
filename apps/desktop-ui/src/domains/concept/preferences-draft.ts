// The Preferences window's local draft and its commit/reset transitions.
//
// The window edits a copy of the real toolbar preferences; OK writes the draft
// through `setConceptToolbarLargeIcons`, while Cancel, the title-bar X and the
// backdrop discard it. Reset Workspace is an action rather than a draft edit:
// it immediately resets the real stores and returns a fresh draft synchronized
// with the reset state. Keeping these transitions here (pure imports, no React)
// lets the store tests pin the exact OK/Cancel/Reset semantics.
import {
  conceptToolbarPrefsSnapshot,
  resetConceptToolbarVisibility,
  setConceptToolbarLargeIcons,
  setConceptToolbarTooltips,
} from './toolbar-prefs.ts';
import type { ConceptToolbarPrefs } from './toolbar-prefs.ts';
import { resetConceptTrayPanels } from './tray-layout.ts';

/** The edits the Preferences window stages until OK. */
export interface ConceptPreferencesDraft {
  readonly largeToolIcons: boolean;
}

/** Read the current real preferences into a fresh draft (called on open). */
export function conceptPreferencesDraftFrom(
  snapshot: ConceptToolbarPrefs = conceptToolbarPrefsSnapshot(),
): ConceptPreferencesDraft {
  return Object.freeze({ largeToolIcons: snapshot.largeIcons });
}

/** Stage one Workspace checkbox change; an identical value keeps the draft. */
export function withConceptPreferencesLargeToolIcons(
  draft: ConceptPreferencesDraft,
  value: boolean,
): ConceptPreferencesDraft {
  if (draft.largeToolIcons === value) return draft;
  return Object.freeze({ ...draft, largeToolIcons: value });
}

/** Whether OK would change anything (`false` lets the caller skip a write). */
export function conceptPreferencesDraftDirty(
  draft: ConceptPreferencesDraft,
  snapshot: ConceptToolbarPrefs = conceptToolbarPrefsSnapshot(),
): boolean {
  return draft.largeToolIcons !== snapshot.largeIcons;
}

/** OK: write the staged preferences into the real toolbar store. */
export function applyConceptPreferencesDraft(draft: ConceptPreferencesDraft): void {
  setConceptToolbarLargeIcons(draft.largeToolIcons);
}

/**
 * Reset Workspace: run the four real resets immediately and return the draft
 * that now matches the reset store (large icons off).
 */
export function resetConceptWorkspace(): ConceptPreferencesDraft {
  resetConceptToolbarVisibility();
  setConceptToolbarLargeIcons(false);
  setConceptToolbarTooltips(true);
  resetConceptTrayPanels();
  return conceptPreferencesDraftFrom(conceptToolbarPrefsSnapshot());
}
