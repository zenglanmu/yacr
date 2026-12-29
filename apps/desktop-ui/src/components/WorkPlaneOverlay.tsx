// The live work-plane grid overlay: a display-only SVG layer over the CAD
// viewport, drawn from the host's own `cad_status.ucs` work plane and the live
// camera. It is pointer-transparent so it never steals a drawing press, and it
// renders nothing unless `WORKPLANESHOW` (projected as
// `cad_status.ucs.workPlaneVisible`) is on and a document is visible.
import React, { useLayoutEffect, useState, useSyncExternalStore } from 'react';
import { useShell } from '../context.ts';
import { volatileStatusStore } from '../cad/status-cadence.ts';
import {
  projectWorkPlaneGrid,
  workPlaneGridCellSize,
  workPlaneOverlayVisible,
} from '../cad/work-plane-overlay.ts';
import type {
  CadCamera,
  CadUcs,
  CadViewOrientation,
} from '../cad/cad-status.ts';

interface OverlaySize {
  readonly width: number;
  readonly height: number;
}

const EMPTY_SIZE: OverlaySize = Object.freeze({ width: 0, height: 0 });

export function WorkPlaneOverlay() {
  const shell = useShell();
  // The view rides the volatile per-frame lane, exactly like the UCS icon and
  // ViewCube, so orbiting updates the grid without re-rendering the shell tree.
  const liveView = useSyncExternalStore(
    volatileStatusStore.subscribe,
    volatileStatusStore.getView,
    volatileStatusStore.getView,
  );
  // The overlay fills `.workspace__canvas`; measure that box so the projected
  // pixel coordinates match the native CAD surface underneath.
  const [node, setNode] = useState<HTMLDivElement | null>(null);
  const [size, setSize] = useState<OverlaySize>(EMPTY_SIZE);
  useLayoutEffect(() => {
    if (!node) return;
    const measure = (): void => {
      const rect = node.getBoundingClientRect();
      const width = rect.width;
      const height = rect.height;
      if (!(width > 0) || !(height > 0)) return;
      setSize(current => (
        Math.abs(current.width - width) < 0.5 && Math.abs(current.height - height) < 0.5
          ? current
          : { width, height }
      ));
    };
    measure();
    if (typeof ResizeObserver === 'undefined') return;
    const observer = new ResizeObserver(measure);
    observer.observe(node);
    return () => observer.disconnect();
  }, [node]);

  const ucs = shell.status?.ucs as CadUcs | undefined;
  if (!shell.status || !shell.documentVisible) return null;
  if (!workPlaneOverlayVisible(ucs)) return null;
  const view = liveView
    ?? (shell.status.view as CadViewOrientation | null | undefined)
    ?? null;
  const camera = (shell.status.camera as CadCamera | null | undefined) ?? null;
  const grid = size.width > 0 && size.height > 0 && ucs
    ? projectWorkPlaneGrid({
      ucs,
      view,
      camera,
      width: size.width,
      height: size.height,
      cellSize: workPlaneGridCellSize(camera),
    })
    : null;
  return (
    <div
      ref={setNode}
      className="work-plane-overlay"
      data-work-plane-basis={grid?.basis ?? 'pending'}
      aria-hidden="true"
      style={{
        position: 'absolute',
        inset: 0,
        overflow: 'hidden',
        pointerEvents: 'none',
        color: 'var(--accent)',
      }}
    >
      {grid !== null && grid.visible ? (
        <svg
          className="work-plane-overlay__svg"
          width={size.width}
          height={size.height}
          viewBox={`0 0 ${size.width} ${size.height}`}
          role="presentation"
          aria-hidden="true"
          focusable="false"
          style={{
            position: 'absolute',
            inset: 0,
            display: 'block',
            width: '100%',
            height: '100%',
            overflow: 'visible',
            pointerEvents: 'none',
          }}
        >
          {grid.lines.map(line => (
            line.x1 === line.x2 && line.y1 === line.y2 ? null : (
              <line
                key={line.key}
                className={line.major
                  ? 'work-plane-overlay__line work-plane-overlay__line--major'
                  : 'work-plane-overlay__line'}
                x1={line.x1}
                y1={line.y1}
                x2={line.x2}
                y2={line.y2}
                stroke="currentColor"
                strokeOpacity={line.major ? 0.55 : 0.22}
                strokeWidth={line.major ? 1.25 : 0.75}
                shapeRendering="crispEdges"
              />
            )
          ))}
          {grid.origin ? (
            <circle
              className="work-plane-overlay__origin"
              cx={grid.origin[0]}
              cy={grid.origin[1]}
              r={2.5}
              fill="currentColor"
              fillOpacity={0.7}
            />
          ) : null}
        </svg>
      ) : null}
    </div>
  );
}
