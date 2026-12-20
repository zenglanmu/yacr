// Dimension Style Manager (bare DIMSTYLE) with the official layout: styles list, List filter, Xrefs checkbox, Preview of, Description,
// Set Current / New / Modify / Override / Compare, and the seven-tab Modify
// form plus the read-only Compare Dimension Styles dialog.
//
// Reads the stored `cad_status.dimStyles[]` rows and dispatches the existing
// DIMSTYLE argument commands (SET / NEW / RENAME / DELETE / MODIFY). The host
// remains the authority for name rules, ranges, Standard/current/in-use
// protection and the non-retroactive snapshot rule; this dialog only owns its
// selection, local draft and client-shaped validation.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  DIM_STYLE_LIST_FILTERS,
  DIM_STYLE_PREVIEW_FIELDS,
  currentDimensionStyle,
  dimensionStyleRows,
  dimStyleDeleteBlockReason,
  dimStyleDeleteCommand,
  dimStyleDeleteReasonKey,
  dimStyleDraft,
  dimStyleFieldLabelKey,
  dimStyleListFilterPending,
  dimStyleModifyCommand,
  dimStyleModifyPlan,
  dimStyleNameErrorKey,
  dimStyleNewCommand,
  dimStyleRenameCommand,
  dimStyleSetCommand,
  filterDimStyleRows,
} from '../properties/dimension-style.ts';
import type { DimStyleDraft, DimStyleListFilterId } from '../properties/dimension-style.ts';
import { dimStyleCompareRows } from '../properties/dimension-style-compare.ts';
import { DimensionStyleModify } from './DimensionStyleModify.tsx';
import { DimensionStyleCompare } from './DimensionStyleCompare.tsx';
import { textStyleRows } from '../properties/text-style.ts';
import { blocksOf } from '../cad/cad-status-shape.ts';
import { openTextStyle } from '../chrome/surfaces.ts';
import './dimension-style.css';

export interface DimensionStyleDialogProps {
  readonly onClose: () => void;
}

type InlineMode = 'none' | 'new' | 'rename' | 'delete';
type ViewMode = 'manager' | 'modify';

interface CompareTarget {
  readonly compare: string;
  readonly with: string;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function DimensionStyleDialog({ onClose }: DimensionStyleDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const styles = useMemo(() => dimensionStyleRows(shell.status), [shell.status?.dimStyles]);
  const current = useMemo(() => currentDimensionStyle(styles), [styles]);
  const [selected, setSelected] = useState<string | null>(current?.name ?? styles[0]?.name ?? null);
  const [draft, setDraft] = useState<DimStyleDraft | null>(null);
  const [mode, setMode] = useState<InlineMode>('none');
  const [view, setView] = useState<ViewMode>('manager');
  const [listFilter, setListFilter] = useState<DimStyleListFilterId>('all');
  const [compareTarget, setCompareTarget] = useState<CompareTarget | null>(null);
  const [newName, setNewName] = useState('');
  const [newBase, setNewBase] = useState('');
  const [renameName, setRenameName] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const pendingRef = useRef<string | null>(null);
  const newNameRef = useRef<HTMLInputElement | null>(null);
  const renameNameRef = useRef<HTMLInputElement | null>(null);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;

  const visibleStyles = useMemo(() => filterDimStyleRows(styles, listFilter), [styles, listFilter]);
  const inUseFilterPending = useMemo(() => dimStyleListFilterPending('inUse', styles), [styles]);
  const selectedStyle = visibleStyles.find(style => style.name === selected) ?? null;
  const deleteBlockReason = selectedStyle ? dimStyleDeleteBlockReason(selectedStyle) : null;
  const draftValues = draft ?? (selectedStyle ? dimStyleDraft(selectedStyle) : null);
  const plan = selectedStyle && draftValues ? dimStyleModifyPlan(selectedStyle, draftValues) : null;
  const textStyleOptions = useMemo(() => {
    const names = textStyleRows(shell.status).map(style => style.name);
    const currentTextStyle = selectedStyle?.textStyleName;
    if (typeof currentTextStyle === 'string' && currentTextStyle.trim() !== '' && !names.includes(currentTextStyle)) {
      names.unshift(currentTextStyle);
    }
    return names;
  }, [shell.status?.textStyles, selectedStyle?.textStyleName]);
  // The drawing-owned lists the extended DIMSTYLE variables pick from; an
  // empty list is honest (the stored value still renders as a custom entry).
  const linetypeOptions = useMemo(
    () => shell.status?.currentProperties?.linetypeOptions ?? [],
    [shell.status?.currentProperties?.linetypeOptions],
  );
  const lineweightOptions = useMemo(
    () => shell.status?.currentProperties?.lineweightOptions ?? [],
    [shell.status?.currentProperties?.lineweightOptions],
  );
  const blockOptions = useMemo(() => {
    const names = blocksOf(shell.status)
      .map(block => block.name)
      .filter((name): name is string => typeof name === 'string' && name.trim() !== '');
    return [...new Set(names)];
  }, [shell.status?.blocks]);

  const selectedDiffCount = useMemo(() => {
    if (!selectedStyle || !current || selectedStyle.name === current.name) return 0;
    return dimStyleCompareRows(current, selectedStyle).length;
  }, [selectedStyle, current]);

  // Keep the selection valid, preferring a just-created/renamed style as soon
  // as the host's next status carries it.
  useEffect(() => {
    const pending = pendingRef.current;
    const pendingStyle = pending === null
      ? undefined
      : styles.find(style => style.name.toLowerCase() === pending.toLowerCase());
    if (pendingStyle) {
      pendingRef.current = null;
      setSelected(pendingStyle.name);
      return;
    }
    if (selected !== null && visibleStyles.some(style => style.name === selected)) return;
    const fallback = visibleStyles.find(style => style.current)?.name
      ?? visibleStyles[0]?.name
      ?? null;
    if (selected !== fallback) setSelected(fallback);
  }, [styles, visibleStyles, selected]);

  useEffect(() => {
    setDraft(null);
    setMode('none');
    setError(null);
  }, [selected]);

  useEffect(() => {
    if (mode === 'new') newNameRef.current?.focus?.({ preventScroll: true });
    if (mode === 'rename') {
      renameNameRef.current?.focus?.({ preventScroll: true });
      renameNameRef.current?.select?.();
    }
  }, [mode]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      if (compareTarget !== null) {
        setCompareTarget(null);
        return;
      }
      if (view === 'modify') {
        setDraft(null);
        setError(null);
        setView('manager');
        return;
      }
      if (mode !== 'none') {
        setMode('none');
        return;
      }
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose, compareTarget, view, mode]);

  async function run(line: string | null, pendingName: string | null = null): Promise<boolean> {
    if (line === null) {
      setError(t('dim_style.error.invalid_name'));
      return false;
    }
    if (busy) return false;
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(line);
      if (pendingName !== null) pendingRef.current = pendingName;
      setMode('none');
      return true;
    } catch (reason) {
      setError(t('dim_style.error.failed', { reason: reasonText(reason) }));
      return false;
    } finally {
      setBusy(false);
    }
  }

  function openNew() {
    const base = selectedStyle?.name ?? current?.name ?? styles[0]?.name ?? '';
    setNewBase(base);
    setNewName(base === '' ? '' : t('dim_style.copy_of', { base }));
    setListFilter('all');
    setMode('new');
    setError(null);
  }

  function openRename() {
    if (!selectedStyle) return;
    setRenameName(selectedStyle.name);
    setMode('rename');
    setError(null);
  }

  function openDelete() {
    if (!selectedStyle || deleteBlockReason !== null) return;
    setMode('delete');
    setError(null);
  }

  function openModify() {
    if (!selectedStyle) return;
    setDraft(null);
    setError(null);
    setView('modify');
  }

  function cancelModify() {
    setDraft(null);
    setError(null);
    setView('manager');
  }

  function openCompare() {
    const compare = current?.name ?? selectedStyle?.name ?? styles[0]?.name ?? '';
    let withName = selectedStyle && selectedStyle.name !== compare ? selectedStyle.name : '';
    if (withName === '') withName = styles.find(style => style.name !== compare)?.name ?? compare;
    setCompareTarget({ compare, with: withName });
    setError(null);
  }

  function changeDraft(updater: (draft: DimStyleDraft) => DimStyleDraft) {
    if (!selectedStyle) return;
    setDraft(previous => updater(previous ?? dimStyleDraft(selectedStyle)));
    setError(null);
  }

  async function submitNew(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const nameError = dimStyleNameErrorKey(newName, styles.map(style => style.name));
    if (nameError !== null) {
      setError(t(nameError));
      return;
    }
    const name = newName.trim();
    const line = dimStyleNewCommand(name, newBase || null);
    await run(line, name);
  }

  async function submitRename(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selectedStyle) return;
    const nameError = dimStyleNameErrorKey(renameName, styles.map(style => style.name), selectedStyle.name);
    if (nameError !== null) {
      setError(t(nameError));
      return;
    }
    const next = renameName.trim();
    if (next === selectedStyle.name) {
      setMode('none');
      return;
    }
    const line = dimStyleRenameCommand(selectedStyle.name, next);
    await run(line, next);
  }

  async function confirmDelete() {
    if (!selectedStyle || deleteBlockReason !== null) return;
    await run(dimStyleDeleteCommand(selectedStyle.name), null);
  }

  async function setCurrent() {
    if (!selectedStyle || selectedStyle.current) return;
    await run(dimStyleSetCommand(selectedStyle.name));
  }

  async function submitModify() {
    if (!selectedStyle || !plan || !plan.changed || plan.errorKey !== null) return;
    const line = dimStyleModifyCommand(selectedStyle.name, plan.assignments);
    if (line === null) {
      setError(t('dim_style.error.invalid_name'));
      return;
    }
    if (await run(line)) {
      setDraft(null);
      setView('manager');
    }
  }

  const disabled = busy || !hasDocument;
  const description = (() => {
    if (!selectedStyle || selectedStyle.current) return t('dim_style.description.current');
    if (!current) return t('dim_style.description.current');
    return selectedDiffCount > 0
      ? t('dim_style.description.other', { count: selectedDiffCount, current: current.name })
      : t('dim_style.description.same', { current: current.name });
  })();

  const headerTitle = view === 'modify' && selectedStyle
    ? t('dim_style.modify_title', { name: selectedStyle.name })
    : t('dim_style.title');

  return createPortal(
    <>
      <div
        className="dim-style__backdrop"
        onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
      >
        <section
          className={['dim-style', view === 'modify' ? 'dim-style--modify' : 'dim-style--manager'].join(' ')}
          role="dialog"
          aria-modal="true"
          aria-labelledby="dim-style-heading"
          data-testid="dimension-style"
          data-view={view}
        >
          <header className="dim-style__head">
            <h2 id="dim-style-heading"><Icon name="dimlinear" size={15} />{headerTitle}</h2>
            <IconButton
              icon="close"
              size="xs"
              label={t('dialog.options.close')}
              onClick={view === 'modify' ? cancelModify : onClose}
            />
          </header>
          {view === 'modify' && selectedStyle && draftValues && plan ? (
            <DimensionStyleModify
              style={selectedStyle}
              draft={draftValues}
              plan={plan}
              textStyleOptions={textStyleOptions}
              linetypeOptions={linetypeOptions}
              lineweightOptions={lineweightOptions}
              blockOptions={blockOptions}
              disabled={disabled}
              busy={busy}
              canReset={draft !== null}
              error={error}
              onDraftChange={changeDraft}
              onOpenTextStyle={openTextStyle}
              onOk={() => { void submitModify(); }}
              onCancel={cancelModify}
              onReset={() => { setDraft(null); setError(null); }}
            />
          ) : (
            <>
              <div className="dim-style__body">
                <p className="dim-style__hint">{t('dim_style.hint')}</p>
                {!hasDocument ? (
                  <p className="dim-style__notice" role="status">{t('dim_style.no_document')}</p>
                ) : styles.length === 0 ? (
                  <p className="dim-style__notice" role="status">{t('dim_style.empty')}</p>
                ) : (
                  <>
                    <p className="dim-style__current">
                      {t('dim_style.current_style', { name: current?.name ?? selectedStyle?.name ?? '' })}
                    </p>
                    <div className="dim-style__manager">
                      <div className="dim-style__manager-left">
                        <h3 className="dim-style__section">{t('dim_style.styles')}</h3>
                        <ul className="dim-style__list" role="list" aria-label={t('dim_style.styles')}>
                          {visibleStyles.map(style => (
                            <li key={style.name}>
                              <button
                                type="button"
                                className={['dim-style__row', style.name === selected ? 'is-selected' : ''].filter(Boolean).join(' ')}
                                aria-pressed={style.name === selected}
                                aria-current={style.current ? 'true' : undefined}
                                data-style-name={style.name}
                                disabled={disabled}
                                onClick={() => setSelected(style.name)}
                                onDoubleClick={openModify}
                              >
                                <span className="dim-style__row-name" title={style.name}>{style.name}</span>
                                {style.current ? <span className="dim-style__badge">{t('dim_style.current')}</span> : null}
                              </button>
                            </li>
                          ))}
                        </ul>
                        {visibleStyles.length === 0 && listFilter === 'inUse' && !inUseFilterPending ? (
                          <p className="dim-style__notice" role="status">
                            {t('dim_style.list_in_use_empty')}
                          </p>
                        ) : null}
                        <div className="dim-style__actions-secondary">
                          <Button size="xs" icon="pencil" iconSize={13} disabled={disabled || !selectedStyle} onClick={openRename}>
                            {t('dim_style.rename')}
                          </Button>
                          <Button
                            size="xs"
                            icon="trash"
                            iconSize={13}
                            disabled={disabled || !selectedStyle || deleteBlockReason !== null}
                            title={deleteBlockReason !== null ? t(dimStyleDeleteReasonKey(deleteBlockReason)) : undefined}
                            onClick={openDelete}
                          >
                            {t('dim_style.delete')}
                          </Button>
                          {deleteBlockReason !== null ? (
                            <p className="dim-style__hint" role="status">{t(dimStyleDeleteReasonKey(deleteBlockReason))}</p>
                          ) : null}
                        </div>
                        {mode === 'new' ? (
                          <form className="dim-style__inline" onSubmit={event => { void submitNew(event); }}>
                            <h3 className="dim-style__section">{t('dim_style.new_title')}</h3>
                            <label className="dim-style__inline-field">
                              <span>{t('dim_style.new_name')}</span>
                              <input
                                id="dim-style-new-name"
                                ref={newNameRef}
                                type="text"
                                value={newName}
                                autoComplete="off"
                                spellCheck={false}
                                disabled={busy}
                                onChange={event => { setNewName(event.target.value); setError(null); }}
                              />
                            </label>
                            <label className="dim-style__inline-field">
                              <span>{t('dim_style.start_with')}</span>
                              <select
                                id="dim-style-new-base"
                                value={newBase}
                                disabled={busy}
                                onChange={event => setNewBase(event.target.value)}
                              >
                                {styles.map(style => (
                                  <option key={style.name} value={style.name}>{style.name}</option>
                                ))}
                              </select>
                            </label>
                            <label className="dim-style__check" data-pending="true" title={t('dim_style.pending_tip')}>
                              <input type="checkbox" defaultChecked={false} disabled data-pending="true" />
                              <span>{t('dim_style.annotative')}</span>
                              <span className="dim-style__pending-tag">{t('dim_style.pending_badge')}</span>
                            </label>
                            <label className="dim-style__inline-field">
                              <span>{t('dim_style.use_for')}</span>
                              <select defaultValue="all" disabled data-pending="true" title={t('dim_style.pending_tip')}>
                                <option value="all">{t('dim_style.use_for_all')}</option>
                              </select>
                            </label>
                            <p className="dim-style__pending-note" data-pending="true">{t('dim_style.new_pending_note')}</p>
                            <div className="dim-style__inline-actions">
                              <Button type="submit" variant="solid" size="xs" disabled={busy}>{t('dim_style.continue')}</Button>
                              <Button size="xs" disabled={busy} onClick={() => setMode('none')}>{t('dialog.options.cancel')}</Button>
                            </div>
                          </form>
                        ) : null}
                        {mode === 'rename' && selectedStyle ? (
                          <form className="dim-style__inline" onSubmit={event => { void submitRename(event); }}>
                            <label className="dim-style__inline-field">
                              <span>{t('dim_style.rename_name')}</span>
                              <input
                                id="dim-style-rename-name"
                                ref={renameNameRef}
                                type="text"
                                value={renameName}
                                autoComplete="off"
                                spellCheck={false}
                                disabled={busy}
                                onChange={event => { setRenameName(event.target.value); setError(null); }}
                              />
                            </label>
                            <div className="dim-style__inline-actions">
                              <Button type="submit" variant="solid" size="xs" disabled={busy}>{t('dim_style.apply_rename')}</Button>
                              <Button size="xs" disabled={busy} onClick={() => setMode('none')}>{t('dialog.options.cancel')}</Button>
                            </div>
                          </form>
                        ) : null}
                        {mode === 'delete' && selectedStyle ? (
                          <div className="dim-style__confirm" role="alert">
                            <span>{t('dim_style.delete_confirm', { name: selectedStyle.name })}</span>
                            {deleteBlockReason !== null ? (
                              <span role="status">{t(dimStyleDeleteReasonKey(deleteBlockReason))}</span>
                            ) : null}
                            <Button
                              size="xs"
                              variant="solid"
                              icon="trash"
                              iconSize={13}
                              disabled={busy || deleteBlockReason !== null}
                              onClick={() => { void confirmDelete(); }}
                            >
                              {t('dim_style.delete')}
                            </Button>
                            <Button size="xs" disabled={busy} onClick={() => setMode('none')}>
                              {t('dialog.options.cancel')}
                            </Button>
                          </div>
                        ) : null}
                        <div className="dim-style__list-controls">
                          <label className="dim-style__inline-field">
                            <span>{t('dim_style.list')}</span>
                            <select
                              id="dim-style-list-filter"
                              value={listFilter}
                              disabled={disabled}
                              onChange={event => setListFilter(event.target.value as DimStyleListFilterId)}
                            >
                              {DIM_STYLE_LIST_FILTERS.map(filter => {
                                const pending = dimStyleListFilterPending(filter.id, styles);
                                return pending ? (
                                  <option key={filter.id} value={filter.id} disabled>
                                    {t(filter.labelKey)} ({t('dim_style.pending_badge')})
                                  </option>
                                ) : (
                                  <option key={filter.id} value={filter.id}>{t(filter.labelKey)}</option>
                                );
                              })}
                            </select>
                          </label>
                          {inUseFilterPending ? (
                            <p className="dim-style__pending-note" data-pending="true">
                              {t('dim_style.list_pending')}
                            </p>
                          ) : null}
                          <label className="dim-style__check" data-pending="true" title={t('dim_style.pending_tip')}>
                            <input type="checkbox" defaultChecked={false} disabled data-pending="true" />
                            <span>{t('dim_style.xrefs')}</span>
                            <span className="dim-style__pending-tag">{t('dim_style.pending_badge')}</span>
                          </label>
                          <p className="dim-style__pending-note" data-pending="true">
                            {t('dim_style.manager_pending_note')}
                          </p>
                        </div>
                      </div>
                      <div className="dim-style__manager-center">
                        <h3 className="dim-style__preview-title">
                          {t('dim_style.preview_of', { name: selectedStyle?.name ?? '' })}
                        </h3>
                        <div className="dim-style__preview-box" data-testid="dim-style-preview">
                          {selectedStyle && draftValues ? (
                            <dl className="dim-style__preview-grid">
                              {DIM_STYLE_PREVIEW_FIELDS.map(field => (
                                <React.Fragment key={field}>
                                  <dt>{t(dimStyleFieldLabelKey(field))}</dt>
                                  <dd>{draftValues[field]}</dd>
                                </React.Fragment>
                              ))}
                            </dl>
                          ) : null}
                          <p className="dim-style__preview-note">{t('dim_style.preview_note')}</p>
                        </div>
                        <h3 className="dim-style__section">{t('dim_style.description')}</h3>
                        <p className="dim-style__description" data-testid="dim-style-description">{description}</p>
                      </div>
                      <div className="dim-style__manager-actions">
                        <Button
                          size="xs"
                          icon="check"
                          iconSize={13}
                          disabled={disabled || !selectedStyle || selectedStyle.current}
                          onClick={() => { void setCurrent(); }}
                        >
                          {t('dim_style.set_current')}
                        </Button>
                        <Button size="xs" icon="plus" iconSize={13} disabled={disabled || styles.length === 0} onClick={openNew}>
                          {t('dim_style.new')}
                        </Button>
                        <Button size="xs" icon="pencil" iconSize={13} disabled={disabled || !selectedStyle} onClick={openModify}>
                          {t('dim_style.modify')}
                        </Button>
                        <Button size="xs" disabled data-pending="true" title={t('dim_style.pending_tip')}>
                          {t('dim_style.override')}
                        </Button>
                        <Button size="xs" icon="list" iconSize={13} disabled={disabled || styles.length === 0} onClick={openCompare}>
                          {t('dim_style.compare')}
                        </Button>
                      </div>
                    </div>
                  </>
                )}
                {error !== null ? <p className="dim-style__error" role="alert">{error}</p> : null}
              </div>
              <footer className="dim-style__footer">
                <Button onClick={onClose}>{t('dialog.options.close')}</Button>
                <Button disabled data-pending="true" title={t('dim_style.pending_tip')}>{t('dim_style.help')}</Button>
              </footer>
            </>
          )}
        </section>
      </div>
      {compareTarget !== null ? (
        <DimensionStyleCompare
          styles={styles}
          initialCompare={compareTarget.compare}
          initialWith={compareTarget.with}
          onClose={() => setCompareTarget(null)}
        />
      ) : null}
    </>,
    document.body,
  );
}
