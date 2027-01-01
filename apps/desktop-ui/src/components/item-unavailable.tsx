// Split out of `Ribbon.tsx` (piece 2) to keep both files within the 500-line gate.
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
  HATCH_GAP_TOLERANCE_ACTION,
  HATCH_PATTERN_PALETTE_ACTION,
  contextualHatchCreationTab,
} from '../ribbon/contextual-hatch-create.ts';
import {
  HatchPatternPaletteHost,
  openHatchPatternPalette,
} from './HatchPatternPaletteDialog.tsx';
import { openHatchGapTolerance } from './HatchGapToleranceDialog.tsx';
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
  if (item.action === HATCH_GAP_TOLERANCE_ACTION) {
    openHatchGapTolerance();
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
  const title = panelTitle(t, panel);
  return (
    <section className="ribbon-panel" aria-label={title}>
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
          <div key={group.id} className="ribbon-panel__subgroup" role="group" aria-label={t(group.titleKey)}>
            <span className="ribbon-panel__subgroup-title" title={t(group.titleKey)}>{t(group.titleKey)}</span>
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
        <span title={title}>{title}</span>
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
export { ItemButton, NO_OVERFLOW, PanelItem, PanelLauncher, RibbonItemGroups, VariantMenu, itemGroups };
export type { OverflowState, PanelItemProps, PanelProps, UnavailableItem };
