// Table Style manager, Create New form and three-tab Modify dialog (bare TABLESTYLE).
//
// Edits the single selected TABLE's style snapshot from `cad_status.tableStyle`
// through the existing typed `TABLESTYLE` write path. The manager lists that one
// reported snapshot (the host has no named table-style table), Create New copies
// the snapshot into a new style name through the same `TABLESTYLE` command, and
// Modify maps the existing real fields into the three reference tabs
// (General/Text/Borders). Unmodelled reference controls are disabled and carry
// `data-pending`; the layout model lives in `cad/table-style-layout.ts`.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  TABLE_ROW_KEYS,
  tableRowLinked,
  tableStyleCopyName,
  tableStyleCreatePlan,
  tableStyleDraft,
  tableStyleNewDraftPlan,
  tableStylePlan,
  tableStyleState,
} from '../cad/table-style.ts';
import type { TableRowDraft, TableRowKey, TableStyleDraft } from '../cad/table-style.ts';
import {
  TABLE_STYLE_LIST_FILTERS,
  TABLE_STYLE_MANAGER_ACTIONS,
} from '../cad/table-style-layout.ts';
import type { TableStyleTabId } from '../cad/table-style-layout.ts';
import type { CadTableStyleStatus } from '../cad/cad-status.ts';
import { textStyleRows } from '../properties/text-style.ts';
import { TableStyleModifyDialog } from './TableStyleModifyDialog.tsx';
import './table-style.css';

export interface TableStyleDialogProps {
  readonly onClose: () => void;
}

type DialogMode = 'manager' | 'create' | 'new' | 'modify';

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

/** Standard ACI palette entries used only to colour the preview sample. */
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

function previewColor(token: string): string | undefined {
  const value = token.trim();
  if (/^#[0-9a-fA-F]{6}$/.test(value)) return value;
  const match = /^aci:(\d+)$/.exec(value);
  return match === null ? undefined : PREVIEW_ACI_COLORS[match[1]];
}

function TableStylePreview({
  style,
  draft,
  heading = true,
}: {
  readonly style: CadTableStyleStatus;
  readonly draft: TableStyleDraft;
  readonly heading?: boolean;
}) {
  const { t } = useI18n();
  // The preview draws the table from the real draft values: visible row sets
  // in table direction order, the three sample columns and each row's
  // alignment, colours and four edge visibilities. Nothing here is invented
  // drawing data — it mirrors the selected style snapshot.
  const order: TableRowKey[] = draft.direction === 'up'
    ? ['data', 'header', 'title']
    : ['title', 'header', 'data'];
  const visibleRows = order.filter(kind => kind === 'data'
    || (kind === 'title' ? draft.titleShown : draft.headerShown));
  const previewLabel = `${t('table_style.preview_of')} ${style.name}`;
  return (
    <div className="table-style__preview-wrap">
      {heading ? (
        <h3 className="table-style__section table-style__preview-head">
          {t('table_style.preview_of')} <span title={style.name}>{style.name}</span>
        </h3>
      ) : null}
      <div
        className="table-style__preview"
        role="img"
        aria-label={previewLabel}
        data-preview-table="true"
        data-direction={draft.direction}
      >
        {visibleRows.map(kind => {
          const row = draft.rows[kind];
          const fill = previewColor(row.fillColor);
          const ink = previewColor(row.textColor);
          const border = previewColor(row.borderColor) ?? 'currentColor';
          const edge = (side: 'top' | 'right' | 'bottom' | 'left') => (
            row.borders[side].visible ? `1px solid ${border}` : '1px solid transparent'
          );
          const cellStyle: React.CSSProperties = {
            borderTop: edge('top'),
            borderRight: edge('right'),
            borderBottom: edge('bottom'),
            borderLeft: edge('left'),
            justifyContent: row.alignment.endsWith('L')
              ? 'flex-start'
              : row.alignment.endsWith('R') ? 'flex-end' : 'center',
            alignItems: row.alignment.startsWith('T')
              ? 'flex-start'
              : row.alignment.startsWith('B') ? 'flex-end' : 'center',
            ...(fill === undefined ? {} : { background: fill }),
            ...(ink === undefined ? {} : { color: ink }),
          };
          const cellLabel = t(`table_style.row.${kind}`);
          if (kind === 'title') {
            return (
              <div key={kind} className="table-style__preview-row" data-row={kind}>
                <span
                  className="table-style__preview-cell table-style__preview-cell--title"
                  style={cellStyle}
                >
                  {cellLabel}
                </span>
              </div>
            );
          }
          return (
            <div key={kind} className="table-style__preview-row" data-row={kind}>
              {[0, 1, 2].map(column => (
                <span key={column} className="table-style__preview-cell" style={cellStyle}>
                  {cellLabel}
                </span>
              ))}
            </div>
          );
        })}
      </div>
    </div>
  );
}

export function TableStyleDialog({ onClose }: TableStyleDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const style = useMemo(() => tableStyleState(shell.status), [shell.status?.tableStyle]);
  const [mode, setMode] = useState<DialogMode>('manager');
  const [draft, setDraft] = useState<TableStyleDraft | null>(null);
  const [rowKey, setRowKey] = useState<TableRowKey>('data');
  const [tab, setTab] = useState<TableStyleTabId>('general');
  const [newName, setNewName] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [createError, setCreateError] = useState<string | null>(null);
  const dialogRef = useRef<HTMLElement | null>(null);
  const restoreFocusRef = useRef<Element | null>(null);
  const newButtonRef = useRef<HTMLButtonElement | null>(null);
  const modifyButtonRef = useRef<HTMLButtonElement | null>(null);
  const firstTabRef = useRef<HTMLButtonElement | null>(null);
  const createNameRef = useRef<HTMLInputElement | null>(null);
  const wasModeRef = useRef<DialogMode>('manager');
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;

  const activeDraft = draft ?? (style ? tableStyleDraft(style) : null);
  const plan = style && activeDraft
    ? (mode === 'new' ? tableStyleNewDraftPlan(style, activeDraft) : tableStylePlan(style, activeDraft))
    : null;
  const textStyles = useMemo(() => {
    const names = textStyleRows(shell.status).map(row => row.name);
    if (style && activeDraft) {
      for (const kind of TABLE_ROW_KEYS) {
        const current = activeDraft.rows[kind].textStyleName;
        if (current.trim() !== '' && !names.includes(current)) names.push(current);
      }
    }
    return names;
  }, [shell.status?.textStyles, style, activeDraft]);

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
    if (mode === 'modify' || mode === 'new') firstTabRef.current?.focus?.({ preventScroll: true });
    else if (mode === 'create') {
      createNameRef.current?.focus?.({ preventScroll: true });
      createNameRef.current?.select?.();
    } else if (wasModeRef.current === 'modify' || wasModeRef.current === 'new') {
      modifyButtonRef.current?.focus?.({ preventScroll: true });
    }
    else if (wasModeRef.current === 'create') newButtonRef.current?.focus?.({ preventScroll: true });
    wasModeRef.current = mode;
  }, [mode]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      if (mode === 'manager') onClose();
      else cancelForm();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [mode, onClose]);

  function patch(next: Partial<TableStyleDraft>) {
    if (!style) return;
    setDraft(previous => ({ ...(previous ?? tableStyleDraft(style)), ...next }));
    setError(null);
  }

  function patchRow(kind: TableRowKey, next: Partial<TableRowDraft>) {
    if (!style) return;
    setDraft(previous => {
      const base = previous ?? tableStyleDraft(style);
      return {
        ...base,
        rows: { ...base.rows, [kind]: { ...base.rows[kind], ...next } },
      };
    });
    setError(null);
  }

  function cancelForm() {
    setDraft(null);
    setMode('manager');
    setError(null);
    setCreateError(null);
  }

  function openModify() {
    if (!style || busy) return;
    setDraft(null);
    setTab('general');
    setRowKey('data');
    setError(null);
    setCreateError(null);
    setMode('modify');
  }

  function openCreate() {
    if (!style || busy) return;
    setDraft(null);
    setNewName(tableStyleCopyName(style.name));
    setError(null);
    setCreateError(null);
    setMode('create');
  }

  async function submitCreate(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!style || busy) return;
    const createPlan = tableStyleCreatePlan(style, newName);
    if (createPlan.errorKey !== null) {
      setCreateError(t(createPlan.errorKey));
      return;
    }
    if (createPlan.command === null) return;
    setError(null);
    setCreateError(null);
    setDraft({ ...tableStyleDraft(style), name: newName.trim() });
    setTab('general');
    setRowKey('data');
    setMode('new');
  }

  async function submitModify(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!plan || !plan.changed || plan.errorKey !== null || plan.command === null || busy) return;
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(plan.command);
      setDraft(null);
      setMode('manager');
    } catch (reason) {
      setError(t('table_style.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  const disabled = busy || !hasDocument || style === null || activeDraft === null;
  const linked = style !== null && rowKey !== 'data' ? tableRowLinked(style, rowKey) : false;
  const heading = mode === 'modify' && style !== null
    ? t('table_style.modify_title', { name: style.name })
    : mode === 'new'
      ? t('table_style.new_title', { name: draft?.name.trim() || newName.trim() })
      : mode === 'create'
        ? t('table_style.create_title')
        : t('table_style.title');
  const filter = TABLE_STYLE_LIST_FILTERS[0];

  return createPortal(
    <div
      className="table-style__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        ref={dialogRef}
        tabIndex={-1}
        className="table-style"
        role="dialog"
        aria-modal="true"
        aria-labelledby="table-style-heading"
        data-testid="table-style"
        data-mode={mode}
      >
        <header className="table-style__head">
          <h2 id="table-style-heading"><Icon name="table" size={15} />{heading}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <div className="table-style__body">
          {!hasDocument ? (
            <p className="table-style__notice" role="status">{t('table_style.no_document')}</p>
          ) : style === null || activeDraft === null ? (
            <p className="table-style__notice" role="status">{t('table_style.no_table')}</p>
          ) : mode === 'modify' || mode === 'new' ? (
            <TableStyleModifyDialog
              style={style}
              draft={activeDraft}
              rowKey={rowKey}
              linked={linked}
              textStyleOptions={textStyles}
              activeTab={tab}
              disabled={disabled}
              busy={busy}
              preview={<TableStylePreview style={style} draft={activeDraft} heading={false} />}
              firstTabRef={firstTabRef}
              onTabChange={setTab}
              onRowKeyChange={setRowKey}
              onPatch={patch}
              onPatchRow={patchRow}
              onSubmit={event => { void submitModify(event); }}
            />
          ) : mode === 'create' ? (
            <form
              id="table-style-create-form"
              className="table-style__create"
              onSubmit={event => { void submitCreate(event); }}
              aria-label={t('table_style.create_title')}
              aria-busy={busy || undefined}
            >
              <h3 className="table-style__section">{t('table_style.create_title')}</h3>
              <label className="table-style__field">
                <span>{t('table_style.new_style_name')}</span>
                <input
                  id="table-style-new-name"
                  ref={createNameRef}
                  type="text"
                  value={newName}
                  autoComplete="off"
                  spellCheck={false}
                  disabled={disabled}
                  onChange={event => { setNewName(event.target.value); setCreateError(null); }}
                />
              </label>
              <label className="table-style__field">
                <span>{t('table_style.start_with')}</span>
                <select
                  id="table-style-new-base"
                  value={style.name}
                  disabled={disabled}
                  onChange={() => undefined}
                >
                  <option value={style.name}>{style.name}</option>
                </select>
              </label>
              {createError !== null ? <p className="table-style__error" role="alert">{createError}</p> : null}
            </form>
          ) : (
            <div className="table-style__manager">
              <p className="table-style__current-line">
                <span className="table-style__current-label">{t('table_style.current_style')}</span>{' '}
                <span className="table-style__current-value" data-current-style={style.name}>{style.name}</span>
              </p>
              <div className="table-style__manager-grid">
                <div className="table-style__left">
                  <h3 className="table-style__section">{t('table_style.styles')}</h3>
                  <ul className="table-style__list" role="list">
                    <li>
                      <button
                        type="button"
                        className="table-style__row is-selected"
                        aria-pressed="true"
                        aria-current="true"
                        data-style-name={style.name}
                        disabled={disabled}
                        onClick={() => undefined}
                      >
                        <span className="table-style__row-name" title={style.name}>{style.name}</span>
                      </button>
                    </li>
                  </ul>
                  <label
                    className="table-style__field table-style__pending"
                    data-pending="true"
                    title={filter.pendingKey !== undefined ? t(filter.pendingKey) : undefined}
                  >
                    <span>{t('table_style.list')}</span>
                    <select
                      id="table-style-list-filter"
                      value={t(filter.labelKey)}
                      disabled
                      data-pending="true"
                      title={filter.pendingKey !== undefined ? t(filter.pendingKey) : undefined}
                      aria-label={t('table_style.list')}
                      onChange={() => undefined}
                    >
                      {TABLE_STYLE_LIST_FILTERS.map(item => (
                        <option
                          key={item.id}
                          value={t(item.labelKey)}
                          disabled={!item.enabled}
                          data-pending={item.enabled ? undefined : 'true'}
                          title={item.pendingKey !== undefined ? t(item.pendingKey) : undefined}
                        >
                          {t(item.labelKey)}
                        </option>
                      ))}
                    </select>
                  </label>
                </div>
                <div className="table-style__preview-col">
                  <TableStylePreview style={style} draft={activeDraft} />
                </div>
                <div className="table-style__actions table-style__actions--column">
                  {TABLE_STYLE_MANAGER_ACTIONS.map(action => {
                    if (!action.enabled) {
                      return (
                        <Button
                          key={action.id}
                          size="xs"
                          icon={action.icon}
                          iconSize={13}
                          disabled
                          data-pending="true"
                          title={action.pendingKey !== undefined ? t(action.pendingKey) : undefined}
                        >
                          {t(action.labelKey)}
                        </Button>
                      );
                    }
                    return (
                      <Button
                        key={action.id}
                        ref={action.id === 'new' ? newButtonRef : modifyButtonRef}
                        size="xs"
                        icon={action.icon}
                        iconSize={13}
                        disabled={disabled}
                        onClick={action.id === 'new' ? openCreate : openModify}
                      >
                        {t(action.labelKey)}
                      </Button>
                    );
                  })}
                </div>
              </div>
            </div>
          )}
          {(mode === 'modify' || mode === 'new') && plan?.errorKey !== null && plan?.errorKey !== undefined ? (
            <p className="table-style__error" role="alert">{t(plan.errorKey)}</p>
          ) : null}
          {error !== null ? <p className="table-style__error" role="alert">{error}</p> : null}
        </div>
        <footer className="table-style__footer">
          {mode === 'modify' || mode === 'new' ? (
            <>
              <Button
                size="xs"
                disabled={disabled || draft === null}
                onClick={() => {
                  if (style && mode === 'new') setDraft({ ...tableStyleDraft(style), name: newName.trim() });
                  else setDraft(null);
                  setError(null);
                }}
              >
                {t('table_style.reset')}
              </Button>
              <Button
                type="submit"
                form="table-style-modify-form"
                variant="solid"
                size="xs"
                icon="check"
                iconSize={13}
                disabled={disabled || !plan || !plan.changed || plan.errorKey !== null}
                aria-busy={busy || undefined}
              >
                {t('table_style.ok')}
              </Button>
              <Button size="xs" disabled={busy} onClick={cancelForm}>
                {t('table_style.cancel')}
              </Button>
              <Button
                size="xs"
                disabled
                data-pending="true"
                title={t('table_style.help_pending')}
              >
                {t('table_style.help')}
              </Button>
            </>
          ) : mode === 'create' ? (
            <>
              <Button
                type="submit"
                form="table-style-create-form"
                variant="solid"
                size="xs"
                disabled={disabled || busy}
                aria-busy={busy || undefined}
              >
                {t('table_style.continue')}
              </Button>
              <Button size="xs" disabled={busy} onClick={cancelForm}>
                {t('table_style.cancel')}
              </Button>
              <Button
                size="xs"
                disabled
                data-pending="true"
                title={t('table_style.help_pending')}
              >
                {t('table_style.help')}
              </Button>
            </>
          ) : (
            <>
              <Button size="xs" onClick={onClose}>{t('table_style.close')}</Button>
              <Button
                size="xs"
                disabled
                data-pending="true"
                title={t('table_style.help_pending')}
              >
                {t('table_style.help')}
              </Button>
            </>
          )}
        </footer>
      </section>
    </div>,
    document.body,
  );
}
