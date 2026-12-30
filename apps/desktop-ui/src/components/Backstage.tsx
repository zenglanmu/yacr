// File backstage overlay for the BIM profile.
//
// Opened by the band's accented File tab, this is a full-area surface over the
// ribbon and the drawing, between the title row and the status bar. The left
// column runs real File actions/commands through the shared item admission and
// dispatch (`itemEnabled`/`runItem`/`unavailable`), while the Info and Recent
// rows switch the right column in place. Info reports the document facts the
// host already publishes (blanks for absent data); Recent renders the real
// list the host returns through `useRecentFiles` and opens rows through it.
// No navigation row touches the filesystem or invents a document list.
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import type { IconName } from '../icons.tsx';
import { IconButton } from './primitives.tsx';
import { useI18n, useShell } from '../context.ts';
import { BACKSTAGE_DEFAULT_PAGE, BACKSTAGE_NAV, isBackstagePage } from '../chrome/backstage.ts';
import type { BackstagePage } from '../chrome/backstage.ts';
import { itemLabel } from '../ribbon/ribbon-model.ts';
import { itemEnabled, runItem, unavailable } from './item-unavailable.tsx';
import { unavailableReasonKey } from '../commands/commands.ts';
import { recentFileType, recentLastOpened, sortRecentEntries, useRecentFiles } from '../files/recent.ts';
import type { RecentFileEntry } from '../files/recent.ts';
import { DOMAIN_PROFILES, domainOf } from '../domains/domains.ts';
import './backstage.css';

const FOCUSABLE = [
  'button:not([disabled])',
  '[href]',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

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

// The Recent page owns the host read and open calls, so the hook mounts only
// while this page is selected (switching back to Info unmounts it and the read
// effect cleans up). Rows show only fields the host returned: the display name,
// the derived file type and the real opened tick; no path is invented.
function RecentFilesPage() {
  const { t } = useI18n();
  const shell = useShell();
  const recent = useRecentFiles();
  // Same admission rule as the StartPanel: a row is a real open, so it is held
  // while a load runs or while OPEN is not admitted, with the same refusal
  // sentence the Open action uses.
  const canOpen = shell.canCommand('OPEN');
  const recentDisabled = shell.loading || !canOpen;
  const openRefusal = t(unavailableReasonKey('OPEN', { status: shell.status, pending: shell.pending }), {
    command: t('file.open'),
  });
  const openRecent = (entry: RecentFileEntry) => {
    if (!recentDisabled) recent.open(entry);
  };
  // Pinned rows first, then the host's newest-first order; the host list itself
  // is never rewritten here.
  const entries: readonly RecentFileEntry[] =
    recent.state.kind === 'supported' ? sortRecentEntries(recent.state.entries) : [];
  return (
    <div className="backstage__recent">
      {recent.openError ? (
        <p className="backstage__recent-error" role="alert">
          {t('start.recent_failed', { name: recent.openError.name, reason: recent.openError.reason })}
        </p>
      ) : null}
      {recent.state.kind === 'loading' ? (
        <div className="backstage__recent-state backstage__recent-state--loading" role="status" aria-busy="true">
          <Icon name="spinner" size={16} className="spin" />
          <span className="sr-only">{t('fileinfo.row.loading')}</span>
        </div>
      ) : recent.state.kind === 'unsupported' ? (
        <div className="backstage__recent-state">
          <Icon name="info" size={16} />
          <p>{t('start.recent_unavailable')}</p>
        </div>
      ) : recent.state.kind === 'failed' ? (
        <div className="backstage__recent-state backstage__recent-state--error" role="alert">
          <Icon name="alert" size={16} />
          <p>{t('start.recent_failed', { name: t('start.recent'), reason: recent.state.reason })}</p>
        </div>
      ) : entries.length === 0 ? (
        <div className="backstage__recent-state">
          <Icon name="drawing" size={20} />
          <p>{t('start.recent_empty')}</p>
        </div>
      ) : (
        <>
          <div className="backstage__recent-header">
            <span>{t('start.column_name')}</span>
            <span>{t('start.column_file_type')}</span>
            <span>{t('start.column_last_opened')}</span>
          </div>
          <ul className="backstage__recent-list">
            {entries.map((entry, index) => {
              const openLabel = t('start.recent_open', { name: entry.displayName });
              return (
                <li key={`${index}:${entry.opaque}`}>
                  <button
                    type="button"
                    className="backstage__recent-row"
                    disabled={recentDisabled}
                    aria-label={openLabel}
                    title={recentDisabled ? openRefusal : openLabel}
                    onClick={() => openRecent(entry)}
                  >
                    <span className="backstage__recent-name-cell">
                      <span className="backstage__recent-icon" aria-hidden="true">
                        <Icon name="drawing" size={16} />
                      </span>
                      <span className="backstage__recent-name" title={entry.location ?? entry.displayName}>
                        {entry.displayName}
                      </span>
                    </span>
                    <span className="backstage__recent-type">{recentFileType(entry)}</span>
                    <span className="backstage__recent-opened">{recentLastOpened(entry.openedAtMs)}</span>
                  </button>
                </li>
              );
            })}
          </ul>
        </>
      )}
    </div>
  );
}

export function Backstage({ onClose }: BackstageProps) {
  const { t } = useI18n();
  const shell = useShell();
  const rootRef = useRef<HTMLDivElement | null>(null);
  const restoreFocusRef = useRef<HTMLElement | null>(null);
  const [page, setPage] = useState<BackstagePage>(BACKSTAGE_DEFAULT_PAGE);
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
  // shortcut handler (a live host dialog keeps it). Tab stays inside the modal
  // while it owns the keyboard; a host dialog above it keeps its own Tab order.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Tab') {
        if (event.isComposing || popupOpen) return;
        const node = rootRef.current;
        if (node === null) return;
        const focusable = Array.from(node.querySelectorAll<HTMLElement>(FOCUSABLE))
          .filter(element => element.getClientRects().length > 0 && element.tabIndex >= 0);
        if (focusable.length === 0) {
          event.preventDefault();
          node.focus({ preventScroll: true });
          return;
        }
        const active = document.activeElement;
        const current = active instanceof HTMLElement ? focusable.indexOf(active) : -1;
        const first = focusable[0];
        const last = focusable[focusable.length - 1];
        if (event.shiftKey && current <= 0) {
          event.preventDefault();
          last.focus();
        } else if (!event.shiftKey && (current === -1 || current === focusable.length - 1)) {
          event.preventDefault();
          first.focus();
        }
        return;
      }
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
        tabIndex={-1}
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
          <h2 className="backstage__heading">{page === 'recent' ? t('start.recent') : t('fileinfo.title')}</h2>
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
              if (isBackstagePage(item)) {
                const active = page === item.page;
                return (
                  <button
                    key={item.id}
                    type="button"
                    className={active ? 'backstage__nav-item is-active' : 'backstage__nav-item'}
                    aria-current={active ? 'page' : undefined}
                    onClick={() => setPage(item.page)}
                  >
                    <Icon name={item.icon as IconName} size={16} className="backstage__nav-icon" />
                    <span>{itemLabel(t, item)}</span>
                  </button>
                );
              }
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
          <section
            className="backstage__content"
            aria-label={page === 'recent' ? t('start.recent') : t('fileinfo.title')}
          >
            {page === 'recent' ? (
              <RecentFilesPage />
            ) : (
              <>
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
              </>
            )}
          </section>
        </div>
      </div>
    </div>,
    document.body,
  );
}
