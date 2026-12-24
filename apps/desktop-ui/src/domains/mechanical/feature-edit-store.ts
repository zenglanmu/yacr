// The in-progress feature edit for the mechanical PropertyManager.
//
// A design-tree double click (or the row's "Edit feature" menu item) starts an
// edit: the store holds the document the row belongs to, the feature's real
// evaluation order, its current distance and the displayed operation label, and
// asks the manager strip to show the PropertyManager. The component submits
// through the existing `FEATUREEDIT` builder and `cad_command` funnel; this
// module never imports the host, never writes storage and never claims a write
// succeeded. The host's refusal is stored verbatim and the edit stays live so
// the user can correct the input.
//
// The edit is document-scoped. When the open document changes, a pending edit
// for a different document is discarded instead of being carried across — the
// panel calls `discardFeatureEditForDocument` on every document change and also
// treats a mismatched edit as absent while rendering.
import { setMechanicalManager } from './manager-store.ts';

/** One live feature edit. */
export interface FeatureEdit {
  /** The document label the edited row belongs to. */
  readonly document: string;
  /** The real evaluation order, as the editable field text. */
  readonly order: string;
  /** The real distance, as the editable field text (`''` when the row has none). */
  readonly value: string;
  /** The displayed operation label for the feature title. */
  readonly label: string;
  /** The last real refusal, or `''` when the edit is clean. */
  readonly error: string;
  /** Whether a `FEATUREEDIT` submit is in flight. */
  readonly busy: boolean;
}

/** The observable store value. */
export interface FeatureEditSnapshot {
  readonly edit: FeatureEdit | null;
}

/** What a tree row hands to `beginFeatureEdit`. */
export interface BeginFeatureEdit {
  readonly document: string;
  readonly order: number;
  readonly value: number | null;
  readonly label: string;
}

const EMPTY: FeatureEditSnapshot = Object.freeze({ edit: null });

let snapshot: FeatureEditSnapshot = EMPTY;
const LISTENERS = new Set<() => void>();

function publish(next: FeatureEdit): void {
  snapshot = Object.freeze({ edit: Object.freeze(next) });
  for (const listener of [...LISTENERS]) listener();
}

function update(next: FeatureEditSnapshot): void {
  snapshot = next;
  for (const listener of [...LISTENERS]) listener();
}

/** The current snapshot (stable until the edit changes). */
export function featureEditSnapshot(): FeatureEditSnapshot {
  return snapshot;
}

/** Subscribe to feature-edit changes; returns the unsubscribe function. */
export function subscribeFeatureEdit(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

/**
 * The edit for `document`, or `null` when there is none or it belongs to the
 * previous document. The panel uses this while rendering so a document switch
 * never shows a stale feature for even one frame.
 */
export function featureEditForDocument(document: string | null): FeatureEdit | null {
  const edit = snapshot.edit;
  if (edit === null || document === null || edit.document !== document) return null;
  return edit;
}

/**
 * Whether `target` is still the live in-flight edit.
 *
 * A submit's answer can arrive after the user started another edit, cancelled
 * or switched documents. The answer is only allowed to settle an edit with the
 * same document, order and distance that is still marked busy; anything else is
 * stale and dropped instead of clearing or failing the new edit.
 */
export function featureEditStillSubmitting(target: FeatureEdit): boolean {
  const latest = snapshot.edit;
  return latest !== null
    && latest.document === target.document
    && latest.order === target.order
    && latest.value === target.value
    && latest.busy;
}

/**
 * Start editing one feature row.
 *
 * A row without a usable order (negative or non-integer) is ignored: the menu
 * and tree already disable such rows, and the store never fabricates an order.
 * A successful begin always switches the manager strip to the PropertyManager.
 */
export function beginFeatureEdit(input: BeginFeatureEdit): void {
  if (input.document === '') return;
  if (!Number.isSafeInteger(input.order) || input.order < 0) return;
  if (input.value !== null && !Number.isFinite(input.value)) return;
  publish({
    document: input.document,
    order: String(input.order),
    value: input.value === null ? '' : String(input.value),
    label: input.label,
    error: '',
    busy: false,
  });
  setMechanicalManager('mechanical.properties');
}

/** Edit the order/distance field text. Ignored while a submit is in flight. */
export function updateFeatureEdit(patch: { readonly order?: string; readonly value?: string }): void {
  const edit = snapshot.edit;
  if (edit === null || edit.busy) return;
  publish({
    ...edit,
    order: patch.order ?? edit.order,
    value: patch.value ?? edit.value,
    error: '',
  });
}

/** Mark the in-flight submit state (the confirm button disables on busy). */
export function setFeatureEditBusy(busy: boolean): void {
  const edit = snapshot.edit;
  if (edit === null || edit.busy === busy) return;
  publish({ ...edit, busy });
}

/** Clear the previous error before a new attempt. */
export function setFeatureEditError(error: string): void {
  const edit = snapshot.edit;
  if (edit === null || edit.error === error) return;
  publish({ ...edit, error });
}

/** Store the host's real refusal and end the in-flight state. */
export function failFeatureEdit(error: string): void {
  const edit = snapshot.edit;
  if (edit === null) return;
  publish({ ...edit, error, busy: false });
}

/** Drop the live edit (used after the host admits `FEATUREEDIT`). */
export function clearFeatureEdit(): void {
  if (snapshot.edit === null) return;
  update(EMPTY);
}

/**
 * Cancel the edit without writing anything: the red close button calls this.
 * The reset is local; no command is built or sent.
 */
export function cancelFeatureEdit(): void {
  if (snapshot.edit === null) return;
  update(EMPTY);
}

/**
 * Discard an edit that belongs to another document.
 *
 * Returns whether an edit was dropped. Called on every document change in the
 * PropertyManager (and the tree) so a stale feature edit can never be submitted
 * against the newly opened document.
 */
export function discardFeatureEditForDocument(document: string | null): boolean {
  const edit = snapshot.edit;
  if (edit === null) return false;
  if (document !== null && edit.document === document) return false;
  update(EMPTY);
  return true;
}
