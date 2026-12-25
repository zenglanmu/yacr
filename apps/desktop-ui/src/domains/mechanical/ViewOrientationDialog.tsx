// Mechanical View Orientation dialog.
//
// The View menu's "View Orientation…" row opens this modal. It lists the seven
// real standard views from `STANDARD_VIEWS` — the same data and labels the
// ribbon, ViewCube and heads-up menu use — with each tile's enabled state taken
// from `standardViewAvailable(shell, view)`. A tile click dispatches the
// view's existing typed request through `shell.runStandardView(view)`; the
// dialog adds no standard-view data, no command, no IPC and no storage.
//
// The outer component owns the session-store read and the profile/carrier/
// document gate. When the gate closes (another domain, viewer, compact layout
// or no visible document) the store is closed so a stale dialog can never
// reopen. The inner window mounts only while open and in the mechanical desktop
// profile; focus enters the dialog, Tab stays inside, Escape/backdrop/close
// dismiss it, and the opener regains focus on unmount.
import { useEffect, useRef, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { useI18n, useShell } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import type { IconName } from '../../icons.tsx';
import { IconButton } from '../../components/primitives.tsx';
import { STANDARD_VIEWS, standardViewAvailable } from '../../cad/view3d.ts';
import { renderedDomain } from '../store.ts';
import {
  closeViewOrientation,
  subscribeViewOrientation,
  viewOrientationSnapshot,
} from './view-orientation-store.ts';
import './mechanical-view-orientation.css';

const FOCUSABLE = [
  'button:not([disabled])',
  '[href]',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

function ViewOrientationDialogWindow() {
  const { t } = useI18n();
  const shell = useShell();
  const dialogRef = useRef<HTMLDivElement>(null);

  // Move focus into the dialog once on mount; hand it back to whatever owned
  // it before on unmount when that element is still on the page.
  useEffect(() => {
    const previous = document.activeElement;
    dialogRef.current?.focus({ preventScroll: true });
    return () => {
      if (previous instanceof HTMLElement && previous.isConnected) {
        previous.focus({ preventScroll: true });
      }
    };
  }, []);

  // Escape closes the dialog and owns the key while it is open, so the shell
  // does not also cancel a tool behind it. Tab stays inside the modal.
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      if (event.key === 'Escape') {
        if (event.defaultPrevented) return;
        event.preventDefault();
        event.stopPropagation();
        closeViewOrientation();
        return;
      }
      if (event.key !== 'Tab') return;
      const node = dialogRef.current;
      if (node === null) return;
      const focusable = Array.from(node.querySelectorAll<HTMLElement>(FOCUSABLE))
        .filter(element => element.getClientRects().length > 0);
      if (focusable.length === 0) {
        event.preventDefault();
        node.focus();
        return;
      }
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      const active = document.activeElement;
      const inside = active !== null && node.contains(active);
      if (event.shiftKey && (!inside || active === first)) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && (!inside || active === last)) {
        event.preventDefault();
        first.focus();
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, []);

  return createPortal(
    <div
      className="sw-view-orientation__backdrop"
      onPointerDown={event => {
        if (event.target === event.currentTarget) closeViewOrientation();
      }}
    >
      <div
        ref={dialogRef}
        className="sw-view-orientation"
        role="dialog"
        aria-modal="true"
        aria-labelledby="view-orientation-title"
        tabIndex={-1}
        data-testid="view-orientation-dialog"
      >
        <header className="sw-view-orientation__head">
          <span className="sw-view-orientation__title-icon" aria-hidden="true">
            <Icon name="view" size={16} />
          </span>
          <h2 id="view-orientation-title" className="sw-view-orientation__title">
            {t('mechanical.item.view_orientation')}
          </h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('layers.close')}
            onClick={closeViewOrientation}
          />
        </header>
        <ul className="sw-view-orientation__views" aria-label={t('mechanical.item.view_orientation')}>
          {STANDARD_VIEWS.map(entry => {
            const available = standardViewAvailable(shell, entry.standardView);
            return (
              <li key={entry.id} className="sw-view-orientation__cell">
                <button
                  type="button"
                  className="sw-view-orientation__view"
                  data-view={entry.standardView}
                  disabled={!available}
                  onClick={() => { shell.runStandardView(entry.standardView); }}
                >
                  <Icon name={entry.icon as IconName} size={22} className="sw-view-orientation__glyph" />
                  <span className="sw-view-orientation__label">{t(entry.labelKey)}</span>
                </button>
              </li>
            );
          })}
        </ul>
      </div>
    </div>,
    document.body,
  );
}

/** The mechanical View Orientation dialog; mounted once by the Workspace. */
export function ViewOrientationDialog() {
  const shell = useShell();
  const open = useSyncExternalStore(
    subscribeViewOrientation,
    viewOrientationSnapshot,
    viewOrientationSnapshot,
  ).open;
  const enabled = renderedDomain(shell.status) === 'mechanical'
    && !shell.viewerMode
    && !shell.mobile
    && shell.documentVisible;
  // Leaving the mechanical desktop profile, switching to a viewer or closing
  // the document drops the open flag so the dialog never reappears stale when
  // the gate opens again.
  useEffect(() => {
    if (!enabled) closeViewOrientation();
  }, [enabled, open]);
  if (!open || !enabled) return null;
  return <ViewOrientationDialogWindow />;
}
