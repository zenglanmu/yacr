// ViewCube: the orientation cube with compass, a floating overlay over the
// drawing area's top-right corner (left of the navigation rail), never part of
// the dock column.
//
// It is DOM chrome painted over the CAD surface, but it is its own layer
// (`.viewball-layer`, `z-index: 6`): above the CAD carriers and the dock (`5`),
// below the floating palettes (`10`) and the notice layers. The 56px rail is
// unchanged, so the cube never takes drawing width or widens the dock; on the
// compact layout it moves to the drawing's top-left corner, away from the dock
// card at the top-right.
//
// The cube itself is a **2D canvas**: six labelled faces, a decorative compass
// ring, highlighted faces, edges and corners, drawn from the host's own camera
// basis (`cad_status.view` through the volatile store, so a free orbit
// re-renders only this leaf and never the shell). Every application domain uses
// the same reference-style cube — there is no domain-dependent shape branch. A
// new `Vec3` basis per host frame is the only redraw trigger; there is no
// animation loop and no invented camera.
//
// Interaction has three paths, like the reference cube:
//
//   * a click on a visible face (a pointer movement under `CLICK_SLOP_PX`) is the
//     corresponding **standard view**, sent through `runStandardView` with the
//     same admission rules as the ribbon;
//   * a click on a visible edge or corner is the supported **standard view
//     nearest** to that part (`partStandardView`): the isometric view for the
//     three visible faces, otherwise the adjacent face view. It never invents a
//     view name outside the seven the host already accepts;
//   * a primary-button drag is a real **orbit** (`cad_orbit`), coalesced to one
//     request per animation frame, and only when `orbitAvailable` says the carrier
//     and the current view allow it. A refused request stops the gesture; the
//     host's own `cad_status.error` is the eventual verdict either way.
//
// The canvas is decoration (`aria-hidden`): the six directions, the twelve
// edges and the eight corners stay real, focusable buttons in an `sr-only` list,
// so keyboard and screen-reader users get the same labels, titles and disabled
// reasons, and focusing one highlights its part on the canvas. A
// `null`/degenerate basis, or a canvas that cannot get a 2D context, renders an
// explicit unavailable state — never a blank box. The small button at the
// upper-right corner opens the same context menu the right click does.
import React, { useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { Icon } from '../icons.tsx';
import { useI18n, useShell } from '../context.ts';
import { volatileStatusStore } from '../cad/status-cadence.ts';
import { navigationSettings, viewCubeBasis, viewCubeVisible } from '../cad/viewcube.ts';
import type { ViewCubeBasis } from '../cad/viewcube.ts';
import type { CadViewOrientation } from '../cad/cad-status.ts';
import { CUBE_CORNERS, CUBE_EDGES, drawCube, partStandardView, pickCube, pickCubePart, projectCube, readCubePalette, SPHERE_DIRECTIONS } from '../cad/viewcube-canvas.ts';
import type { CubeCorner, CubeEdge, CubePalette, SphereDirectionId, SpherePoint } from '../cad/viewcube-canvas.ts';
import { OrbitDrag, orbitAvailable, orbitDelta, orbitRadiansPerPixel, orbitUnavailableReasonKey, ORBIT_NEEDS_3D_KEY } from '../cad/orbit.ts';
import { standardViewAvailable, standardViewUnavailableReasonKey } from '../cad/view3d.ts';
import { THEME_ATTRIBUTE } from '../theme/theme.ts';
import { useViewCubeContextMenu } from './ViewCubeContextMenu.tsx';
import type { ViewCubeContextMenuHandle } from './ViewCubeContextMenu.tsx';
import './viewcube.css';

/** A pointer that travels less than this many CSS px is a click, not a drag. */
const CLICK_SLOP_PX = 4;

/**
 * The catalog key of each direction's accessible name. The canvas paints the
 * shorter `viewcube.short.*` labels; the hidden buttons keep the full names.
 */
const DIRECTION_LABEL_KEYS: Readonly<Record<SphereDirectionId, string>> = {
  front: 'viewcube.face.front',
  back: 'viewcube.face.back',
  left: 'viewcube.face.left',
  right: 'viewcube.face.right',
  top: 'viewcube.face.top',
  bottom: 'viewcube.face.bottom',
};

/** The direction definition by painted id (the canvas table is the single source). */
const DIRECTION_BY_ID: ReadonlyMap<SphereDirectionId, (typeof SPHERE_DIRECTIONS)[number]> =
  new Map(SPHERE_DIRECTIONS.map(direction => [direction.id, direction]));

/** Every clickable edge and corner, in the hidden-button order. */
const ADJACENT_PARTS: readonly (CubeEdge | CubeCorner)[] = [...CUBE_EDGES, ...CUBE_CORNERS];

/** One in-progress pointer gesture on the canvas. */
interface PointerGesture {
  readonly pointerId: number;
  readonly startX: number;
  readonly startY: number;
  lastX: number;
  lastY: number;
  /** Whether the pointer passed the click slop (a drag, not a click). */
  dragging: boolean;
  /** The coalescer, or `null` when this carrier/view cannot orbit. */
  readonly orbit: OrbitDrag | null;
}

/** The Home/isometric target, clickable in both cube states. */
function HomeButton() {
  const { t } = useI18n();
  const shell = useShell();
  const enabled = standardViewAvailable(shell, 'isometric');
  const label = t('viewcube.home');
  const refusal = t(standardViewUnavailableReasonKey(shell, 'isometric'), { command: label });
  return (
    <button
      type="button"
      className="viewcube__home"
      disabled={!enabled}
      aria-label={label}
      title={enabled ? label : `${label} — ${refusal}`}
      onClick={() => shell.runStandardView('isometric')}
    >
      <Icon name="home" size={15} />
    </button>
  );
}

/** The small menu button at the box's upper-right corner. */
function MenuButton({ onOpen }: { readonly onOpen: (event: React.MouseEvent<HTMLElement>) => void }) {
  const { t } = useI18n();
  const menuLabel = t('viewcube.title');
  return (
    <button
      type="button"
      className="viewcube__menu"
      aria-label={menuLabel}
      aria-haspopup="menu"
      title={menuLabel}
      onClick={onOpen}
    >
      <Icon name="chevronDown" size={11} />
    </button>
  );
}

/** The honest "nothing can be drawn" frame: an icon and the explicit sentence. */
function Fallback({ message }: { readonly message: string }) {
  return (
    <div className="viewcube__unavailable" role="img" aria-label={message} title={message}>
      <Icon name="view" size={20} />
    </div>
  );
}

/**
 * The floating orientation cube.
 *
 * Visibility is host truth: `NAVVCUBEDISPLAY`'s class bit plus the matching
 * `DISPLAYVIEWCUBEIN2D/3D` gate. Hidden means **nothing** is rendered (no empty
 * frame, no fake cube). Before the first status answer there is no host truth
 * to apply, so the cube is not rendered either.
 */
export function ViewCube() {
  const { t } = useI18n();
  const shell = useShell();
  // The live basis only: subscribing here keeps a 60 Hz orbit out of the shell.
  const view = useSyncExternalStore(
    volatileStatusStore.subscribe,
    volatileStatusStore.getView,
    volatileStatusStore.getView,
  );
  // The start page has no drawing and therefore no authoritative viewport;
  // there is nothing for the cube to orient. The rail still renders beside it.
  const visible = Boolean(shell.status)
    && shell.documentVisible
    && viewCubeVisible(view, navigationSettings(shell.status?.navigation));
  const cubeMenu = useViewCubeContextMenu(visible);
  if (!visible) return null;
  const title = t('viewcube.title');
  const basis = viewCubeBasis(view);
  if (!view || !basis) {
    return (
      <div
        className="viewcube viewcube--unavailable"
        role="group"
        aria-label={title}
        onContextMenu={cubeMenu.onContextMenu}
        onKeyDown={cubeMenu.onKeyDown}
      >
        <Fallback message={t('viewcube.orientation_unavailable')} />
        <HomeButton />
        <MenuButton onOpen={cubeMenu.onMenuClick} />
        {cubeMenu.menu}
      </div>
    );
  }
  return <CubeStage basis={basis} orientation={view} menu={cubeMenu} />;
}

/**
 * The live cube: canvas, hidden face/edge/corner buttons, Home and the menu.
 *
 * A separate component so the render/resize/theme hooks always run in the same
 * order: the parent returns early for the unavailable states.
 */
function CubeStage({ basis, orientation, menu }: {
  readonly basis: ViewCubeBasis;
  readonly orientation: CadViewOrientation;
  readonly menu: ViewCubeContextMenuHandle;
}) {
  const { t, locale } = useI18n();
  const shell = useShell();
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const gestureRef = useRef<PointerGesture | null>(null);
  const [size, setSize] = useState(0);
  const [palette, setPalette] = useState<CubePalette | null>(null);
  const [fontFamily, setFontFamily] = useState('');
  const [themeRead, setThemeRead] = useState(false);
  const [failed, setFailed] = useState(false);
  const [hover, setHover] = useState<SphereDirectionId | null>(null);
  const [hoverPart, setHoverPart] = useState<CubeEdge | CubeCorner | null>(null);
  const [focus, setFocus] = useState<SphereDirectionId | null>(null);
  const [focusPart, setFocusPart] = useState<CubeEdge | CubeCorner | null>(null);

  const title = t('viewcube.title');
  // The painted face labels follow the active catalog. The memo rebuilds only
  // when the translator/language changes, and the paint effect depends on it,
  // so switching language repaints the canvas instead of keeping stale labels.
  const faceLabels = useMemo<Partial<Record<SphereDirectionId, string>>>(() => ({
    front: t('viewcube.short.front'),
    back: t('viewcube.short.back'),
    right: t('viewcube.short.right'),
    left: t('viewcube.short.left'),
    top: t('viewcube.short.top'),
    bottom: t('viewcube.short.bottom'),
  }), [t, locale]);
  const orbitEnabled = orbitAvailable({ ...shell, view: orientation });
  const orbitReasonKey = orbitUnavailableReasonKey({ ...shell, view: orientation });
  // The user's 3D drag rate (`cad_status.navigation`), a single multiplier for
  // the mouse and for touch. A host that predates the field keeps the base rate
  // (`?? 100`), and `orbitRadiansPerPixel` refuses a malformed percentage.
  const orbitRate = orbitRadiansPerPixel(
    shell.status?.navigation?.orbitSensitivityPercent ?? 100,
  );
  // The cube's own 3D sentence is more useful here than the shared ribbon one;
  // every other reason (no document, carrier refusal) is already cube-neutral.
  const orbitHint = orbitEnabled
    ? t('viewcube.orbit_hint')
    : t(orbitReasonKey === ORBIT_NEEDS_3D_KEY ? 'viewcube.orbit_needs_3d' : orbitReasonKey, {
      command: t('view.orbit_label'),
    });
  const groupTitle = `${title} — ${orbitHint} — ${t('viewcube.standard_only')}`;
  const disabled = SPHERE_DIRECTIONS
    .filter(direction => !standardViewAvailable(shell, direction.view))
    .map(direction => direction.id);
  const disabledKey = disabled.join(',');
  // The faces currently turned toward the viewer; the edge/corner target view
  // uses this only to break a tie toward a side the user cannot see.
  const visibleFaces = projectCube(basis, size)
    .filter(face => face.visible)
    .map(face => face.id);

  // The canvas' CSS size is the drawing's coordinate space: `projectCube` and a
  // pointer position both use CSS px inside this square. Reading it once on
  // mount covers a canvas that is already laid out; the observer covers a layout
  // change (desktop <-> compact) and a window/DOM zoom.
  useLayoutEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const measure = (): void => {
      const width = canvas.getBoundingClientRect().width;
      if (!(width > 0)) return;
      setSize(current => (Math.abs(current - width) < 0.01 ? current : width));
    };
    measure();
    if (typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver(measure);
    observer.observe(canvas);
    return () => observer.disconnect();
  }, []);

  // The theme is a document attribute, and canvas colours are not inherited from
  // CSS: the tokens are re-read whenever `<html data-theme>` changes, so the
  // light theme is real rather than the dark palette painted once at mount. The
  // label font comes from `--font-ui` (a custom property on `:root`); `html`'s
  // own computed `font-family` is the UA default, not the chrome's.
  useLayoutEffect(() => {
    if (typeof window === 'undefined' || typeof document === 'undefined') return;
    const read = (): void => {
      const style = window.getComputedStyle(document.documentElement);
      setPalette(readCubePalette(token => style.getPropertyValue(token)));
      setFontFamily(style.getPropertyValue('--font-ui').trim());
      setThemeRead(true);
    };
    read();
    if (typeof MutationObserver === 'undefined') return;
    const observer = new MutationObserver(read);
    observer.observe(document.documentElement, {
      attributes: true,
      // The application-domain presets can change the accent the cube reads; a
      // domain switch is a colour change the canvas must read, like a theme switch.
      attributeFilter: [THEME_ATTRIBUTE, 'data-domain'],
    });
    return () => observer.disconnect();
  }, []);

  // One paint per changed input (host basis, box size, hover/focus, theme,
  // admission). No rAF loop: an idle cube costs nothing.
  useLayoutEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas || size <= 0 || !palette) return;
    const ratio = typeof window === 'undefined' ? 1 : window.devicePixelRatio || 1;
    const physical = Math.max(1, Math.round(size * ratio));
    if (canvas.width !== physical) canvas.width = physical;
    if (canvas.height !== physical) canvas.height = physical;
    let ctx: CanvasRenderingContext2D | null = null;
    try {
      ctx = canvas.getContext('2d');
    } catch {
      ctx = null;
    }
    if (!ctx) {
      setFailed(true);
      return;
    }
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
    drawCube(ctx, basis, size, palette, {
      hover,
      hoverPart,
      focus,
      focusPart,
      disabled,
      fontFamily,
      labels: faceLabels,
    });
  }, [basis, size, palette, fontFamily, hover, hoverPart, focus, focusPart, disabledKey, locale, faceLabels]);

  // An unmount mid-drag (the layer hides the cube, the view switches to 2D) must
  // stop the coalescer: no queued frame may fire against a gone canvas.
  useLayoutEffect(() => () => {
    gestureRef.current?.orbit?.end();
    gestureRef.current = null;
  }, []);

  /** A pointer position in the canvas' CSS-px coordinate space. */
  const localPoint = (event: React.PointerEvent<HTMLCanvasElement>): SpherePoint => {
    const rect = event.currentTarget.getBoundingClientRect();
    return { x: event.clientX - rect.left, y: event.clientY - rect.top };
  };

  /** Send the existing standard view nearest to a clicked/focused edge or corner. */
  const runPart = (part: CubeEdge | CubeCorner): void => {
    const view = partStandardView(part, visibleFaces);
    if (!standardViewAvailable(shell, view)) return;
    shell.runStandardView(view);
  };

  const handlePointerDown = (event: React.PointerEvent<HTMLCanvasElement>): void => {
    // Primary button/pen only: a right-click is the context menu, never an orbit.
    // A second touch contact is ignored outright so a pinch cannot hijack (or
    // orphan) the gesture already in progress.
    if (event.button !== 0 || !event.isPrimary || gestureRef.current) return;
    try {
      event.currentTarget.setPointerCapture(event.pointerId);
    } catch {
      // Capture is a nicety; the pointerup/lostpointercapture pair still ends
      // the gesture if the engine refuses it.
    }
    gestureRef.current = {
      pointerId: event.pointerId,
      startX: event.clientX,
      startY: event.clientY,
      lastX: event.clientX,
      lastY: event.clientY,
      dragging: false,
      orbit: orbitEnabled ? new OrbitDrag({ send: (yaw, pitch, phase) => shell.runOrbit(yaw, pitch, phase) }) : null,
    };
  };

  const handlePointerMove = (event: React.PointerEvent<HTMLCanvasElement>): void => {
    const gesture = gestureRef.current;
    if (!gesture || gesture.pointerId !== event.pointerId) {
      const point = localPoint(event);
      // An edge/corner under the pointer owns the highlight; the face picker
      // only runs in the interior of a face.
      const part = pickCubePart(basis, point, size);
      setHoverPart(current => (current?.id === part?.id ? current : part));
      if (part) {
        setHover(null);
        return;
      }
      const next = pickCube(basis, point, size);
      setHover(current => (current === next ? current : next));
      return;
    }
    const from: readonly [number, number] = [gesture.lastX, gesture.lastY];
    const to: readonly [number, number] = [event.clientX, event.clientY];
    gesture.lastX = to[0];
    gesture.lastY = to[1];
    if (!gesture.dragging) {
      const travelled = Math.hypot(to[0] - gesture.startX, to[1] - gesture.startY);
      if (travelled < CLICK_SLOP_PX) return;
      gesture.dragging = true;
      setHover(null);
      setHoverPart(null);
    }
    if (!gesture.orbit) return;
    const delta = orbitDelta(from, to, orbitRate);
    gesture.orbit.push(delta.yaw, delta.pitch);
  };

  const handlePointerUp = (event: React.PointerEvent<HTMLCanvasElement>): void => {
    const gesture = gestureRef.current;
    if (!gesture || gesture.pointerId !== event.pointerId) return;
    gestureRef.current = null;
    if (gesture.orbit) {
      // Drain the movement the last frame had not sent yet, then end the gesture
      // for good. A refusal already stopped the coalescer, so this is not a retry.
      gesture.orbit.flush();
      gesture.orbit.end();
    }
    if (gesture.dragging) {
      // A drag is a navigation gesture, not a face click. When the view/carrier
      // cannot orbit (the 2D plan, a carrier without a 3D camera) say why
      // through the shared banner: a cube that looks draggable must not be a
      // silent no-op. The title already carries the same sentence for hover.
      if (!gesture.orbit) shell.reportError(orbitHint);
      return;
    }
    const point = localPoint(event);
    // An edge or corner is a real target: it sends the nearest existing view.
    const part = pickCubePart(basis, point, size);
    if (part) {
      runPart(part);
      return;
    }
    const id = pickCube(basis, point, size);
    if (!id) return;
    const direction = DIRECTION_BY_ID.get(id);
    if (!direction) return;
    // Same admission as the hidden buttons: a direction the carrier refuses is inert.
    if (!standardViewAvailable(shell, direction.view)) return;
    shell.runStandardView(direction.view);
  };

  const endGesture = (): void => {
    const gesture = gestureRef.current;
    gestureRef.current = null;
    // A cancelled capture ends the drag without inventing a camera move.
    gesture?.orbit?.end();
  };

  return (
    <div
      className="viewcube"
      role="group"
      aria-label={title}
      title={groupTitle}
      data-shape="cube"
      onContextMenu={menu.onContextMenu}
      onKeyDown={menu.onKeyDown}
    >
      {failed || (themeRead && !palette) ? (
        <Fallback message={t('viewcube.render_unavailable')} />
      ) : (
        <div className="viewcube__stage">
          <canvas
            ref={canvasRef}
            className="viewcube__canvas"
            aria-hidden="true"
            onPointerDown={handlePointerDown}
            onPointerMove={handlePointerMove}
            onPointerUp={handlePointerUp}
            onPointerCancel={endGesture}
            onLostPointerCapture={endGesture}
            onPointerLeave={() => {
              setHover(null);
              setHoverPart(null);
            }}
          />
        </div>
      )}
      {/* Real, focusable directions for keyboard and AT users. They are visually
          hidden; focusing one highlights its face on the canvas, so focus stays
          visible. */}
      <div className="sr-only">
        {SPHERE_DIRECTIONS.map(direction => {
          const enabled = standardViewAvailable(shell, direction.view);
          const label = t(DIRECTION_LABEL_KEYS[direction.id]);
          const refusal = t(standardViewUnavailableReasonKey(shell, direction.view), { command: label });
          return (
            <button
              key={direction.id}
              type="button"
              disabled={!enabled}
              aria-label={label}
              title={enabled ? label : `${label} — ${refusal}`}
              onFocus={() => setFocus(direction.id)}
              onBlur={() => setFocus(current => (current === direction.id ? null : current))}
              onClick={() => shell.runStandardView(direction.view)}
            >
              {label}
            </button>
          );
        })}
        {ADJACENT_PARTS.map(part => {
          const targetView = partStandardView(part, visibleFaces);
          const partEnabled = standardViewAvailable(shell, targetView);
          const partLabel = part.faces.map(face => t(DIRECTION_LABEL_KEYS[face])).join(' / ');
          const partRefusal = t(standardViewUnavailableReasonKey(shell, targetView), { command: partLabel });
          return (
            <button
              key={part.id}
              type="button"
              disabled={!partEnabled}
              aria-label={partLabel}
              title={partEnabled ? partLabel : `${partLabel} — ${partRefusal}`}
              onFocus={() => setFocusPart(part)}
              onBlur={() => setFocusPart(current => (current?.id === part.id ? null : current))}
              onClick={() => runPart(part)}
            >
              {partLabel}
            </button>
          );
        })}
      </div>
      <HomeButton />
      <MenuButton onOpen={menu.onMenuClick} />
      {menu.menu}
    </div>
  );
}
