// The concept profile's Tags panel: a real tag manager over the layer table.
//
// In this profile a tag *is* a drawing layer: the host's `cad_layers` table is
// the one authority for the names, the current layer, the colours, the linetypes
// and effective visibility. This panel is its own surface next to the Layers
// palette: it reads the table through its own `createLayersStore` (never the
// palette's shared store) and sends every change through the store's real write
// path (visibility, create, rename, delete, active layer and the layer colour
// setter), which re-reads `cad_layers` after each admitted write. Nothing here
// flips a row, invents a name or deletes without a confirmation; a failed read
// or write is reported in the host's own words and never becomes a fabricated
// row.
//
// The chrome follows the reference Tags panel: a toolbar with the add-tag
// control, a new-name field, then a Name / Dashes table whose rows carry the
// visibility eye, the host's colour swatch, the double-click inline rename and
// the row actions (make current, rename, delete). Folder and search controls
// are deliberately absent: the host has no folder or search source to back
// them, and a button that cannot write must not be shown.
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import './concept-tags.css';
import { useI18n, useShell } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import { invoke } from '../../host/invoke.ts';
import { createLayersStore } from '../../layers/layers.ts';
import type { LayersStore } from '../../layers/layers.ts';
import type { LayerRow } from '../../layers/layers.ts';
import {
  EMPTY_CONCEPT_TAGS_FORM,
  conceptTagNameErrorKey,
  conceptTagNameProblem,
  conceptTagsBeginColorEdit,
  conceptTagsBeginRename,
  conceptTagsCancelRemove,
  conceptTagsClearCreate,
  conceptTagsColorDraftError,
  conceptTagsColorPickHex,
  conceptTagsColorPickerValue,
  conceptTagsColorPlan,
  conceptTagsColorText,
  conceptTagsCreateText,
  conceptTagsDraftError,
  conceptTagsEmptyState,
  conceptTagsEndRename,
  conceptTagsMessage,
  conceptTagsRenameText,
  conceptTagsRequestRemove,
  currentConceptTag,
  toggledVisibility,
} from './tags.ts';
import type { ConceptTagColorDraft, ConceptTagsFormState } from './tags.ts';

let conceptTags: LayersStore | null = null;

/** The Concept Tags panel's own host-backed store (separate from the Layers palette). */
export function conceptTagsStore(): LayersStore {
  if (conceptTags === null) conceptTags = createLayersStore(invoke);
  return conceptTags;
}

/** An IME is composing (the key belongs to the input method, never to a commit). */
function composing(event: React.KeyboardEvent<HTMLInputElement>): boolean {
  return event.nativeEvent.isComposing || event.keyCode === 229;
}

export function ConceptTagsPanel() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const store = conceptTagsStore();
  const state = useSyncExternalStore(store.subscribe, store.getState);
  const [form, setForm] = useState<ConceptTagsFormState>(EMPTY_CONCEPT_TAGS_FORM);
  const [colorDraft, setColorDraft] = useState<ConceptTagColorDraft | null>(null);
  const renameField = useRef<HTMLInputElement | null>(null);
  const colorField = useRef<HTMLInputElement | null>(null);
  const swatchRefs = useRef<Record<string, HTMLButtonElement | null>>({});
  const applyingColor = useRef(false);
  const lastColorLayer = useRef<string | null>(null);

  // Read on first mount and whenever the open drawing changes. The store's
  // `load` is serialised, so a remount never races a previous read.
  useEffect(() => {
    if (documentLabel !== null) void store.load();
  }, [store, documentLabel]);

  // A new drawing starts with a clean draft: a name or a delete confirmation
  // typed against the previous drawing must not carry over.
  useEffect(() => {
    setForm(EMPTY_CONCEPT_TAGS_FORM);
    setColorDraft(null);
  }, [documentLabel]);

  const colorLayer = colorDraft === null ? null : colorDraft.layer;

  // The colour editor owns focus while open and hands it back to the swatch
  // that opened it when it closes (Cancel, Escape or a settled write). This
  // effect runs before the rename one so a rename opened from the row keeps
  // its own focus.
  useEffect(() => {
    if (colorLayer !== null) {
      lastColorLayer.current = colorLayer;
      colorField.current?.focus();
      colorField.current?.select();
      return;
    }
    const previous = lastColorLayer.current;
    lastColorLayer.current = null;
    if (previous !== null) swatchRefs.current[previous]?.focus();
  }, [colorLayer]);

  // The rename field owns the text as soon as its row opens.
  useEffect(() => {
    if (form.rename === null) return;
    renameField.current?.focus();
    renameField.current?.select();
  }, [form.rename?.layer]);

  if (documentLabel === null) {
    return <p className="concept-panel__hint">{t('concept.tags.no_document')}</p>;
  }

  const current = currentConceptTag(state);
  const empty = conceptTagsEmptyState(state);
  const message = conceptTagsMessage(t, state.error, form.draftError);
  const rows = state.layers;
  const removing = form.remove;
  const colorPlan = colorDraft === null ? null : conceptTagsColorPlan(colorDraft);
  const colorPicker = colorDraft === null ? '#000000' : conceptTagsColorPickerValue(colorDraft);

  /** Add one tag: local name check first, then the store's real create + read-back. */
  const submitCreate = async () => {
    if (state.busy) return;
    const name = form.createText.trim();
    const problem = conceptTagNameProblem(name);
    if (problem !== null) {
      setForm(previous => conceptTagsDraftError(previous, conceptTagNameErrorKey(problem)));
      return;
    }
    setForm(previous => conceptTagsDraftError(previous, null));
    const ack = await store.createLayer(name);
    if (ack.kind === 'ok') setForm(previous => conceptTagsClearCreate(previous));
  };

  /** Save the open inline rename; a refusal keeps the old row and the form. */
  const submitRename = async () => {
    const rename = form.rename;
    if (rename === null || state.busy) return;
    const name = rename.text.trim();
    const problem = conceptTagNameProblem(name);
    if (problem !== null) {
      setForm(previous => conceptTagsDraftError(previous, conceptTagNameErrorKey(problem)));
      return;
    }
    if (name === rename.layer) {
      setForm(previous => conceptTagsEndRename(previous));
      return;
    }
    setForm(previous => conceptTagsDraftError(previous, null));
    const ack = await store.renameLayer(rename.layer, name);
    if (ack.kind === 'ok') setForm(previous => conceptTagsEndRename(previous));
  };

  /** Run the confirmed delete; the host's refusal stays on the panel's alert line. */
  const confirmRemove = async (name: string) => {
    if (state.busy) return;
    const ack = await store.deleteLayer(name);
    if (ack.kind !== 'busy') setForm(previous => conceptTagsCancelRemove(previous));
  };

  /** Make one row the current tag; the read-back confirms it. */
  const makeCurrent = (layer: LayerRow) => {
    if (state.busy) return;
    void store.setActive(layer.name);
  };

  /** Open the inline colour editor; any other row draft closes without writing. */
  const openColorEditor = (layer: LayerRow) => {
    if (state.busy) return;
    setForm(previous => conceptTagsEndRename(conceptTagsCancelRemove(previous)));
    setColorDraft(conceptTagsBeginColorEdit(layer));
  };

  /** Apply the one legal colour choice through the store's real write path. */
  const submitColor = async () => {
    if (state.busy || applyingColor.current || colorDraft === null) return;
    const plan = conceptTagsColorPlan(colorDraft);
    if (plan.kind === 'invalid') {
      const errorKey = plan.errorKey;
      setColorDraft(previous => previous === null
        ? null
        : conceptTagsColorDraftError(previous, errorKey));
      return;
    }
    if (plan.kind === 'noop') return;
    const target = colorDraft.layer;
    setColorDraft(previous => previous === null
      ? null
      : conceptTagsColorDraftError(previous, null));
    applyingColor.current = true;
    try {
      const ack = await store.setProperty(plan.layer, 'color', plan.value);
      if (ack.kind === 'ok') {
        setColorDraft(previous => previous !== null && previous.layer === target ? null : previous);
      } else if (ack.kind !== 'error') {
        setColorDraft(previous => previous !== null && previous.layer === target
          ? conceptTagsColorDraftError(previous, 'concept.tags.color_apply_failed')
          : previous);
      }
      // `error`: the store publishes the host's own reason and the panel alert shows it.
    } finally {
      applyingColor.current = false;
    }
  };

  /** Close the colour editor without writing (Cancel or Escape). */
  const closeColorEditor = () => {
    if (state.busy || applyingColor.current) return;
    setColorDraft(null);
  };

  const colorFieldKeyDown = (event: React.KeyboardEvent<HTMLInputElement>) => {
    if (composing(event)) return;
    if (event.key === 'Enter') {
      event.preventDefault();
      void submitColor();
    } else if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      closeColorEditor();
    }
  };

  return (
    <div className="concept-tags" aria-busy={state.busy || undefined}>
      <div className="concept-tags__toolbar" role="toolbar" aria-label={t('concept.tags.toolbar')}>
        <button
          type="button"
          className="concept-tags__add"
          aria-label={t('concept.tags.add')}
          title={t('concept.tags.add')}
          disabled={state.busy}
          onClick={() => { void submitCreate(); }}
        >
          <Icon name="plus" size={14} />
        </button>
        <input
          className="concept-tags__new"
          type="text"
          value={form.createText}
          placeholder={t('concept.tags.new_name')}
          aria-label={t('concept.tags.new_name')}
          readOnly={state.busy}
          onChange={event => {
            const value = event.currentTarget.value;
            setForm(previous => conceptTagsCreateText(previous, value));
          }}
          onKeyDown={event => {
            if (composing(event)) return;
            if (event.key === 'Enter') {
              event.preventDefault();
              void submitCreate();
            } else if (event.key === 'Escape') {
              event.stopPropagation();
              setForm(previous => conceptTagsClearCreate(previous));
            }
          }}
        />
      </div>
      {message !== null ? (
        <p className="concept-tags__message" role="alert" title={state.error?.reason ?? undefined}>
          {message}
        </p>
      ) : null}
      <div className="concept-tags__list">
        <div className="concept-tags__table" role="table" aria-label={t('concept.tags.list')}>
          <div className="concept-tags__head" role="row">
            <span role="columnheader" className="concept-tags__head-eye" aria-label={t('concept.tags.col_visible')} />
            <span role="columnheader" className="concept-tags__head-name">{t('concept.tags.col_name')}</span>
            <span role="columnheader" className="concept-tags__head-dashes">{t('concept.tags.col_dashes')}</span>
            <span role="columnheader" className="concept-tags__head-actions" aria-label={t('concept.tags.col_actions')} />
          </div>
          {rows.map(layer => {
            const renameDraft = form.rename !== null && form.rename.layer === layer.name
              ? form.rename
              : null;
            return (
              <div
                key={layer.name}
                className="concept-tags__row"
                role="row"
                aria-current={layer.name === current ? 'true' : undefined}
                data-editing={renameDraft !== null ? 'true' : undefined}
              >
                <div role="cell" className="concept-tags__cell concept-tags__cell--eye">
                  <button
                    type="button"
                    className="concept-tags__eye"
                    aria-pressed={layer.visible}
                    aria-label={t('concept.tags.toggle', { name: layer.name })}
                    title={layer.visible ? t('concept.tags.visible') : t('concept.tags.hidden')}
                    disabled={state.busy}
                    onClick={() => {
                      void store.setVisible(layer.name, toggledVisibility(layer));
                    }}
                  >
                    <Icon name={layer.visible ? 'eye' : 'eyeOff'} size={14} />
                  </button>
                </div>
                <div role="cell" className="concept-tags__cell concept-tags__cell--name">
                  {layer.name === current ? (
                    <span
                      className="concept-tags__current"
                      title={t('concept.tags.current_mark')}
                      aria-label={t('concept.tags.current_mark')}
                    >
                      <Icon name="check" size={11} />
                    </span>
                  ) : null}
                  {renameDraft !== null ? (
                    <input
                      ref={renameField}
                      className="concept-tags__rename"
                      type="text"
                      value={renameDraft.text}
                      aria-label={t('concept.tags.rename', { name: layer.name })}
                      readOnly={state.busy}
                      onChange={event => {
                        const value = event.currentTarget.value;
                        setForm(previous => conceptTagsRenameText(previous, value));
                      }}
                      onKeyDown={event => {
                        if (composing(event)) return;
                        if (event.key === 'Enter') {
                          event.preventDefault();
                          void submitRename();
                        } else if (event.key === 'Escape') {
                          event.preventDefault();
                          event.stopPropagation();
                          setForm(previous => conceptTagsEndRename(previous));
                        }
                      }}
                    />
                  ) : (
                    <button
                      type="button"
                      className="concept-tags__name"
                      title={t('concept.tags.rename_hint', { name: layer.name })}
                      disabled={state.busy}
                      onDoubleClick={() => {
                        setColorDraft(null);
                        setForm(previous => conceptTagsBeginRename(previous, layer.name));
                      }}
                    >
                      {layer.name}
                    </button>
                  )}
                  <button
                    type="button"
                    ref={node => { swatchRefs.current[layer.name] = node; }}
                    className="concept-tags__swatch"
                    data-empty={layer.color.rgb === '' ? 'true' : undefined}
                    style={layer.color.rgb !== '' ? { background: layer.color.rgb } : undefined}
                    aria-label={t('concept.tags.color_edit', { name: layer.name })}
                    title={t('concept.tags.color_edit', { name: layer.name })}
                    aria-expanded={colorLayer === layer.name}
                    aria-controls={colorLayer === layer.name ? 'concept-tags-color-editor' : undefined}
                    disabled={state.busy}
                    onClick={() => openColorEditor(layer)}
                  />
                </div>
                <div role="cell" className="concept-tags__cell concept-tags__cell--dashes" title={layer.linetype}>
                  {layer.linetype}
                </div>
                <div role="cell" className="concept-tags__cell concept-tags__cell--actions">
                  <button
                    type="button"
                    className="concept-tags__action"
                    aria-label={t('concept.tags.make_current', { name: layer.name })}
                    title={layer.name === current
                      ? t('concept.tags.already_current', { name: layer.name })
                      : t('concept.tags.make_current', { name: layer.name })}
                    disabled={state.busy || layer.name === current}
                    onClick={() => makeCurrent(layer)}
                  >
                    <Icon name="dot" size={12} />
                  </button>
                  <button
                    type="button"
                    className="concept-tags__action"
                    aria-label={t('concept.tags.rename', { name: layer.name })}
                    title={t('concept.tags.rename', { name: layer.name })}
                    disabled={state.busy}
                    onClick={() => {
                      setColorDraft(null);
                      setForm(previous => conceptTagsBeginRename(previous, layer.name));
                    }}
                  >
                    <Icon name="pencil" size={12} />
                  </button>
                  <button
                    type="button"
                    className="concept-tags__action"
                    aria-label={t('concept.tags.delete', { name: layer.name })}
                    title={t('concept.tags.delete', { name: layer.name })}
                    disabled={state.busy}
                    onClick={() => {
                      setColorDraft(null);
                      setForm(previous => conceptTagsRequestRemove(previous, layer.name));
                    }}
                  >
                    <Icon name="trash" size={12} />
                  </button>
                </div>
              </div>
            );
          })}
        </div>
        {empty === 'loading' ? (
          <p className="concept-tags__state">{t('concept.tags.loading')}</p>
        ) : null}
        {empty === 'waiting' ? (
          <p className="concept-tags__state">{t('host.poll_not_ready')}</p>
        ) : null}
        {empty === 'empty' ? (
          <p className="concept-tags__state">{t('concept.tags.empty')}</p>
        ) : null}
      </div>
      {colorDraft !== null ? (
        <div
          id="concept-tags-color-editor"
          className="concept-tags__color"
          role="group"
          aria-label={t('concept.tags.color_edit', { name: colorDraft.layer })}
          onKeyDown={event => {
            if (event.key !== 'Escape' || event.defaultPrevented) return;
            event.preventDefault();
            event.stopPropagation();
            closeColorEditor();
          }}
        >
          <div className="concept-tags__color-title">
            {t('concept.tags.color_title', { name: colorDraft.layer })}
          </div>
          <div className="concept-tags__color-row">
            <span className="concept-tags__color-label">{t('concept.tags.color_hex')}</span>
            <input
              type="color"
              className="concept-tags__color-native"
              value={colorPicker}
              disabled={state.busy}
              aria-label={t('concept.tags.color_pick', { name: colorDraft.layer })}
              aria-describedby="concept-tags-color-hint"
              title={t('concept.tags.color_pick', { name: colorDraft.layer })}
              onChange={event => {
                const value = event.currentTarget.value;
                setColorDraft(previous => previous === null
                  ? null
                  : conceptTagsColorPickHex(previous, value));
              }}
              onKeyDown={colorFieldKeyDown}
            />
            <input
              ref={colorField}
              type="text"
              className="concept-tags__color-hex"
              value={colorDraft.hexText}
              placeholder={t('concept.tags.color_hex_placeholder')}
              aria-label={t('concept.tags.color_hex')}
              aria-describedby="concept-tags-color-hint"
              readOnly={state.busy}
              onChange={event => {
                const value = event.currentTarget.value;
                setColorDraft(previous => previous === null
                  ? null
                  : conceptTagsColorText(previous, 'hex', value));
              }}
              onKeyDown={colorFieldKeyDown}
            />
          </div>
          <div className="concept-tags__color-row">
            <span className="concept-tags__color-label">{t('concept.tags.color_aci')}</span>
            <input
              type="text"
              className="concept-tags__color-aci"
              value={colorDraft.aciText}
              placeholder={t('concept.tags.color_aci_placeholder')}
              aria-label={t('concept.tags.color_aci')}
              aria-describedby="concept-tags-color-hint"
              readOnly={state.busy}
              onChange={event => {
                const value = event.currentTarget.value;
                setColorDraft(previous => previous === null
                  ? null
                  : conceptTagsColorText(previous, 'aci', value));
              }}
              onKeyDown={colorFieldKeyDown}
            />
          </div>
          <p id="concept-tags-color-hint" className="concept-tags__color-hint">
            {t('concept.tags.color_hint')}
          </p>
          {colorDraft.errorKey !== null ? (
            <p className="concept-tags__color-error" role="alert">{t(colorDraft.errorKey)}</p>
          ) : null}
          <div className="concept-tags__color-buttons">
            <button
              type="button"
              className="concept-tags__confirm-yes concept-tags__color-apply"
              disabled={state.busy || (colorPlan !== null && colorPlan.kind === 'noop')}
              title={colorPlan !== null && colorPlan.kind === 'noop'
                ? t('concept.tags.color_no_change')
                : undefined}
              onClick={() => { void submitColor(); }}
            >
              {t('concept.tags.color_apply')}
            </button>
            <button
              type="button"
              className="concept-tags__confirm-no concept-tags__color-cancel"
              disabled={state.busy}
              onClick={() => setColorDraft(null)}
            >
              {t('concept.tags.color_cancel')}
            </button>
          </div>
        </div>
      ) : null}
      {removing !== null ? (
        <div
          className="concept-tags__confirm"
          role="group"
          aria-label={t('concept.tags.delete_confirm', { name: removing })}
        >
          <span className="concept-tags__confirm-text">{t('concept.tags.delete_confirm', { name: removing })}</span>
          <button
            type="button"
            className="concept-tags__confirm-yes"
            disabled={state.busy}
            onClick={() => { void confirmRemove(removing); }}
          >
            {t('concept.tags.delete_yes')}
          </button>
          <button
            type="button"
            className="concept-tags__confirm-no"
            disabled={state.busy}
            onClick={() => setForm(previous => conceptTagsCancelRemove(previous))}
          >
            {t('concept.tags.delete_no')}
          </button>
        </div>
      ) : null}
      <p className="concept-tags__current-line">
        {t('concept.tags.current_line', { name: current ?? t('concept.tags.no_current') })}
      </p>
    </div>
  );
}
