// Customize CommandManager dialog (mechanical CommandManager tab shortcut menu).
//
// The band offers "Customize CommandManager..." in its tab context menu. The
// dialog is the full-size editor for the **same session presentation state** the
// shortcut menu already edits through `ribbon-display-store`:
//
//   * one checkbox per real tab (hidden tabs included) with the same
//     last-visible guard as the Tabs list;
//   * Move Up / Move Down per tab, disabled at the two ends and writing the
//     complete real id order through `moveRibbonTabOrder` + `setTabOrder`;
//   * "Use Large Buttons with Text" (`toggleLargeButtons`);
//   * "Enable CommandManager" (`setCommandManagerEnabled`) — hiding the band
//     keeps this dialog open so the box can be checked again;
//   * "Reset Tab Layout to Default" (`resetRibbonDisplayState`), enabled only
//     while one of the four session choices differs from its default;
//   * a "Context Toolbar" section with the reference's one real option,
//     "Show context toolbar on selection" (`context-toolbar-store`), which
//     hides both mechanical context toolbars while keeping breadcrumbs,
//     tree selection, right-click menu and More menu.
//
// Every edit takes effect immediately. Nothing here is a document property, a
// CAD command, IPC or stored value, and the dialog lists only the real tabs it
// is handed. It is portalled to `document.body` so it sits above the band and
// docked palettes; Escape, the backdrop and the close button dismiss it.
import React, { useEffect, useMemo, useRef, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { useI18n } from '../../context.ts';
import { Button, IconButton } from '../../components/primitives.tsx';
import { tabLabel } from '../../ribbon/ribbon-model.ts';
import type { RibbonTab } from '../../ribbon/ribbon-model.ts';
import {
  resetRibbonDisplayState,
  ribbonDisplaySnapshot,
  setCommandManagerEnabled,
  setHiddenIds,
  setTabOrder,
  subscribeRibbonDisplay,
  toggleLargeButtons,
} from './ribbon-display-store.ts';
import { moveRibbonTabOrder, orderedRibbonTabs } from './ribbon-tab-order.ts';
import { ribbonResetItem } from './ribbon-tab-reset.ts';
import { RIBBON_CUSTOMIZE_KEY } from './ribbon-tab-customize.ts';
import {
  RIBBON_ENABLE_COMMANDMANAGER_KEY,
  RIBBON_LARGE_BUTTONS_KEY,
  ribbonTabVisibilityItems,
  toggleRibbonTabVisibility,
} from './ribbon-tab-visibility.ts';
import {
  contextToolbarSnapshot,
  setShowOnSelection,
  subscribeContextToolbar,
} from '../mechanical/context-toolbar-store.ts';
import './commandmanager-customize.css';

export interface CommandManagerCustomizeDialogProps {
  /** The mechanical CommandManager's real tabs (registration order). */
  readonly tabs: readonly RibbonTab[];
  /** Close / Escape / backdrop: dismiss the dialog without undoing edits. */
  readonly onClose: () => void;
}

export function CommandManagerCustomizeDialog({ tabs, onClose }: CommandManagerCustomizeDialogProps) {
  const { t } = useI18n();
  const snapshot = useSyncExternalStore(subscribeRibbonDisplay, ribbonDisplaySnapshot, ribbonDisplaySnapshot);
  const contextToolbar = useSyncExternalStore(
    subscribeContextToolbar,
    contextToolbarSnapshot,
    contextToolbarSnapshot,
  );
  const dialogRef = useRef<HTMLElement | null>(null);
  const previousFocus = useRef<Element | null>(null);
  // The dialog walks the real tabs in the session's saved order, exactly like
  // the band and the shortcut menu.
  const realTabs = useMemo(() => orderedRibbonTabs(tabs, snapshot.order), [tabs, snapshot.order]);
  const visibilityRows = useMemo(
    () => ribbonTabVisibilityItems(realTabs, snapshot.hiddenIds),
    [realTabs, snapshot.hiddenIds],
  );
  const resetRow = ribbonResetItem(snapshot);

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
      className="cm-customize__backdrop"
      onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}
    >
      <section
        ref={dialogRef}
        className="cm-customize"
        role="dialog"
        aria-modal="true"
        aria-labelledby="cm-customize-title"
        tabIndex={-1}
        data-testid="commandmanager-customize-dialog"
      >
        <header className="cm-customize__head">
          <h2 id="cm-customize-title">{t(RIBBON_CUSTOMIZE_KEY)}</h2>
          <IconButton icon="close" size="xs" label={t('layers.close')} onClick={onClose} />
        </header>
        <div className="cm-customize__body">
          <section className="cm-customize__section" aria-labelledby="cm-customize-tabs-title">
            <h3 id="cm-customize-tabs-title">{t('ribbon.tabs_label')}</h3>
            <ul className="cm-customize__list">
              {realTabs.map((tab, index) => {
                const row = visibilityRows[index];
                const label = tabLabel(t, tab);
                const checkboxId = `cm-customize-tab-${tab.id}`;
                return (
                  <li key={tab.id} className="cm-customize__row" data-tab-id={tab.id}>
                    <input
                      id={checkboxId}
                      type="checkbox"
                      checked={row.checked}
                      disabled={!row.enabled}
                      title={row.pendingKey ? t(row.pendingKey) : undefined}
                      onChange={() => {
                        const next = toggleRibbonTabVisibility(realTabs, snapshot.hiddenIds, tab.id);
                        if (next !== null) setHiddenIds(next);
                      }}
                    />
                    <label className="cm-customize__row-label" htmlFor={checkboxId}>{label}</label>
                    <button
                      type="button"
                      className="cm-customize__move"
                      disabled={index === 0}
                      aria-label={`${t('layers.columns.move_up')} ${label}`}
                      onClick={() => {
                        const next = moveRibbonTabOrder(realTabs, snapshot.order, tab.id, 'left');
                        if (next !== null) setTabOrder(next);
                      }}
                    >
                      {t('layers.columns.move_up')}
                    </button>
                    <button
                      type="button"
                      className="cm-customize__move"
                      disabled={index === realTabs.length - 1}
                      aria-label={`${t('layers.columns.move_down')} ${label}`}
                      onClick={() => {
                        const next = moveRibbonTabOrder(realTabs, snapshot.order, tab.id, 'right');
                        if (next !== null) setTabOrder(next);
                      }}
                    >
                      {t('layers.columns.move_down')}
                    </button>
                  </li>
                );
              })}
            </ul>
          </section>
          <section className="cm-customize__section" aria-labelledby="cm-customize-options-title">
            <h3 id="cm-customize-options-title">{t('ribbon.panel_settings')}</h3>
            <label className="cm-customize__check">
              <input
                type="checkbox"
                checked={snapshot.largeButtonsWithText}
                onChange={() => toggleLargeButtons()}
              />
              <span>{t(RIBBON_LARGE_BUTTONS_KEY)}</span>
            </label>
            <label className="cm-customize__check">
              <input
                type="checkbox"
                checked={snapshot.enabled}
                onChange={event => setCommandManagerEnabled(event.target.checked)}
              />
              <span>{t(RIBBON_ENABLE_COMMANDMANAGER_KEY)}</span>
            </label>
          </section>
          <section className="cm-customize__section" aria-labelledby="cm-customize-context-toolbar-title">
            <h3 id="cm-customize-context-toolbar-title">{t('mechanical.context_toolbar.section')}</h3>
            <label className="cm-customize__check">
              <input
                type="checkbox"
                checked={contextToolbar.showOnSelection}
                onChange={event => setShowOnSelection(event.target.checked)}
              />
              <span>{t('mechanical.context_toolbar.show_on_selection')}</span>
            </label>
          </section>
        </div>
        <footer className="cm-customize__footer">
          <Button
            variant="ghost"
            size="xs"
            disabled={!resetRow.enabled}
            onClick={() => resetRibbonDisplayState()}
          >
            {t(resetRow.key)}
          </Button>
          <span className="cm-customize__spacer" />
          <Button variant="ghost" size="xs" onClick={onClose}>{t('layers.close')}</Button>
        </footer>
      </section>
    </div>,
    document.body,
  );
}
