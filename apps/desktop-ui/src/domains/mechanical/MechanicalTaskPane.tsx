// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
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
// Twelve real entries are offered, with the official reference order first
// (Resources, File Explorer, View Palette, Appearance(s), Custom Properties)
// followed by this build's extra entries (properties, parameters, file info,
// recent files, options, action recorder, diagnostics).
// Eleven open a real content drawer to the right of the icon rail and reuse the
// shipped ResourcesBody, FileExplorerBody, ViewPaletteBody, MaterialsBody,
// CustomPropertiesBody, EntityInfoBody, ParamsPanel, FileInfoPalette,
// RecentFilesBody, ActionRecorderPanel and DiagnosticsPalette components;
// clicking the same entry again closes it and another content entry switches
// it. Only the options entry keeps forwarding its shared shell action and
// leaves the drawer as it was. A content entry is pressed only while its
// content is open; action entries are never pressed.
// The collapsed/expanded toggle and the open content panel live in the
// chrome-local session store, so a domain switch or remount keeps them for the
// session without persisting anything. The component gates itself on the
// rendered mechanical profile, desktop layout, non-viewer carrier and a
// visible document.
//
// The visible rail entries are also HTML5 drag sources and drop targets: a
// drag writes the real entry id to `dataTransfer` and a drop moves it before or
// after the target through `moveTaskPaneTab`, the same store transition the
// Customize dialog uses. The same-id, unknown-id and unchanged-order drops are
// no-ops handled by the store; a click that trails a drag is suppressed so
// reordering never opens the entry's content drawer. Collapsing removes the
// entries from the DOM, so a collapsed rail renders and drags nothing.
//
// A persisted default content entry (the Customize dialog's "Default" toggle)
// opens once on the first visible render of a mount when the drawer is empty,
// and again only on an explicit collapsed→expanded transition. Closing the
// drawer does not reopen it on later renders, and a hidden or cleared default
// never opens. With no default the default expanded-empty session state is
// unchanged. This is a session transition through the existing UI store; it
// adds no command, IPC or storage access here.
//
// The drawer's undocked (left) edge carries a real ARIA separator between the
// 26px rail and the drawer. It is rendered only while the drawer is visible
// (not collapsed and a content entry is open), so a collapsed or empty pane
// shows no dead handle. Pointer capture drives a left-drag that widens the
// right-docked drawer; ArrowLeft/ArrowRight step by 16px and Home/End jump to
// the range ends, all through the pure `taskpane-resize.ts` arithmetic. The
// width is the one persisted preference `taskpane-width-store.ts` owns; this
// component never touches browser storage itself.
//
// The rail's pin button sits beside the collapse toggle and stays available
// while collapsed. The pin store defaults to pinned=true, which keeps the
// existing behaviour: a click on the drawing area never collapses the pane. The
// choice is persisted across restarts by `taskpane-pin-store.ts` under its one
// versioned preference key; this component never touches browser storage
// itself. When the user unpins it, a capture-phase pointerdown on the real
// `.workspace__canvas` (not the view toolbar, confirmation corner, dialogs,
// menus, domain switcher, ViewCube, palettes or form controls) collapses it
// through the existing collapse transition. The listener is
// attached only while `visible && !collapsed && !pinned`, removes itself after
// the first collapsing press, and is cleaned up on unmount or when the pane
// hides or collapses. An unpinned pane also collapses when a new document
// opens: a `cad_status.documentLabel` change compared against the previous
// label collapses it through the same transition, while a first observation, a
// missing label, a pinned, hidden or already collapsed pane never triggers.
// This adds no command, IPC, other persisted key or new i18n.
//
// The same pin state is also shown in the open drawer's title bar, between the
// title and the close button, so the official Task Pane's title-bar pin is
// available without reaching back to the rail. It is a real button with
// `aria-pressed` and the existing pin/unpin labels that calls the same
// `onTogglePinned` transition, so both pins always present one store and one
// persisted preference. The button renders only inside the open drawer (the
// `!collapsed && openEntry !== null` branch), so closing or collapsing the
// drawer removes it while leaving the stored pin state unchanged. This adds no
// command, IPC, storage access or i18n.
//
// The drawer title bar is also the real drag surface for the floating mode:
// pressing the title bar and moving past the 5px threshold detaches the dock
// into a fixed-position window at the current dock/pointer origin, clamped to
// the viewport; dragging the floating title bar then moves that window and
// clicking the title-bar dock button (or double-clicking the title bar) returns
// it to the default right-hand dock. Pointer capture on the title bar keeps the
// move/up/cancel events local, the title-bar buttons never start a drag, and
// text selection is disabled in CSS. Floating state is owned by
// `taskpane-float-store.ts`, which persists it across restarts under its one
// versioned preference key and hydrates it before the first render; this
// component never touches browser storage itself. After hydration the restored
// floating position is clamped into the live viewport (same 8px edge and
// title-row rule as the drag) and re-clamped on a window resize, writing the
// corrected position back only when it actually changed. Hiding the pane,
// switching the domain or unmounting clears the drag and returns the store to
// its default dock. The floating class and inline left/top live on the existing
// dock root so the rail, drawer, width, collapse, pin, close, ordering,
// default-tab, customize and View-menu paths all stay on the same components.
// This adds no command or IPC.
//
// Simplified Interface is a chrome-local render filter layered on this same
// rail: while the mode is on, only the two real entries matching the reference
// subset (View Palette and Appearance(s)) render, after the reference's
// 3DEXPERIENCE and Design Library tabs. This build has no real content for
// those two, so they render as disabled buttons with an unavailable tooltip
// from `taskpane.ts`; they carry no click path and never enter openContent,
// default, order, hidden, drag or Customize state. The full twelve-entry table,
// hidden set, order and default preference stay in their existing stores, so
// turning the mode off removes the disabled reference tabs and restores the
// visible entries. A content panel outside the subset closes through the
// existing session transition and a disallowed default does not open. This
// adds no command, IPC or storage access.
import { useSyncExternalStore } from 'react';
import { useEffect, useRef, useState } from 'react';
import type { DragEvent, MouseEvent } from 'react';
import type { KeyboardEvent as ReactKeyboardEvent, PointerEvent as ReactPointerEvent } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { renderedDomain } from '../store.ts';
import { ContextMenu } from '../../components/ContextMenu.tsx';
import type { ContextMenuModel } from '../../commands/context-menu.ts';
import {
  mechanicalManagerSnapshot,
  subscribeMechanicalManager,
} from './manager-store.ts';
import { ViewPaletteBody } from '../drawing/ViewPalette.tsx';
import { MaterialsBody } from '../concept/MaterialsPanel.tsx';
import { EntityInfoBody } from '../ui/tray-bodies.tsx';
import { ParamsPanel } from '../../components/ParamsPanel.tsx';
import { FileInfoPalette } from '../../components/FileInfoPalette.tsx';
import { FileExplorerBody } from './FileExplorerBody.tsx';
import { RecentFilesBody } from './RecentFilesBody.tsx';
import { ResourcesBody } from './ResourcesBody.tsx';
import { CustomPropertiesBody } from './CustomPropertiesBody.tsx';
import { ActionRecorderPanel } from '../../components/ActionRecorderPanel.tsx';
import { DiagnosticsPalette } from '../../components/DiagnosticsPalette.tsx';
import {
  MECHANICAL_TASKPANE_ENTRIES,
  runTaskPaneEntry,
  taskPaneContentInMode,
  taskPaneEntry,
  taskPaneEntryVisibleInSimplified,
  taskPaneClick,
  taskPaneDefaultOpenContent,
  taskPanePendingEntries,
  taskPaneVisibleEntryIds,
} from './taskpane.ts';
import type { TaskPaneEntry, TaskPaneEntryId } from './taskpane.ts';
import {
  setCollapsed,
  setOpenContent,
  subscribeTaskPaneUi,
  taskPaneUiSnapshot,
  toggleCollapsed,
} from './taskpane-ui-store.ts';
import {
  simplifiedInterfaceEnabled,
  subscribeSimplifiedInterface,
} from './simplified-interface-store.ts';
import {
  subscribeTaskPanePin,
  taskPanePinSnapshot,
  togglePinned,
} from './taskpane-pin-store.ts';
import {
  attachTaskPaneAutoCollapse,
  shouldAttachTaskPaneAutoCollapse,
  shouldAutoCollapseTaskPaneForDocument,
} from './taskpane-autocollapse.ts';
import {
  moveTaskPaneTab,
  taskPaneDefaultContent,
  subscribeTaskPaneTabs,
  taskPaneTabsSnapshot,
} from './taskpane-tabs-store.ts';
import { TaskPaneTabsDialog } from './TaskPaneTabsDialog.tsx';
import {
  TASK_PANE_WIDTH_MAX,
  TASK_PANE_WIDTH_MIN,
  TASK_PANE_WIDTH_STEP,
  clampTaskPaneWidth,
  resizeTaskPaneWidth,
  stepTaskPaneWidth,
} from './taskpane-resize.ts';
import {
  setTaskPaneWidth,
  subscribeTaskPaneWidth,
  taskPaneWidthSnapshot,
} from './taskpane-width-store.ts';
import {
  TASK_PANE_FLOAT_WIDTH_DEFAULT,
  clampTaskPaneFloatPosition,
  dragTaskPaneFloatPosition,
  taskPaneDragExceeded,
} from './taskpane-float.ts';
import {
  dockTaskPane,
  setTaskPaneFloatPosition,
  setTaskPaneFloating,
  subscribeTaskPaneFloat,
  taskPaneFloatSnapshot,
} from './taskpane-float-store.ts';
import './mechanical-taskpane.css';
import './mechanical-taskpane-raildrag.css';

// The one shared-menu row on a tab or drawer-title right-click. It opens the
// Customize dialog and adds no command, IPC or stored state.
const CUSTOMIZE_MENU: ContextMenuModel = {
  sections: [
    {
      id: 'taskpane-customize',
      items: [
        {
          id: 'taskpane-customize',
          key: 'mechanical.taskpane.customize',
          command: null,
          enabled: true,
          icon: 'settings',
        },
      ],
    },
  ],
};

function isTaskPaneEntryId(value: string): value is TaskPaneEntryId {
  return MECHANICAL_TASKPANE_ENTRIES.some(entry => entry.id === value);
}

interface TaskPaneFloatDrag {
  readonly pointerId: number;
  readonly startX: number;
  readonly startY: number;
  readonly originX: number;
  readonly originY: number;
  readonly width: number;
  moved: boolean;
}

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
  // Tab visibility is a second chrome-local session store; the subscription
  // re-renders the rail as soon as the Customize dialog toggles an entry.
  const tabs = useSyncExternalStore(
    subscribeTaskPaneTabs,
    taskPaneTabsSnapshot,
    taskPaneTabsSnapshot,
  );
  // Simplified Interface is a separate chrome-local preference; the rail and
  // default-open paths derive from it without writing the tab store.
  const simplified = useSyncExternalStore(
    subscribeSimplifiedInterface,
    simplifiedInterfaceEnabled,
    simplifiedInterfaceEnabled,
  );
  // The persisted drawer width is its own chrome-local store: dragging or
  // keying the separator changes only this DOM flex width and the preference.
  const { width: taskPaneWidth } = useSyncExternalStore(
    subscribeTaskPaneWidth,
    taskPaneWidthSnapshot,
    taskPaneWidthSnapshot,
  );
  // Pinned is its own chrome-local session store; it defaults to true and
  // gates the automatic collapse on a graphics-area click.
  const { pinned } = useSyncExternalStore(
    subscribeTaskPanePin,
    taskPanePinSnapshot,
    taskPanePinSnapshot,
  );
  // Floating is chrome-local session state: the dock root reads it here and
  // the effect below returns it to the default dock when the pane hides.
  const { floating, x: floatX, y: floatY } = useSyncExternalStore(
    subscribeTaskPaneFloat,
    taskPaneFloatSnapshot,
    taskPaneFloatSnapshot,
  );
  // The tab/title shortcut menu and the Customize dialog are local overlay
  // state. Both live above the gate so the hook order never depends on it; a
  // state change opens at most one of them at a time.
  const [menuAnchor, setMenuAnchor] = useState<{ readonly x: number; readonly y: number } | null>(null);
  const [customizeOpen, setCustomizeOpen] = useState(false);
  // Rail drag reorder is local presentation state only; the persisted order
  // still lives in the shared tab store.
  const [draggingId, setDraggingId] = useState<TaskPaneEntryId | null>(null);
  const [dropTarget, setDropTarget] = useState<{
    readonly id: TaskPaneEntryId;
    readonly before: boolean;
  } | null>(null);
  const suppressClickUntil = useRef(0);
  // Pointer capture keeps the resize drag on the separator itself: no
  // window-level listeners and no host coordinate conversion.
  const resizeDrag = useRef<{ pointerId: number; startX: number; startWidth: number } | null>(null);
  // The dock root is measured only when a title-bar drag starts so the floating
  // origin matches the docked pane instead of jumping under the pointer.
  const dockRef = useRef<HTMLDivElement | null>(null);
  const floatDrag = useRef<TaskPaneFloatDrag | null>(null);
  const suppressFloatClickUntil = useRef(0);
  // One-shot default-tab bookkeeping: only the first visible render of this
  // mount and an explicit collapsed→expanded transition may open the default.
  const wasVisible = useRef(false);
  const previousCollapsed = useRef(collapsed);
  const defaultOpenSettled = useRef(false);
  // A pane that was never shown in this mount (welcome page, another domain)
  // must not erase the floating preference hydrated for the next real view.
  const paneWasVisible = useRef(false);
  const visible = renderedDomain(shell.status) === 'mechanical'
    && !shell.mobile
    && !shell.viewerMode
    && shell.documentVisible;
  const clearTaskPaneFloatDrag = () => {
    floatDrag.current = null;
  };
  // Clamp the (possibly hydrated) floating position into the live viewport.
  // Reading the live store snapshot inside the helper keeps the resize listener
  // from snapping back to the position captured on its first render; the store
  // ignores an unchanged rounded position, so a valid restore writes nothing.
  const clampFloatingTaskPane = () => {
    const dock = dockRef.current;
    const dockRect = dock !== null ? dock.getBoundingClientRect() : null;
    const width = dockRect !== null && dockRect.width > 0
      ? Math.max(dockRect.width, TASK_PANE_FLOAT_WIDTH_DEFAULT)
      : TASK_PANE_FLOAT_WIDTH_DEFAULT;
    const height = dockRect !== null && dockRect.height > 0 ? dockRect.height : 0;
    const current = taskPaneFloatSnapshot();
    const next = clampTaskPaneFloatPosition(
      { x: current.x, y: current.y },
      { width: window.innerWidth, height: window.innerHeight },
      width,
      height,
    );
    setTaskPaneFloatPosition(next.x, next.y);
  };
  useEffect(() => {
    if (visible) return;
    if (!paneWasVisible.current) return;
    setMenuAnchor(null);
    setCustomizeOpen(false);
    setDraggingId(null);
    setDropTarget(null);
    suppressClickUntil.current = 0;
    resizeDrag.current = null;
    suppressFloatClickUntil.current = 0;
    clearTaskPaneFloatDrag();
    dockTaskPane();
  }, [visible]);
  // Only a pane that has actually been visible in this session returns to the
  // default dock when it later hides; an initially hidden mount keeps the
  // hydrated floating state for the first real view.
  useEffect(() => {
    if (visible) paneWasVisible.current = true;
  }, [visible]);
  // An unmount clears any stale drag and returns the session to the default
  // dock, retiring the floating window with the component.
  useEffect(() => () => {
    suppressFloatClickUntil.current = 0;
    clearTaskPaneFloatDrag();
    dockTaskPane();
  }, []);
  // Restored or floating positions stay reachable: clamp once when the pane
  // becomes visible/floating and again whenever the window resizes. The effect
  // depends only on visibility and the floating flag, never on the position, so
  // ordinary renders do not write to storage.
  useEffect(() => {
    if (!visible || !floating) return;
    clampFloatingTaskPane();
    window.addEventListener('resize', clampFloatingTaskPane);
    return () => {
      window.removeEventListener('resize', clampFloatingTaskPane);
    };
  }, [visible, floating]);
  useEffect(() => {
    if (!visible) {
      wasVisible.current = false;
      previousCollapsed.current = collapsed;
      return;
    }
    const becameVisible = !wasVisible.current;
    const expandedFromCollapsed = !becameVisible
      && previousCollapsed.current
      && !collapsed;
    wasVisible.current = true;
    previousCollapsed.current = collapsed;
    // The first visible render of this mount settles the default once; a
    // later render (including after the user closes the drawer) has neither
    // trigger and therefore never reopens it.
    const firstVisible = becameVisible && !defaultOpenSettled.current;
    if (becameVisible) defaultOpenSettled.current = true;
    const next = taskPaneDefaultOpenContent({
      openContent,
      defaultContent: taskPaneContentInMode(taskPaneDefaultContent(), simplified),
      collapsed,
      firstVisible,
      expandedFromCollapsed,
    });
    if (next !== null) setOpenContent(next);
  }, [visible, collapsed, openContent, tabs, simplified]);
  // Simplified Interface hides content outside its real subset. A drawer left
  // open on one of those contents closes through the existing session
  // transition; hidden/order/default preferences stay untouched.
  useEffect(() => {
    const allowed = taskPaneContentInMode(openContent, simplified);
    if (allowed !== openContent) setOpenContent(allowed);
  }, [simplified, openContent]);
  useEffect(() => {
    if (!shouldAttachTaskPaneAutoCollapse(visible, collapsed, pinned)) return;
    return attachTaskPaneAutoCollapse(window, () => setCollapsed(true));
  }, [visible, collapsed, pinned]);
  // Opening a new document while unpinned collapses the pane like the official
  // Task Pane. The ref remembers the last label seen so a re-render of the same
  // document is a no-op and a remount starts with a first observation, which
  // never collapses. A label change while pinned, hidden or already collapsed
  // is still recorded and therefore does not collapse later.
  const rawDocumentLabel = shell.status?.documentLabel;
  const documentLabel = typeof rawDocumentLabel === 'string' ? rawDocumentLabel : null;
  const previousDocumentLabel = useRef<string | null>(null);
  useEffect(() => {
    const previous = previousDocumentLabel.current;
    previousDocumentLabel.current = documentLabel;
    if (
      !shouldAutoCollapseTaskPaneForDocument(
        previous,
        documentLabel,
        visible,
        collapsed,
        pinned,
      )
    ) {
      return;
    }
    setCollapsed(true);
  }, [documentLabel, visible, collapsed, pinned]);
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
      entry => entry.kind === 'content'
        && entry.content === openContent
        && !tabs.hiddenIds.has(entry.id)
        && (!simplified || taskPaneEntryVisibleInSimplified(entry.id)),
    ) ?? null;
  // The rail follows the persisted order: hidden entries are filtered out but
  // keep their places in the stored order, and Simplified Interface layers its
  // real subset on top; turning the mode off restores the visible entries.
  const railEntries = taskPaneVisibleEntryIds(tabs.orderIds, tabs.hiddenIds, simplified)
    .map(id => taskPaneEntry(id));
  // The two unavailable reference tabs exist only while Simplified Interface is
  // on and render first; they are derived from the mode, never from the store.
  const pendingEntries = taskPanePendingEntries(simplified);
  const isBeforeMidpoint = (event: DragEvent<HTMLButtonElement>): boolean => {
    const rect = event.currentTarget.getBoundingClientRect();
    return event.clientY < rect.top + rect.height / 2;
  };
  // Dropping below the target row means "before the next row"; dropping below
  // the last row means "at the end" (the dialog uses the same rule).
  const dropBeforeId = (targetId: TaskPaneEntryId, before: boolean): TaskPaneEntryId | null => {
    if (before) return targetId;
    const index = tabs.orderIds.indexOf(targetId);
    return index >= 0 ? tabs.orderIds[index + 1] ?? null : null;
  };
  const clearDrag = () => {
    setDraggingId(null);
    setDropTarget(null);
  };
  const onEntryClick = (entry: TaskPaneEntry) => {
    if (Date.now() < suppressClickUntil.current) return;
    const outcome = taskPaneClick(openContent, entry.id);
    setOpenContent(outcome.content);
    if (outcome.run) runTaskPaneEntry(entry.id, shell);
  };
  const onToggleCollapsed = () => toggleCollapsed();
  const onTogglePinned = () => togglePinned();
  const openCustomizeMenu = (event: MouseEvent<Element>) => {
    event.preventDefault();
    setCustomizeOpen(false);
    setMenuAnchor({ x: event.clientX, y: event.clientY });
  };
  const endTaskPaneResize = (event: ReactPointerEvent<HTMLDivElement>) => {
    const drag = resizeDrag.current;
    if (drag === null || drag.pointerId !== event.pointerId) return;
    resizeDrag.current = null;
    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId);
    }
  };
  const startTaskPaneResize = (event: ReactPointerEvent<HTMLDivElement>) => {
    if (event.button !== 0) return;
    event.preventDefault();
    event.currentTarget.focus({ preventScroll: true });
    event.currentTarget.setPointerCapture(event.pointerId);
    resizeDrag.current = {
      pointerId: event.pointerId,
      startX: event.clientX,
      startWidth: taskPaneWidth,
    };
  };
  const moveTaskPaneResize = (event: ReactPointerEvent<HTMLDivElement>) => {
    const drag = resizeDrag.current;
    if (drag === null || drag.pointerId !== event.pointerId) return;
    setTaskPaneWidth(resizeTaskPaneWidth(drag.startWidth, drag.startX, event.clientX));
  };
  const keyTaskPaneResize = (event: ReactKeyboardEvent<HTMLDivElement>) => {
    // The drawer is docked right, so moving the separator left widens it.
    if (event.key === 'ArrowLeft') {
      event.preventDefault();
      setTaskPaneWidth(stepTaskPaneWidth(taskPaneWidth, TASK_PANE_WIDTH_STEP));
    } else if (event.key === 'ArrowRight') {
      event.preventDefault();
      setTaskPaneWidth(stepTaskPaneWidth(taskPaneWidth, -TASK_PANE_WIDTH_STEP));
    } else if (event.key === 'Home') {
      event.preventDefault();
      setTaskPaneWidth(clampTaskPaneWidth(TASK_PANE_WIDTH_MIN));
    } else if (event.key === 'End') {
      event.preventDefault();
      setTaskPaneWidth(clampTaskPaneWidth(TASK_PANE_WIDTH_MAX));
    }
  };
  const onDockTaskPane = () => dockTaskPane();
  const startTaskPaneFloatDrag = (event: ReactPointerEvent<HTMLDivElement>) => {
    if (event.button !== 0) return;
    const target = event.target;
    if (target instanceof Element && target.closest('button') !== null) return;
    const dock = dockRef.current;
    if (dock === null) return;
    const dockRect = dock.getBoundingClientRect();
    const headRect = event.currentTarget.getBoundingClientRect();
    floatDrag.current = {
      pointerId: event.pointerId,
      startX: event.clientX,
      startY: event.clientY,
      originX: dockRect.left,
      originY: headRect.top,
      width: dockRect.width > 0 ? dockRect.width : TASK_PANE_FLOAT_WIDTH_DEFAULT,
      moved: floating,
    };
    event.currentTarget.setPointerCapture(event.pointerId);
    event.preventDefault();
  };
  const moveTaskPaneFloatDrag = (event: ReactPointerEvent<HTMLDivElement>) => {
    const drag = floatDrag.current;
    if (drag === null || drag.pointerId !== event.pointerId) return;
    if (
      !drag.moved
      && !taskPaneDragExceeded(drag.startX, drag.startY, event.clientX, event.clientY)
    ) {
      return;
    }
    if (!drag.moved) {
      drag.moved = true;
      suppressFloatClickUntil.current = Date.now() + 250;
    }
    const dockRect = dockRef.current?.getBoundingClientRect();
    const width = dockRect !== undefined && dockRect.width > 0 ? dockRect.width : drag.width;
    const height = floating && dockRect !== undefined && dockRect.height > 0
      ? dockRect.height
      : 0;
    const next = dragTaskPaneFloatPosition(
      { x: drag.originX, y: drag.originY },
      { x: drag.startX, y: drag.startY },
      { x: event.clientX, y: event.clientY },
      { width: window.innerWidth, height: window.innerHeight },
      width,
      height,
    );
    setTaskPaneFloatPosition(next.x, next.y);
    if (!floating) setTaskPaneFloating(true);
    if (event.cancelable) event.preventDefault();
  };
  const endTaskPaneFloatDrag = (event: ReactPointerEvent<HTMLDivElement>) => {
    const drag = floatDrag.current;
    if (drag === null || drag.pointerId !== event.pointerId) return;
    clearTaskPaneFloatDrag();
    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId);
    }
  };
  const toggleTaskPaneFloat = (event: MouseEvent<HTMLDivElement>) => {
    const target = event.target;
    if (target instanceof Element && target.closest('button') !== null) return;
    if (Date.now() < suppressFloatClickUntil.current) return;
    if (floating) {
      dockTaskPane();
      return;
    }
    const dock = dockRef.current;
    if (dock === null) return;
    const dockRect = dock.getBoundingClientRect();
    const headRect = event.currentTarget.getBoundingClientRect();
    const next = clampTaskPaneFloatPosition(
      { x: dockRect.left, y: headRect.top },
      { width: window.innerWidth, height: window.innerHeight },
      dockRect.width > 0 ? dockRect.width : TASK_PANE_FLOAT_WIDTH_DEFAULT,
      0,
    );
    setTaskPaneFloatPosition(next.x, next.y);
    setTaskPaneFloating(true);
  };
  return (
    <>
    <div
      ref={dockRef}
      className={['sw-taskpane-dock', collapsed ? 'is-collapsed' : '', floating ? 'is-floating' : ''].filter(Boolean).join(' ')}
      style={floating ? { left: `${floatX}px`, top: `${floatY}px` } : undefined}
    >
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
        <button
          type="button"
          className={[
            'sw-taskpane__button',
            'sw-taskpane__pin',
            pinned ? 'is-active' : '',
          ].filter(Boolean).join(' ')}
          title={t(pinned ? 'mechanical.taskpane.unpin' : 'mechanical.taskpane.pin')}
          aria-label={t(pinned ? 'mechanical.taskpane.unpin' : 'mechanical.taskpane.pin')}
          aria-pressed={pinned}
          onClick={onTogglePinned}
        >
          <Icon name="pin" size={18} />
        </button>
        {!collapsed && (
          <div className="sw-taskpane__entries">
            {pendingEntries.map(pending => (
              <button
                key={pending.id}
                type="button"
                className="sw-taskpane__button sw-taskpane__button--unavailable"
                data-entry-id={pending.id}
                disabled
                aria-disabled="true"
                title={t(pending.pendingKey)}
                aria-label={t(pending.pendingKey)}
              >
                <Icon name={pending.icon} size={18} />
              </button>
            ))}
            {railEntries.map(entry => {
              const pressed = entry.kind === 'content'
                ? openContent === entry.content
                : undefined;
              const className = [
                'sw-taskpane__button',
                pressed === true ? 'is-active' : '',
                draggingId === entry.id ? 'is-dragging' : '',
                dropTarget?.id === entry.id
                  ? (dropTarget.before ? 'is-drop-before' : 'is-drop-after')
                  : '',
              ].filter(Boolean).join(' ');
              return (
                <button
                  key={entry.id}
                  type="button"
                  className={className}
                  data-entry-id={entry.id}
                  draggable
                  title={t(entry.labelKey)}
                  aria-label={t(entry.labelKey)}
                  aria-pressed={pressed}
                  onClick={() => onEntryClick(entry)}
                  onContextMenu={openCustomizeMenu}
                  onDragStart={event => {
                    event.dataTransfer.effectAllowed = 'move';
                    event.dataTransfer.setData('text/plain', entry.id);
                    setDraggingId(entry.id);
                    setDropTarget(null);
                    suppressClickUntil.current = Number.POSITIVE_INFINITY;
                  }}
                  onDragOver={event => {
                    if (draggingId === null || draggingId === entry.id) return;
                    event.preventDefault();
                    event.dataTransfer.dropEffect = 'move';
                    const before = isBeforeMidpoint(event);
                    setDropTarget(current => (
                      current !== null && current.id === entry.id && current.before === before
                        ? current
                        : { id: entry.id, before }
                    ));
                  }}
                  onDragLeave={event => {
                    const related = event.relatedTarget;
                    if (related instanceof Node && event.currentTarget.contains(related)) return;
                    setDropTarget(current => (
                      current !== null && current.id === entry.id ? null : current
                    ));
                  }}
                  onDrop={event => {
                    event.preventDefault();
                    const transferred = event.dataTransfer.getData('text/plain');
                    const sourceId = transferred !== '' ? transferred : draggingId;
                    if (
                      sourceId !== null
                      && sourceId !== entry.id
                      && isTaskPaneEntryId(sourceId)
                    ) {
                      moveTaskPaneTab(
                        sourceId,
                        dropBeforeId(entry.id, isBeforeMidpoint(event)),
                      );
                    }
                    clearDrag();
                  }}
                  onDragEnd={() => {
                    suppressClickUntil.current = Date.now() + 150;
                    clearDrag();
                  }}
                >
                  <Icon name={entry.icon} size={18} />
                </button>
              );
            })}
          </div>
        )}
      </div>
      {!collapsed && openEntry !== null ? (
        <>
          <div
            role="separator"
            aria-orientation="vertical"
            aria-label={t('mechanical.taskpane.resize')}
            aria-valuemin={TASK_PANE_WIDTH_MIN}
            aria-valuemax={TASK_PANE_WIDTH_MAX}
            aria-valuenow={taskPaneWidth}
            tabIndex={0}
            className="sw-taskpane__resize"
            onPointerDown={startTaskPaneResize}
            onPointerMove={moveTaskPaneResize}
            onPointerUp={endTaskPaneResize}
            onPointerCancel={endTaskPaneResize}
            onLostPointerCapture={() => { resizeDrag.current = null; }}
            onKeyDown={keyTaskPaneResize}
          />
          <aside
            className="sw-taskpane__drawer"
            aria-label={t(openEntry.labelKey)}
            style={{ flex: `0 0 ${taskPaneWidth}px`, width: `${taskPaneWidth}px` }}
          >
            <div
              className="sw-taskpane__drawer-head"
              onContextMenu={openCustomizeMenu}
              onPointerDown={startTaskPaneFloatDrag}
              onPointerMove={moveTaskPaneFloatDrag}
              onPointerUp={endTaskPaneFloatDrag}
              onPointerCancel={endTaskPaneFloatDrag}
              onLostPointerCapture={clearTaskPaneFloatDrag}
              onDoubleClick={toggleTaskPaneFloat}
            >
              <span className="sw-taskpane__drawer-title">{t(openEntry.labelKey)}</span>
              {floating ? (
                <button
                  type="button"
                  className="sw-taskpane__drawer-dock"
                  title={t('mechanical.taskpane.dock')}
                  aria-label={t('mechanical.taskpane.dock')}
                  onClick={onDockTaskPane}
                >
                  <Icon name="dock" size={14} />
                </button>
              ) : null}
              <button
                type="button"
                className={[
                  'sw-taskpane__drawer-pin',
                  pinned ? 'is-active' : '',
                ].filter(Boolean).join(' ')}
                title={t(pinned ? 'mechanical.taskpane.unpin' : 'mechanical.taskpane.pin')}
                aria-label={t(pinned ? 'mechanical.taskpane.unpin' : 'mechanical.taskpane.pin')}
                aria-pressed={pinned}
                onClick={onTogglePinned}
              >
                <Icon name="pin" size={14} />
              </button>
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
              ) : openContent === 'recent' ? (
                <RecentFilesBody />
              ) : openContent === 'resources' ? (
                <ResourcesBody />
              ) : openContent === 'custom_properties' ? (
                <CustomPropertiesBody />
              ) : openContent === 'action_recorder' ? (
                <ActionRecorderPanel />
              ) : openContent === 'diagnostics' ? (
                <DiagnosticsPalette />
              ) : openContent === 'file_explorer' ? (
                <FileExplorerBody />
              ) : (
                <EntityInfoBody />
              )}
            </div>
          </aside>
        </>
      ) : null}
    </div>
    {menuAnchor === null || typeof document === 'undefined'
      ? null
      : createPortal(
        <ContextMenu
          menu={CUSTOMIZE_MENU}
          anchor={menuAnchor}
          onRun={() => {
            setMenuAnchor(null);
            setCustomizeOpen(true);
          }}
          onDismiss={() => setMenuAnchor(null)}
        />,
        document.body,
      )}
    {customizeOpen ? (
      <TaskPaneTabsDialog onClose={() => setCustomizeOpen(false)} />
    ) : null}
    </>
  );
}
