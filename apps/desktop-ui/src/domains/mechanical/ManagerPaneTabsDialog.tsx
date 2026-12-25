// Customize Manager Pane Tabs dialog (left Manager Pane tab shortcut menu).
//
// The reference's Manager Pane tab right-click offers "Customize..." and opens
// a small checklist titled "Customize Manager Pane Tabs". This build lists the
// four real primary managers from `manager-tabs.ts` — FeatureManager Design
// Tree, PropertyManager, ConfigurationManager and DisplayManager — and writes
// the shared visibility store the strip renders from (persistence lives in
// that store, never in this dialog). The list follows the persisted order
// snapshot, so a tab reordered by dragging in the strip or in this dialog
// appears at its new place here and in the strip. Each row is an HTML5 drag
// source and drop target: dropping on a row's upper half moves the dragged
// manager before it, dropping on its lower half moves it before the next row
// (or to the end for the last row) through the same `moveManagerTab`
// transition the strip uses. The real manager id travels in `dataTransfer`,
// and a click that trails a drag is suppressed so reordering never toggles a
// visibility checkbox. There is no DimXpertManager row and no document,
// command or IPC path.
//
// Checking a box shows that manager immediately; unchecking hides it. The last
// visible manager's checkbox is disabled because the strip must keep one real
// manager (the store refuses the same hide even if the control is forced).
// Escape, the backdrop and the close control dismiss the dialog and hand focus
// back to whatever owned it before; the opener is the tab button that was
// right-clicked.
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import type { DragEvent } from 'react';
import { createPortal } from 'react-dom';
import { useI18n } from '../../context.ts';
import { IconButton } from '../../components/primitives.tsx';
import {
  MECHANICAL_MANAGER_CUSTOMIZE_TABS_KEY,
  MECHANICAL_MANAGER_TABS,
  isPrimaryManagerTab,
} from './manager-tabs.ts';
import {
  managerTabsSnapshot,
  moveManagerTab,
  subscribeManagerTabs,
  toggleManagerTab,
} from './manager-tabs-store.ts';
import './mechanical-manager-pane-tabs.css';

export interface ManagerPaneTabsDialogProps {
  /** Close / Escape / backdrop: dismiss the dialog; visibility edits stay. */
  readonly onClose: () => void;
}

export function ManagerPaneTabsDialog({ onClose }: ManagerPaneTabsDialogProps) {
  const { t } = useI18n();
  const snapshot = useSyncExternalStore(
    subscribeManagerTabs,
    managerTabsSnapshot,
    managerTabsSnapshot,
  );
  const dialogRef = useRef<HTMLElement | null>(null);
  const previousFocus = useRef<Element | null>(null);
  const suppressClickUntil = useRef(0);
  const [draggingId, setDraggingId] = useState<string | null>(null);
  const [dropTarget, setDropTarget] = useState<{
    readonly id: string;
    readonly before: boolean;
  } | null>(null);
  const visibleCount = MECHANICAL_MANAGER_TABS.filter(tab => !snapshot.hidden.has(tab.id)).length;
  const orderedTabs = snapshot.order.flatMap(id => {
    const tab = MECHANICAL_MANAGER_TABS.find(candidate => candidate.id === id);
    return tab === undefined ? [] : [tab];
  });

  const isBeforeMidpoint = (event: DragEvent<HTMLLIElement>): boolean => {
    const rect = event.currentTarget.getBoundingClientRect();
    return event.clientY < rect.top + rect.height / 2;
  };

  // Dropping below the target row means "before the next row"; dropping below
  // the last row means "at the end".
  const dropBeforeId = (targetId: string, before: boolean): string | null => {
    if (before) return targetId;
    const index = snapshot.order.indexOf(targetId);
    return index >= 0 ? snapshot.order[index + 1] ?? null : null;
  };

  const clearDrag = () => {
    setDraggingId(null);
    setDropTarget(null);
  };

  // Move focus into the dialog once on mount; hand it back to the opener on
  // unmount when that element is still on the page.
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
      className="sw-manager-tabs__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        ref={dialogRef}
        className="sw-manager-tabs"
        role="dialog"
        aria-modal="true"
        aria-labelledby="sw-manager-tabs-title"
        tabIndex={-1}
        data-testid="manager-pane-tabs-dialog"
      >
        <header className="sw-manager-tabs__head">
          <h2 id="sw-manager-tabs-title">{t(MECHANICAL_MANAGER_CUSTOMIZE_TABS_KEY)}</h2>
          <IconButton icon="close" size="xs" label={t('layers.close')} onClick={onClose} />
        </header>
        <ul className="sw-manager-tabs__list">
          {orderedTabs.map(tab => {
            const visible = !snapshot.hidden.has(tab.id);
            // The strip always keeps one manager: the last visible checkbox is
            // disabled, matching the store's refusal to hide it.
            const lastVisible = visible && visibleCount <= 1;
            const checkboxId = `sw-manager-tab-${tab.id}`;
            const rowClass = [
              'sw-manager-tabs__row',
              draggingId === tab.id ? 'is-dragging' : '',
              dropTarget?.id === tab.id
                ? (dropTarget.before ? 'is-drop-before' : 'is-drop-after')
                : '',
            ].filter(Boolean).join(' ');
            return (
              <li
                key={tab.id}
                className={rowClass}
                data-manager-id={tab.id}
                draggable
                onClick={event => {
                  if (Date.now() < suppressClickUntil.current) {
                    event.preventDefault();
                    event.stopPropagation();
                  }
                }}
                onDragStart={event => {
                  event.dataTransfer.effectAllowed = 'move';
                  event.dataTransfer.setData('text/plain', tab.id);
                  setDraggingId(tab.id);
                  setDropTarget(null);
                  suppressClickUntil.current = Number.POSITIVE_INFINITY;
                }}
                onDragOver={event => {
                  if (draggingId === null || draggingId === tab.id) return;
                  event.preventDefault();
                  event.dataTransfer.dropEffect = 'move';
                  const before = isBeforeMidpoint(event);
                  setDropTarget(current => (
                    current !== null && current.id === tab.id && current.before === before
                      ? current
                      : { id: tab.id, before }
                  ));
                }}
                onDragLeave={event => {
                  const related = event.relatedTarget;
                  if (related instanceof Node && event.currentTarget.contains(related)) return;
                  setDropTarget(current => (
                    current !== null && current.id === tab.id ? null : current
                  ));
                }}
                onDrop={event => {
                  event.preventDefault();
                  const transferred = event.dataTransfer.getData('text/plain');
                  const sourceId = transferred !== '' ? transferred : draggingId;
                  if (
                    sourceId !== null
                    && sourceId !== tab.id
                    && isPrimaryManagerTab(sourceId)
                  ) {
                    moveManagerTab(
                      sourceId,
                      dropBeforeId(tab.id, isBeforeMidpoint(event)),
                    );
                  }
                  clearDrag();
                }}
                onDragEnd={() => {
                  suppressClickUntil.current = Date.now() + 150;
                  clearDrag();
                }}
              >
                <input
                  id={checkboxId}
                  type="checkbox"
                  checked={visible}
                  disabled={lastVisible}
                  onChange={() => { toggleManagerTab(tab.id); }}
                />
                <label className="sw-manager-tabs__label" htmlFor={checkboxId}>
                  {t(tab.labelKey)}
                </label>
              </li>
            );
          })}
        </ul>
      </section>
    </div>,
    document.body,
  );
}
