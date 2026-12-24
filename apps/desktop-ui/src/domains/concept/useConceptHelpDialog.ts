// Shared state, store reads, effects and actions for the concept Help Center.
//
// This hook owns the category/search/selection/busy/error state, the focus
// refs plus the document identity guard, the Help Center deep-link and live
// shortcut store reads, the three effects (deep-link replacement, Escape plus
// focus restore, and the deep-link scroll) and every action (category
// navigation, entry keyboard navigation, selection and Run Tool through the
// shell's submit funnel). The window module renders the title bar, category
// sidebar, searchable list and detail panes from this single state owner; the
// catalog helpers stay pure and the hook adds no command, host call, storage or
// copy.
import { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import type { KeyboardEvent as ReactKeyboardEvent } from 'react';
import { useI18n, useShell } from '../../context.ts';
import {
  closeConceptHelpDialog,
  conceptHelpDialogCommand,
  subscribeConceptHelpDialog,
} from './help-dialog.ts';
import {
  CONCEPT_HELP_CATEGORIES,
  CONCEPT_HELP_ENTRIES,
  conceptHelpEntryShortcut,
  conceptHelpRunBlock,
  filterConceptHelpEntries,
  helpEntryNavigation,
} from './help.ts';
import type { ConceptHelpCategoryId, ConceptHelpEntry } from './help.ts';
import {
  shortcutOverridesSnapshot,
  subscribeConceptShortcuts,
} from './shortcut-overrides.ts';

export function useConceptHelpDialog() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const documentRef = useRef<string | null>(documentLabel);
  documentRef.current = documentLabel;
  const requestedCommand = useSyncExternalStore(
    subscribeConceptHelpDialog,
    conceptHelpDialogCommand,
    conceptHelpDialogCommand,
  );
  const [category, setCategory] = useState<ConceptHelpCategoryId>('all');
  const [query, setQuery] = useState('');
  const [selectedCommand, setSelectedCommand] = useState<string | null>(
    () => conceptHelpDialogCommand(),
  );
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const searchRef = useRef<HTMLInputElement>(null);
  const categoryRefs = useRef<Partial<Record<ConceptHelpCategoryId, HTMLButtonElement | null>>>({});
  const rowRefs = useRef<Map<string, HTMLButtonElement>>(new Map());
  const requestedRef = useRef<string | null>(requestedCommand);
  const busyRef = useRef(busy);
  busyRef.current = busy;
  const overrides = useSyncExternalStore(
    subscribeConceptShortcuts,
    shortcutOverridesSnapshot,
    shortcutOverridesSnapshot,
  );
  const rows = filterConceptHelpEntries(
    CONCEPT_HELP_ENTRIES,
    category,
    query,
    overrides,
    t,
  );
  const visibleCommands = rows.map(entry => entry.command);
  const selected: ConceptHelpEntry | null = rows.find(entry => entry.command === selectedCommand)
    ?? rows[0]
    ?? null;
  const selectedShortcut = selected === null
    ? null
    : conceptHelpEntryShortcut(selected.command, overrides);
  const selectedRowCommand = selected === null ? null : selected.command;
  const shellBusy = busy || shell.pending;
  const block = selected === null
    ? null
    : conceptHelpRunBlock(
      selected.command,
      shell.canCommand(selected.command),
      shellBusy,
      shell.documentOpen,
    );

  // A deep link accepted while the window is already open replaces the
  // selection and clears any category/search restriction.
  useEffect(() => {
    if (requestedCommand === requestedRef.current) return;
    requestedRef.current = requestedCommand;
    setCategory('all');
    setQuery('');
    setError(null);
    setSelectedCommand(requestedCommand);
  }, [requestedCommand]);

  useEffect(() => {
    const previous = document.activeElement;
    searchRef.current?.focus();
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing || busyRef.current) return;
      event.preventDefault();
      event.stopPropagation();
      closeConceptHelpDialog();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => {
      window.removeEventListener('keydown', onKeyDown, true);
      if (previous instanceof HTMLElement && previous.isConnected) previous.focus();
    };
  }, []);

  // Scroll the deep-linked tool into view without taking focus from the search
  // field; user searches and category changes keep their existing selection.
  useEffect(() => {
    if (
      requestedCommand === null
      || selectedRowCommand === null
      || selectedRowCommand !== requestedCommand
    ) {
      return;
    }
    rowRefs.current.get(selectedRowCommand)?.scrollIntoView?.({ block: 'nearest' });
  }, [requestedCommand, selectedRowCommand]);

  function chooseCategory(id: ConceptHelpCategoryId): void {
    setCategory(id);
    setError(null);
  }

  function focusCategory(index: number): void {
    const count = CONCEPT_HELP_CATEGORIES.length;
    const next = CONCEPT_HELP_CATEGORIES[(index + count) % count];
    chooseCategory(next.id);
    categoryRefs.current[next.id]?.focus();
  }

  function onCategoryKeyDown(event: ReactKeyboardEvent<HTMLButtonElement>, index: number): void {
    if (event.key === 'ArrowDown' || event.key === 'ArrowRight') {
      event.preventDefault();
      focusCategory(index + 1);
    } else if (event.key === 'ArrowUp' || event.key === 'ArrowLeft') {
      event.preventDefault();
      focusCategory(index - 1);
    } else if (event.key === 'Home') {
      event.preventDefault();
      focusCategory(0);
    } else if (event.key === 'End') {
      event.preventDefault();
      focusCategory(CONCEPT_HELP_CATEGORIES.length - 1);
    }
  }

  // ArrowUp/ArrowDown/Home/End move focus between the visible help entries
  // with edge clamping; Enter/Space stay native button clicks. Modified keys
  // and IME composition are left to the browser and the other controls.
  function entryKeyDown(event: ReactKeyboardEvent<HTMLButtonElement>, command: string): void {
    if (
      event.nativeEvent.isComposing
      || event.keyCode === 229
      || event.altKey
      || event.ctrlKey
      || event.metaKey
      || event.shiftKey
    ) {
      return;
    }
    // Navigate only the rows that really exist and can take focus, so a
    // disabled or detached row is skipped instead of becoming a dead target.
    const focusableCommands = visibleCommands.filter(candidate => {
      const node = rowRefs.current.get(candidate);
      return node !== undefined && node.isConnected && !node.disabled;
    });
    const navigation = helpEntryNavigation(focusableCommands, command, event.key);
    if (!navigation.handled) return;
    event.preventDefault();
    event.stopPropagation();
    if (navigation.target === null) return;
    const next = rowRefs.current.get(navigation.target);
    if (next !== undefined && next.isConnected && !next.disabled) next.focus();
  }

  function selectEntry(entry: ConceptHelpEntry): void {
    setSelectedCommand(entry.command);
    setError(null);
  }

  async function runSelected(): Promise<void> {
    const documentAtStart = documentRef.current;
    if (selected === null) return;
    const command = selected.command;
    if (conceptHelpRunBlock(
      command,
      shell.canCommand(command),
      busy || shell.pending,
      shell.documentOpen,
    ) !== null) return;
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(command);
    } catch (reason) {
      if (documentRef.current !== documentAtStart) {
        setBusy(false);
        return;
      }
      setError(t('concept.help.run_failed', {
        reason: reason instanceof Error ? reason.message : String(reason ?? ''),
      }));
      setBusy(false);
      return;
    }
    // A late result from an earlier document still releases the local busy
    // flag so the new document's Run Tool is not left locked; it writes no
    // error and never closes the Help window that now belongs elsewhere.
    if (documentRef.current !== documentAtStart) {
      setBusy(false);
      return;
    }
    setBusy(false);
    closeConceptHelpDialog();
  }

  return {
    t,
    category,
    query,
    setQuery,
    error,
    busy,
    searchRef,
    categoryRefs,
    rowRefs,
    overrides,
    rows,
    selected,
    selectedShortcut,
    block,
    chooseCategory,
    onCategoryKeyDown,
    entryKeyDown,
    selectEntry,
    runSelected,
  };
}
