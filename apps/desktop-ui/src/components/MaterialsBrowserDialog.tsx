// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// Materials Browser dialog (document-material subset, chrome-local).
//
// Vertical tool-palette layout: a narrow title rail on the left, the search box
// and tree toggle on top, the "Document Materials: <filter>" table with real
// Name / Type / Category columns and real name sorting, then the library area
// (the built-in palette is the only library this build has; its categories are
// derived from the real palette rows). Thumbnails are CSS spheres painted from
// each row's stored sRGB colour and transparency. The document rows come from
// `cad_materials`; every write is a real typed `MATERIAL ...` or `PAINT ...`
// command and the dialog re-reads the host after a delete instead of
// optimistically editing its own copy.
import { useEffect, useMemo, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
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
  builtinMaterialCategories,
  builtinMaterialCategoryId,
  builtinMaterialRows,
  documentMaterialTypeKey,
  filterBuiltinMaterialRows,
  filterDocumentMaterials,
  materialSphereStyle,
  materialsSelectionContext,
  searchMaterialRows,
  sortMaterialRowsByName,
} from '../cad/materials-browser.ts';
import type {
  BuiltinCategoryFilter,
  BuiltinMaterialRow,
  MaterialBrowserFilter,
  MaterialSortDirection,
} from '../cad/materials-browser.ts';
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
  const [showTree, setShowTree] = useState(true);
  const [sortDirection, setSortDirection] = useState<MaterialSortDirection>('asc');
  const [category, setCategory] = useState<BuiltinCategoryFilter>('all');

  const selection = useMemo(() => materialsSelectionContext(shell.status), [shell.status?.selection]);
  const materials = useMemo(() => state.answer?.materials ?? [], [state.answer]);
  const visibleDocumentMaterials = useMemo(
    () => sortMaterialRowsByName(
      searchMaterialRows(
        filterDocumentMaterials(materials, filter, selection),
        search,
        material => [t(documentMaterialTypeKey(material))],
      ),
      sortDirection,
    ),
    [materials, filter, selection, search, sortDirection, t],
  );
  const builtinCategories = useMemo(() => builtinMaterialCategories(builtins), [builtins]);
  const visibleBuiltins = useMemo(
    () => searchMaterialRows(
      filterBuiltinMaterialRows(builtins, category),
      search,
      material => [
        t(`materials.browser.category.${builtinMaterialCategoryId(material)}`),
        t('materials.browser.type.flat'),
      ],
    ),
    [builtins, category, search, t],
  );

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
  const createDisabledTitle = !canEditMaterial ? t('materials.no_document') : undefined;
  const duplicateDisabledTitle = !canEditMaterial
    ? t('materials.no_document')
    : selectedName === null
      ? t('materials.browser.select_row')
      : undefined;
  const applyTitle = applyDisabledTitle
    ?? (selectedName === null ? t('materials.browser.select_row') : t('materials.browser.apply'));
  const deleteDisabled = selectedDocument === null || !canEditMaterial || busy
    || materialDeleteCommand(selectedDocument?.name ?? '') === null;
  const deleteTitle = editDisabledTitle
    ?? (selectedDocument !== null && materialDeleteCommand(selectedDocument.name) === null
      ? t('materials.browser.delete_title')
      : t('materials.browser.delete'));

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
    const typeLabel = t(documentMaterialTypeKey(material));
    const detail = `${material.color} · ${t('materials.browser.transparency')}: ${formatTransparency(material.transparency)} · ${material.texture ?? t('materials.browser.flat')} · ${t('materials.browser.counts', { entities: material.entities.length, faces: material.faces.length })}`;
    return (
      <li key={key}>
        <button
          type="button"
          role="option"
          aria-selected={active}
          className={['matbrowser__row', active ? 'is-selected' : ''].filter(Boolean).join(' ')}
          data-material-id={key}
          data-material-type={material.texture === null ? 'flat' : 'textured'}
          title={detail}
          onClick={() => { setSelectedKey(key); setConfirmDelete(null); setActionError(null); }}
        >
          <span
            className="matbrowser__swatch"
            style={{ backgroundColor: material.color, opacity: 1 - material.transparency }}
          />
          <span className="matbrowser__name" title={material.name}>{material.name}</span>
          <span className="matbrowser__cell">{typeLabel}</span>
          <span className="matbrowser__cell matbrowser__cell--none" title={t('materials.browser.category.none')}>—</span>
        </button>
      </li>
    );
  }

  function renderBuiltinTile(material: BuiltinMaterialRow) {
    const key = `builtin:${material.name}`;
    const active = selectedKey === key;
    const categoryLabel = t(`materials.browser.category.${builtinMaterialCategoryId(material)}`);
    return (
      <li key={key} className="matbrowser__tile-item">
        <button
          type="button"
          role="option"
          aria-selected={active}
          className={['matbrowser__tile', active ? 'is-selected' : ''].filter(Boolean).join(' ')}
          data-material-id={key}
          title={`${material.name} · ${categoryLabel}`}
          onClick={() => { setSelectedKey(key); setConfirmDelete(null); setActionError(null); }}
        >
          <span
            className="matbrowser__sphere"
            style={materialSphereStyle(material.color, material.transparency)}
            aria-hidden="true"
          />
          <span className="matbrowser__tile-name">{material.name}</span>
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
        <aside className="matbrowser__rail">
          <div className="matbrowser__rail-grip" aria-hidden="true"><span /><span /></div>
          <h2 id="materials-browser-heading" className="matbrowser__rail-title">
            {t('materials.browser.title')}
          </h2>
        </aside>
        <div className="matbrowser__main">
          <header className="matbrowser__head">
            <div className="matbrowser__search-wrap">
              <input
                type="search"
                className="matbrowser__search"
                value={search}
                aria-label={t('materials.browser.search')}
                placeholder={t('materials.browser.search')}
                onChange={event => setSearch(event.currentTarget.value)}
              />
              <Icon name="search" size={14} className="matbrowser__search-icon" />
            </div>
            <button
              type="button"
              className={['matbrowser__icon', showTree ? 'is-active' : ''].filter(Boolean).join(' ')}
              aria-pressed={showTree}
              aria-label={t('materials.browser.tree_toggle')}
              title={t('materials.browser.tree_toggle')}
              onClick={() => setShowTree(value => !value)}
            >
              <Icon name="layers" size={15} />
            </button>
            <button
              type="button"
              className="matbrowser__icon"
              aria-label={t('dialog.options.close')}
              title={t('dialog.options.close')}
              onClick={onClose}
            >
              <Icon name="close" size={15} />
            </button>
          </header>

          <div className="matbrowser__doc-head">
            <span className="matbrowser__doc-title">
              {t('materials.browser.document_filtered', { filter: t(`materials.filter.${filter}`) })}
            </span>
          </div>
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
          <div className="matbrowser__columns">
            <span className="matbrowser__col-spacer" aria-hidden="true" />
            <button
              type="button"
              className="matbrowser__col-sort"
              aria-label={t('materials.browser.sort_name')}
              title={t('materials.browser.sort_name')}
              onClick={() => setSortDirection(direction => (direction === 'asc' ? 'desc' : 'asc'))}
            >
              <span>{t('materials.browser.col.name')}</span>
              <Icon name={sortDirection === 'asc' ? 'chevronUp' : 'chevronDown'} size={11} />
            </button>
            <span className="matbrowser__col-label">{t('materials.browser.col.type')}</span>
            <span className="matbrowser__col-label">{t('materials.browser.col.category')}</span>
          </div>
          <div className="matbrowser__doc-scroll">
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
            {documentList}
            {state.phase === 'error' && state.answer !== null ? (
              <p className="matbrowser__warning" role="status">
                {t('materials.error')}: {state.reason}
              </p>
            ) : null}
          </div>

          <div className="matbrowser__library">
            <div className="matbrowser__library-bar">
              <span className="matbrowser__home">{t('materials.browser.home')}</span>
              <span className="matbrowser__library-select" title={t('materials.browser.builtin')}>
                {t('materials.browser.builtin')}
              </span>
              <select
                className="matbrowser__category"
                aria-label={t('materials.browser.category_filter')}
                value={category}
                onChange={event => setCategory(event.currentTarget.value as BuiltinCategoryFilter)}
              >
                <option value="all">{t('materials.browser.category.all')}</option>
                {builtinCategories.map(node => (
                  <option key={node.id} value={node.id}>{t(node.labelKey)}</option>
                ))}
              </select>
              <button
                type="button"
                className="matbrowser__icon"
                disabled
                aria-label={t('materials.browser.list_unavailable')}
                title={t('materials.browser.list_unavailable')}
              >
                <Icon name="list" size={14} />
              </button>
            </div>
            <div className="matbrowser__library-body">
              {showTree ? (
                <nav className="matbrowser__tree" aria-label={t('materials.browser.tree')}>
                  <ul role="tree" aria-label={t('materials.browser.tree')}>
                    <li role="treeitem" aria-expanded="true">
                      <button
                        type="button"
                        className="matbrowser__tree-root"
                        aria-pressed={category === 'all'}
                        onClick={() => setCategory('all')}
                      >
                        <Icon name="layers" size={13} />
                        <span>{t('materials.browser.builtin')}</span>
                      </button>
                      <ul role="group">
                        {builtinCategories.map(node => (
                          <li key={node.id} role="treeitem" aria-selected={category === node.id}>
                            <button
                              type="button"
                              aria-pressed={category === node.id}
                              onClick={() => setCategory(node.id)}
                            >
                              <span className="matbrowser__tree-dot" aria-hidden="true" />
                              <span>{t(node.labelKey)}</span>
                              <span className="matbrowser__count">{node.rows.length}</span>
                            </button>
                          </li>
                        ))}
                      </ul>
                    </li>
                  </ul>
                </nav>
              ) : null}
              <div className="matbrowser__grid-scroll">
                {visibleBuiltins.length === 0 ? (
                  <p className="matbrowser__notice">{t('materials.browser.empty_filtered')}</p>
                ) : (
                  <ul className="matbrowser__grid" role="listbox" aria-label={t('materials.browser.builtin')}>
                    {visibleBuiltins.map(renderBuiltinTile)}
                  </ul>
                )}
              </div>
            </div>
          </div>

          <footer className="matbrowser__foot" role="toolbar" aria-label={t('materials.browser.toolbar')}>
            <button
              type="button"
              className="matbrowser__icon"
              disabled={!canEditMaterial || busy}
              title={createDisabledTitle ?? t('materials.browser.create')}
              aria-label={t('materials.browser.create')}
              onClick={() => openMaterialsEditorFromBrowser({ mode: 'create', material: null })}
            >
              <Icon name="plus" size={15} />
            </button>
            <button
              type="button"
              className="matbrowser__icon"
              disabled={selectedName === null || !canEditMaterial || busy}
              title={duplicateDisabledTitle ?? t('materials.browser.duplicate')}
              aria-label={t('materials.browser.duplicate')}
              onClick={() => {
                if (selectedName !== null) {
                  openMaterialsEditorFromBrowser({ mode: 'copy', material: selectedName });
                }
              }}
            >
              <Icon name="copy" size={15} />
            </button>
            <button
              type="button"
              className="matbrowser__icon"
              disabled={selectedDocument === null || !canEditMaterial || busy}
              title={editDisabledTitle ?? t('materials.browser.edit')}
              aria-label={t('materials.browser.edit')}
              onClick={() => {
                if (selectedDocument !== null) {
                  openMaterialsEditorFromBrowser({ mode: 'edit', material: selectedDocument.name });
                }
              }}
            >
              <Icon name="pencil" size={15} />
            </button>
            <button
              type="button"
              className="matbrowser__icon"
              disabled={selectedName === null || !canApply || busy}
              title={applyTitle}
              aria-label={t('materials.browser.apply')}
              onClick={() => { if (selectedName !== null) void applySelected(selectedName); }}
            >
              <Icon name="palette" size={15} />
            </button>
            <button
              type="button"
              className="matbrowser__icon"
              disabled={deleteDisabled}
              title={deleteTitle}
              aria-label={t('materials.browser.delete')}
              onClick={() => {
                if (selectedDocument !== null) {
                  setConfirmDelete(selectedDocument.name);
                  setActionError(null);
                }
              }}
            >
              <Icon name="trash" size={15} />
            </button>
            <span className="matbrowser__foot-divider" aria-hidden="true" />
            <button
              type="button"
              className="matbrowser__icon"
              disabled
              title={`${t('materials.browser.manage_library')} — ${t('materials.pending')}`}
              aria-label={t('materials.browser.manage_library')}
            >
              <Icon name="settings" size={15} />
            </button>
            <button
              type="button"
              className="matbrowser__icon"
              disabled
              title={`${t('materials.browser.new_library')} — ${t('materials.pending')}`}
              aria-label={t('materials.browser.new_library')}
            >
              <Icon name="new" size={15} />
            </button>
          </footer>
        </div>
      </section>
    </div>,
    document.body,
  );
}
