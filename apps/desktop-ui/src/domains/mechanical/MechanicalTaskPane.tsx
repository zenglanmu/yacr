// The mechanical Task Pane: a narrow icon bar over the right edge of the
// graphics area plus its local content drawer.
//
// It is an overlay sibling of `.native-input`: absolute, out of flow, and
// pointer-transparent outside its own buttons/drawer, so the CAD partition keeps
// its rectangle and every press that misses the pane. Eight real entries are
// offered (view palette, appearance, properties, parameters, file info, options,
// action recorder, diagnostics). The first four open a real content drawer to
// the left of the icon bar and reuse the shipped ViewPaletteBody, MaterialsBody,
// EntityInfoBody and ParamsPanel components; clicking the same entry again
// closes it and another content entry switches it. The four action entries keep
// forwarding their shared shell actions and leave the drawer as it was. A
// content entry is pressed only while its content is open; action entries are
// never pressed.
// A session-local toggle collapses the bar to a single expand button on the
// right edge (closing the drawer) without persisting anything. The component
// gates itself on the rendered mechanical profile, desktop layout, non-viewer
// carrier and a visible document.
import { useState, useSyncExternalStore } from 'react';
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
import {
  MECHANICAL_TASKPANE_ENTRIES,
  runTaskPaneEntry,
  taskPaneClick,
} from './taskpane.ts';
import type { TaskPaneContentId, TaskPaneEntry } from './taskpane.ts';
import './mechanical-taskpane.css';

export function MechanicalTaskPane() {
  const { t } = useI18n();
  const shell = useShell();
  // Session-local presentation state: collapsing the bar and the open content
  // panel are never persisted.
  const [collapsed, setCollapsed] = useState(false);
  const [openContent, setOpenContent] = useState<TaskPaneContentId | null>(null);
  // The shared manager store stays subscribed unconditionally; the left manager
  // remains its own surface while the Task Pane's drawer state is local. The
  // hook runs before any early return.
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
  const onToggleCollapsed = () => {
    if (!collapsed) setOpenContent(null);
    setCollapsed(open => !open);
  };
  return (
    <>
      <div
        className={['sw-taskpane', collapsed ? 'is-collapsed' : ''].filter(Boolean).join(' ')}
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
          <Icon name={collapsed ? 'chevronRight' : 'chevronLeft'} size={20} />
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
                  <Icon name={entry.icon} size={20} />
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
            ) : (
              <EntityInfoBody />
            )}
          </div>
        </aside>
      ) : null}
    </>
  );
}
