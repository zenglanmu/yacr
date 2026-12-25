// Customize Task Pane Tabs dialog.
//
// The Task Pane's tab/title shortcut menu offers one "Customize…" row, which
// opens this modal. It lists all eight real entries (seven content entries and
// the options action, hidden ones included) with a checkbox each: checked means
// the entry is shown in the rail. Every change applies immediately through the
// session tab-visibility store and the rail updates on the next publication;
// the last visible entry's checkbox is disabled because the store refuses to
// hide it, so the rail can never become empty.
//
// Nothing here is a document property, a CAD command, IPC or stored value. The
// dialog is portalled to `document.body` so it sits above the dock and palettes;
// Escape, the backdrop and the close button dismiss it, and focus returns to
// the element that opened it when it unmounts.
import { useEffect, useRef, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { useI18n } from '../../context.ts';
import { IconButton } from '../../components/primitives.tsx';
import { MECHANICAL_TASKPANE_ENTRIES } from './taskpane.ts';
import {
  setTaskPaneTabVisible,
  subscribeTaskPaneTabs,
  taskPaneTabsSnapshot,
} from './taskpane-tabs-store.ts';
import './mechanical-taskpane-customize.css';

export interface TaskPaneTabsDialogProps {
  /** Close / Escape / backdrop: dismiss the dialog without persisting edits. */
  readonly onClose: () => void;
}

export function TaskPaneTabsDialog({ onClose }: TaskPaneTabsDialogProps) {
  const { t } = useI18n();
  const snapshot = useSyncExternalStore(
    subscribeTaskPaneTabs,
    taskPaneTabsSnapshot,
    taskPaneTabsSnapshot,
  );
  const dialogRef = useRef<HTMLDivElement | null>(null);
  const previousFocus = useRef<Element | null>(null);
  const visibleCount = MECHANICAL_TASKPANE_ENTRIES.filter(
    entry => !snapshot.hiddenIds.has(entry.id),
  ).length;

  // Move focus into the dialog once on mount; hand it back to whatever owned
  // it before on unmount when that element is still on the page.
  useEffect(() => {
    previousFocus.current = document.activeElement;
    dialogRef.current?.focus?.({ preventScroll: true });
    return () => {
      const previous = previousFocus.current;
      if (previous instanceof HTMLElement && previous.isConnected) previous.focus({ preventScroll: true });
    };
  }, []);

  // Escape closes the dialog and owns the key while it is open, so the shell
  // does not also cancel a tool behind it.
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
      className="sw-taskpane-customize__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <div
        ref={dialogRef}
        className="sw-taskpane-customize"
        role="dialog"
        aria-modal="true"
        aria-labelledby="taskpane-customize-title"
        tabIndex={-1}
        data-testid="taskpane-tabs-dialog"
      >
        <header className="sw-taskpane-customize__head">
          <h2 id="taskpane-customize-title">{t('mechanical.taskpane.customize_tabs')}</h2>
          <IconButton icon="close" size="xs" label={t('layers.close')} onClick={onClose} />
        </header>
        <ul className="sw-taskpane-customize__list">
          {MECHANICAL_TASKPANE_ENTRIES.map(entry => {
            const checked = !snapshot.hiddenIds.has(entry.id);
            const disabled = checked && visibleCount <= 1;
            const checkboxId = `taskpane-tab-${entry.id}`;
            return (
              <li key={entry.id} className="sw-taskpane-customize__row" data-entry-id={entry.id}>
                <label className="sw-taskpane-customize__check" htmlFor={checkboxId}>
                  <input
                    id={checkboxId}
                    type="checkbox"
                    checked={checked}
                    disabled={disabled}
                    onChange={event => {
                      setTaskPaneTabVisible(entry.id, event.target.checked);
                    }}
                  />
                  <span>{t(entry.labelKey)}</span>
                </label>
              </li>
            );
          })}
        </ul>
      </div>
    </div>,
    document.body,
  );
}
