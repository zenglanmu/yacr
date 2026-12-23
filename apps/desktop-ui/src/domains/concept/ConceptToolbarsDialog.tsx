// Toolbars window: the two-tab page (toolbar list + options) opened from
// View > Toolbars. The checkbox list toggles the real toolbar surfaces through
// `toolbar-prefs.ts` and `custom-toolbars.ts`; the reset and display controls
// write the same stores immediately, so closing the window never discards a
// choice. New, Edit Tools, Rename and Delete edit the session-local custom
// toolbars; Reset and Reset All restore visibility without deleting a custom
// toolbar.
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../../icons.tsx';
import { useI18n } from '../../context.ts';
import type { Translator } from '../../i18n.ts';
import { itemLabel } from '../../ribbon/ribbon-model.ts';
import {
  CONCEPT_TOOLBAR_CHOICES,
  conceptToolbarPrefsSnapshot,
  conceptToolbarVisible,
  resetConceptToolbarVisibility,
  setConceptToolbarLargeIcons,
  setConceptToolbarTooltips,
  setConceptToolbarVisible,
  subscribeConceptToolbarPrefs,
} from './toolbar-prefs.ts';
import type { ConceptToolbarId } from './toolbar-prefs.ts';
import {
  CONCEPT_CUSTOM_TOOLBAR_TOOLS,
  createCustomToolbar,
  customToolbarToolItem,
  customToolbarsSnapshot,
  deleteCustomToolbar,
  isCustomToolbarVisible,
  moveEditorTool,
  orderedEditorTools,
  renameCustomToolbar,
  resetCustomToolbarVisibility,
  setCustomToolbarTools,
  setCustomToolbarVisible,
  subscribeCustomToolbars,
} from './custom-toolbars.ts';
import type { CustomToolbarError, CustomToolbarToolMove } from './custom-toolbars.ts';
import {
  closeConceptToolbarsDialog,
  conceptToolbarsDialogOpen,
  subscribeConceptToolbarsDialog,
} from './dialogs.ts';
import { ConceptPreferencesDialog } from './ConceptPreferencesDialog.tsx';
import { ConceptModelInfoDialog } from './ConceptModelInfoDialog.tsx';
import { ConceptHelpDialog } from './ConceptHelpDialog.tsx';
import { ConceptSectionPlaneDialog } from './ConceptSectionPlaneDialog.tsx';
import { ManageTraysDialog } from './ManageTraysDialog.tsx';
import { ConceptFloatingTrays } from './ConceptFloatingTrays.tsx';
import { ConceptCustomTrays } from './ConceptCustomTrays.tsx';
import { installConceptTrayPersistenceFlush } from './tray-layout.ts';
import './toolbars-dialog.css';

type TabId = 'toolbars' | 'options';

const TABS: readonly TabId[] = ['toolbars', 'options'];
const TAB_LABEL_KEYS: Readonly<Record<TabId, string>> = {
  toolbars: 'concept.toolbars.tab_toolbars',
  options: 'concept.toolbars.tab_options',
};

type Selection =
  | { readonly kind: 'builtin'; readonly id: ConceptToolbarId }
  | { readonly kind: 'custom'; readonly id: string };

type EditorState =
  | { readonly mode: 'new'; readonly name: string; readonly tools: readonly string[] }
  | {
    readonly mode: 'tools';
    readonly id: string;
    readonly name: string;
    readonly tools: readonly string[];
  }
  | { readonly mode: 'rename'; readonly id: string; readonly name: string }
  | { readonly mode: 'delete'; readonly id: string; readonly name: string };

function tabId(tab: TabId): string {
  return `concept-toolbars-tab-${tab}`;
}

function panelId(tab: TabId): string {
  return `concept-toolbars-panel-${tab}`;
}

function customToolbarErrorText(t: Translator, error: CustomToolbarError): string {
  switch (error) {
    case 'name_required': return t('concept.toolbars.error.name_required');
    case 'name_invalid': return t('concept.toolbars.error.name_invalid');
    case 'name_duplicate': return t('concept.toolbars.error.name_duplicate');
    case 'tool_unknown': return t('concept.toolbars.error.tool_unknown');
    case 'tool_duplicate': return t('concept.toolbars.error.tool_duplicate');
    case 'not_found': return t('concept.toolbars.error.not_found');
    default: return t('concept.toolbars.error.not_found');
  }
}

export function ConceptToolbarsDialog() {
  const { t } = useI18n();
  const prefs = useSyncExternalStore(
    subscribeConceptToolbarPrefs,
    conceptToolbarPrefsSnapshot,
    conceptToolbarPrefsSnapshot,
  );
  const custom = useSyncExternalStore(
    subscribeCustomToolbars,
    customToolbarsSnapshot,
    customToolbarsSnapshot,
  );
  const [tab, setTab] = useState<TabId>('toolbars');
  const [selected, setSelected] = useState<Selection | null>(null);
  const [editor, setEditor] = useState<EditorState | null>(null);
  const [editorError, setEditorError] = useState<CustomToolbarError | null>(null);
  const tabRefs = useRef<Record<TabId, HTMLButtonElement | null>>({ toolbars: null, options: null });
  const dialogRef = useRef<HTMLElement | null>(null);
  const editorRef = useRef<HTMLElement | null>(null);
  const editorInputRef = useRef<HTMLInputElement | null>(null);
  const editorReturnFocusRef = useRef<HTMLElement | null>(null);
  const editorMode = editor?.mode ?? null;

  function closeEditor(): void {
    setEditor(null);
    setEditorError(null);
    const target = editorReturnFocusRef.current;
    editorReturnFocusRef.current = null;
    if (target instanceof HTMLElement && target.isConnected) target.focus();
  }

  // Escape closes the editor first, then this window; capture phase keeps the
  // shell's own Escape handler from firing a second time for the same press.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      if (editor !== null) closeEditor();
      else closeConceptToolbarsDialog();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [editor]);

  // Move focus into the window on open; hand it back to the opener on close.
  useEffect(() => {
    const previous = document.activeElement;
    tabRefs.current.toolbars?.focus();
    return () => {
      if (previous instanceof HTMLElement && previous.isConnected) previous.focus();
    };
  }, []);

  // Keep focus inside the editor while it is open.
  useEffect(() => {
    if (editorMode === null) return;
    if (editorMode === 'delete' || editorMode === 'tools') editorRef.current?.focus();
    else editorInputRef.current?.focus();
  }, [editorMode]);

  const selectedIsHidden = selected === null
    ? false
    : selected.kind === 'builtin'
      ? !conceptToolbarVisible(selected.id)
      : custom.toolbars.some(toolbar => toolbar.id === selected.id)
        && !isCustomToolbarVisible(selected.id);
  const selectedCustom = selected?.kind === 'custom'
    ? (custom.toolbars.find(toolbar => toolbar.id === selected.id) ?? null)
    : null;
  const canManageCustom = selectedCustom !== null;

  function selectTab(next: TabId, moveFocus: boolean): void {
    setTab(next);
    if (moveFocus) tabRefs.current[next]?.focus();
  }

  function onTabKeyDown(event: React.KeyboardEvent<HTMLButtonElement>, current: TabId): void {
    if (event.key === 'ArrowRight' || event.key === 'ArrowDown') {
      event.preventDefault();
      selectTab(current === 'toolbars' ? 'options' : 'toolbars', true);
    } else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') {
      event.preventDefault();
      selectTab(current === 'toolbars' ? 'options' : 'toolbars', true);
    } else if (event.key === 'Home') {
      event.preventDefault();
      selectTab(TABS[0], true);
    } else if (event.key === 'End') {
      event.preventDefault();
      selectTab(TABS[TABS.length - 1], true);
    }
  }

  function resetSelected(): void {
    if (selected === null || !selectedIsHidden) return;
    if (selected.kind === 'builtin') setConceptToolbarVisible(selected.id, true);
    else setCustomToolbarVisible(selected.id, true);
  }

  function resetAllToolbars(): void {
    resetConceptToolbarVisibility();
    resetCustomToolbarVisibility();
  }

  function openEditor(next: EditorState): void {
    if (document.activeElement instanceof HTMLElement) {
      editorReturnFocusRef.current = document.activeElement;
    }
    setEditorError(null);
    setEditor(next);
  }

  function openNew(): void {
    openEditor({ mode: 'new', name: '', tools: [] });
  }

  function openRename(): void {
    if (selectedCustom === null) return;
    openEditor({ mode: 'rename', id: selectedCustom.id, name: selectedCustom.name });
  }

  function openEditTools(): void {
    if (selectedCustom === null) return;
    openEditor({
      mode: 'tools',
      id: selectedCustom.id,
      name: selectedCustom.name,
      tools: [...selectedCustom.tools],
    });
  }

  function openDelete(): void {
    if (selectedCustom === null) return;
    openEditor({ mode: 'delete', id: selectedCustom.id, name: selectedCustom.name });
  }

  function changeEditorName(name: string): void {
    setEditor(current => {
      if (current === null) return current;
      if (current.mode === 'new') return { ...current, name };
      if (current.mode === 'rename') return { ...current, name };
      return current;
    });
    if (editorError !== null) setEditorError(null);
  }

  function toggleEditorTool(id: string): void {
    setEditor(current => {
      if (current === null) return current;
      if (current.mode !== 'new' && current.mode !== 'tools') return current;
      const tools = current.tools.includes(id)
        ? current.tools.filter(tool => tool !== id)
        : [...current.tools, id];
      return { ...current, tools };
    });
    if (editorError !== null) setEditorError(null);
  }

  function shiftEditorTool(id: string, direction: CustomToolbarToolMove): void {
    setEditor(current => {
      if (current === null) return current;
      if (current.mode !== 'new' && current.mode !== 'tools') return current;
      return { ...current, tools: moveEditorTool(current.tools, id, direction) };
    });
    if (editorError !== null) setEditorError(null);
  }

  function submitEditor(): void {
    if (editor === null) return;
    if (editor.mode === 'new') {
      const tools = orderedEditorTools(editor.tools);
      const result = createCustomToolbar(editor.name, tools);
      if (!result.ok) {
        setEditorError(result.error);
        return;
      }
      setSelected({ kind: 'custom', id: result.id });
      closeEditor();
      return;
    }
    if (editor.mode === 'tools') {
      const tools = orderedEditorTools(editor.tools);
      const result = setCustomToolbarTools(editor.id, tools);
      if (!result.ok) {
        setEditorError(result.error);
        return;
      }
      closeEditor();
      return;
    }
    if (editor.mode === 'rename') {
      const result = renameCustomToolbar(editor.id, editor.name);
      if (!result.ok) {
        setEditorError(result.error);
        return;
      }
      closeEditor();
      return;
    }
    const removed = deleteCustomToolbar(editor.id);
    if (!removed) {
      setEditorError('not_found');
      return;
    }
    if (selected?.kind === 'custom' && selected.id === editor.id) setSelected(null);
    closeEditor();
  }

  const orderedTools = editor !== null && (editor.mode === 'new' || editor.mode === 'tools')
    ? orderedEditorTools(editor.tools)
    : [];

  return (
    <div
      className="concept-toolbars-layer"
      onPointerDown={event => {
        if (event.target === event.currentTarget) closeConceptToolbarsDialog();
      }}
    >
      <section
        ref={dialogRef}
        className="concept-toolbars"
        role="dialog"
        aria-modal="true"
        aria-labelledby="concept-toolbars-title"
      >
        <header className="concept-toolbars__titlebar">
          <span className="concept-toolbars__title-icon" aria-hidden="true">
            <Icon name="menu" size={16} />
          </span>
          <h2 id="concept-toolbars-title" className="concept-toolbars__title">
            {t('concept.toolbars.title')}
          </h2>
          <button
            type="button"
            className="concept-toolbars__close-x"
            aria-label={t('concept.toolbars.close')}
            title={t('concept.toolbars.close')}
            onClick={closeConceptToolbarsDialog}
          >
            <Icon name="close" size={14} />
          </button>
        </header>

        <div className="concept-toolbars__tabs-shell">
          <div
            className="concept-toolbars__tablist"
            role="tablist"
            aria-label={t('concept.toolbars.title')}
          >
            {TABS.map(entry => (
              <button
                key={entry}
                ref={node => { tabRefs.current[entry] = node; }}
                type="button"
                role="tab"
                id={tabId(entry)}
                className={`concept-toolbars__tab${tab === entry ? ' is-active' : ''}`}
                aria-selected={tab === entry}
                aria-controls={panelId(entry)}
                tabIndex={tab === entry ? 0 : -1}
                onClick={() => selectTab(entry, false)}
                onKeyDown={event => onTabKeyDown(event, entry)}
              >
                {t(TAB_LABEL_KEYS[entry])}
              </button>
            ))}
          </div>

          <div
            className="concept-toolbars__tabpanel"
            role="tabpanel"
            id={panelId('toolbars')}
            aria-labelledby={tabId('toolbars')}
            hidden={tab !== 'toolbars'}
          >
            <ul className="concept-toolbars__list" aria-label={t('concept.toolbars.list_label')}>
              {CONCEPT_TOOLBAR_CHOICES.map(choice => {
                const checkboxId = `concept-toolbars-check-${choice.id}`;
                const rowSelected = selected?.kind === 'builtin' && selected.id === choice.id;
                return (
                  <li
                    key={choice.id}
                    className={`concept-toolbars__row${rowSelected ? ' is-selected' : ''}`}
                    onPointerDown={() => setSelected({ kind: 'builtin', id: choice.id })}
                  >
                    <input
                      id={checkboxId}
                      type="checkbox"
                      className="concept-toolbars__check"
                      checked={conceptToolbarVisible(choice.id)}
                      onFocus={() => setSelected({ kind: 'builtin', id: choice.id })}
                      onChange={event => {
                        setSelected({ kind: 'builtin', id: choice.id });
                        setConceptToolbarVisible(choice.id, event.target.checked);
                      }}
                    />
                    <label htmlFor={checkboxId} className="concept-toolbars__check-label">
                      {t(choice.labelKey)}
                    </label>
                  </li>
                );
              })}
              {custom.toolbars.map(toolbar => {
                const checkboxId = `concept-toolbars-check-${toolbar.id}`;
                const rowSelected = selected?.kind === 'custom' && selected.id === toolbar.id;
                return (
                  <li
                    key={toolbar.id}
                    className={`concept-toolbars__row${rowSelected ? ' is-selected' : ''}`}
                    onPointerDown={() => setSelected({ kind: 'custom', id: toolbar.id })}
                  >
                    <input
                      id={checkboxId}
                      type="checkbox"
                      className="concept-toolbars__check"
                      checked={isCustomToolbarVisible(toolbar.id)}
                      onFocus={() => setSelected({ kind: 'custom', id: toolbar.id })}
                      onChange={event => {
                        setSelected({ kind: 'custom', id: toolbar.id });
                        setCustomToolbarVisible(toolbar.id, event.target.checked);
                      }}
                    />
                    <label htmlFor={checkboxId} className="concept-toolbars__check-label">
                      {toolbar.name}
                    </label>
                  </li>
                );
              })}
            </ul>

            <div className="concept-toolbars__actions">
              <button
                type="button"
                className="concept-toolbars__button concept-toolbars__button--reset"
                title={t('concept.toolbars.reset_hint')}
                disabled={!selectedIsHidden}
                onClick={resetSelected}
              >
                {t('concept.toolbars.reset')}
              </button>
              <button
                type="button"
                className="concept-toolbars__button"
                onClick={resetAllToolbars}
              >
                {t('concept.toolbars.reset_all')}
              </button>
              <button
                type="button"
                className="concept-toolbars__button"
                onClick={openNew}
              >
                {t('concept.toolbars.new')}
              </button>
              <button
                type="button"
                className="concept-toolbars__button"
                title={canManageCustom ? undefined : t('concept.toolbars.select_custom_hint')}
                aria-describedby={canManageCustom ? undefined : 'concept-toolbars-custom-hint'}
                disabled={!canManageCustom}
                onClick={openRename}
              >
                {t('concept.toolbars.rename')}
              </button>
              <button
                type="button"
                className="concept-toolbars__button"
                title={canManageCustom ? undefined : t('concept.toolbars.select_custom_hint')}
                aria-describedby={canManageCustom ? undefined : 'concept-toolbars-custom-hint'}
                disabled={!canManageCustom}
                onClick={openEditTools}
              >
                {t('concept.toolbars.edit_tools')}
              </button>
              <button
                type="button"
                className="concept-toolbars__button"
                title={canManageCustom ? undefined : t('concept.toolbars.select_custom_hint')}
                aria-describedby={canManageCustom ? undefined : 'concept-toolbars-custom-hint'}
                disabled={!canManageCustom}
                onClick={openDelete}
              >
                {t('concept.toolbars.delete')}
              </button>
              <span id="concept-toolbars-custom-hint" className="sr-only">
                {t('concept.toolbars.select_custom_hint')}
              </span>
            </div>
          </div>

          <div
            className="concept-toolbars__tabpanel"
            role="tabpanel"
            id={panelId('options')}
            aria-labelledby={tabId('options')}
            hidden={tab !== 'options'}
          >
            <div className="concept-toolbars__options">
              <fieldset className="concept-toolbars__group">
                <legend>{t('concept.toolbars.options.icons')}</legend>
                <label className="concept-toolbars__option">
                  <input
                    type="radio"
                    name="concept-toolbars-icon-size"
                    value="small"
                    checked={!prefs.largeIcons}
                    onChange={() => setConceptToolbarLargeIcons(false)}
                  />
                  {t('concept.toolbars.options.small_icons')}
                </label>
                <label className="concept-toolbars__option">
                  <input
                    type="radio"
                    name="concept-toolbars-icon-size"
                    value="large"
                    checked={prefs.largeIcons}
                    onChange={() => setConceptToolbarLargeIcons(true)}
                  />
                  {t('concept.toolbars.options.large_icons')}
                </label>
              </fieldset>

              <label className="concept-toolbars__option">
                <input
                  type="checkbox"
                  checked={prefs.tooltips}
                  onChange={event => setConceptToolbarTooltips(event.target.checked)}
                />
                {t('concept.toolbars.options.tooltips')}
              </label>
            </div>
          </div>
        </div>

        <footer className="concept-toolbars__footer">
          <button
            type="button"
            className="concept-toolbars__button"
            onClick={closeConceptToolbarsDialog}
          >
            {t('concept.toolbars.close')}
          </button>
        </footer>
      </section>

      {editor !== null ? (
        <div
          className="concept-toolbars__modal-layer"
          onPointerDown={event => {
            if (event.target === event.currentTarget) closeEditor();
          }}
        >
          <section
            ref={editorRef}
            tabIndex={-1}
            className="concept-toolbars__modal"
            role="dialog"
            aria-modal="true"
            aria-labelledby="concept-toolbars-editor-title"
          >
            <h3 id="concept-toolbars-editor-title" className="concept-toolbars__modal-title">
              {editor.mode === 'new'
                ? t('concept.toolbars.new_title')
                : editor.mode === 'tools'
                  ? t('concept.toolbars.edit_tools_title')
                  : editor.mode === 'rename'
                    ? t('concept.toolbars.rename_title')
                    : t('concept.toolbars.delete_title')}
            </h3>

            {editor.mode === 'delete' ? (
              <p className="concept-toolbars__modal-text">
                {t('concept.toolbars.delete_message', { name: editor.name })}
              </p>
            ) : (
              <>
                {editor.mode === 'tools' ? null : (
                  <label className="concept-toolbars__field">
                    <span className="concept-toolbars__field-label">
                      {t('concept.toolbars.name_label')}
                    </span>
                    <input
                      ref={editorInputRef}
                      type="text"
                      className="concept-toolbars__input"
                      value={editor.name}
                      maxLength={64}
                      placeholder={t('concept.toolbars.name_placeholder')}
                      onChange={event => changeEditorName(event.target.value)}
                      onKeyDown={event => {
                        if (event.key === 'Enter') {
                          event.preventDefault();
                          submitEditor();
                        }
                      }}
                    />
                  </label>
                )}

                {editor.mode === 'new' || editor.mode === 'tools' ? (
                  <>
                    <fieldset className="concept-toolbars__tool-fieldset">
                      <legend>{t('concept.toolbars.tools_label')}</legend>
                      <p className="concept-toolbars__hint">{t('concept.toolbars.tools_hint')}</p>
                      <ul
                        className="concept-toolbars__tool-list"
                        aria-label={t('concept.toolbars.tools_label')}
                      >
                        {CONCEPT_CUSTOM_TOOLBAR_TOOLS.map(tool => (
                          <li key={tool.id}>
                            <label className="concept-toolbars__tool-option">
                              <input
                                type="checkbox"
                                checked={editor.tools.includes(tool.id)}
                                onChange={() => toggleEditorTool(tool.id)}
                              />
                              {itemLabel(t, tool.item)}
                            </label>
                          </li>
                        ))}
                      </ul>
                    </fieldset>
                    <fieldset className="concept-toolbars__tool-fieldset">
                      <legend>{t('concept.toolbars.order_label')}</legend>
                      <p className="concept-toolbars__hint">{t('concept.toolbars.order_hint')}</p>
                      {orderedTools.length === 0 ? (
                        <p className="concept-toolbars__hint">{t('concept.toolbars.order_empty')}</p>
                      ) : (
                        <ol
                          className="concept-toolbars__order-list"
                          aria-label={t('concept.toolbars.order_label')}
                        >
                          {orderedTools.map((id, index, list) => {
                            const item = customToolbarToolItem(id);
                            if (item === null) return null;
                            const label = itemLabel(t, item);
                            return (
                              <li key={id} className="concept-toolbars__order-row">
                                <span
                                  className="concept-toolbars__order-name"
                                  title={label}
                                >
                                  {label}
                                </span>
                                <button
                                  type="button"
                                  className="concept-toolbars__order-button"
                                  aria-label={`${t('concept.toolbars.move_up')} ${label}`}
                                  title={t('concept.toolbars.move_up')}
                                  disabled={index === 0}
                                  onClick={() => shiftEditorTool(id, 'up')}
                                >
                                  {t('concept.toolbars.move_up')}
                                </button>
                                <button
                                  type="button"
                                  className="concept-toolbars__order-button"
                                  aria-label={`${t('concept.toolbars.move_down')} ${label}`}
                                  title={t('concept.toolbars.move_down')}
                                  disabled={index === list.length - 1}
                                  onClick={() => shiftEditorTool(id, 'down')}
                                >
                                  {t('concept.toolbars.move_down')}
                                </button>
                              </li>
                            );
                          })}
                        </ol>
                      )}
                    </fieldset>
                  </>
                ) : null}
              </>
            )}

            {editorError !== null ? (
              <p className="concept-toolbars__error" role="alert">
                {customToolbarErrorText(t, editorError)}
              </p>
            ) : null}

            <div className="concept-toolbars__modal-actions">
              <button
                type="button"
                className="concept-toolbars__button"
                onClick={closeEditor}
              >
                {t('concept.toolbars.cancel')}
              </button>
              <button
                type="button"
                className="concept-toolbars__button"
                onClick={submitEditor}
              >
                {editor.mode === 'new'
                  ? t('concept.toolbars.create')
                  : editor.mode === 'tools'
                    ? t('concept.toolbars.save')
                    : editor.mode === 'rename'
                      ? t('concept.toolbars.save')
                      : t('concept.toolbars.delete_confirm')}
              </button>
            </div>
          </section>
        </div>
      ) : null}
    </div>
  );
}

/** The concept profile's chrome-local dialog host, mounted once by the shell. */
export function ConceptDialogs() {
  const open = useSyncExternalStore(
    subscribeConceptToolbarsDialog,
    conceptToolbarsDialogOpen,
    conceptToolbarsDialogOpen,
  );
  // A coalesced tray-position save must not be lost when the page hides or
  // this host unmounts; the cleanup removes both listeners and flushes once.
  useEffect(() => installConceptTrayPersistenceFlush(), []);
  // One portal for all four windows: Toolbars is gated here, while Preferences,
  // Model Info and Manage Trays subscribe to their own open flags and self-gate.
  // Keeping the portal unconditional means each window can open independently
  // and switching between them never remounts the host.
  return createPortal(
    <>
      {open ? <ConceptToolbarsDialog /> : null}
      <ConceptPreferencesDialog />
      <ConceptModelInfoDialog />
      <ConceptHelpDialog />
      <ConceptSectionPlaneDialog />
      <ManageTraysDialog />
      <ConceptFloatingTrays />
      <ConceptCustomTrays />
    </>,
    document.body,
  );
}
