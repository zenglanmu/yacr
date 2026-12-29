// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// Table Cell Format dialog (contextual Table > Cell Format > Data Format).
//
// The host is the authority for the write: the fields are seeded from the real
// `cad_status.tableCell.format` triple, the preview mirrors
// `cad_domain::TableCellFormat::render`'s implemented subset and reports a
// refusal instead of inventing a rendering rule, and OK/Apply assemble the
// existing typed `TABLEDIT FORMAT <row> <col> DATATYPE … UNIT … FMT …` line
// through the shared command funnel. Cancel closes without writing; a locked
// or read-only format disables the controls (the host would refuse the same
// edit by name as `tabledit.format_locked`). An older host that omits the
// `format` block keeps the ribbon entry pending and the dialog shows its
// no-cell notice rather than guessing a default triple.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import {
  TABLE_CELL_DATA_TYPES,
  TABLE_CELL_DATA_TYPE_LABEL_KEYS,
  TABLE_CELL_PRECISIONS,
  TABLE_CELL_UNIT_LABEL_KEYS,
  TABLE_CELL_UNIT_TYPES,
  TABLE_ZERO_SUPPRESSIONS,
  TABLE_ZERO_SUPPRESSION_LABEL_KEYS,
  allowedUnitsForDataType,
  parseTableCellDataType,
  parseTableUnitType,
  tableCellFormatEditableSpec,
  tableCellFormatDraft,
  tableCellFormatDraftErrorKey,
  tableCellFormatFieldState,
  tableCellFormatLockedReasonKey,
  tableCellFormatPlan,
  tableCellFormatPreview,
  tableCellFormatResetFormat,
  tableCellFormatSetConversionFactor,
  tableCellFormatSetDataType,
  tableCellFormatSetDecimalSeparator,
  tableCellFormatSetFormatString,
  tableCellFormatSetListSeparator,
  tableCellFormatSetPrefix,
  tableCellFormatSetPrecision,
  tableCellFormatSetSuffix,
  tableCellFormatSetUnit,
  tableCellFormatSetZeroSuppression,
  tableCellFormatState,
} from '../cad/table-cell-format.ts';
import type {
  TableCellDataTypeName,
  TableCellFormatDraft,
  TableCellUnitTypeName,
  TableZeroSuppression,
} from '../cad/table-cell-format.ts';
import './table-cell-format.css';

export interface TableCellFormatDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

/** One labelled row, matching the fixed label column of the other dialogs. */
function Row({ label, children }: { readonly label: string; readonly children: React.ReactNode }) {
  return (
    <div className="table-cell-format__row">
      <span className="table-cell-format__label">{label}</span>
      <div className="table-cell-format__control">{children}</div>
    </div>
  );
}

export function TableCellFormatDialog({ onClose }: TableCellFormatDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const model = useMemo(() => tableCellFormatState(shell.status), [shell.status?.tableCell]);
  const seedKey = model === null
    ? null
    : `${model.cell.entityId}:${model.cell.row}:${model.cell.col}`;
  const [draft, setDraft] = useState<TableCellFormatDraft | null>(null);
  const [seedId, setSeedId] = useState<string | null>(null);
  const [sample, setSample] = useState('1234');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);
  const dialogRef = useRef<HTMLElement | null>(null);
  const firstRef = useRef<HTMLSelectElement | null>(null);
  const hasDocument = Boolean(shell.status?.documentLabel) && !shell.status?.loading;

  // Reseed when the dialog opens on a different cell; a write the user made is
  // kept afterwards so Apply does not snap the fields back to a stale snapshot.
  useEffect(() => {
    if (model === null || seedKey === null) {
      setSeedId(null);
      setDraft(null);
      return;
    }
    if (seedKey === seedId) return;
    setSeedId(seedKey);
    setDraft(tableCellFormatDraft(model.format));
    setSample('1234');
    setError(null);
    setNotice(null);
  }, [seedKey, seedId]);

  useEffect(() => {
    dialogRef.current?.focus?.({ preventScroll: true });
  }, []);

  useEffect(() => {
    if (model !== null) firstRef.current?.focus?.({ preventScroll: true });
  }, [seedKey]);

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

  const values = draft ?? (model !== null ? tableCellFormatDraft(model.format) : null);
  const plan = model !== null && values !== null
    ? tableCellFormatPlan(
      model.format,
      values,
      { row: model.cell.row, col: model.cell.col },
      model.cell.state,
    )
    : null;
  const fields = values !== null ? tableCellFormatFieldState(values) : null;
  const lockKey = model !== null ? tableCellFormatLockedReasonKey(model.cell.state) : null;
  const dataType = values !== null ? parseTableCellDataType(values.dataType) : null;
  const spec = values !== null ? tableCellFormatEditableSpec(values) : null;
  const unitOptions = dataType !== null ? allowedUnitsForDataType(dataType) : TABLE_CELL_UNIT_TYPES;
  const preview = values !== null ? tableCellFormatPreview(values, sample) : null;
  const draftError = values !== null ? tableCellFormatDraftErrorKey(values) : null;
  const disabled = busy || !hasDocument || model === null || values === null;
  const locked = lockKey !== null;
  const admitted = plan !== null && plan.command !== null && shell.canCommand(plan.command);
  const okDisabled = disabled || locked || plan === null || plan.errorKey !== null
    || (plan.changed && !admitted);
  const applyDisabled = okDisabled || plan === null || !plan.changed;

  function update(next: TableCellFormatDraft): void {
    setDraft(next);
    setError(null);
    setNotice(null);
  }

  async function submit(closeAfter: boolean): Promise<void> {
    if (disabled || locked || busy || plan === null) return;
    if (plan.errorKey !== null) {
      setError(t(plan.errorKey));
      return;
    }
    if (!plan.changed || plan.command === null) {
      if (closeAfter) onClose();
      return;
    }
    setBusy(true);
    setError(null);
    setNotice(null);
    try {
      await shell.submitCommand(plan.command);
      setNotice(t('table_cell_format.applied'));
      if (closeAfter) onClose();
    } catch (reason) {
      setError(t('table_cell_format.error.failed', { reason: reasonText(reason) }));
    } finally {
      setBusy(false);
    }
  }

  const pendingNote = t('table_cell_format.pending.note');

  return createPortal(
    <div
      className="table-cell-format__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        ref={dialogRef}
        tabIndex={-1}
        className="table-cell-format"
        role="dialog"
        aria-modal="true"
        aria-labelledby="table-cell-format-heading"
        data-testid="table-cell-format"
      >
        <header className="table-cell-format__head">
          <h2 id="table-cell-format-heading">
            <Icon name="table" size={15} />{t('table_cell_format.title')}
          </h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <form
          className="table-cell-format__form"
          onSubmit={event => { event.preventDefault(); void submit(true); }}
        >
          <div className="table-cell-format__body">
            <p className="table-cell-format__hint">{t('table_cell_format.hint')}</p>
            {!hasDocument ? (
              <p className="table-cell-format__notice" role="status">
                {t('table_cell_format.no_document')}
              </p>
            ) : model === null || values === null || fields === null || preview === null ? (
              <p className="table-cell-format__notice" role="status">
                {t('table_cell_format.no_cell')}
              </p>
            ) : (
              <div className="table-cell-format__layout">
                <div className="table-cell-format__main">
                  <p className="table-cell-format__target">
                    {t('table_cell_format.target', {
                      row: model.cell.row,
                      col: model.cell.col,
                      entityId: model.cell.entityId,
                    })}
                  </p>
                  {lockKey !== null ? (
                    <p className="table-cell-format__notice" role="status" data-locked="true">
                      {t(lockKey)}
                      {lockKey === 'table_cell_format.error.format_locked' ? (
                        <> {t('table_cell_format.note.locked_hint')}</>
                      ) : null}
                    </p>
                  ) : null}
                  <fieldset className="table-cell-format__section" disabled={disabled || locked}>
                    <legend>{t('table_cell_format.section.general')}</legend>
                    <Row label={t('table_cell_format.field.data_type')}>
                      <select
                        ref={firstRef}
                        className="table-cell-format__select"
                        value={dataType ?? ''}
                        disabled={disabled || locked || !fields.dataType}
                        aria-label={t('table_cell_format.field.data_type')}
                        onChange={event => update(tableCellFormatSetDataType(
                          values,
                          event.target.value as TableCellDataTypeName,
                        ))}
                      >
                        {dataType === null ? (
                          <option value="">{values.dataType}</option>
                        ) : null}
                        {TABLE_CELL_DATA_TYPES.map(type => (
                          <option key={type} value={type}>{t(TABLE_CELL_DATA_TYPE_LABEL_KEYS[type])}</option>
                        ))}
                      </select>
                    </Row>
                    <Row label={t('table_cell_format.field.unit')}>
                      <select
                        className="table-cell-format__select"
                        value={parseTableUnitType(values.unitType) ?? ''}
                        disabled={disabled || locked || !fields.unit || dataType === null}
                        aria-label={t('table_cell_format.field.unit')}
                        onChange={event => update(tableCellFormatSetUnit(
                          values,
                          event.target.value as TableCellUnitTypeName,
                        ))}
                      >
                        {parseTableUnitType(values.unitType) === null ? (
                          <option value="">{values.unitType}</option>
                        ) : null}
                        {unitOptions.map(unit => (
                          <option key={unit} value={unit}>{t(TABLE_CELL_UNIT_LABEL_KEYS[unit])}</option>
                        ))}
                      </select>
                    </Row>
                    <Row label={t('table_cell_format.field.format')}>
                      <input
                        className="table-cell-format__input table-cell-format__mono"
                        type="text"
                        value={values.formatString}
                        spellCheck={false}
                        autoComplete="off"
                        placeholder={t('table_cell_format.format_placeholder')}
                        disabled={disabled || locked || !fields.formatString}
                        aria-label={t('table_cell_format.field.format')}
                        onChange={event => update(tableCellFormatSetFormatString(values, event.target.value))}
                      />
                    </Row>
                    {dataType === 'General' || dataType === 'Text' ? (
                      <p className="table-cell-format__note">{t('table_cell_format.note.format_disabled')}</p>
                    ) : null}
                    {fields.parseErrorKey !== null && !fields.storedOnly ? (
                      <p className="table-cell-format__note" role="alert">
                        {t('table_cell_format.note.parse_error', { reason: t(fields.parseErrorKey) })}
                      </p>
                    ) : null}
                    {fields.storedOnly ? (
                      <p className="table-cell-format__note" role="status" data-stored-only="true">
                        {t('table_cell_format.note.stored_only', { type: dataType ?? values.dataType })}
                      </p>
                    ) : null}
                  </fieldset>
                  <fieldset className="table-cell-format__section" disabled={disabled || locked}>
                    <legend>{t('table_cell_format.section.additional')}</legend>
                    <Row label={t('table_cell_format.field.precision')}>
                      <select
                        className="table-cell-format__select"
                        value={String(spec?.precision ?? 2)}
                        disabled={disabled || locked || !fields.precision}
                        aria-label={t('table_cell_format.field.precision')}
                        onChange={event => update(tableCellFormatSetPrecision(values, event.target.value))}
                      >
                        {TABLE_CELL_PRECISIONS.map(precision => (
                          <option key={precision} value={String(precision)}>{precision}</option>
                        ))}
                      </select>
                    </Row>
                    <Row label={t('table_cell_format.field.zero_suppression')}>
                      <select
                        className="table-cell-format__select"
                        value={spec?.zeroSuppression ?? 'none'}
                        disabled={disabled || locked || !fields.zeroSuppression}
                        aria-label={t('table_cell_format.field.zero_suppression')}
                        onChange={event => update(tableCellFormatSetZeroSuppression(
                          values,
                          event.target.value as TableZeroSuppression,
                        ))}
                      >
                        {TABLE_ZERO_SUPPRESSIONS.map(choice => (
                          <option key={choice} value={choice}>
                            {t(TABLE_ZERO_SUPPRESSION_LABEL_KEYS[choice])}
                          </option>
                        ))}
                      </select>
                    </Row>
                    <Row label={t('table_cell_format.field.decimal_separator')}>
                      <input
                        className="table-cell-format__input table-cell-format__char"
                        type="text"
                        value={spec?.decimalSeparator ?? ''}
                        maxLength={1}
                        disabled={disabled || locked || !fields.decimalSeparator}
                        aria-label={t('table_cell_format.field.decimal_separator')}
                        onChange={event => update(tableCellFormatSetDecimalSeparator(values, event.target.value))}
                      />
                    </Row>
                    <Row label={t('table_cell_format.field.list_separator')}>
                      <input
                        className="table-cell-format__input table-cell-format__char"
                        type="text"
                        value={spec?.listSeparator ?? ''}
                        maxLength={1}
                        disabled={disabled || locked || !fields.listSeparator}
                        aria-label={t('table_cell_format.field.list_separator')}
                        onChange={event => update(tableCellFormatSetListSeparator(values, event.target.value))}
                      />
                    </Row>
                    <Row label={t('table_cell_format.field.conversion_factor')}>
                      <input
                        className="table-cell-format__input table-cell-format__mono"
                        type="text"
                        inputMode="decimal"
                        value={spec?.conversionFactor ?? ''}
                        spellCheck={false}
                        autoComplete="off"
                        disabled={disabled || locked || !fields.conversionFactor}
                        aria-label={t('table_cell_format.field.conversion_factor')}
                        onChange={event => update(tableCellFormatSetConversionFactor(values, event.target.value))}
                      />
                    </Row>
                    <div className="table-cell-format__row">
                      <span className="table-cell-format__label">{t('table_cell_format.reset')}</span>
                      <div className="table-cell-format__control">
                        <Button
                          type="button"
                          size="xs"
                          disabled={disabled || locked}
                          onClick={() => update(tableCellFormatResetFormat(values))}
                        >
                          {t('table_cell_format.reset')}
                        </Button>
                      </div>
                    </div>
                  </fieldset>
                  <fieldset className="table-cell-format__section" disabled={disabled || locked}>
                    <legend>{t('table_cell_format.section.symbol')}</legend>
                    <Row label={t('table_cell_format.field.prefix')}>
                      <input
                        className="table-cell-format__input"
                        type="text"
                        value={spec?.prefix ?? ''}
                        disabled={disabled || locked || !fields.prefix}
                        aria-label={t('table_cell_format.field.prefix')}
                        onChange={event => update(tableCellFormatSetPrefix(values, event.target.value))}
                      />
                    </Row>
                    <Row label={t('table_cell_format.field.suffix')}>
                      <input
                        className="table-cell-format__input"
                        type="text"
                        value={spec?.suffix ?? ''}
                        disabled={disabled || locked || !fields.suffix}
                        aria-label={t('table_cell_format.field.suffix')}
                        onChange={event => update(tableCellFormatSetSuffix(values, event.target.value))}
                      />
                    </Row>
                    <Row label={t('table_cell_format.field.symbol')}>
                      <input
                        className="table-cell-format__input"
                        type="text"
                        value=""
                        readOnly
                        disabled
                        data-pending="true"
                        aria-label={t('table_cell_format.field.symbol')}
                      />
                    </Row>
                    <p className="table-cell-format__note" data-pending="true">
                      {t('table_cell_format.note.symbol_pending')}
                    </p>
                    <Row label={t('table_cell_format.field.negative')}>
                      <input
                        className="table-cell-format__input"
                        type="text"
                        value=""
                        readOnly
                        disabled
                        data-pending="true"
                        aria-label={t('table_cell_format.field.negative')}
                      />
                    </Row>
                    <p className="table-cell-format__note" data-pending="true">
                      {t('table_cell_format.note.negative_pending')}
                    </p>
                  </fieldset>
                  {dataType === 'Point' ? (
                    <fieldset className="table-cell-format__section" disabled>
                      <legend>{t('table_cell_format.section.xyz')}</legend>
                      {(['xyz_x', 'xyz_y', 'xyz_z'] as const).map(field => (
                        <Row key={field} label={t(`table_cell_format.field.${field}`)}>
                          <input
                            className="table-cell-format__input"
                            type="text"
                            value=""
                            readOnly
                            disabled
                            data-pending="true"
                            aria-label={t(`table_cell_format.field.${field}`)}
                          />
                        </Row>
                      ))}
                      <p className="table-cell-format__note" data-pending="true">
                        {t('table_cell_format.note.xyz_pending')}
                      </p>
                    </fieldset>
                  ) : null}
                  <fieldset className="table-cell-format__section">
                    <legend>{t('table_cell_format.section.examples')}</legend>
                    <Row label={t('table_cell_format.field.example_value')}>
                      <input
                        className="table-cell-format__input table-cell-format__mono"
                        type="text"
                        value={sample}
                        spellCheck={false}
                        autoComplete="off"
                        disabled={disabled}
                        aria-label={t('table_cell_format.field.example_value')}
                        onChange={event => { setSample(event.target.value); setError(null); setNotice(null); }}
                      />
                    </Row>
                    <div className="table-cell-format__preview">
                      <h3 className="table-cell-format__preview-title">{t('table_cell_format.preview')}</h3>
                      <output
                        className="table-cell-format__preview-text"
                        data-preview="true"
                        aria-label={t('table_cell_format.preview')}
                      >
                        {preview.text}
                      </output>
                      {preview.errorKey !== null ? (
                        <p className="table-cell-format__note" role="status" data-preview-error="true">
                          {t('table_cell_format.preview_fallback', { reason: t(preview.errorKey) })}
                        </p>
                      ) : (
                        <p className="table-cell-format__note">{t('table_cell_format.preview_ok')}</p>
                      )}
                    </div>
                  </fieldset>
                </div>
                <aside className="table-cell-format__pending-col">
                  <h3 className="table-cell-format__section-title">{t('table_cell_format.pending.title')}</h3>
                  <p className="table-cell-format__note">{pendingNote}</p>
                </aside>
              </div>
            )}
            {draftError !== null && !locked ? (
              <p className="table-cell-format__error" role="alert">{t(draftError)}</p>
            ) : null}
            {error !== null ? <p className="table-cell-format__error" role="alert">{error}</p> : null}
            {notice !== null ? <p className="table-cell-format__notice" role="status">{notice}</p> : null}
          </div>
          <footer className="table-cell-format__footer">
            <Button
              type="button"
              size="xs"
              disabled={applyDisabled}
              aria-busy={busy || undefined}
              onClick={() => { void submit(false); }}
            >
              {t('dialog.options.apply')}
            </Button>
            <span className="table-cell-format__spacer" />
            <Button type="submit" variant="solid" icon="check" iconSize={14} disabled={okDisabled}>
              {t('dialog.options.ok')}
            </Button>
            <Button type="button" disabled={busy} onClick={onClose}>
              {t('dialog.options.cancel')}
            </Button>
          </footer>
        </form>
      </section>
    </div>,
    document.body,
  );
}
