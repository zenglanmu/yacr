// Toolbar visibility and display preferences for the concept profile.
//
// Pure chrome-local state: the document is never touched and the host has no
// part in it. Components subscribe through `subscribeConceptToolbarPrefs`;
// the Toolbars window is one writer and the tool column surfaces read the
// same snapshot.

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

let prefs: ConceptToolbarPrefs = DEFAULT_PREFS;
const LISTENERS = new Set<() => void>();

function publish(next: ConceptToolbarPrefs): void {
  prefs = next;
  for (const listener of [...LISTENERS]) listener();
}

function isChoice(id: string): id is ConceptToolbarId {
  return CHOICE_ORDER.includes(id as ConceptToolbarId);
}

/** The current preferences. The returned object stays the same until a change. */
export function conceptToolbarPrefsSnapshot(): ConceptToolbarPrefs {
  return prefs;
}

/** Subscribe to preference changes; returns the unsubscribe function. */
export function subscribeConceptToolbarPrefs(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/** Whether the identified toolbar is currently shown. */
export function conceptToolbarVisible(id: ConceptToolbarId): boolean {
  return !prefs.hidden.includes(id);
}

/** Show or hide one toolbar. Unknown ids and no-op writes do not notify. */
export function setConceptToolbarVisible(id: ConceptToolbarId, visible: boolean): void {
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
  if (prefs.hidden.length === 0) return;
  publish(Object.freeze({ ...prefs, hidden: Object.freeze([]) }));
}

/** Use large toolbar icons (`true`) or the default small icons (`false`). */
export function setConceptToolbarLargeIcons(value: boolean): void {
  if (prefs.largeIcons === value) return;
  publish(Object.freeze({ ...prefs, largeIcons: value }));
}

/** Show tooltips on toolbar buttons (`true`, default) or hide them (`false`). */
export function setConceptToolbarTooltips(value: boolean): void {
  if (prefs.tooltips === value) return;
  publish(Object.freeze({ ...prefs, tooltips: value }));
}
