// UCS Details dialog (read-only), opened from the UCS dialog's Details button.
// Shows the real plane basis the host reports for the selected Named UCS row,
// the built-in World definition or the unnamed current UCS:
// Name / Origin / X Axis / Y Axis / Z Axis, with Relative To = World (no base
// UCS / UCSBASE is modelled by this host). It also shows the definition of a
// selected orthographic preset, whose `label` is already localized and whose
// `noteKey` says the values are the preset definition, not live host state.
// Nothing here edits state.
import React, { useEffect, useRef } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n } from '../context.ts';
import { ucsDetailsOf } from '../cad/ucs-manager.ts';
import type { CadNamedUcs } from '../cad/cad-status.ts';

const FOCUSABLE = [
  'button:not([disabled])',
  '[href]',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

export interface UcsDetailsDialogProps {
  /** The real plane basis to show (World, a saved named UCS or the unnamed current plane). */
  readonly plane: CadNamedUcs;
  /** Already-localized display label, used instead of the plane's name token. */
  readonly label?: string;
  /** Catalog key of the footer note (defaults to the Relative To note). */
  readonly noteKey?: string;
  readonly onClose: () => void;
}

export function UcsDetailsDialog({
  plane,
  label,
  noteKey = 'ucs_manager.details_relative_note',
  onClose,
}: UcsDetailsDialogProps) {
  const { t } = useI18n();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const closeRef = useRef<HTMLButtonElement | null>(null);
  const details = ucsDetailsOf(plane);
  const nameText = details === null
    ? ''
    : label ?? (details.nameKey !== null ? t(details.nameKey) : details.name);
  const relativeTo = details === null ? '' : t(details.relativeToKey);

  // Initial focus on Close, and hand the keyboard back to the opener (the
  // Details button) when the dialog unmounts.
  useEffect(() => {
    const previous = document.activeElement;
    const restore = previous instanceof HTMLElement ? previous : null;
    closeRef.current?.focus({ preventScroll: true });
    return () => {
      if (restore && document.contains(restore)) {
        try {
          restore.focus({ preventScroll: true });
        } catch {
          // The opener may have unmounted with its owner.
        }
      }
    };
  }, []);

  // Capture-phase keyboard handling: Escape closes only this dialog and never
  // the UCS dialog underneath, and Tab stays inside the read-only dialog.
  useEffect(() => {
    const node = dialogRef.current;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      if (event.key === 'Escape') {
        if (event.defaultPrevented) return;
        event.preventDefault();
        event.stopImmediatePropagation();
        onClose();
        return;
      }
      if (event.key !== 'Tab' || !node) return;
      const focusable = Array.from(node.querySelectorAll<HTMLElement>(FOCUSABLE))
        .filter(element => element.getClientRects().length > 0);
      if (focusable.length === 0) {
        event.preventDefault();
        node.focus();
        return;
      }
      const active = document.activeElement;
      const index = active instanceof HTMLElement ? focusable.indexOf(active) : -1;
      const next = event.shiftKey
        ? (index <= 0 ? focusable.length - 1 : index - 1)
        : (index < 0 || index === focusable.length - 1 ? 0 : index + 1);
      event.preventDefault();
      event.stopPropagation();
      focusable[next]?.focus({ preventScroll: true });
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose]);

  if (details === null) return null;
  return createPortal(
    <div
      className="ucs-details__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <div
        ref={dialogRef}
        className="ucs-details"
        role="dialog"
        aria-modal="true"
        aria-labelledby="ucs-details-heading"
        aria-describedby="ucs-details-note"
        tabIndex={-1}
        data-testid="ucs-details-dialog"
      >
        <header className="ucs-details__head">
          <h2 id="ucs-details-heading" title={t('ucs_manager.details_title')}>
            <Icon name="axes" size={15} />
            {t('ucs_manager.details_title')}
          </h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <div className="ucs-details__body">
          <dl className="ucs-details__fields">
            <dt>{t('ucs_manager.name')}</dt>
            <dd title={nameText}>{nameText}</dd>
            <dt>{t('ucs_manager.origin')}</dt>
            <dd title={details.origin}>{details.origin}</dd>
            <dt>{t('ucs_manager.x_axis')}</dt>
            <dd title={details.xAxis}>{details.xAxis}</dd>
            <dt>{t('ucs_manager.y_axis')}</dt>
            <dd title={details.yAxis}>{details.yAxis}</dd>
            <dt>{t('ucs_manager.z_axis')}</dt>
            <dd title={details.zAxis}>{details.zAxis}</dd>
            <dt>{t('ucs_manager.relative_to')}</dt>
            <dd title={relativeTo}>{relativeTo}</dd>
          </dl>
          <p id="ucs-details-note" className="ucs-details__note">{t(noteKey)}</p>
        </div>
        <footer className="ucs-details__footer">
          <span className="ucs-details__spacer" />
          <Button ref={closeRef} title={t('dialog.options.close')} onClick={onClose}>
            {t('dialog.options.close')}
          </Button>
        </footer>
      </div>
    </div>,
    document.body,
  );
}
