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
import React from 'react';
import { useShell } from '../context.ts';
import { DOMAIN_PROFILES } from './domains.ts';
import { CommandLine } from '../components/CommandLine.tsx';
import { Ribbon } from '../components/Ribbon.tsx';
import { MobileCommandSurface } from '../components/MobileCommandSurface.tsx';
import { DomainMenuBar } from './ui/DomainMenuBar.tsx';
import { DomainRibbonBand } from './ui/DomainRibbonBand.tsx';
import { ConceptTopToolbar } from './concept/ConceptTopToolbar.tsx';
import { ConceptCustomToolbars } from './concept/ConceptCustomToolbars.tsx';
import { withBimContextualTab } from './bim/contextual.ts';
import { useDomainUi } from './ui/use-ui-layout.ts';
import { useRenderedDomain } from './ui/use-domain.ts';
// Side-effects: each wired profile registers its own slot data.
import './bim/register.ts';
import './concept/register.ts';
import './mechanical/register.ts';

/** The ribbon band or menubar, only when the current profile draws one. */
export function DomainRibbon() {
  const shell = useShell();
  // `useRenderedDomain` subscribes to the document-less preview too, so the
  // whole top region matches the rendered interface (the fallback notice names
  // the requested domain) without waiting for a host status poll.
  if (shell.viewerMode) return null;
  const domain = useRenderedDomain(shell.status);
  const profile = DOMAIN_PROFILES[domain];
  const layout = useDomainUi(domain);
  if (profile.surface === 'menu') {
    return <><DomainMenuBar /><ConceptTopToolbar /><ConceptCustomToolbars /></>;
  }
  if (profile.surface === 'domain-ribbon') {
    // A domain-ribbon profile may also register a `menu` slot: the mechanical
    // profile keeps a real menu bar (File/Edit/View/Insert/Tools/Window/Help)
    // **above** its ribbon. The menubar is the same shared renderer and the band
    // is unchanged, so this is one extra row, not a second chrome model.
    // The BIM band appends Revit's selection-time Modify tab; every other
    // domain-ribbon profile renders exactly its registered tabs. Only the
    // mechanical CommandManager puts its tab strip below the panel band (its
    // File lives on the menu bar, not in the tabs); the others keep the
    // default `above` placement.
    const tabs = domain === 'bim' && layout.ribbon
      ? withBimContextualTab(layout.ribbon, shell.status?.selection)
      : layout.ribbon;
    const tabsPosition = domain === 'mechanical' ? 'below' : 'above';
    const band = tabs && tabs.length > 0
      ? <DomainRibbonBand tabs={tabs} tabsPosition={tabsPosition} />
      : null;
    const menu = layout.menu && layout.menu.length > 0 ? <DomainMenuBar /> : null;
    if (!menu) return band;
    return <>{menu}{band}</>;
  }
  if (!profile.ribbon) return null;
  return <Ribbon />;
}

/** The typing command line: application-global, so every domain renders it. */
export function DomainCommandLine() {
  return <CommandLine />;
}

/** The compact command surface: application-global, like the docked line. */
export function DomainMobileCommandSurface() {
  return <MobileCommandSurface />;
}
