// Legacy New Page Setup dialog (not mounted by the delivered Page Setup
// Manager). It shows `Page setup name` and a `Base setup` list (`<None>`,
// `<Default output device>`, `<Previous Plot>`) with `OK`, `Cancel` and `Help`.
//
// Named page setups **are** modelled now: the delivered entry is Page Setup
// Manager's `New...` inline form (which saves the current layout's page setup
// with `PAGESETUP SAVE`). This standalone dialog is an orphan kept only as a
// reference surface, so every control except `Cancel` stays disabled and its
// catalog copy points at the real manager entry instead of claiming named page
// setups do not exist. `Base setup` templates remain outside the delivered
// `New...` flow.
import React, { useEffect, useMemo, useRef } from 'react';
import { createPortal } from 'react-dom';
import { Button, IconButton } from './primitives.tsx';
import { useI18n } from '../context.ts';
import { newPageSetupModel } from '../cad/page-setup.ts';
import './page-setup.css';

export interface NewPageSetupDialogProps {
  readonly onClose: () => void;
}

export function NewPageSetupDialog({ onClose }: NewPageSetupDialogProps) {
  const { t } = useI18n();
  const model = useMemo(() => newPageSetupModel(), []);
  const sectionRef = useRef<HTMLElement | null>(null);
  const previousFocusRef = useRef<HTMLElement | null>(null);

  useEffect(() => {
    previousFocusRef.current = document.activeElement instanceof HTMLElement
      ? document.activeElement
      : null;
    sectionRef.current?.focus?.({ preventScroll: true });
    return () => {
      const target = previousFocusRef.current;
      if (target && target.isConnected !== false) target.focus?.({ preventScroll: true });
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
      className="page-setup__backdrop page-setup__backdrop--nested"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        ref={sectionRef}
        tabIndex={-1}
        className="page-setup page-setup-new"
        role="dialog"
        aria-modal="true"
        aria-labelledby="new-page-setup-heading"
        data-testid="new-page-setup"
      >
        <header className="page-setup__head">
          <h2 id="new-page-setup-heading">{t(model.titleKey)}</h2>
          <IconButton icon="close" size="xs" label={t('dialog.options.close')} onClick={onClose} />
        </header>
        <div className="page-setup__body page-setup-new__body">
          <label className="page-setup__field" title={t(model.namePendingKey)}>
            <span>{t(model.nameLabelKey)}</span>
            <input
              type="text"
              value=""
              placeholder={t(model.namePlaceholderKey)}
              autoComplete="off"
              spellCheck={false}
              readOnly
              disabled
              data-pending="true"
              aria-label={t(model.nameLabelKey)}
              title={t(model.namePendingKey)}
            />
          </label>
          <label className="page-setup__field" title={t(model.basePendingKey)}>
            <span>{t(model.baseLabelKey)}</span>
            <select
              value={model.baseSelected}
              disabled
              data-pending="true"
              aria-label={t(model.baseLabelKey)}
              title={t(model.basePendingKey)}
              onChange={() => undefined}
            >
              {model.baseOptions.map(option => (
                <option key={option.id} value={option.id} disabled>
                  {t(option.labelKey)}
                </option>
              ))}
            </select>
          </label>
          <p className="page-setup__hint page-setup-new__pending" role="status" data-pending="true">
            {t(model.pendingNoticeKey)}
          </p>
        </div>
        <footer className="page-setup__footer page-setup-new__footer">
          <Button
            variant="solid"
            disabled={!model.buttons.ok.enabled}
            title={model.buttons.ok.pendingKey !== null ? t(model.buttons.ok.pendingKey) : undefined}
            data-pending="true"
          >
            {t('new_page_setup.ok')}
          </Button>
          <Button
            disabled={!model.buttons.cancel.enabled}
            onClick={onClose}
          >
            {t('new_page_setup.cancel')}
          </Button>
          <Button
            disabled={!model.buttons.help.enabled}
            title={model.buttons.help.pendingKey !== null ? t(model.buttons.help.pendingKey) : undefined}
            data-pending="true"
          >
            {t('new_page_setup.help')}
          </Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
