// Customize Task Pane Tabs dialog.
//
// The Task Pane's tab/title shortcut menu offers one "Customize…" row, which
// opens this modal. It lists all eight real entries (seven content entries and
// the options action, hidden ones included) in the persisted tab order, with a
// checkbox each: checked means the entry is shown in the rail. Every change
// applies immediately through the session tab store and the rail updates on the
// next publication; the last visible entry's checkbox is disabled because the
// store refuses to hide it, so the rail can never become empty.
//
// Each row is also an HTML5 drag source and drop target: dragging a row writes
// its real entry id to `dataTransfer` and dropping on another row moves the
// dragged entry before or after that row through `moveTaskPaneTab`. The
// checkbox and label keep their normal click/keyboard behaviour; a click that
// trails a drag is suppressed so reordering never toggles visibility.
//
// Nothing here is a document property, a CAD command, IPC or stored value. The
// dialog is portalled to `document.body` so it sits above the dock and palettes;
// Escape, the backdrop and the close button dismiss it, and focus returns to
// the element that opened it when it unmounts.
import { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import type { DragEvent } from 'react';
import { createPortal } from 'react-dom';
import { useI18n } from '../../context.ts';
import { IconButton } from '../../components/primitives.tsx';
import { MECHANICAL_TASKPANE_ENTRIES, taskPaneEntry } from './taskpane.ts';
import type { TaskPaneEntryId } from './taskpane.ts';
import {
  moveTaskPaneTab,
  setTaskPaneTabVisible,
  subscribeTaskPaneTabs,
  taskPaneTabsSnapshot,
} from './taskpane-tabs-store.ts';
import './mechanical-taskpane-customize.css';

export interface TaskPaneTabsDialogProps {
  /** Close / Escape / backdrop: dismiss the dialog without persisting edits. */
  readonly onClose: () => void;
}

function isTaskPaneEntryId(value: string): value is TaskPaneEntryId {
  return MECHANICAL_TASKPANE_ENTRIES.some(entry => entry.id === value);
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
  const suppressClickUntil = useRef(0);
  const [draggingId, setDraggingId] = useState<TaskPaneEntryId | null>(null);
  const [dropTarget, setDropTarget] = useState<{
    readonly id: TaskPaneEntryId;
    readonly before: boolean;
  } | null>(null);
  const visibleCount = MECHANICAL_TASKPANE_ENTRIES.filter(
    entry => !snapshot.hiddenIds.has(entry.id),
  ).length;
  const orderedEntries = snapshot.orderIds.map(id => taskPaneEntry(id));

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

  const isBeforeMidpoint = (event: DragEvent<HTMLLIElement>): boolean => {
    const rect = event.currentTarget.getBoundingClientRect();
    return event.clientY < rect.top + rect.height / 2;
  };

  // Dropping below the target row means "before the next row"; dropping below
  // the last row means "at the end".
  const dropBeforeId = (targetId: TaskPaneEntryId, before: boolean): TaskPaneEntryId | null => {
    if (before) return targetId;
    const index = snapshot.orderIds.indexOf(targetId);
    return index >= 0 ? snapshot.orderIds[index + 1] ?? null : null;
  };

  const clearDrag = () => {
    setDraggingId(null);
    setDropTarget(null);
  };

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
          {orderedEntries.map(entry => {
            const checked = !snapshot.hiddenIds.has(entry.id);
            const disabled = checked && visibleCount <= 1;
            const checkboxId = `taskpane-tab-${entry.id}`;
            const rowClass = [
              'sw-taskpane-customize__row',
              draggingId === entry.id ? 'is-dragging' : '',
              dropTarget?.id === entry.id
                ? (dropTarget.before ? 'is-drop-before' : 'is-drop-after')
                : '',
            ].filter(Boolean).join(' ');
            return (
              <li
                key={entry.id}
                className={rowClass}
                data-entry-id={entry.id}
                draggable
                onClick={event => {
                  if (Date.now() < suppressClickUntil.current) {
                    event.preventDefault();
                    event.stopPropagation();
                  }
                }}
                onDragStart={event => {
                  event.dataTransfer.effectAllowed = 'move';
                  event.dataTransfer.setData('text/plain', entry.id);
                  setDraggingId(entry.id);
                  setDropTarget(null);
                  suppressClickUntil.current = Number.POSITIVE_INFINITY;
                }}
                onDragOver={event => {
                  if (draggingId === null || draggingId === entry.id) return;
                  event.preventDefault();
                  event.dataTransfer.dropEffect = 'move';
                  const before = isBeforeMidpoint(event);
                  setDropTarget(current => (
                    current !== null && current.id === entry.id && current.before === before
                      ? current
                      : { id: entry.id, before }
                  ));
                }}
                onDragLeave={event => {
                  const related = event.relatedTarget;
                  if (related instanceof Node && event.currentTarget.contains(related)) return;
                  setDropTarget(current => (
                    current !== null && current.id === entry.id ? null : current
                  ));
                }}
                onDrop={event => {
                  event.preventDefault();
                  const transferred = event.dataTransfer.getData('text/plain');
                  const sourceId = transferred !== '' ? transferred : draggingId;
                  if (
                    sourceId !== null
                    && sourceId !== entry.id
                    && isTaskPaneEntryId(sourceId)
                  ) {
                    moveTaskPaneTab(
                      sourceId,
                      dropBeforeId(entry.id, isBeforeMidpoint(event)),
                    );
                  }
                  clearDrag();
                }}
                onDragEnd={() => {
                  suppressClickUntil.current = Date.now() + 150;
                  clearDrag();
                }}
              >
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
