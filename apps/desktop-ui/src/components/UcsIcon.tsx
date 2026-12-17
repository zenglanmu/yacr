// The live UCS icon overlay: an SVG axes indicator at the bottom-left of the
// CAD viewport, drawn from the host's own `cad_status.ucs` axes and the live
// camera basis. It is decoration painted above the CAD carriers and is
// pointer-transparent so it never steals a drawing press.
import React, { useSyncExternalStore } from 'react';
import { useShell } from '../context.ts';
import { volatileStatusStore } from '../cad/status-cadence.ts';
import {
  UCS_ICON_AXIS_LENGTH,
  UCS_ICON_SIZE,
  ucsIconGeometry,
} from '../cad/ucs-icon.ts';
import type { CadUcs, CadViewOrientation } from '../cad/cad-status.ts';

export function UcsIcon() {
  const shell = useShell();
  // The view rides the volatile per-frame lane; subscribing here keeps an orbit
  // from re-rendering the shell tree, exactly like the ViewCube.
  const liveView = useSyncExternalStore(
    volatileStatusStore.subscribe,
    volatileStatusStore.getView,
    volatileStatusStore.getView,
  );
  const ucs = shell.status?.ucs as CadUcs | undefined;
  if (!shell.status || !shell.documentVisible) return null;
  if (ucs?.iconVisible !== true) return null;
  const view = liveView
    ?? (shell.status.view as CadViewOrientation | null | undefined)
    ?? null;
  const geometry = ucsIconGeometry(ucs, view);
  const [cx, cy] = geometry.center;
  return (
    <div className="ucs-icon" data-ucs-name={ucs.name} aria-hidden="true">
      <svg
        className="ucs-icon__svg"
        viewBox={`0 0 ${UCS_ICON_SIZE} ${UCS_ICON_SIZE}`}
        role="presentation"
        aria-hidden="true"
        focusable="false"
      >
        {geometry.axes.map(axis => {
          const className = `ucs-icon__axis ucs-icon__axis--${axis.id}`;
          if (axis.edgeOn) {
            return (
              <rect
                key={axis.id}
                className={className}
                x={cx - 2.5}
                y={cy - 2.5}
                width={5}
                height={5}
                rx={0.5}
                fill="currentColor"
              />
            );
          }
          const x2 = cx + axis.direction[0] * UCS_ICON_AXIS_LENGTH;
          const y2 = cy + axis.direction[1] * UCS_ICON_AXIS_LENGTH;
          return (
            <g key={axis.id} className={className}>
              <line
                x1={cx}
                y1={cy}
                x2={x2}
                y2={y2}
                stroke="currentColor"
                strokeWidth={2}
                strokeLinecap="round"
              />
              <circle cx={x2} cy={y2} r={2} fill="currentColor" />
            </g>
          );
        })}
        {geometry.labels.map(label => (
          <text
            key={label.id}
            className={`ucs-icon__label ucs-icon__label--${label.id}`}
            x={label.x}
            y={label.y}
            textAnchor="middle"
            dominantBaseline="central"
            fontSize={10}
            fontWeight={700}
          >
            {label.text}
          </text>
        ))}
      </svg>
      <span className="ucs-icon__name" title={ucs.name}>{ucs.name}</span>
    </div>
  );
}
