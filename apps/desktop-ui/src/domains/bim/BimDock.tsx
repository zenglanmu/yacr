// The BIM application domain's left dock: Revit's two stacked palettes
// (Properties and Project Browser) above the profile's remaining tray panels.
//
// The dock is presentation only. Properties reads the host's real
// `cad_status.selection` rows (grouped by `row.group`), and the Project Browser
// is built from the host's own layout/block/group/reference/family blocks. A tree
// row may send `cad_select_entities` only when the host reported an exact entity
// id (the group member leaves), or through the imported-type query helper (the
// family type children); every other row is informational. The schedule leaf
// opens the live component schedule panel (the same `cad_bim_query` answer),
// never an invented table.
//
// The two palettes own their title bars and collapse chevrons. Expand/collapse
// state and the browser search are chrome-local `useState`; no geometry, no
// document state and no second data source is created here.
import { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import type { ReactNode } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import type { IconName } from '../../icons.tsx';
import type { Translator } from '../../i18n.ts';
import { invoke } from '../../host/invoke.ts';
import { selectBimEntities } from '../../bim/selection.ts';
import { selectBimFamilyType } from '../../bim/family-select.ts';
import { familySelectErrorText } from './family-model.ts';
import { clearFocusedTrayPanel, domainStoreSnapshot, focusTrayPanel, subscribeDomainStore, toggleTray } from '../store.ts';
import { BIM_ACTION } from '../../ribbon/bim-panel.ts';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';
import { propertyGroupLabel, propertyRowLabel } from '../../properties/property-labels.ts';
import type { CadSelection } from '../../cad/cad-status.ts';
import type { TrayPanel } from '../ui/slots.ts';
import {
  EMPTY_VALUE,
  browserNodeLabel,
  buildBrowserTree,
  filterBrowserTree,
  groupSelectionRows,
  selectionValue,
} from './dock-model.ts';
import type {
  BrowserHostStatus,
  BrowserNode,
  BrowserNodeKind,
  BrowserSection,
} from './dock-model.ts';
import './dock.css';
import { BimBrowserBody, BimPropertiesBody, BrowserNodeRow, BrowserSectionView, Palette, TypeSelector, nodeIcon, nodeMeta, sectionIcon } from "./properties-body.tsx";
import type { NodeRowProps, SectionViewProps } from "./properties-body.tsx";

/** One remaining tray panel, collapsed by default, rendered by the shared Body. */
function MorePanel({
  panel,
  renderPanel,
}: {
  readonly panel: TrayPanel;
  readonly renderPanel: (panel: TrayPanel) => ReactNode;
}) {
  const { t } = useI18n();
  const [open, setOpen] = useState(false);
  const details = useRef<HTMLDetailsElement>(null);
  const focused = useSyncExternalStore(
    subscribeDomainStore,
    () => domainStoreSnapshot().focusedPanel,
    () => domainStoreSnapshot().focusedPanel,
  );
  // A project-browser leaf can name this panel (`focusTrayPanel`); open it and
  // scroll it into view, then consume the request. The body mounts only when
  // open, so a collapsed schedule does not issue a query on every domain load.
  useEffect(() => {
    if (focused !== panel.id) return;
    setOpen(true);
    details.current?.scrollIntoView({ block: 'nearest' });
    clearFocusedTrayPanel();
  }, [focused, panel.id]);
  return (
    <details
      ref={details}
      className="bim-dock__more-panel"
      open={open}
      onToggle={event => setOpen(event.currentTarget.open)}
    >
      <summary className="bim-dock__more-summary">
        {panel.title ?? t(panel.titleKey)}
      </summary>
      {open ? <div className="bim-dock__more-body">{renderPanel(panel)}</div> : null}
    </details>
  );
}

export interface BimDockProps {
  /** The remaining registered BIM panels (the two palettes are removed). */
  readonly panels: readonly TrayPanel[];
  /** The shared tray-body dispatcher, so this file does not import it back. */
  readonly renderPanel: (panel: TrayPanel) => ReactNode;
}

/**
 * The complete BIM left dock.
 *
 * The Properties and Project Browser palettes fill the dock's top area; the
 * profile's other registered panels (Visibility/Graphics, BIM Browse, Schedules,
 * Instructor) stay available below them, collapsed by default, through the same
 * `Body` renderer the generic tray uses. There are no resize handles: the dock
 * is a flex column, exactly like the generic tray, so the CAD partition rect is
 * unchanged.
 */
export function BimDock({ panels, renderPanel }: BimDockProps) {
  const { t } = useI18n();
  const [collapsed, setCollapsed] = useState<ReadonlySet<string>>(() => new Set<string>());
  const open = (id: string) => !collapsed.has(id);
  const toggle = (id: string) => {
    setCollapsed(previous => {
      const next = new Set(previous);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };
  return (
    <aside className="concept-tray concept-tray--left bim-dock" aria-label={t('domain.tray_label')}>
      <div className="bim-dock__palettes">
        <Palette
          id="properties"
          titleKey="bim.panel.properties"
          open={open('properties')}
          onToggle={toggle}
          onClose={toggleTray}
        >
          <BimPropertiesBody />
        </Palette>
        <Palette
          id="browser"
          titleKey="bim.panel.project_browser"
          open={open('browser')}
          onToggle={toggle}
        >
          <BimBrowserBody />
        </Palette>
      </div>
      {panels.length > 0 ? (
        <div className="bim-dock__more" aria-label={t('domain.tray_label')}>
          {panels.map(panel => (
            <MorePanel key={panel.id} panel={panel} renderPanel={renderPanel} />
          ))}
        </div>
      ) : null}
    </aside>
  );
}
export { BimBrowserBody, BimPropertiesBody } from "./properties-body.tsx";
