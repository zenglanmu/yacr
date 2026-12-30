// File backstage overlay for the BIM profile.
//
// Opened by the band's accented File tab, this is a full-area surface over the
// ribbon and the drawing, between the title row and the status bar. The left
// column runs real File actions/commands through the shared item admission and
// dispatch (`itemEnabled`/`runItem`/`unavailable`); the right column reports
// the document facts the host already publishes, with blanks for absent data.
// No navigation row touches the filesystem or invents a recent-document list.
import React, { useEffect, useRef } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import type { IconName } from '../icons.tsx';
import { IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { BACKSTAGE_NAV } from '../chrome/backstage.ts';
import { itemLabel } from '../ribbon/ribbon-model.ts';
import { itemEnabled, runItem, unavailable } from './item-unavailable.tsx';
import { DOMAIN_PROFILES, domainOf } from '../domains/domains.ts';
import './backstage.css';

export interface BackstageProps {
  /** Dismiss the overlay and return to the previously active ribbon tab. */
  readonly onClose: () => void;
}

function displayValue(input: unknown): string {
  if (input === null || input === undefined) return '\u2014';
  if (typeof input === 'object') return JSON.stringify(input);
  if (typeof input === 'boolean') return input ? 'true' : 'false';
  return String(input);
}

export function Backstage({ onClose }: BackstageProps) {
  const { t } = useI18n();
  const shell = useShell();
  const rootRef = useRef<HTMLDivElement | null>(null);
  const restoreFocusRef = useRef<HTMLElement | null>(null);
  const popupOpen = shell.popupOpen;

  // Move focus into the overlay and hand it back to the opener on close, like
  // the other dismissible chrome surfaces.
  useEffect(() => {
    const previous = document.activeElement;
    restoreFocusRef.current = previous instanceof HTMLElement ? previous : null;
    rootRef.current?.focus({ preventScroll: true });
    return () => {
      const target = restoreFocusRef.current;
      restoreFocusRef.current = null;
      if (target && document.contains(target) && typeof target.focus === 'function') {
        try {
          target.focus({ preventScroll: true });
        } catch {
          // The opener may have been removed while the overlay was open.
        }
      }
    };
  }, []);

  // Escape closes the backstage and claims the key before the shell's global
  // shortcut handler (a live host dialog keeps it).
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape' || event.isComposing) return;
      if (popupOpen) return;
      event.preventDefault();
      event.stopPropagation();
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose, popupOpen]);

  const status = shell.status;
  const documentLabel = status?.documentLabel ?? null;
  const domain = documentLabel ? DOMAIN_PROFILES[domainOf(status)] : null;

  return createPortal(
    <div
      ref={rootRef}
      className="backstage"
      role="dialog"
      aria-modal="true"
      aria-label={t('bim.tab.file')}
      tabIndex={-1}
    >
      <button
        type="button"
        className="backstage__backdrop"
        aria-label={t('dialog.popup.close')}
        onClick={onClose}
      />
      <div className="backstage__surface">
        <header className="backstage__head">
          <button
            type="button"
            className="backstage__file-tab"
            aria-pressed={true}
            onClick={onClose}
          >
            {t('bim.tab.file')}
          </button>
          <h2 className="backstage__heading">{t('fileinfo.title')}</h2>
          <span className="backstage__close">
            <IconButton
              icon="close"
              label={t('fileinfo.close')}
              size="sm"
              onClick={onClose}
            />
          </span>
        </header>
        <div className="backstage__body">
          <nav className="backstage__nav" aria-label={t('ribbon.tabs_label')}>
            {BACKSTAGE_NAV.map(item => {
              const enabled = itemEnabled(shell, item);
              return (
                <button
                  key={item.id}
                  type="button"
                  className="backstage__nav-item"
                  disabled={!enabled}
                  title={enabled
                    ? (item.hintKey ? t(item.hintKey) : undefined)
                    : unavailable(t, item, shell)}
                  onClick={() => {
                    if (!enabled) return;
                    runItem(shell, item);
                    onClose();
                  }}
                >
                  <Icon name={item.icon as IconName} size={16} className="backstage__nav-icon" />
                  <span>{itemLabel(t, item)}</span>
                </button>
              );
            })}
          </nav>
          <section className="backstage__content" aria-label={t('fileinfo.title')}>
            <h3 className="backstage__content-heading">{t('fileinfo.title')}</h3>
            {!status ? (
              <p className="backstage__empty">{t('fileinfo.empty')}</p>
            ) : (
              <>
                <h4 className="backstage__section">{t('fileinfo.section.document')}</h4>
                <dl className="backstage__rows">
                  <dt>{t('resources.import.identity')}</dt>
                  <dd>{displayValue(documentLabel)}</dd>
                  <dt>{t('fileinfo.row.domain')}</dt>
                  <dd>{domain ? t(domain.labelKey) : displayValue(null)}</dd>
                  <dt>{t('fileinfo.row.entities')}</dt>
                  <dd>{displayValue(status.entityCount)}</dd>
                  <dt>{t('fileinfo.row.imports')}</dt>
                  <dd>{displayValue(status.importCount)}</dd>
                </dl>
                <h4 className="backstage__section">{t('fileinfo.section.renderer')}</h4>
                <dl className="backstage__rows">
                  <dt>{t('fileinfo.row.backend')}</dt>
                  <dd>{displayValue(status.backend)}</dd>
                  <dt>{t('fileinfo.row.adapter')}</dt>
                  <dd>{displayValue(status.adapter)}</dd>
                </dl>
                <h4 className="backstage__section">{t('fileinfo.section.status')}</h4>
                <dl className="backstage__rows">
                  <dt>{t('fileinfo.row.canOpen')}</dt>
                  <dd>{displayValue(status.canOpen)}</dd>
                  <dt>{t('fileinfo.row.canFit')}</dt>
                  <dd>{displayValue(status.canFit)}</dd>
                </dl>
              </>
            )}
          </section>
        </div>
      </div>
    </div>,
    document.body,
  );
}
