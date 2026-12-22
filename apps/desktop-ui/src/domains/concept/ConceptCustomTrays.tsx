// Named tray windows for the concept profile.
//
// Each visible named tray renders as an in-page fixed window (340px, same
// density as a floating panel) with a draggable title bar, viewport clamping,
// stacking order and panel sections. Panels are moved between trays by the
// Manage Trays checkboxes or by dragging a panel title onto another tray's
// drop zone. The windows are session-only chrome state in `tray-layout.ts`;
// `ConceptDialogs` mounts this host independently of Default Tray visibility.
import React, { useEffect, useId, useLayoutEffect, useRef, useState, useSyncExternalStore } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import { currentDomain } from '../store.ts';
import type { TrayPanel } from '../ui/slots.ts';
import { Body } from '../ui/tray-body.tsx';
import { CONCEPT_TRAY } from './tray.ts';
import {
  conceptTrayLayoutSnapshot,
  moveConceptCustomTrayPanel,
  raiseConceptTray,
  reorderConceptCustomTrayPanel,
  setConceptTrayPanelVisible,
  setConceptTrayPosition,
  setConceptTrayVisible,
  subscribeConceptTrayLayout,
  moveConceptPanelBetweenTrays,
} from './tray-layout.ts';
import type { ConceptTray, ConceptTrayDropPosition } from './tray-layout.ts';
import {
  activeConceptTrayPanelDrag,
  activeConceptTrayPanelDragSource,
  beginConceptTrayPanelDrag,
  conceptTrayDraggedPanel,
  endConceptTrayPanelDrag,
  markConceptTrayPanelDropHandled,
} from './tray-drag.ts';
import {
  CONCEPT_FLOATING_TRAY_WIDTH,
  clampConceptFloatingTrayPosition,
  defaultConceptFloatingTrayPosition,
} from './floating-panels.ts';
import './concept-custom-trays.css';

interface PointerDrag {
  readonly pointerId: number;
  readonly offsetX: number;
  readonly offsetY: number;
}

interface CustomTrayPanelProps {
  readonly panel: TrayPanel;
  readonly open: boolean;
  readonly dragging: boolean;
  readonly dropPosition: ConceptTrayDropPosition | null;
  readonly onToggle: () => void;
  readonly onDragStart: (event: React.DragEvent<HTMLElement>, id: string) => void;
  readonly onDragOver: (event: React.DragEvent<HTMLElement>, id: string) => void;
  readonly onDrop: (event: React.DragEvent<HTMLElement>, id: string) => void;
  readonly onDragEnd: (event: React.DragEvent<HTMLElement>, id: string) => void;
  readonly onMoveKey: (event: React.KeyboardEvent<HTMLElement>, id: string) => void;
}

function CustomTrayPanel({
  panel,
  open,
  dragging,
  dropPosition,
  onToggle,
  onDragStart,
  onDragOver,
  onDrop,
  onDragEnd,
  onMoveKey,
}: CustomTrayPanelProps) {
  const { t } = useI18n();
  const bodyId = useId();
  const title = panel.title ?? t(panel.titleKey);
  const className = [
    'concept-tray__panel',
    'concept-tray__section',
    'concept-custom-tray__panel',
    dragging ? 'concept-traymanager__drag-source' : '',
    dropPosition === 'before' ? 'concept-traymanager__drop-before' : '',
    dropPosition === 'after' ? 'concept-traymanager__drop-after' : '',
  ].filter(Boolean).join(' ');
  return (
    <section
      className={className}
      data-kind={panel.kind}
      data-open={open ? 'true' : undefined}
      data-dragging={dragging ? 'true' : undefined}
      data-drop={dropPosition ?? undefined}
      aria-label={title}
    >
      <div
        className="concept-tray__panel-head"
        draggable
        title={t('concept.traywindow.panel_drag_hint')}
        onDragStart={event => onDragStart(event, panel.id)}
        onDragOver={event => onDragOver(event, panel.id)}
        onDrop={event => onDrop(event, panel.id)}
        onDragEnd={event => onDragEnd(event, panel.id)}
        onKeyDown={event => onMoveKey(event, panel.id)}
      >
        <button
          type="button"
          className="concept-tray__toggle"
          aria-expanded={open}
          aria-controls={bodyId}
          aria-keyshortcuts="Alt+ArrowUp Alt+ArrowDown"
          title={t('concept.traywindow.panel_drag_hint')}
          onClick={onToggle}
        >
          <Icon name={open ? 'chevronDown' : 'chevronRight'} size={12} />
          <span className="concept-tray__panel-title">{title}</span>
        </button>
        <button
          type="button"
          className="concept-tray__panel-close"
          aria-label={t('concept.tray.close_panel', { name: title })}
          title={t('concept.tray.close_panel', { name: title })}
          onClick={() => setConceptTrayPanelVisible(panel.id, false)}
        >
          <Icon name="close" size={11} />
        </button>
      </div>
      {open ? (
        <div id={bodyId} className="concept-tray__body" role="region" aria-label={title}>
          <Body panel={panel} />
        </div>
      ) : null}
    </section>
  );
}

function CustomTrayWindow({
  tray,
  index,
}: {
  readonly tray: ConceptTray;
  readonly index: number;
}) {
  const { t } = useI18n();
  const titleId = useId();
  const trayRef = useRef<HTMLElement | null>(null);
  const pointer = useRef<PointerDrag | null>(null);
  const [openIds, setOpenIds] = useState<readonly string[]>([]);
  const [dragId, setDragId] = useState<string | null>(null);
  const [dropTarget, setDropTarget] = useState<{
    readonly id: string;
    readonly position: ConceptTrayDropPosition;
  } | null>(null);
  const [viewport, setViewport] = useState(() => ({
    width: typeof window === 'undefined' ? 0 : window.innerWidth,
    height: typeof window === 'undefined' ? 0 : window.innerHeight,
  }));
  const [size, setSize] = useState({ width: CONCEPT_FLOATING_TRAY_WIDTH, height: 0 });

  useEffect(() => {
    trayRef.current?.focus({ preventScroll: true });
  }, []);

  useEffect(() => {
    const onResize = () => setViewport({ width: window.innerWidth, height: window.innerHeight });
    window.addEventListener('resize', onResize);
    return () => window.removeEventListener('resize', onResize);
  }, []);

  useLayoutEffect(() => {
    const node = trayRef.current;
    if (node === null) return undefined;
    const measure = () => {
      setSize(current => current.width === node.offsetWidth && current.height === node.offsetHeight
        ? current
        : { width: node.offsetWidth, height: node.offsetHeight });
    };
    measure();
    if (typeof ResizeObserver !== 'function') return undefined;
    const observer = new ResizeObserver(measure);
    observer.observe(node);
    return () => observer.disconnect();
  }, []);

  const width = size.width > 0 ? size.width : CONCEPT_FLOATING_TRAY_WIDTH;
  const fallbackBase = defaultConceptFloatingTrayPosition(viewport, width);
  const offset = (index % 5) * 24;
  const base = tray.position ?? clampConceptFloatingTrayPosition(
    { x: fallbackBase.x - offset, y: fallbackBase.y + offset },
    viewport,
    width,
    size.height,
  );
  const position = clampConceptFloatingTrayPosition(base, viewport, width, size.height);
  const panels: TrayPanel[] = [];
  for (const id of tray.panelIds) {
    const panel = CONCEPT_TRAY.find(entry => entry.id === id);
    if (panel !== undefined) panels.push(panel);
  }

  function onPointerDown(event: React.PointerEvent<HTMLElement>): void {
    if (event.button !== 0) return;
    const target = event.target;
    if (target instanceof Element && target.closest('button') !== null) return;
    const rect = trayRef.current?.getBoundingClientRect();
    if (rect === undefined) return;
    pointer.current = {
      pointerId: event.pointerId,
      offsetX: event.clientX - rect.left,
      offsetY: event.clientY - rect.top,
    };
    event.currentTarget.setPointerCapture(event.pointerId);
    event.preventDefault();
  }

  function onPointerMove(event: React.PointerEvent<HTMLElement>): void {
    const active = pointer.current;
    if (active === null || active.pointerId !== event.pointerId) return;
    const next = clampConceptFloatingTrayPosition(
      { x: event.clientX - active.offsetX, y: event.clientY - active.offsetY },
      { width: window.innerWidth, height: window.innerHeight },
      width,
      size.height,
    );
    setConceptTrayPosition(tray.id, next);
  }

  function endPointer(event: React.PointerEvent<HTMLElement>): void {
    if (pointer.current?.pointerId !== event.pointerId) return;
    pointer.current = null;
    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId);
    }
  }

  function onKeyDown(event: React.KeyboardEvent<HTMLElement>): void {
    if (event.key !== 'Escape' || event.nativeEvent.isComposing) return;
    const target = event.target;
    if (target instanceof HTMLElement) {
      const tag = target.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || target.isContentEditable) return;
    }
    event.preventDefault();
    event.stopPropagation();
    setConceptTrayVisible(tray.id, false);
  }

  function togglePanel(id: string): void {
    setOpenIds(current => current.includes(id)
      ? current.filter(entry => entry !== id)
      : [...current, id]);
  }

  function beginPanelDrag(event: React.DragEvent<HTMLElement>, id: string): void {
    event.stopPropagation();
    setDragId(id);
    setDropTarget(null);
    beginConceptTrayPanelDrag(id, tray.id);
    if (event.dataTransfer) {
      event.dataTransfer.effectAllowed = 'move';
      event.dataTransfer.setData('text/plain', id);
    }
  }

  function overPanel(event: React.DragEvent<HTMLElement>, targetId: string): void {
    const active = activeConceptTrayPanelDrag();
    if (activeConceptTrayPanelDragSource() !== tray.id || active === null || active === targetId) return;
    event.preventDefault();
    event.stopPropagation();
    if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
    const rect = event.currentTarget.getBoundingClientRect();
    const position: ConceptTrayDropPosition = event.clientY < rect.top + rect.height / 2 ? 'before' : 'after';
    setDropTarget(current => current !== null && current.id === targetId && current.position === position
      ? current
      : { id: targetId, position });
  }

  function dropOnPanel(event: React.DragEvent<HTMLElement>, targetId: string): void {
    const active = activeConceptTrayPanelDrag();
    if (activeConceptTrayPanelDragSource() !== tray.id || active === null || active === targetId) return;
    event.preventDefault();
    event.stopPropagation();
    const rect = event.currentTarget.getBoundingClientRect();
    const position: ConceptTrayDropPosition = event.clientY < rect.top + rect.height / 2 ? 'before' : 'after';
    reorderConceptCustomTrayPanel(tray.id, active, targetId, position);
    markConceptTrayPanelDropHandled();
    setDropTarget(null);
    setDragId(null);
  }

  function endPanelDrag(): void {
    endConceptTrayPanelDrag();
    setDragId(null);
    setDropTarget(null);
  }

  function movePanelByKey(event: React.KeyboardEvent<HTMLElement>, id: string): void {
    if (!event.altKey) return;
    if (event.key !== 'ArrowUp' && event.key !== 'ArrowDown') return;
    event.preventDefault();
    event.stopPropagation();
    moveConceptCustomTrayPanel(tray.id, id, event.key === 'ArrowUp' ? -1 : 1);
  }

  return (
    <section
      ref={trayRef}
      className="concept-tray--default concept-floating-tray concept-custom-tray"
      data-tray={tray.id}
      role="dialog"
      aria-modal="false"
      aria-labelledby={titleId}
      tabIndex={-1}
      style={{ left: `${position.x}px`, top: `${position.y}px` }}
      onPointerDownCapture={() => raiseConceptTray(tray.id)}
      onKeyDown={onKeyDown}
    >
      <header
        className="concept-floating-tray__titlebar"
        title={t('concept.traywindow.drag_hint')}
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={endPointer}
        onPointerCancel={endPointer}
      >
        <h2 id={titleId} className="concept-floating-tray__title">{tray.name}</h2>
        <button
          type="button"
          className="concept-floating-tray__close"
          aria-label={t('concept.traywindow.close', { name: tray.name })}
          title={t('concept.traywindow.close', { name: tray.name })}
          onClick={() => setConceptTrayVisible(tray.id, false)}
        >
          <Icon name="close" size={11} />
        </button>
      </header>
      <div
        className="concept-tray__body concept-floating-tray__body concept-custom-tray__body"
        role="region"
        aria-label={tray.name}
        onDragOver={event => {
          if (activeConceptTrayPanelDrag() === null) return;
          event.preventDefault();
          if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
        }}
        onDrop={event => {
          const dragId = conceptTrayDraggedPanel(event);
          if (dragId === null) return;
          event.preventDefault();
          event.stopPropagation();
          if (moveConceptPanelBetweenTrays(dragId, tray.id)) {
            markConceptTrayPanelDropHandled();
          }
        }}
      >
        {panels.length === 0 ? (
          <p className="concept-custom-tray__empty">{t('concept.trays.empty')}</p>
        ) : (
          <div className="concept-tray__panels">
            {panels.map(panel => (
              <CustomTrayPanel
                key={panel.id}
                panel={panel}
                open={openIds.includes(panel.id)}
                dragging={dragId === panel.id}
                dropPosition={dropTarget !== null && dropTarget.id === panel.id
                  ? dropTarget.position
                  : null}
                onToggle={() => togglePanel(panel.id)}
                onDragStart={beginPanelDrag}
                onDragOver={overPanel}
                onDrop={dropOnPanel}
                onDragEnd={endPanelDrag}
                onMoveKey={movePanelByKey}
              />
            ))}
          </div>
        )}
      </div>
    </section>
  );
}

/** The concept profile's named tray windows; mounted by the dialog host. */
export function ConceptCustomTrays() {
  const { status } = useShell();
  const layout = useSyncExternalStore(
    subscribeConceptTrayLayout,
    conceptTrayLayoutSnapshot,
    conceptTrayLayoutSnapshot,
  );
  const domain = currentDomain(status);
  if (domain !== 'concept') return null;
  const ordered: ConceptTray[] = [];
  for (const id of layout.trayStack) {
    const tray = layout.trays.find(entry => entry.id === id);
    if (tray !== undefined && tray.visible) ordered.push(tray);
  }
  for (const tray of layout.trays) {
    if (tray.visible && !layout.trayStack.includes(tray.id)) ordered.push(tray);
  }
  if (ordered.length === 0) return null;
  return (
    <div className="concept-floating-trays concept-custom-trays">
      {ordered.map((tray, index) => (
        <CustomTrayWindow key={tray.id} tray={tray} index={index} />
      ))}
    </div>
  );
}
