// Toolbars window: the two-tab page (toolbar list + options) opened from
// View > Toolbars. The checkbox list toggles the real toolbar surfaces through
// `toolbar-prefs.ts` and `custom-toolbars.ts`; the reset and display controls
// write the same stores immediately, so closing the window never discards a
// choice. New, Edit Tools, Rename and Delete edit the session-local custom
// toolbars; Reset and Reset All restore visibility without deleting a custom
// toolbar. The shared state, store reads, effects and actions live in
// `useToolbarsDialogState.ts`; this module renders the tab page and editor
// from that single state owner and hosts the concept dialog portal.
import React, { useEffect, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../../icons.tsx';
import { useI18n } from '../../context.ts';
import type { Translator } from '../../i18n.ts';
import {
  setConceptToolbarLargeIcons,
  setConceptToolbarTooltips,
} from './toolbar-prefs.ts';
import { orderedEditorTools } from './custom-toolbars.ts';
import type { CustomToolbarError } from './custom-toolbars.ts';
import {
  closeConceptToolbarsDialog,
  conceptToolbarsDialogOpen,
  subscribeConceptToolbarsDialog,
} from './dialogs.ts';
import { ToolbarsDialogList } from './ToolbarsDialogList.tsx';
import { ToolbarsDialogEditor } from './ToolbarsDialogEditor.tsx';
import {
  TOOLBARS_DIALOG_TABS as TABS,
  useToolbarsDialogState,
} from './useToolbarsDialogState.ts';
import type { ToolbarsDialogTabId } from './useToolbarsDialogState.ts';
import { ConceptPreferencesDialog } from './ConceptPreferencesDialog.tsx';
import { ConceptModelInfoDialog } from './ConceptModelInfoDialog.tsx';
import { ConceptHelpDialog } from './ConceptHelpDialog.tsx';
import { ConceptSectionPlaneDialog } from './ConceptSectionPlaneDialog.tsx';
import { ManageTraysDialog } from './ManageTraysDialog.tsx';
import { ConceptFloatingTrays } from './ConceptFloatingTrays.tsx';
import { ConceptCustomTrays } from './ConceptCustomTrays.tsx';
import { installConceptTrayPersistenceFlush } from './tray-layout.ts';
import './toolbars-dialog.css';

type TabId = ToolbarsDialogTabId;

const TAB_LABEL_KEYS: Readonly<Record<TabId, string>> = {
  toolbars: 'concept.toolbars.tab_toolbars',
  options: 'concept.toolbars.tab_options',
};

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

/**
 * The Toolbars window body. It renders the tab strip and both pages, binds the
 * tab arrow/Home/End keyboard handling, maps the editor error to catalog copy
 * and passes the state and callbacks returned by useToolbarsDialogState to the
 * list and editor views. The four state owners, five refs, two store
 * subscriptions, Escape/focus effects and every store write stay in that hook,
 * so this component keeps no local state of its own and reads no store
 * directly apart from the host's open flag.
 */
export function ConceptToolbarsDialog() {
  const { t } = useI18n();
  const {
    prefs,
    tab,
    selected,
    editor,
    editorError,
    tabRefs,
    dialogRef,
    editorRef,
    editorInputRef,
    selectedIsHidden,
    canManageCustom,
    builtinRows,
    customRows,
    selectBuiltinToolbar,
    toggleBuiltinToolbar,
    selectCustomToolbar,
    toggleCustomToolbar,
    selectTab,
    resetSelected,
    resetAllToolbars,
    openNew,
    openRename,
    openEditTools,
    openDelete,
    changeEditorName,
    toggleEditorTool,
    shiftEditorTool,
    submitEditor,
    onEditorNameKeyDown,
    onEditorLayerPointerDown,
    closeEditor,
  } = useToolbarsDialogState();

  const orderedTools = editor !== null && (editor.mode === 'new' || editor.mode === 'tools')
    ? orderedEditorTools(editor.tools)
    : [];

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
            <ToolbarsDialogList
              builtinRows={builtinRows}
              customRows={customRows}
              selected={selected}
              selectedIsHidden={selectedIsHidden}
              canManageCustom={canManageCustom}
              onSelectBuiltin={selectBuiltinToolbar}
              onToggleBuiltin={toggleBuiltinToolbar}
              onSelectCustom={selectCustomToolbar}
              onToggleCustom={toggleCustomToolbar}
              onResetSelected={resetSelected}
              onResetAll={resetAllToolbars}
              onNew={openNew}
              onRename={openRename}
              onEditTools={openEditTools}
              onDelete={openDelete}
            />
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
        <ToolbarsDialogEditor
          editor={editor}
          orderedTools={orderedTools}
          errorText={editorError !== null ? customToolbarErrorText(t, editorError) : null}
          editorRef={editorRef}
          inputRef={editorInputRef}
          onCancel={closeEditor}
          onSubmit={submitEditor}
          onNameChange={changeEditorName}
          onNameKeyDown={onEditorNameKeyDown}
          onToggleTool={toggleEditorTool}
          onMoveTool={shiftEditorTool}
          onLayerPointerDown={onEditorLayerPointerDown}
        />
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
