// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// Multileader Style Manager + Modify Multileader Style.
//
// Reads the stored `cad_status.mleaderStyles[]` rows and dispatches the existing
// MLEADERSTYLE argument commands (SET / NEW / RENAME / DELETE / MODIFY). The
// host remains the authority for names, ranges, Standard/in-use protection and
// the non-retroactive snapshot rule; this dialog only owns its selection,
// local draft and client-shaped validation. The Manager keeps the official
// list/preview/actions layout; Modify edits the host fields (base plus the 22
// extended columns) in the three official tabs (layout model in
// `properties/mleader-style-layout.ts`).
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  MLEADER_STYLE_LIST_FILTERS,
  currentMLeaderStyle,
  filterMLeaderStyleRows,
  mleaderStyleDeleteBlockKey,
  mleaderStyleDeleteCommand,
  mleaderStyleDraft,
  mleaderStyleListFilterPending,
  mleaderStyleModifyCommand,
  mleaderStyleModifyPlan,
  mleaderStyleNameErrorKey,
  mleaderStyleNewCommand,
  mleaderStyleRenameCommand,
  mleaderStyleRows,
  mleaderStyleSetCommand,
} from '../properties/mleader-style.ts';
import type {
  MLeaderStyleDraft,
  MLeaderStyleField,
  MLeaderStyleListFilterId,
} from '../properties/mleader-style.ts';
import type { MLeaderStyleTabId } from '../properties/mleader-style-layout.ts';
import type { CadMLeaderStyleStatus } from '../cad/cad-status.ts';
import { openTextStyle } from '../chrome/surfaces.ts';
import { MultileaderStyleModifyDialog } from './MultileaderStyleModifyDialog.tsx';
import { textStyleRows } from '../properties/text-style.ts';
import './mleader-style.css';

export interface MultileaderStyleDialogProps {
  readonly onClose: () => void;
}

type InlineMode = 'none' | 'new' | 'rename' | 'delete';

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

/** Basic ACI palette entries used only to colour the preview sample. */
const PREVIEW_ACI_COLORS: Readonly<Record<string, string>> = Object.freeze({
  '1': '#ff0000',
  '2': '#ffff00',
  '3': '#00ff00',
  '4': '#00ffff',
  '5': '#0000ff',
  '6': '#ff00ff',
  '8': '#808080',
  '9': '#c0c0c0',
});

function previewColor(token: string): string {
  const value = token.trim();
  if (/^#[0-9a-fA-F]{6}$/.test(value)) return value;
  const match = /^(\d+)$/.exec(value);
  const named = match === null ? undefined : PREVIEW_ACI_COLORS[match[1]];
  return named ?? 'currentColor';
}

function MleaderStylePreview({
  style,
  draft,
  heading = true,
}: {
  readonly style: CadMLeaderStyleStatus;
  readonly draft: MLeaderStyleDraft;
  readonly heading?: boolean;
}) {
  const { t } = useI18n();
  // A compact leader preview drawn from the real draft values: path type,
  // leader colour, arrowhead size, content type and the default text. Empty
  // default text falls back to the sample label used by the reference dialog.
  const stroke = previewColor(draft.leaderColor);
  const arrowSize = Number(draft.arrowheadSize);
  const arrow = Number.isFinite(arrowSize) && arrowSize > 0
    ? Math.max(3, Math.min(8, arrowSize * 16))
    : 5;
  const textHeight = Number(draft.textHeight);
  const fontSize = Number.isFinite(textHeight) && textHeight > 0
    ? Math.max(9, Math.min(18, textHeight * 60))
    : 12;
  const contentLabel = draft.contentType === '0'
    ? ''
    : draft.contentType === '1'
      ? (draft.blockName.trim() || t('mleader_style.content.block'))
      : (draft.defaultText.trim() || t('mleader_style.ref.defaultText'));
  const textFill = previewColor(draft.textColor);
  const previewLabel = `${t('mleader_style.preview_of')} ${style.name}`;
  return (
    <div className="mleader-style__preview-wrap">
      {heading ? (
        <h3 className="mleader-style__section mleader-style__preview-head">
          {t('mleader_style.preview_of')} <span title={style.name}>{style.name}</span>
        </h3>
      ) : null}
      <div
        className="mleader-style__preview"
        role="img"
        aria-label={previewLabel}
        data-preview-leader="true"
        data-path-type={draft.pathType}
      >
        <svg
          className="mleader-style__preview-svg"
          viewBox="0 0 200 120"
          preserveAspectRatio="xMidYMid meet"
          aria-hidden="true"
        >
          {draft.pathType !== 'INVISIBLE' ? (
            <>
              <path
                className="mleader-style__preview-leader"
                d={draft.pathType === 'SPLINE'
                  ? 'M 14 104 Q 44 84 78 60 L 190 60'
                  : 'M 14 104 L 78 60 L 190 60'}
                fill="none"
                stroke={stroke}
                strokeWidth="1.6"
                strokeLinecap="round"
                strokeLinejoin="round"
              />
              <polygon
                className="mleader-style__preview-arrow"
                points={`14,104 ${14 + arrow},${104 - arrow * 0.5} ${14 + arrow * 0.55},${104 + arrow * 0.75}`}
                fill={stroke}
              />
            </>
          ) : null}
          {contentLabel !== '' ? (
            <text
              className="mleader-style__preview-text"
              x={draft.contentType === '1' ? 100 : 86}
              y={54}
              fill={textFill}
              fontSize={fontSize}
            >
              {contentLabel}
            </text>
          ) : null}
        </svg>
      </div>
    </div>
  );
}

export function MultileaderStyleDialog({ onClose }: MultileaderStyleDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const styles = useMemo(() => mleaderStyleRows(shell.status), [shell.status?.mleaderStyles]);
  const current = useMemo(() => currentMLeaderStyle(styles), [styles]);
  const [selected, setSelected] = useState<string | null>(current?.name ?? styles[0]?.name ?? null);
  const [draft, setDraft] = useState<MLeaderStyleDraft | null>(null);
  const [mode, setMode] = useState<InlineMode>('none');
  const [editing, setEditing] = useState(false);
  const [tab, setTab] = useState<MLeaderStyleTabId>('leaderFormat');
  const [listFilter, setListFilter] = useState<MLeaderStyleListFilterId>('all');
  const [newName, setNewName] = useState('');
  const [newBase, setNewBase] = useState('');
  const [renameName, setRenameName] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const pendingRef = useRef<string | null>(null);
  const newNameRef = useRef<HTMLInputElement | null>(null);
  const renameNameRef = useRef<HTMLInputElement | null>(null);
  const dialogRef = useRef<HTMLElement | null>(null);
  const restoreFocusRef = useRef<Element | null>(null);
  const modifyButtonRef = useRef<HTMLButtonElement | null>(null);
  const firstTabRef = useRef<HTMLButtonElement | null>(null);
  const wasEditingRef = useRef(false);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;

  const visibleStyles = useMemo(
    () => filterMLeaderStyleRows(styles, listFilter),
    [styles, listFilter],
  );
  const inUseFilterPending = useMemo(
    () => mleaderStyleListFilterPending('inUse', styles),
    [styles],
  );
  const selectedStyle = visibleStyles.find(style => style.name === selected) ?? null;
  const draftValues = draft ?? (selectedStyle ? mleaderStyleDraft(selectedStyle) : null);
  const plan = selectedStyle && draftValues ? mleaderStyleModifyPlan(selectedStyle, draftValues) : null;
  const deleteBlockKey = selectedStyle ? mleaderStyleDeleteBlockKey(selectedStyle) : null;
  const textStyleOptions = useMemo(() => {
    const names = textStyleRows(shell.status).map(style => style.name);
    const currentName = selectedStyle?.textStyleName;
    if (typeof currentName === 'string' && currentName.trim() !== '' && !names.includes(currentName)) {
      names.unshift(currentName);
    }
    return names;
  }, [shell.status?.textStyles, selectedStyle?.textStyleName]);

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
    setEditing(false);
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
    restoreFocusRef.current = document.activeElement;
    dialogRef.current?.focus?.({ preventScroll: true });
    return () => {
      const previous = restoreFocusRef.current as HTMLElement | null;
      if (previous && typeof previous.focus === 'function' && previous.isConnected) {
        previous.focus({ preventScroll: true });
      }
    };
  }, []);

  useEffect(() => {
    if (editing) firstTabRef.current?.focus?.({ preventScroll: true });
    else if (wasEditingRef.current) modifyButtonRef.current?.focus?.({ preventScroll: true });
    wasEditingRef.current = editing;
  }, [editing]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose]);

  async function run(line: string | null, pendingName: string | null = null): Promise<boolean> {
    if (line === null) {
      setError(t('mleader_style.error.invalid_name'));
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
      setError(t('mleader_style.error.failed', { reason: reasonText(reason) }));
      return false;
    } finally {
      setBusy(false);
    }
  }

  function openNew() {
    setNewBase(selectedStyle?.name ?? current?.name ?? styles[0]?.name ?? '');
    setNewName('');
    setEditing(false);
    setListFilter('all');
    setMode('new');
    setError(null);
  }

  function openRename() {
    if (!selectedStyle) return;
    setRenameName(selectedStyle.name);
    setEditing(false);
    setMode('rename');
    setError(null);
  }

  function openDelete() {
    if (!selectedStyle || deleteBlockKey !== null) return;
    setMode('delete');
    setError(null);
  }

  function openModify() {
    if (!selectedStyle) return;
    setDraft(null);
    setMode('none');
    setError(null);
    setTab('leaderFormat');
    setEditing(true);
  }

  function cancelModify() {
    setEditing(false);
    setDraft(null);
    setMode('none');
    setError(null);
  }

  async function submitNew(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const nameError = mleaderStyleNameErrorKey(newName, styles.map(style => style.name));
    if (nameError !== null) {
      setError(t(nameError));
      return;
    }
    const name = newName.trim();
    const line = mleaderStyleNewCommand(name, newBase || null);
    await run(line, name);
  }

  async function submitRename(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selectedStyle) return;
    const nameError = mleaderStyleNameErrorKey(renameName, styles.map(style => style.name), selectedStyle.name);
    if (nameError !== null) {
      setError(t(nameError));
      return;
    }
    const next = renameName.trim();
    if (next === selectedStyle.name) {
      setMode('none');
      return;
    }
    const line = mleaderStyleRenameCommand(selectedStyle.name, next);
    await run(line, next);
  }

  async function confirmDelete() {
    if (!selectedStyle || deleteBlockKey !== null) return;
    await run(mleaderStyleDeleteCommand(selectedStyle.name), null);
  }

  async function setCurrent() {
    if (!selectedStyle || selectedStyle.current) return;
    await run(mleaderStyleSetCommand(selectedStyle.name));
  }

  async function submitModify(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selectedStyle || !plan || !plan.changed || plan.errorKey !== null) return;
    const line = mleaderStyleModifyCommand(selectedStyle.name, plan.assignments);
    if (line === null) {
      setError(t('mleader_style.error.invalid_name'));
      return;
    }
    if (await run(line)) {
      setDraft(null);
      setEditing(false);
    }
  }

  function updateField(field: MLeaderStyleField, value: string) {
    if (!selectedStyle) return;
    setDraft(previous => ({ ...(previous ?? mleaderStyleDraft(selectedStyle)), [field]: value }));
    setError(null);
  }

  const disabled = busy || !hasDocument;
  const modifyReady = plan !== null && plan.changed && plan.errorKey === null;

  return createPortal(
    <div
      className="mleader-style__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        ref={dialogRef}
        tabIndex={-1}
        className="mleader-style"
        role="dialog"
        aria-modal="true"
        aria-labelledby="mleader-style-heading"
        data-testid="multileader-style"
        data-mode={editing ? 'modify' : 'manager'}
      >
        <header className="mleader-style__head">
          <h2 id="mleader-style-heading">
            <Icon name="mleader" size={15} />
            {editing && selectedStyle
              ? t('mleader_style.modify_title', { name: selectedStyle.name })
              : t('mleader_style.title')}
          </h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <div className="mleader-style__body">
          {!editing ? (
            <>
              {!hasDocument ? (
                <p className="mleader-style__notice" role="status">{t('mleader_style.no_document')}</p>
              ) : styles.length === 0 ? (
                <p className="mleader-style__notice" role="status">{t('mleader_style.empty')}</p>
              ) : (
                <div className="mleader-style__manager">
                  <p className="mleader-style__current-line">
                    <span className="mleader-style__current-label">{t('mleader_style.current_style')}</span>{' '}
                    <span className="mleader-style__current-value" data-current-style={current?.name ?? ''}>
                      {current?.name ?? '—'}
                    </span>
                  </p>
                  <div className="mleader-style__layout">
                    <div className="mleader-style__left">
                      <h3 className="mleader-style__section">{t('mleader_style.styles')}</h3>
                      <ul className="mleader-style__list" role="list">
                        {visibleStyles.map(style => (
                          <li key={style.name}>
                            <button
                              type="button"
                              className={['mleader-style__row', style.name === selected ? 'is-selected' : ''].filter(Boolean).join(' ')}
                              aria-pressed={style.name === selected}
                              aria-current={style.current ? 'true' : undefined}
                              data-style-name={style.name}
                              disabled={disabled}
                              onClick={() => setSelected(style.name)}
                            >
                              <span className="mleader-style__row-name" title={style.name}>{style.name}</span>
                            </button>
                          </li>
                        ))}
                      </ul>
                      {visibleStyles.length === 0 && listFilter === 'inUse' && !inUseFilterPending ? (
                        <p className="mleader-style__notice" role="status">
                          {t('mleader_style.list_in_use_empty')}
                        </p>
                      ) : null}
                      <label className="mleader-style__list-filter">
                        <span>{t('mleader_style.list')}</span>
                        <select
                          id="mleader-style-list-filter"
                          value={listFilter}
                          disabled={disabled}
                          onChange={event => setListFilter(event.target.value as MLeaderStyleListFilterId)}
                        >
                          {MLEADER_STYLE_LIST_FILTERS.map(filter => {
                            const pending = mleaderStyleListFilterPending(filter.id, styles);
                            return (
                              <option
                                key={filter.id}
                                value={filter.id}
                                disabled={pending}
                                data-pending={pending ? 'true' : undefined}
                                title={filter.pendingKey !== null && pending ? t(filter.pendingKey) : undefined}
                              >
                                {t(filter.labelKey)}
                              </option>
                            );
                          })}
                        </select>
                      </label>
                      {mode === 'new' ? (
                        <fieldset className="mleader-style__inline mleader-style__create-new">
                          <legend>{t('mleader_style.create_new_title')}</legend>
                          <label className="mleader-style__inline-field">
                            <span>{t('mleader_style.new_style_name')}</span>
                            <input
                              id="mleader-style-new-name"
                              ref={newNameRef}
                              type="text"
                              value={newName}
                              autoComplete="off"
                              spellCheck={false}
                              disabled={busy}
                              onChange={event => { setNewName(event.target.value); setError(null); }}
                            />
                          </label>
                          <label className="mleader-style__inline-field">
                            <span>{t('mleader_style.start_with')}</span>
                            <select
                              id="mleader-style-new-base"
                              value={newBase}
                              disabled={busy}
                              onChange={event => setNewBase(event.target.value)}
                            >
                              {styles.map(style => (
                                <option key={style.name} value={style.name}>{style.name}</option>
                              ))}
                            </select>
                          </label>
                          <div className="mleader-style__inline-actions">
                            <Button type="submit" variant="solid" size="xs" disabled={busy}>{t('mleader_style.continue')}</Button>
                            <Button size="xs" disabled={busy} onClick={() => setMode('none')}>{t('mleader_style.cancel')}</Button>
                          </div>
                        </fieldset>
                      ) : null}
                      {mode === 'rename' && selectedStyle ? (
                        <form className="mleader-style__inline" onSubmit={event => { void submitRename(event); }}>
                          <label className="mleader-style__inline-field">
                            <span>{t('mleader_style.rename_name')}</span>
                            <input
                              id="mleader-style-rename-name"
                              ref={renameNameRef}
                              type="text"
                              value={renameName}
                              autoComplete="off"
                              spellCheck={false}
                              disabled={busy}
                              onChange={event => { setRenameName(event.target.value); setError(null); }}
                            />
                          </label>
                          <div className="mleader-style__inline-actions">
                            <Button type="submit" variant="solid" size="xs" disabled={busy}>{t('mleader_style.apply_rename')}</Button>
                            <Button size="xs" disabled={busy} onClick={() => setMode('none')}>{t('mleader_style.cancel')}</Button>
                          </div>
                        </form>
                      ) : null}
                      {mode === 'delete' && selectedStyle ? (
                        <div className="mleader-style__confirm" role="alert">
                          <span>{t('mleader_style.delete_confirm', { name: selectedStyle.name })}</span>
                          <Button
                            size="xs"
                            variant="solid"
                            icon="trash"
                            iconSize={13}
                            disabled={busy || deleteBlockKey !== null}
                            onClick={() => { void confirmDelete(); }}
                          >
                            {t('mleader_style.delete')}
                          </Button>
                          <Button size="xs" disabled={busy} onClick={() => setMode('none')}>
                            {t('mleader_style.cancel')}
                          </Button>
                        </div>
                      ) : null}
                    </div>
                    <div className="mleader-style__preview-col">
                      {selectedStyle && draftValues ? (
                        <MleaderStylePreview style={selectedStyle} draft={draftValues} />
                      ) : (
                        <p className="mleader-style__notice">{t('mleader_style.empty')}</p>
                      )}
                    </div>
                    <div className="mleader-style__actions mleader-style__actions--column">
                      <Button
                        size="xs"
                        icon="check"
                        iconSize={13}
                        disabled={disabled || !selectedStyle || selectedStyle.current}
                        onClick={() => { void setCurrent(); }}
                      >
                        {t('mleader_style.set_current')}
                      </Button>
                      <Button size="xs" icon="plus" iconSize={13} disabled={disabled || styles.length === 0} onClick={openNew}>
                        {t('mleader_style.new')}
                      </Button>
                      <Button
                        ref={modifyButtonRef}
                        size="xs"
                        icon="pencil"
                        iconSize={13}
                        disabled={disabled || !selectedStyle}
                        onClick={openModify}
                      >
                        {t('mleader_style.modify')}
                      </Button>
                      <Button
                        size="xs"
                        icon="trash"
                        iconSize={13}
                        disabled={disabled || !selectedStyle || deleteBlockKey !== null}
                        title={deleteBlockKey !== null ? t(deleteBlockKey) : undefined}
                        onClick={openDelete}
                      >
                        {t('mleader_style.delete')}
                      </Button>
                      <Button
                        size="xs"
                        disabled={disabled || !selectedStyle}
                        data-extension="true"
                        title={t('mleader_style.rename_extension')}
                        onClick={openRename}
                      >
                        {t('mleader_style.rename')}
                      </Button>
                    </div>
                  </div>
                </div>
              )}
            </>
          ) : selectedStyle && draftValues && plan ? (
            <MultileaderStyleModifyDialog
              styleName={selectedStyle.name}
              draft={draftValues}
              plan={plan}
              textStyleOptions={textStyleOptions}
              onOpenTextStyle={openTextStyle}
              activeTab={tab}
              disabled={disabled}
              busy={busy}
              preview={<MleaderStylePreview style={selectedStyle} draft={draftValues} heading={false} />}
              firstTabRef={firstTabRef}
              onTabChange={setTab}
              onFieldChange={updateField}
              onSubmit={event => { void submitModify(event); }}
            />
          ) : (
            <p className="mleader-style__notice">{t('mleader_style.empty')}</p>
          )}
          {error !== null ? <p className="mleader-style__error" role="alert">{error}</p> : null}
        </div>
        <footer className="mleader-style__footer">
          {editing ? (
            <>
              <Button
                size="xs"
                disabled={disabled || draft === null}
                onClick={() => { setDraft(null); setError(null); }}
              >
                {t('mleader_style.reset')}
              </Button>
              <Button
                type="submit"
                form="mleader-style-modify-form"
                variant="solid"
                size="xs"
                icon="check"
                iconSize={13}
                disabled={disabled || !modifyReady}
                aria-busy={busy || undefined}
              >
                {t('mleader_style.ok')}
              </Button>
              <Button size="xs" disabled={busy} onClick={cancelModify}>
                {t('mleader_style.cancel')}
              </Button>
              <Button
                size="xs"
                disabled
                data-pending="true"
                title={t('mleader_style.help_pending')}
              >
                {t('mleader_style.help')}
              </Button>
            </>
          ) : (
            <>
              <Button onClick={onClose}>{t('mleader_style.close')}</Button>
              <Button
                disabled
                data-pending="true"
                title={t('mleader_style.help_pending')}
              >
                {t('mleader_style.help')}
              </Button>
            </>
          )}
        </footer>
      </section>
    </div>,
    document.body,
  );
}
