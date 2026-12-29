// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
// The mechanical profile's heads-up view toolbar.
//
// SolidWorks floats a view toolbar over the top of the graphics area, separate
// from the CommandManager: view orientation, display style, hide/show, zoom and
// section tools. This build has real commands for a subset of those rows, so the
// toolbar carries exactly that subset — every button is a `cad_command`, a
// typed standard view or a chrome-local shell action, disabled through the same
// admission as the ribbon when the carrier cannot service it. Appearance is the
// real `MATERIALS` command; Scene is a shell action that opens the left
// DisplayManager on its Scenes page (no CAD command).
//
// Three buttons do not run a token on click: they open the shared `ContextMenu`
// portalled to `document.body` so the floating toolbar cannot clip it. The
// view-orientation button is labelled as the standard-view menu
// (`view.standard_label`) and offers the seven standard views, routed through
// `shell.runStandardView(view)` — the same typed path the ViewCube and ribbon
// use. The single eye button (`toolbar.hide_show`) offers `HIDEOBJECTS`,
// `SHOWOBJECTS`, `ISOLATEOBJECTS` and `UNISOLATEOBJECTS`, routed through
// `shell.runCommand`; its rows keep the real admission of each command and the
// button opens while any is admitted.
// The gear button (`mechanical.headsup.view_settings`) offers `GRID`,
// `UCSICON TOGGLE`, Shadows and Fog through the same `shell.runCommand` path,
// with the same per-command admission and open gate; the host status supplies
// the Grid/UCS-icon checked state and the document display read supplies the
// Shadows/Fog state and real toggle direction.
// The shared menu owns Escape, outside-press dismissal and keyboard traversal.
// The View menu's View (Heads-Up) switch hides only the floating toolbar; the
// Confirmation Corner mounted beside it keeps its own gate.
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import type { DragEvent } from 'react';
import { createPortal } from 'react-dom';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { standardViewAvailable } from '../../cad/view3d.ts';
import { ContextMenu } from '../../components/ContextMenu.tsx';
import type { ContextMenuModel } from '../../commands/context-menu.ts';
import { renderedDomain } from '../store.ts';
import { readDisplay } from '../concept/display.ts';
import type { DisplayAnswer } from '../concept/display.ts';
import {
  headsupEntries,
  headsupOrderedItems,
  headsupSimplifiedItems,
  MECHANICAL_HEADSUP_HIDE_SHOW_ID,
  MECHANICAL_HEADSUP_ORIENTATION_ID,
  MECHANICAL_HEADSUP_VIEW_SETTINGS_ID,
} from './headsup.ts';
import {
  headsupOrderSnapshot,
  moveHeadsUpItem,
  subscribeHeadsUpOrder,
} from './headsup-order-store.ts';
import {
  headsupStandardViewForMenuId,
  headsupStandardViewMenu,
} from './headsup-orientation.ts';
import {
  headsupHideShowCommandForMenuId,
  headsupHideShowEnabled,
  headsupHideShowMenu,
} from './headsup-hide-show.ts';
import {
  headsupViewSettingsCommandForMenuId,
  headsupViewSettingsEnabled,
  headsupViewSettingsMenu,
} from './headsup-view-settings.ts';
import { MechanicalConfirmationCorner } from './MechanicalConfirmationCorner.tsx';
import {
  headsupToolbarVisible,
  subscribeHeadsUpVisible,
} from './headsup-visible-store.ts';
import {
  headsupHiddenSnapshot,
  setHeadsUpItemVisible,
  subscribeHeadsUpHidden,
} from './headsup-hidden-store.ts';
import {
  simplifiedInterfaceEnabled,
  subscribeSimplifiedInterface,
} from './simplified-interface-store.ts';
import {
  headsupDragMoved,
  headsupDragOutId,
  headsupDragPoint,
} from './headsup-drag-out.ts';
import { HeadsUpCustomizeDialog } from './HeadsUpCustomizeDialog.tsx';

// The one shared-menu row on a toolbar right-click. It opens the Customize
// dialog and adds no command, IPC or stored state.
const HEADSUP_CUSTOMIZE_MENU: ContextMenuModel = {
  sections: [
    {
      id: 'headsup-customize',
      items: [
        {
          id: 'headsup-customize',
          key: 'mechanical.headsup.customize',
          command: null,
          enabled: true,
          icon: 'settings',
        },
      ],
    },
  ],
};

export function MechanicalHeadsUpToolbar() {
  const { t } = useI18n();
  const shell = useShell();
  // The View menu's View (Heads-Up) switch owns this session-only flag. It
  // hides only the floating toolbar: the 13-row list and dropdown menus stay
  // unchanged, and the Confirmation Corner keeps its own gate.
  const headsUpVisible = useSyncExternalStore(
    subscribeHeadsUpVisible,
    headsupToolbarVisible,
    headsupToolbarVisible,
  );
  // The 13 real rows keep their registered data; only their left-to-right
  // order comes from the persisted order store.
  const orderSnapshot = useSyncExternalStore(
    subscribeHeadsUpOrder,
    headsupOrderSnapshot,
    headsupOrderSnapshot,
  );
  // Hidden rows are chrome-local presentation state: the 13 real rows keep
  // their registered data and order, and only the rendered subset changes.
  const hiddenSnapshot = useSyncExternalStore(
    subscribeHeadsUpHidden,
    headsupHiddenSnapshot,
    headsupHiddenSnapshot,
  );
  // Simplified Interface is a real subset of the same rows: appearances,
  // scenes and view settings are omitted while the mode is on. The order and
  // hidden stores still own all 13 rows, and the overall toolbar switch, the
  // Confirmation Corner, the Customize dialog and the dropdown menus keep
  // their own state.
  const simplified = useSyncExternalStore(
    subscribeSimplifiedInterface,
    simplifiedInterfaceEnabled,
    simplifiedInterfaceEnabled,
  );
  const [customizeAnchor, setCustomizeAnchor] = useState<{ readonly x: number; readonly y: number } | null>(null);
  const [customizeOpen, setCustomizeOpen] = useState(false);
  // The orientation menu is a shared `ContextMenu` portalled to body. State and
  // refs stay above the visibility gate so the hook order never depends on it.
  const [orientationAnchor, setOrientationAnchor] = useState<{ readonly x: number; readonly y: number } | null>(null);
  const orientationOpenRef = useRef(false);
  const suppressOrientationClickRef = useRef(false);
  // The hide/show eye button uses the same shared-menu state pattern.
  const [hideShowAnchor, setHideShowAnchor] = useState<{ readonly x: number; readonly y: number } | null>(null);
  const hideShowOpenRef = useRef(false);
  const suppressHideShowClickRef = useRef(false);
  // The view-settings gear button uses the same shared-menu state pattern.
  const [viewSettingsAnchor, setViewSettingsAnchor] = useState<{ readonly x: number; readonly y: number } | null>(null);
  const viewSettingsOpenRef = useRef(false);
  const suppressViewSettingsClickRef = useRef(false);
  // The Shadows/Fog rows read the real document display record. This mirrors
  // the DisplayBody lifecycle: read on mount and again when the document
  // label/projection changes, never on a timer and never as a write. A failed
  // or stale read degrades the rows to disabled/unknown instead of inventing a
  // state; the label key keeps a previous answer from bleeding into a new
  // document.
  const documentLabel = shell.status?.documentLabel ?? null;
  const entityCount = shell.status?.entityCount ?? null;
  const commandCount = shell.status?.commandLog?.length ?? 0;
  const [displayState, setDisplayState] = useState<{
    readonly documentLabel: string | null;
    readonly answer: DisplayAnswer | null;
  }>({ documentLabel: null, answer: null });
  // HTML5 drag reorder: the dragged row's real id is written to `dataTransfer`;
  // the upper/lower half of a target row resolves to the same before-id rule
  // as the Task Pane drag. A click trailing a drag is suppressed so reordering
  // never opens a menu or runs a command. A drag that leaves the toolbar
  // without a drop on a toolbar button hides its own row instead of reordering,
  // and the same reference rule keeps that decision independent of React's
  // deferred state updates.
  const [draggingId, setDraggingId] = useState<string | null>(null);
  const [dropTarget, setDropTarget] = useState<{
    readonly id: string;
    readonly before: boolean;
  } | null>(null);
  const suppressDragClickUntil = useRef(0);
  const toolbarRef = useRef<HTMLDivElement | null>(null);
  const dragSourceIdRef = useRef<string | null>(null);
  const dragStartPointRef = useRef<{ readonly x: number; readonly y: number } | null>(null);
  const dragEndPointRef = useRef<{ readonly x: number; readonly y: number } | null>(null);
  const dragHandledRef = useRef(false);
  const dragCancelledRef = useRef(false);
  // Presentation only: the floating toolbar belongs to the rendered mechanical
  // shell and is switched on by the View menu's session store; a start page has
  // no drawing to navigate. The Confirmation Corner keeps its own gate and stays
  // mounted when only the toolbar is hidden.
  const shellVisible = renderedDomain(shell.status) === 'mechanical' && shell.documentVisible;
  const toolbarVisible = headsUpVisible && shellVisible;
  // Synced in an effect (not during render): while a press closes the menu, the
  // toolbar's own onClick still sees that it was open and does not reopen it.
  useEffect(() => {
    orientationOpenRef.current = orientationAnchor !== null;
  }, [orientationAnchor]);
  useEffect(() => {
    hideShowOpenRef.current = hideShowAnchor !== null;
  }, [hideShowAnchor]);
  useEffect(() => {
    viewSettingsOpenRef.current = viewSettingsAnchor !== null;
  }, [viewSettingsAnchor]);
  // The view-settings entry is one of the Simplified Interface omitted rows:
  // if its dropdown is open when the mode turns on, close it rather than
  // leaving a portal for a row that is no longer rendered.
  useEffect(() => {
    if (simplified) setViewSettingsAnchor(null);
  }, [simplified]);
  useEffect(() => {
    if (documentLabel === null) {
      setDisplayState({ documentLabel: null, answer: null });
      return undefined;
    }
    let live = true;
    readDisplay(invoke)
      .then(answer => {
        if (live) setDisplayState({ documentLabel, answer });
      })
      .catch(() => {
        if (live) setDisplayState({ documentLabel, answer: null });
      });
    return () => { live = false; };
  }, [documentLabel, entityCount, commandCount]);
  // Escape cancels the browser's drag and ends it without a drop; remember
  // that so the drag end never mistakes cancellation for a drag out.
  useEffect(() => {
    if (draggingId === null) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') dragCancelledRef.current = true;
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [draggingId]);
  useEffect(() => {
    if (!toolbarVisible) {
      setOrientationAnchor(null);
      setHideShowAnchor(null);
      setViewSettingsAnchor(null);
      setCustomizeAnchor(null);
      setCustomizeOpen(false);
      setDraggingId(null);
      setDropTarget(null);
      suppressDragClickUntil.current = 0;
      dragSourceIdRef.current = null;
      dragStartPointRef.current = null;
      dragEndPointRef.current = null;
      dragHandledRef.current = false;
      dragCancelledRef.current = false;
    }
  }, [toolbarVisible]);
  if (!shellVisible) return null;
  const display = displayState.documentLabel === documentLabel ? displayState.answer : null;
  const orderedItems = headsupOrderedItems(orderSnapshot.order);
  const hiddenIds = hiddenSnapshot.hiddenIds;
  const visibleItems = orderedItems.filter(item => !hiddenIds.has(item.id));
  const renderedItems = simplified ? headsupSimplifiedItems(visibleItems) : visibleItems;
  // Right-clicking the toolbar or one of its real buttons opens the shared
  // single-row Customize menu. The native menu is replaced, not extended.
  const openCustomizeMenu = (event: React.MouseEvent<Element>) => {
    event.preventDefault();
    event.stopPropagation();
    setOrientationAnchor(null);
    setHideShowAnchor(null);
    setViewSettingsAnchor(null);
    setCustomizeOpen(false);
    setCustomizeAnchor({ x: event.clientX, y: event.clientY });
  };
  const isBeforeMidpoint = (event: DragEvent<HTMLButtonElement>): boolean => {
    const rect = event.currentTarget.getBoundingClientRect();
    return event.clientY < rect.top + rect.height / 2;
  };
  // Dropping below the target row means "before the next row"; dropping below
  // the last row means "at the end".
  const dropBeforeId = (targetId: string, before: boolean): string | null => {
    if (before) return targetId;
    const index = orderSnapshot.order.indexOf(targetId);
    return index >= 0 ? orderSnapshot.order[index + 1] ?? null : null;
  };
  const clearDrag = () => {
    setDraggingId(null);
    setDropTarget(null);
  };
  // A drag that ends without a drop accepted by a toolbar button hides the
  // dragged row only when the pointer really left the measured toolbar rect.
  // The hidden store refuses unknown ids and the last visible row, keeps the
  // row's order slot, and persists the same preference the dialog edits.
  const finishDrag = () => {
    const toolbar = toolbarRef.current;
    const rect = toolbar !== null ? toolbar.getBoundingClientRect() : null;
    const sourceId = headsupDragOutId({
      sourceId: dragSourceIdRef.current,
      handled: dragHandledRef.current,
      cancelled: dragCancelledRef.current,
      moved: headsupDragMoved(dragStartPointRef.current, dragEndPointRef.current),
      point: dragEndPointRef.current,
      toolbarRect: rect === null
        ? null
        : { left: rect.left, top: rect.top, right: rect.right, bottom: rect.bottom },
    });
    if (sourceId !== null) setHeadsUpItemVisible(sourceId, false);
    dragSourceIdRef.current = null;
    dragStartPointRef.current = null;
    dragEndPointRef.current = null;
    dragHandledRef.current = false;
    dragCancelledRef.current = false;
  };
  // The Confirmation Corner sits beside the view toolbar for the same rendered
  // mechanical shell; it keeps its own domain/document/edit gate and is not
  // hidden by the View (Heads-Up) toolbar switch.
  return (
    <>
      {toolbarVisible ? (
        <div
          ref={toolbarRef}
          className="sw-headsup"
          role="toolbar"
          aria-label={t('mechanical.headsup.label')}
          onContextMenu={openCustomizeMenu}
        >
          {headsupEntries(renderedItems).map(entry => {
            if (entry.kind === 'separator') {
              return (
                <span
                  key={entry.key}
                  className="sw-headsup__separator"
                  role="separator"
                  aria-hidden="true"
                />
              );
            }
            const button = entry.item;
            const isOrientation = button.id === MECHANICAL_HEADSUP_ORIENTATION_ID;
            const isHideShow = button.id === MECHANICAL_HEADSUP_HIDE_SHOW_ID;
            const isViewSettings = button.id === MECHANICAL_HEADSUP_VIEW_SETTINGS_ID;
            const isMenu = isOrientation || isHideShow || isViewSettings;
            const menuOpen = isOrientation ? orientationAnchor !== null : isHideShow ? hideShowAnchor !== null : viewSettingsAnchor !== null;
            const enabled = isHideShow
              ? headsupHideShowEnabled(command => shell.canCommand(command))
              : isViewSettings
              ? headsupViewSettingsEnabled(command => shell.canCommand(command), display)
              : button.standardView
              ? standardViewAvailable(shell, button.standardView)
              : button.action !== undefined
              ? true
              : button.command !== undefined && shell.canCommand(button.command);
            let buttonClass = 'sw-headsup__button';
            if (draggingId === button.id) buttonClass += ' is-dragging';
            if (dropTarget?.id === button.id) {
              buttonClass += dropTarget.before ? ' is-drop-before' : ' is-drop-after';
            }
            return (
              <button
                key={button.id}
                type="button"
                className={buttonClass}
                data-headsup-id={button.id}
                draggable
                title={t(button.labelKey)}
                aria-label={t(button.labelKey)}
                aria-haspopup={isMenu ? 'menu' : undefined}
                aria-expanded={isMenu ? menuOpen : undefined}
                disabled={!enabled}
                onContextMenu={openCustomizeMenu}
                onDragStart={event => {
                  event.dataTransfer.effectAllowed = 'move';
                  event.dataTransfer.setData('text/plain', button.id);
                  setDraggingId(button.id);
                  setDropTarget(null);
                  suppressDragClickUntil.current = Number.POSITIVE_INFINITY;
                  dragSourceIdRef.current = button.id;
                  dragStartPointRef.current = headsupDragPoint(event.clientX, event.clientY);
                  dragEndPointRef.current = null;
                  dragHandledRef.current = false;
                  dragCancelledRef.current = false;
                }}
                onDragOver={event => {
                  if (draggingId === null || draggingId === button.id) return;
                  event.preventDefault();
                  event.dataTransfer.dropEffect = 'move';
                  const before = isBeforeMidpoint(event);
                  setDropTarget(current => (
                    current !== null && current.id === button.id && current.before === before
                      ? current
                      : { id: button.id, before }
                  ));
                }}
                onDragLeave={event => {
                  const related = event.relatedTarget;
                  if (related instanceof Node && event.currentTarget.contains(related)) return;
                  setDropTarget(current => (
                    current !== null && current.id === button.id ? null : current
                  ));
                }}
                onDrop={event => {
                  event.preventDefault();
                  const transferred = event.dataTransfer.getData('text/plain');
                  const sourceId = transferred !== '' ? transferred : draggingId;
                  if (
                    sourceId !== null
                    && sourceId !== button.id
                  ) {
                    moveHeadsUpItem(
                      sourceId,
                      dropBeforeId(button.id, isBeforeMidpoint(event)),
                    );
                  }
                  dragHandledRef.current = true;
                  clearDrag();
                }}
                onDragEndCapture={event => {
                  dragEndPointRef.current = headsupDragPoint(event.clientX, event.clientY);
                }}
                onDragEnd={() => {
                  suppressDragClickUntil.current = Date.now() + 150;
                  finishDrag();
                  clearDrag();
                }}
                onPointerDown={isOrientation ? () => {
                  // A pointer press that starts while the menu is open is the
                  // shared menu's outside-dismissal; the click that follows must
                  // not reopen it. Keyboard activation (`detail === 0`) is
                  // unaffected by the pointer flag.
                  suppressOrientationClickRef.current = orientationOpenRef.current;
                } : isHideShow ? () => {
                  suppressHideShowClickRef.current = hideShowOpenRef.current;
                } : isViewSettings ? () => {
                  suppressViewSettingsClickRef.current = viewSettingsOpenRef.current;
                } : undefined}
                onClick={event => {
                  if (Date.now() < suppressDragClickUntil.current) {
                    suppressDragClickUntil.current = 0;
                    event.preventDefault();
                    event.stopPropagation();
                    return;
                  }
                  if (isOrientation) {
                    if (suppressOrientationClickRef.current && event.detail !== 0) {
                      suppressOrientationClickRef.current = false;
                      return;
                    }
                    suppressOrientationClickRef.current = false;
                    setCustomizeAnchor(null);
                    setCustomizeOpen(false);
                    const rect = event.currentTarget.getBoundingClientRect();
                    setOrientationAnchor({ x: rect.left, y: rect.bottom });
                    return;
                  }
                  if (isHideShow) {
                    if (suppressHideShowClickRef.current && event.detail !== 0) {
                      suppressHideShowClickRef.current = false;
                      return;
                    }
                    suppressHideShowClickRef.current = false;
                    setCustomizeAnchor(null);
                    setCustomizeOpen(false);
                    const rect = event.currentTarget.getBoundingClientRect();
                    setHideShowAnchor({ x: rect.left, y: rect.bottom });
                    return;
                  }
                  if (isViewSettings) {
                    if (suppressViewSettingsClickRef.current && event.detail !== 0) {
                      suppressViewSettingsClickRef.current = false;
                      return;
                    }
                    suppressViewSettingsClickRef.current = false;
                    setCustomizeAnchor(null);
                    setCustomizeOpen(false);
                    const rect = event.currentTarget.getBoundingClientRect();
                    setViewSettingsAnchor({ x: rect.left, y: rect.bottom });
                    return;
                  }
                  if (button.standardView) shell.runStandardView(button.standardView);
                  else if (button.command) shell.runCommand(button.command);
                  else if (button.action) shell.runAction(button.action);
                }}
              >
                <Icon name={button.icon} size={17} />
              </button>
            );
          })}
        </div>
      ) : null}
      <MechanicalConfirmationCorner />
      {!toolbarVisible || orientationAnchor === null
        || hiddenIds.has(MECHANICAL_HEADSUP_ORIENTATION_ID) || typeof document === 'undefined'
        ? null
        : createPortal(
          <ContextMenu
            menu={headsupStandardViewMenu(view => standardViewAvailable(shell, view))}
            anchor={orientationAnchor}
            onRun={item => {
              setOrientationAnchor(null);
              const view = headsupStandardViewForMenuId(item.id);
              if (view !== null) shell.runStandardView(view);
            }}
            onDismiss={() => setOrientationAnchor(null)}
          />,
          document.body,
        )}
      {!toolbarVisible || hideShowAnchor === null
        || hiddenIds.has(MECHANICAL_HEADSUP_HIDE_SHOW_ID) || typeof document === 'undefined'
        ? null
        : createPortal(
          <ContextMenu
            menu={headsupHideShowMenu(command => shell.canCommand(command))}
            anchor={hideShowAnchor}
            onRun={item => {
              setHideShowAnchor(null);
              const command = headsupHideShowCommandForMenuId(item.id);
              if (command !== null) shell.runCommand(command);
            }}
            onDismiss={() => setHideShowAnchor(null)}
          />,
          document.body,
        )}
      {!toolbarVisible || simplified || viewSettingsAnchor === null
        || hiddenIds.has(MECHANICAL_HEADSUP_VIEW_SETTINGS_ID) || typeof document === 'undefined'
        ? null
        : createPortal(
          <ContextMenu
            menu={headsupViewSettingsMenu(command => shell.canCommand(command), shell.status, display)}
            anchor={viewSettingsAnchor}
            onRun={item => {
              setViewSettingsAnchor(null);
              const command = headsupViewSettingsCommandForMenuId(item.id, display);
              if (command !== null) shell.runCommand(command);
            }}
            onDismiss={() => setViewSettingsAnchor(null)}
          />,
          document.body,
        )}
      {!toolbarVisible || customizeAnchor === null || typeof document === 'undefined'
        ? null
        : createPortal(
          <ContextMenu
            menu={HEADSUP_CUSTOMIZE_MENU}
            anchor={customizeAnchor}
            onRun={() => {
              setCustomizeAnchor(null);
              setCustomizeOpen(true);
            }}
            onDismiss={() => setCustomizeAnchor(null)}
          />,
          document.body,
        )}
      {toolbarVisible && customizeOpen ? (
        <HeadsUpCustomizeDialog onClose={() => setCustomizeOpen(false)} />
      ) : null}
    </>
  );
}
