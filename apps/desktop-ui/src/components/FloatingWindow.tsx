// The one floating-window container.
//
// Every movable chrome window uses it: the left-column palettes are
// `container="layer"` width-only windows inside `.palette-layer`, and the SQL
// console is a `container="viewport"` fixed window resizable in both axes.
// The container owns placement, stacking, the pointer session, the resize
// grips and the per-window store; each panel supplies only its class name, its
// drag handle selector, its limits/default and its children.
//
// Why one container matters beyond reuse: opening, moving, resizing or closing
// a layer window never changes the `.native-input` rect, so the host receives no
// resize report and never re-presents the CAD surface. A viewport window
// (portalled to `document.body`) likewise paints above the drawing without
// touching its layout.
//
// Geometry is a module-level store keyed by `windowKey`, read through
// `useSyncExternalStore`, so closing and reopening a window restores where the
// user left it. There is deliberately no `localStorage` persistence.
import React, { useLayoutEffect, useRef, useState, useSyncExternalStore } from 'react';
import { createPortal } from 'react-dom';
import { isDragHandleTarget } from '../layout/palette-window.ts';
import type { DragTargetLike } from '../layout/palette-window.ts';
import {
  clampFloatingGeometry,
  moveFloatingGeometry,
  resizeFloatingGeometry,
} from '../layout/floating-window.ts';
import type {
  FloatingGeometry,
  FloatingLayerSize,
  FloatingLimits,
  FloatingResizeAxes,
} from '../layout/floating-window.ts';

export interface FloatingWindowProps {
  /** Stable identity for the geometry store; survives close/reopen. */
  readonly windowKey: string;
  /** The frame's DOM class; also the hook for its CSS position/z styling. */
  readonly frameClassName: string;
  /** `layer` measures the parent element; `viewport` measures the window. */
  readonly container?: 'layer' | 'viewport';
  /** Selector on a child that starts a move (the title bar). */
  readonly dragHandle: string;
  /** Which axes the resize grips change. Defaults to width only. */
  readonly axes?: FloatingResizeAxes;
  readonly minWidth: number;
  readonly maxWidth: number;
  readonly minHeight?: number;
  /** Stacking base; a press raises the window above its own stack group. */
  readonly initialZ?: number;
  /** Stack group whose presses raise each other (default: `default`). */
  readonly stackGroup?: string;
  /** A single-window group opts out of raising; it has nothing to rise above. */
  readonly raiseOnPress?: boolean;
  /** Windows sharing a group receive `applyFloatingWidthPreset` updates. */
  readonly presetGroup?: string;
  /** The first placement for the measured layer. */
  readonly defaultGeometry: (layer: FloatingLayerSize) => FloatingGeometry;
  /** Accessible name for the resize grips. */
  readonly resizeLabel: string;
  /** One keyboard resize step. Defaults to 16. */
  readonly resizeStep?: number;
  readonly role?: React.AriaRole;
  readonly ariaLabel?: string;
  readonly testId?: string;
  readonly children: React.ReactNode;
}

interface WindowState {
  readonly geometry: FloatingGeometry;
  readonly z: number;
  /** The preset group this window belongs to (palettes share one). */
  readonly presetGroup?: string;
  /** The user moved or resized this window; its default is never reapplied. */
  readonly touched: boolean;
  /** The first real layer measurement has already chosen the default. */
  readonly sized: boolean;
}

/** What the store helpers need from the mounting window. */
interface WindowContext {
  readonly key: string;
  readonly initialZ: number;
  readonly stackGroup: string;
  readonly presetGroup: string | undefined;
  readonly create: () => FloatingGeometry;
}

const STATES = new Map<string, WindowState>();
const LISTENERS = new Set<() => void>();
/** Highest z assigned per stack group. */
const STACK_TOP = new Map<string, number>();
/** Last width applied per preset group, for windows created afterwards. */
const PRESETS = new Map<string, number>();

function notify(): void {
  for (const listener of [...LISTENERS]) listener();
}

function subscribe(listener: () => void): () => void {
  LISTENERS.add(listener);
  return () => { LISTENERS.delete(listener); };
}

function rememberStack(ctx: WindowContext): void {
  STACK_TOP.set(ctx.stackGroup, Math.max(STACK_TOP.get(ctx.stackGroup) ?? ctx.initialZ, ctx.initialZ));
}

/** Read (creating on first use) one window's state. Stable across renders. */
function stateOf(ctx: WindowContext): WindowState {
  const existing = STATES.get(ctx.key);
  if (existing) return existing;
  const preset = ctx.presetGroup === undefined ? undefined : PRESETS.get(ctx.presetGroup);
  const geometry = ctx.create();
  const created: WindowState = {
    geometry: preset === undefined ? geometry : { ...geometry, width: preset },
    z: ctx.initialZ,
    presetGroup: ctx.presetGroup,
    // A preset is an explicit width: the responsive default must not undo it.
    touched: preset !== undefined,
    sized: preset !== undefined,
  };
  rememberStack(ctx);
  STATES.set(ctx.key, created);
  return created;
}

function setGeometry(ctx: WindowContext, geometry: FloatingGeometry): void {
  const current = stateOf(ctx);
  // Any explicit geometry change is the user's: once touched, the measured
  // default must never overwrite the window again.
  STATES.set(ctx.key, { ...current, geometry, touched: true, sized: true });
  notify();
}

/**
 * Apply the first real measurement's default once, and only while the user has
 * done nothing to the window. `sized` makes it a one-time decision, so a later
 * layer resize does not rewrite a geometry the user never set either.
 */
function applyMeasuredDefault(ctx: WindowContext, geometry: FloatingGeometry): void {
  const current = stateOf(ctx);
  if (current.touched || current.sized) return;
  const changed = current.geometry.left !== geometry.left
    || current.geometry.top !== geometry.top
    || current.geometry.width !== geometry.width
    || current.geometry.height !== geometry.height;
  STATES.set(ctx.key, { ...current, geometry, sized: true });
  if (changed) notify();
}

function raise(ctx: WindowContext): void {
  const current = stateOf(ctx);
  const top = STACK_TOP.get(ctx.stackGroup) ?? ctx.initialZ;
  // Pressing the window that is already on top is not a stacking change, so it
  // costs no re-render (and cannot disturb a focused control).
  if (current.z === top) return;
  const z = Math.max(top, current.z) + 1;
  STACK_TOP.set(ctx.stackGroup, z);
  STATES.set(ctx.key, { ...current, z });
  notify();
}

/**
 * Apply a workspace preset's panel width to every window in `presetGroup` and
 * to the group's windows created later. Each window clamps it at render time,
 * so an over-wide preset on a narrow drawing is narrowed rather than clipped.
 */
export function applyFloatingWidthPreset(group: string, width: number): void {
  if (!Number.isFinite(width) || width <= 0) return;
  const value = Math.round(width);
  PRESETS.set(group, value);
  for (const [key, state] of STATES) {
    if (state.presetGroup !== group) continue;
    STATES.set(key, {
      ...state,
      geometry: { ...state.geometry, width: value },
      touched: true,
      sized: true,
    });
  }
  notify();
}

/** Clear a group's preset width (tests; a fresh document starts responsive again). */
export function clearFloatingWidthPreset(group: string): void {
  PRESETS.delete(group);
}

/** The viewport in CSS px; a host without `window` gets a desktop-sized guess. */
function readViewport(): FloatingLayerSize {
  if (typeof window === 'undefined') return { width: 1280, height: 800 };
  return { width: window.innerWidth, height: window.innerHeight };
}

interface DragSession {
  readonly mode: 'move' | 'east' | 'south' | 'southeast';
  readonly pointerId: number;
  readonly startX: number;
  readonly startY: number;
  readonly origin: FloatingGeometry;
  readonly layer: FloatingLayerSize;
}

export function FloatingWindow({
  windowKey,
  frameClassName,
  container = 'layer',
  dragHandle,
  axes = 'width',
  minWidth,
  maxWidth,
  minHeight = 0,
  initialZ = 0,
  stackGroup = 'default',
  raiseOnPress = true,
  presetGroup,
  defaultGeometry,
  resizeLabel,
  resizeStep = 16,
  role,
  ariaLabel,
  testId,
  children,
}: FloatingWindowProps) {
  const frameRef = useRef<HTMLDivElement | null>(null);
  const dragRef = useRef<DragSession | null>(null);
  const [dragging, setDragging] = useState(false);
  const [layer, setLayer] = useState<FloatingLayerSize | null>(
    container === 'viewport' ? readViewport : null,
  );
  // The factory closes over the latest props without re-creating existing state.
  const defaultsRef = useRef(defaultGeometry);
  defaultsRef.current = defaultGeometry;
  const create = () => defaultsRef.current({ width: 0, height: 0 });
  const ctx: WindowContext = {
    key: windowKey,
    initialZ,
    stackGroup,
    presetGroup,
    create,
  };

  const state = useSyncExternalStore(
    subscribe,
    () => stateOf(ctx),
    () => stateOf(ctx),
  );

  // Measure the layer (the parent element) or the viewport, and keep doing so
  // when it changes: a window moved on a wide drawing must stay reachable after
  // the OS window shrinks.
  useLayoutEffect(() => {
    if (container === 'viewport') {
      const refresh = () => setLayer(readViewport());
      refresh();
      if (typeof window === 'undefined') return;
      window.addEventListener('resize', refresh);
      return () => window.removeEventListener('resize', refresh);
    }
    const parent = frameRef.current?.parentElement ?? null;
    if (!parent) return;
    const refresh = () => setLayer({ width: parent.clientWidth, height: parent.clientHeight });
    refresh();
    if (typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver(refresh);
    observer.observe(parent);
    return () => observer.disconnect();
  }, [container]);

  // First real measurement chooses the default placement. It runs once per
  // window (`sized`) and never while `touched`, so a drag/resize is final.
  const measuredWidth = layer?.width ?? 0;
  const measuredHeight = layer?.height ?? 0;
  useLayoutEffect(() => {
    if (measuredWidth <= 0 || measuredHeight <= 0) return;
    applyMeasuredDefault(ctx, defaultsRef.current({ width: measuredWidth, height: measuredHeight }));
    // `ctx` is rebuilt every render on purpose: only the measured size and key
    // decide when the one-time default runs.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [measuredWidth, measuredHeight, windowKey]);

  const limits: FloatingLimits = { minWidth, maxWidth, minHeight };
  const view = layer === null
    ? state.geometry
    : clampFloatingGeometry(state.geometry, layer, limits, axes);

  function startSession(mode: DragSession['mode'], event: React.PointerEvent<HTMLElement>): void {
    if (event.button !== 0) return;
    const measured = layer ?? readViewport();
    event.preventDefault();
    frameRef.current?.setPointerCapture?.(event.pointerId);
    dragRef.current = {
      mode,
      pointerId: event.pointerId,
      startX: event.clientX,
      startY: event.clientY,
      origin: view,
      layer: measured,
    };
    setDragging(true);
  }

  function onPointerDown(event: React.PointerEvent<HTMLDivElement>): void {
    if (event.button !== 0) return;
    const target = event.target as Element;
    if (!target.closest?.(dragHandle)) return;
    if (!isDragHandleTarget(event.target as unknown as DragTargetLike)) return;
    startSession('move', event);
  }

  function onGripPointerDown(mode: 'east' | 'south' | 'southeast') {
    return (event: React.PointerEvent<HTMLDivElement>) => startSession(mode, event);
  }

  function onPointerMove(event: React.PointerEvent<HTMLDivElement>): void {
    const session = dragRef.current;
    if (!session || session.pointerId !== event.pointerId) return;
    event.preventDefault();
    const deltaX = event.clientX - session.startX;
    const deltaY = event.clientY - session.startY;
    if (session.mode === 'move') {
      setGeometry(ctx, moveFloatingGeometry(session.origin, deltaX, deltaY, session.layer, limits, axes));
      return;
    }
    const width = session.origin.width
      + (session.mode === 'east' || session.mode === 'southeast' ? deltaX : 0);
    const height = (session.origin.height ?? minHeight)
      + (session.mode === 'south' || session.mode === 'southeast' ? deltaY : 0);
    setGeometry(ctx, resizeFloatingGeometry(session.origin, width, height, session.layer, limits, axes));
  }

  function endSession(event: React.PointerEvent<HTMLDivElement>): void {
    const session = dragRef.current;
    if (!session || session.pointerId !== event.pointerId) return;
    dragRef.current = null;
    setDragging(false);
    const node = frameRef.current;
    if (node?.hasPointerCapture?.(event.pointerId)) node.releasePointerCapture(event.pointerId);
  }

  function onKeyDown(event: React.KeyboardEvent<HTMLDivElement>): void {
    const horizontal = event.key === 'ArrowLeft' || event.key === 'ArrowRight';
    const vertical = event.key === 'ArrowUp' || event.key === 'ArrowDown';
    if (axes === 'width' ? !horizontal : !horizontal && !vertical) return;
    event.preventDefault();
    const width = view.width + (event.key === 'ArrowRight'
      ? resizeStep
      : event.key === 'ArrowLeft' ? -resizeStep : 0);
    const height = (view.height ?? minHeight) + (event.key === 'ArrowDown'
      ? resizeStep
      : event.key === 'ArrowUp' ? -resizeStep : 0);
    const measured = layer ?? readViewport();
    setGeometry(ctx, resizeFloatingGeometry(view, width, height, measured, limits, axes));
  }

  const maximumWidth = layer === null
    ? Math.max(minWidth, view.width)
    : Math.max(minWidth, Math.min(maxWidth, Math.round(layer.width)));

  const frame = (
    <div
      ref={frameRef}
      className={[frameClassName, dragging ? 'is-dragging' : ''].filter(Boolean).join(' ')}
      style={axes === 'both'
        ? { left: view.left, top: view.top, width: view.width, height: view.height, zIndex: state.z }
        // A width-only window is content-sized vertically; never paint past the
        // layer's bottom edge (the palette body is its own scroller).
        : { left: view.left, top: view.top, width: view.width, maxHeight: `calc(100% - ${view.top}px)`, zIndex: state.z }}
      role={role}
      aria-label={ariaLabel}
      data-testid={testId}
      onPointerDownCapture={raiseOnPress ? () => raise(ctx) : undefined}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={endSession}
      onPointerCancel={endSession}
    >
      {children}
      {axes === 'width' ? (
        <div
          className={`${frameClassName}__resize`}
          role="separator"
          aria-orientation="vertical"
          aria-label={resizeLabel}
          aria-valuemin={minWidth}
          aria-valuemax={maximumWidth}
          aria-valuenow={Math.round(view.width)}
          tabIndex={0}
          onPointerDown={onGripPointerDown('east')}
          onKeyDown={onKeyDown}
        />
      ) : (
        <>
          <div
            className={`${frameClassName}__resize ${frameClassName}__resize--east`}
            role="separator"
            aria-orientation="vertical"
            aria-label={resizeLabel}
            aria-valuemin={minWidth}
            aria-valuemax={maximumWidth}
            aria-valuenow={Math.round(view.width)}
            onPointerDown={onGripPointerDown('east')}
          />
          <div
            className={`${frameClassName}__resize ${frameClassName}__resize--south`}
            role="separator"
            aria-orientation="horizontal"
            aria-label={resizeLabel}
            aria-valuemin={minHeight}
            aria-valuenow={Math.round(view.height ?? minHeight)}
            onPointerDown={onGripPointerDown('south')}
          />
          <div
            className={`${frameClassName}__resize ${frameClassName}__resize--southeast`}
            role="separator"
            aria-label={resizeLabel}
            aria-valuemin={minWidth}
            aria-valuenow={Math.round(view.width)}
            tabIndex={0}
            onPointerDown={onGripPointerDown('southeast')}
            onKeyDown={onKeyDown}
          />
        </>
      )}
    </div>
  );

  return container === 'viewport' && typeof document !== 'undefined'
    ? createPortal(frame, document.body)
    : frame;
}
