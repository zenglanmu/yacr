// Page Setup Manager (bare PAGESETUP).
//
// The Manager projects the drawing's real paper layouts and their **stored**
// page setups (`cad/page-setup.ts`) plus the drawing's **named page setups**
// (`cad_page_setups`) and wires the actions this build can really perform:
// `Set Current` dispatches the same `SPACE #<id>` / `MODEL` selector as the
// layout tabs, `Modify...` opens the existing Page Setup form preselecting the
// selected layout, `New...` captures the selected layout's page setup under a
// name (`PAGESETUP SAVE <name> <layout>`), and the named list's `Rename...` /
// `Delete` dispatch `PAGESETUP RENAME` / `PAGESETUP DELETE`. `Import...` opens a
// simplified source-path/name-list form: `PSETUPIN LIST <path>` asks the host
// to read a source `.ymodel` library, then the selected names are imported with
// `PSETUPIN FROM <path> <name>...` (a collision asks Redefine/Cancel first).
// Help and the "display when creating a new layout" preference stay pending; the
// details group shows real stored paper data beside disabled placeholders for
// the unmodelled plot fields.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { invoke } from '../host/invoke.ts';
import {
  initialPageSetupManagerSelection,
  pageSetupDeleteCommand,
  pageSetupImportCommand,
  pageSetupImportConflicts,
  pageSetupImportListCommand,
  pageSetupLibraryLabel,
  pageSetupLibraryNameToken,
  pageSetupManagerModel,
  pageSetupManagerRows,
  pageSetupRenameCommand,
  pageSetupSaveCommand,
  readPageSetupLibrary,
} from '../cad/page-setup.ts';
import type { PageSetupImportState, PageSetupLibrary } from '../cad/page-setup.ts';
import { PageSetupDialog } from './PageSetupDialog.tsx';
import './page-setup.css';

export interface PageSetupManagerDialogProps {
  readonly onClose: () => void;
}

export function PageSetupManagerDialog({ onClose }: PageSetupManagerDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const [selectedId, setSelectedId] = useState<number | null>(
    () => initialPageSetupManagerSelection(shell.status),
  );
  const [editing, setEditing] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  // The drawing's named page setups: `null` until the host read answers (or when
  // the carrier has no such lane, which the model renders as a pending list).
  const [library, setLibrary] = useState<PageSetupLibrary | null>(null);
  const [importState, setImportState] = useState<PageSetupImportState | null>(null);
  const [selectedSetup, setSelectedSetup] = useState<string | null>(null);
  const [importOpen, setImportOpen] = useState(false);
  const [importPath, setImportPath] = useState('');
  const [importSelected, setImportSelected] = useState<string[]>([]);
  const [importConflict, setImportConflict] = useState<string[] | null>(null);
  const [importNotice, setImportNotice] = useState<string | null>(null);
  // The inline name form: `create` captures the current layout's page setup,
  // `rename` renames the selected entry, `delete` confirms its removal.
  const [prompt, setPrompt] = useState<
    { readonly kind: 'create' | 'rename' | 'delete'; readonly from: string; readonly value: string } | null
  >(null);
  const [busy, setBusy] = useState(false);
  const sectionRef = useRef<HTMLElement | null>(null);
  const previousFocusRef = useRef<HTMLElement | null>(null);
  const mountedRef = useRef(true);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;
  const model = useMemo(
    () => pageSetupManagerModel(shell.status, selectedId, library, selectedSetup),
    [shell.status?.layouts, shell.status?.activeSpace, shell.status?.documentLabel, selectedId, library, selectedSetup],
  );

  useEffect(() => {
    const rows = pageSetupManagerRows(shell.status);
    if (selectedId !== null && rows.some(row => row.id === selectedId)) return;
    const fallback = initialPageSetupManagerSelection(shell.status);
    if (selectedId !== fallback) setSelectedId(fallback);
  }, [shell.status?.layouts, shell.status?.activeSpace, shell.status?.documentLabel, selectedId]);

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
  // the model's `named.pendingKey` speaking. A refusal is not a fake empty list.
  useEffect(() => {
    mountedRef.current = true;
    void refreshLibrary();
    return () => { mountedRef.current = false; };
  }, []);

  async function refreshLibrary(): Promise<PageSetupLibrary | null> {
    try {
      const answer = await readPageSetupLibrary(invoke);
      if (mountedRef.current) {
        setLibrary(answer);
        setImportState(answer.import ?? null);
      }
      return answer;
    } catch {
      if (mountedRef.current) {
        setLibrary(null);
        setImportState(null);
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

  function startPrompt(kind: 'create' | 'rename' | 'delete', from = '', value = ''): void {
    setError(null);
    setPrompt({ kind, from, value });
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

  function beginImport(): void {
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
    if (prompt === null) return;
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
    const line = prompt.kind === 'create'
      ? pageSetupSaveCommand(typed, model.selected?.name ?? null)
      : pageSetupRenameCommand(prompt.from, typed);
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
    if (editing !== null || prompt !== null) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [editing, onClose]);

  const setCurrentCommand = model.buttons.setCurrent.command;
  const setCurrentAdmitted = setCurrentCommand !== null && shell.canCommand(setCurrentCommand);
  const setCurrentEnabled = model.buttons.setCurrent.enabled && setCurrentAdmitted;
  const setCurrentTitle = setCurrentCommand !== null && !setCurrentAdmitted
    ? t('command.unsupported', { command: 'SPACE' })
    : undefined;
  const currentLayoutLabel = model.currentLayout.kind === 'model'
    ? t('layout.tab.model')
    : model.currentLayout.name ?? t('page_setup_manager.current_layout_none');

  function setCurrent() {
    if (!setCurrentEnabled || setCurrentCommand === null) return;
    setError(null);
    shell.runCommand(setCurrentCommand);
  }

  function modify() {
    if (!model.buttons.modify.enabled || model.selected === null) return;
    setError(null);
    setEditing(model.selected.name);
  }

  return (
    <>
      {createPortal(
        <div
          className="page-setup__backdrop"
          onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
        >
          <section
            ref={sectionRef}
            tabIndex={-1}
            className="page-setup page-setup-manager"
            role="dialog"
            aria-modal="true"
            aria-labelledby="page-setup-manager-heading"
            data-testid="page-setup-manager"
          >
            <header className="page-setup__head">
              <h2 id="page-setup-manager-heading">
                <Icon name="printer" size={15} />{t('page_setup_manager.title')}
              </h2>
              <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
            </header>
            <div className="page-setup__body">
              <p className="page-setup-manager__current">
                <span className="page-setup-manager__current-label">{t('page_setup_manager.current_layout')}</span>
                <span className="page-setup-manager__current-name" data-testid="page-setup-manager-current">
                  {currentLayoutLabel}
                </span>
              </p>
              <section className="page-setup-manager__group" aria-labelledby="page-setup-manager-setups-heading">
                <h3 id="page-setup-manager-setups-heading" className="page-setup__section">
                  {t('page_setup_manager.page_setups')}
                </h3>
                <p className="page-setup-manager__current-setup">
                  <span>{t('page_setup_manager.current_page_setup')}</span>
                  {model.currentPageSetup === null ? (
                    <span className="page-setup-manager__value">{t('page_setup_manager.none')}</span>
                  ) : (
                    <span
                      className="page-setup-manager__value"
                      data-testid="page-setup-manager-current-setup"
                    >
                      {model.currentPageSetup.paper}
                      <span className="page-setup__badge">
                        {t(model.currentPageSetup.provenanceKey)}
                      </span>
                    </span>
                  )}
                </p>
                <p className="page-setup-manager__pending-note" role="note">
                  {t('page_setup_manager.pending.note')}
                </p>
                <div className="page-setup-manager__layout">
                  <div className="page-setup-manager__list-wrap">
                    {model.rows.length === 0 ? (
                      <p className="page-setup__notice" role="status">
                        {hasDocument ? t('page_setup_manager.empty') : t('page_setup.no_document')}
                      </p>
                    ) : (
                      <ul className="page-setup__list page-setup-manager__list" role="list">
                        {model.rows.map(row => (
                          <li key={row.id}>
                            <button
                              type="button"
                              className={[
                                'page-setup__row',
                                row.id === model.selected?.id ? 'is-selected' : '',
                              ].filter(Boolean).join(' ')}
                              aria-pressed={row.id === model.selected?.id}
                              aria-current={row.current ? 'true' : undefined}
                              data-layout-id={row.id}
                              data-layout-name={row.name}
                              onClick={() => { setSelectedId(row.id); setError(null); }}
                            >
                              <span className="page-setup__row-name" title={row.name}>{row.label}</span>
                              {row.current ? (
                                <span className="page-setup__badge">{t('page_setup_manager.current')}</span>
                              ) : null}
                            </button>
                          </li>
                        ))}
                      </ul>
                    )}
                  </div>
                  <div className="page-setup-manager__buttons">
                    <Button
                      size="xs"
                      disabled={!setCurrentEnabled}
                      title={setCurrentTitle}
                      onClick={setCurrent}
                    >
                      {t('page_setup_manager.set_current')}
                    </Button>
                    <Button
                      size="xs"
                      disabled={!model.buttons.create.enabled}
                      title={model.buttons.create.pendingKey !== null
                        ? t(model.buttons.create.pendingKey)
                        : t('page_setup_manager.named.hint')}
                      onClick={() => startPrompt('create')}
                    >
                      {t('page_setup_manager.new')}
                    </Button>
                    <Button
                      size="xs"
                      disabled={!model.buttons.modify.enabled}
                      onClick={modify}
                    >
                      {t('page_setup_manager.modify')}
                    </Button>
                    <Button
                      size="xs"
                      disabled={!model.buttons.importSetup.enabled}
                      title={model.buttons.importSetup.pendingKey !== null
                        ? t(model.buttons.importSetup.pendingKey)
                        : undefined}
                      onClick={beginImport}
                    >
                      {t('page_setup_manager.import')}
                    </Button>
                  </div>
                </div>
              </section>
              <section
                className="page-setup-manager__group"
                aria-labelledby="page-setup-manager-named-heading"
                data-testid="page-setup-manager-named"
              >
                <h3 id="page-setup-manager-named-heading" className="page-setup__section">
                  {t('page_setup_manager.named')}
                </h3>
                {!model.named.available ? (
                  <p className="page-setup__notice" role="status">
                    {t(model.named.pendingKey ?? 'page_setup_manager.named.unavailable')}
                  </p>
                ) : model.named.rows.length === 0 ? (
                  <p className="page-setup__notice" role="status">{t(model.named.emptyKey)}</p>
                ) : (
                  <ul className="page-setup__list page-setup-manager__list" role="list">
                    {model.named.rows.map(row => (
                      <li key={row.name}>
                        <button
                          type="button"
                          className={[
                            'page-setup__row',
                            row.name === model.named.selected?.name ? 'is-selected' : '',
                          ].filter(Boolean).join(' ')}
                          aria-pressed={row.name === model.named.selected?.name}
                          data-page-setup-name={row.name}
                          onClick={() => { setSelectedSetup(row.name); setError(null); }}
                        >
                          <span className="page-setup__row-name" title={row.label}>{row.name}</span>
                          <span className="page-setup__badge">{row.label}</span>
                        </button>
                      </li>
                    ))}
                  </ul>
                )}
                <div className="page-setup-manager__buttons">
                  <Button
                    size="xs"
                    disabled={!model.named.buttons.rename.enabled}
                    onClick={() => startPrompt('rename', model.named.selected?.name ?? '', model.named.selected?.name ?? '')}
                  >
                    {t('page_setup_manager.named.rename')}
                  </Button>
                  <Button
                    size="xs"
                    disabled={!model.named.buttons.delete.enabled}
                    onClick={() => startPrompt('delete', model.named.selected?.name ?? '')}
                  >
                    {t('page_setup_manager.named.delete')}
                  </Button>
                </div>
                {prompt !== null ? (
                  <form
                    className="page-setup-manager__prompt"
                    onSubmit={event => { event.preventDefault(); void submitPrompt(); }}
                    data-testid="page-setup-manager-prompt"
                    data-prompt={prompt.kind}
                  >
                    {prompt.kind === 'delete' ? (
                      <p className="page-setup-manager__prompt-text" role="alert">
                        {t('page_setup_manager.named.delete_confirm', { name: prompt.from })}
                      </p>
                    ) : (
                      <label className="page-setup-manager__prompt-field">
                        <span>
                          {prompt.kind === 'create'
                            ? t('page_setup_manager.named.new_name')
                            : t('page_setup_manager.named.rename_to')}
                        </span>
                        <input
                          type="text"
                          value={prompt.value}
                          autoFocus
                          onChange={event => setPrompt(current => current === null
                            ? current
                            : { ...current, value: event.target.value })}
                        />
                      </label>
                    )}
                    <div className="page-setup-manager__buttons">
                      <Button type="submit" size="xs" disabled={busy}>
                        {t('page_setup_manager.named.confirm')}
                      </Button>
                      <Button size="xs" type="button" onClick={() => setPrompt(null)}>
                        {t('page_setup_manager.named.cancel')}
                      </Button>
                    </div>
                  </form>
                ) : null}
              </section>
              {importOpen ? (
                <section
                  className="page-setup-manager__group"
                  aria-labelledby="page-setup-manager-import-heading"
                  data-testid="page-setup-manager-import"
                >
                  <h3 id="page-setup-manager-import-heading" className="page-setup__section">
                    {t('page_setup_manager.import.heading')}
                  </h3>
                  <label className="page-setup-manager__prompt-field">
                    <span>{t('page_setup_manager.import.source')}</span>
                    <input
                      type="text"
                      value={importPath}
                      disabled={busy}
                      placeholder={t('page_setup_manager.import.source_placeholder')}
                      data-testid="page-setup-import-path"
                      onChange={event => setImportPath(event.target.value)}
                    />
                  </label>
                  <div className="page-setup-manager__buttons">
                    <Button
                      size="xs"
                      type="button"
                      disabled={busy || importPath.trim() === ''}
                      onClick={() => { void loadImportSource(); }}
                    >
                      {t('page_setup_manager.import.load')}
                    </Button>
                    <Button
                      size="xs"
                      type="button"
                      onClick={() => { setImportOpen(false); setImportConflict(null); }}
                    >
                      {t('page_setup_manager.named.cancel')}
                    </Button>
                  </div>
                  {importState?.sourcePath ? (
                    <p className="page-setup-manager__current">
                      <span>{t('page_setup_manager.import.location')}</span>
                      <span className="page-setup-manager__value" data-testid="page-setup-import-location">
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
                        <div className="page-setup-manager__buttons">
                          <Button size="xs" type="button" disabled={busy} onClick={() => { void submitImport(true); }}>
                            {t('page_setup_manager.import.redefine')}
                          </Button>
                          <Button size="xs" type="button" onClick={() => setImportConflict(null)}>
                            {t('page_setup_manager.named.cancel')}
                          </Button>
                        </div>
                      </div>
                    ) : (
                      <div className="page-setup-manager__buttons">
                        <Button
                          size="xs"
                          type="button"
                          disabled={busy || importSelected.length === 0}
                          onClick={confirmImport}
                        >
                          {t('page_setup_manager.import.confirm')}
                        </Button>
                      </div>
                    )
                  ) : null}
                </section>
              ) : null}
              <section className="page-setup-manager__group" aria-labelledby="page-setup-manager-details-heading">
                <h3 id="page-setup-manager-details-heading" className="page-setup__section">
                  {t('page_setup_manager.details')}
                </h3>
                {model.selected === null ? (
                  <p className="page-setup__notice">{t('page_setup_manager.no_selection')}</p>
                ) : (
                  <>
                    {model.selected.paper === null ? (
                      <p className="page-setup__notice">{t('page_setup.no_paper')}</p>
                    ) : null}
                    <dl className="page-setup-manager__details">
                      {model.details.map(detail => (
                        <div key={detail.id} className="page-setup-manager__detail">
                          <dt>{t(detail.labelKey)}</dt>
                          <dd>
                            {detail.pending ? (
                              <input
                                type="text"
                                className="page-setup-manager__pending-field"
                                value={t(detail.valueKey ?? 'page_setup_manager.pending.not_modeled')}
                                readOnly
                                disabled
                                data-pending="true"
                                title={t(detail.valueKey ?? 'page_setup_manager.pending.not_modeled')}
                                aria-label={t(detail.labelKey)}
                              />
                            ) : (
                              <span data-testid={`page-setup-manager-detail-${detail.id}`}>
                                {detail.realValueKey !== null
                                  ? t(detail.realValueKey)
                                  : detail.value ?? ''}
                              </span>
                            )}
                          </dd>
                        </div>
                      ))}
                    </dl>
                  </>
                )}
              </section>
              <label
                className="page-setup-manager__display"
                title={t(model.displayWhenCreatingNewLayout.pendingKey)}
              >
                <input type="checkbox" disabled data-pending="true" />
                <span>{t('page_setup_manager.display_new_layout')}</span>
                <span className="page-setup-manager__pending">{t('page_setup_manager.pending_badge')}</span>
              </label>
              {error !== null ? <p className="page-setup__error" role="alert">{error}</p> : null}
            </div>
            <footer className="page-setup__footer">
              <Button
                disabled={!model.buttons.close.enabled}
                onClick={onClose}
              >
                {t('page_setup_manager.close')}
              </Button>
              <Button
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
      {editing !== null ? (
        <PageSetupDialog initialLayout={editing} onClose={() => setEditing(null)} />
      ) : null}
    </>
  );
}
