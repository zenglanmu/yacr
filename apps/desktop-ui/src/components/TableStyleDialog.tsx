// AutoCAD-style Table Style dialog (bare TABLESTYLE).
//
// Edits the single selected TABLE's style snapshot from `cad_status.tableStyle`
// through the existing typed `TABLESTYLE` write path. The exposed fields are the
// style name/description/margins, title/header visibility and the three row sets
// (height, text style, alignment); per-row colour/fill/border/lineweight fields
// stay on the typed form and are named in the boundary note.
import React, { useEffect, useMemo, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  TABLE_ALIGNMENT_CODES,
  TABLE_ROW_KEYS,
  tableRowLinked,
  tableStyleDraft,
  tableStylePlan,
  tableStyleState,
} from '../cad/table-style.ts';
import type { TableRowDraft, TableRowKey, TableStyleDraft } from '../cad/table-style.ts';
import { textStyleRows } from '../properties/text-style.ts';
import './table-style.css';

export interface TableStyleDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function TableStyleDialog({ onClose }: TableStyleDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const style = useMemo(() => tableStyleState(shell.status), [shell.status?.tableStyle]);
  const [draft, setDraft] = useState<TableStyleDraft | null>(null);
  const [rowTab, setRowTab] = useState<TableRowKey>('data');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;

  const activeDraft = draft ?? (style ? tableStyleDraft(style) : null);
  const plan = style && activeDraft ? tableStylePlan(style, activeDraft) : null;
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
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      event.preventDefault();
      event.stopPropagation();
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose]);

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

  async function apply(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!plan || !plan.changed || plan.errorKey !== null || plan.command === null || busy) return;
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(plan.command);
      setDraft(null);
    } catch (reason) {
      setError(t('table_style.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  const disabled = busy || !hasDocument || style === null || activeDraft === null;
  const activeRow = activeDraft ? activeDraft.rows[rowTab] : null;

  return createPortal(
    <div
      className="table-style__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        className="table-style"
        role="dialog"
        aria-modal="true"
        aria-labelledby="table-style-heading"
        data-testid="table-style"
      >
        <header className="table-style__head">
          <h2 id="table-style-heading"><Icon name="table" size={15} />{t('table_style.title')}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <div className="table-style__body">
          <p className="table-style__hint">{t('table_style.hint')}</p>
          {!hasDocument ? (
            <p className="table-style__notice" role="status">{t('table_style.no_document')}</p>
          ) : style === null || activeDraft === null || activeRow === null ? (
            <p className="table-style__notice" role="status">{t('table_style.no_table')}</p>
          ) : (
            <form className="table-style__form" onSubmit={event => { void apply(event); }}>
              <div className="table-style__layout">
                <div className="table-style__left">
                  <section className="table-style__card">
                    <h3 className="table-style__section">{t('table_style.general_section')}</h3>
                    <label className="table-style__field">
                      <span>{t('table_style.name')}</span>
                      <input
                        id="table-style-name"
                        type="text"
                        value={activeDraft.name}
                        autoComplete="off"
                        spellCheck={false}
                        disabled={disabled}
                        onChange={event => patch({ name: event.target.value })}
                      />
                    </label>
                    <label className="table-style__field">
                      <span>{t('table_style.description')}</span>
                      <input
                        id="table-style-description"
                        type="text"
                        value={activeDraft.description}
                        autoComplete="off"
                        spellCheck={false}
                        disabled={disabled}
                        onChange={event => patch({ description: event.target.value })}
                      />
                    </label>
                  </section>
                  <section className="table-style__card">
                    <h3 className="table-style__section">{t('table_style.margins_section')}</h3>
                    <div className="table-style__two">
                      <label className="table-style__field">
                        <span>{t('table_style.margin_horizontal')}</span>
                        <input
                          id="table-style-margin-horizontal"
                          type="text"
                          inputMode="decimal"
                          value={activeDraft.horizontalMargin}
                          autoComplete="off"
                          spellCheck={false}
                          disabled={disabled}
                          onChange={event => patch({ horizontalMargin: event.target.value })}
                        />
                      </label>
                      <label className="table-style__field">
                        <span>{t('table_style.margin_vertical')}</span>
                        <input
                          id="table-style-margin-vertical"
                          type="text"
                          inputMode="decimal"
                          value={activeDraft.verticalMargin}
                          autoComplete="off"
                          spellCheck={false}
                          disabled={disabled}
                          onChange={event => patch({ verticalMargin: event.target.value })}
                        />
                      </label>
                    </div>
                  </section>
                  <section className="table-style__card">
                    <h3 className="table-style__section">{t('table_style.titles_section')}</h3>
                    <label className="table-style__check">
                      <input
                        id="table-style-title-shown"
                        type="checkbox"
                        checked={activeDraft.titleShown}
                        disabled={disabled}
                        onChange={event => patch({ titleShown: event.target.checked })}
                      />
                      <span>{t('table_style.title_shown')}</span>
                    </label>
                    <label className="table-style__check">
                      <input
                        id="table-style-header-shown"
                        type="checkbox"
                        checked={activeDraft.headerShown}
                        disabled={disabled}
                        onChange={event => patch({ headerShown: event.target.checked })}
                      />
                      <span>{t('table_style.header_shown')}</span>
                    </label>
                  </section>
                </div>
                <div className="table-style__right">
                  <section className="table-style__card">
                    <h3 className="table-style__section">{t('table_style.rows_section')}</h3>
                    <div className="table-style__tabs" role="tablist" aria-label={t('table_style.rows_section')}>
                      {TABLE_ROW_KEYS.map(kind => (
                        <button
                          key={kind}
                          type="button"
                          role="tab"
                          aria-selected={kind === rowTab}
                          data-table-row-tab={kind}
                          className={['table-style__tab', kind === rowTab ? 'is-selected' : ''].filter(Boolean).join(' ')}
                          disabled={busy}
                          onClick={() => setRowTab(kind)}
                        >
                          {t(`table_style.row.${kind}`)}
                        </button>
                      ))}
                    </div>
                    {rowTab !== 'data' && tableRowLinked(style, rowTab) ? (
                      <p className="table-style__linked">{t('table_style.row_linked')}</p>
                    ) : null}
                    <label className="table-style__field">
                      <span>{t('table_style.row_height')}</span>
                      <input
                        id="table-style-row-height"
                        type="text"
                        inputMode="decimal"
                        value={activeRow.textHeight}
                        autoComplete="off"
                        spellCheck={false}
                        disabled={disabled}
                        onChange={event => patchRow(rowTab, { textHeight: event.target.value })}
                      />
                    </label>
                    <label className="table-style__field">
                      <span>{t('table_style.row_text_style')}</span>
                      <select
                        id="table-style-row-textstyle"
                        value={activeRow.textStyleName}
                        disabled={disabled}
                        onChange={event => patchRow(rowTab, { textStyleName: event.target.value })}
                      >
                        {textStyles.length === 0 && activeRow.textStyleName === '' ? (
                          <option value="">{t('table_style.row_text_style')}</option>
                        ) : null}
                        {textStyles.map(name => (
                          <option key={name} value={name}>{name}</option>
                        ))}
                      </select>
                    </label>
                    <label className="table-style__field">
                      <span>{t('table_style.row_alignment')}</span>
                      <select
                        id="table-style-row-align"
                        value={activeRow.alignment}
                        disabled={disabled}
                        onChange={event => patchRow(rowTab, { alignment: event.target.value as TableRowDraft['alignment'] })}
                      >
                        {TABLE_ALIGNMENT_CODES.map(code => (
                          <option key={code} value={code}>{code}</option>
                        ))}
                      </select>
                    </label>
                  </section>
                  <section className="table-style__card">
                    <h3 className="table-style__section">{t('table_style.boundary_section')}</h3>
                    <p className="table-style__note">{t('table_style.boundary_note')}</p>
                  </section>
                </div>
              </div>
              {plan?.errorKey !== null && plan?.errorKey !== undefined ? (
                <p className="table-style__error" role="alert">{t(plan.errorKey)}</p>
              ) : null}
              {error !== null ? <p className="table-style__error" role="alert">{error}</p> : null}
              <div className="table-style__actions">
                <Button
                  size="xs"
                  disabled={disabled || draft === null}
                  onClick={() => { setDraft(null); setError(null); }}
                >
                  {t('table_style.reset')}
                </Button>
                <Button
                  type="submit"
                  variant="solid"
                  size="xs"
                  icon="check"
                  iconSize={13}
                  disabled={disabled || !plan || !plan.changed || plan.errorKey !== null}
                  aria-busy={busy || undefined}
                >
                  {t('table_style.apply')}
                </Button>
              </div>
            </form>
          )}
        </div>
        <footer className="table-style__footer">
          <Button onClick={onClose}>{t('dialog.options.close')}</Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
