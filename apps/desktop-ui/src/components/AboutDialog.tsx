// About dialog: the application name, the version the host reported in the
// popup payload, the product line, one honest intro paragraph, the author
// contact, a manual update check and Close. The shared overlay chrome owns the
// title, the close button and Escape; this file renders only the body and footer
// of the About dialog (ADR 0021 D1, WP3).
//
// The update section is a *view* of `update/store.ts`: the store owns the
// session check, the forced check and every failure kind. This dialog only
// translates the current status, never upgrades it (only `up-to-date` says the
// app is current) and never hides a reason the store reported.
//
// Styling: the dialog reuses the existing chrome classes (`.palette__head`, the
// shared Button primitives) and reads its layout metrics from `popup-layout.ts`
// — one content edge, one padding rhythm, and a vertically centred body, shared
// with the unknown-kind dialog so the two cannot drift. `about-dialog.css` adds
// only About-scoped touch targets and narrow-card rules.
import React, { useEffect, useRef, useState } from 'react';
import type { CSSProperties } from 'react';
import { Icon } from '../icons.tsx';
import { Button } from './primitives.tsx';
import { useI18n } from '../context.ts';
import { POPUP_KEYS, aboutVersionText } from '../popup/popup.ts';
import type { PopupView } from '../popup/popup.ts';
import { DIALOG_BODY, DIALOG_CONTENT, DIALOG_FOOT } from '../popup/popup-layout.ts';
import { writeClipboardText } from '../clipboard.ts';
import { RELEASE_PAGE_URL, LANDING_PAGE_URL } from '../update/config.ts';
import {
  forceUpdateCheck,
  openReleasePage,
  useUpdateStatus,
} from '../update/store.ts';
import './about-dialog.css';

const FOCUSABLE = [
  'button:not([disabled])',
  '[href]',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

// The same square mark the title bar uses, in token colours only.
const MARK = {
  display: 'grid',
  placeItems: 'center',
  width: 40,
  height: 40,
  flex: '0 0 auto',
  border: '1px solid var(--line-soft)',
  borderRadius: 'var(--radius)',
  background: 'var(--field)',
  color: 'var(--accent-text)',
};

const UPDATE_SECTION: CSSProperties = {
  display: 'flex',
  flexDirection: 'column',
  gap: 6,
  borderTop: '1px solid var(--line)',
};

const UPDATE_LINE: CSSProperties = {
  margin: 0,
  color: 'var(--text-dim)',
  fontSize: 11.5,
  lineHeight: 1.45,
};

/** The store's verbatim reason: small, muted, monospace, never hidden. */
const UPDATE_REASON: CSSProperties = {
  margin: 0,
  color: 'var(--text-muted)',
  fontSize: 10.5,
  lineHeight: 1.45,
  fontFamily: 'var(--font-mono)',
  overflowWrap: 'anywhere',
};

const UPDATE_ACTIONS: CSSProperties = {
  display: 'flex',
  alignItems: 'center',
  flexWrap: 'wrap',
  gap: 8,
};

const UPDATE_HINT: CSSProperties = {
  margin: 0,
  color: 'var(--text-dim)',
  fontSize: 11,
  lineHeight: 1.45,
  overflowWrap: 'anywhere',
};

const UPDATE_URL: CSSProperties = {
  display: 'block',
  padding: '4px 6px',
  background: 'var(--field)',
  border: '1px solid var(--line-soft)',
  borderRadius: 'var(--radius)',
  color: 'var(--accent-text)',
  fontFamily: 'var(--font-mono)',
  fontSize: 10.5,
  lineHeight: 1.4,
  overflowWrap: 'anywhere',
  userSelect: 'text',
};

// --- Project site row -----------------------------------------------------
// One compact line under the contact paragraph: the label, the URL in the same
// monospace well as the download fallback, and the two chip actions. It wraps
// instead of widening the card, so the row survives the 520px About window and
// a long translation.
const LANDING_ROW: CSSProperties = {
  display: 'flex',
  alignItems: 'center',
  flexWrap: 'wrap',
  gap: '6px 8px',
  paddingTop: 10,
  borderTop: '1px solid var(--line)',
};

const LANDING_LABEL: CSSProperties = {
  flex: '0 0 auto',
  color: 'var(--text-dim)',
  fontSize: 11,
  letterSpacing: '.2px',
};

/** The URL well: the update fallback's code style, inline in the row. */
const LANDING_URL: CSSProperties = {
  ...UPDATE_URL,
  display: 'inline-block',
  flex: '1 1 160px',
  minWidth: 0,
};

const LANDING_FAILURE: CSSProperties = { ...UPDATE_HINT, flexBasis: '100%' };

const COPY_STATE: CSSProperties = {
  fontSize: 10.5,
  lineHeight: 1.4,
  color: 'var(--text-muted)',
};

const COPY_STATE_OK: CSSProperties = { ...COPY_STATE, color: 'var(--ok)' };
const COPY_STATE_FAILED: CSSProperties = { ...COPY_STATE, color: 'var(--danger)' };

/** The transient copy result. `idle` is the quiet state. */
type CopyState = 'idle' | 'copied' | 'failed';

/** The About body: the host's payload view plus the overlay's close path. */
interface AboutDialogProps {
  readonly view: Extract<PopupView, { kind: 'about' }>;
  readonly onClose: () => void;
  /** A failed close, shown in the footer; empty when there is none. */
  readonly failure: string;
}

export function AboutDialog({ view, onClose, failure }: AboutDialogProps) {
  const { t } = useI18n();
  const status = useUpdateStatus();
  const bodyRef = useRef<HTMLDivElement>(null);
  const closeRef = useRef<HTMLButtonElement>(null);
  const [opening, setOpening] = useState(false);
  const [openFailed, setOpenFailed] = useState(false);
  const [copyState, setCopyState] = useState<CopyState>('idle');
  // The project-site row keeps its own transient state: a failure to open the
  // site is not an update-check answer and must not touch the update line.
  const [landingOpening, setLandingOpening] = useState(false);
  const [landingOpenFailed, setLandingOpenFailed] = useState(false);
  const [landingCopy, setLandingCopy] = useState<CopyState>('idle');

  // A new store answer starts a new proposition: the previous open refusal (and
  // its "copied" line) no longer describes what is on screen.
  useEffect(() => {
    setOpenFailed(false);
    setCopyState('idle');
  }, [status.kind]);

  // The overlay owns the dialog card, the title and Escape. This effect adds
  // the About-specific keyboard contract around that shared chrome: name the
  // dialog from its real heading and intro, start focus on the safe Close
  // action, keep Tab inside the card, and hand focus back to the opener when
  // the dialog leaves the document. Escape is deliberately left to the overlay
  // so it is handled once (and only once) while the popup is open.
  useEffect(() => {
    if (typeof document === 'undefined') return undefined;
    const body = bodyRef.current;
    const dialog = body?.closest<HTMLElement>('[role="dialog"]') ?? null;
    if (dialog === null) return undefined;
    const previous = document.activeElement instanceof HTMLElement
      ? document.activeElement
      : null;
    const heading = dialog.querySelector<HTMLElement>('h2');
    const previousHeadingId = heading?.id ?? '';
    if (heading !== null) {
      if (heading.id === '') heading.id = 'about-dialog-title';
      dialog.setAttribute('aria-labelledby', heading.id);
    }
    const description = dialog.querySelector<HTMLElement>('#about-dialog-description');
    if (description !== null) dialog.setAttribute('aria-describedby', description.id);
    closeRef.current?.focus({ preventScroll: true });

    const onKeyDown = (event: KeyboardEvent) => {
      if (event.defaultPrevented) return;
      if (event.isComposing || event.keyCode === 229) return;
      if (event.key !== 'Tab') return;
      const focusable = Array.from(dialog.querySelectorAll<HTMLElement>(FOCUSABLE))
        .filter(element => element.getClientRects().length > 0);
      if (focusable.length === 0) {
        event.preventDefault();
        body?.focus({ preventScroll: true });
        return;
      }
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      const active = document.activeElement;
      const inside = active !== null && dialog.contains(active);
      if (event.shiftKey && (!inside || active === first)) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && (!inside || active === last)) {
        event.preventDefault();
        first.focus();
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => {
      window.removeEventListener('keydown', onKeyDown, true);
      if (dialog.isConnected) {
        dialog.removeAttribute('aria-labelledby');
        dialog.removeAttribute('aria-describedby');
        if (heading !== null) {
          if (previousHeadingId === '') heading.removeAttribute('id');
          else heading.id = previousHeadingId;
        }
      } else if (previous !== null && previous.isConnected) {
        try {
          previous.focus({ preventScroll: true });
        } catch {
          // The opener may have unmounted with the dialog.
        }
      }
    };
  }, []);

  // The brand is the part of `app.title` before the tagline separator, exactly
  // as the title bar derives it.
  const appName = t('app.title').split(' \u2014 ')[0];
  // One line from the catalog template: both `{version}` and `{build}` are
  // filled from the payload (or an explicit `—`), never left as placeholders.
  const versionLine = aboutVersionText(view, t);

  // Only the store decides what may be claimed. `idle` and `skipped` are quiet;
  // in particular "up to date" exists only for `up-to-date`.
  let updateLine: string | null = null;
  if (status.kind === 'checking') updateLine = t(POPUP_KEYS.updateChecking);
  else if (status.kind === 'up-to-date') updateLine = t(POPUP_KEYS.updateUpToDate);
  else if (status.kind === 'available') updateLine = t(POPUP_KEYS.updateAvailable, { version: `v${status.latest}` });
  else if (status.kind === 'unavailable') updateLine = t(POPUP_KEYS.updateUnavailable);
  else if (status.kind === 'unsupported') updateLine = t(POPUP_KEYS.updateUnsupported);

  function handleCheck(): void {
    setOpenFailed(false);
    setCopyState('idle');
    forceUpdateCheck();
  }

  async function handleOpenDownload(): Promise<void> {
    if (opening) return;
    setOpening(true);
    try {
      const result = await openReleasePage();
      if (result.ok) {
        setOpenFailed(false);
      } else {
        setOpenFailed(true);
        setCopyState('idle');
      }
    } catch {
      // A rejecting caller is a failed open, never a success.
      setOpenFailed(true);
      setCopyState('idle');
    } finally {
      setOpening(false);
    }
  }

  async function handleCopy(): Promise<void> {
    try {
      const copied = await writeClipboardText(RELEASE_PAGE_URL);
      setCopyState(copied ? 'copied' : 'failed');
    } catch {
      setCopyState('failed');
    }
  }

  async function handleOpenLanding(): Promise<void> {
    if (landingOpening) return;
    setLandingOpening(true);
    try {
      // No second IPC: the shell's fixed `cad_open_release_page` target is this
      // same landing page at its `#download` anchor, so the site opens (just
      // scrolled to downloads) and a refusal is reported honestly.
      const result = await openReleasePage();
      if (result.ok) {
        setLandingOpenFailed(false);
      } else {
        setLandingOpenFailed(true);
        setLandingCopy('idle');
      }
    } catch {
      // A rejecting caller is a failed open, never a success.
      setLandingOpenFailed(true);
      setLandingCopy('idle');
    } finally {
      setLandingOpening(false);
    }
  }

  async function handleCopyLanding(): Promise<void> {
    try {
      const copied = await writeClipboardText(LANDING_PAGE_URL);
      setLandingCopy(copied ? 'copied' : 'failed');
    } catch {
      setLandingCopy('failed');
    }
  }

  return (
    <>
      <div ref={bodyRef} className="about-dialog__body" style={DIALOG_BODY} tabIndex={-1}>
        <div style={DIALOG_CONTENT}>
          <div style={{ display: 'flex', alignItems: 'center', gap: 12 }}>
            <span style={MARK} aria-hidden="true"><Icon name="app" size={22} /></span>
            <div style={{ minWidth: 0 }}>
              <p style={{ margin: 0, fontSize: 15, fontWeight: 600, letterSpacing: '.2px', color: 'var(--text)' }}>
                {appName}
              </p>
              <p style={{ margin: '3px 0 0', fontSize: 11, color: 'var(--text-muted)', fontVariantNumeric: 'tabular-nums' }}>
                {versionLine}
              </p>
            </div>
          </div>
          {/* The update result sits directly under the version, not at the
              bottom of the body: the About card has a fixed height, so an
              available release (with its action and possible copy fallback)
              must stay visible when the product copy scrolls. */}
          {updateLine !== null ? (
            <div role="status" aria-live="polite" style={UPDATE_SECTION}>
              <p style={UPDATE_LINE}>{updateLine}</p>
              {status.kind === 'unavailable' ? (
                <p style={UPDATE_REASON}>{status.reason}</p>
              ) : null}
              {status.kind === 'available' ? (
                <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
                  <div style={UPDATE_ACTIONS}>
                    <Button
                      variant="chip"
                      size="sm"
                      icon="launcher"
                      iconSize={14}
                      disabled={opening}
                      title={opening ? t(POPUP_KEYS.openDownload) : undefined}
                      onClick={() => { void handleOpenDownload(); }}
                    >
                      {t(POPUP_KEYS.openDownload)}
                    </Button>
                  </div>
                  {openFailed ? (
                    <div style={{ display: 'flex', flexDirection: 'column', gap: 5 }}>
                      <p role="alert" style={UPDATE_HINT}>{t('update.open.failed')}</p>
                      <code style={UPDATE_URL}>{RELEASE_PAGE_URL}</code>
                      <div style={UPDATE_ACTIONS}>
                        <Button
                          variant="chip"
                          size="sm"
                          icon="copy"
                          iconSize={14}
                          onClick={() => { void handleCopy(); }}
                        >
                          {t('update.copy')}
                        </Button>
                        {copyState === 'copied' ? (
                          <span style={COPY_STATE_OK}>{t('update.copy.copied')}</span>
                        ) : null}
                        {copyState === 'failed' ? (
                          <span role="alert" style={COPY_STATE_FAILED}>{t('update.copy.failed')}</span>
                        ) : null}
                      </div>
                    </div>
                  ) : null}
                </div>
              ) : null}
            </div>
          ) : null}
          <div style={{ display: 'flex', flexDirection: 'column', gap: 8, maxWidth: '52ch' }}>
            <p style={{ margin: 0, color: 'var(--accent-text)', fontSize: 12, fontWeight: 600, letterSpacing: '.2px' }}>
              {t(POPUP_KEYS.subtitle)}
            </p>
            <p
              id="about-dialog-description"
              className="about-dialog__intro"
              style={{ margin: 0, color: 'var(--text-dim)', fontSize: 12, lineHeight: 1.5 }}
            >
              {t(POPUP_KEYS.intro)}
            </p>
            <p style={{ margin: 0, color: 'var(--text-muted)', fontSize: 11.5, lineHeight: 1.45 }}>
              {t(POPUP_KEYS.contact)}
            </p>
          </div>
          <div style={LANDING_ROW}>
            <span style={LANDING_LABEL}>{t(POPUP_KEYS.landing)}</span>
            <code style={LANDING_URL}>{LANDING_PAGE_URL}</code>
            <div style={UPDATE_ACTIONS}>
              <Button
                variant="chip"
                size="sm"
                icon="launcher"
                iconSize={14}
                disabled={landingOpening}
                title={landingOpening ? t(POPUP_KEYS.openLanding) : undefined}
                onClick={() => { void handleOpenLanding(); }}
              >
                {t(POPUP_KEYS.openLanding)}
              </Button>
              <Button
                variant="chip"
                size="sm"
                icon="copy"
                iconSize={14}
                onClick={() => { void handleCopyLanding(); }}
              >
                {t('update.copy')}
              </Button>
              {landingCopy === 'copied' ? (
                <span style={COPY_STATE_OK}>{t('update.copy.copied')}</span>
              ) : null}
              {landingCopy === 'failed' ? (
                <span role="alert" style={COPY_STATE_FAILED}>{t('update.copy.failed')}</span>
              ) : null}
            </div>
            {landingOpenFailed ? (
              <p role="alert" style={LANDING_FAILURE}>{t('update.open.failed')}</p>
            ) : null}
          </div>
        </div>
      </div>
      <footer className="about-dialog__footer" style={DIALOG_FOOT}>
        {failure ? (
          <p
            className="palette__error about-dialog__error"
            role="alert"
            title={failure}
            style={{ margin: '0 auto 0 0', minWidth: 0, maxWidth: '100%', overflowWrap: 'anywhere' }}
          >
            {failure}
          </p>
        ) : null}
        <Button
          variant="chip"
          onClick={handleCheck}
          disabled={status.kind === 'checking'}
          title={status.kind === 'checking' ? t(POPUP_KEYS.updateChecking) : undefined}
        >
          {t(POPUP_KEYS.updateCheck)}
        </Button>
        <Button ref={closeRef} variant="solid" onClick={onClose}>{t(POPUP_KEYS.close)}</Button>
      </footer>
    </>
  );
}
