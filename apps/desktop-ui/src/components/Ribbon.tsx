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
import { itemLabel, offeredItems, offeredPanels, panelLauncherCommand, panelTitle, RIBBON_TABS, ribbonTab, tabLabel } from '../ribbon/ribbon-model.ts';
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

/** Which edges of the panel strip hide content (the cue state). */
interface OverflowState {
  readonly overflowing: boolean;
  readonly start: boolean;
  readonly end: boolean;
}

/** No strip, no overflow: also the answer before the first measurement. */
const NO_OVERFLOW: OverflowState = Object.freeze({ overflowing: false, start: false, end: false });

/** The item facts a refusal sentence reads. */
interface UnavailableItem {
  readonly labelKey: string;
  readonly label?: string;
  readonly command?: string;
  readonly standardView?: string;
  /** A fitted camera preset (`cad_set_view`); its own reason branch. */
  readonly viewPreset?: string;
  /** The item's own "not wired" sentence; it wins over every generic reason. */
  readonly pendingKey?: string;
  /** A plugin-supplied literal version of that sentence. */
  readonly pendingText?: string;
}

/**
 * Dispatch one ribbon item through the one funnel.
 *
 * Exported because the mobile ribbon drawer renders the same model: a tool
 * tapped in the drawer must reach the host by exactly the path the desktop band
 * uses, including the standard-view IPC that never rides `cad_command`.
 */
export function runItem(shell: ShellValue, item: RibbonItem) {
  // The Select state is chrome-wide, not a domain file: a tool is cancelled by
  // the same `CANCEL` Escape sends; with no tool the pointer is already Select.
  if (item.action === HATCH_PATTERN_PALETTE_ACTION) {
    openHatchPatternPalette();
    return;
  }
  if (item.action === 'select') {
    if (shell.status?.tool) void shell.submitCommand('CANCEL');
    return;
  }
  if (item.action) return shell.runAction(item.action);
  // A fitted view preset carries a payload too (`cad_set_view { preset }`), so it
  // has its own typed branch before the name-only command funnel.
  if (item.viewPreset) return shell.runSetView(item.viewPreset);
  // A standard view carries a payload, so it never rides the name-only command
  // funnel: the shell sends it on `cad_standard_view` through its own typed
  // helper. Order matters — the typed branch is checked before `command`.
  if (item.standardView) return shell.runStandardView(item.standardView);
  if (item.command) return shell.runCommand(item.command);
  return undefined;
}

/**
 * Why `item` cannot run here, in catalog words.
 *
 * Three explicit reasons, never a vague "unsupported": the orbit gesture hint
 * for a drag-only command, the catalog's own "no drawing is open" sentence for a
 * document-scoped selector or a standard view on the start page, and the generic
 * unsupported reason for a command the router does not admit.
 *
 * Shared with the mobile drawer, which has no hover: it renders this sentence as
 * visible text under the disabled cell instead of a tooltip.
 */
export function unavailable(t: Translator, item: UnavailableItem, shell: ShellValue) {
  // A domain/plugin item that deliberately has no dispatch token names its own
  // missing capability. It is checked before the generic branches because it
  // has neither a command nor a standard view to ask about.
  if (item.pendingKey !== undefined) return item.pendingText ?? t(item.pendingKey);
  if (item.standardView) {
    return t(standardViewUnavailableReasonKey(shell, item.standardView), { command: itemLabel(t, item) });
  }
  if (item.viewPreset !== undefined) {
    return t(setViewUnavailableReasonKey(shell, item.viewPreset), { command: itemLabel(t, item) });
  }
  if (item.command !== undefined && DOCUMENT_SCOPED_COMMANDS.includes(item.command)
    && shell.status && !shell.loading && !shell.documentOpen) {
    return t(NO_DOCUMENT_KEY, { command: itemLabel(t, item) });
  }
  return t(unavailableReasonKey(item.command, { status: shell.status, pending: shell.pending }), { command: itemLabel(t, item) });
}

/**
 * Whether `item` can run right now.
 *
 * Three gates, one per dispatch token: a shell action is always available, a
 * standard view needs a loaded status with an open drawing **and** (when the
 * carrier declared a capability list) that list to name this very view, and a
 * command is enabled only by router admission. Nothing is ever locally enabled —
 * the mobile drawer reads this same answer instead of re-deriving one.
 */
export function itemEnabled(shell: ShellValue, item: RibbonItem): boolean {
  return item.action ? true
    : item.standardView ? standardViewAvailable(shell, item.standardView)
      : item.viewPreset ? setViewAvailable(shell, item.viewPreset)
        : item.command ? shell.canCommand(item.command)
          : false;
}

function ItemButton({ item }: { readonly item: RibbonItem }) {
  const { t } = useI18n();
  const shell = useShell();
  const enabled = itemEnabled(shell, item);
  // A toggle item (`activeKey`) reads its checked state from the host's own
  // `cad_status` flag, never from a local mirror; every other item is a one-shot
  // command with no pressed state, so it emits no `aria-pressed`. The About
  // dialog keeps its host-window rule: `cad_status.popup` is the only honest
  // "open" signal. The button stays clickable while it is pressed: the host
  // answers `existing: true` and focuses the live window.
  const pressed = ribbonItemActiveKey(item) === null ? undefined : ribbonItemActive(shell.status, item);
  const active = item.action === 'about' ? Boolean(shell.popupOpen) : Boolean(pressed);
  if (!enabled) {
    return <RibbonButton icon={item.icon as IconName} label={itemLabel(t, item)} disabled hint={unavailable(t, item, shell)} active={active} pressed={pressed} />;
  }
  // Enabled: the tooltip is the item's **own limit** (`hintKey`), never the
  // refusal sentence — a live button must not word a reason it does not have.
  return <RibbonButton icon={item.icon as IconName} label={itemLabel(t, item)} active={active} pressed={pressed} hint={item.hintKey ? t(item.hintKey) : undefined} onClick={() => runItem(shell, item)} />;
}

/** One item cell, plus the variant caret when the item has variants. */
interface PanelItemProps {
  readonly item: RibbonItem;
  readonly openMenu: string | null;
  readonly setOpenMenu: (id: string | null) => void;
}

function PanelItem({ item, openMenu, setOpenMenu }: PanelItemProps) {
  const { t } = useI18n();
  const hasVariants = Boolean(item.variants?.length);
  const menuOpen = openMenu === item.id;
  return (
    <div className={['ribbon-panel__item', item.large ? 'is-large' : 'is-small', hasVariants ? 'has-variants' : '', menuOpen ? 'is-open' : ''].filter(Boolean).join(' ')}>
      <ItemButton item={item} />
      {hasVariants ? (
        <button
          type="button"
          className="ribbon-item__caret"
          aria-haspopup="menu"
          aria-expanded={menuOpen}
          aria-label={t('ribbon.variants', { name: itemLabel(t, item) })}
          title={t('ribbon.variants', { name: itemLabel(t, item) })}
          onClick={() => setOpenMenu(menuOpen ? null : item.id)}
        >
          <Icon name="chevronDown" size={12} />
        </button>
      ) : null}
    </div>
  );
}

function VariantMenu({ item, onClose }: { readonly item: RibbonItem; readonly onClose: () => void }) {
  const { t } = useI18n();
  const shell = useShell();
  return (
    <div className="ribbon-panel__menu" role="menu" aria-label={t('ribbon.variants', { name: itemLabel(t, item) })}>
      {(item.variants ?? []).map(variant => {
        const enabled = itemEnabled(shell, variant);
        return (
          <button
            key={variant.id}
            type="button"
            role="menuitem"
            className={['ribbon-menu-item', enabled ? '' : 'is-disabled'].filter(Boolean).join(' ')}
            disabled={!enabled}
            title={enabled
              ? (variant.hintKey ? t(variant.hintKey) : undefined)
              : unavailable(t, variant, shell)}
            onClick={() => { runItem(shell, variant); onClose(); }}
          >
            <Icon name={(variant.icon ?? item.icon) as IconName} size={15} />
            <span>{itemLabel(t, variant)}</span>
            {enabled ? null : <em className="ribbon-menu-item__badge">{t('command.badge.unwired')}</em>}
          </button>
        );
      })}
    </div>
  );
}

/**
 * The dialog-launcher arrow in a panel's title row.
 *
 * Its target is model data (`launcherCommand`), never a panel id checked here:
 * the Layers panel launches `LAYER`, the Properties panel `PROPERTIES`. Both are
 * chrome-local selectors, so `shell.canCommand` — the same admission the command
 * line and every ribbon button use — answers them without a document and there is
 * no second local gate. A panel with no target keeps the arrow (the convention
 * readers expect) but disabled, with the "no dialog exists for this panel yet"
 * sentence instead of the generic unsupported one.
 */
function PanelLauncher({ panel }: { readonly panel: RibbonPanel }) {
  const { t } = useI18n();
  const shell = useShell();
  const command = panelLauncherCommand(panel);
  const label = t('ribbon.panel_settings');
  if (!command) {
    return (
      <IconButton
        icon="launcher"
        size="xs"
        label={label}
        disabled
        title={t(PANEL_DIALOG_MISSING_KEY, { panel: panelTitle(t, panel) })}
      />
    );
  }
  // Admission only: an unadmitted launcher stays disabled (no click handler) and
  // words the refusal with the shared reason key, exactly like a ribbon item.
  const enabled = shell.canCommand(command);
  return (
    <IconButton
      icon="launcher"
      size="xs"
      label={label}
      disabled={!enabled}
      title={enabled
        ? `${label} — ${panelTitle(t, panel)}`
        : `${label} — ${unavailable(t, { command, labelKey: panel.titleKey, ...(panel.title === undefined ? {} : { label: panel.title }) }, shell)}`}
      onClick={enabled ? () => shell.runCommand(command) : undefined}
    />
  );
}

/** One panel body: its items plus the shared variant-popover state. */
interface PanelProps {
  readonly panel: RibbonPanel;
  readonly openMenu: string | null;
  readonly setOpenMenu: (id: string | null) => void;
}

/** Split an item list into its large tiles and its small-item grids. */
function itemGroups(items: readonly RibbonItem[]): RibbonItem[][] {
  const groups: RibbonItem[][] = [];
  for (const item of items) {
    if (item.large) groups.push([item]);
    else if (groups.length && !groups.at(-1)!.some(entry => entry.large)) groups.at(-1)!.push(item);
    else groups.push([item]);
  }
  return groups;
}

/** One row of groups (large tiles and small grids) inside a panel or subgroup. */
function RibbonItemGroups({ panelId, items, rows, openMenu, setOpenMenu }: {
  readonly panelId: string;
  readonly items: readonly RibbonItem[];
  readonly rows?: number;
  readonly openMenu: string | null;
  readonly setOpenMenu: (id: string | null) => void;
}) {
  return (
    <>
      {itemGroups(items).map((group, index) => (
        <div
          key={`${panelId}-${index}`}
          className={[
            group[0].large ? 'ribbon-panel__group is-large' : 'ribbon-panel__group is-small',
            !group[0].large && rows === 2 ? 'is-rows-2' : '',
          ].filter(Boolean).join(' ')}
        >
          {group.map(item => <PanelItem key={item.id} item={item} openMenu={openMenu} setOpenMenu={setOpenMenu} />)}
        </div>
      ))}
    </>
  );
}

export function RibbonPanelView({ panel, openMenu, setOpenMenu }: PanelProps) {
  const { t } = useI18n();
  const shell = useShell();
  // Palette entries are offered only where the palettes exist. On a `dom-canvas`
  // carrier they would toggle a panel that is never rendered, so they are dropped
  // rather than left as dead buttons; every other carrier keeps the same items.
  const items = offeredItems(panel.items, shell.palettesAvailable);
  const subgroups = (panel.subgroups ?? [])
    .map(group => ({ ...group, items: offeredItems(group.items, shell.palettesAvailable) }))
    .filter(group => group.items.length > 0);
  const openItem = [...items, ...subgroups.flatMap(group => group.items)]
    .find(item => item.id === openMenu && item.variants?.length);
  const galleryKey = panel.gallery ? galleryMenuId(panel.id) : null;
  const galleryOpen = galleryKey !== null && openMenu === galleryKey;
  return (
    <section className="ribbon-panel" aria-label={panelTitle(t, panel)}>
      <div className="ribbon-panel__body">
        {panel.gallery?.kind === 'layers' && palettesOffered(shell) ? (
          <RibbonLayerGallery
            open={galleryOpen}
            onToggle={() => setOpenMenu(galleryOpen ? null : galleryKey)}
            onClose={() => setOpenMenu(null)}
          />
        ) : null}
        {panel.gallery?.kind === 'visualStyles' ? (
          <RibbonVisualStylesGallery
            open={galleryOpen}
            onToggle={() => setOpenMenu(galleryOpen ? null : galleryKey)}
            onClose={() => setOpenMenu(null)}
          />
        ) : null}
        {panel.gallery?.kind === 'currentColor' ? <RibbonCurrentColor /> : null}
        {panel.gallery?.kind === 'dimStyle' ? (
          <RibbonDimStyle
            open={galleryOpen}
            onToggle={() => setOpenMenu(galleryOpen ? null : galleryKey)}
            onClose={() => setOpenMenu(null)}
          />
        ) : null}
        {panel.gallery?.kind === 'textStyle' ? (
          <RibbonTextStyle
            open={galleryOpen}
            onToggle={() => setOpenMenu(galleryOpen ? null : galleryKey)}
            onClose={() => setOpenMenu(null)}
          />
        ) : null}
        <RibbonItemGroups
          panelId={panel.id}
          items={items}
          rows={panel.rows}
          openMenu={openMenu}
          setOpenMenu={setOpenMenu}
        />
        {subgroups.map(group => (
          <div key={group.id} className="ribbon-panel__subgroup" aria-label={t(group.titleKey)}>
            <span className="ribbon-panel__subgroup-title">{t(group.titleKey)}</span>
            <div className="ribbon-panel__subgroup-items">
              <RibbonItemGroups
                panelId={group.id}
                items={group.items}
                rows={panel.rows}
                openMenu={openMenu}
                setOpenMenu={setOpenMenu}
              />
            </div>
          </div>
        ))}
        {panel.pending ? <p className="ribbon-panel__pending">{t('ribbon.panel_pending')}</p> : null}
        {openItem ? <VariantMenu item={openItem} onClose={() => setOpenMenu(null)} /> : null}
      </div>
      <footer className="ribbon-panel__title">
        <span>{panelTitle(t, panel)}</span>
        {panel.launcher ? <PanelLauncher panel={panel} /> : null}
      </footer>
    </section>
  );
}

/**
 * Live overflow state of the panel strip.
 *
 * The first answer is deliberately "nothing overflows" (no cue): a cue is only
 * honest once the strip has been measured. `resetKey` is whatever makes the
 * strip render different content — a tab switch or a locale change — and also
 * re-homes the scroll offset, because a new tab must start at its left edge
 * instead of inheriting the previous tab's offset.
 *
 * A ResizeObserver catches window resizes; the scroll listener catches the
 * reader paging the strip; one `requestAnimationFrame` re-measure catches the
 * late layout (web fonts, panel titles) that a synchronous read misses.
 */
export function useRibbonOverflow(panelsRef: React.RefObject<HTMLDivElement | null>, resetKey: string) {
  const [state, setState] = useState<OverflowState>(NO_OVERFLOW);
  useEffect(() => {
    const node = panelsRef.current;
    if (!node) {
      setState(NO_OVERFLOW);
      return undefined;
    }
    node.scrollLeft = 0;
    const measure = () => setState(previous => {
      // Measured against the band (the strip's parent), never against the strip's
      // own narrowed box — see `ribbonBandOverflow`.
      const band = node.parentElement;
      const next = ribbonBandOverflow({
        scrollWidth: node.scrollWidth,
        bandWidth: band ? band.clientWidth : node.clientWidth,
        scrollLeft: node.scrollLeft,
      });
      return sameOverflow(previous, next) ? previous : next;
    });
    measure();
    const frame = typeof requestAnimationFrame === 'function' ? requestAnimationFrame(measure) : 0;
    const observer = typeof ResizeObserver === 'function' ? new ResizeObserver(measure) : null;
    node.addEventListener('scroll', measure, { passive: true });
    window.addEventListener('resize', measure);
    observer?.observe(node);
    return () => {
      if (frame) cancelAnimationFrame(frame);
      node.removeEventListener('scroll', measure);
      window.removeEventListener('resize', measure);
      observer?.disconnect();
    };
  }, [panelsRef, resetKey]);
  return state;
}

/** Page the panel strip one screen-ish step toward `direction`. */
export function pageRibbon(node: HTMLDivElement | null, direction: string) {
  if (!node) return;
  const left = ribbonScrollTarget(node, direction);
  // Smooth paging keeps the reader oriented; the assignment is the plain
  // fallback for an engine without scroll options.
  if (typeof node.scrollTo === 'function') node.scrollTo({ left, behavior: 'smooth' });
  else node.scrollLeft = left;
}

/**
 * One edge cue: a chevron that pages the strip, standing on the band width the
 * strip gave up for it.
 *
 * Rendered only for a side that actually hides content, so a maximised window
 * shows none. It is a real button (focusable, labelled) rather than a decorative
 * gradient, because the reader must be able to *reach* the hidden panels, not
 * just learn that they exist. Its box is the reserved strip only — see
 * `ribbonCueReserve`, which takes that width out of the scroller — so it can
 * never sit on top of a live item.
 */
export function OverflowCue({ side, onPage }: { readonly side: 'start' | 'end'; readonly onPage: () => void }) {
  const { t } = useI18n();
  const label = t(side === 'start' ? 'ribbon.scroll_left' : 'ribbon.scroll_right');
  return (
    <button
      type="button"
      className={`ribbon__overflow is-${side}`}
      aria-label={label}
      title={label}
      onClick={onPage}
    >
      <Icon name={side === 'start' ? 'chevronLeft' : 'chevronRight'} size={16} />
    </button>
  );
}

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
          {tabs.map(entry => (
            <button
              key={entry.id}
              type="button"
              role="tab"
              aria-selected={entry.id === shell.ribbonTab}
              className={[
                'ribbon-tab',
                entry.accent ? 'is-accent' : '',
                entry.contextual ? 'is-contextual' : '',
                entry.id === shell.ribbonTab ? 'is-active' : '',
              ].filter(Boolean).join(' ')}
              onClick={() => { setOpenMenu(null); shell.setRibbonTab(entry.id); }}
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
      {ribbonTabMenu.menu}
    </div>
  );
}
