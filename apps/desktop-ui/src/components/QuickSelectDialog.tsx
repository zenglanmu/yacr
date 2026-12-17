// Quick Select: AutoCAD's selection-by-property dialog.
//
// Builds the host's structured `QSELECT <PROPERTY> <OP> <VALUE>
// [APPEND|EXCLUDE] [SELECTION]` line from the staged controls and submits it
// through the shared command funnel. The host remains the authority for the
// candidate set, every property/operator refusal and the selection result; this
// dialog only refuses the client-shaped mistakes (empty value, embedded quote).
//
// Portalled to `document.body` like the Layer States Manager, so the palette's
// transform/overflow cannot clip the modal; Escape and a backdrop press close.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { DOCUMENT_SCOPED_COMMANDS } from '../commands/gating.ts';
import { NO_DOCUMENT_KEY, unavailableReasonKey } from '../commands/commands.ts';
import {
  DEFAULT_QUICK_SELECT_DRAFT,
  QUICK_SELECT_APPLY,
  QUICK_SELECT_OPERATORS,
  QUICK_SELECT_PROPERTIES,
  QUICK_SELECT_SCOPES,
  quickSelectApplyKey,
  quickSelectCommand,
  quickSelectErrorKey,
  quickSelectOperatorKey,
  quickSelectPropertyKey,
  quickSelectScopeKey,
} from '../properties/quick-select.ts';
import type {
  QuickSelectApply,
  QuickSelectDraft,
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
  const valueRef = useRef<HTMLInputElement | null>(null);
  const [draft, setDraft] = useState<QuickSelectDraft>(DEFAULT_QUICK_SELECT_DRAFT);
  const [busy, setBusy] = useState(false);
  const [submitError, setSubmitError] = useState<string | null>(null);

  useEffect(() => {
    valueRef.current?.focus?.({ preventScroll: true });
  }, []);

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
  const ready = command !== null && refusal === null && !busy;

  return createPortal(
    <div
      className="quick-select__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section className="quick-select" role="dialog" aria-modal="true" aria-labelledby="quick-select-title">
        <header className="quick-select__head">
          <h2 id="quick-select-title"><Icon name="filter" size={15} />{t('draw.kind.qselect')}</h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('dialog.options.close')}
            onClick={onClose}
          />
        </header>
        <form className="quick-select__form" onSubmit={event => { void submit(event); }}>
          <div className="quick-select__body">
            <p id="quick-select-hint" className="quick-select__hint">{t('properties.quick_select.hint')}</p>
            <div className="quick-select__row">
              <label className="quick-select__label" htmlFor="quick-select-property">
                {t('properties.quick_select.property')}
              </label>
              <select
                id="quick-select-property"
                className="quick-select__control"
                value={draft.property}
                disabled={busy}
                onChange={event => update('property', event.target.value as QuickSelectProperty)}
              >
                {QUICK_SELECT_PROPERTIES.map(property => (
                  <option key={property} value={property}>{t(quickSelectPropertyKey(property))}</option>
                ))}
              </select>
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
                    {`${operator} — ${t(quickSelectOperatorKey(operator))}`}
                  </option>
                ))}
              </select>
            </div>
            <div className="quick-select__row">
              <label className="quick-select__label" htmlFor="quick-select-value">
                {t('properties.quick_select.value')}
              </label>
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
                aria-describedby="quick-select-hint"
                aria-invalid={localError !== null ? true : undefined}
                onChange={event => update('value', event.target.value)}
              />
            </div>
            <div className="quick-select__row">
              <label className="quick-select__label" htmlFor="quick-select-scope">
                {t('properties.quick_select.scope')}
              </label>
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
            </div>
            <div className="quick-select__row">
              <label className="quick-select__label" htmlFor="quick-select-apply">
                {t('properties.quick_select.apply')}
              </label>
              <select
                id="quick-select-apply"
                className="quick-select__control"
                value={draft.apply}
                disabled={busy}
                onChange={event => update('apply', event.target.value as QuickSelectApply)}
              >
                {QUICK_SELECT_APPLY.map(apply => (
                  <option key={apply} value={apply}>{t(quickSelectApplyKey(apply))}</option>
                ))}
              </select>
            </div>
            <div className="quick-select__preview-box">
              <span className="quick-select__preview-label">{t('properties.quick_select.preview')}</span>
              <code className="quick-select__preview">
                {command ?? t('properties.quick_select.preview_empty')}
              </code>
            </div>
            {localError ? <p className="quick-select__error" role="alert">{localError}</p> : null}
            {refusal ? <p className="quick-select__error" role="alert">{refusal}</p> : null}
            {submitError ? <p className="quick-select__error" role="alert">{submitError}</p> : null}
          </div>
          <footer className="quick-select__footer">
            <Button onClick={onClose}>{t('dialog.options.cancel')}</Button>
            <Button
              type="submit"
              variant="solid"
              icon="check"
              iconSize={14}
              disabled={!ready}
              aria-busy={busy || undefined}
              title={refusal ?? undefined}
            >
              {t('dialog.options.ok')}
            </Button>
          </footer>
        </form>
      </section>
    </div>,
    document.body,
  );
}
