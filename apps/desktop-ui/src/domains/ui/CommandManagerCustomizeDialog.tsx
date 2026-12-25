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
//   * a "Toolbars" tab with the reference's "Context Toolbar" options: "Show
//     context toolbar on selection" (`context-toolbar-store`), which hides both
//     mechanical context toolbars while keeping breadcrumbs, tree selection,
//     right-click menu and More menu, "Show quick configurations", which hides
//     only the selection toolbar's real Quick Configurations control, "Show
//     quick mates", which hides only the selection toolbar's real Quick Mates
//     control, "Show flip alignment and lock rotation after quick mates", which
//     hides only the Quick Mates follow-up buttons, and "Show in shortcut
//     menu", which shows or hides the same
//     selection toolbar at the top of the CAD shortcut menu; plus
//     the Quick Access Toolbar checkbox (`draw.kind.toolbar`) that reads
//     `shell.toolbarVisible` and dispatches the existing `TOOLBAR` /
//     `-TOOLBAR HIDE` command pair, exactly like the QAT customize menu. The
//     Quick Access Tools placement is the official two-option radio group
//     (`Show in the Menu Bar` / `Show in the CommandManager`) over the shared
//     `qat-location-store`, which moves the same QAT strip between the title
//     row and the left side of the mechanical CommandManager. The page also
//     offers the partial official "Reset to Defaults": it restores
//     all five Context Toolbar preferences (`resetContextToolbar`) and, only while
//     the Quick Access Toolbar is hidden, dispatches the same `TOOLBAR`
//     command the checkbox uses; the QAT placement returns to its default
//     (`menuBar`). It never fabricates resets for unsupported options. The
//     CommandManager lock is its own real checkbox over `ribbon-float-store`;
//     it is not reset here.
//
// A second "Commands" tab is a browser over the same real tabs the dialog
// receives: `ribbon-command-browser.ts` collects only rows with a real
// `command`/`action` dispatch token (pending rows never appear) and searches
// them. Run dispatches through the shared shell — `canCommand` gates commands,
// `runAction` runs chrome-local actions — and closes the dialog so the effect is
// visible. No command is invented and no IPC, storage or document state is
// added. All edits take effect immediately.
//
// The dialog is portalled to `document.body` so it sits above the band and
// docked palettes; Escape, the backdrop and the close button dismiss it.
import React, { useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { useI18n, useShell } from '../../context.ts';
import { Button, IconButton } from '../../components/primitives.tsx';
import { Icon } from '../../icons.tsx';
import { itemLabel, tabLabel } from '../../ribbon/ribbon-model.ts';
import type { RibbonTab } from '../../ribbon/ribbon-model.ts';
import { COMMAND_CATALOG } from '../../commands/catalog.ts';
import {
  CUSTOM_TAB_DEFAULT_NAME_KEY,
  CUSTOM_TAB_DRAG_MIME,
  CUSTOM_TABS_MAX_COUNT,
  addCommandToCustomTab,
  createCustomTab,
  customTabCatalogEntry,
  customTabNameErrorKey,
  deleteCustomTab,
  renameCustomTab,
} from './custom-tabs.ts';
import type { CustomTab } from './custom-tabs.ts';
import {
  customTabsSnapshot,
  resetCustomTabs,
  setCustomTabs,
  subscribeCustomTabs,
} from './custom-tabs-store.ts';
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
  filterRibbonCommandEntries,
  ribbonCommandEntries,
  ribbonCommandEntryEnabled,
} from './ribbon-command-browser.ts';
import type { RibbonCommandBrowserEntry } from './ribbon-command-browser.ts';
import {
  contextToolbarSnapshot,
  resetContextToolbar,
  setShowFlipAlignmentLockRotation,
  setShowOnSelection,
  setShowInShortcutMenu,
  setShowQuickConfigurations,
  setShowQuickMates,
  subscribeContextToolbar,
} from '../mechanical/context-toolbar-store.ts';
import {
  ribbonFloatSnapshot,
  setRibbonFloatLock,
  subscribeRibbonFloat,
} from './ribbon-float-store.ts';
import {
  qatLocationSnapshot,
  setQatLocation,
  subscribeQatLocation,
} from './qat-location-store.ts';
import './commandmanager-customize.css';

const CUSTOMIZE_TABS = [
  { id: 'commandmanager', labelKey: 'ribbon.customize_commandmanager_tab' },
  { id: 'commands', labelKey: 'ribbon.customize_commands_tab' },
  { id: 'toolbars', labelKey: 'ribbon.customize_toolbars_tab' },
] as const;

type CustomizeTabId = typeof CUSTOMIZE_TABS[number]['id'];

/** The existing command token that shows a hidden Quick Access Toolbar. */
const QAT_SHOW_COMMAND = 'TOOLBAR';

export interface CommandManagerCustomizeDialogProps {
  /** The mechanical CommandManager's real tabs (registration order). */
  readonly tabs: readonly RibbonTab[];
  /** Close / Escape / backdrop: dismiss the dialog without undoing edits. */
  readonly onClose: () => void;
}

export function CommandManagerCustomizeDialog({ tabs, onClose }: CommandManagerCustomizeDialogProps) {
  const { t } = useI18n();
  const shell = useShell();
  const [activeTab, setActiveTab] = useState<CustomizeTabId>('commandmanager');
  const [query, setQuery] = useState('');
  const [targetTabId, setTargetTabId] = useState('');
  const [renameDrafts, setRenameDrafts] = useState<Record<string, string>>({});
  const [renameErrors, setRenameErrors] = useState<Record<string, string>>({});
  const snapshot = useSyncExternalStore(subscribeRibbonDisplay, ribbonDisplaySnapshot, ribbonDisplaySnapshot);
  const contextToolbar = useSyncExternalStore(
    subscribeContextToolbar,
    contextToolbarSnapshot,
    contextToolbarSnapshot,
  );
  const ribbonFloat = useSyncExternalStore(
    subscribeRibbonFloat,
    ribbonFloatSnapshot,
    ribbonFloatSnapshot,
  );
  const qatLocation = useSyncExternalStore(
    subscribeQatLocation,
    qatLocationSnapshot,
    qatLocationSnapshot,
  );
  const customTabs = useSyncExternalStore(
    subscribeCustomTabs,
    customTabsSnapshot,
    customTabsSnapshot,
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
  const resetRow = ribbonResetItem(snapshot, customTabs.tabs.length > 0);
  // The Commands page is built from the same tabs the dialog was handed.
  const commandEntries = useMemo(() => ribbonCommandEntries(tabs), [tabs]);
  const visibleCommands = useMemo(
    () => filterRibbonCommandEntries(commandEntries, query, t),
    [commandEntries, query, t],
  );
  // The target tab of the Commands page's Add buttons defaults to the first
  // custom tab; a deleted selection falls back to the current first tab.
  const activeTargetTabId = customTabs.tabs.some(tab => tab.id === targetTabId)
    ? targetTabId
    : customTabs.tabs[0]?.id ?? '';
  const activeTargetTab = customTabs.tabs.find(tab => tab.id === activeTargetTabId) ?? null;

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

  function runEntry(entry: RibbonCommandBrowserEntry): void {
    if (!ribbonCommandEntryEnabled(entry, shell.canCommand)) return;
    if (entry.kind === 'command') shell.runCommand(entry.command);
    else shell.runAction(entry.action);
    onClose();
  }

  // Custom tabs: create with the catalog default name, rename through the
  // shared validator, delete and drop stale layout references, and add catalog
  // commands either by drag or by the keyboard-accessible target picker.
  function createCustomTabFromDialog(): void {
    const next = createCustomTab(customTabs, t(CUSTOM_TAB_DEFAULT_NAME_KEY));
    if (next !== null) setCustomTabs(next);
  }

  function beginRename(tab: CustomTab, value: string): void {
    setRenameDrafts(drafts => ({ ...drafts, [tab.id]: value }));
    setRenameErrors(errors => {
      if (!(tab.id in errors)) return errors;
      const remaining = { ...errors };
      delete remaining[tab.id];
      return remaining;
    });
  }

  function renameCustomTabFromDialog(tab: CustomTab): void {
    const draft = renameDrafts[tab.id] ?? tab.name;
    const errorKey = customTabNameErrorKey(draft);
    if (errorKey !== null) {
      setRenameErrors(errors => ({ ...errors, [tab.id]: errorKey }));
      return;
    }
    const next = renameCustomTab(customTabs, tab.id, draft);
    if (next === null) return;
    setCustomTabs(next);
    setRenameErrors(errors => {
      if (!(tab.id in errors)) return errors;
      const remaining = { ...errors };
      delete remaining[tab.id];
      return remaining;
    });
    setRenameDrafts(drafts => {
      if (!(tab.id in drafts)) return drafts;
      const remaining = { ...drafts };
      delete remaining[tab.id];
      return remaining;
    });
  }

  function deleteCustomTabFromDialog(tabId: string): void {
    const next = deleteCustomTab(customTabs, tabId);
    if (next === null) return;
    setCustomTabs(next);
    setRenameDrafts(drafts => {
      if (!(tabId in drafts)) return drafts;
      const remaining = { ...drafts };
      delete remaining[tabId];
      return remaining;
    });
    setRenameErrors(errors => {
      if (!(tabId in errors)) return errors;
      const remaining = { ...errors };
      delete remaining[tabId];
      return remaining;
    });
    // Drop layout references to the removed id so a later custom-<n> reuse
    // cannot inherit a stale hidden or reordered entry.
    if (snapshot.hiddenIds.has(tabId)) {
      const hidden = new Set(snapshot.hiddenIds);
      hidden.delete(tabId);
      setHiddenIds(hidden);
    }
    if (snapshot.order.includes(tabId)) {
      setTabOrder(snapshot.order.filter(entry => entry !== tabId));
    }
  }

  function addCommandTokenToTab(token: string, tabId: string): void {
    if (customTabCatalogEntry(token, COMMAND_CATALOG) === null) return;
    const next = addCommandToCustomTab(customTabs, tabId, token);
    if (next !== null) setCustomTabs(next);
  }

  function addBrowserEntryToTargetTab(entry: RibbonCommandBrowserEntry): void {
    if (entry.kind !== 'command' || activeTargetTabId === '') return;
    addCommandTokenToTab(entry.command, activeTargetTabId);
  }

  function startCommandDrag(
    event: React.DragEvent<HTMLLIElement>,
    entry: RibbonCommandBrowserEntry,
    addable: boolean,
  ): void {
    if (!addable) {
      event.preventDefault();
      return;
    }
    const token = entry.kind === 'command' ? entry.command : entry.action;
    event.dataTransfer.setData(CUSTOM_TAB_DRAG_MIME, token);
    event.dataTransfer.effectAllowed = 'copy';
  }

  function dragOverCustomTab(event: React.DragEvent<HTMLLIElement>): void {
    event.preventDefault();
    event.dataTransfer.dropEffect = 'copy';
  }

  function dropCommandOnCustomTab(event: React.DragEvent<HTMLLIElement>, tabId: string): void {
    event.preventDefault();
    addCommandTokenToTab(event.dataTransfer.getData(CUSTOM_TAB_DRAG_MIME), tabId);
  }

  // The Toolbars page owns the real settings; resetting them is the partial
  // official "Reset to Defaults". All Context Toolbar preferences always
  // return to their defaults (`true`); the Quick Access Toolbar is shown
  // through the same real `TOOLBAR` command the checkbox and QAT menu
  // dispatch, and only when it is actually hidden; the Quick Access Tools
  // placement returns to the title/menu row default.
  const toolbarsAtDefaults = contextToolbar.showOnSelection
    && contextToolbar.showQuickConfigurations
    && contextToolbar.showQuickMates
    && contextToolbar.showFlipAlignmentLockRotation
    && contextToolbar.showInShortcutMenu
    && shell.toolbarVisible
    && qatLocation.location === 'menuBar';
  function resetToolbarsToDefaults(): void {
    if (shell.viewerMode) return;
    resetContextToolbar();
    resetCustomTabs();
    if (!shell.toolbarVisible) shell.runCommand(QAT_SHOW_COMMAND);
    if (qatLocation.location !== 'menuBar') setQatLocation('menuBar');
  }

  function onTabKeyDown(event: React.KeyboardEvent<HTMLButtonElement>, index: number): void {
    const lastIndex = CUSTOMIZE_TABS.length - 1;
    let nextIndex = -1;
    if (event.key === 'ArrowRight') nextIndex = index === lastIndex ? 0 : index + 1;
    else if (event.key === 'ArrowLeft') nextIndex = index === 0 ? lastIndex : index - 1;
    else if (event.key === 'Home') nextIndex = 0;
    else if (event.key === 'End') nextIndex = lastIndex;
    if (nextIndex < 0) return;
    event.preventDefault();
    const nextTab = CUSTOMIZE_TABS[nextIndex];
    setActiveTab(nextTab.id);
    document.getElementById(`cm-customize-view-tab-${nextTab.id}`)?.focus();
  }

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
        <div className="cm-customize__tabs" role="tablist" aria-label={t('ribbon.tabs_label')}>
          {CUSTOMIZE_TABS.map((tab, index) => {
            const selected = activeTab === tab.id;
            return (
              <button
                key={tab.id}
                id={`cm-customize-view-tab-${tab.id}`}
                type="button"
                role="tab"
                aria-selected={selected}
                aria-controls={`cm-customize-view-panel-${tab.id}`}
                tabIndex={selected ? 0 : -1}
                className={`cm-customize__tab${selected ? ' is-selected' : ''}`}
                onClick={() => setActiveTab(tab.id)}
                onKeyDown={event => onTabKeyDown(event, index)}
              >
                {t(tab.labelKey)}
              </button>
            );
          })}
        </div>
        <div className="cm-customize__body">
          {activeTab === 'commandmanager' ? (
            <div
              id="cm-customize-view-panel-commandmanager"
              className="cm-customize__page"
              role="tabpanel"
              aria-labelledby="cm-customize-view-tab-commandmanager"
            >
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
              <section className="cm-customize__section" aria-labelledby="cm-customize-custom-tabs-title">
                <h3 id="cm-customize-custom-tabs-title">{t('ribbon.custom_tabs_label')}</h3>
                <div className="cm-customize__custom-head">
                  <Button
                    variant="ghost"
                    size="xs"
                    className="cm-customize__new-tab"
                    disabled={customTabs.tabs.length >= CUSTOM_TABS_MAX_COUNT}
                    onClick={createCustomTabFromDialog}
                  >
                    {t('ribbon.customize_new_tab')}
                  </Button>
                  <span className="cm-customize__hint">{t('ribbon.customize_custom_tabs_boundary')}</span>
                </div>
                {customTabs.tabs.length === 0 ? (
                  <p className="cm-customize__empty" role="status">{t('ribbon.customize_no_custom_tabs')}</p>
                ) : (
                  <ul className="cm-customize__list" aria-label={t('ribbon.custom_tabs_label')}>
                    {customTabs.tabs.map(tab => {
                      const errorKey = renameErrors[tab.id];
                      return (
                        <li
                          key={tab.id}
                          className="cm-customize__row cm-customize__custom-row"
                          data-custom-tab-id={tab.id}
                          onDragOver={dragOverCustomTab}
                          onDrop={event => dropCommandOnCustomTab(event, tab.id)}
                        >
                          <input
                            type="text"
                            className="cm-customize__name-input"
                            aria-label={t('ribbon.customize_tab_name')}
                            value={renameDrafts[tab.id] ?? tab.name}
                            onChange={event => beginRename(tab, event.target.value)}
                            onKeyDown={event => {
                              if (event.key === 'Enter') {
                                event.preventDefault();
                                renameCustomTabFromDialog(tab);
                              }
                            }}
                          />
                          <Button
                            variant="ghost"
                            size="xs"
                            className="cm-customize__rename"
                            aria-label={`${t('ribbon.customize_rename_tab')} ${tab.name}`}
                            onClick={() => renameCustomTabFromDialog(tab)}
                          >
                            {t('ribbon.customize_rename_tab')}
                          </Button>
                          <Button
                            variant="ghost"
                            size="xs"
                            className="cm-customize__delete"
                            aria-label={`${t('ribbon.customize_delete_tab')} ${tab.name}`}
                            onClick={() => deleteCustomTabFromDialog(tab.id)}
                          >
                            {t('ribbon.customize_delete_tab')}
                          </Button>
                          {errorKey ? (
                            <span className="cm-customize__error" role="alert">{t(errorKey)}</span>
                          ) : null}
                        </li>
                      );
                    })}
                  </ul>
                )}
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
            </div>
          ) : null}
          {activeTab === 'commands' ? (
            <div
              id="cm-customize-view-panel-commands"
              className="cm-customize__page"
              role="tabpanel"
              aria-labelledby="cm-customize-view-tab-commands"
            >
              <div className="cm-customize__commands">
                <div className="cm-customize__target">
                  <label htmlFor="cm-customize-target-tab">{t('ribbon.customize_target_tab')}</label>
                  <select
                    id="cm-customize-target-tab"
                    value={activeTargetTabId}
                    disabled={customTabs.tabs.length === 0}
                    onChange={event => setTargetTabId(event.target.value)}
                  >
                    {customTabs.tabs.map(tab => (
                      <option key={tab.id} value={tab.id}>{tab.name}</option>
                    ))}
                  </select>
                  {customTabs.tabs.length === 0 ? (
                    <p className="cm-customize__hint" role="status">{t('ribbon.customize_no_custom_tab')}</p>
                  ) : (
                    <p className="cm-customize__hint">{t('ribbon.customize_drag_hint')}</p>
                  )}
                </div>
                <div className="cm-customize__search">
                  <Icon name="search" size={13} />
                  <input
                    type="search"
                    aria-label={t('ribbon.command_search')}
                    placeholder={t('ribbon.command_search_placeholder')}
                    value={query}
                    onChange={event => setQuery(event.target.value)}
                  />
                </div>
                {visibleCommands.length === 0 ? (
                  <p className="cm-customize__empty" role="status">{t('ribbon.command_empty')}</p>
                ) : (
                  <ul className="cm-customize__commands-list" aria-label={t('ribbon.command_search')}>
                    {visibleCommands.map(entry => {
                      const label = itemLabel(t, entry);
                      const token = entry.kind === 'command' ? entry.command : entry.action;
                      const enabled = ribbonCommandEntryEnabled(entry, shell.canCommand);
                      const addable = entry.kind === 'command'
                        && customTabCatalogEntry(token, COMMAND_CATALOG) !== null;
                      const added = addable
                        && activeTargetTab !== null
                        && activeTargetTab.commands.includes(token);
                      return (
                        <li
                          key={`${entry.kind}:${token}`}
                          className="cm-customize__command"
                          data-command-kind={entry.kind}
                          data-command-token={token}
                          draggable={addable}
                          onDragStart={event => startCommandDrag(event, entry, addable)}
                        >
                          <span className="cm-customize__command-icon" aria-hidden="true">
                            <Icon name={entry.icon} size={15} />
                          </span>
                          <span className="cm-customize__command-text">
                            <span className="cm-customize__command-label">{label}</span>
                            <span className="cm-customize__command-meta">
                              <code className="cm-customize__command-token">{token}</code>
                              <span className="cm-customize__command-category">{t(entry.category)}</span>
                            </span>
                          </span>
                          <Button
                            variant="ghost"
                            size="xs"
                            className="cm-customize__run"
                            disabled={!enabled}
                            aria-label={`${t('ribbon.command_run')} ${label}`}
                            onClick={() => runEntry(entry)}
                          >
                            {t('ribbon.command_run')}
                          </Button>
                          <Button
                            variant="ghost"
                            size="xs"
                            className="cm-customize__add"
                            disabled={!addable || added || activeTargetTab === null}
                            title={!addable ? t('ribbon.customize_add_unavailable') : undefined}
                            aria-label={`${t('ribbon.customize_add_to_tab')} ${label}`}
                            onClick={() => addBrowserEntryToTargetTab(entry)}
                          >
                            {t('ribbon.customize_add_to_tab')}
                          </Button>
                        </li>
                      );
                    })}
                  </ul>
                )}
              </div>
            </div>
          ) : null}
          {activeTab === 'toolbars' ? (
            <div
              id="cm-customize-view-panel-toolbars"
              className="cm-customize__page"
              role="tabpanel"
              aria-labelledby="cm-customize-view-tab-toolbars"
            >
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
                <label className="cm-customize__check">
                  <input
                    type="checkbox"
                    checked={contextToolbar.showQuickConfigurations}
                    onChange={event => setShowQuickConfigurations(event.target.checked)}
                  />
                  <span>{t('mechanical.context_toolbar.show_quick_configurations')}</span>
                </label>
                <label className="cm-customize__check">
                  <input
                    type="checkbox"
                    checked={contextToolbar.showQuickMates}
                    onChange={event => setShowQuickMates(event.target.checked)}
                  />
                  <span>{t('mechanical.context_toolbar.show_quick_mates')}</span>
                </label>
                <label className="cm-customize__check">
                  <input
                    type="checkbox"
                    checked={contextToolbar.showFlipAlignmentLockRotation}
                    onChange={event => setShowFlipAlignmentLockRotation(event.target.checked)}
                  />
                  <span>{t('mechanical.context_toolbar.show_flip_alignment_lock_rotation')}</span>
                </label>
                <label className="cm-customize__check">
                  <input
                    type="checkbox"
                    checked={contextToolbar.showInShortcutMenu}
                    onChange={event => setShowInShortcutMenu(event.target.checked)}
                  />
                  <span>{t('mechanical.context_toolbar.show_in_shortcut_menu')}</span>
                </label>
              </section>
              <section className="cm-customize__section" aria-labelledby="cm-customize-qat-title">
                <h3 id="cm-customize-qat-title">{t('qat.label')}</h3>
                <label className="cm-customize__check">
                  <input
                    type="checkbox"
                    checked={shell.toolbarVisible}
                    disabled={shell.viewerMode}
                    aria-label={t('draw.kind.toolbar')}
                    onChange={() => {
                      if (shell.viewerMode) return;
                      shell.runCommand(shell.toolbarVisible ? '-TOOLBAR HIDE' : 'TOOLBAR');
                    }}
                  />
                  <span>{t('draw.kind.toolbar')}</span>
                </label>
                <div
                  className="cm-customize__qat-location"
                  role="radiogroup"
                  aria-labelledby="cm-customize-qat-title"
                >
                  <label className="cm-customize__check">
                    <input
                      type="radio"
                      name="cm-customize-qat-location"
                      checked={qatLocation.location === 'menuBar'}
                      disabled={shell.viewerMode}
                      onChange={() => setQatLocation('menuBar')}
                    />
                    <span>{t('ribbon.qat_in_menu_bar')}</span>
                  </label>
                  <label className="cm-customize__check">
                    <input
                      type="radio"
                      name="cm-customize-qat-location"
                      checked={qatLocation.location === 'commandManager'}
                      disabled={shell.viewerMode}
                      onChange={() => setQatLocation('commandManager')}
                    />
                    <span>{t('ribbon.qat_in_commandmanager')}</span>
                  </label>
                </div>
              </section>
              <section className="cm-customize__section" aria-labelledby="cm-customize-lock-title">
                <h3 id="cm-customize-lock-title">{t('ribbon.customize_commandmanager_tab')}</h3>
                <label className="cm-customize__check">
                  <input
                    type="checkbox"
                    checked={ribbonFloat.locked}
                    onChange={event => setRibbonFloatLock(event.target.checked)}
                  />
                  <span>{t('ribbon.lock_commandmanager')}</span>
                </label>
              </section>
              <div className="cm-customize__reset">
                <Button
                  variant="ghost"
                  size="xs"
                  icon="refresh"
                  iconSize={13}
                  disabled={shell.viewerMode || toolbarsAtDefaults}
                  onClick={resetToolbarsToDefaults}
                >
                  {t('ribbon.reset_toolbars_defaults')}
                </Button>
              </div>
            </div>
          ) : null}
        </div>
        <footer className="cm-customize__footer">
          <Button
            variant="ghost"
            size="xs"
            disabled={!resetRow.enabled}
            onClick={() => { resetRibbonDisplayState(); resetCustomTabs(); }}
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
