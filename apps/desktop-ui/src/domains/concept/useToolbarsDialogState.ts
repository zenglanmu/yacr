// Shared state, store reads, effects and custom-toolbar actions for the
// Toolbars window. The window module keeps the tab page and editor markup;
// this hook owns the tab, selection, editor draft, focus refs, the Escape and
// focus effects, the derived toolbar rows and every store write so the
// window's DOM stays a direct render of one state owner.
import { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import type {
  KeyboardEvent as ReactKeyboardEvent,
  PointerEvent as ReactPointerEvent,
} from 'react';
import {
  CONCEPT_TOOLBAR_CHOICES,
  conceptToolbarPrefsSnapshot,
  conceptToolbarVisible,
  resetConceptToolbarVisibility,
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
import { closeConceptToolbarsDialog } from './dialogs.ts';
import type { ToolbarsDialogSelection } from './ToolbarsDialogList.tsx';
import type { ToolbarsDialogEditorState } from './ToolbarsDialogEditor.tsx';

export type ToolbarsDialogTabId = 'toolbars' | 'options';

export const TOOLBARS_DIALOG_TABS: readonly ToolbarsDialogTabId[] = ['toolbars', 'options'];

type Selection = ToolbarsDialogSelection;
type EditorState = ToolbarsDialogEditorState;

export function useToolbarsDialogState() {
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
  const [tab, setTab] = useState<ToolbarsDialogTabId>('toolbars');
  const [selected, setSelected] = useState<Selection | null>(null);
  const [editor, setEditor] = useState<EditorState | null>(null);
  const [editorError, setEditorError] = useState<CustomToolbarError | null>(null);
  const tabRefs = useRef<Record<ToolbarsDialogTabId, HTMLButtonElement | null>>({ toolbars: null, options: null });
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

  function selectTab(next: ToolbarsDialogTabId, moveFocus: boolean): void {
    setTab(next);
    if (moveFocus) tabRefs.current[next]?.focus();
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

  function onEditorNameKeyDown(event: ReactKeyboardEvent<HTMLInputElement>): void {
    if (event.key === 'Enter') {
      event.preventDefault();
      submitEditor();
    }
  }

  function onEditorLayerPointerDown(event: ReactPointerEvent<HTMLDivElement>): void {
    if (event.target === event.currentTarget) closeEditor();
  }

  return {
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
  };
}
