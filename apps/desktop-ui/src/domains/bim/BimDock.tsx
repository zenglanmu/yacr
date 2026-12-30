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
// state, the browser search/tab/keyboard/zoom state are chrome-local
// `useState`; no geometry, no document state and no second data source is
// created here.
import { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import type { ReactNode } from 'react';
import { useI18n } from '../../context.ts';
import { clearFocusedTrayPanel, domainStoreSnapshot, subscribeDomainStore, toggleTray } from '../store.ts';
import type { TrayPanel } from '../ui/slots.ts';
import './dock.css';
import { BimPropertiesBody, Palette } from './properties-body.tsx';
import { BimBrowserBody } from './project-browser.tsx';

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
  // A click expands the panel in place; scroll it into view after the open
  // state commits so a panel near the bottom of the bounded strip does not
  // grow below the visible fold.
  useEffect(() => {
    if (!open) return;
    details.current?.scrollIntoView({ block: 'nearest' });
  }, [open]);
  const title = panel.title ?? t(panel.titleKey);
  return (
    <details
      ref={details}
      className="bim-dock__more-panel"
      open={open}
      onToggle={event => setOpen(event.currentTarget.open)}
    >
      <summary
        className="bim-dock__more-summary"
        aria-expanded={open}
        title={title}
      >
        <span className="bim-dock__more-title">{title}</span>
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
export { BimBrowserBody } from './project-browser.tsx';
export { BimPropertiesBody } from './properties-body.tsx';
