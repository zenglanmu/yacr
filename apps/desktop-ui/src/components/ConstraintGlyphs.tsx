// Sketch constraint glyphs for the mechanical profile.
//
// The host projects each persisted/session relation's anchor with the live
// viewport camera and publishes viewport-normalized coordinates in
// `cad_status.constraintGlyphs`; this component only places the badge. A missing
// array (older host) or an empty one draws nothing — no inferred glyphs.
import React from 'react';
import { useI18n, useShell } from '../context.ts';
import { currentDomain } from '../domains/store.ts';

const GLYPHS: Readonly<Record<string, string>> = Object.freeze({
  COINCIDENT: '\u25cf',
  CONCENTRIC: '\u25ce',
  TANGENT: 'T',
  MIDPOINT: 'M',
  SYMMETRIC: 'S',
  FIX: 'F',
  PIERCE: 'P',
  HORIZONTAL: 'H',
  VERTICAL: 'V',
  PARALLEL: '\u2225',
  PERPENDICULAR: '\u22a5',
  EQUAL: '=',
  LENGTH: '\u2194',
  ANGULAR: '\u2220',
  RADIUS: 'R',
  DIAMETER: '\u2300',
  HDIST: '\u2194',
  VDIST: '\u2195',
  COORDX: 'X',
  COORDY: 'Y',
  COORDXEND: 'X',
  COORDYEND: 'Y',
  COORDXPOINT: 'X',
  COORDYPOINT: 'Y',
});

function labelKey(kind: string): string {
  switch (kind) {
    case 'COINCIDENT': return 'constraint.kind.coincident';
    case 'CONCENTRIC': return 'constraint.kind.concentric';
    case 'TANGENT': return 'constraint.kind.tangent';
    case 'MIDPOINT': return 'constraint.kind.midpoint';
    case 'SYMMETRIC': return 'constraint.kind.symmetric';
    case 'FIX': return 'constraint.kind.fix';
    case 'PIERCE': return 'constraint.kind.pierce';
    case 'HORIZONTAL': return 'constraint.kind.horizontal';
    case 'VERTICAL': return 'constraint.kind.vertical';
    case 'PARALLEL': return 'constraint.kind.parallel';
    case 'PERPENDICULAR': return 'constraint.kind.perpendicular';
    case 'EQUAL': return 'constraint.kind.equal';
    case 'ANGULAR': return 'constraint.kind.angular';
    case 'RADIUS': return 'constraint.kind.radius';
    case 'DIAMETER': return 'constraint.kind.diameter';
    case 'HDIST': return 'constraint.kind.hdist';
    case 'VDIST': return 'constraint.kind.vdist';
    case 'COORDX': return 'constraint.kind.coordx';
    case 'COORDY': return 'constraint.kind.coordy';
    case 'COORDXEND': return 'constraint.kind.coordxend';
    case 'COORDYEND': return 'constraint.kind.coordyend';
    case 'COORDXPOINT': return 'constraint.kind.coordxpoint';
    case 'COORDYPOINT': return 'constraint.kind.coordypoint';
    default: return 'constraint.kind.length';
  }
}

export function ConstraintGlyphs() {
  const { t } = useI18n();
  const shell = useShell();
  if (currentDomain(shell.status) !== 'mechanical' || !shell.documentVisible) return null;
  const raw = shell.status?.constraintGlyphs;
  if (!Array.isArray(raw) || raw.length === 0) return null;
  const glyphs = raw.filter((row: { kind?: unknown; x?: unknown; y?: unknown; text?: unknown }) =>
    typeof row?.kind === 'string'
    && typeof row.x === 'number' && Number.isFinite(row.x)
    && typeof row.y === 'number' && Number.isFinite(row.y)
    && (row.text === undefined || typeof row.text === 'string'));
  if (glyphs.length === 0) return null;
  // Fan out only badges that really share an anchor: equal/parallel relations
  // can project to the same midpoint, but two coincident badges at different
  // corners must each stay on their own joint.
  const seen = new Map<string, number>();
  return (
    <div className="constraint-glyphs" aria-hidden="true">
      {glyphs.slice(0, 64).map((row: { kind: string; x: number; y: number; text?: string }, index: number) => {
        const anchor = `${row.x.toFixed(4)}:${row.y.toFixed(4)}`;
        const count = seen.get(anchor) ?? 0;
        seen.set(anchor, count + 1);
        const offset = count === 0 ? 0 : (count % 2 === 1 ? 1 : -1) * (10 + (count - 1) * 4);
        return (
          <span
            key={`${row.kind}:${index}`}
            className={row.text === undefined ? 'constraint-glyph' : 'constraint-glyph constraint-glyph--dimension'}
            title={t(labelKey(row.kind))}
            style={{
              left: `calc(${row.x * 100}% + ${offset}px)`,
              top: `calc(${row.y * 100}% + ${offset}px)`,
            }}
          >
            {row.text ?? GLYPHS[row.kind] ?? '?'}
          </span>
        );
      })}
    </div>
  );
}
