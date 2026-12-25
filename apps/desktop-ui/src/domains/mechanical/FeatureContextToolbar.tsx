// The selected FeatureManager feature row's floating context toolbar.
//
// The row's right-click menu already owns six real actions. This component is
// a compact horizontal presentation of that same model beside the selected row
// (SolidWorks' context toolbar): every icon, key and enabled rule comes from
// `buildFeatureMenu`, and a click runs through the tree's existing dispatch
// path — the PropertyManager edit for `feature.edit`, the shared command
// funnel for the command items. It opens no menu of its own, never changes the
// selection, and never steals focus when it appears. A read-only label in
// front of the buttons names the feature the strip acts on; an unknown token
// shows the raw token instead of a guessed name.
//
// A trailing More button hands the row and its own screen anchor to the tree
// through `onMore`; the tree opens the same shared feature menu beside the
// button, so the toolbar carries no second menu model and no second dispatch
// path.
//
// The toolbar is portalled to `document.body` and positioned `fixed`, so the
// tree row layout is untouched and the toolbar's buttons are the only surface
// that intercepts pointer input. The tree hides it while a context menu is
// open; the component hides itself when the row is out of view or filtered out.
// The persisted preference `showOnSelection` (context-toolbar-store) hides the
// toolbar without touching the tree's selection, right-click menu or More menu.
import React, { useCallback, useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../../icons.tsx';
import { useI18n } from '../../context.ts';
import type { ContextMenuItem } from '../../commands/context-menu.ts';
import type { MechanicalRow } from './tree.ts';
import {
  featureToolbarLabelKey,
  featureToolbarItems,
  featureToolbarVisible,
  placeFeatureToolbar,
} from './feature-toolbar.ts';
import {
  contextToolbarSnapshot,
  subscribeContextToolbar,
} from './context-toolbar-store.ts';
import type { FeatureToolbarMenuAnchor, ToolbarPoint, ToolbarRect } from './feature-toolbar.ts';

export interface FeatureContextToolbarProps {
  /** The selected feature row. */
  readonly row: MechanicalRow;
  /** The row's stable `data-row-key`, used to find its real DOM rectangle. */
  readonly rowKey: string;
  /** The tree list that owns the row nodes. */
  readonly listRef: React.RefObject<HTMLUListElement | null>;
  /** Changes when the visible rows are re-filtered or reloaded. */
  readonly layoutKey: string;
  /** The tree hides the toolbar while a context menu or rollback menu is open. */
  readonly hidden: boolean;
  /** Run one menu item for this row through the tree's existing dispatch. */
  readonly onRun: (item: ContextMenuItem, row: MechanicalRow) => void;
  /**
   * Open the row's shared feature menu (the same six-item right-click menu)
   * beside the More button. The tree owns the menu state and its one dispatch
   * path; this component never builds or opens a menu of its own.
   */
  readonly onMore: (row: MechanicalRow, anchor: FeatureToolbarMenuAnchor) => void;
}

export function FeatureContextToolbar({
  row,
  rowKey,
  listRef,
  layoutKey,
  hidden: hiddenByMenu,
  onRun,
  onMore,
}: FeatureContextToolbarProps) {
  const { t } = useI18n();
  const { showOnSelection } = useSyncExternalStore(
    subscribeContextToolbar,
    contextToolbarSnapshot,
    contextToolbarSnapshot,
  );
  // One gate for measurement, listeners, placement and rendering: a menu/rollback
  // menu open or the persisted preference off hides the toolbar and cleans up.
  const hidden = hiddenByMenu || !showOnSelection;
  const rootRef = useRef<HTMLDivElement | null>(null);
  const [anchor, setAnchor] = useState<ToolbarRect | null>(null);
  const [placed, setPlaced] = useState<ToolbarPoint | null>(null);
  const items = featureToolbarItems(row);
  const labelKey = featureToolbarLabelKey(row);
  const labelText = labelKey === null ? row.token : t(labelKey);

  const measureAnchor = useCallback(() => {
    if (hidden) {
      setAnchor(null);
      return;
    }
    const list = listRef.current;
    if (list === null) {
      setAnchor(null);
      return;
    }
    for (const node of list.querySelectorAll<HTMLElement>('[data-row-key]')) {
      if (node.getAttribute('data-row-key') !== rowKey) continue;
      const rect = node.getBoundingClientRect();
      setAnchor({ left: rect.left, top: rect.top, right: rect.right, bottom: rect.bottom });
      return;
    }
    // A filtered-out or unmounted row has no node: hide the toolbar.
    setAnchor(null);
  }, [hidden, listRef, rowKey]);

  // Measure after the row's own layout is committed, and again when the
  // filtered/reloaded row set shifts it. Selection changes remount the
  // component (the tree keys it by the selected row key).
  useLayoutEffect(() => {
    measureAnchor();
  }, [measureAnchor, layoutKey, row]);

  // Scroll (the tree list and the window, capture phase) and window resizes
  // move the row under a fixed toolbar. Re-measure on each; a row that left the
  // viewport makes the placement effect hide the toolbar. The listeners exist
  // only while the toolbar is visible and are removed on cleanup.
  useEffect(() => {
    if (hidden) return undefined;
    const onViewportChange = () => measureAnchor();
    window.addEventListener('resize', onViewportChange);
    window.addEventListener('scroll', onViewportChange, true);
    return () => {
      window.removeEventListener('resize', onViewportChange);
      window.removeEventListener('scroll', onViewportChange, true);
    };
  }, [hidden, measureAnchor]);

  // Measure the toolbar itself (it is rendered hidden until placed) and clamp
  // it beside the row with the pure placement rule.
  useLayoutEffect(() => {
    const node = rootRef.current;
    if (hidden || anchor === null || node === null) {
      setPlaced(null);
      return;
    }
    const rect = node.getBoundingClientRect();
    const viewport = { width: window.innerWidth, height: window.innerHeight };
    if (!featureToolbarVisible(anchor, viewport)) {
      setPlaced(null);
      return;
    }
    setPlaced(placeFeatureToolbar(anchor, { width: rect.width, height: rect.height }, viewport));
  }, [hidden, anchor, layoutKey, row, t]);

  if (hidden || anchor === null || typeof document === 'undefined') return null;

  return createPortal(
    <div
      ref={rootRef}
      className={`sw-feature-toolbar${placed === null ? ' is-unplaced' : ''}`}
      role="toolbar"
      aria-label={t('mechanical.tree.menu.label')}
      style={{ left: `${placed?.left ?? 0}px`, top: `${placed?.top ?? 0}px` }}
      data-feature-context-toolbar=""
    >
      <span
        className="sw-feature-toolbar__label"
        title={labelText}
        aria-label={labelText}
        data-feature-toolbar-label=""
      >
        {labelText}
      </span>
      {items.map(item => {
        const enabled = item.enabled === true;
        const label = t(item.key);
        return (
          <button
            key={item.id}
            type="button"
            className="sw-feature-toolbar__button"
            title={label}
            aria-label={label}
            aria-disabled={enabled ? undefined : 'true'}
            disabled={!enabled}
            data-feature-menu-item={item.id}
            onClick={event => {
              // The toolbar floats over the manager, not inside a tree row; the
              // guard keeps a disabled item from reaching the dispatcher even
              // if a synthetic click bypasses the native `disabled` state.
              event.stopPropagation();
              if (!enabled) return;
              onRun(item, row);
            }}
          >
            {item.icon ? <Icon name={item.icon} size={14} /> : null}
          </button>
        );
      })}
      <button
        type="button"
        className="sw-feature-toolbar__button sw-feature-toolbar__more"
        title={t('mechanical.context_toolbar.more')}
        aria-label={t('mechanical.context_toolbar.more')}
        aria-haspopup="menu"
        data-feature-toolbar-more=""
        onMouseDown={event => event.preventDefault()}
        onClick={event => {
          event.stopPropagation();
          const rect = event.currentTarget.getBoundingClientRect();
          onMore(row, { x: rect.left, y: rect.bottom });
        }}
      >
        <Icon name="chevronDown" size={14} />
      </button>
    </div>,
    document.body,
  );
}
