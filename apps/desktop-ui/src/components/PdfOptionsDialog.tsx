// PDF Options dialog (opened by the Plot dialog's `PDF Options...` button).
//
// The dialog is read-only. It renders the nine rows from `cad/pdf-options.ts`:
// fixed truths (text is converted to geometry, merge is overwrite),
// not-applicable rows (font capture) and pending rows with the reason this
// build has no setting for them. Every checkbox/control is disabled and the
// reason is visible under its row, so nothing here can claim an edit or a
// write. The PDF writer and the host PLOT command remain the authority.
//
// It renders inside the Plot dialog's modal (no portal) so the Plot dialog's
// focus trap still contains it; this dialog's capture-phase key handler closes
// only itself on Escape / backdrop and traps Tab inside its own card.
import React, { useEffect, useRef } from 'react';
import { Button, IconButton } from './primitives.tsx';
import { useI18n } from '../context.ts';
import {
  PDF_OPTIONS_MODEL,
  PDF_OPTIONS_STATE_KEYS,
} from '../cad/pdf-options.ts';
import type { PdfOptionRow } from '../cad/pdf-options.ts';
import './plot-dialog.css';

export interface PdfOptionsDialogProps {
  readonly onClose: () => void;
}

const FOCUSABLE = [
  'button:not([disabled])',
  '[href]',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

function PdfOptionRowView({ row }: { readonly row: PdfOptionRow }) {
  const { t } = useI18n();
  const stateKey = PDF_OPTIONS_STATE_KEYS[row.state];
  const reasonId = `pdf-option-reason-${row.id}`;
  return (
    <div
      className="pdf-options__row"
      data-testid={`pdf-option-${row.id}`}
      data-state={row.state}
    >
      {row.valueKey !== null ? (
        <p className="plot-dialog__field-line" title={t(row.reasonKey)}>
          <span className="plot-dialog__label">{t(row.labelKey)}</span>
          <output className="plot-dialog__value" data-real="true" title={t(row.reasonKey)}>
            {t(row.valueKey)}
          </output>
        </p>
      ) : (
        <label
          className="plot-dialog__check"
          title={t(row.reasonKey)}
          data-real={row.state === 'fixed' ? 'true' : undefined}
          data-pending={row.state === 'pending' ? 'true' : undefined}
        >
          <input
            type="checkbox"
            checked={row.checked === true}
            readOnly
            disabled
            aria-describedby={reasonId}
          />
          <span>{t(row.labelKey)}</span>
        </label>
      )}
      <p id={reasonId} className="pdf-options__reason">
        <span className="pdf-options__state" data-state={row.state}>{t(stateKey)}</span>
        {' '}
        {t(row.reasonKey)}
      </p>
    </div>
  );
}

export function PdfOptionsDialog({ onClose }: PdfOptionsDialogProps) {
  const { t } = useI18n();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const closeRef = useRef<HTMLButtonElement | null>(null);
  const previousFocusRef = useRef<HTMLElement | null>(null);

  useEffect(() => {
    previousFocusRef.current = document.activeElement instanceof HTMLElement
      ? document.activeElement
      : null;
    closeRef.current?.focus({ preventScroll: true });
    return () => {
      const target = previousFocusRef.current;
      previousFocusRef.current = null;
      if (target && target.isConnected !== false && typeof target.focus === 'function') {
        try {
          target.focus({ preventScroll: true });
        } catch {
          // The opener may have unmounted with the Plot dialog.
        }
      }
    };
  }, []);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      if (event.key === 'Escape') {
        event.preventDefault();
        event.stopPropagation();
        onClose();
        return;
      }
      if (event.key !== 'Tab') return;
      const node = dialogRef.current;
      if (!node) return;
      const focusable = Array.from(node.querySelectorAll<HTMLElement>(FOCUSABLE))
        .filter(element => element.getClientRects().length > 0);
      if (focusable.length === 0) {
        event.preventDefault();
        event.stopPropagation();
        node.focus();
        return;
      }
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      const active = document.activeElement;
      const inside = active !== null && node.contains(active);
      if (event.shiftKey && (!inside || active === first)) {
        event.preventDefault();
        event.stopPropagation();
        last.focus();
      } else if (!event.shiftKey && (!inside || active === last)) {
        event.preventDefault();
        event.stopPropagation();
        first.focus();
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose]);

  return (
    <div
      className="plot-dialog__backdrop plot-dialog__backdrop--nested"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <div
        ref={dialogRef}
        className="plot-dialog pdf-options"
        role="dialog"
        aria-modal="true"
        aria-labelledby="pdf-options-heading"
        data-testid="pdf-options-dialog"
        tabIndex={-1}
      >
        <header className="plot-dialog__head">
          <h2 id="pdf-options-heading">{t(PDF_OPTIONS_MODEL.titleKey)}</h2>
          <IconButton
            icon="close"
            size="xs"
            label={t(PDF_OPTIONS_MODEL.closeKey)}
            onClick={onClose}
          />
        </header>
        <div className="plot-dialog__body">
          <p className="plot-dialog__pending" role="note">
            {t(PDF_OPTIONS_MODEL.contextNoteKey)}
          </p>
          <p className="plot-dialog__notice" role="note">
            {t(PDF_OPTIONS_MODEL.readOnlyNoteKey)}
          </p>
          {PDF_OPTIONS_MODEL.groups.map(group => (
            <section
              key={group.id}
              className="plot-dialog__group"
              aria-labelledby={group.titleKey !== null ? `pdf-options-group-${group.id}` : undefined}
              data-testid={`pdf-options-group-${group.id}`}
            >
              {group.titleKey !== null ? (
                <h3 id={`pdf-options-group-${group.id}`} className="plot-dialog__group-title">
                  {t(group.titleKey)}
                </h3>
              ) : null}
              {group.rows.map(row => (
                <PdfOptionRowView key={row.id} row={row} />
              ))}
            </section>
          ))}
        </div>
        <footer className="plot-dialog__footer">
          <span className="plot-dialog__spacer" />
          <Button
            ref={closeRef}
            size="xs"
            variant="solid"
            onClick={onClose}
          >
            {t(PDF_OPTIONS_MODEL.closeKey)}
          </Button>
        </footer>
      </div>
    </div>
  );
}
