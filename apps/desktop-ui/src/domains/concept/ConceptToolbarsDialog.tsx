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
  createCustomToolbar,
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
import { ToolbarsDialogList } from './ToolbarsDialogList.tsx';
import type { ToolbarsDialogSelection } from './ToolbarsDialogList.tsx';
import { ToolbarsDialogEditor } from './ToolbarsDialogEditor.tsx';
import type { ToolbarsDialogEditorState } from './ToolbarsDialogEditor.tsx';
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

type Selection = ToolbarsDialogSelection;
type EditorState = ToolbarsDialogEditorState;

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
  const builtinRows = CONCEPT_TOOLBAR_CHOICES.map(choice => ({
    id: choice.id,
    labelKey: choice.labelKey,
    visible: conceptToolbarVisible(choice.id),
  }));
  const customRows = custom.toolbars.map(toolbar => ({
    id: toolbar.id,
    name: toolbar.name,
    visible: isCustomToolbarVisible(toolbar.id),
  }));

  function selectBuiltinToolbar(id: ConceptToolbarId): void {
    setSelected({ kind: 'builtin', id });
  }

  function toggleBuiltinToolbar(id: ConceptToolbarId, checked: boolean): void {
    setSelected({ kind: 'builtin', id });
    setConceptToolbarVisible(id, checked);
  }

  function selectCustomToolbar(id: string): void {
    setSelected({ kind: 'custom', id });
  }

  function toggleCustomToolbar(id: string, checked: boolean): void {
    setSelected({ kind: 'custom', id });
    setCustomToolbarVisible(id, checked);
  }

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

  function onEditorNameKeyDown(event: React.KeyboardEvent<HTMLInputElement>): void {
    if (event.key === 'Enter') {
      event.preventDefault();
      submitEditor();
    }
  }

  function onEditorLayerPointerDown(event: React.PointerEvent<HTMLDivElement>): void {
    if (event.target === event.currentTarget) closeEditor();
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
