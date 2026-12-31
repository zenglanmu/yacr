// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// A domain-owned ribbon band.
//
// `bim` (the Revit-style profile) does not reuse the AutoCAD tab model: its tabs
// and panels come from the domain slot registry (`DomainUiLayout.ribbon`). The
// band itself is the same chrome region and the same panel renderer the drafting
// ribbon uses (`RibbonPanelView`), so a domain item keeps the shared admission
// (`itemEnabled`/`unavailable`/`runItem`), the shared variant popover and the
// shared overflow cues. Nothing here is a second dispatch path.
//
// The active tab is **local** to the band. It is presentation state, not a
// document or router fact: the drafting `shell.ribbonTab` belongs to the AutoCAD
// tab table, and writing a Revit tab id into it would make the drafting ribbon
// and the mobile drawer disagree with what is on screen. Collapsing the band is
// also not offered: the drafting collapse control swaps in the AutoLISP-style
// menubar, which has no meaning for this profile.
//
// `tabsPosition` is the one layout fact a profile owns here: drafting and BIM
// keep the tab strip **above** the panel band, while the mechanical
// CommandManager puts it **below** the band (its File lives on the menu bar,
// not in the tab strip). Both placements render the same tablist element.
import React, { useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { ContextMenu } from '../../components/ContextMenu.tsx';
import { QuickAccessToolbar } from '../../components/QuickAccessToolbar.tsx';
import { Backstage } from '../../components/Backstage.tsx';
import { isBackstageTab, nextBackstageOpen, nextRibbonActiveTab } from '../../chrome/backstage.ts';
import {
  OverflowCue,
  RibbonPanelView,
  pageRibbon,
  useRibbonOverflow,
} from '../../components/Ribbon.tsx';
import { offeredPanels, ribbonTabStep, tabLabel } from '../../ribbon/ribbon-model.ts';
import { ribbonCueReserve } from '../../ribbon/ribbon-overflow.ts';
import type { RibbonTab } from '../../ribbon/ribbon-model.ts';
import { isTextEntryTarget } from '../../defaults.ts';
import { nextRibbonTabId, ribbonTabCycleKey } from './ribbon-tab-cycle.ts';
import {
  resetRibbonDisplayState,
  ribbonDisplaySnapshot,
  setHiddenIds,
  setTabOrder,
  subscribeRibbonDisplay,
  toggleCommandManager,
  toggleLargeButtons,
} from './ribbon-display-store.ts';
import {
  qatLocationSnapshot,
  qatShownInCommandManager,
  subscribeQatLocation,
} from './qat-location-store.ts';
import {
  moveRibbonTabOrder,
  orderedRibbonTabs,
  ribbonTabOrderDirection,
  ribbonTabOrderItems,
} from './ribbon-tab-order.ts';
import { RIBBON_TAB_RESET_ITEM_ID, ribbonResetItem } from './ribbon-tab-reset.ts';
import { RIBBON_CUSTOMIZE_ITEM_ID, ribbonCustomizeItem } from './ribbon-tab-customize.ts';
import {
  RIBBON_FLOAT_ITEM_ID,
  withRibbonFloatItem,
} from './ribbon-tab-float.ts';
import {
  RIBBON_FLOAT_STORAGE_KEY,
  hydrateRibbonFloat,
  ribbonFloatSnapshot,
  setRibbonFloatClampedPosition,
  setRibbonFloatPosition,
  subscribeRibbonFloat,
  toggleRibbonFloat,
} from './ribbon-float-store.ts';
import {
  dragRibbonFloatPosition,
  keyboardRibbonFloatPosition,
  resizeRibbonFloatPosition,
} from './ribbon-float-drag.ts';
import { CommandManagerCustomizeDialog } from './CommandManagerCustomizeDialog.tsx';
import { COMMAND_CATALOG } from '../../commands/catalog.ts';
import { builtInAdditionsTotal, customTabRibbonTabs, withBuiltInAdditions } from './custom-tabs.ts';
import {
  customTabsSnapshot,
  resetCustomTabs,
  subscribeCustomTabs,
} from './custom-tabs-store.ts';
import './commandmanager-float.css';
import {
  RIBBON_ENABLE_COMMANDMANAGER_ITEM_ID,
  RIBBON_LARGE_BUTTONS_ITEM_ID,
  RIBBON_SHOW_ALL_TABS_ITEM_ID,
  ribbonEnableCommandManagerItem,
  ribbonLargeButtonsItem,
  ribbonShowAllTabsItem,
  ribbonTabIdFromVisibilityItemId,
  ribbonTabVisibilityItems,
  toggleRibbonTabVisibility,
  visibleRibbonTabs,
} from './ribbon-tab-visibility.ts';
import { Icon } from '../../icons.tsx';
import type { IconName } from '../../icons.tsx';

export type DomainRibbonTabsPosition = 'above' | 'below';

export interface DomainRibbonBandProps {
  readonly tabs: readonly RibbonTab[];
  /** Which side of the panel band the tab strip sits on. Default: `'above'`. */
  readonly tabsPosition?: DomainRibbonTabsPosition;
  /**
   * Append the chrome-local custom tabs to the right of the registered tabs.
   *
   * Only the ordinary mechanical CommandManager sets this; the Simplified
   * Interface and every other profile render their registered tabs unchanged.
   */
  readonly showCustomTabs?: boolean;
}

interface RibbonFloatDrag {
  readonly pointerId: number;
  readonly startX: number;
  readonly startY: number;
  readonly originX: number;
  readonly originY: number;
}

/** Above-placed bands ignore the mechanical CommandManager's stored hidden set. */
const EMPTY_HIDDEN: ReadonlySet<string> = new Set<string>();
/** Above-placed bands ignore the mechanical CommandManager's stored tab order. */
const EMPTY_ORDER: readonly string[] = Object.freeze([]);

export function DomainRibbonBand({ tabs, tabsPosition = 'above', showCustomTabs = false }: DomainRibbonBandProps) {
  const { t, locale } = useI18n();
  const shell = useShell();
  const below = tabsPosition === 'below';
  // Open on the first non-accented tab. The accented tab is the reference's
  // File/application menu (`mechanical` no longer has one: its File is on the
  // menu bar), and the drafting ribbon likewise opens on `home` rather than
  // `file`: a band whose default view is a file menu hides the work.
  const [activeId, setActiveId] = useState(() => (tabs.find(entry => !entry.accent) ?? tabs[0])?.id ?? '');
  const [openMenu, setOpenMenu] = useState<string | null>(null);
  // The BIM File tab opens the full-area backstage instead of a ribbon page.
  // The active ribbon tab above stays untouched, so closing the overlay shows
  // the previous tab again; other profiles never match the File tab id.
  const [backstageOpen, setBackstageOpen] = useState(false);
  // CommandManager tab visibility, tab order and the large-buttons-with-text
  // mode are session presentation state (the official right-click Tabs list and
  // display toggle). The shared store keeps the choice across a domain switch
  // or a band remount for this session: never a document property, command or
  // stored value. Only the below-placed mechanical CommandManager renders these
  // choices; above-placed bands ignore the stored hidden set, order and compact
  // mode.
  const ribbonDisplay = useSyncExternalStore(subscribeRibbonDisplay, ribbonDisplaySnapshot, ribbonDisplaySnapshot);
  // Custom tabs are chrome-local presentation data. The subscription is
  // unconditional so the hook order stays stable; `showCustomTabs` gates
  // whether they join this band at all.
  const customTabs = useSyncExternalStore(subscribeCustomTabs, customTabsSnapshot, customTabsSnapshot);
  // The official float/dock subset is session presentation state shared across
  // band remounts/domain switches. Only the below-placed mechanical
  // CommandManager can float; above-placed bands keep their normal slot.
  const ribbonFloat = useSyncExternalStore(subscribeRibbonFloat, ribbonFloatSnapshot, ribbonFloatSnapshot);
  // The official Quick Access Tools placement: the same QAT strip lives in the
  // title row by default and moves under this CommandManager band when chosen.
  // Above-placed bands never host it, so their title row keeps the toolbar.
  const qatLocation = useSyncExternalStore(subscribeQatLocation, qatLocationSnapshot, qatLocationSnapshot);
  const floating = below && ribbonFloat.floating;
  const hiddenIds = below ? ribbonDisplay.hiddenIds : EMPTY_HIDDEN;
  const tabOrder = below ? ribbonDisplay.order : EMPTY_ORDER;
  const largeButtonsWithText = ribbonDisplay.largeButtonsWithText;
  // The CommandManager band can be shown/hidden from the View menu. Only the
  // below-placed mechanical CommandManager owns this switch; above-placed
  // domain bands ignore it, and the menu bar/workspace stay mounted when the
  // CommandManager is disabled.
  const commandManagerEnabled = below ? ribbonDisplay.enabled : true;
  const qatInCommandManager = below && qatShownInCommandManager({
    location: qatLocation.location,
    mechanical: below,
    ribbonVisible: shell.chromeVisibility.ribbon,
    commandManagerEnabled,
    viewer: shell.viewerMode,
  });
  // The menu remembers which tab was right-clicked so Move Tab Left/Right
  // applies to that tab, not to whichever tab happens to be active.
  const [tabMenu, setTabMenu] = useState<{ readonly x: number; readonly y: number; readonly tabId: string } | null>(null);
  // The Customize dialog is a session editor over the same display store. It
  // stays open when its Enable CommandManager box hides the band, so the box
  // can be checked again without reopening the menu.
  const [customizeOpen, setCustomizeOpen] = useState(false);
  const panelsRef = useRef<HTMLDivElement | null>(null);
  // The floating root supplies the measured band rectangle used by the drag
  // clamp; the handle owns the pointer capture so no window pointer listener
  // survives outside the handle's lifetime.
  const rootRef = useRef<HTMLDivElement | null>(null);
  const floatDrag = useRef<RibbonFloatDrag | null>(null);
  // Built-in tabs first receive their appended-command panels, then custom tabs
  // are appended to the **right** of the registered tabs (the official
  // insertion order) only for the ordinary below-placed mechanical
  // CommandManager; other profiles and the Simplified Interface never include
  // custom tabs or additions. Built-in tab ids stay unchanged, so the saved
  // order, hidden set, cycling and floating store keep addressing them. The
  // real tabs in the saved session order follow: every rendered/cycled/menu tab
  // list below derives from this one sequence.
  const customTabStrip = below && showCustomTabs;
  const allTabs = useMemo(
    () => (customTabStrip
      ? [
        ...withBuiltInAdditions(tabs, customTabs.additions, COMMAND_CATALOG),
        ...customTabRibbonTabs(customTabs.tabs, COMMAND_CATALOG),
      ]
      : tabs),
    [tabs, customTabStrip, customTabs.tabs, customTabs.additions],
  );
  const realTabs = useMemo(() => orderedRibbonTabs(allTabs, tabOrder), [allTabs, tabOrder]);
  // Hidden tabs leave the strip but stay in the Tabs menu. A layout/plugin
  // change can theoretically shrink the real set to hidden tabs only; showing
  // the real tabs then keeps the band non-empty instead of hiding everything.
  const visibleTabs = useMemo(() => {
    const visible = visibleRibbonTabs(realTabs, hiddenIds);
    return visible.length > 0 ? visible : realTabs;
  }, [realTabs, hiddenIds]);

  // Re-registering the domain layout (or a plugin patch) can remove the active
  // tab; fall back to the first one instead of rendering an empty band.
  //
  // Revit's contextual "Modify" tab is selection-time: when it appears the band
  // opens it, and when the selection clears it returns to the first permanent
  // tab. The tab list is the only input, so this is a pure presentation rule and
  // no dispatch path changes.
  const contextual = realTabs.find(entry => entry.contextual);
  const previousContextual = useRef<string | null>(null);
  useEffect(() => {
    const next = contextual?.id ?? null;
    if (next !== null && next !== previousContextual.current) setActiveId(next);
    if (next === null && previousContextual.current !== null) {
      setActiveId((visibleTabs.find(entry => !entry.contextual) ?? visibleTabs[0])?.id ?? '');
    }
    previousContextual.current = next;
  }, [contextual?.id, realTabs, visibleTabs]);
  useEffect(() => {
    if (!visibleTabs.some(entry => entry.id === activeId)) setActiveId(visibleTabs[0]?.id ?? '');
  }, [visibleTabs, activeId]);
  const hasBimFileTab = visibleTabs.some(entry => isBackstageTab(entry));
  useEffect(() => {
    if (!hasBimFileTab) setBackstageOpen(false);
  }, [hasBimFileTab]);

  // The mechanical CommandManager's tab strip sits below the band, and its
  // official shortcut is Ctrl+Page Up / Ctrl+Page Down. Only that below
  // placement owns the chord: the drafting and BIM bands keep their tabs above
  // and never register this listener. The handler claims the key only when a
  // real tab actually changes; a live dialog, a text field or an already
  // handled event keeps the key for its original owner.
  useEffect(() => {
    if (!below || !commandManagerEnabled) return undefined;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.defaultPrevented) return;
      if (tabMenu !== null) return;
      if (shell.popupOpen) return;
      if (isTextEntryTarget(event.target) || isTextEntryTarget(document.activeElement)) return;
      const direction = ribbonTabCycleKey(event);
      if (!direction) return;
      const currentId = visibleTabs.find(entry => entry.id === activeId)?.id ?? visibleTabs[0]?.id ?? '';
      const nextId = nextRibbonTabId(visibleTabs, currentId, direction);
      if (!nextId || nextId === currentId) return;
      event.preventDefault();
      setOpenMenu(null);
      setActiveId(nextId);
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [below, commandManagerEnabled, visibleTabs, activeId, shell.popupOpen, tabMenu]);

  // Disabling the CommandManager takes its tab context menu and variant popover
  // with it; clearing their state means re-enabling starts clean and no overlay
  // listener survives the hidden band.
  useEffect(() => {
    if (commandManagerEnabled) return;
    setOpenMenu(null);
    setTabMenu(null);
  }, [commandManagerEnabled]);

  const active = visibleTabs.find(entry => entry.id === activeId) ?? visibleTabs[0];
  const overflow = useRibbonOverflow(panelsRef, `${active?.id ?? ''}/${locale}/${commandManagerEnabled ? 'on' : 'off'}/${floating ? 'float' : 'dock'}`);
  const reserve = ribbonCueReserve(overflow);

  // Dismiss an open variant popover on Escape or a click outside it, exactly
  // like the drafting band.
  useEffect(() => {
    if (!commandManagerEnabled || !openMenu) return undefined;
    const onKeyDown = (event: KeyboardEvent) => { if (event.key === 'Escape') setOpenMenu(null); };
    const onPointerDown = (event: PointerEvent) => {
      const target = event.target as Element | null;
      if (!target?.closest?.('.ribbon-panel__menu') && !target?.closest?.('.ribbon-gallery') && !target?.closest?.('.ribbon-gallery__menu') && !target?.closest?.('.ribbon-vstyle')) setOpenMenu(null);
    };
    document.addEventListener('keydown', onKeyDown);
    document.addEventListener('pointerdown', onPointerDown);
    return () => {
      document.removeEventListener('keydown', onKeyDown);
      document.removeEventListener('pointerdown', onPointerDown);
    };
  }, [commandManagerEnabled, openMenu]);

  // Sync the CommandManager float preference across same-origin windows. Another
  // window can write the one versioned key; the store re-reads it through the
  // existing hydration path, so the band republishes without ever writing back.
  // A `null` key is a storage clear and returns the store to the docked default.
  // The listener lives for the band's mount lifetime only, never polls, and
  // never runs a float/dock or lock action.
  useEffect(() => {
    const onStorage = (event: StorageEvent) => {
      if (event.key !== RIBBON_FLOAT_STORAGE_KEY && event.key !== null) return;
      hydrateRibbonFloat();
    };
    window.addEventListener('storage', onStorage);
    return () => window.removeEventListener('storage', onStorage);
  }, []);

  // First float/mount: a restored floating position (locked or unlocked) can
  // lie outside the current viewport. Once the floating root and the window
  // have a measurable size, clamp the stored origin with the real band size.
  // Docking or having no document writes nothing, and an origin that already
  // fits returns null from the helper so no write happens. This is not a
  // window listener; the resize listener below remains the only one and stays
  // limited to floating (with a document), independent of the lock. The
  // dependencies are intentional:
  // floating/documentOpen and the stored coordinates. `locked` is absent
  // because the clamp applies while locked and toggling the lock alone never
  // requires a write; after a successful clamp the position is inside, so the
  // effect's rerun is a no-op.
  useEffect(() => {
    if (!floating || !shell.documentOpen) return;
    const root = rootRef.current;
    if (root === null) return;
    const bandRect = root.getBoundingClientRect();
    if (bandRect.width <= 0 || bandRect.height <= 0) return;
    const viewport = { width: window.innerWidth, height: window.innerHeight };
    if (viewport.width <= 0 || viewport.height <= 0) return;
    const next = resizeRibbonFloatPosition(
      ribbonFloatSnapshot().position,
      viewport,
      { width: bandRect.width, height: bandRect.height },
    );
    if (next !== null) setRibbonFloatClampedPosition(next.x, next.y);
  }, [floating, shell.documentOpen, ribbonFloat.position.x, ribbonFloat.position.y]);

  // Keep a floating band inside the viewport when the window shrinks. The
  // listener exists only while the band is floating with a document; docking,
  // closing the document or unmounting unregisters it, and it only clamps (no
  // polling). Locking does not disable this automatic visibility clamp: the
  // clamp-only write keeps the floating/locked flags and changes only the
  // position, while dragging, keyboard movement and float/dock stay locked.
  useEffect(() => {
    if (!floating || !shell.documentOpen) return undefined;
    const onResize = () => {
      const bandRect = rootRef.current?.getBoundingClientRect();
      const next = resizeRibbonFloatPosition(
        ribbonFloatSnapshot().position,
        { width: window.innerWidth, height: window.innerHeight },
        { width: bandRect?.width ?? 0, height: bandRect?.height ?? 0 },
      );
      if (next !== null) setRibbonFloatClampedPosition(next.x, next.y);
    };
    window.addEventListener('resize', onResize);
    return () => window.removeEventListener('resize', onResize);
  }, [floating, shell.documentOpen]);

  const customizeDialog = below && customizeOpen ? (
    <CommandManagerCustomizeDialog tabs={allTabs} onClose={() => setCustomizeOpen(false)} />
  ) : null;
  if (!active) return null;
  if (!commandManagerEnabled) return customizeDialog;
  const panels = offeredPanels(active.panels, shell.palettesAvailable);
  // The handle owns the drag session through pointer capture. Its listeners
  // live on the handle itself: docking, locking or unmounting the handle ends
  // the session, and no window-level pointer listener is installed.
  const startRibbonFloatDrag = (event: React.PointerEvent<HTMLButtonElement>) => {
    if (event.button !== 0 || !floating || ribbonFloat.locked) return;
    const position = ribbonFloatSnapshot().position;
    event.preventDefault();
    event.stopPropagation();
    floatDrag.current = {
      pointerId: event.pointerId,
      startX: event.clientX,
      startY: event.clientY,
      originX: position.x,
      originY: position.y,
    };
    event.currentTarget.setPointerCapture(event.pointerId);
  };
  const endRibbonFloatDrag = (event: React.PointerEvent<HTMLButtonElement>) => {
    const drag = floatDrag.current;
    if (drag === null || drag.pointerId !== event.pointerId) return;
    floatDrag.current = null;
    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId);
    }
  };
  const moveRibbonFloatDrag = (event: React.PointerEvent<HTMLButtonElement>) => {
    const drag = floatDrag.current;
    if (drag === null || drag.pointerId !== event.pointerId) return;
    if (!floating || ribbonFloat.locked) {
      endRibbonFloatDrag(event);
      return;
    }
    const bandRect = rootRef.current?.getBoundingClientRect();
    const next = dragRibbonFloatPosition(
      { x: drag.originX, y: drag.originY },
      { x: drag.startX, y: drag.startY },
      { x: event.clientX, y: event.clientY },
      { width: window.innerWidth, height: window.innerHeight },
      { width: bandRect?.width ?? 0, height: bandRect?.height ?? 0 },
    );
    setRibbonFloatPosition(next.x, next.y);
    if (event.cancelable) event.preventDefault();
  };
  // Arrow keys move the focused handle by a fixed step and Home returns it to
  // the default floating origin. The handler is local to the handle so the
  // event never reaches the window tab-cycle chord or the shell; moving never
  // changes the active tab or runs a ribbon item.
  const keyRibbonFloatMove = (event: React.KeyboardEvent<HTMLButtonElement>) => {
    if (!floating || ribbonFloat.locked) return;
    const bandRect = rootRef.current?.getBoundingClientRect();
    const next = keyboardRibbonFloatPosition(
      ribbonFloatSnapshot().position,
      event.key,
      event.shiftKey,
      { width: window.innerWidth, height: window.innerHeight },
      { width: bandRect?.width ?? 0, height: bandRect?.height ?? 0 },
    );
    if (next === null) return;
    event.preventDefault();
    event.stopPropagation();
    setRibbonFloatPosition(next.x, next.y);
  };
  // Left/Right walk the rendered strip (wrapping) and Home/End jump to the
  // ends. Activating through the target button's own click keeps the BIM File
  // backstage capture and normal tab selection on exactly one path.
  const onTabKeyDown = (event: React.KeyboardEvent<HTMLButtonElement>) => {
    if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
    const strip = event.currentTarget.parentElement;
    if (strip === null) return;
    const buttons = Array.from(strip.querySelectorAll<HTMLButtonElement>('[role="tab"]'));
    const next = ribbonTabStep(buttons.length, buttons.indexOf(event.currentTarget), event.key);
    if (next === null) return;
    event.preventDefault();
    const target = buttons[next];
    target.focus();
    target.click();
  };
  // One tab strip, rendered before or after the band depending on the profile.
  const tabStrip = (
    <div key="tab-strip" className="ribbon__tabs" role="tablist" aria-label={t('ribbon.tabs_label')}>
      {visibleTabs.map(entry => (
        <button
          key={entry.id}
          type="button"
          role="tab"
          aria-selected={entry.id === active.id}
          tabIndex={entry.id === active.id ? 0 : -1}
          title={tabLabel(t, entry)}
          className={['ribbon-tab', entry.accent ? 'is-accent' : '', entry.contextual ? 'is-contextual' : '', entry.id === active.id ? 'is-active' : ''].filter(Boolean).join(' ')}
          onClickCapture={event => {
            if (!isBackstageTab(entry) && !backstageOpen) return;
            event.stopPropagation();
            setOpenMenu(null);
            setBackstageOpen(open => nextBackstageOpen(open, entry));
            setActiveId(current => nextRibbonActiveTab(current, entry));
          }}
          onClick={() => { setOpenMenu(null); setActiveId(entry.id); }}
          onKeyDown={onTabKeyDown}
          onContextMenu={event => {
            if (!below) return;
            event.preventDefault();
            setOpenMenu(null);
            setTabMenu({ x: event.clientX, y: event.clientY, tabId: entry.id });
          }}
        >
          {entry.icon ? <Icon name={entry.icon as IconName} size={14} /> : null}
          <span>{tabLabel(t, entry)}</span>
        </button>
      ))}
      <div className="ribbon__tabs-spacer" />
    </div>
  );
  // One band, rendered before or after the tab strip.
  const band = (
    <div
      key="band"
      className="ribbon__band"
      style={{ '--ribbon-cue-start': `${reserve.start}px`, '--ribbon-cue-end': `${reserve.end}px` } as React.CSSProperties}
    >
      <div className="ribbon__panels" role="tabpanel" aria-label={tabLabel(t, active)} data-tab={active.id} ref={panelsRef}>
        {panels.map(panel => (
          <RibbonPanelView key={panel.id} panel={panel} openMenu={openMenu} setOpenMenu={setOpenMenu} />
        ))}
      </div>
      {overflow.start ? <OverflowCue side="start" onPage={() => pageRibbon(panelsRef.current, 'start')} /> : null}
      {overflow.end ? <OverflowCue side="end" onPage={() => pageRibbon(panelsRef.current, 'end')} /> : null}
    </div>
  );
  return (
    <div
      ref={rootRef}
      className={['region', 'region--ribbon', 'ribbon', 'domain-ribbon', 'app-region', below ? 'domain-ribbon--tabs-below' : '', below && !largeButtonsWithText ? 'domain-ribbon--compact-buttons' : '', floating ? 'domain-ribbon--floating' : ''].filter(Boolean).join(' ')}
      style={floating ? { left: `${ribbonFloat.position.x}px`, top: `${ribbonFloat.position.y}px` } : undefined}
    >
      {below ? band : tabStrip}
      {below ? tabStrip : band}
      {shell.toolbarVisible && qatInCommandManager ? (
        <div className="ribbon__qat-row">
          <QuickAccessToolbar />
        </div>
      ) : null}
      {floating && !ribbonFloat.locked ? (
        <button
          type="button"
          className="ribbon-float-handle"
          aria-label={t('ribbon.move_commandmanager')}
          title={t('ribbon.move_commandmanager')}
          aria-keyshortcuts="ArrowLeft ArrowRight ArrowUp ArrowDown Home"
          onKeyDown={keyRibbonFloatMove}
          onPointerDown={startRibbonFloatDrag}
          onPointerMove={moveRibbonFloatDrag}
          onPointerUp={endRibbonFloatDrag}
          onPointerCancel={endRibbonFloatDrag}
          onLostPointerCapture={endRibbonFloatDrag}
          onClick={event => { event.stopPropagation(); }}
        >
          <Icon name="move" size={14} />
        </button>
      ) : null}
      {customizeDialog}
      {backstageOpen && hasBimFileTab ? <Backstage onClose={() => setBackstageOpen(false)} /> : null}
      {below && tabMenu ? (
        <ContextMenu
          menu={{
            sections: withRibbonFloatItem([
              { id: 'ribbon-tab-visibility', items: [...ribbonTabVisibilityItems(realTabs, hiddenIds), ribbonShowAllTabsItem(hiddenIds)] },
              { id: 'ribbon-tab-order', items: ribbonTabOrderItems(realTabs, tabOrder, tabMenu.tabId) },
              { id: 'ribbon-button-display', items: [ribbonLargeButtonsItem(largeButtonsWithText)] },
              { id: 'ribbon-commandmanager', items: [ribbonEnableCommandManagerItem(ribbonDisplay.enabled)] },
              { id: 'ribbon-customize', items: [ribbonCustomizeItem()] },
              { id: 'ribbon-tab-reset', items: [ribbonResetItem(ribbonDisplay, customTabs.tabs.length > 0 || builtInAdditionsTotal(customTabs) > 0)] },
            ], floating, ribbonFloat.locked),
          }}
          anchor={tabMenu}
          onRun={item => {
            const moveDirection = ribbonTabOrderDirection(item.id);
            if (moveDirection !== null) {
              const next = moveRibbonTabOrder(realTabs, tabOrder, tabMenu.tabId, moveDirection);
              if (next !== null) setTabOrder(next);
              setTabMenu(null);
              return;
            }
            if (item.id === RIBBON_LARGE_BUTTONS_ITEM_ID) {
              toggleLargeButtons();
              setTabMenu(null);
              return;
            }
            if (item.id === RIBBON_SHOW_ALL_TABS_ITEM_ID) {
              setHiddenIds(new Set<string>());
              setTabMenu(null);
              return;
            }
            if (item.id === RIBBON_ENABLE_COMMANDMANAGER_ITEM_ID) {
              toggleCommandManager();
              setTabMenu(null);
              return;
            }
            if (item.id === RIBBON_FLOAT_ITEM_ID) {
              if (item.enabled && !ribbonFloat.locked) toggleRibbonFloat();
              setTabMenu(null);
              return;
            }
            if (item.id === RIBBON_CUSTOMIZE_ITEM_ID) {
              setCustomizeOpen(true);
              setTabMenu(null);
              return;
            }
            if (item.id === RIBBON_TAB_RESET_ITEM_ID) {
              resetRibbonDisplayState();
              resetCustomTabs();
              setTabMenu(null);
              return;
            }
            const id = ribbonTabIdFromVisibilityItemId(item.id);
            if (id !== null) {
              const next = toggleRibbonTabVisibility(realTabs, hiddenIds, id);
              if (next !== null) setHiddenIds(next);
            }
            setTabMenu(null);
          }}
          onDismiss={() => setTabMenu(null)}
        />
      ) : null}
    </div>
  );
}
