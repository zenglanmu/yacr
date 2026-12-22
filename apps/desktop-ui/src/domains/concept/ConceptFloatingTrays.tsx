// Floating tray windows for the concept profile.
//
// A panel dragged out of the default tray opens here as its own fixed-position
// window. The window renders the shared `Body` for its `TrayPanel` (no copied
// panel data), scrolls its body, and stays usable even when the default tray is
// hidden because `ConceptDialogs` mounts this host independently of the tray.
//
// Semantics (same store as the default tray, `tray-layout.ts`):
//   * the body is always expanded — a floating window has no collapse header;
//   * dragging the title bar moves the window, clamped to the viewport;
//   * the title-bar dock button or a double-click on the title docks the panel
//     back into the default tray (and shows the tray when it was hidden);
//   * the title-bar close control hides the panel for real and closes the
//     floating window; the panel can be shown again from the panel-list menu
//     and then returns to the default tray;
//   * Escape (when focus is inside the window and not in a form field) closes
//     it like the title-bar close control.
//
// This build has one tray, so there is no extra tray-creation entry here.
import React, { useEffect, useId, useLayoutEffect, useRef, useState, useSyncExternalStore } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import { currentDomain, setTrayHidden } from '../store.ts';
import type { TrayPanel } from '../ui/slots.ts';
import { Body } from '../ui/tray-body.tsx';
import { CONCEPT_TRAY } from './tray.ts';
import {
  closeConceptTrayFloatingPanel,
  conceptTrayLayoutSnapshot,
  dockConceptTrayPanel,
  setConceptTrayFloatingPanelPosition,
  subscribeConceptTrayLayout,
} from './tray-layout.ts';
import {
  CONCEPT_FLOATING_TRAY_WIDTH,
  clampConceptFloatingTrayPosition,
  defaultConceptFloatingTrayPosition,
} from './floating-panels.ts';
import './concept-tray-drag.css';

interface PointerDrag {
  readonly pointerId: number;
  readonly offsetX: number;
  readonly offsetY: number;
}

function FloatingTray({ panel }: { readonly panel: TrayPanel }) {
  const { t } = useI18n();
  const layout = useSyncExternalStore(
    subscribeConceptTrayLayout,
    conceptTrayLayoutSnapshot,
    conceptTrayLayoutSnapshot,
  );
  const title = panel.title ?? t(panel.titleKey);
  const titleId = useId();
  const trayRef = useRef<HTMLElement | null>(null);
  const pointer = useRef<PointerDrag | null>(null);
  const [viewport, setViewport] = useState(() => ({
    width: typeof window === 'undefined' ? 0 : window.innerWidth,
    height: typeof window === 'undefined' ? 0 : window.innerHeight,
  }));
  const [size, setSize] = useState({ width: CONCEPT_FLOATING_TRAY_WIDTH, height: 0 });

  // Focus the window when it opens so keyboard users land inside it.
  useEffect(() => {
    trayRef.current?.focus({ preventScroll: true });
  }, []);

  useEffect(() => {
    const onResize = () => setViewport({ width: window.innerWidth, height: window.innerHeight });
    window.addEventListener('resize', onResize);
    return () => window.removeEventListener('resize', onResize);
  }, []);

  // Track the real rendered size so the viewport clamp keeps the whole window
  // visible after its body grows.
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
  const base = layout.positions[panel.id] ?? defaultConceptFloatingTrayPosition(viewport, width);
  const position = clampConceptFloatingTrayPosition(base, viewport, width, size.height);

  function dock(): void {
    setTrayHidden(false);
    dockConceptTrayPanel(panel.id);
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
    setConceptTrayFloatingPanelPosition(panel.id, next);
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
    closeConceptTrayFloatingPanel(panel.id);
  }

  return (
    <section
      ref={trayRef}
      className="concept-tray--default concept-floating-tray"
      data-panel={panel.id}
      role="dialog"
      aria-modal="false"
      aria-labelledby={titleId}
      tabIndex={-1}
      style={{ left: `${position.x}px`, top: `${position.y}px` }}
      onKeyDown={onKeyDown}
    >
      <header
        className="concept-floating-tray__titlebar"
        onPointerDown={onPointerDown}
        onPointerMove={onPointerMove}
        onPointerUp={endPointer}
        onPointerCancel={endPointer}
        onDoubleClick={event => {
          const target = event.target;
          if (target instanceof Element && target.closest('button') !== null) return;
          dock();
        }}
      >
        <h2 id={titleId} className="concept-floating-tray__title">{title}</h2>
        <button
          type="button"
          className="concept-floating-tray__dock"
          aria-label={t('concept.floating.dock_name', { name: title })}
          title={t('concept.floating.dock')}
          onClick={dock}
        >
          <Icon name="pin" size={12} />
        </button>
        <button
          type="button"
          className="concept-floating-tray__close"
          aria-label={t('concept.tray.close_panel', { name: title })}
          title={t('concept.tray.close_panel', { name: title })}
          onClick={() => closeConceptTrayFloatingPanel(panel.id)}
        >
          <Icon name="close" size={11} />
        </button>
      </header>
      <div className="concept-tray__body concept-floating-tray__body" role="region" aria-label={title}>
        <Body panel={panel} />
      </div>
    </section>
  );
}

/** The concept profile's floating tray windows; mounted by the dialog host. */
export function ConceptFloatingTrays() {
  const { status } = useShell();
  const layout = useSyncExternalStore(
    subscribeConceptTrayLayout,
    conceptTrayLayoutSnapshot,
    conceptTrayLayoutSnapshot,
  );
  const domain = currentDomain(status);
  if (domain !== 'concept') return null;
  const panels: TrayPanel[] = [];
  for (const id of layout.floating) {
    if (layout.hidden.includes(id)) continue;
    const panel = CONCEPT_TRAY.find(entry => entry.id === id);
    if (panel !== undefined) panels.push(panel);
  }
  if (panels.length === 0) return null;
  return (
    <div className="concept-floating-trays">
      {panels.map(panel => <FloatingTray key={panel.id} panel={panel} />)}
    </div>
  );
}
