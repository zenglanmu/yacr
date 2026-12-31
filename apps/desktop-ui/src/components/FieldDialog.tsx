// Field dialog (bare `FIELD`).
//
// Layout follows the reference form: the left column carries `Field category`
// and `Field names`, the right column carries the read-only `Field value` and
// the `Format` list, the full-width area below shows the read-only `Field
// expression`, and the footer holds `OK` / `Cancel` / `Help`. The insertion
// point and optional height are one additional neutral section for this
// build's typed creation line.
//
// Real: the category list contains only the supported subset (All, Date &
// Time, Document); the field list filters with it; Date offers real date
// pictures and Document offers the five summary properties with the four text
// case formats; the value preview is the real reported document property or
// the current UTC clock formatted with the selected picture (or `----`); the
// expression is the exact field code the host will store; and `OK` submits
// `FIELD <category> <name> [FORMAT <fmt>] AT <x> <y> [HEIGHT <h>]` through the
// one command funnel. The host owns evaluation and every refusal, and its
// message is shown verbatim.
//
// Not available: the other field categories, nested/table fields, automatic
// field update and the in-place editor insertion. There are no fake controls
// for them; only `Help` stays disabled with the short neutral status.
import React, { useCallback, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import {
  FIELD_CATEGORY_OPTIONS,
  fieldById,
  fieldDraftDefaults,
  fieldExpression,
  fieldFormatOptions,
  fieldHasDocument,
  fieldNamesForCategory,
  fieldOkAllowed,
  fieldPlan,
  fieldPreviewText,
  defaultFieldForCategory,
  defaultFieldFormat,
  normalizeFieldFormat,
} from '../cad/field-dialog.ts';
import type {
  FieldCategoryId,
  FieldDraft,
} from '../cad/field-dialog.ts';
import './field-dialog.css';

export interface FieldDialogProps {
  readonly onClose: () => void;
}

function reasonText(error: unknown): string {
  return error instanceof Error ? error.message : String(error ?? '');
}

export function FieldDialog({ onClose }: FieldDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const initialRef = useRef<HTMLButtonElement | null>(null);
  const hasDocument = fieldHasDocument(shell.status);
  const loading = shell.status?.loading === true;
  const [category, setCategory] = useState<FieldCategoryId>('all');
  const [fieldId, setFieldId] = useState<string>(() => defaultFieldForCategory('all').id);
  const [formatId, setFormatId] = useState<string>(
    () => defaultFieldFormat(defaultFieldForCategory('all')),
  );
  const [draft, setDraft] = useState<FieldDraft>(() => fieldDraftDefaults(shell.status));
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const fields = fieldNamesForCategory(category);
  const field = fieldById(fieldId) ?? defaultFieldForCategory(category);
  const selectedFormat = normalizeFieldFormat(field, formatId);
  const formats = fieldFormatOptions(field);
  const preview = fieldPreviewText(shell.status, field, selectedFormat);
  const expression = fieldExpression(field, selectedFormat);
  const plan = fieldPlan(field, selectedFormat, draft);
  const shellBusy = busy || shell.pending;
  const admitted = plan.kind === 'command' && shell.canCommand(plan.command);
  const canOk = fieldOkAllowed(shell.status, shellBusy, plan) && admitted;
  const [openWithOk] = useState(() => canOk);

  // A write in flight keeps the dialog open: fields and the footer actions are
  // disabled while busy, so Escape, the backdrop and Close/Cancel share one
  // lock instead of dismissing the dialog behind the pending command.
  const requestClose = useCallback(() => {
    if (busy) return;
    onClose();
  }, [busy, onClose]);

  useConfirmDialogFocus({ dialog: dialogRef, initial: initialRef }, requestClose);

  const unavailableTitle = t('field.pending.unavailable');
  const okTitle = !hasDocument
    ? t(loading ? 'field.loading' : 'field.no_document')
    : shellBusy
      ? t('linux.busy')
      : plan.kind === 'refused'
        ? t(plan.reasonKey)
        : !admitted
          ? t('field.error.not_admitted')
          : undefined;
  const valueLabel = t('field.value.label', { field: t(field.nameKey) });
  const describedBy = [
    !hasDocument ? 'field-dialog-notice' : null,
    plan.kind === 'refused' ? 'field-dialog-refusal' : null,
    plan.kind === 'command' && !admitted ? 'field-dialog-not-admitted' : null,
    error !== null ? 'field-dialog-host-error' : null,
  ].filter(Boolean).join(' ');

  function chooseCategory(next: FieldCategoryId): void {
    if (busy) return;
    setCategory(next);
    const nextField = defaultFieldForCategory(next);
    setFieldId(nextField.id);
    setFormatId(defaultFieldFormat(nextField));
    setError(null);
  }

  function chooseField(nextId: string): void {
    if (busy) return;
    const nextField = fieldById(nextId);
    if (nextField === null) return;
    setFieldId(nextField.id);
    setFormatId(defaultFieldFormat(nextField));
    setError(null);
  }

  function chooseFormat(nextId: string): void {
    if (busy) return;
    setFormatId(nextId);
    setError(null);
  }

  function setDraftField(key: keyof FieldDraft, value: string): void {
    if (busy) return;
    setDraft(current => ({ ...current, [key]: value }));
    setError(null);
  }

  async function runCreate(): Promise<void> {
    if (busy || !canOk || plan.kind !== 'command') return;
    const line = plan.command;
    setBusy(true);
    setError(null);
    try {
      await shell.submitCommand(line);
    } catch (reason) {
      // The host's own message is kept verbatim (no translated rewrite).
      setError(reasonText(reason));
      setBusy(false);
      return;
    }
    setBusy(false);
    onClose();
  }

  return createPortal(
    <div
      className="field-dialog__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}
    >
      <div
        ref={dialogRef}
        className="field-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="field-dialog-heading"
        aria-describedby={describedBy.length > 0 ? describedBy : undefined}
        aria-busy={busy || undefined}
        data-testid="field-dialog"
        tabIndex={-1}
      >
        <header className="field-dialog__head">
          <h2 id="field-dialog-heading">
            <Icon name="text" size={15} />
            {t('field.title')}
          </h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('field.close')}
            title={busy ? t('linux.busy') : t('field.close')}
            disabled={busy}
            onClick={requestClose}
          />
        </header>
        <div className="field-dialog__body">
          {!hasDocument ? (
            <p id="field-dialog-notice" className="field-dialog__notice" role="status">
              {loading ? t('field.loading') : t('field.no_document')}
            </p>
          ) : null}

          <div className="field-dialog__columns">
            <section className="field-dialog__column" aria-label={t('field.names.label')}>
              <div className="field-dialog__row">
                <label className="field-dialog__label" htmlFor="field-dialog-category">
                  {t('field.category.label')}
                </label>
                <select
                  id="field-dialog-category"
                  className="field-dialog__control"
                  data-testid="field-dialog-category"
                  value={category}
                  disabled={busy}
                  onChange={event => chooseCategory(event.target.value as FieldCategoryId)}
                >
                  {FIELD_CATEGORY_OPTIONS.map(option => (
                    <option key={option.id} value={option.id}>{t(option.labelKey)}</option>
                  ))}
                </select>
              </div>
              <label className="field-dialog__label" htmlFor="field-dialog-names">
                {t('field.names.label')}
              </label>
              <select
                id="field-dialog-names"
                className="field-dialog__list"
                data-testid="field-dialog-names"
                size={8}
                value={field.id}
                disabled={busy}
                onChange={event => chooseField(event.target.value)}
              >
                {fields.map(entry => (
                  <option key={entry.id} value={entry.id} title={t(entry.nameKey)}>
                    {t(entry.nameKey)}
                  </option>
                ))}
              </select>
            </section>

            <section className="field-dialog__column" aria-label={t('field.format.label')}>
              <label
                className="field-dialog__label"
                htmlFor="field-dialog-value"
                title={valueLabel}
              >
                {valueLabel}
              </label>
              <input
                id="field-dialog-value"
                className="field-dialog__control"
                data-testid="field-dialog-value"
                type="text"
                readOnly
                title={preview}
                value={preview}
              />
              <label className="field-dialog__label" htmlFor="field-dialog-format">
                {t('field.format.label')}
              </label>
              <select
                id="field-dialog-format"
                className="field-dialog__list field-dialog__list--formats"
                data-testid="field-dialog-format"
                size={6}
                value={selectedFormat}
                disabled={busy}
                onChange={event => chooseFormat(event.target.value)}
              >
                {formats.map(option => {
                  const label = option.labelKey !== null
                    ? t(option.labelKey)
                    : option.label ?? option.id;
                  return (
                    <option key={option.id} value={option.id} title={label}>{label}</option>
                  );
                })}
              </select>
            </section>
          </div>

          <div className="field-dialog__expression-row">
            <label className="field-dialog__label" htmlFor="field-dialog-expression">
              {t('field.expression.label')}
            </label>
            <textarea
              id="field-dialog-expression"
              className="field-dialog__expression"
              data-testid="field-dialog-expression"
              readOnly
              rows={2}
              spellCheck={false}
              title={expression}
              value={expression}
            />
          </div>

          <section
            className="field-dialog__insertion"
            aria-labelledby="field-dialog-insertion-heading"
          >
            <h3 id="field-dialog-insertion-heading" className="field-dialog__group-title">
              {t('field.insertion.title')}
            </h3>
            <div className="field-dialog__point-row">
              <label className="field-dialog__label" htmlFor="field-dialog-x">
                {t('field.insertion.x')}
              </label>
              <input
                id="field-dialog-x"
                className="field-dialog__control field-dialog__control--short"
                data-testid="field-dialog-x"
                type="text"
                inputMode="decimal"
                value={draft.x}
                disabled={busy}
                aria-invalid={plan.kind === 'refused' && plan.reasonKey === 'field.error.point' || undefined}
                onChange={event => setDraftField('x', event.target.value)}
              />
              <label className="field-dialog__label" htmlFor="field-dialog-y">
                {t('field.insertion.y')}
              </label>
              <input
                id="field-dialog-y"
                className="field-dialog__control field-dialog__control--short"
                data-testid="field-dialog-y"
                type="text"
                inputMode="decimal"
                value={draft.y}
                disabled={busy}
                aria-invalid={plan.kind === 'refused' && plan.reasonKey === 'field.error.point' || undefined}
                onChange={event => setDraftField('y', event.target.value)}
              />
              <label className="field-dialog__label" htmlFor="field-dialog-height">
                {t('field.insertion.height')}
              </label>
              <input
                id="field-dialog-height"
                className="field-dialog__control field-dialog__control--short"
                data-testid="field-dialog-height"
                type="text"
                inputMode="decimal"
                value={draft.height}
                disabled={busy}
                aria-invalid={plan.kind === 'refused' && plan.reasonKey === 'field.error.height' || undefined}
                onChange={event => setDraftField('height', event.target.value)}
              />
            </div>
            <p className="field-dialog__note">{t('field.insertion.hint')}</p>
          </section>

          <div className="field-dialog__messages">
            {plan.kind === 'refused' ? (
              <p id="field-dialog-refusal" className="field-dialog__error" role="alert">
                {t(plan.reasonKey)}
              </p>
            ) : null}
            {plan.kind === 'command' && !admitted ? (
              <p id="field-dialog-not-admitted" className="field-dialog__notice" role="status">
                {t('field.error.not_admitted')}
              </p>
            ) : null}
            {error !== null ? (
              <p id="field-dialog-host-error" className="field-dialog__error" role="alert">{error}</p>
            ) : null}
          </div>
        </div>
        <footer className="field-dialog__footer">
          <span className="field-dialog__spacer" />
          <Button
            ref={openWithOk ? initialRef : undefined}
            size="xs"
            variant="solid"
            disabled={!canOk}
            title={okTitle}
            aria-busy={busy || undefined}
            data-testid="field-dialog-ok"
            onClick={() => { void runCreate(); }}
          >
            {t('field.ok')}
          </Button>
          <Button
            ref={openWithOk ? undefined : initialRef}
            size="xs"
            disabled={busy}
            title={busy ? t('linux.busy') : undefined}
            onClick={requestClose}
          >
            {t('field.cancel')}
          </Button>
          <Button
            size="xs"
            disabled
            title={unavailableTitle}
            data-testid="field-dialog-help"
          >
            {t('field.help')}
          </Button>
        </footer>
      </div>
    </div>,
    document.body,
  );
}
