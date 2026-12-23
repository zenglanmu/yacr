// The Scenes panel's custom-name input and inline rename editor, split out of
// `ConceptScenesPanel.tsx` so the body keeps the read state, the one command
// funnel, restore settlement, playback, the row menu and the row keyboard.
// This module owns the name draft, the inline rename row/draft/problem state
// and their local handlers; every real write still goes through the body's
// one command funnel and every phrase comes from the existing scene catalog.
import { useState } from 'react';
import type { KeyboardEvent } from 'react';
import type { Translator } from '../../i18n.ts';
import {
  sceneRenameProblemText,
  sceneRenameValidationError,
} from './scenes-panel.ts';
import type { ScenePanelAction, SceneRenameProblem } from './scenes-panel.ts';
import type { SceneRow } from './scenes.ts';

interface ScenePanelRenameOptions {
  /** The panel translator; only the existing scene rename copy keys are read. */
  readonly t: Translator;
  /** The rows from the last fresh read; rename validation reads their names. */
  readonly scenes: readonly SceneRow[];
  /** The stored name of the active row, or null when unknown. */
  readonly active: string | null;
  /** Read at gesture time so the row rename gate matches the row keyboard. */
  readonly restoreDisabled: () => boolean;
  /** Close the row menu when the inline rename editor opens. */
  readonly setMenu: (menu: null) => void;
  /** Clear the inline delete confirmation when the rename editor opens. */
  readonly setConfirmDelete: (name: null) => void;
  /** Clear the panel action problem when the rename editor opens. */
  readonly setProblem: (problem: null) => void;
  /** Dispatch one real command through the body's one command funnel. */
  readonly submitAction: (kind: ScenePanelAction, rawName: string, rawTarget?: string) => boolean;
}

/**
 * The Scenes panel name draft and inline rename editor.
 *
 * The hook runs before the playback hook because the playback gate reads the
 * open editor; `restoreDisabled` and `submitAction` are passed as callbacks so
 * they are read at gesture time, after the body has derived them.
 */
export function useScenePanelRename({
  t,
  scenes,
  active,
  restoreDisabled,
  setMenu,
  setConfirmDelete,
  setProblem,
  submitAction,
}: ScenePanelRenameOptions) {
  const [name, setName] = useState('');
  const [renaming, setRenaming] = useState<string | null>(null);
  const [renameDraft, setRenameDraft] = useState('');
  const [renameProblem, setRenameProblem] = useState<SceneRenameProblem | null>(null);

  const resetRenameEditor = () => {
    setRenaming(null); setRenameDraft(''); setRenameProblem(null);
  };
  const resetEditors = () => {
    setName('');
    resetRenameEditor();
  };
  // The fresh read confirmed a rename: close its row only while it is still
  // the one being edited, then drop the draft after the active rekey.
  const finishRename = (fromName: string) => {
    setRenaming(previous => (previous === fromName ? null : previous));
    setRenameDraft('');
  };
  const saveNamed = () => {
    if (submitAction('save', name)) setName('');
  };
  const cancelRename = () => { setRenaming(null); setRenameDraft(''); setRenameProblem(null); };
  const submitRename = () => {
    if (renaming === null) return;
    const invalid = sceneRenameValidationError(
      renaming, renameDraft, scenes.map(scene => scene.name));
    if (invalid !== null) { setRenameProblem(invalid); return; }
    const target = renameDraft.trim();
    if (target === renaming) { cancelRename(); return; }
    if (submitAction('rename', renaming, target)) setRenameProblem(null);
  };
  const beginRename = (rowName: string) => {
    if (restoreDisabled()) return;
    setMenu(null);
    setProblem(null);
    setRenaming(rowName);
    setRenameDraft(rowName);
    setRenameProblem(null);
    setConfirmDelete(null);
  };
  // The bottom Rename control only opens the editor for a real active row; it
  // keeps its own guard and does not go through the row menu gate.
  const beginActiveRename = () => {
    if (active === null) return;
    setRenaming(active); setRenameDraft(active); setRenameProblem(null); setConfirmDelete(null); setProblem(null);
  };
  const changeRenameDraft = (raw: string) => {
    setRenameDraft(raw);
    setRenameProblem(null);
  };
  const renameKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'Enter') {
      event.preventDefault();
      submitRename();
    } else if (event.key === 'Escape') {
      event.preventDefault();
      cancelRename();
    }
  };
  const renameProblemText = renameProblem === null
    ? null
    : sceneRenameProblemText(t, renameProblem);

  return {
    name,
    setName,
    renaming,
    renameDraft,
    renameProblem,
    renameProblemText,
    saveNamed,
    cancelRename,
    submitRename,
    beginRename,
    beginActiveRename,
    changeRenameDraft,
    renameKeyDown,
    resetRenameEditor,
    resetEditors,
    finishRename,
  };
}
