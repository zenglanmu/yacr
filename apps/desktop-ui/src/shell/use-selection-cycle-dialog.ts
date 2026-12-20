// Window key listener for the `SELECTIONCYCLING = 2` candidate dialog.
//
// The policy lives in `selection-cycle-dialog.ts`; this hook only forwards the
// live DOM event and the two session facts (text-entry target, host popup). The
// listener runs in the capture phase so the dialog's Escape/Enter are resolved
// before the shell's global shortcuts and the command line's type-ahead; it is
// installed only while the dialog is actually open.
import { useEffect } from 'react';
import { isTextEntryTarget } from '../defaults.ts';
import { isErrorReportVisible } from '../errors/error-report.ts';
import { selectionCycleDialogKeyAction } from './selection-cycle-dialog.ts';

export interface SelectionCycleDialogKeyOptions {
  /** Whether the value-2 dialog is visible right now. */
  readonly active: boolean;
  /** Whether a host popup owns the keyboard. */
  readonly popupOpen: boolean;
  /** Whether a real session input channel can accept `cycle_selection`. */
  readonly canCycle: boolean;
  /** Send the same `cycle_selection` input `Shift+Space` sends. */
  readonly onCycle: () => void;
  /** Close the dialog locally without sending any input. */
  readonly onClose: () => void;
}

export function useSelectionCycleDialogKeys({
  active,
  popupOpen,
  canCycle,
  onCycle,
  onClose,
}: SelectionCycleDialogKeyOptions): void {
  useEffect(() => {
    if (!active) return undefined;
    const onKeyDown = (event: KeyboardEvent) => {
      const action = selectionCycleDialogKeyAction(event, {
        typing: isTextEntryTarget(event.target) || isTextEntryTarget(document.activeElement),
        popupOpen: popupOpen || isErrorReportVisible(),
        canCycle,
      });
      if (action === null) return;
      event.preventDefault();
      event.stopPropagation();
      if (action === 'close') onClose();
      else onCycle();
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [active, popupOpen, canCycle, onCycle, onClose]);
}
