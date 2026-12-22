// The top menu bar slot.
//
// It is the same `RibbonMenuBar` the collapsed drafting ribbon uses, handed the
// current domain's menu model. That keeps one menu renderer (keyboard model,
// placement, refusal copy and dispatch) instead of a second implementation for
// SketchUp-style menus. A profile with no `menu` slot draws nothing.
import React, { useSyncExternalStore } from 'react';
import { useShell } from '../../context.ts';
import { RibbonMenuBar } from '../../components/RibbonMenuBar.tsx';
import { currentDomain, domainStoreSnapshot, subscribeDomainStore } from '../store.ts';
import {
  conceptTrayLayoutSnapshot,
  subscribeConceptTrayLayout,
} from '../concept/tray-layout.ts';
import { conceptTrayMenuChecked } from '../concept/tray-menu.ts';
import { useDomainUi } from './use-ui-layout.ts';

export function DomainMenuBar() {
  const shell = useShell();
  const domain = currentDomain(shell.status);
  const layout = useDomainUi(domain);
  // The Default Tray submenu's checkmarks read the live chrome-local stores:
  // one for the tray's Show/Hide state, one for each panel's visibility. The
  // external-store subscriptions re-render the bar (and the open menu's
  // aria-checked rows) the moment either store changes, never a local mirror.
  useSyncExternalStore(subscribeDomainStore, domainStoreSnapshot, domainStoreSnapshot);
  useSyncExternalStore(subscribeConceptTrayLayout, conceptTrayLayoutSnapshot, conceptTrayLayoutSnapshot);
  if (!layout.menu || layout.menu.length === 0) return null;
  return (
    <div className="domain-menubar" data-domain-menu={domain}>
      <RibbonMenuBar
        tabs={layout.menu}
        showExpand={false}
        labelKey="domain.menu_label"
        menuChecked={domain === 'concept' ? conceptTrayMenuChecked : undefined}
      />
    </div>
  );
}
