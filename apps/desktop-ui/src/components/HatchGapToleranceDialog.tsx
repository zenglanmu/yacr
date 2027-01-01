// The chrome-local Gap Tolerance dialog.
//
// The Hatch Creation contextual tab's Options > Gap Tolerance row and the
// Hatch Editor tab's Options > Gap Tolerance row carry the chrome-local action
// token `HATCH_GAP_TOLERANCE_ACTION`; the shell routes it to
// `openHatchGapTolerance`. The dialog is a small single-field surface over the
// shared `HatchGapToleranceField`:
//
//   * the field reads the host's `cad_status.systemVariables[]` HPGAPTOL row
//     and writes `SETVAR HPGAPTOL <value>` on the one command funnel, so the
//     dialog itself has no IPC, no local mirror and no default value;
//   * Enter/Apply sends the write and closes the dialog (a refused write stays
//     visible in the existing error banner/history; the host status echo is the
//     only shown value); Escape first cancels a typed draft in the field and
//     otherwise closes the dialog;
//   * opening the dialog never sends a command, so a row click on a host that
//     does not report HPGAPTOL opens the dialog with a disabled field and its
//     honest sentence instead of inventing a value.
import React, { useEffect, useRef } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import { Button, IconButton } from './primitives.tsx';
import { useI18n } from '../context.ts';
import { HatchGapToleranceField } from './HatchGapToleranceField.tsx';
import { HATCH_GAP_LABEL_KEY } from '../cad/hatch-gap-tolerance.ts';

// --- the chrome-local open state -------------------------------------------
//
// A plain module store (no React), exactly like the Hatch pattern palette: the
// ribbon row only names the action token, the host renders the dialog while
// the store says it is open, and a repeat open never stacks a second dialog.

let gapDialogOpen = false;
let gapDialogListeners: readonly (() => void)[] = [];

function emitGapDialogChange(): void {
  for (const listener of [...gapDialogListeners]) listener();
}

/** Open the dialog (a repeat open is a no-op, never a second dialog). */
export function openHatchGapTolerance(): void {
  if (gapDialogOpen) return;
  gapDialogOpen = true;
  emitGapDialogChange();
}

/** Close the dialog (Enter after a queued write, Escape, the backdrop and Close). */
export function closeHatchGapTolerance(): void {
  if (!gapDialogOpen) return;
  gapDialogOpen = false;
  emitGapDialogChange();
}

/** Whether the dialog is open (the store's snapshot). */
export function hatchGapToleranceOpen(): boolean {
  return gapDialogOpen;
}

function subscribeGapDialog(listener: () => void): () => void {
  gapDialogListeners = [...gapDialogListeners, listener];
  return () => {
    gapDialogListeners = gapDialogListeners.filter(entry => entry !== listener);
  };
}

/** The dialog's mount point; rendered once by the ribbon chrome. */
export function HatchGapToleranceHost(): React.ReactElement | null {
  const isOpen = React.useSyncExternalStore(
    subscribeGapDialog,
    hatchGapToleranceOpen,
    hatchGapToleranceOpen,
  );
  return isOpen ? <HatchGapToleranceDialog onClose={closeHatchGapTolerance} /> : null;
}

// --- the dialog -------------------------------------------------------------

export interface HatchGapToleranceDialogProps {
  readonly onClose: () => void;
}

const FOCUSABLE = [
  'button:not([disabled])',
  '[href]',
  'input:not([disabled])',
  'select:not([disabled])',
  'textarea:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

/** Keep Tab inside the modal card; Shift+Tab from the first control wraps. */
function trapTabKey(event: KeyboardEvent, node: HTMLElement | null): void {
  if (node === null) return;
  const focusable = Array.from(node.querySelectorAll<HTMLElement>(FOCUSABLE))
    .filter(element => element.getClientRects().length > 0);
  const first = focusable[0];
  if (first === undefined) {
    event.preventDefault();
    event.stopPropagation();
    node.focus();
    return;
  }
  const last = focusable[focusable.length - 1] ?? first;
  const active = document.activeElement;
  const inside = active !== null && active !== node && node.contains(active);
  if (event.shiftKey && (!inside || active === first)) {
    event.preventDefault();
    event.stopPropagation();
    last.focus({ preventScroll: true });
  } else if (!event.shiftKey && (!inside || active === last)) {
    event.preventDefault();
    event.stopPropagation();
    first.focus({ preventScroll: true });
  }
}

export function HatchGapToleranceDialog({ onClose }: HatchGapToleranceDialogProps) {
  const { t } = useI18n();
  const dialogRef = useRef<HTMLElement | null>(null);

  // Closing returns focus to the opener when it is still connected.
  useEffect(() => {
    const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    return () => {
      if (previous === null || !document.contains(previous)) return;
      try {
        previous.focus({ preventScroll: true });
      } catch {
        // The opener may have unmounted with its owner.
      }
    };
  }, []);

  useEffect(() => {
    const node = dialogRef.current;
    if (node === null) return;
    if (!node.contains(document.activeElement)) node.focus({ preventScroll: true });
  }, []);

  useEffect(() => {
    // Tab is trapped in the capture phase so focus never leaves the modal.
    const onKeyDownCapture = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      if (event.key === 'Tab') trapTabKey(event, dialogRef.current);
    };
    // Escape runs in the bubble phase, after the field's own key handler: a
    // typed draft is cancelled by the field (which stops propagation) and a
    // second Escape, or Escape anywhere else in the dialog, closes it.
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      if (event.key !== 'Escape') return;
      event.preventDefault();
      event.stopPropagation();
      onClose();
    };
    window.addEventListener('keydown', onKeyDownCapture, true);
    window.addEventListener('keydown', onKeyDown);
    return () => {
      window.removeEventListener('keydown', onKeyDownCapture, true);
      window.removeEventListener('keydown', onKeyDown);
    };
  }, [onClose]);

  return createPortal(
    <div
      className="hatch-gap-dialog__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        ref={dialogRef}
        className="hatch-gap-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="hatch-gap-heading"
        tabIndex={-1}
      >
        <header className="hatch-gap-dialog__head">
          <h2 id="hatch-gap-heading">
            <Icon name="offset" size={15} />
            {t(HATCH_GAP_LABEL_KEY)}
          </h2>
          <IconButton
            icon="close"
            size="xs"
            label={t('dialog.options.close')}
            title={t('dialog.options.close')}
            onClick={onClose}
          />
        </header>
        <div className="hatch-gap-dialog__body">
          <HatchGapToleranceField autoFocus onApplied={onClose} />
        </div>
        <footer className="hatch-gap-dialog__footer">
          <span className="hatch-gap-dialog__spacer" />
          <Button type="button" size="xs" onClick={onClose}>{t('dialog.options.close')}</Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
