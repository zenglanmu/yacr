// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// Page Setup Manager (bare PAGESETUP).
//
// The Manager projects the drawing's real paper layouts and their stored page
// setups (`cad/page-setup.ts`) and the drawing's named page setups
// (`cad_page_setups`) in the official single `Page setups` list: a bound layout
// carries the official `*Layout1 (Name)*` label, an unbound one `*Layout1*`, and
// named entries their stored name.
// Only the actions this build can really perform are enabled:
//
// * `Set Current` switches to a layout (`SPACE #<id>`) or applies a named page
//   setup to the current layout and binds it (`PAGESETUP APPLY <name> <layout>`);
// * `New...` opens the New Page Setup dialog (name + `Start with`), whose OK
//   opens the Page Setup dialog prefilled from that base and captures the
//   result with `PAGESETUP SAVE <name> <layout>`;
// * `Modify...` opens the Page Setup dialog for the selected layout (typed
//   `PAGESETUP`, which clears the binding) or the selected named entry
//   (`PAGESETUP MODIFY`, which propagates to every bound layout);
// * `Import...` opens the `PSETUPIN LIST|FROM` flow;
// * right-click on a named entry offers the official `Set Current` / `Rename` /
//   `Delete` shortcut menu (`PAGESETUP RENAME` / `PAGESETUP DELETE`).
//
// Help and the "display when creating a new layout" preference stay disabled
// with a short neutral reason. The details group shows the real stored paper
// size and captured device name and uses the official `None` / `Not applicable`
// placeholders for the output-device fields this build does not model.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { ContextMenu } from './ContextMenu.tsx';
import type { ContextMenuItem, ContextMenuModel } from '../commands/context-menu.ts';
import { useI18n, useShell } from '../context.ts';
import { invoke } from '../host/invoke.ts';
import {
  initialPageSetupManagerSelection,
  pageSetupDeleteCommand,
  pageSetupImportCommand,
  pageSetupImportConflicts,
  pageSetupImportListCommand,
  pageSetupLibraryDraft,
  pageSetupLibraryEntry,
  pageSetupLibraryLabel,
  pageSetupLibraryNameToken,
  newPageSetupInitialDraft,
  pageSetupManagerModel,
  pageSetupManagerRows,
  pageSetupRenameCommand,
  pageSetupSetCurrentCommand,
} from '../cad/page-setup.ts';
import {
  pageSetupApplyCommand,
  pageSetupBindingCurrentSetup,
  pageSetupBindingItems,
  pageSetupDetailsWithNamedPlotNames,
  pageSetupNamedPlotNames,
  pageSetupNamedSetCurrentCommand,
  readPageSetupBindingState,
} from '../cad/page-setup-binding.ts';
import type {
  NewPageSetupBase,
  PageSetupDraft,
  PageSetupImportState,
  PageSetupLibrary,
  PageSetupManagerItem,
  PageSetupManagerRow,
} from '../cad/page-setup.ts';
import type { PageSetupBinding, PageSetupNamedPlotNames } from '../cad/page-setup-binding.ts';
import { NewPageSetupDialog } from './NewPageSetupDialog.tsx';
import { PageSetupDialog } from './PageSetupDialog.tsx';
import './page-setup.css';

export interface PageSetupManagerDialogProps {
  readonly onClose: () => void;
}

interface ManagerMenuState {
  readonly item: PageSetupManagerItem;
  readonly x: number;
  readonly y: number;
  readonly model: ContextMenuModel;
}

interface EditingState {
  readonly kind: 'layout' | 'new' | 'named';
  readonly layout: string;
  readonly setupName: string | null;
  readonly initialDraft: PageSetupDraft | null;
  readonly initialPlotType: string | null;
}

const FOCUSABLE = [
  'button:not([disabled])',
  '[href]',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

function menuItem(
  id: string,
  key: string,
  enabled: boolean,
  pendingKey: string | null,
): ContextMenuItem {
  return pendingKey === null
    ? { id, key, command: null, enabled }
    : { id, key, command: null, enabled, pendingKey };
}

export function PageSetupManagerDialog({ onClose }: PageSetupManagerDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const [selectedId, setSelectedId] = useState<number | null>(
    () => initialPageSetupManagerSelection(shell.status),
  );
  const [editing, setEditing] = useState<EditingState | null>(null);
  const [newOpen, setNewOpen] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // The drawing's named page setups: `null` until the host read answers (or when
  // the carrier has no such lane, which the model reports as unavailable).
  const [library, setLibrary] = useState<PageSetupLibrary | null>(null);
  const [bindings, setBindings] = useState<readonly PageSetupBinding[]>([]);
  const [namedPlotNames, setNamedPlotNames] = useState<readonly PageSetupNamedPlotNames[]>([]);
  const [importState, setImportState] = useState<PageSetupImportState | null>(null);
  const [selectedSetup, setSelectedSetup] = useState<string | null>(null);
  const [importOpen, setImportOpen] = useState(false);
  const [importPath, setImportPath] = useState('');
  const [importSelected, setImportSelected] = useState<string[]>([]);
  const [importConflict, setImportConflict] = useState<string[] | null>(null);
  const [importNotice, setImportNotice] = useState<string | null>(null);
  // The compact name prompt: `rename` renames the selected named entry and
  // `delete` confirms its removal (`New...` has its own dialog).
  const [prompt, setPrompt] = useState<
    { readonly kind: 'rename' | 'delete'; readonly from: string; readonly value: string } | null
  >(null);
  const [menu, setMenu] = useState<ManagerMenuState | null>(null);
  const [busy, setBusy] = useState(false);
  const sectionRef = useRef<HTMLElement | null>(null);
  const importRef = useRef<HTMLElement | null>(null);
  const importPreviousFocusRef = useRef<HTMLElement | null>(null);
  const menuAnchorRef = useRef<HTMLElement | null>(null);
  const previousFocusRef = useRef<HTMLElement | null>(null);
  const mountedRef = useRef(true);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;
  const model = useMemo(
    () => pageSetupManagerModel(shell.status, selectedId, library, selectedSetup),
    [shell.status?.layouts, shell.status?.activeSpace, shell.status?.documentLabel, shell.status?.loading, selectedId, library, selectedSetup],
  );
  const currentSetupName = useMemo(
    () => pageSetupBindingCurrentSetup(shell.status, bindings),
    [shell.status?.layouts, shell.status?.activeSpace, shell.status?.documentLabel, shell.status?.loading, bindings],
  );
  const boundItems = useMemo(
    () => pageSetupBindingItems(model.items, currentSetupName, bindings),
    [model.items, currentSetupName, bindings],
  );
  const selectedItem = useMemo(
    () => model.selectedItem === null
      ? null
      : boundItems.find(item => item.key === model.selectedItem?.key) ?? model.selectedItem,
    [model.selectedItem, boundItems],
  );
  const selectedNamedNames = useMemo(
    () => selectedItem !== null && selectedItem.kind === 'named'
      ? pageSetupNamedPlotNames(namedPlotNames, selectedItem.name)
      : null,
    [selectedItem, namedPlotNames],
  );
  const details = useMemo(
    () => pageSetupDetailsWithNamedPlotNames(model.details, selectedNamedNames),
    [model.details, selectedNamedNames],
  );

  useEffect(() => {
    const rows = pageSetupManagerRows(shell.status);
    if (selectedId !== null && rows.some(row => row.id === selectedId)) return;
    const fallback = initialPageSetupManagerSelection(shell.status);
    if (selectedId !== fallback) setSelectedId(fallback);
  }, [shell.status?.layouts, shell.status?.activeSpace, shell.status?.documentLabel, shell.status?.loading, selectedId]);

  // A named selection that the refreshed library no longer carries falls back
  // to the layout selection instead of keeping a stale highlight.
  useEffect(() => {
    if (selectedSetup === null || library === null) return;
    if (pageSetupLibraryEntry(library, selectedSetup) !== null) return;
    setSelectedSetup(null);
  }, [library, selectedSetup]);

  useEffect(() => {
    previousFocusRef.current = document.activeElement instanceof HTMLElement
      ? document.activeElement
      : null;
    sectionRef.current?.focus?.({ preventScroll: true });
    return () => {
      const target = previousFocusRef.current;
      if (target && target.isConnected !== false) target.focus?.({ preventScroll: true });
    };
  }, []);

  // The library read is one wire call; a carrier without the lane refuses with
  // its own `unsupported-runtime: pageSetups`, which leaves `library` null and
  // the list reports the library as unavailable. A refusal is not a fake empty list.
  useEffect(() => {
    mountedRef.current = true;
    void refreshLibrary();
    return () => { mountedRef.current = false; };
  }, []);

  async function refreshLibrary(): Promise<PageSetupLibrary | null> {
    try {
      const answer = await readPageSetupBindingState(invoke);
      if (mountedRef.current) {
        setLibrary(answer.library);
        setImportState(answer.library.import ?? null);
        setBindings(answer.bindings);
        setNamedPlotNames(answer.namedPlotNames);
      }
      return answer.library;
    } catch {
      if (mountedRef.current) {
        setLibrary(null);
        setImportState(null);
        setBindings([]);
        setNamedPlotNames([]);
      }
      return null;
    }
  }

  /** Dispatch one real `PAGESETUP …` line and re-read the library afterwards. */
  async function dispatch(line: string | null): Promise<boolean> {
    if (line === null || busy) return false;
    setBusy(true);
    setError(null);
    try {
      await invoke('cad_command', { command: line });
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : String(failure ?? ''));
      setBusy(false);
      return false;
    }
    // The desktop applies a queued command on its next owner tick, so the read
    // is repeated once instead of trusting the queue acknowledgement.
    setTimeout(() => { if (mountedRef.current) void refreshLibrary(); }, 200);
    setBusy(false);
    return true;
  }

  /** The Manager owns the modal until a command/read settles. */
  function requestClose(): void {
    if (busy) return;
    onClose();
  }

  function startPrompt(kind: 'rename' | 'delete', from = '', value = ''): void {
    if (busy) return;
    setError(null);
    setMenu(null);
    setPrompt({ kind, from, value });
  }

  /** Select one list entry without changing what it points at. */
  function selectItem(item: PageSetupManagerItem): void {
    if (busy) return;
    setError(null);
    setMenu(null);
    if (item.kind === 'layout' && item.layoutId !== null) {
      setSelectedId(item.layoutId);
      setSelectedSetup(null);
    } else {
      setSelectedSetup(item.name);
    }
  }

  function setCurrentPendingKey(item: PageSetupManagerItem): string | null {
    if (item.kind === 'named') {
      return model.currentLayout.kind === 'paper' && model.currentLayout.name !== null
        ? null
        : 'page_setup_manager.pending.set_current_no_layout';
    }
    if (item.current) return 'page_setup_manager.pending.set_current_current';
    if (!item.supported) return 'page_setup_manager.pending.set_current';
    return null;
  }

  function openRowMenu(item: PageSetupManagerItem, event: React.MouseEvent<HTMLButtonElement>): void {
    event.preventDefault();
    event.stopPropagation();
    if (busy) return;
    menuAnchorRef.current = event.currentTarget;
    selectItem(item);
    const setCurrentPending = setCurrentPendingKey(item);
    const named = item.kind === 'named';
    const menuModel: ContextMenuModel = {
      sections: [{
        id: 'page-setup',
        items: [
          menuItem('setCurrent', 'page_setup_manager.set_current', setCurrentPending === null, setCurrentPending),
          menuItem('rename', 'page_setup_manager.named.rename', named, named ? null : 'page_setup_manager.pending.rename_layout'),
          menuItem('delete', 'page_setup_manager.named.delete', named, named ? null : 'page_setup_manager.pending.delete_layout'),
        ],
      }],
    };
    setMenu({ item, x: event.clientX, y: event.clientY, model: menuModel });
  }

  function runRowMenu(action: ContextMenuItem): void {
    if (busy) return;
    const open = menu;
    setMenu(null);
    if (open === null) return;
    const target = open.item;
    selectItem(target);
    if (action.id === 'setCurrent') {
      if (target.kind === 'named' && target.entry !== null) {
        const line = model.currentLayout.kind === 'paper' && model.currentLayout.name !== null
          ? pageSetupApplyCommand(target.name, model.currentLayout.name)
          : null;
        if (line !== null) void dispatch(line);
        return;
      }
      const row: PageSetupManagerRow | null = target.layoutId === null
        ? null
        : model.rows.find(candidate => candidate.id === target.layoutId) ?? null;
      const line = pageSetupSetCurrentCommand(row);
      if (line !== null && shell.canCommand(line)) shell.runCommand(line);
      return;
    }
    if (target.kind !== 'named') return;
    if (action.id === 'rename') startPrompt('rename', target.name, target.name);
    if (action.id === 'delete') startPrompt('delete', target.name);
  }

  /** Poll `cad_page_setups` until the request revision settles (or times out). */
  async function pollImport(beforeRevision: number): Promise<PageSetupImportState | null> {
    for (let attempt = 0; attempt < 80; attempt += 1) {
      await new Promise(resolve => setTimeout(resolve, 100));
      if (!mountedRef.current) return null;
      const answer = await refreshLibrary();
      const current = answer?.import ?? null;
      if (current !== null && !current.active && current.revision > beforeRevision) {
        return current;
      }
    }
    return null;
  }

  /** Dispatch one import/list line and wait for the host state to settle. */
  async function dispatchImportLine(line: string): Promise<PageSetupImportState | null> {
    if (busy) return null;
    const beforeRevision = importState?.revision ?? 0;
    setBusy(true);
    setError(null);
    setImportNotice(null);
    try {
      await invoke('cad_command', { command: line });
    } catch (failure) {
      if (mountedRef.current) setError(failure instanceof Error ? failure.message : String(failure ?? ''));
      if (mountedRef.current) setBusy(false);
      return null;
    }
    const settled = await pollImport(beforeRevision);
    if (!mountedRef.current) return null;
    setBusy(false);
    if (settled === null) setError(t('page_setup_manager.import.timeout'));
    return settled;
  }

  async function loadImportSource(): Promise<void> {
    const line = pageSetupImportListCommand(importPath);
    if (line === null) {
      setError(t('page_setup_manager.import.path_invalid'));
      return;
    }
    const state = await dispatchImportLine(line);
    if (state === null) return;
    setImportConflict(null);
    if (state.error !== null) {
      setImportSelected([]);
      return;
    }
    setImportSelected(state.setups.map(setup => setup.name));
  }

  function closeImport(): void {
    if (busy) return;
    setImportOpen(false);
    setImportConflict(null);
    const target = importPreviousFocusRef.current;
    importPreviousFocusRef.current = null;
    if (target && target.isConnected !== false) target.focus?.({ preventScroll: true });
  }

  function beginImport(): void {
    if (busy) return;
    importPreviousFocusRef.current = document.activeElement instanceof HTMLElement
      ? document.activeElement
      : null;
    setImportOpen(true);
    setImportPath('');
    setImportSelected([]);
    setImportConflict(null);
    setImportNotice(null);
    setError(null);
  }

  const selectedImportEntries = (importState?.setups ?? [])
    .filter(setup => importSelected.includes(setup.name));
  const selectedImportNames = selectedImportEntries.map(setup => setup.name);

  function confirmImport(): void {
    if (busy) return;
    if (selectedImportNames.length === 0) {
      setError(t('page_setup_manager.import.no_selection'));
      return;
    }
    const conflicts = pageSetupImportConflicts(selectedImportEntries, library);
    if (conflicts.length > 0) {
      setImportConflict([...conflicts]);
      return;
    }
    void submitImport(false);
  }

  async function submitImport(redefine: boolean): Promise<void> {
    const sourcePath = importState?.sourcePath ?? importPath;
    const line = pageSetupImportCommand(sourcePath, selectedImportNames, redefine);
    if (line === null) {
      setError(t('page_setup_manager.import.path_invalid'));
      return;
    }
    const state = await dispatchImportLine(line);
    if (state === null || state.error !== null) return;
    if (state.applied) {
      setImportConflict(null);
      setImportSelected([]);
      setImportNotice(t('page_setup_manager.import.done', {
        added: String(state.imported.length),
        redefined: String(state.redefined.length),
      }));
    }
  }

  async function submitPrompt(): Promise<void> {
    if (prompt === null || busy) return;
    const typed = prompt.value.trim();
    if (prompt.kind === 'delete') {
      const removed = await dispatch(pageSetupDeleteCommand(prompt.from));
      if (removed) {
        setPrompt(null);
        setSelectedSetup(current => (current === prompt.from ? null : current));
      }
      return;
    }
    if (pageSetupLibraryNameToken(typed) === null) {
      setError(t('page_setup_manager.named.name_invalid'));
      return;
    }
    const line = pageSetupRenameCommand(prompt.from, typed);
    if (line === null) {
      setError(t('page_setup_manager.named.name_invalid'));
      return;
    }
    if (await dispatch(line)) {
      setPrompt(null);
      setSelectedSetup(typed);
    }
  }

  useEffect(() => {
    if (editing !== null || newOpen || menu !== null) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      if (busy) return;
      if (importOpen) {
        closeImport();
        return;
      }
      if (prompt !== null) {
        setPrompt(null);
        return;
      }
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [editing, importOpen, menu, newOpen, onClose, prompt, busy]);

  // Focus stays inside the top-most Manager surface: the import dialog when it
  // is open, otherwise the Manager itself. Nested dialogs own their own trap.
  useEffect(() => {
    if (editing !== null || newOpen || menu !== null) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Tab' || event.isComposing) return;
      const node = importOpen ? importRef.current : sectionRef.current;
      if (!node) return;
      const focusable = Array.from(node.querySelectorAll<HTMLElement>(FOCUSABLE))
        .filter(element => element.getClientRects().length > 0);
      if (focusable.length === 0) {
        event.preventDefault();
        node.focus();
        return;
      }
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      const active = document.activeElement;
      const inside = active !== null && node.contains(active);
      if (event.shiftKey && (!inside || active === first)) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && (!inside || active === last)) {
        event.preventDefault();
        first.focus();
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [editing, newOpen, menu, importOpen]);

  const namedSelection = selectedItem !== null && selectedItem.kind === 'named' ? selectedItem : null;
  const namedSetCurrent = namedSelection === null
    ? null
    : pageSetupNamedSetCurrentCommand(
        namedSelection.name,
        model.currentLayout.kind === 'paper' ? model.currentLayout.name : null,
      );
  const setCurrentCommand = namedSelection !== null ? namedSetCurrent : model.buttons.setCurrent.command;
  const setCurrentBlockedKey = namedSelection !== null
    ? namedSetCurrent !== null
      ? null
      : model.currentLayout.kind === 'paper' && model.currentLayout.name !== null
        ? 'page_setup_manager.pending.set_current'
        : 'page_setup_manager.pending.set_current_no_layout'
    : model.buttons.setCurrent.pendingKey;
  const setCurrentAdmitted = setCurrentCommand !== null && shell.canCommand(setCurrentCommand);
  const setCurrentEnabled = setCurrentCommand !== null && setCurrentAdmitted;
  const setCurrentTitle = busy
    ? t('linux.busy')
    : setCurrentBlockedKey !== null
      ? t(setCurrentBlockedKey)
      : setCurrentCommand !== null && !setCurrentAdmitted
        ? t('command.unsupported', {
            command: namedSelection !== null ? 'PAGESETUP' : 'SPACE',
          })
        : undefined;
  const modifyEnabled = namedSelection !== null || model.buttons.modify.enabled;
  const modifyPendingKey = namedSelection !== null ? null : model.buttons.modify.pendingKey;
  const currentLayoutLabel = model.currentLayout.kind === 'model'
    ? t('layout.tab.model')
    : model.currentLayout.name ?? t('page_setup_manager.current_layout_none');

  function setCurrent() {
    if (busy || !setCurrentEnabled || setCurrentCommand === null) return;
    setError(null);
    if (namedSelection !== null) {
      void dispatch(setCurrentCommand);
    } else {
      shell.runCommand(setCurrentCommand);
    }
  }

  function modify() {
    if (busy || !modifyEnabled) return;
    setError(null);
    if (namedSelection !== null) {
      const entry = namedSelection.entry;
      if (entry === null) return;
      setEditing({
        kind: 'named',
        layout: model.captureLayout ?? '',
        setupName: namedSelection.name,
        initialDraft: pageSetupLibraryDraft(entry), initialPlotType: entry.plotType,
      });
      return;
    }
    if (model.selected === null) return;
    setEditing({
      kind: 'layout',
      layout: model.selected.name,
      setupName: null,
      initialDraft: null, initialPlotType: null,
    });
  }

  function openNewPageSetup(): void {
    if (busy || !model.buttons.create.enabled) return;
    setError(null);
    setMenu(null);
    setPrompt(null);
    setNewOpen(true);
  }

  function createNamedSetup(name: string, base: NewPageSetupBase): void {
    const targetLayout = model.captureLayout;
    if (targetLayout === null) return;
    setError(null);
    setNewOpen(false);
    setEditing({
      kind: 'new',
      layout: targetLayout,
      setupName: name,
      initialDraft: newPageSetupInitialDraft(shell.status, library, base, targetLayout),
      initialPlotType: base.kind === 'named' ? (pageSetupLibraryEntry(library, base.entryName)?.plotType ?? null) : null,
    });
  }

  /** Refresh the named library after a new setup was written and saved. */
  function finishNewSetup(name: string): void {
    setEditing(null);
    setTimeout(() => {
      if (!mountedRef.current) return;
      void refreshLibrary().then(answer => {
        if (!mountedRef.current || answer === null) return;
        if (pageSetupLibraryEntry(answer, name) !== null) setSelectedSetup(name);
      });
    }, 200);
  }

  /** Refresh the library and bindings after a named setup was modified. */
  function finishNamedModify(name: string): void {
    setTimeout(() => {
      if (!mountedRef.current) return;
      void refreshLibrary().then(answer => {
        if (!mountedRef.current || answer === null) return;
        if (pageSetupLibraryEntry(answer, name) !== null) setSelectedSetup(name);
      });
    }, 200);
  }

  const editingNamed = editing !== null && editing.kind === 'named' && editing.setupName !== null
    ? pageSetupNamedPlotNames(namedPlotNames, editing.setupName)
    : null;

  return (
    <>
      {createPortal(
        <div
          className="page-setup__backdrop"
          onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}
        >
          <section
            ref={sectionRef}
            tabIndex={-1}
            className="page-setup page-setup-manager"
            role="dialog"
            aria-modal="true"
            aria-labelledby="page-setup-manager-heading"
            aria-busy={busy || undefined}
            data-testid="page-setup-manager"
          >
            <header className="page-setup__head">
              <h2 id="page-setup-manager-heading">
                <Icon name="printer" size={15} />{t('page_setup_manager.title')}
              </h2>
              <IconButton
                icon="close"
                size="xs"
                label={t('dialog.options.close')}
                disabled={busy}
                onClick={requestClose}
              />
            </header>
            <div className="page-setup__body">
              <div className="page-setup-manager__current">
                <span className="page-setup-manager__layout-icon" aria-hidden="true">
                  <Icon name="drawing" size={28} />
                </span>
                <span className="page-setup-manager__current-label">
                  {t('page_setup_manager.current_layout')}
                </span>
                <span
                  className="page-setup-manager__current-name"
                  title={currentLayoutLabel}
                  data-testid="page-setup-manager-current"
                >
                  {currentLayoutLabel}
                </span>
              </div>
              <fieldset className="page-setup-manager__group">
                <legend
                  id="page-setup-manager-setups-heading"
                  className="page-setup-manager__legend"
                >
                  {t('page_setup_manager.page_setups')}
                </legend>
                <p className="page-setup-manager__current-setup">
                  <span>{t('page_setup_manager.current_page_setup')}</span>
                  <span
                    className="page-setup-manager__value"
                    title={currentSetupName ?? t('page_setup_manager.none')}
                    data-testid="page-setup-manager-current-setup"
                  >
                    {currentSetupName ?? t('page_setup_manager.none')}
                  </span>
                </p>
                <div className="page-setup-manager__layout">
                  <div className="page-setup-manager__list-wrap">
                    {boundItems.length === 0 ? (
                      <p className="page-setup__notice" role="status">
                        {hasDocument
                          ? t('page_setup_manager.empty')
                          : shell.status?.loading
                            ? t('plot_dialog.loading')
                            : t('page_setup.no_document')}
                      </p>
                    ) : (
                      <ul className="page-setup__list page-setup-manager__list" role="list">
                        {boundItems.map(item => (
                          <li key={item.key}>
                            <button
                              type="button"
                              className={[
                                'page-setup__row',
                                item.key === selectedItem?.key ? 'is-selected' : '',
                              ].filter(Boolean).join(' ')}
                              aria-pressed={item.key === selectedItem?.key}
                              aria-current={item.current ? 'true' : undefined}
                              data-layout-id={item.kind === 'layout' && item.layoutId !== null
                                ? item.layoutId
                                : undefined}
                              data-layout-name={item.kind === 'layout' ? item.name : undefined}
                              data-page-setup-name={item.kind === 'named' ? item.name : undefined}
                              onClick={() => { selectItem(item); }}
                              onContextMenu={event => { openRowMenu(item, event); }}
                            >
                              <span className="page-setup__row-name" title={item.label}>{item.label}</span>
                            </button>
                          </li>
                        ))}
                      </ul>
                    )}
                    {hasDocument && !model.named.available ? (
                      <p className="page-setup__notice" role="status">
                        {t('page_setup_manager.named.unavailable')}
                      </p>
                    ) : null}
                  </div>
                  <div className="page-setup-manager__buttons">
                    <Button
                      size="sm"
                      disabled={!setCurrentEnabled || busy}
                      title={setCurrentTitle}
                      onClick={setCurrent}
                    >
                      {t('page_setup_manager.set_current')}
                    </Button>
                    <Button
                      size="sm"
                      disabled={!model.buttons.create.enabled || busy}
                      title={busy
                        ? t('linux.busy')
                        : model.buttons.create.pendingKey !== null
                          ? t(model.buttons.create.pendingKey)
                          : undefined}
                      onClick={openNewPageSetup}
                    >
                      {t('page_setup_manager.new')}
                    </Button>
                    <Button
                      size="sm"
                      disabled={!modifyEnabled || busy}
                      title={busy
                        ? t('linux.busy')
                        : modifyPendingKey !== null
                          ? t(modifyPendingKey)
                          : undefined}
                      onClick={modify}
                    >
                      {t('page_setup_manager.modify')}
                    </Button>
                    <Button
                      size="sm"
                      disabled={!model.buttons.importSetup.enabled || busy}
                      title={busy
                        ? t('linux.busy')
                        : model.buttons.importSetup.pendingKey !== null
                          ? t(model.buttons.importSetup.pendingKey)
                          : undefined}
                      onClick={beginImport}
                    >
                      {t('page_setup_manager.import')}
                    </Button>
                  </div>
                </div>
                {prompt !== null ? (
                  <form
                    className="page-setup-manager__prompt"
                    onSubmit={event => { event.preventDefault(); void submitPrompt(); }}
                    onKeyDown={event => {
                      if (event.key !== 'Escape' || event.nativeEvent.isComposing) return;
                      event.preventDefault();
                      event.stopPropagation();
                      if (busy) return;
                      setPrompt(null);
                    }}
                    data-testid="page-setup-manager-prompt"
                    data-prompt={prompt.kind}
                  >
                    {prompt.kind === 'delete' ? (
                      <p className="page-setup-manager__prompt-text" role="alert">
                        {t('page_setup_manager.named.delete_confirm', { name: prompt.from })}
                      </p>
                    ) : (
                      <label className="page-setup-manager__prompt-field">
                        <span>{t('page_setup_manager.named.rename_to')}</span>
                        <input
                          type="text"
                          value={prompt.value}
                          autoFocus
                          disabled={busy}
                          onChange={event => setPrompt(current => current === null
                            ? current
                            : { ...current, value: event.target.value })}
                        />
                      </label>
                    )}
                    <div className="page-setup-manager__buttons page-setup-manager__buttons--row">
                      <Button type="submit" size="sm" disabled={busy}>
                        {t('page_setup_manager.named.confirm')}
                      </Button>
                      <Button size="sm" type="button" disabled={busy} onClick={() => setPrompt(null)}>
                        {t('page_setup_manager.named.cancel')}
                      </Button>
                    </div>
                  </form>
                ) : null}
              </fieldset>
              <fieldset className="page-setup-manager__group">
                <legend
                  id="page-setup-manager-details-heading"
                  className="page-setup-manager__legend"
                >
                  {t('page_setup_manager.details')}
                </legend>
                {selectedItem === null ? (
                  <p className="page-setup__notice">{t('page_setup_manager.no_selection')}</p>
                ) : (
                  <dl className="page-setup-manager__details">
                    {details.map(detail => (
                      <div key={detail.id} className="page-setup-manager__detail">
                        <dt>{t(detail.labelKey)}</dt>
                        <dd data-testid={`page-setup-manager-detail-${detail.id}`}>
                          {detail.valueKey !== null ? t(detail.valueKey) : detail.value ?? ''}
                        </dd>
                      </div>
                    ))}
                  </dl>
                )}
              </fieldset>
              {error !== null ? <p className="page-setup__error" role="alert">{error}</p> : null}
            </div>
            <footer className="page-setup__footer page-setup-manager__footer">
              <label
                className="page-setup-manager__display"
                title={t(model.displayWhenCreatingNewLayout.pendingKey)}
              >
                <input type="checkbox" disabled data-pending="true" />
                <span>{t('page_setup_manager.display_new_layout')}</span>
              </label>
              <span className="page-setup-manager__spacer" />
              <Button
                size="sm"
                variant="solid"
                disabled={!model.buttons.close.enabled || busy}
                title={busy ? t('linux.busy') : undefined}
                onClick={requestClose}
              >
                {t('page_setup_manager.close')}
              </Button>
              <Button
                size="sm"
                disabled={!model.buttons.help.enabled}
                title={model.buttons.help.pendingKey !== null
                  ? t(model.buttons.help.pendingKey)
                  : undefined}
              >
                {t('page_setup_manager.help')}
              </Button>
            </footer>
          </section>
        </div>,
        document.body,
      )}
      {menu !== null ? (
        <ContextMenu
          menu={menu.model}
          anchor={{ x: menu.x, y: menu.y }}
          onRun={runRowMenu}
          onDismiss={options => {
            setMenu(null);
            if (options.restoreFocus) menuAnchorRef.current?.focus?.({ preventScroll: true });
          }}
        />
      ) : null}
      {importOpen ? createPortal(
        <div
          className="page-setup__backdrop page-setup__backdrop--nested"
          onPointerDown={event => { if (event.target === event.currentTarget) closeImport(); }}
        >
          <section
            ref={importRef}
            tabIndex={-1}
            className="page-setup page-setup-import"
            role="dialog"
            aria-modal="true"
            aria-labelledby="page-setup-manager-import-heading"
            aria-busy={busy || undefined}
            data-testid="page-setup-manager-import"
          >
            <header className="page-setup__head">
              <h2 id="page-setup-manager-import-heading">
                <Icon name="printer" size={15} />{t('page_setup_manager.import.heading')}
              </h2>
              <IconButton
                icon="close"
                size="xs"
                label={t('page_setup_manager.named.cancel')}
                disabled={busy}
                onClick={closeImport}
              />
            </header>
            <div className="page-setup__body page-setup-import__body">
              <label className="page-setup-manager__prompt-field">
                <span>{t('page_setup_manager.import.source')}</span>
                <input
                  type="text"
                  value={importPath}
                  disabled={busy}
                  autoFocus
                  placeholder={t('page_setup_manager.import.source_placeholder')}
                  data-testid="page-setup-import-path"
                  onChange={event => setImportPath(event.target.value)}
                />
              </label>
              <div className="page-setup-manager__buttons page-setup-manager__buttons--row">
                <Button
                  size="sm"
                  type="button"
                  disabled={busy || importPath.trim() === ''}
                  onClick={() => { void loadImportSource(); }}
                >
                  {t('page_setup_manager.import.load')}
                </Button>
                <Button size="sm" type="button" disabled={busy} onClick={closeImport}>
                  {t('page_setup_manager.named.cancel')}
                </Button>
              </div>
              {importState?.sourcePath ? (
                <p className="page-setup-manager__current">
                  <span>{t('page_setup_manager.import.location')}</span>
                  <span
                    className="page-setup-manager__value"
                    title={importState.sourcePath}
                    data-testid="page-setup-import-location"
                  >
                    {importState.sourcePath}
                  </span>
                </p>
              ) : null}
              {importState?.active ? (
                <p className="page-setup__notice" role="status">
                  {t('page_setup_manager.import.loading')}
                </p>
              ) : null}
              {importState?.error ? (
                <p className="page-setup__error" role="alert" data-testid="page-setup-import-error">
                  {importState.error}
                </p>
              ) : null}
              {error !== null ? (
                <p className="page-setup__error" role="alert" data-testid="page-setup-import-local-error">
                  {error}
                </p>
              ) : null}
              {importNotice !== null ? (
                <p className="page-setup__notice" role="status" data-testid="page-setup-import-done">
                  {importNotice}
                </p>
              ) : null}
              {importState && importState.sourcePath !== null ? (
                importState.setups.length === 0 ? (
                  <p className="page-setup__notice" role="status">
                    {t('page_setup_manager.import.empty_source')}
                  </p>
                ) : (
                  <ul className="page-setup__list page-setup-manager__list" role="list">
                    {importState.setups.map(setup => {
                      const checked = importSelected.includes(setup.name);
                      const conflict = pageSetupImportConflicts([setup], library).length > 0;
                      return (
                        <li key={setup.name}>
                          <label className="page-setup__row">
                            <input
                              type="checkbox"
                              checked={checked}
                              disabled={busy}
                              data-testid="page-setup-import-option"
                              data-name={setup.name}
                              onChange={() => {
                                setImportConflict(null);
                                setImportSelected(current => checked
                                  ? current.filter(name => name !== setup.name)
                                  : [...current, setup.name]);
                              }}
                            />
                            <span className="page-setup__row-name" title={setup.name}>{setup.name}</span>
                            {conflict ? (
                              <span className="page-setup__badge">
                                {t('page_setup_manager.import.exists_badge')}
                              </span>
                            ) : null}
                            <span className="page-setup__badge">{pageSetupLibraryLabel(setup)}</span>
                          </label>
                        </li>
                      );
                    })}
                  </ul>
                )
              ) : null}
              {importState && importState.sourcePath !== null && importState.setups.length > 0 ? (
                importConflict !== null ? (
                  <div className="page-setup-manager__prompt" data-testid="page-setup-import-conflict">
                    <p className="page-setup-manager__prompt-text" role="alert">
                      {t('page_setup_manager.import.redefine_confirm', { names: importConflict.join(', ') })}
                    </p>
                    <div className="page-setup-manager__buttons page-setup-manager__buttons--row">
                      <Button size="sm" type="button" disabled={busy} onClick={() => { void submitImport(true); }}>
                        {t('page_setup_manager.import.redefine')}
                      </Button>
                      <Button size="sm" type="button" disabled={busy} onClick={() => setImportConflict(null)}>
                        {t('page_setup_manager.named.cancel')}
                      </Button>
                    </div>
                  </div>
                ) : (
                  <div className="page-setup-manager__buttons page-setup-manager__buttons--row">
                    <Button
                      size="sm"
                      type="button"
                      disabled={busy || importSelected.length === 0}
                      onClick={confirmImport}
                    >
                      {t('page_setup_manager.import.confirm')}
                    </Button>
                  </div>
                )
              ) : null}
            </div>
            <footer className="page-setup__footer">
              <span className="page-setup-manager__spacer" />
              <Button
                size="sm"
                disabled
                title={t('page_setup_manager.pending.help')}
              >
                {t('page_setup_manager.help')}
              </Button>
            </footer>
          </section>
        </div>,
        document.body,
      ) : null}
      {newOpen ? (
        <NewPageSetupDialog
          library={library}
          targetLayout={model.captureLayout}
          onClose={() => setNewOpen(false)}
          onCreate={createNamedSetup}
        />
      ) : null}
      {editing !== null ? (
        <PageSetupDialog
          key={editing.kind === 'new'
            ? `new:${editing.layout}:${editing.setupName ?? ''}`
            : editing.kind === 'named'
              ? `named:${editing.setupName ?? ''}`
              : `layout:${editing.layout}`}
          initialLayout={editing.layout}
          setupName={editing.setupName}
          initialDraft={editing.initialDraft}
          initialPlotType={editing.initialPlotType}
          namedTarget={editing.kind === 'named'}
          deviceName={editingNamed?.deviceName ?? null}
          plotStyleSheet={editingNamed?.plotStyleSheet ?? null}
          saveAs={editing.kind === 'new' ? editing.setupName : null}
          onSaved={editing.kind === 'new' && editing.setupName !== null
            ? () => { finishNewSetup(editing.setupName ?? ''); }
            : editing.kind === 'named' && editing.setupName !== null
              ? () => { finishNamedModify(editing.setupName ?? ''); }
              : null}
          onClose={() => {
            setEditing(null);
            setTimeout(() => { if (mountedRef.current) void refreshLibrary(); }, 200);
          }}
        />
      ) : null}
    </>
  );
}
