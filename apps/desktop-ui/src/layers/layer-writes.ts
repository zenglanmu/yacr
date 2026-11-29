// The layers palette's three inline table writes (create, rename, delete),
// split out of `LayersPalette.tsx` so that file stays under the code-file
// ceiling. They are a plain factory called once per render, not a hook: each
// closure reads the palette's current values exactly like the inline versions
// did, and single-flight is still the `submitting` ref plus the store's own
// `busy` answer.
import type { RefObject } from 'react';
import type { LayerRow, LayersStore } from './layers.ts';

/** Everything the writes read from the palette (all of it its own state). */
export interface LayerWriteContext {
  readonly store: LayersStore;
  /** The store's single-flight flag (`controlsBusy` in the palette). */
  readonly busy: boolean;
  /** The open form's current text. */
  readonly draft: string;
  /** The palette's local re-entrancy guard, cleared when the write settles. */
  readonly submitting: RefObject<boolean>;
  readonly setDraftError: (code: string | null) => void;
  readonly closeForm: () => void;
  readonly focusFallback: (node: HTMLElement | null | undefined) => void;
  /** The focus target for the next close, set when a form opens. */
  readonly restoreFocus: RefObject<(() => void) | null>;
  readonly newFieldRef: RefObject<HTMLInputElement | null>;
  readonly renameFieldRef: RefObject<HTMLInputElement | null>;
  readonly eyeRefs: RefObject<Array<HTMLButtonElement | null>>;
  readonly renameTriggers: RefObject<Map<string, HTMLButtonElement>>;
  readonly deleteTriggers: RefObject<Map<string, HTMLButtonElement>>;
}

export function layerWriteHandlers(ctx: LayerWriteContext) {
  const {
    store,
    busy: controlsBusy,
    draft,
    submitting,
    setDraftError,
    closeForm,
    focusFallback,
    restoreFocus,
    newFieldRef,
    renameFieldRef,
    eyeRefs,
    renameTriggers,
    deleteTriggers,
  } = ctx;

  const submitCreate = async () => {
    if (controlsBusy || submitting.current) return;
    const name = draft.trim();
    // A blank name never reaches the host (see `draftError` above).
    if (!name) {
      setDraftError('layers.error.layer.name_empty');
      newFieldRef.current?.focus?.();
      return;
    }
    setDraftError(null);
    submitting.current = true;
    const ack = await store.createLayer(name);
    submitting.current = false;
    // `ok` means the host admitted the write and the read-back has run, so the
    // form has nothing left to hold. A `busy` second press is not a refusal.
    if (ack.kind === 'ok') { closeForm(); return; }
    if (ack.kind === 'busy') return;
    // Refused: the name stays in the field to be corrected, and the mapped reason
    // is already on the palette's error line.
    newFieldRef.current?.focus?.();
    newFieldRef.current?.select?.();
  };

  const submitRename = async (layer: LayerRow) => {
    if (controlsBusy || submitting.current) return;
    const name = draft.trim();
    if (!name) {
      setDraftError('layers.error.layer.name_empty');
      renameFieldRef.current?.focus?.();
      return;
    }
    // Unchanged name: no IPC at all. Closing is the honest answer — there is
    // nothing to write and nothing to explain.
    if (name === layer.name) { closeForm(); return; }
    setDraftError(null);
    // The row this form points at is renamed by this very write, so the focus
    // target moves to the new name (falling back to the search field if the host
    // has not shown it yet). A `busy` answer puts it back on this row.
    const onThisRow = restoreFocus.current;
    restoreFocus.current = () => focusFallback(renameTriggers.current.get(name));
    submitting.current = true;
    const ack = await store.renameLayer(layer.name, name);
    submitting.current = false;
    if (ack.kind === 'ok') { closeForm(); return; }
    if (ack.kind === 'busy') { restoreFocus.current = onThisRow; return; }
    // Refused: the row keeps its name, so the form stays open on it and the
    // mapped reason explains why.
    restoreFocus.current = () => focusFallback(renameTriggers.current.get(layer.name));
    renameFieldRef.current?.focus?.();
    renameFieldRef.current?.select?.();
  };

  const confirmDelete = async (layer: LayerRow, index: number) => {
    if (controlsBusy || submitting.current) return;
    // The row is about to disappear: focus lands on the row that takes its place
    // (the same index, or the last row when this was the last one) and on the
    // search field when the list is empty.
    const onThisRow = restoreFocus.current;
    restoreFocus.current = () => focusFallback(eyeRefs.current[index] ?? eyeRefs.current[index - 1] ?? null);
    submitting.current = true;
    const ack = await store.deleteLayer(layer.name);
    submitting.current = false;
    if (ack.kind === 'busy') { restoreFocus.current = onThisRow; return; }
    // A refusal closes the confirm too: the row is still there and the mapped
    // reason explains it, so leaving the note up would only invite the same
    // failed press again.
    if (ack.kind !== 'ok') restoreFocus.current = () => focusFallback(deleteTriggers.current.get(layer.name));
    closeForm();
  };

  return { submitCreate, submitRename, confirmDelete };
}
