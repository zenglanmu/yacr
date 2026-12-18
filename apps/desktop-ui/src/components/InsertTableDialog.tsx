// Insert Table dialog (bare `TABLE`).
//
// The layout follows the reference insert-table form: the left column carries
// `Table style` and `Insert options` (with the `Preview` switch and its grid),
// the right column carries `Insertion behavior`, `Column & row settings` and
// `Set cell styles`, and the footer carries `OK` / `Cancel` / `Help`.
//
// Real: the reference defaults plus the real reported cursor point seed the draft
// (`cad/insert-table-dialog.ts`), the six values that the host's `TABLE` command
// actually takes are editable, `Preview` shows the real grid those counts
// describe, and `OK` submits the assembled line through the one command funnel
// (`shell.submitCommand`), which is what creates the table.
//
// Pending: this build's `TABLE` has no named table-style table, no data link
// manager, no data extraction, no window insertion and no title/header/data cell
// styles on creation, so those controls are disabled placeholders carrying the
// pending title and the visible pending note. The dialog never fabricates a value
// for them and never claims a table was created: OK is admissible only for a line
// the host admits right now, and the host's own verdict (the `table.created`
// diagnostic or a named refusal) lands on the command line and in the command
// log, exactly like a typed `TABLE ...` line.
import React, { useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import {
  INSERT_TABLE_CELL_STYLE_ROWS,
  insertTableCellPreview,
  insertTableDefaults,
  insertTableFieldErrors,
  insertTableModel,
  insertTableOkAllowed,
  insertTablePlan,
} from '../cad/insert-table-dialog.ts';
import type { InsertTableDraft } from '../cad/insert-table-dialog.ts';
import './insert-table-dialog.css';

export interface InsertTableDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function InsertTableDialog({ onClose }: InsertTableDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const initialRef = useRef<HTMLButtonElement | null>(null);
  // The readiness, the loading flag and the reported table-style name are read
  // live; only the seed draft is frozen on open, because the default origin is
  // the cursor position at the moment the dialog appeared and a later poll must
  // not overwrite a value the user is editing.
  const model = insertTableModel(shell.status);
  const [draft, setDraft] = useState<InsertTableDraft>(() => insertTableDefaults(shell.status));
  const [preview, setPreview] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const plan = insertTablePlan(draft);
  const errors = insertTableFieldErrors(draft);
  const grid = preview ? insertTableCellPreview(draft) : null;
  const shellBusy = busy || shell.pending;
  // Admission is the funnel's own rule: a line the host does not admit (no
  // document, no `TABLE` in this carrier's vocabulary, or a command in flight) is
  // reported before it can be sent, never as a refusal after the fact.
  const admitted = plan.command !== null && shell.canCommand(plan.command);
  const canOk = insertTableOkAllowed(shell.status, shellBusy, plan.command) && admitted;
  const [openWithOk] = useState(() => canOk);

  useConfirmDialogFocus({ dialog: dialogRef, initial: initialRef }, onClose);

  const pendingTitle = t('insert_table_dialog.pending.hint');
  const realTitle = t('insert_table_dialog.real.hint');
  const loading = model.loading;

  const okTitle = !model.hasDocument
    ? t(loading ? 'insert_table_dialog.loading' : 'insert_table_dialog.no_document')
    : shellBusy
      ? t('linux.busy')
      : plan.command !== null && !admitted
        ? t('insert_table_dialog.error.not_admitted')
        : undefined;

  function setField(field: keyof InsertTableDraft, value: string): void {
    setDraft(current => ({ ...current, [field]: value }));
  }

  async function runInsert(): Promise<void> {
    if (busy || !canOk || plan.command === null) return;
    const line = plan.command;
    setBusy(true);
    setError(null);
    try {
      // The one funnel: admission, the pre-save gate, the router and the command
      // log all run exactly as they do for a typed line.
      await shell.submitCommand(line);
    } catch (reason) {
      setError(t('insert_table_dialog.error.failed', { reason: reasonText(reason) }));
      setBusy(false);
      return;
    }
    setBusy(false);
    onClose();
  }

  return createPortal(
    <div
      className="insert-table-dialog__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <div
        ref={dialogRef}
        className="insert-table-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="insert-table-dialog-heading"
        data-testid="insert-table-dialog"
        tabIndex={-1}
      >
        <header className="insert-table-dialog__head">
          <h2 id="insert-table-dialog-heading">
            <Icon name="table" size={15} />
            {t('insert_table_dialog.title')}
          </h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('insert_table_dialog.close')}
            onClick={onClose}
          />
        </header>
        <div className="insert-table-dialog__body">
          <p id="insert-table-dialog-pending-note" className="insert-table-dialog__pending" role="note">
            {t('insert_table_dialog.pending.note')}
          </p>
          {!model.hasDocument ? (
            <p className="insert-table-dialog__notice" role="status">
              {loading ? t('insert_table_dialog.loading') : t('insert_table_dialog.no_document')}
            </p>
          ) : null}

          <div className="insert-table-dialog__columns">
            <div className="insert-table-dialog__column">
              <section
                className="insert-table-dialog__group"
                aria-labelledby="insert-table-dialog-style-heading"
                data-testid="insert-table-dialog-table-style"
              >
                <h3 id="insert-table-dialog-style-heading" className="insert-table-dialog__group-title">
                  {t('insert_table_dialog.group.table_style')}
                  <span className="insert-table-dialog__tag">{t('insert_table_dialog.pending.tag')}</span>
                </h3>
                <div className="insert-table-dialog__row">
                  <label className="insert-table-dialog__label" htmlFor="insert-table-dialog-style">
                    {t('insert_table_dialog.field.table_style')}
                  </label>
                  <select
                    id="insert-table-dialog-style"
                    className="insert-table-dialog__control"
                    disabled
                    title={pendingTitle}
                    aria-describedby="insert-table-dialog-pending-note insert-table-dialog-style-hint"
                  >
                    <option>
                      {model.tableStyleName ?? t('insert_table_dialog.value.no_style')}
                    </option>
                  </select>
                  <IconButton
                    icon="more"
                    size="xs"
                    disabled
                    label={t('insert_table_dialog.field.style_new')}
                    title={pendingTitle}
                    aria-describedby="insert-table-dialog-pending-note"
                  />
                </div>
                <p id="insert-table-dialog-style-hint" className="insert-table-dialog__note">
                  {t('insert_table_dialog.hint.table_style')}
                </p>
              </section>

              <section
                className="insert-table-dialog__group"
                aria-labelledby="insert-table-dialog-options-heading"
                data-testid="insert-table-dialog-insert-options"
              >
                <h3 id="insert-table-dialog-options-heading" className="insert-table-dialog__group-title">
                  {t('insert_table_dialog.group.insert_options')}
                </h3>
                <label className="insert-table-dialog__radio" title={realTitle}>
                  <input
                    type="radio"
                    name="insert-table-dialog-insert-option"
                    checked
                    readOnly
                  />
                  <span>{t('insert_table_dialog.option.empty_table')}</span>
                </label>
                <label className="insert-table-dialog__radio" title={pendingTitle}>
                  <input
                    type="radio"
                    name="insert-table-dialog-insert-option"
                    disabled
                    aria-describedby="insert-table-dialog-pending-note"
                  />
                  <span>{t('insert_table_dialog.option.data_link')}</span>
                </label>
                <div className="insert-table-dialog__row insert-table-dialog__row--indent">
                  <select
                    className="insert-table-dialog__control"
                    disabled
                    title={pendingTitle}
                    aria-label={t('insert_table_dialog.option.data_link')}
                    aria-describedby="insert-table-dialog-pending-note"
                  >
                    <option>{t('insert_table_dialog.value.no_data_links')}</option>
                  </select>
                  <IconButton
                    icon="more"
                    size="xs"
                    disabled
                    label={t('insert_table_dialog.field.style_new')}
                    title={pendingTitle}
                    aria-describedby="insert-table-dialog-pending-note"
                  />
                </div>
                <label className="insert-table-dialog__radio" title={pendingTitle}>
                  <input
                    type="radio"
                    name="insert-table-dialog-insert-option"
                    disabled
                    aria-describedby="insert-table-dialog-pending-note"
                  />
                  <span>{t('insert_table_dialog.option.data_extraction')}</span>
                </label>
                <label className="insert-table-dialog__check">
                  <input
                    type="checkbox"
                    checked={preview}
                    onChange={event => setPreview(event.target.checked)}
                  />
                  <span>{t('insert_table_dialog.option.preview')}</span>
                </label>
              </section>

              {grid !== null ? (
                <section
                  className="insert-table-dialog__preview"
                  aria-label={t('insert_table_dialog.option.preview')}
                  data-testid="insert-table-dialog-preview"
                >
                  <div
                    className="insert-table-dialog__grid"
                    style={{ gridTemplateColumns: `repeat(${grid.columns}, minmax(0, 1fr))` }}
                  >
                    {Array.from({ length: grid.columns * grid.rows }, (_unused, index) => (
                      <span key={index} className="insert-table-dialog__cell" />
                    ))}
                  </div>
                  <p className="insert-table-dialog__note">{t('insert_table_dialog.preview.note')}</p>
                  {grid.clipped ? (
                    <p className="insert-table-dialog__note">
                      {t('insert_table_dialog.preview.clipped', {
                        shown_columns: grid.columns,
                        shown_rows: grid.rows,
                      })}
                    </p>
                  ) : null}
                </section>
              ) : null}
            </div>

            <div className="insert-table-dialog__column">
              <section
                className="insert-table-dialog__group"
                aria-labelledby="insert-table-dialog-behavior-heading"
                data-testid="insert-table-dialog-insertion-behavior"
              >
                <h3 id="insert-table-dialog-behavior-heading" className="insert-table-dialog__group-title">
                  {t('insert_table_dialog.group.insertion_behavior')}
                </h3>
                <label className="insert-table-dialog__radio" title={realTitle}>
                  <input
                    type="radio"
                    name="insert-table-dialog-behavior"
                    checked
                    readOnly
                  />
                  <span>{t('insert_table_dialog.option.insertion_point')}</span>
                </label>
                <label className="insert-table-dialog__radio" title={pendingTitle}>
                  <input
                    type="radio"
                    name="insert-table-dialog-behavior"
                    disabled
                    aria-describedby="insert-table-dialog-pending-note"
                  />
                  <span>{t('insert_table_dialog.option.insertion_window')}</span>
                </label>
                <div className="insert-table-dialog__row">
                  <label className="insert-table-dialog__label" htmlFor="insert-table-dialog-origin-x">
                    {t('insert_table_dialog.field.insertion_x')}
                  </label>
                  <input
                    id="insert-table-dialog-origin-x"
                    className="insert-table-dialog__control insert-table-dialog__control--short"
                    type="text"
                    inputMode="decimal"
                    data-real="true"
                    value={draft.originX}
                    title={realTitle}
                    aria-describedby="insert-table-dialog-origin-hint"
                    aria-invalid={errors.originX !== null || undefined}
                    onChange={event => setField('originX', event.target.value)}
                  />
                  <label className="insert-table-dialog__label" htmlFor="insert-table-dialog-origin-y">
                    {t('insert_table_dialog.field.insertion_y')}
                  </label>
                  <input
                    id="insert-table-dialog-origin-y"
                    className="insert-table-dialog__control insert-table-dialog__control--short"
                    type="text"
                    inputMode="decimal"
                    data-real="true"
                    value={draft.originY}
                    title={realTitle}
                    aria-describedby="insert-table-dialog-origin-hint"
                    aria-invalid={errors.originY !== null || undefined}
                    onChange={event => setField('originY', event.target.value)}
                  />
                </div>
                <p id="insert-table-dialog-origin-hint" className="insert-table-dialog__note">
                  {t('insert_table_dialog.hint.insertion_point')}
                </p>
              </section>

              <section
                className="insert-table-dialog__group"
                aria-labelledby="insert-table-dialog-settings-heading"
                data-testid="insert-table-dialog-column-row-settings"
              >
                <h3 id="insert-table-dialog-settings-heading" className="insert-table-dialog__group-title">
                  {t('insert_table_dialog.group.column_row_settings')}
                </h3>
                <div className="insert-table-dialog__row">
                  <label className="insert-table-dialog__label" htmlFor="insert-table-dialog-columns">
                    {t('insert_table_dialog.field.columns')}
                  </label>
                  <input
                    id="insert-table-dialog-columns"
                    className="insert-table-dialog__control insert-table-dialog__control--short"
                    type="text"
                    inputMode="numeric"
                    data-real="true"
                    value={draft.columns}
                    title={realTitle}
                    aria-invalid={errors.columns !== null || undefined}
                    onChange={event => setField('columns', event.target.value)}
                  />
                  <label className="insert-table-dialog__label" htmlFor="insert-table-dialog-column-width">
                    {t('insert_table_dialog.field.column_width')}
                  </label>
                  <input
                    id="insert-table-dialog-column-width"
                    className="insert-table-dialog__control"
                    type="text"
                    inputMode="decimal"
                    data-real="true"
                    value={draft.columnWidth}
                    title={realTitle}
                    aria-invalid={errors.columnWidth !== null || undefined}
                    onChange={event => setField('columnWidth', event.target.value)}
                  />
                </div>
                <div className="insert-table-dialog__row">
                  <label className="insert-table-dialog__label" htmlFor="insert-table-dialog-rows">
                    {t('insert_table_dialog.field.rows')}
                  </label>
                  <input
                    id="insert-table-dialog-rows"
                    className="insert-table-dialog__control insert-table-dialog__control--short"
                    type="text"
                    inputMode="numeric"
                    data-real="true"
                    value={draft.rows}
                    title={realTitle}
                    aria-invalid={errors.rows !== null || undefined}
                    aria-describedby="insert-table-dialog-rows-hint"
                    onChange={event => setField('rows', event.target.value)}
                  />
                  <label className="insert-table-dialog__label" htmlFor="insert-table-dialog-row-height">
                    {t('insert_table_dialog.field.row_height')}
                  </label>
                  <input
                    id="insert-table-dialog-row-height"
                    className="insert-table-dialog__control insert-table-dialog__control--short"
                    type="text"
                    inputMode="decimal"
                    data-real="true"
                    value={draft.rowHeight}
                    title={realTitle}
                    aria-invalid={errors.rowHeight !== null || undefined}
                    onChange={event => setField('rowHeight', event.target.value)}
                  />
                  <span className="insert-table-dialog__unit">
                    {t('insert_table_dialog.field.unit_lines')}
                  </span>
                </div>
                <p id="insert-table-dialog-rows-hint" className="insert-table-dialog__note">
                  {t('insert_table_dialog.hint.rows')}
                </p>
              </section>

              <section
                className="insert-table-dialog__group"
                aria-labelledby="insert-table-dialog-cell-styles-heading"
                data-testid="insert-table-dialog-cell-styles"
              >
                <h3
                  id="insert-table-dialog-cell-styles-heading"
                  className="insert-table-dialog__group-title"
                >
                  {t('insert_table_dialog.group.set_cell_styles')}
                  <span className="insert-table-dialog__tag">{t('insert_table_dialog.pending.tag')}</span>
                </h3>
                {INSERT_TABLE_CELL_STYLE_ROWS.map(row => (
                  <div key={row.id} className="insert-table-dialog__row">
                    <span className="insert-table-dialog__label insert-table-dialog__label--wide">
                      {t(row.labelKey)}
                    </span>
                    <select
                      className="insert-table-dialog__control"
                      disabled
                      title={pendingTitle}
                      aria-label={t(row.labelKey)}
                      aria-describedby="insert-table-dialog-pending-note"
                    >
                      <option>{t(row.valueKey)}</option>
                    </select>
                  </div>
                ))}
              </section>
            </div>
          </div>

          <div className="insert-table-dialog__messages">
            {plan.errorKey !== null ? (
              <p className="insert-table-dialog__error" role="alert">
                {t(plan.errorKey, plan.errorParams)}
              </p>
            ) : null}
            {plan.errorKey === null && plan.command !== null && !admitted ? (
              <p className="insert-table-dialog__notice" role="status">
                {t('insert_table_dialog.error.not_admitted')}
              </p>
            ) : null}
            {error !== null ? (
              <p className="insert-table-dialog__error" role="alert">{error}</p>
            ) : null}
          </div>
        </div>
        <footer className="insert-table-dialog__footer">
          <span className="insert-table-dialog__spacer" />
          <Button
            ref={openWithOk ? initialRef : undefined}
            size="xs"
            variant="solid"
            disabled={!canOk}
            title={okTitle}
            aria-busy={busy || undefined}
            data-testid="insert-table-dialog-ok"
            onClick={() => { void runInsert(); }}
          >
            {t('insert_table_dialog.ok')}
          </Button>
          <Button
            ref={openWithOk ? undefined : initialRef}
            size="xs"
            onClick={onClose}
          >
            {t('insert_table_dialog.cancel')}
          </Button>
          <Button
            size="xs"
            disabled
            title={pendingTitle}
            aria-describedby="insert-table-dialog-pending-note"
          >
            {t('insert_table_dialog.help')}
          </Button>
        </footer>
      </div>
    </div>,
    document.body,
  );
}
