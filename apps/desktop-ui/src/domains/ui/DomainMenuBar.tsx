// The top menu bar slot.
//
// It is the same `RibbonMenuBar` the collapsed drafting ribbon uses, handed the
// current domain's menu model. That keeps one menu renderer (keyboard model,
// placement, refusal copy and dispatch) instead of a second implementation for
// SketchUp-style menus. A profile with no `menu` slot draws nothing.
import React, { useSyncExternalStore } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import { RibbonMenuBar } from '../../components/RibbonMenuBar.tsx';
import { currentDomain, domainStoreSnapshot, subscribeDomainStore } from '../store.ts';
import {
  conceptTrayLayoutSnapshot,
  subscribeConceptTrayLayout,
} from '../concept/tray-layout.ts';
import { conceptTrayMenuLabel } from '../concept/tray-menu.ts';
import { conceptMenuChecked } from '../concept/view-menu-state.ts';
import { mechanicalMenuChecked } from '../mechanical/menu-state.ts';
import {
  subscribeTaskPaneUi,
  taskPaneUiSnapshot,
} from '../mechanical/taskpane-ui-store.ts';
import {
  subscribeHeadsUpVisible,
  headsupVisibleSnapshot,
} from '../mechanical/headsup-visible-store.ts';
import {
  subscribeSimplifiedInterface,
  simplifiedInterfaceSnapshot,
} from '../mechanical/simplified-interface-store.ts';
import {
  EMPTY_CONCEPT_SHORTCUT_OVERRIDES,
  itemShortcutLabel,
  shortcutOverridesSnapshot,
  subscribeConceptShortcuts,
} from '../concept/shortcut-overrides.ts';
import type { ConceptShortcutOverrides } from '../concept/shortcut-overrides.ts';
import type { RibbonItem } from '../../ribbon/ribbon-model.ts';
import { useDomainUi } from './use-ui-layout.ts';
import {
  ribbonDisplaySnapshot,
  subscribeRibbonDisplay,
} from './ribbon-display-store.ts';

// Other profiles neither read nor subscribe to the concept shortcut overlay.
const NO_SHORTCUT_SUBSCRIBE = () => () => undefined;
const NO_SHORTCUT_SNAPSHOT = () => EMPTY_CONCEPT_SHORTCUT_OVERRIDES;
// Other profiles neither read nor subscribe to the mechanical View stores.
const NO_MECHANICAL_SUBSCRIBE = () => () => undefined;
const NO_MECHANICAL_SNAPSHOT = () => null;

/**
 * The concept menu's shortcut-hint resolver: the live binding's display label
 * for the row's real command, and nothing for rows without a command or an
 * active binding.
 */
function conceptMenuShortcut(
  overrides: ConceptShortcutOverrides,
): (item: RibbonItem) => string | undefined {
  return item => itemShortcutLabel(overrides, item);
}

export function DomainMenuBar() {
  const shell = useShell();
  const { t } = useI18n();
  const domain = currentDomain(shell.status);
  const layout = useDomainUi(domain);
  const mechanical = domain === 'mechanical';
  // The Default Tray submenu's checkmarks read the live chrome-local stores:
  // one for the tray's Show/Hide state, one for each panel's visibility. The
  // external-store subscriptions re-render the bar (and the open menu's
  // aria-checked rows) the moment either store changes, never a local mirror.
  useSyncExternalStore(subscribeDomainStore, domainStoreSnapshot, domainStoreSnapshot);
  useSyncExternalStore(subscribeConceptTrayLayout, conceptTrayLayoutSnapshot, conceptTrayLayoutSnapshot);
  // The mechanical View rows read the Task Pane and CommandManager session
  // stores the same way: the bar re-renders (and the open menu's checked rows
  // follow) the moment either toggle changes, never from a local mirror. The
  // tray row reads the domain store subscribed above, and the grid row reads
  // the host status handed to the resolver on each render. Other profiles keep
  // a no-op subscription and a constant snapshot.
  useSyncExternalStore(
    mechanical ? subscribeTaskPaneUi : NO_MECHANICAL_SUBSCRIBE,
    mechanical ? taskPaneUiSnapshot : NO_MECHANICAL_SNAPSHOT,
    mechanical ? taskPaneUiSnapshot : NO_MECHANICAL_SNAPSHOT,
  );
  useSyncExternalStore(
    mechanical ? subscribeRibbonDisplay : NO_MECHANICAL_SUBSCRIBE,
    mechanical ? ribbonDisplaySnapshot : NO_MECHANICAL_SNAPSHOT,
    mechanical ? ribbonDisplaySnapshot : NO_MECHANICAL_SNAPSHOT,
  );
  useSyncExternalStore(
    mechanical ? subscribeHeadsUpVisible : NO_MECHANICAL_SUBSCRIBE,
    mechanical ? headsupVisibleSnapshot : NO_MECHANICAL_SNAPSHOT,
    mechanical ? headsupVisibleSnapshot : NO_MECHANICAL_SNAPSHOT,
  );
  useSyncExternalStore(
    mechanical ? subscribeSimplifiedInterface : NO_MECHANICAL_SUBSCRIBE,
    mechanical ? simplifiedInterfaceSnapshot : NO_MECHANICAL_SNAPSHOT,
    mechanical ? simplifiedInterfaceSnapshot : NO_MECHANICAL_SNAPSHOT,
  );
  // The same live-store rule for shortcut hints: editing a binding re-renders
  // the bar (and an open menu's hint column) instead of leaving a stale label.
  const overrides = useSyncExternalStore(
    domain === 'concept' ? subscribeConceptShortcuts : NO_SHORTCUT_SUBSCRIBE,
    domain === 'concept' ? shortcutOverridesSnapshot : NO_SHORTCUT_SNAPSHOT,
    domain === 'concept' ? shortcutOverridesSnapshot : NO_SHORTCUT_SNAPSHOT,
  );
  // The View menu's GRID and UCSICON rows read the live host status (the
  // display-grid switch and the UCS-icon flag); the Default Tray rows keep
  // their chrome-local stores. The shell context re-renders this bar on every
  // status update, so the resolver closes over the render's current status and
  // the open menu's aria-checked rows follow it without a local mirror. The
  // mechanical resolver receives the same live status for its Grid row.
  const conceptChecked = domain === 'concept'
    ? (item: RibbonItem) => conceptMenuChecked(item, shell.status)
    : undefined;
  const mechanicalChecked = domain === 'mechanical'
    ? (item: RibbonItem) => mechanicalMenuChecked(item, shell.status)
    : undefined;
  // The mechanical menu row carries the application identity instead of the
  // title row's duplicate mark. The brand is the `app.title` prefix; the
  // shared renderer stays untouched and other profiles render no brand here.
  const brand = mechanical ? t('app.title').split(' — ')[0] : '';
  if (!layout.menu || layout.menu.length === 0) return null;
  return (
    <div className="domain-menubar" data-domain-menu={domain}>
      {mechanical ? (
        <div className="domain-menubar__brand">
          <Icon name="app" size={20} />
          <span className="domain-menubar__brand-label">{brand}</span>
        </div>
      ) : null}
      <RibbonMenuBar
        tabs={layout.menu}
        showExpand={false}
        labelKey="domain.menu_label"
        menuChecked={domain === 'mechanical' ? mechanicalChecked : conceptChecked}
        menuShortcut={domain === 'concept' ? conceptMenuShortcut(overrides) : undefined}
        menuLabel={domain === 'concept' ? conceptTrayMenuLabel(t) : undefined}
      />
    </div>
  );
}
