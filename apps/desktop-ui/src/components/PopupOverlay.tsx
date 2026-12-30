// PopupOverlay: the one in-DOM modal overlay for every popup kind (ADR 0021
// D1/D2, WP3).
//
// Since WP3 the popup is not a second window: it is an overlay in this same
// document, rendered through a portal into `document.body` so it sits above the
// whole shell. The host keeps the state machine and the modal input gate;
// `cad_status.popup` decides whether this component is mounted at all.
//
// Structure:
//
//   * **persistent chrome** — title and close button, rendered *outside* the
//     body boundary. It exists even when the body cannot render (a malformed
//     payload, a body component that throws), so the close affordance and Esc
//     are always reachable;
//   * **body boundary** — a React error boundary around the kind's body. A
//     throwing body is replaced by an explicit `dialog.popup.body_failed` line
//     instead of blanking the overlay (or the shell behind it).
//
// Escape is owned here and nowhere else while a popup is open: the shell's
// global handler returns early, so a tool's Escape never competes with the
// dialog's close. An IME composition owns its own keys. A scrim press, Close
// and Escape share one guarded close request; the overlay also fills the
// focus fallbacks (initial focus, Tab cycle, opener restore) for any body
// that does not install its own, including the unknown and failed states.
import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import type { CSSProperties } from 'react';
import { createPortal } from 'react-dom';
import { invoke } from '../host/invoke.ts';
import { Icon } from '../icons.tsx';
import type { IconName } from '../icons.tsx';
import { IconButton } from './primitives.tsx';
import { useI18n } from '../context.ts';
import { closePopup, POPUP_BLANK, POPUP_KEYS, popupView } from '../popup/popup.ts';
import type { PopupPayload, PopupView } from '../popup/popup.ts';
import type { Translator } from '../i18n.ts';
import { POPUP_TEXT_KEYS } from '../popup/popup-textedit.ts';
import { OPTIONS_KEYS } from '../options/options.ts';
import {
  DIALOG_BODY,
  DIALOG_CARD,
  DIALOG_CONTENT,
  DIALOG_HEAD,
  DIALOG_TITLE,
  POPUP_CARD_SIZE,
} from '../popup/popup-layout.ts';
import { AboutDialog } from './AboutDialog.tsx';
import { OptionsDialog } from './OptionsDialog.tsx';
import { TextEditDialog } from './TextEditDialog.tsx';

const TYPE_STYLE = Object.freeze({
  margin: 0,
  color: 'var(--text-dim)',
  lineHeight: 1.5,
  maxWidth: '46ch',
});

/** Every control the overlay's fallback Tab cycle may land on. */
const FOCUSABLE = [
  'button:not([disabled])',
  '[href]',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

/** A body that throws is replaced by this explicit line, never by a blank card. */
function BodyFailure({ text }: { readonly text: string }) {
  return (
    <div style={DIALOG_BODY}>
      <div style={DIALOG_CONTENT}>
        <p className="palette__error" role="alert" style={TYPE_STYLE}>
          {text}
        </p>
      </div>
    </div>
  );
}

/** The error boundary around one dialog body (the chrome above it survives). */
interface BodyBoundaryProps {
  readonly fallback: React.ReactNode;
  /** Called after a throwing body is replaced, so focus can go to the chrome. */
  readonly onFailure?: () => void;
  readonly children?: React.ReactNode;
}

class PopupBodyBoundary extends React.Component<BodyBoundaryProps, { failed: boolean }> {
  constructor(props: BodyBoundaryProps) {
    super(props);
    this.state = { failed: false };
  }

  static getDerivedStateFromError() {
    return { failed: true };
  }

  componentDidCatch(error: unknown) {
    // Technical console line only; the user-visible line is catalog copy.
    console.error('popup body failed', error);
    this.props.onFailure?.();
  }

  render() {
    return this.state.failed ? this.props.fallback : this.props.children;
  }
}

/**
 * The explicit state for a kind this bundle does not implement (or a payload
 * that did not match its kind): the requested kind and the honest "not
 * available in this build" line. The persistent chrome still provides Close.
 */
function UnknownDialog({ kind, failure }: { readonly kind: string | null; readonly failure: string }) {
  const { t } = useI18n();
  return (
    <div style={DIALOG_BODY}>
      <div style={DIALOG_CONTENT}>
        <p style={TYPE_STYLE}>
          {t('status.toggle_unsupported', { name: kind ?? '\u2014' })}
        </p>
        {failure ? (
          <p className="palette__error" role="alert" style={TYPE_STYLE}>{failure}</p>
        ) : null}
      </div>
    </div>
  );
}

function titleFor(view: PopupView, t: Translator): string {
  if (view.kind === 'about') return t(POPUP_KEYS.title);
  if (view.kind === 'textEdit') return t(POPUP_TEXT_KEYS.title);
  if (view.kind === 'options') return t(OPTIONS_KEYS.title);
  // An unnamed unknown state still has to name its dialog: reuse the body's
  // explicit "unavailable" line with the blank marker, never an empty heading.
  return view.requestedKind ?? t('status.toggle_unsupported', { name: POPUP_BLANK });
}

function iconFor(view: PopupView): IconName {
  if (view.kind === 'about') return 'app';
  if (view.kind === 'textEdit') return 'text';
  if (view.kind === 'options') return 'settings';
  return 'alert';
}

type PopupCardStyle = CSSProperties & { readonly '--popup-card-height': string };

function cardStyle(view: PopupView): PopupCardStyle {
  const size = POPUP_CARD_SIZE[view.kind] ?? POPUP_CARD_SIZE.about;
  return {
    ...DIALOG_CARD,
    display: 'flex',
    flexDirection: 'column',
    width: `min(${size.width}px, calc(100vw - 32px))`,
    maxWidth: 'calc(100vw - 16px)',
    // The height is applied by `.popup-dialog--sized` in style.css, where the
    // `vh` declaration is followed by a `dvh` override: a viewport-resize-aware
    // cap with a fallback. The variable carries the per-kind preferred size.
    '--popup-card-height': `${size.height}px`,
    boxShadow: '0 18px 48px rgba(0, 0, 0, .45)',
  };
}

/** The host's dialog block (`cad_status.popup`) as this overlay reads it. */
interface OpenPopupState {
  /** The locked dialog kind (`about`, `textEdit`, `options`). */
  readonly kind: string;
  /** Whether the host holds the modal input gate for it. */
  readonly modal: boolean;
}

/** What the app hands the overlay: the host's dialog block and the fresh payload. */
interface PopupOverlayProps {
  /** `cad_status.popup` (`{kind, label, modal}`), or `null`/absent when closed. */
  readonly popup: OpenPopupState | null | undefined;
  /** The validated payload of the fresh open, or `null` (never fetched here). */
  readonly payload: PopupPayload | null | undefined;
}

/**
 * @param popup  the host's `cad_status.popup` block (`{ kind, label, modal }`)
 * @param payload the validated payload of the fresh open, or `null` (existing
 *   instance / no payload kind). Never fetched from the host here.
 */
export function PopupOverlay({ popup, payload }: PopupOverlayProps) {
  const { t } = useI18n();
  const [failure, setFailure] = useState('');
  const [bodyFailures, setBodyFailures] = useState(0);
  const cardRef = useRef<HTMLElement | null>(null);
  const closingRef = useRef(false);
  // The opener is read on the first render, before a body dialog focuses its
  // own first control. Restoring here covers the bodies that do not do it.
  const openerRef = useRef<HTMLElement | null>(null);
  if (openerRef.current === null && typeof document !== 'undefined') {
    const active = document.activeElement;
    if (active instanceof HTMLElement && active !== document.body) openerRef.current = active;
  }
  const view = useMemo(
    () => popupView(popup?.kind, payload),
    [popup?.kind, payload],
  );
  const dialogTitle = titleFor(view, t);

  // Every close path funnels here. The host owns the gate: an accepted close
  // clears it, and the next `cad_status` unmounts the overlay. A failure is
  // reported in place and the persistent chrome stays live, so a retry is
  // always possible. The in-flight guard makes a double Close/Escape/backdrop
  // press one `cad_close_popup` request, not two.
  const requestClose = useCallback(() => {
    if (closingRef.current) return;
    closingRef.current = true;
    void closePopup(invoke).then(result => {
      closingRef.current = false;
      if (result.kind !== 'accepted') {
        setFailure(result.error);
      } else {
        setFailure('');
      }
    });
  }, []);

  const noteBodyFailure = useCallback(() => setBodyFailures(count => count + 1), []);

  // A press that starts on the scrim itself dismisses the modal; a press inside
  // the card that drifts out onto the scrim does not.
  const onBackdropPointerDown = useCallback((event: React.PointerEvent<HTMLDivElement>) => {
    if (event.target === event.currentTarget) requestClose();
  }, [requestClose]);

  // The overlay's fallback modal focus contract. A body dialog moves focus into
  // its own first control on mount (its effect runs before this one); this only
  // fills the gaps the shared chrome must own: unknown kinds, a failed body,
  // and a dialog body with no trap/opener restore of its own. It never steals
  // focus from a control already inside the card.
  useEffect(() => {
    if (typeof document === 'undefined') return;
    const card = cardRef.current;
    if (card === null) return;
    const active = document.activeElement;
    if (active !== null && card.contains(active)) return;
    const target = card.querySelector<HTMLElement>(FOCUSABLE) ?? card;
    target.focus({ preventScroll: true });
  }, [view.kind, bodyFailures]);

  // Hand the keyboard back to the opener when the overlay leaves the document.
  // About/Options restore it themselves; the check makes the second hand-off a
  // no-op. A body failure keeps the card mounted, so no restore happens there.
  useEffect(() => () => {
    const opener = openerRef.current;
    if (typeof document === 'undefined' || opener === null || !opener.isConnected) return;
    if (document.activeElement === opener) return;
    try {
      opener.focus({ preventScroll: true });
    } catch {
      // The opener may have unmounted with its owner.
    }
  }, []);

  // The overlay's one accelerator. The shell's global handler returns early
  // while a popup is open, so there is exactly one Escape owner. Tab gets a
  // fallback cycle for the bodies without their own trap; a body trap that
  // already moved focus set `defaultPrevented`, so the two never both act.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      if (event.key === 'Tab' && !event.defaultPrevented) {
        const card = cardRef.current;
        if (card === null) return;
        const active = document.activeElement;
        // A nested portal dialog (the colour chooser in the text editor, the
        // plot style inspector) owns its own focus cycle; the fallback only
        // owns the shared card and focus that fell outside every dialog.
        const activeDialog = active instanceof HTMLElement
          ? active.closest<HTMLElement>('[role="dialog"]')
          : null;
        if (activeDialog !== null && activeDialog !== card) return;
        const focusable = Array.from(card.querySelectorAll<HTMLElement>(FOCUSABLE))
          .filter(element => element.getClientRects().length > 0);
        if (focusable.length === 0) {
          event.preventDefault();
          card.focus({ preventScroll: true });
          return;
        }
        const first = focusable[0];
        const last = focusable[focusable.length - 1];
        const inside = active !== null && card.contains(active);
        if (event.shiftKey && (!inside || active === first)) {
          event.preventDefault();
          last.focus();
        } else if (!event.shiftKey && (!inside || active === last)) {
          event.preventDefault();
          first.focus();
        }
        return;
      }
      if (event.key !== 'Escape' || event.defaultPrevented) return;
      event.preventDefault();
      requestClose();
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [requestClose]);

  let body: React.ReactNode;
  if (view.kind === 'about') {
    body = <AboutDialog view={view} onClose={requestClose} failure={failure} />;
  } else if (view.kind === 'textEdit') {
    body = <TextEditDialog view={view} onClose={requestClose} closeFailure={failure} />;
  } else if (view.kind === 'options') {
    body = <OptionsDialog onClose={requestClose} closeFailure={failure} />;
  } else {
    body = <UnknownDialog kind={view.requestedKind} failure={failure} />;
  }

  const fillsHeight = view.kind === 'textEdit' || view.kind === 'options';
  const dialogClass = [
    'popup-dialog',
    'popup-dialog--sized',
    fillsHeight ? '' : 'popup-dialog--auto',
  ].filter(Boolean).join(' ');
  const content = (
    <div
      className="popup-overlay"
      data-yacr-popup={view.requestedKind ?? 'unknown'}
      onPointerDown={onBackdropPointerDown}
    >
      <main
        ref={cardRef}
        tabIndex={-1}
        className={dialogClass}
        role="dialog"
        aria-modal={popup?.modal === true ? 'true' : undefined}
        aria-label={dialogTitle || undefined}
        style={cardStyle(view)}
      >
        <header className="palette__head" style={DIALOG_HEAD}>
          <h2 style={DIALOG_TITLE}>
            <Icon name={iconFor(view)} size={15} />
            {dialogTitle}
          </h2>
          <IconButton icon="close" size="xs" label={t(POPUP_KEYS.close)} onClick={requestClose} />
        </header>
        <PopupBodyBoundary
          key={view.requestedKind ?? 'unknown'}
          onFailure={noteBodyFailure}
          fallback={<BodyFailure text={t(POPUP_KEYS.bodyFailed)} />}
        >
          {body}
        </PopupBodyBoundary>
      </main>
    </div>
  );

  return typeof document === 'undefined' ? content : createPortal(content, document.body);
}
