// Quick Select: AutoCAD's selection-by-property dialog.
//
// Layout follows the AutoCAD 2024 Quick Select dialog: Apply to (+ select-object
// pick button) → Object type → Properties listbox → Operator → Value → How to
// apply (two radios) → Append checkbox, with OK / Cancel / Help at the bottom.
//
// Builds the host's structured `QSELECT <PROPERTY> <OP> <VALUE>
// [APPEND|EXCLUDE] [SELECTION]` line from the staged controls and submits it
// through the shared command funnel. The host remains the authority for the
// candidate set, every property/operator refusal and the selection result; this
// dialog only refuses the client-shaped mistakes (empty value, embedded quote).
// Fields the host does not model (the select-object picker, the independent
// Object type dropdown, Plot style, Hyperlink, Help) render disabled with an
// explicit pending label rather than pretending to work.
//
// Portalled to `document.body` like the Layer States Manager, so the palette's
// transform/overflow cannot clip the modal; Escape and a backdrop press request
// close through the shared focus hook (both are blocked while submitting).
import React, { useCallback, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import { useI18n, useShell } from '../context.ts';
import { DOCUMENT_SCOPED_COMMANDS } from '../commands/gating.ts';
import { BUSY_KEY, NO_DOCUMENT_KEY, unavailableReasonKey } from '../commands/commands.ts';
import {
  DEFAULT_QUICK_SELECT_DRAFT,
  QUICK_SELECT_METHODS,
  QUICK_SELECT_OPERATORS,
  QUICK_SELECT_PROPERTIES,
  QUICK_SELECT_PROPERTY_ROWS,
  QUICK_SELECT_SCOPES,
  quickSelectAppendAllowed,
  quickSelectCommand,
  quickSelectErrorKey,
  quickSelectMethodKey,
  quickSelectOperatorKey,
  quickSelectScopeKey,
} from '../properties/quick-select.ts';
import type {
  QuickSelectDraft,
  QuickSelectMethod,
  QuickSelectOperator,
  QuickSelectProperty,
  QuickSelectScope,
} from '../properties/quick-select.ts';
import './quick-select.css';

export interface QuickSelectDialogProps {
  readonly onClose: () => void;
}

export function QuickSelectDialog({ onClose }: QuickSelectDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const valueRef = useRef<HTMLInputElement | null>(null);
  const propertyRefs = useRef<Record<string, HTMLButtonElement | null>>({});
  const [draft, setDraft] = useState<QuickSelectDraft>(DEFAULT_QUICK_SELECT_DRAFT);
  const [busy, setBusy] = useState(false);
  const [submitError, setSubmitError] = useState<string | null>(null);

  const requestClose = useCallback(() => {
    if (busy) return;
    onClose();
  }, [busy, onClose]);

  // Shared dialog mechanics: start on the value field, keep Tab inside the
  // card, let Escape request a close (blocked while submitting) and return
  // focus to the opener on unmount.
  useConfirmDialogFocus({ dialog: dialogRef, initial: valueRef }, requestClose);

  const command = useMemo(() => quickSelectCommand(draft), [draft]);
  const errorKey = quickSelectErrorKey(draft);
  const localError = errorKey === 'properties.quick_select.quote_unsupported'
    ? t(errorKey)
    : null;
  const refusal = useMemo(() => {
    if (command === null) return null;
    if (shell.canCommand(command)) return null;
    if (DOCUMENT_SCOPED_COMMANDS.includes('QSELECT') && shell.status && !shell.loading && !shell.documentOpen) {
      return t(NO_DOCUMENT_KEY, { command: t('draw.kind.qselect') });
    }
    return t(unavailableReasonKey('QSELECT', { status: shell.status, pending: shell.pending }), {
      command: t('draw.kind.qselect'),
    });
  }, [command, shell, t]);

  function update<K extends keyof QuickSelectDraft>(key: K, value: QuickSelectDraft[K]) {
    setDraft(previous => ({ ...previous, [key]: value }));
    setSubmitError(null);
  }

  function updateMethod(method: QuickSelectMethod) {
    setDraft(previous => ({
      ...previous,
      method,
      append: quickSelectAppendAllowed(method) ? previous.append : false,
    }));
    setSubmitError(null);
  }

  function onPropertyKeyDown(event: React.KeyboardEvent<HTMLButtonElement>, property: QuickSelectProperty) {
    if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) return;
    const index = QUICK_SELECT_PROPERTIES.indexOf(property);
    let target: QuickSelectProperty | undefined;
    if (event.key === 'ArrowDown') target = QUICK_SELECT_PROPERTIES[(index + 1) % QUICK_SELECT_PROPERTIES.length];
    else if (event.key === 'ArrowUp') target = QUICK_SELECT_PROPERTIES[(index - 1 + QUICK_SELECT_PROPERTIES.length) % QUICK_SELECT_PROPERTIES.length];
    else if (event.key === 'Home') target = QUICK_SELECT_PROPERTIES[0];
    else target = QUICK_SELECT_PROPERTIES[QUICK_SELECT_PROPERTIES.length - 1];
    if (target === undefined) return;
    event.preventDefault();
    update('property', target);
    propertyRefs.current[target]?.focus?.({ preventScroll: true });
  }

  async function submit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (command === null || refusal !== null || busy) return;
    setBusy(true);
    setSubmitError(null);
    try {
      await shell.submitCommand(command);
      onClose();
    } catch (error) {
      setSubmitError(t('properties.quick_select.submit_failed', {
        reason: error instanceof Error ? error.message : String(error ?? ''),
      }));
    } finally {
      setBusy(false);
    }
  }

  const wildcard = draft.operator === '*';
  const appendAllowed = quickSelectAppendAllowed(draft.method);
  const ready = command !== null && refusal === null && !busy;
  const busyTitle = busy ? t(BUSY_KEY) : undefined;

  return createPortal(
    <div
      className="quick-select__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) requestClose(); }}
    >
      <div
        ref={dialogRef}
        className="quick-select"
        role="dialog"
        aria-modal="true"
        aria-labelledby="quick-select-title"
        aria-describedby="quick-select-hint"
        aria-busy={busy || undefined}
        tabIndex={-1}
      >
        <header className="quick-select__head">
          <h2 id="quick-select-title"><Icon name="filter" size={15} />{t('draw.kind.qselect')}</h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('dialog.options.close')}
            title={busy ? t(BUSY_KEY) : t('dialog.options.close')}
            disabled={busy}
            onClick={requestClose}
          />
        </header>
        <form className="quick-select__form" onSubmit={event => { void submit(event); }}>
          <div className="quick-select__body">
            <p id="quick-select-hint" className="quick-select__hint">{t('properties.quick_select.hint')}</p>
            <div className="quick-select__row">
              <label className="quick-select__label" htmlFor="quick-select-scope">
                {t('properties.quick_select.scope')}
              </label>
              <div className="quick-select__field-row">
                <select
                  id="quick-select-scope"
                  className="quick-select__control"
                  value={draft.scope}
                  disabled={busy}
                  onChange={event => update('scope', event.target.value as QuickSelectScope)}
                >
                  {QUICK_SELECT_SCOPES.map(scope => (
                    <option key={scope} value={scope}>{t(quickSelectScopeKey(scope))}</option>
                  ))}
                </select>
                <IconButton
                  icon="select"
                  size="xs"
                  variant="ghost"
                  label={t('properties.quick_select.pick_objects_pending')}
                  title={t('properties.quick_select.pick_objects_pending')}
                  disabled
                />
              </div>
            </div>
            <div className="quick-select__row">
              <label className="quick-select__label" htmlFor="quick-select-object-type">
                {t('properties.quick_select.object_type')}
              </label>
              <div className="quick-select__field-stack">
                <select
                  id="quick-select-object-type"
                  className="quick-select__control"
                  value="multiple"
                  disabled
                  aria-describedby="quick-select-object-type-hint"
                  title={t('properties.quick_select.object_type_hint')}
                >
                  <option value="multiple">{t('properties.quick_select.object_type.multiple')}</option>
                </select>
                <p id="quick-select-object-type-hint" className="quick-select__field-hint">
                  {t('properties.quick_select.object_type_hint')}
                </p>
              </div>
            </div>
            <div className="quick-select__row quick-select__row--top">
              <span id="quick-select-properties-label" className="quick-select__label">
                {t('properties.quick_select.properties')}
              </span>
              <div
                id="quick-select-properties"
                className="quick-select__listbox"
                role="listbox"
                aria-labelledby="quick-select-properties-label"
              >
                {QUICK_SELECT_PROPERTY_ROWS.map((row, index) => {
                  const property = row.property;
                  const previousSection = index > 0 ? QUICK_SELECT_PROPERTY_ROWS[index - 1]?.section : null;
                  const showExtraHeading = row.section === 'extra' && previousSection !== 'extra';
                  return (
                    <React.Fragment key={row.key}>
                      {showExtraHeading ? (
                        <div className="quick-select__list-heading" role="presentation">
                          {t('properties.quick_select.properties_extra')}
                        </div>
                      ) : null}
                      {property === null ? (
                        <div
                          className="quick-select__option is-unmodeled"
                          role="option"
                          aria-selected={false}
                          aria-disabled="true"
                          title={t('properties.quick_select.property_unmodeled')}
                        >
                          <span className="quick-select__option-label" title={t(row.labelKey)}>
                            {t(row.labelKey)}
                          </span>
                          <span className="quick-select__option-tag">
                            {t('properties.quick_select.unmodeled')}
                          </span>
                        </div>
                      ) : (
                        <button
                          type="button"
                          role="option"
                          aria-selected={draft.property === property}
                          className={[
                            'quick-select__option',
                            draft.property === property ? 'is-selected' : '',
                          ].filter(Boolean).join(' ')}
                          tabIndex={draft.property === property ? 0 : -1}
                          disabled={busy}
                          ref={node => { propertyRefs.current[property] = node; }}
                          onClick={() => update('property', property)}
                          onKeyDown={event => onPropertyKeyDown(event, property)}
                        >
                          <span className="quick-select__option-label" title={t(row.labelKey)}>
                            {t(row.labelKey)}
                          </span>
                        </button>
                      )}
                    </React.Fragment>
                  );
                })}
              </div>
            </div>
            <div className="quick-select__row">
              <label className="quick-select__label" htmlFor="quick-select-operator">
                {t('properties.quick_select.operator')}
              </label>
              <select
                id="quick-select-operator"
                className="quick-select__control"
                value={draft.operator}
                disabled={busy}
                onChange={event => update('operator', event.target.value as QuickSelectOperator)}
              >
                {QUICK_SELECT_OPERATORS.map(operator => (
                  <option key={operator} value={operator}>
                    {`${operator} ${t(quickSelectOperatorKey(operator))}`}
                  </option>
                ))}
              </select>
            </div>
            <div className="quick-select__row">
              <label className="quick-select__label" htmlFor="quick-select-value">
                {t('properties.quick_select.value')}
              </label>
              <div className="quick-select__field-stack">
                <input
                  id="quick-select-value"
                  ref={valueRef}
                  className="quick-select__control"
                  type="text"
                  value={wildcard ? '*' : draft.value}
                  placeholder={wildcard ? '*' : t('properties.quick_select.value_placeholder')}
                  autoComplete="off"
                  spellCheck={false}
                  disabled={busy || wildcard}
                  aria-describedby="quick-select-hint quick-select-value-hint"
                  aria-invalid={localError !== null ? true : undefined}
                  onChange={event => update('value', event.target.value)}
                />
                <p id="quick-select-value-hint" className="quick-select__field-hint">
                  {t('properties.quick_select.value_hint')}
                </p>
              </div>
            </div>
            <fieldset className="quick-select__group">
              <legend className="quick-select__group-title">{t('properties.quick_select.apply')}</legend>
              <div className="quick-select__radios">
                {QUICK_SELECT_METHODS.map(method => (
                  <label key={method} className="quick-select__radio" htmlFor={`quick-select-apply-${method}`}>
                    <input
                      id={`quick-select-apply-${method}`}
                      type="radio"
                      name="quick-select-apply"
                      value={method}
                      checked={draft.method === method}
                      disabled={busy}
                      onChange={() => updateMethod(method)}
                    />
                    <span>{t(quickSelectMethodKey(method))}</span>
                  </label>
                ))}
              </div>
            </fieldset>
            <div className="quick-select__append">
              <label className="quick-select__checkbox" htmlFor="quick-select-append">
                <input
                  id="quick-select-append"
                  type="checkbox"
                  checked={appendAllowed ? draft.append : false}
                  disabled={busy || !appendAllowed}
                  aria-describedby={appendAllowed ? undefined : 'quick-select-append-hint'}
                  onChange={event => update('append', event.target.checked)}
                />
                <span>{t('properties.quick_select.apply.append')}</span>
              </label>
              {appendAllowed ? null : (
                <p id="quick-select-append-hint" className="quick-select__field-hint">
                  {t('properties.quick_select.append_disabled_hint')}
                </p>
              )}
            </div>
            <div className="quick-select__preview-box">
              <span className="quick-select__preview-label">{t('properties.quick_select.preview')}</span>
              <code className="quick-select__preview" title={command ?? undefined}>
                {command ?? t('properties.quick_select.preview_empty')}
              </code>
            </div>
            {localError ? <p className="quick-select__error" role="alert">{localError}</p> : null}
            {refusal ? <p className="quick-select__error" role="alert">{refusal}</p> : null}
            {submitError ? <p className="quick-select__error" role="alert">{submitError}</p> : null}
          </div>
          <footer className="quick-select__footer">
            <Button
              type="submit"
              variant="solid"
              icon="check"
              iconSize={14}
              disabled={!ready}
              aria-busy={busy || undefined}
              title={refusal ?? busyTitle}
            >
              {t('dialog.options.ok')}
            </Button>
            <Button disabled={busy} title={busyTitle} onClick={requestClose}>
              {t('dialog.options.cancel')}
            </Button>
            <Button
              disabled
              title={t('properties.quick_select.help_pending')}
              aria-describedby="quick-select-help-hint"
            >
              {t('properties.quick_select.help')}
            </Button>
            <span id="quick-select-help-hint" className="sr-only">
              {t('properties.quick_select.help_pending')}
            </span>
          </footer>
        </form>
      </div>
    </div>,
    document.body,
  );
}
