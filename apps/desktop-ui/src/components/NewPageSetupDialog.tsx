// AutoCAD New Page Setup dialog (opened by the Page Setup Manager's `New...`).
//
// AutoCAD 2024 shows `Page setup name` and a `Base setup` list
// (`<None>`, `<Default output device>`, `<Previous Plot>`) with `OK`, `Cancel`
// and `Help`. This host has no named page-setup model and no page-setup storage,
// so the name field and the setup list are disabled pending controls, `OK` and
// `Help` are disabled with their pending reason, and only `Cancel` (or Escape /
// a backdrop click) closes the dialog without creating anything.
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
