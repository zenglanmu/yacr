// Domain-gated chrome regions.
//
// The wrappers keep the profile check out of `App.tsx` (which is at the
// file-size gate) and out of `Ribbon`/`CommandLine` (whose hooks must run
// unconditionally). A profile that does not draw a region returns `null`, so the
// region takes no space and the host's CAD partition rect is unaffected.
//
// A `surface: 'menu'` profile (`concept`) renders the slot model's menubar in
// the same top row; `surface: 'domain-ribbon'` (`bim`) renders the registered
// ribbon tabs through the same band geometry. That keeps the app's region order
// unchanged while the band's renderer is chosen by the profile.
import React, { useSyncExternalStore } from 'react';
import { useShell } from '../context.ts';
import { DOMAIN_PROFILES } from './domains.ts';
import { CommandLine } from '../components/CommandLine.tsx';
import { Ribbon } from '../components/Ribbon.tsx';
import { MobileCommandSurface } from '../components/MobileCommandSurface.tsx';
import { DomainMenuBar } from './ui/DomainMenuBar.tsx';
import { DomainRibbonBand } from './ui/DomainRibbonBand.tsx';
import { BimOptionsBar } from './bim/BimOptionsBar.tsx';
import { ConceptTopToolbar } from './concept/ConceptTopToolbar.tsx';
import { ConceptCustomToolbars } from './concept/ConceptCustomToolbars.tsx';
import { withBimContextualTab } from './bim/contextual.ts';
import { useDomainUi } from './ui/use-ui-layout.ts';
import { useRenderedDomain } from './ui/use-domain.ts';
import {
  MECHANICAL_RIBBON_TABS_BY_KIND,
  MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND,
  mechanicalDocumentKind,
} from './mechanical/ribbon.ts';
import type { MechanicalDocumentKind } from './mechanical/ribbon.ts';
import type { OptionsBarPlacement } from './bim/options-bar-model.ts';
import {
  simplifiedInterfaceEnabled,
  subscribeSimplifiedInterface,
} from './mechanical/simplified-interface-store.ts';
// Side-effects: each wired profile registers its own slot data.
import './bim/register.ts';
import './concept/register.ts';
import './mechanical/register.ts';

// Other profiles neither subscribe to nor read the mechanical Simplified
// Interface store; the same no-op pair pattern the menu bar uses keeps every
// hook call unconditional without adding a listener outside the mechanical
// profile.
const NO_SIMPLIFIED_SUBSCRIBE = () => () => undefined;
const NO_SIMPLIFIED_ENABLED = () => false;

/** The ribbon band or menubar, only when the current profile draws one. */
export function DomainRibbon() {
  const shell = useShell();
  // `useRenderedDomain` subscribes to the document-less preview too, so the
  // whole top region matches the rendered interface (the fallback notice names
  // the requested domain) without waiting for a host status poll.
  const domain = useRenderedDomain(shell.status);
  const profile = DOMAIN_PROFILES[domain];
  const layout = useDomainUi(domain);
  const mechanical = domain === 'mechanical';
  // The mechanical CommandManager's Simplified Interface subset is selected
  // over the same band and the same ribbon display store; the mode is only a
  // render choice, never a document property. The hook is unconditional and
  // every other profile keeps the no-op subscription/snapshot pair.
  const simplified = useSyncExternalStore(
    mechanical ? subscribeSimplifiedInterface : NO_SIMPLIFIED_SUBSCRIBE,
    mechanical ? simplifiedInterfaceEnabled : NO_SIMPLIFIED_ENABLED,
    mechanical ? simplifiedInterfaceEnabled : NO_SIMPLIFIED_ENABLED,
  );
  // The host derives the mechanical document context from the authoritative
  // document (`part` / `assembly` / `drawing`); the Simplified Interface falls
  // back to its part set for an absent or unknown token.
  const simplifiedKind = mechanicalDocumentKind(shell.status?.documentKind);
  // The ordinary CommandManager is context-sensitive as well, but an absent or
  // unknown token (older host) keeps the full registered seven-tab set instead
  // of guessing `part`; only the three known tokens select a per-kind set.
  const hostKind = shell.status?.documentKind;
  const ordinaryKind: MechanicalDocumentKind | null =
    hostKind === 'part' || hostKind === 'assembly' || hostKind === 'drawing'
      ? hostKind
      : null;
  if (shell.viewerMode) return null;
  if (profile.surface === 'menu') {
    return <><DomainMenuBar /><ConceptTopToolbar /><ConceptCustomToolbars /></>;
  }
  if (profile.surface === 'domain-ribbon') {
    // A domain-ribbon profile may also register a `menu` slot: the mechanical
    // profile keeps a real menu bar (File/Edit/View/Insert/Tools/Window/Help)
    // **above** its ribbon. The menubar is the same shared renderer and the band
    // is unchanged, so this is one extra row, not a second chrome model.
    // The BIM band appends Revit's selection-time Modify tab; every
    // non-mechanical domain-ribbon profile renders exactly its registered tabs.
    // Only the mechanical CommandManager puts its tab strip below the panel
    // band (its File lives on the menu bar, not in the tabs); the others keep
    // the default `above` placement.
    const registered = domain === 'bim' && layout.ribbon
      ? withBimContextualTab(layout.ribbon, shell.status?.selection)
      : layout.ribbon;
    // The mechanical CommandManager follows the document context: the ordinary
    // band picks the per-kind tab subset, the Simplified Interface swaps in the
    // real simplified tabs, and every other profile and the missing-kind case
    // render the registered ribbon unchanged.
    const normalTabs = mechanical && ordinaryKind !== null
      ? MECHANICAL_RIBBON_TABS_BY_KIND[ordinaryKind]
      : registered;
    const tabs = mechanical && simplified
      ? MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND[simplifiedKind]
      : normalTabs;
    const tabsPosition = domain === 'mechanical' ? 'below' : 'above';
    // A mode or document-kind switch remounts the mechanical band so its local
    // activeId returns to the first non-accent tab (Basic Modeling / Basic
    // Assembly / Basic Drawing Tools on, Features / Assembly / Drawing for the
    // ordinary per-kind sets). Every other case keeps one stable key, so other
    // profiles never remount on a mechanical switch and their selection
    // behaviour is unchanged.
    const bandKey = mechanical
      ? simplified
        ? `mechanical-simplified-${simplifiedKind}`
        : ordinaryKind !== null
          ? `mechanical-${ordinaryKind}-band`
          : 'mechanical-band'
      : 'mechanical-band';
    const band = tabs && tabs.length > 0
      ? <DomainRibbonBand key={bandKey} tabs={tabs} tabsPosition={tabsPosition} showCustomTabs={mechanical && !simplified} />
      : null;
    const menu = layout.menu && layout.menu.length > 0 ? <DomainMenuBar /> : null;
    // The options bar sits directly after the ribbon band (below it in the
    // shell column). Only profiles that register the `optionsBar` slot mount
    // it; other profiles keep the exact band/menu markup they had.
    const optionsBar = layout.optionsBar ? <DomainOptionsBar mount="belowRibbon" /> : null;
    if (!menu) return optionsBar ? <>{band}{optionsBar}</> : band;
    return <>{menu}{band}{optionsBar}</>;
  }
  if (!profile.ribbon) return null;
  return <Ribbon />;
}

/** The typing command line: application-global, so every domain renders it. */
export function DomainCommandLine() {
  return <CommandLine />;
}

/**
 * The profile's options bar, only when the rendered profile registers one.
 *
 * The same component is mounted once below the ribbon (`belowRibbon`) and once
 * above the status bar (`bottom`); the session placement store decides which
 * mount paints, so a right-click toggle moves one strip without duplicating
 * its content or its actions. Profiles without an `optionsBar` slot, the
 * read-only viewer and the compact layout render nothing and take no space.
 */
export function DomainOptionsBar({ mount }: { readonly mount: OptionsBarPlacement }) {
  const shell = useShell();
  const domain = useRenderedDomain(shell.status);
  const layout = useDomainUi(domain);
  const spec = layout.optionsBar;
  if (shell.viewerMode || shell.mobile || spec === undefined) return null;
  if (spec.kind !== 'bimContext') return null;
  return <BimOptionsBar spec={spec} mount={mount} />;
}

/** The compact command surface: application-global, like the docked line. */
export function DomainMobileCommandSurface() {
  return <MobileCommandSurface />;
}
