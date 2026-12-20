// Materials Browser dialog (document-material subset, chrome-local).
//
// Official 2024 shell: Document Materials with the Show All / Applied /
// Selected / Unused filters, the search box, the Create / Duplicate / Edit /
// Apply / Delete toolbar, and the built-in palette shown as the only "library"
// this build has (no Autodesk/User material library, no thumbnails). The
// document rows come from `cad_materials`; every write is a real typed
// `MATERIAL ...` or `PAINT ...` command and the dialog re-reads the host after
// a delete instead of optimistically editing its own copy.
import { useEffect, useMemo, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { invoke } from '../host/invoke.ts';
import { selectionCount } from '../cad/selection-wire.ts';
import {
  materialDeleteCommand,
  paintCommand,
  readMaterials,
} from '../domains/concept/materials.ts';
import type { DocumentMaterial, MaterialsAnswer } from '../domains/concept/materials.ts';
import {
  builtinMaterialRows,
  filterDocumentMaterials,
  materialsSelectionContext,
  searchMaterialRows,
} from '../cad/materials-browser.ts';
import type { BuiltinMaterialRow, MaterialBrowserFilter } from '../cad/materials-browser.ts';
import { openMaterialsEditorFromBrowser } from '../chrome/surfaces.ts';
import './materials-browser.css';

export interface MaterialsBrowserDialogProps {
  readonly onClose: () => void;
}

type MaterialsReadState =
  | { readonly phase: 'ready'; readonly answer: MaterialsAnswer | null; readonly reason: '' }
  | { readonly phase: 'loading'; readonly answer: MaterialsAnswer | null; readonly reason: '' }
  | { readonly phase: 'error'; readonly answer: MaterialsAnswer | null; readonly reason: string };

const FILTERS: readonly MaterialBrowserFilter[] = ['all', 'applied', 'selected', 'unused'];

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

function formatTransparency(value: number): string {
  return Number.isFinite(value) ? String(Number(value.toPrecision(4))) : '—';
}

export function MaterialsBrowserDialog({ onClose }: MaterialsBrowserDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const entityCount = shell.status?.entityCount ?? null;
  const selectionKey = shell.status?.selectionKey ?? '';
  const commandCount = shell.status?.commandLog?.length ?? 0;
  const hasDocument = documentLabel !== null && !shell.status?.loading;
  const builtins = useMemo<readonly BuiltinMaterialRow[]>(() => builtinMaterialRows(), []);
  const [state, setState] = useState<MaterialsReadState>({ phase: 'ready', answer: null, reason: '' });
  const [refreshToken, setRefreshToken] = useState(0);
  const [filter, setFilter] = useState<MaterialBrowserFilter>('all');
  const [search, setSearch] = useState('');
  const [selectedKey, setSelectedKey] = useState<string | null>(null);
  const [confirmDelete, setConfirmDelete] = useState<string | null>(null);
  const [actionError, setActionError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const selection = useMemo(() => materialsSelectionContext(shell.status), [shell.status?.selection]);
  const materials = useMemo(() => state.answer?.materials ?? [], [state.answer]);
  const visibleDocumentMaterials = useMemo(
    () => searchMaterialRows(filterDocumentMaterials(materials, filter, selection), search),
    [materials, filter, selection, search],
  );
  const visibleBuiltins = useMemo(() => searchMaterialRows(builtins, search), [builtins, search]);

  // A failed or empty refresh keeps the last good answer on screen; the read
  // is repeated on the status facts that a material write changes (entity and
  // command counts) and after any action in this dialog.
  useEffect(() => {
    if (documentLabel === null) {
      setState({ phase: 'ready', answer: null, reason: '' });
      return undefined;
    }
    let live = true;
    setState(previous => ({ phase: 'loading', answer: previous.answer, reason: '' }));
    readMaterials(invoke)
      .then(answer => {
        if (live) setState({ phase: 'ready', answer, reason: '' });
      })
      .catch((error: unknown) => {
        if (!live) return;
        setState(previous => ({ phase: 'error', answer: previous.answer, reason: reasonText(error) }));
      });
    return () => { live = false; };
  }, [documentLabel, entityCount, selectionKey, commandCount, refreshToken]);

  // The Selected filter is only usable when the selection block proves one
  // addressable top-level entity; otherwise it is disabled with its reason and
  // an already-active Selected filter falls back to All instead of showing a
  // misleading empty list.
  useEffect(() => {
    if (filter === 'selected' && selection.unavailableKey !== null) setFilter('all');
  }, [filter, selection.unavailableKey]);

  // Drop a selection whose document row disappeared (delete or a host refresh)
  // so the toolbar never addresses a stale name.
  useEffect(() => {
    if (selectedKey === null) return;
    const exists = selectedKey.startsWith('doc:')
      ? materials.some(material => material.name === selectedKey.slice(4))
      : builtins.some(material => material.name === selectedKey.slice(8));
    if (!exists) setSelectedKey(null);
  }, [selectedKey, state.answer, materials, builtins]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      if (confirmDelete !== null) {
        setConfirmDelete(null);
        setActionError(null);
        return;
      }
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose, confirmDelete]);

  const selectedDocument = selectedKey !== null && selectedKey.startsWith('doc:')
    ? materials.find(material => material.name === selectedKey.slice(4)) ?? null
    : null;
  const selectedBuiltin = selectedKey !== null && selectedKey.startsWith('builtin:')
    ? builtins.find(material => material.name === selectedKey.slice(8)) ?? null
    : null;
  const selectedName = selectedDocument?.name ?? selectedBuiltin?.name ?? null;
  const canEditMaterial = hasDocument && shell.canCommand('MATERIAL');
  const canApply = hasDocument && shell.canCommand('PAINT')
    && selectionCount(shell.status?.selection) > 0;
  const applyDisabledTitle = !hasDocument
    ? t('materials.no_document')
    : !shell.canCommand('PAINT')
      ? t('materials.browser.needs_work_mode')
      : selectionCount(shell.status?.selection) === 0
        ? t('materials.apply_needs_selection')
        : undefined;
  const editDisabledTitle = !hasDocument
    ? t('materials.no_document')
    : !shell.canCommand('MATERIAL')
      ? t('materials.browser.needs_work_mode')
      : selectedDocument === null
        ? t('materials.browser.select_document_row')
        : undefined;

  function refresh(): void {
    setRefreshToken(value => value + 1);
  }

  async function applySelected(name: string): Promise<void> {
    if (busy || !canApply) return;
    setBusy(true);
    setActionError(null);
    try {
      await shell.submitCommand(paintCommand(name));
      refresh();
    } catch (error) {
      setActionError(t('materials.browser.action_failed', { reason: reasonText(error) }));
    } finally {
      setBusy(false);
    }
  }

  async function deleteSelected(name: string): Promise<void> {
    const command = materialDeleteCommand(name);
    if (command === null || busy) return;
    setBusy(true);
    setActionError(null);
    try {
      await shell.submitCommand(command);
      const fresh = await readMaterials(invoke);
      if (fresh.materials.some(material => material.name === name)) {
        setActionError(t('materials.browser.delete_failed', { name }));
      } else {
        setConfirmDelete(null);
        setSelectedKey(null);
      }
      refresh();
    } catch (error) {
      setActionError(t('materials.browser.action_failed', { reason: reasonText(error) }));
    } finally {
      setBusy(false);
    }
  }

  function renderDocumentRow(material: DocumentMaterial) {
    const key = `doc:${material.name}`;
    const active = selectedKey === key;
    return (
      <li key={key}>
        <button
          type="button"
          role="option"
          aria-selected={active}
          className={['matbrowser__row', active ? 'is-selected' : ''].filter(Boolean).join(' ')}
          data-material-id={key}
          onClick={() => { setSelectedKey(key); setConfirmDelete(null); setActionError(null); }}
        >
          <span
            className="matbrowser__swatch"
            style={{ backgroundColor: material.color, opacity: 1 - material.transparency }}
          />
          <span className="matbrowser__name" title={material.name}>{material.name}</span>
          <span className="matbrowser__meta">{material.color}</span>
          <span className="matbrowser__meta">
            {t('materials.browser.transparency')}: {formatTransparency(material.transparency)}
          </span>
          <span className="matbrowser__meta">
            {material.texture ?? t('materials.browser.flat')}
          </span>
          <span className="matbrowser__meta">
            {t('materials.browser.counts', {
              entities: material.entities.length,
              faces: material.faces.length,
            })}
          </span>
        </button>
      </li>
    );
  }

  function renderBuiltinRow(material: BuiltinMaterialRow) {
    const key = `builtin:${material.name}`;
    const active = selectedKey === key;
    return (
      <li key={key}>
        <button
          type="button"
          role="option"
          aria-selected={active}
          className={['matbrowser__row', active ? 'is-selected' : ''].filter(Boolean).join(' ')}
          data-material-id={key}
          onClick={() => { setSelectedKey(key); setConfirmDelete(null); setActionError(null); }}
        >
          <span
            className="matbrowser__swatch"
            style={{ backgroundColor: material.color, opacity: 1 - material.transparency }}
          />
          <span className="matbrowser__name" title={material.name}>{material.name}</span>
          <span className="matbrowser__meta">{material.color}</span>
          <span className="matbrowser__meta">
            {t('materials.browser.transparency')}: {formatTransparency(material.transparency)}
          </span>
        </button>
      </li>
    );
  }

  const documentList = documentLabel === null ? (
    <p className="matbrowser__notice" role="status">{t('materials.no_document')}</p>
  ) : !hasDocument ? (
    <p className="matbrowser__notice" role="status">{t('materials.loading')}</p>
  ) : state.phase === 'loading' && state.answer === null ? (
    <p className="matbrowser__notice" role="status">{t('materials.loading')}</p>
  ) : state.phase === 'error' && state.answer === null ? (
    <div className="matbrowser__error" role="alert">
      <span>{t('materials.error')}: {state.reason}</span>
      <button type="button" className="matbrowser__button" onClick={refresh}>
        {t('materials.browser.retry')}
      </button>
    </div>
  ) : visibleDocumentMaterials.length === 0 ? (
    <p className="matbrowser__notice" role="status">
      {materials.length === 0 ? t('materials.browser.empty') : t('materials.browser.empty_filtered')}
    </p>
  ) : (
    <ul className="matbrowser__list" role="listbox" aria-label={t('materials.browser.document')}>
      {visibleDocumentMaterials.map(renderDocumentRow)}
    </ul>
  );

  return createPortal(
    <div
      className="matbrowser__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget && !busy) onClose(); }}
    >
      <section
        className="matbrowser"
        role="dialog"
        aria-modal="true"
        aria-labelledby="materials-browser-heading"
        data-testid="materials-browser"
      >
        <header className="matbrowser__head">
          <h2 id="materials-browser-heading"><Icon name="palette" size={15} />{t('materials.browser.title')}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <div className="matbrowser__body">
          <p className="matbrowser__hint">{t('materials.browser.hint')}</p>
          <p className="matbrowser__scope">{t('materials.scope_note')}</p>
          <div className="matbrowser__filters" role="group" aria-label={t('materials.browser.filters')}>
            {FILTERS.map(option => {
              const unavailable = option === 'selected' && selection.unavailableKey !== null;
              return (
                <button
                  key={option}
                  type="button"
                  className={['matbrowser__filter', filter === option ? 'is-active' : ''].filter(Boolean).join(' ')}
                  aria-pressed={filter === option}
                  disabled={unavailable}
                  title={unavailable && selection.unavailableKey !== null
                    ? t(selection.unavailableKey)
                    : undefined}
                  onClick={() => setFilter(option)}
                >
                  {t(`materials.filter.${option}`)}
                </button>
              );
            })}
          </div>
          <input
            type="search"
            className="matbrowser__search"
            value={search}
            aria-label={t('materials.browser.search')}
            placeholder={t('materials.browser.search')}
            onChange={event => setSearch(event.currentTarget.value)}
          />
          <div className="matbrowser__toolbar" role="toolbar" aria-label={t('materials.browser.toolbar')}>
            <button
              type="button"
              className="matbrowser__button"
              disabled={!canEditMaterial || busy}
              title={!canEditMaterial ? t('materials.no_document') : undefined}
              onClick={() => openMaterialsEditorFromBrowser({ mode: 'create', material: null })}
            >
              {t('materials.browser.create')}
            </button>
            <button
              type="button"
              className="matbrowser__button"
              disabled={selectedName === null || !canEditMaterial || busy}
              title={!canEditMaterial ? t('materials.no_document') : selectedName === null ? t('materials.browser.select_row') : undefined}
              onClick={() => {
                if (selectedName !== null) {
                  openMaterialsEditorFromBrowser({ mode: 'copy', material: selectedName });
                }
              }}
            >
              {t('materials.browser.duplicate')}
            </button>
            <button
              type="button"
              className="matbrowser__button"
              disabled={selectedDocument === null || !canEditMaterial || busy}
              title={editDisabledTitle}
              onClick={() => {
                if (selectedDocument !== null) {
                  openMaterialsEditorFromBrowser({ mode: 'edit', material: selectedDocument.name });
                }
              }}
            >
              {t('materials.browser.edit')}
            </button>
            <button
              type="button"
              className="matbrowser__button"
              disabled={selectedName === null || !canApply || busy}
              title={selectedName === null ? t('materials.browser.select_row') : applyDisabledTitle}
              onClick={() => { if (selectedName !== null) void applySelected(selectedName); }}
            >
              {t('materials.browser.apply')}
            </button>
            <button
              type="button"
              className="matbrowser__button"
              disabled={selectedDocument === null || !canEditMaterial || busy
                || materialDeleteCommand(selectedDocument?.name ?? '') === null}
              title={editDisabledTitle}
              onClick={() => {
                if (selectedDocument !== null) {
                  setConfirmDelete(selectedDocument.name);
                  setActionError(null);
                }
              }}
            >
              {t('materials.browser.delete')}
            </button>
          </div>
          {confirmDelete !== null ? (
            <div className="matbrowser__confirm" role="alertdialog" aria-label={t('materials.browser.delete_title')}>
              <p>{t('materials.browser.delete_confirm', { name: confirmDelete })}</p>
              <div className="matbrowser__confirm-actions">
                <button
                  type="button"
                  className="matbrowser__button"
                  disabled={busy}
                  onClick={() => { void deleteSelected(confirmDelete); }}
                >
                  {t('materials.browser.confirm_delete')}
                </button>
                <button
                  type="button"
                  className="matbrowser__button"
                  disabled={busy}
                  onClick={() => { setConfirmDelete(null); setActionError(null); }}
                >
                  {t('dialog.options.cancel')}
                </button>
              </div>
            </div>
          ) : null}
          {actionError !== null ? <p className="matbrowser__error" role="alert">{actionError}</p> : null}
          <h3 className="matbrowser__section">{t('materials.browser.document')}</h3>
          {documentList}
          {state.phase === 'error' && state.answer !== null ? (
            <p className="matbrowser__warning" role="status">
              {t('materials.error')}: {state.reason}
            </p>
          ) : null}
          <h3 className="matbrowser__section">{t('materials.browser.builtin')}</h3>
          <p className="matbrowser__note">{t('materials.browser.builtin_note')}</p>
          <ul className="matbrowser__list" role="listbox" aria-label={t('materials.browser.builtin')}>
            {visibleBuiltins.map(renderBuiltinRow)}
          </ul>
          {visibleBuiltins.length === 0 ? (
            <p className="matbrowser__notice">{t('materials.browser.empty_filtered')}</p>
          ) : null}
        </div>
        <footer className="matbrowser__foot">
          <button type="button" className="matbrowser__button" onClick={onClose}>
            {t('dialog.options.close')}
          </button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
