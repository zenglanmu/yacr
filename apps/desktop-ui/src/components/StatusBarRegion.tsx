// The bottom status-bar slot.
//
// A domain may register its own `statusBar` spec (the BIM profile does, with a
// Revit-style strip). When one is registered this renders that spec; otherwise
// the drafting `StatusBar` stays exactly as it was. The choice is read from the
// **rendered** domain, so the preview/fallback rules match every other domain
// region, and a plugin patch that replaces the spec takes effect on the next
// registry snapshot.
import React from 'react';
import { useShell } from '../context.ts';
import { useRenderedDomain } from '../domains/ui/use-domain.ts';
import { useDomainUi } from '../domains/ui/use-ui-layout.ts';
import { ConceptStatusBar } from './ConceptStatusBar.tsx';
import { DomainStatusBar } from './DomainStatusBar.tsx';
import { StatusBar } from './StatusBar.tsx';

export function StatusBarRegion() {
  const shell = useShell();
  const domain = useRenderedDomain(shell.status);
  const layout = useDomainUi(domain);
  if (domain === 'concept') return <ConceptStatusBar />;
  if (layout.statusBar !== undefined) return <DomainStatusBar spec={layout.statusBar} />;
  return <StatusBar />;
}
