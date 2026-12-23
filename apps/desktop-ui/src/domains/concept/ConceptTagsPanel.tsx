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
// the row actions (make current, rename, delete). The top toolbar also carries
// a real local search box: it filters only the rows this panel paints (a
// case-insensitive name match) and never changes the host table, the current
// tag or visibility. Folder controls stay absent because the host has no
// folder source, and a button that cannot write must not be shown. The Dashes
// cell edits the row's real linetype through the same store property write
// (`linetype`), offering only the drawing's own linetype table names reported
// by `cad_status.currentProperties.linetypeOptions`.
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import './concept-tags.css';
import { useI18n, useShell } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import { invoke } from '../../host/invoke.ts';
import type { CadCurrentProperties } from '../../cad/cad-status-types.ts';
import { createLayersStore } from '../../layers/layers.ts';
import type { LayersStore } from '../../layers/layers.ts';
import type { LayerRow } from '../../layers/layers.ts';
import {
  EMPTY_CONCEPT_TAGS_FORM,
  conceptTagNameErrorKey,
  conceptTagNameProblem,
  conceptTagNameNavigation,
  conceptTagLinetypeField,
  conceptTagLinetypePlan,
  conceptTagRowKeyAction,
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
  conceptTagsFilterRows,
  conceptTagsHiddenEditors,
  conceptTagsMessage,
  conceptTagsRenameText,
  conceptTagsRequestRemove,
  currentConceptTag,
  toggledVisibility,
} from './tags.ts';
import type {
  ConceptTagColorDraft,
  ConceptTagsFormState,
  ConceptTagLinetypeField,
} from './tags.ts';

let conceptTags: LayersStore | null = null;

/** The Concept Tags panel's own host-backed store (separate from the Layers palette). */
export function conceptTagsStore(): LayersStore {
  if (conceptTags === null) conceptTags = createLayersStore(invoke);
  return conceptTags;
}

/** An IME is composing (the key belongs to the input method, never to a commit). */
function composing(event: React.KeyboardEvent<Element>): boolean {
  return event.nativeEvent.isComposing || event.keyCode === 229;
}

export function ConceptTagsPanel() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const store = conceptTagsStore();
  const state = useSyncExternalStore(store.subscribe, store.getState);
  const [form, setForm] = useState<ConceptTagsFormState>(EMPTY_CONCEPT_TAGS_FORM);
  const [query, setQuery] = useState('');
  const [colorDraft, setColorDraft] = useState<ConceptTagColorDraft | null>(null);
  const renameField = useRef<HTMLInputElement | null>(null);
  const colorField = useRef<HTMLInputElement | null>(null);
  const swatchRefs = useRef<Record<string, HTMLButtonElement | null>>({});
  const applyingColor = useRef(false);
  const applyingLinetype = useRef(false);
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
    setQuery('');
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
  const rows = conceptTagsFilterRows(state.layers, query);
  const trimmedQuery = query.trim();
  const noMatches = state.layers.length > 0 && rows.length === 0 && trimmedQuery !== '';
  const removing = form.remove;
  const colorPlan = colorDraft === null ? null : conceptTagsColorPlan(colorDraft);
  const colorPicker = colorDraft === null ? '#000000' : conceptTagsColorPickerValue(colorDraft);
  const currentProperties = (shell.status?.currentProperties ?? null) as CadCurrentProperties | null;
  const linetypeOptions = currentProperties?.linetypeOptions;

  /** A local search change: filter the painted rows, closing any editor it hides. */
  const changeSearch = (text: string) => {
    setQuery(text);
    const hidden = conceptTagsHiddenEditors(state.layers, text, {
      rename: form.rename?.layer ?? null,
      color: colorDraft?.layer ?? null,
      remove: form.remove,
    });
    if (hidden.rename) setForm(previous => conceptTagsEndRename(previous));
    if (hidden.remove) setForm(previous => conceptTagsCancelRemove(previous));
    // An unsent colour draft closes without writing; a write already in flight
    // still settles through the store and its refusal stays on the panel alert.
    if (hidden.color) setColorDraft(null);
  };

  /** Write one real linetype choice through the store; unchanged values send nothing. */
  const submitLinetype = async (layer: LayerRow, field: ConceptTagLinetypeField, value: string) => {
    if (state.busy || applyingLinetype.current) return;
    const plan = conceptTagLinetypePlan(layer.name, field, value);
    if (plan.kind !== 'write') return;
    applyingLinetype.current = true;
    try {
      await store.setProperty(plan.layer, 'linetype', plan.value);
    } finally {
      applyingLinetype.current = false;
    }
  };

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

  // Arrow Up/Down/Home/End move focus between the painted row name buttons.
  // The list is read from the DOM at key time, so search filtering, a rename
  // field replacing its name button and disabled rows are reflected; focus
  // clamps at the ends and never wraps or activates a row. Enter/Space, IME
  // composition, modifier chords and any open editor are left alone.
  const navigateRowName = (event: React.KeyboardEvent<HTMLButtonElement>): boolean => {
    if (event.defaultPrevented || event.target !== event.currentTarget) return false;
    const scope = event.currentTarget.closest('.concept-tags__list');
    const buttons = scope === null
      ? []
      : Array.from(scope.querySelectorAll<HTMLButtonElement>('button.concept-tags__name:not(:disabled)'));
    const names = buttons.map(button => button.dataset.tagName ?? button.textContent ?? '');
    const focusedName = event.currentTarget.dataset.tagName ?? event.currentTarget.textContent ?? '';
    const navigation = conceptTagNameNavigation(
      names,
      focusedName,
      event.key,
      composing(event),
      {
        ctrl: event.ctrlKey,
        alt: event.altKey,
        meta: event.metaKey,
        shift: event.shiftKey,
      },
      {
        busy: state.busy,
        renaming: form.rename !== null,
        confirming: form.remove !== null,
        colorEditing: colorDraft !== null,
      },
    );
    if (!navigation.handled) return false;
    event.preventDefault();
    event.stopPropagation();
    if (navigation.target === null) return true;
    const next = buttons.find(button => (button.dataset.tagName ?? button.textContent ?? '') === navigation.target);
    if (next !== undefined && !next.disabled) next.focus();
    return true;
  };

  // The row name is the keyboard handle for its own tag: arrow keys move focus
  // between rows, F2 opens the same inline rename as the pencil/double-click
  // and Delete opens the same delete confirmation as the trash button. All
  // stay inert while a write, rename, confirmation or colour editor is active.
  // The handler sits on the name button alone, so the input, select and the
  // row's other controls keep their own keys and never bubble here.
  const rowNameKeyDown = (layer: LayerRow, event: React.KeyboardEvent<HTMLButtonElement>) => {
    if (event.defaultPrevented) return;
    if (navigateRowName(event)) return;
    const action = conceptTagRowKeyAction(
      event.key,
      composing(event),
      {
        ctrl: event.ctrlKey,
        alt: event.altKey,
        meta: event.metaKey,
        shift: event.shiftKey,
      },
      {
        busy: state.busy,
        renaming: form.rename !== null,
        confirming: form.remove !== null,
        colorEditing: colorDraft !== null,
      },
    );
    if (action === null) return;
    event.preventDefault();
    event.stopPropagation();
    setColorDraft(null);
    if (action === 'rename') {
      setForm(previous => conceptTagsBeginRename(previous, layer.name));
    } else {
      setForm(previous => conceptTagsRequestRemove(previous, layer.name));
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
        <span className="concept-tags__search">
          <Icon name="search" size={13} />
          <input
            type="search"
            className="concept-tags__search-input"
            value={query}
            placeholder={t('concept.tags.search')}
            aria-label={t('concept.tags.search')}
            autoComplete="off"
            spellCheck={false}
            onChange={event => changeSearch(event.currentTarget.value)}
            onKeyDown={event => {
              if (composing(event)) return;
              if (event.key === 'Escape' && query !== '') {
                event.preventDefault();
                event.stopPropagation();
                changeSearch('');
              }
            }}
          />
          {query !== '' ? (
            <button
              type="button"
              className="concept-tags__search-clear"
              title={t('concept.tags.search_clear')}
              aria-label={t('concept.tags.search_clear')}
              onClick={() => changeSearch('')}
            >
              <Icon name="close" size={11} />
            </button>
          ) : null}
        </span>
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
            const linetype = conceptTagLinetypeField(linetypeOptions, layer.linetype);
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
                      data-tag-name={layer.name}
                      title={`${t('concept.tags.rename_hint', { name: layer.name })} · ${t('concept.tags.row_keys_hint')} · ${t('concept.tags.name_nav_hint')}`}
                      aria-keyshortcuts="F2 Delete"
                      disabled={state.busy}
                      onDoubleClick={() => {
                        setColorDraft(null);
                        setForm(previous => conceptTagsBeginRename(previous, layer.name));
                      }}
                      onKeyDown={event => rowNameKeyDown(layer, event)}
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
                <div role="cell" className="concept-tags__cell concept-tags__cell--dashes">
                  <select
                    className="concept-tags__linetype"
                    aria-label={t('concept.tags.linetype_label', { name: layer.name })}
                    title={linetype.editable
                      ? t('concept.tags.linetype_edit', { name: layer.name })
                      : t('concept.tags.linetype_unavailable')}
                    data-unavailable={linetype.editable ? undefined : 'true'}
                    value={linetype.selected}
                    disabled={state.busy || !linetype.editable}
                    onChange={event => {
                      const value = event.currentTarget.value;
                      void submitLinetype(layer, linetype, value);
                    }}
                  >
                    {linetype.selected === '' ? (
                      <option value="" disabled>
                        {t('concept.tags.linetype_none')}
                      </option>
                    ) : null}
                    {linetype.displayOnly ? (
                      <option value={linetype.current} disabled>{linetype.current}</option>
                    ) : null}
                    {linetype.options.map(option => (
                      <option key={option} value={option}>{option}</option>
                    ))}
                  </select>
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
        {noMatches ? (
          <p className="concept-tags__state" role="status">
            {t('concept.tags.search_empty', { query: trimmedQuery })}
          </p>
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
