// The mechanical Task Pane: a real docked column on the right side of the
// workspace row, ordered left to right as icon rail then content drawer.
//
// `.sw-taskpane-dock` is a flex child of `.workspace` (after the drawing area,
// before the right-hand trays), so an open drawer takes layout width and the
// canvas — together with the ViewCube it carries — narrows instead of being
// covered. The dock reaches the window's right edge (no `--navrail-w` strip is
// reserved there), so the 350px drawer sits flush. A 52px top inset in the dock
// instead keeps the rail and drawer below the floating top-right domain
// switcher chip (`.navdock`), which paints over the dock's top band.
//
// Eight real entries are offered (view palette, appearance, properties,
// parameters, file info, options, action recorder, diagnostics). Seven open a
// real content drawer to the right of the icon rail and reuse the shipped
// ViewPaletteBody, MaterialsBody, EntityInfoBody, ParamsPanel, FileInfoPalette,
// ActionRecorderPanel and DiagnosticsPalette components; clicking the same
// entry again closes it and another content entry switches it. Only the options
// entry keeps forwarding its shared shell action and leaves the drawer as it
// was. A content entry is pressed only while its content is open; action
// entries are never pressed.
// The collapsed/expanded toggle and the open content panel live in the
// chrome-local session store, so a domain switch or remount keeps them for the
// session without persisting anything. The component gates itself on the
// rendered mechanical profile, desktop layout, non-viewer carrier and a
// visible document.
import { useSyncExternalStore } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { renderedDomain } from '../store.ts';
import {
  mechanicalManagerSnapshot,
  subscribeMechanicalManager,
} from './manager-store.ts';
import { ViewPaletteBody } from '../drawing/ViewPalette.tsx';
import { MaterialsBody } from '../concept/MaterialsPanel.tsx';
import { EntityInfoBody } from '../ui/tray-bodies.tsx';
import { ParamsPanel } from '../../components/ParamsPanel.tsx';
import { FileInfoPalette } from '../../components/FileInfoPalette.tsx';
import { ActionRecorderPanel } from '../../components/ActionRecorderPanel.tsx';
import { DiagnosticsPalette } from '../../components/DiagnosticsPalette.tsx';
import {
  MECHANICAL_TASKPANE_ENTRIES,
  runTaskPaneEntry,
  taskPaneClick,
} from './taskpane.ts';
import type { TaskPaneEntry } from './taskpane.ts';
import {
  setOpenContent,
  subscribeTaskPaneUi,
  taskPaneUiSnapshot,
  toggleCollapsed,
} from './taskpane-ui-store.ts';
import './mechanical-taskpane.css';

export function MechanicalTaskPane() {
  const { t } = useI18n();
  const shell = useShell();
  // Session-local presentation state from the shared store: collapsing the bar
  // and the open content panel are never persisted and survive a remount.
  const { collapsed, openContent } = useSyncExternalStore(
    subscribeTaskPaneUi,
    taskPaneUiSnapshot,
    taskPaneUiSnapshot,
  );
  // The shared manager store stays subscribed unconditionally; the left manager
  // remains its own surface while the Task Pane's drawer state lives in the
  // session store. Both hooks run before any early return.
  useSyncExternalStore(
    subscribeMechanicalManager,
    mechanicalManagerSnapshot,
    mechanicalManagerSnapshot,
  );
  if (
    renderedDomain(shell.status) !== 'mechanical'
    || shell.mobile
    || shell.viewerMode
    || !shell.documentVisible
  ) {
    return null;
  }
  const openEntry = openContent === null
    ? null
    : MECHANICAL_TASKPANE_ENTRIES.find(
      entry => entry.kind === 'content' && entry.content === openContent,
    ) ?? null;
  const onEntryClick = (entry: TaskPaneEntry) => {
    const outcome = taskPaneClick(openContent, entry.id);
    setOpenContent(outcome.content);
    if (outcome.run) runTaskPaneEntry(entry.id, shell);
  };
  const onToggleCollapsed = () => toggleCollapsed();
  return (
    <div className={['sw-taskpane-dock', collapsed ? 'is-collapsed' : ''].filter(Boolean).join(' ')}>
      <div
        className="sw-taskpane"
        role="toolbar"
        aria-label={t('mechanical.taskpane.label')}
        aria-orientation="vertical"
      >
        <button
          type="button"
          className="sw-taskpane__button sw-taskpane__toggle"
          title={t(collapsed ? 'mechanical.taskpane.expand' : 'mechanical.taskpane.collapse')}
          aria-label={t(collapsed ? 'mechanical.taskpane.expand' : 'mechanical.taskpane.collapse')}
          aria-expanded={!collapsed}
          onClick={onToggleCollapsed}
        >
          <Icon name={collapsed ? 'chevronRight' : 'chevronLeft'} size={18} />
        </button>
        {!collapsed && (
          <div className="sw-taskpane__entries">
            {MECHANICAL_TASKPANE_ENTRIES.map(entry => {
              const pressed = entry.kind === 'content'
                ? openContent === entry.content
                : undefined;
              return (
                <button
                  key={entry.id}
                  type="button"
                  className={['sw-taskpane__button', pressed === true ? 'is-active' : ''].filter(Boolean).join(' ')}
                  title={t(entry.labelKey)}
                  aria-label={t(entry.labelKey)}
                  aria-pressed={pressed}
                  onClick={() => onEntryClick(entry)}
                >
                  <Icon name={entry.icon} size={18} />
                </button>
              );
            })}
          </div>
        )}
      </div>
      {!collapsed && openEntry !== null ? (
        <aside
          className="sw-taskpane__drawer"
          aria-label={t(openEntry.labelKey)}
        >
          <div className="sw-taskpane__drawer-head">
            <span className="sw-taskpane__drawer-title">{t(openEntry.labelKey)}</span>
            <button
              type="button"
              className="sw-taskpane__drawer-close"
              title={t('layers.close')}
              aria-label={t('layers.close')}
              onClick={() => setOpenContent(null)}
            >
              <Icon name="close" size={14} />
            </button>
          </div>
          <div className="sw-taskpane__drawer-body">
            {openContent === 'view_palette' ? (
              <ViewPaletteBody />
            ) : openContent === 'appearance' ? (
              <div className="concept-tray--default sw-taskpane__drawer-panel">
                <div className="concept-tray__body">
                  <MaterialsBody />
                </div>
              </div>
            ) : openContent === 'parameters' ? (
              <ParamsPanel />
            ) : openContent === 'fileinfo' ? (
              <FileInfoPalette />
            ) : openContent === 'action_recorder' ? (
              <ActionRecorderPanel />
            ) : openContent === 'diagnostics' ? (
              <DiagnosticsPalette />
            ) : (
              <EntityInfoBody />
            )}
          </div>
        </aside>
      ) : null}
    </div>
  );
}
