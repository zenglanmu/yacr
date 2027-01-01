// Ribbon: tab strip (File / Home / Draw / Measure / Annotate / View) with panels
// inside each tab. Panel titles sit at the bottom, matching the desktop ribbon
// convention, and a dialog-launcher arrow marks panels with deeper settings.
//
// The panel band has one fixed height (--ribbon-h, see style.css) on every tab,
// so switching tabs never reflows the chrome nor the CAD partition rect.
//
// Variant drop-downs open as an *in-band popover*: the menu is absolutely
// positioned inside the panel body, so it stays inside the fixed band and never
// paints below it over the native CAD partition. It scrolls internally if the
// list is taller than the body. Escape or a click outside dismisses it.
//
// The panel strip is a horizontal scroller (`overflow-x`), because a 92px band
// cannot hold every tool of the widest tab at a 960px window. A strip that runs
// past the right edge is exactly where a reader loses tools without noticing,
// so each side that actually hides content gets an edge fade plus a chevron that
// pages the strip (see `ribbon-overflow.ts` and `.ribbon__overflow`). The cues
// are overlays: they never take width from the panels, so the band measures the
// same whether or not they are shown.
//
// Collapsed, this component renders no band and no tab strip: the same 26px row
// becomes `RibbonMenuBar` (AutoCAD-classic menus built from the same model), so
// the collapsed row is a real menu bar instead of a tab strip pointing at empty
// space. The row height is one shared token (`--ribbon-bar-h`), which is what
// keeps the host's CAD partition rect identical in both states.
import React, { useEffect, useMemo, useRef, useState } from 'react';
import { Icon } from '../icons.tsx';
import type { IconName } from '../icons.tsx';
import { IconButton, RibbonButton } from './primitives.tsx';
import { RibbonMenuBar } from './RibbonMenuBar.tsx';
import { RibbonLayerGallery } from './RibbonLayerGallery.tsx';
import { RibbonVisualStylesGallery } from './RibbonVisualStylesGallery.tsx';
import { RibbonCurrentColor } from './RibbonCurrentColor.tsx';
import { RibbonDimStyle } from './RibbonDimStyle.tsx';
import { RibbonTextStyle } from './RibbonTextStyle.tsx';
import { galleryMenuId } from '../ribbon/gallery.ts';
import { useI18n, useShell } from '../context.ts';
import type { ShellValue } from '../context.ts';
import type { RibbonItem, RibbonPanel } from '../ribbon/ribbon-model.ts';
import type { Translator } from '../i18n.ts';
import { itemLabel, offeredItems, offeredPanels, panelLauncherCommand, panelTitle, RIBBON_TABS, ribbonTab, ribbonTabStep, tabLabel } from '../ribbon/ribbon-model.ts';
import { contextualTextTab } from '../ribbon/contextual-text.ts';
import { contextualHatchTab } from '../ribbon/contextual-hatch.ts';
import {
  HATCH_PATTERN_PALETTE_ACTION,
  contextualHatchCreationTab,
} from '../ribbon/contextual-hatch-create.ts';
import {
  HatchPatternPaletteHost,
  openHatchPatternPalette,
} from './HatchPatternPaletteDialog.tsx';
import { HatchGapToleranceHost } from './HatchGapToleranceDialog.tsx';
import { contextualBlockTab } from '../ribbon/contextual-block.ts';
import { contextualDimensionTab } from '../ribbon/contextual-dimension.ts';
import { contextualTableTab } from '../ribbon/contextual-table.ts';
import { contextualSolidTab } from '../ribbon/contextual-solid.ts';
import { contextualMLeaderTab } from '../ribbon/contextual-mleader.ts';
import { contextualImageTab } from '../ribbon/contextual-image.ts';
import { useRibbonTabContextMenu } from './RibbonTabContextMenu.tsx';
import { ribbonItemActive, ribbonItemActiveKey } from '../ribbon/ribbon-active.ts';
import { PANEL_DIALOG_MISSING_KEY } from '../limits.ts';
import { NO_DOCUMENT_KEY, unavailableReasonKey } from '../commands/commands.ts';
import { DOCUMENT_SCOPED_COMMANDS } from '../commands/gating.ts';
import { standardViewAvailable, standardViewUnavailableReasonKey } from '../cad/view3d.ts';
import { palettesOffered } from '../cad/surface.ts';
import { setViewAvailable, setViewUnavailableReasonKey } from '../cad/set-view.ts';
import { ribbonBandOverflow, ribbonCueReserve, ribbonScrollTarget, sameOverflow } from '../ribbon/ribbon-overflow.ts';
import { ItemButton, NO_OVERFLOW, OverflowCue, PanelItem, PanelLauncher, RibbonItemGroups, RibbonPanelView, VariantMenu, itemEnabled, itemGroups, pageRibbon, runItem, unavailable, useRibbonOverflow } from "./item-unavailable.tsx";
import type { OverflowState, PanelItemProps, PanelProps, UnavailableItem } from "./item-unavailable.tsx";

export function Ribbon() {
  const { t, locale } = useI18n();
  const shell = useShell();
  const [openMenu, setOpenMenu] = useState<string | null>(null);
  // Whether the collapsed menu bar has a dropdown open. The ribbon lifts its own
  // stacking order for as long as one is open, so the overlay paints above the
  // document tabs and the workspace (which are later siblings in the column)
  // without any `:has()` on the region.
  const [menubarOpen, setMenubarOpen] = useState(false);
  const ribbonTabMenu = useRibbonTabContextMenu(false);
  const panelsRef = useRef<HTMLDivElement | null>(null);
  // A running HATCH capture owns the contextual slot: the creation tab replaces
  // the selection-time Hatch Editor tab while the tool is active, and hands the
  // strip back when the capture ends.
  const hatchCreationContextual = contextualHatchCreationTab(shell.status?.tool);
  const textContextual = hatchCreationContextual === null
    ? contextualTextTab(shell.status?.selection)
    : null;
  const hatchContextual = hatchCreationContextual === null
    && textContextual === null
    ? contextualHatchTab(shell.status?.selection)
    : null;
  const blockContextual = textContextual === null && hatchContextual === null
    ? contextualBlockTab(shell.status?.selection)
    : null;
  const dimensionContextual = textContextual === null
    && hatchContextual === null
    && blockContextual === null
    ? contextualDimensionTab(shell.status?.selection)
    : null;
  const tableContextual = textContextual === null
    && hatchContextual === null
    && blockContextual === null
    && dimensionContextual === null
    ? contextualTableTab(shell.status?.selection, shell.status?.tableCell ?? null)
    : null;
  const solidContextual = textContextual === null
    && hatchContextual === null
    && blockContextual === null
    && dimensionContextual === null
    && tableContextual === null
    ? contextualSolidTab(shell.status?.selection)
    : null;
  const imageContextual = textContextual === null
    && hatchContextual === null
    && blockContextual === null
    && dimensionContextual === null
    && tableContextual === null
    && solidContextual === null
    ? contextualImageTab(shell.status?.selection)
    : null;
  const mleaderContextual = textContextual === null
    && hatchContextual === null
    && blockContextual === null
    && dimensionContextual === null
    && tableContextual === null
    && solidContextual === null
    && imageContextual === null
    ? contextualMLeaderTab(shell.status?.selection)
    : null;
  const contextualTab = hatchCreationContextual
    ?? textContextual
    ?? hatchContextual
    ?? blockContextual
    ?? dimensionContextual
    ?? tableContextual
    ?? solidContextual
    ?? imageContextual
    ?? mleaderContextual;
  const contextualId = contextualTab?.id ?? null;
  const tabs = useMemo(
    () => (contextualTab ? [...RIBBON_TABS, contextualTab] : RIBBON_TABS),
    [contextualTab],
  );
  const tab = ribbonTab(shell.ribbonTab, tabs);
  const wasContextual = useRef<string | null>(null);
  const lastPermanentTab = useRef('home');
  // Remember the permanent tab the reader was on so a contextual tab can hand
  // the strip back when the selection ends. A manual tab switch while a
  // contextual tab is visible is left alone (AutoCAD lets you leave it).
  useEffect(() => {
    if (shell.ribbonTab !== contextualId) lastPermanentTab.current = shell.ribbonTab;
  }, [contextualId, shell.ribbonTab]);
  // Selection-time contextual tab (Text/Hatch/Block/Dimension/Table/Solid/Image/MLeader): appear with a
  // matching selection, select itself once, and fall back to the previous
  // permanent tab when the selection ends or changes family.
  useEffect(() => {
    if (contextualId !== null && shell.ribbonTab !== contextualId) {
      shell.setRibbonTab(contextualId);
    } else if (contextualId === null && wasContextual.current !== null && shell.ribbonTab === wasContextual.current) {
      const previous = lastPermanentTab.current;
      shell.setRibbonTab(previous === wasContextual.current || !previous ? 'home' : previous);
    }
    wasContextual.current = contextualId;
  }, [contextualId, shell.ribbonTab, shell.setRibbonTab]);
  // A tab switch or a language switch renders different panel widths, so both
  // re-measure (and re-home) the strip.
  const overflow = useRibbonOverflow(panelsRef, `${shell.ribbonTab}/${locale}`);
  // While a side hides content, the band hands that side's width to the cue: the
  // strip is narrowed by exactly the cue's width, so the chevron stands on band
  // that holds no item. Zero when nothing overflows, which is why the maximised
  // ribbon is untouched.
  const reserve = ribbonCueReserve(overflow);
  // Dismiss an open variant popover on Escape or a click outside it. The
  // invoking item sits above the menu, so its caret still toggles it closed.
  useEffect(() => {
    if (!openMenu) return undefined;
    const onKeyDown = (event: KeyboardEvent) => { if (event.key === 'Escape') setOpenMenu(null); };
    const onPointerDown = (event: PointerEvent) => {
      const target = event.target as Element | null;
      if (!target?.closest?.('.ribbon-panel__menu') && !target?.closest?.('.ribbon-gallery') && !target?.closest?.('.ribbon-gallery__menu') && !target?.closest?.('.ribbon-vstyle') && !target?.closest?.('.ribbon-dstyle') && !target?.closest?.('.ribbon-tstyle')) setOpenMenu(null);
    };
    document.addEventListener('keydown', onKeyDown);
    document.addEventListener('pointerdown', onPointerDown);
    return () => {
      document.removeEventListener('keydown', onKeyDown);
      document.removeEventListener('pointerdown', onPointerDown);
    };
  }, [openMenu]);
  // Left/Right move along the rendered strip (wrapping) and Home/End jump to
  // its ends. Only the focused tab claims the key; focus follows the selected
  // tab so the roving tabIndex and aria-selected always agree.
  const onTabKeyDown = (event: React.KeyboardEvent<HTMLButtonElement>, index: number) => {
    if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return;
    const next = ribbonTabStep(tabs.length, index, event.key);
    if (next === null) return;
    event.preventDefault();
    setOpenMenu(null);
    shell.setRibbonTab(tabs[next].id);
    const strip = event.currentTarget.parentElement;
    const nextButton = strip === null
      ? null
      : Array.from(strip.querySelectorAll<HTMLButtonElement>('[role="tab"]'))[next] ?? null;
    nextButton?.focus();
  };
  return (
    <div className={[
      'region', 'region--ribbon', 'ribbon', 'app-region',
      shell.ribbonCollapsed ? 'is-collapsed' : '',
      menubarOpen ? 'is-menu-open' : '',
    ].filter(Boolean).join(' ')}>
      {shell.ribbonCollapsed ? (
        <RibbonMenuBar tabs={tabs} onMenuOpenChange={setMenubarOpen} />
      ) : (
        <div className="ribbon__tabs" role="tablist" aria-label={t('ribbon.tabs_label')}>
          {tabs.map((entry, index) => (
            <button
              key={entry.id}
              type="button"
              role="tab"
              aria-selected={entry.id === tab.id}
              tabIndex={entry.id === tab.id ? 0 : -1}
              title={tabLabel(t, entry)}
              className={[
                'ribbon-tab',
                entry.accent ? 'is-accent' : '',
                entry.contextual ? 'is-contextual' : '',
                entry.id === tab.id ? 'is-active' : '',
              ].filter(Boolean).join(' ')}
              onClick={() => { setOpenMenu(null); shell.setRibbonTab(entry.id); }}
              onKeyDown={event => onTabKeyDown(event, index)}
              onContextMenu={ribbonTabMenu.onContextMenu}
            >
              {tabLabel(t, entry)}
            </button>
          ))}
          <div className="ribbon__tabs-spacer" />
          <IconButton
            icon="chevronUp"
            size="sm"
            label={t('ribbon.collapse')}
            pressed={false}
            onClick={() => { setOpenMenu(null); shell.setRibbonCollapsed(true); }}
          />
        </div>
      )}
      {shell.ribbonCollapsed ? null : (
        <div
          className="ribbon__band"
          style={{ '--ribbon-cue-start': `${reserve.start}px`, '--ribbon-cue-end': `${reserve.end}px` } as React.CSSProperties}
        >
          <div className="ribbon__panels" role="tabpanel" aria-label={tabLabel(t, tab)} ref={panelsRef}>
            {offeredPanels(tab.panels, shell.palettesAvailable).map(panel => (
              <RibbonPanelView key={panel.id} panel={panel} openMenu={openMenu} setOpenMenu={setOpenMenu} />
            ))}
          </div>
          {/* No fade: the reserve already leaves the cue standing on clean band,
              and any gradient over the flat band would only add 1-LSB banding
              columns across its height. */}
          {overflow.start ? <OverflowCue side="start" onPage={() => pageRibbon(panelsRef.current, 'start')} /> : null}
          {overflow.end ? <OverflowCue side="end" onPage={() => pageRibbon(panelsRef.current, 'end')} /> : null}
        </div>
      )}
      <HatchPatternPaletteHost />
      <HatchGapToleranceHost />
      {ribbonTabMenu.menu}
    </div>
  );
}
export { OverflowCue, RibbonPanelView, itemEnabled, pageRibbon, runItem, unavailable, useRibbonOverflow } from "./item-unavailable.tsx";
