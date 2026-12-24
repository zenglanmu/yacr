// The mechanical Task Pane: a narrow icon bar over the right edge of the
// graphics area.
//
// It is an overlay sibling of `.native-input`: absolute, out of flow, and
// pointer-transparent outside its own buttons, so the CAD partition keeps its
// rectangle and every press that misses a button. Eight real entries are offered
// (view palette, appearance, properties, parameters, file info, options,
// action recorder, diagnostics); an entry is active only when the shared
// manager store is on the panel it selects, while the five action entries
// report no active state. A session-local toggle collapses the bar to a single
// expand button on the right edge without persisting anything. The component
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
import {
  MECHANICAL_TASKPANE_ENTRIES,
  activeTaskPaneEntry,
  runTaskPaneEntry,
} from './taskpane.ts';
import './mechanical-taskpane.css';

export function MechanicalTaskPane() {
  const { t } = useI18n();
  const shell = useShell();
  // Session-local presentation state: collapsing the bar is never persisted.
  const [collapsed, setCollapsed] = useState(false);
  // The active manager is chrome state read from the shared store. The hook is
  // unconditional and runs before any early return.
  const manager = useSyncExternalStore(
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
  const active = activeTaskPaneEntry(manager.active);
  return (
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
        onClick={() => setCollapsed(open => !open)}
      >
        <Icon name={collapsed ? 'chevronRight' : 'chevronLeft'} size={20} />
      </button>
      {!collapsed && (
        <div className="sw-taskpane__entries">
          {MECHANICAL_TASKPANE_ENTRIES.map(entry => {
            const pressed = entry.kind === 'manager' ? active === entry.id : undefined;
            return (
              <button
                key={entry.id}
                type="button"
                className={['sw-taskpane__button', pressed === true ? 'is-active' : ''].filter(Boolean).join(' ')}
                title={t(entry.labelKey)}
                aria-label={t(entry.labelKey)}
                aria-pressed={pressed}
                onClick={() => runTaskPaneEntry(entry.id, shell)}
              >
                <Icon name={entry.icon} size={20} />
              </button>
            );
          })}
        </div>
      )}
    </div>
  );
}
