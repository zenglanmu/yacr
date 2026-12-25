// Customize Manager Pane Tabs dialog (left Manager Pane tab shortcut menu).
//
// The reference's Manager Pane tab right-click offers "Customize..." and opens
// a small checklist titled "Customize Manager Pane Tabs". This build lists the
// four real primary managers from `manager-tabs.ts` — FeatureManager Design
// Tree, PropertyManager, ConfigurationManager and DisplayManager — and writes
// the shared visibility store the strip renders from (persistence lives in
// that store, never in this dialog). The list follows the persisted order
// snapshot, so a tab reordered by dragging in the strip appears at its new
// place here; reordering itself is not offered in this dialog. There is no
// DimXpertManager row and no document, command or IPC path.
//
// Checking a box shows that manager immediately; unchecking hides it. The last
// visible manager's checkbox is disabled because the strip must keep one real
// manager (the store refuses the same hide even if the control is forced).
// Escape, the backdrop and the close control dismiss the dialog and hand focus
// back to whatever owned it before; the opener is the tab button that was
// right-clicked.
import React, { useEffect, useRef, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { useI18n } from '../../context.ts';
import { IconButton } from '../../components/primitives.tsx';
import {
  MECHANICAL_MANAGER_CUSTOMIZE_TABS_KEY,
  MECHANICAL_MANAGER_TABS,
} from './manager-tabs.ts';
import {
  managerTabsSnapshot,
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
  const visibleCount = MECHANICAL_MANAGER_TABS.filter(tab => !snapshot.hidden.has(tab.id)).length;
  const orderedTabs = snapshot.order.flatMap(id => {
    const tab = MECHANICAL_MANAGER_TABS.find(candidate => candidate.id === id);
    return tab === undefined ? [] : [tab];
  });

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
            return (
              <li key={tab.id} className="sw-manager-tabs__row" data-manager-id={tab.id}>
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
