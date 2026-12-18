// Load or Reload Linetypes dialog, opened by Select Linetype's `Load...`.
//
// Layout follows the reference dialog: the title, a `File...` button beside the
// file-name field, then `Available Linetypes` over a two-column list
// (`Linetype` / `Description`), with `OK` / `Cancel` / `Help` at the bottom.
//
// This build parses no `.lin` library and the host exposes no load/reload
// command or file picker, so `File...`, `File Name`, the list and `OK` are
// disabled pending placeholders with a visible explanation; no file name or
// linetype row is fabricated. `Cancel` closes and `Help` is disabled pending.
// Viewing and choosing linetypes already in the drawing stays in the Select
// Linetype list.
import React, { useEffect, useRef } from 'react';
import { createPortal } from 'react-dom';
import { Button } from './primitives.tsx';
import { useI18n } from '../context.ts';
import './load-linetypes-dialog.css';

export interface LoadLinetypesDialogProps {
  /** Cancel, Escape or a backdrop press. */
  readonly onClose: () => void;
}

const TITLE_ID = 'load-linetypes-title';
const PENDING_ID = 'load-linetypes-pending';

export function LoadLinetypesDialog({ onClose }: LoadLinetypesDialogProps) {
  const { t } = useI18n();
  const cancelRef = useRef<HTMLButtonElement | null>(null);

  // Initial focus lands on Cancel (the only live footer button) and the opener
  // gets the keyboard back when this modal unmounts.
  useEffect(() => {
    const previous = document.activeElement;
    cancelRef.current?.focus?.({ preventScroll: true });
    return () => {
      const target = previous;
      if (target instanceof HTMLElement && document.contains(target) && typeof target.focus === 'function') {
        try {
          target.focus({ preventScroll: true });
        } catch {
          // The node may have unmounted with its owner.
        }
      }
    };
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

  return createPortal(
    <div
      className="load-linetypes-dialog__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
      onClick={event => event.stopPropagation()}
      onContextMenu={event => event.stopPropagation()}
      onKeyDown={event => event.stopPropagation()}
    >
      <section
        className="load-linetypes-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby={TITLE_ID}
        aria-describedby={PENDING_ID}
        data-testid="load-linetypes-dialog"
      >
        <header className="load-linetypes-dialog__head">
          <h2 id={TITLE_ID}>{t('linetype_load_dialog.title')}</h2>
        </header>
        <div className="load-linetypes-dialog__body">
          <div className="load-linetypes-dialog__file-row">
            <Button
              variant="ghost"
              size="sm"
              disabled
              data-pending="true"
              title={t('linetype_load_dialog.file_pending')}
              aria-describedby={PENDING_ID}
            >
              {t('linetype_load_dialog.file_button')}
            </Button>
            <input
              className="load-linetypes-dialog__file-name"
              type="text"
              value=""
              placeholder={t('linetype_load_dialog.file_placeholder')}
              readOnly
              disabled
              data-pending="true"
              aria-label={t('linetype_load_dialog.file_name')}
              title={t('linetype_load_dialog.file_pending')}
              aria-describedby={PENDING_ID}
            />
          </div>
          <p className="load-linetypes-dialog__label">{t('linetype_load_dialog.available_linetypes')}</p>
          <div className="load-linetypes-dialog__columns" aria-hidden="true">
            <span>{t('linetype_load_dialog.column.linetype')}</span>
            <span>{t('linetype_load_dialog.column.description')}</span>
          </div>
          <div
            className="load-linetypes-dialog__list is-empty"
            role="group"
            aria-label={t('linetype_load_dialog.available_linetypes')}
            aria-disabled="true"
            data-pending="true"
          >
            <p className="load-linetypes-dialog__empty">{t('linetype_load_dialog.list_empty')}</p>
          </div>
          <p id={PENDING_ID} className="load-linetypes-dialog__pending" role="status">
            {t('linetype_load_dialog.pending')}
          </p>
        </div>
        <footer className="load-linetypes-dialog__footer">
          <Button
            variant="ghost"
            size="sm"
            disabled
            data-pending="true"
            title={t('linetype_load_dialog.ok_pending')}
            aria-describedby={PENDING_ID}
          >
            {t('dialog.options.ok')}
          </Button>
          <Button variant="ghost" size="sm" ref={cancelRef} onClick={onClose}>
            {t('dialog.options.cancel')}
          </Button>
          <Button
            variant="ghost"
            size="sm"
            disabled
            data-pending="true"
            title={t('dialog.options.help_pending')}
            aria-describedby={PENDING_ID}
          >
            {t('dialog.options.help')}
          </Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
