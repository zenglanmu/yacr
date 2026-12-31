// The one modal shell the Tool Palettes' three dialogs share.
//
// Each dialog is a small form over a chrome float that stays open behind it, so
// the shell owns the parts that must be identical in all three: the backdrop, the
// title bar, the keyboard contract and the footer strip.
//
// Keyboard: `useConfirmDialogFocus` traps Tab, focuses the initial control and
// restores the opener on unmount. Its Escape path is **not** what closes these
// dialogs, though: the palette behind them is a non-modal float whose own Escape
// listener sits on the window in the bubble phase, and it was installed first, so
// an Escape meant for the dialog would close the whole palette. The capture-phase
// listener below settles that — it consumes the press before any bubble listener
// sees it (the trap's own Escape then stands down on `defaultPrevented`), which is
// what keeps "Escape cancels the draft" from becoming "Escape loses the palette".
import React, { useEffect, useRef } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../icons.tsx';
import type { IconName } from '../icons.tsx';
import { IconButton } from './primitives.tsx';
import { useI18n } from '../context.ts';
import { useConfirmDialogFocus } from './confirm-focus.ts';
import './tool-palettes-dialogs.css';

export interface ToolPalettesDialogShellProps {
  readonly title: string;
  readonly icon: IconName;
  readonly testId: string;
  /** The control that takes the keyboard on open (`OK`, `Close` or the first field). */
  readonly initialFocus: React.RefObject<HTMLButtonElement | null>;
  readonly onClose: () => void;
  readonly children: React.ReactNode;
  readonly footer: React.ReactNode;
}

export function ToolPalettesDialogShell({
  title,
  icon,
  testId,
  initialFocus,
  onClose,
  children,
  footer,
}: ToolPalettesDialogShellProps) {
  const { t } = useI18n();
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const headingId = `${testId}-heading`;
  useConfirmDialogFocus({ dialog: dialogRef, initial: initialFocus }, onClose);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      // An IME composition owns its keys (Escape included).
      if (event.isComposing || event.keyCode === 229) return;
      if (event.key !== 'Escape') return;
      event.preventDefault();
      event.stopPropagation();
      onClose();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [onClose]);

  return createPortal(
    <div
      className="tool-palettes-dialog__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <div
        ref={dialogRef}
        className="tool-palettes-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby={headingId}
        data-testid={testId}
        tabIndex={-1}
      >
        <header className="tool-palettes-dialog__head">
          <h2 id={headingId} title={title}>
            <Icon name={icon} size={14} />
            <span className="tool-palettes-dialog__title">{title}</span>
          </h2>
          <IconButton icon="close" size="xs" label={t('toolpalettes.close')} onClick={onClose} />
        </header>
        <div className="tool-palettes-dialog__body">{children}</div>
        <footer className="tool-palettes-dialog__foot">{footer}</footer>
      </div>
    </div>,
    document.body,
  );
}
