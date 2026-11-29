// The domain switcher: one control in the navigation dock's fixed head.
//
// It is chrome appearance, not a CAD view tool, so it lives beside the theme
// switch in the head rather than in the scrolling rail (the same placement rule
// `NavigationDock` already documents).
//
// The dialog is a **centred modal**, not a popover anchored at the head. The
// mechanical/assembly profiles fold the rail into a small chip in the top-right
// corner, which is also where the orientation cube floats; an anchored popover
// therefore covered the cube and could not be dismissed without first moving
// the pointer off the control the user was trying to reach. A centred dialog
// keeps the cube (and the drawing) clear, stages the choice, and has explicit
// OK/Close actions. The host still owns admission: a write is a
// `cad_set_application_domain` request and the next `cad_status` reports it; a
// session-only preview is used only when no document is open. A refusal is
// shown inside the dialog and the current profile never flips locally.
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { useI18n, useShell } from '../context.ts';
import { invoke } from '../host/invoke.ts';
import { Button } from './primitives.tsx';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import type { DomainId } from '../domains/domains.ts';
import {
  DOMAIN_IDS,
  DOMAIN_PROFILES,
  writeDomain,
} from '../domains/domains.ts';
import {
  clearPreviewDomain,
  currentDomain,
  domainStoreSnapshot,
  previewDomain,
  renderedDomain,
  setSwitcherOpen,
  subscribeDomainStore,
  toggleSwitcher,
} from '../domains/store.ts';

/** Apply the rendered domain to `<html data-domain>` (the stylesheet switch). */
export function applyDomainAttribute(domain: string): void {
  if (typeof document === 'undefined') return;
  document.documentElement.dataset.domain = domain;
}

export function DomainSwitcher() {
  const { t } = useI18n();
  const shell = useShell();
  const store = useSyncExternalStore(subscribeDomainStore, domainStoreSnapshot);
  const current = currentDomain(shell.status);
  const rendered = renderedDomain(shell.status);

  // The attribute is written before paint so a domain change and its colours land
  // together. A profile whose native interface is not wired falls back to the
  // drafting theme (and the drafting chrome), so the attribute is the **rendered**
  // domain, not the requested one.
  useEffect(() => {
    applyDomainAttribute(rendered);
  }, [rendered]);

  // A document reports its own domain: the document-less preview must not linger
  // into the next welcome page.
  useEffect(() => {
    if (!shell.documentLabel) return;
    // The document is the authority from now on; a welcome-page preview must not
    // reappear when it closes.
    clearPreviewDomain();
    setSwitcherOpen(false);
  }, [shell.documentLabel]);

  const label = t('domain.switcher', { domain: t(DOMAIN_PROFILES[current].labelKey) });
  return (
    <div className="domain-switcher">
      <button
        type="button"
        className="domain-switcher__button"
        aria-haspopup="dialog"
        aria-expanded={store.switcherOpen}
        aria-label={label}
        title={label}
        onClick={toggleSwitcher}
      >
        <Icon name="app" size={16} />
      </button>
      {store.switcherOpen ? (
        <DomainSwitcherDialog current={current} onClose={() => setSwitcherOpen(false)} />
      ) : null}
    </div>
  );
}

/**
 * The centred modal itself.
 *
 * Split into its own component so the focus trap and Escape handler are mounted
 * only while the dialog is open (the parent's hooks must run unconditionally).
 * `pending` is the staged choice: selecting a row never writes anything, and
 * Close discards the stage.
 */
function DomainSwitcherDialog({ current, onClose }: {
  readonly current: DomainId;
  readonly onClose: () => void;
}) {
  const { t } = useI18n();
  const shell = useShell();
  const [pending, setPending] = useState<DomainId>(current);
  const [failure, setFailure] = useState('');
  const [busy, setBusy] = useState(false);
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const okRef = useRef<HTMLButtonElement | null>(null);
  useConfirmDialogFocus({ dialog: dialogRef, initial: okRef }, onClose);

  const confirm = (): void => {
    setFailure('');
    if (!shell.documentLabel) {
      previewDomain(pending);
      onClose();
      return;
    }
    if (pending === current) {
      onClose();
      return;
    }
    setBusy(true);
    void writeDomain(invoke, pending).then(result => {
      setBusy(false);
      if (result.kind === 'failed') {
        setFailure(t('domain.switch_failed', { reason: result.code }));
        return;
      }
      onClose();
    });
  };

  const title = t('domain.switcher_label');
  const content = (
    <div className="popup-overlay domain-switcher__overlay">
      <button
        type="button"
        className="domain-switcher__backdrop"
        aria-label={t('domain.close')}
        onClick={onClose}
      />
      <div
        ref={dialogRef}
        className="domain-switcher__dialog"
        role="dialog"
        aria-modal="true"
        aria-label={title}
      >
        <p className="domain-switcher__title">{title}</p>
        <div className="domain-switcher__list" role="radiogroup" aria-label={title}>
          {DOMAIN_IDS.map(id => {
            const profile = DOMAIN_PROFILES[id];
            const active = id === pending;
            return (
              <button
                key={id}
                type="button"
                role="radio"
                aria-checked={active}
                className={['domain-switcher__row', active ? 'is-on' : ''].filter(Boolean).join(' ')}
                onClick={() => setPending(id)}
              >
                <span className="domain-switcher__name">{t(profile.labelKey)}</span>
                <span className="domain-switcher__reference">{t(profile.referenceKey)}</span>
                {profile.placeholder ? (
                  <span className="domain-switcher__tag">{t('domain.placeholder_tag')}</span>
                ) : null}
              </button>
            );
          })}
        </div>
        {!shell.documentLabel ? (
          <p className="domain-switcher__hint">{t('domain.preview_hint')}</p>
        ) : null}
        {failure ? <p className="domain-switcher__error" role="alert">{failure}</p> : null}
        <div className="domain-switcher__actions">
          <Button variant="ghost" onClick={onClose}>
            {t('domain.close')}
          </Button>
          <Button ref={okRef} variant="solid" disabled={busy} onClick={confirm}>
            {t('dialog.options.ok')}
          </Button>
        </div>
      </div>
    </div>
  );
  return typeof document === 'undefined' ? content : createPortal(content, document.body);
}
