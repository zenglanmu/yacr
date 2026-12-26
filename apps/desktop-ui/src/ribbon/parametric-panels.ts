// The Parametric tab's Geometric and Dimensional panels.
//
// Every clickable button here dispatches a command the host already runs:
// `GEOMCONSTRAINT <kind>` for the geometric relations and the bare
// `DIMCONSTRAINT` (Smart Dimension) for the current-length label. Reference
// buttons whose relation the 2D solver does not model — or whose dimensional
// form needs a typed value — stay disabled with their own refusal sentence;
// they are never fake buttons and never send an invented value.
import type { RibbonItem, RibbonPanel } from './ribbon-model.ts';

function panel(id: string, titleKey: string, items: readonly RibbonItem[]): RibbonPanel {
  return Object.freeze({ id, titleKey, items: Object.freeze([...items]) });
}

function pendingItem(
  id: string,
  labelKey: string,
  icon: string,
  pendingKey: string,
  large = false,
): RibbonItem {
  return { id, labelKey, icon, pendingKey, ...(large ? { large: true } : {}) };
}

function geometric(id: string, labelKey: string, icon: string, kind: string): RibbonItem {
  return {
    id,
    labelKey,
    icon,
    command: `GEOMCONSTRAINT ${kind}`,
    hintKey: 'ribbon.parametric.geometric.hint',
  };
}

const DIMENSIONAL_PENDING = 'ribbon.parametric.dimensional.pending';

export const PARAMETRIC_GEOMETRIC_PANEL = panel('geometric', 'ribbon.panel.geometric', [
  pendingItem('AUTOCONSTRAIN', 'ribbon.parametric.autoconstrain', 'sparkles',
    'ribbon.parametric.autoconstrain.pending', true),
  geometric('COINCIDENT', 'constraint.kind.coincident', 'dot', 'COINCIDENT'),
  pendingItem('COLLINEAR', 'constraint.kind.collinear', 'align', 'ribbon.parametric.collinear.pending'),
  geometric('CONCENTRIC', 'constraint.kind.concentric', 'circle', 'CONCENTRIC'),
  geometric('FIX', 'constraint.kind.fix', 'lock', 'FIX'),
  geometric('PARALLEL', 'constraint.kind.parallel', 'align', 'PARALLEL'),
  geometric('PERPENDICULAR', 'constraint.kind.perpendicular', 'align', 'PERPENDICULAR'),
  geometric('HORIZONTAL', 'constraint.kind.horizontal', 'align', 'HORIZONTAL'),
  geometric('VERTICAL', 'constraint.kind.vertical', 'align', 'VERTICAL'),
  geometric('TANGENT', 'constraint.kind.tangent', 'circle', 'TANGENT'),
  geometric('MIDPOINT', 'constraint.kind.midpoint', 'dot', 'MIDPOINT'),
  pendingItem('SMOOTH', 'constraint.kind.smooth', 'spline', 'ribbon.parametric.smooth.pending'),
  geometric('SYMMETRIC', 'constraint.kind.symmetric', 'mirror', 'SYMMETRIC'),
  geometric('PIERCE', 'constraint.kind.pierce', 'dot', 'PIERCE'),
  geometric('EQUAL', 'constraint.kind.equal', 'scale', 'EQUAL'),
  {
    id: 'DELCONSTRAINT',
    labelKey: 'ribbon.parametric.delete_constraints',
    icon: 'trash',
    command: 'DELCONSTRAINT',
    hintKey: 'ribbon.parametric.geometric.hint',
  },
]);

export const PARAMETRIC_DIMENSIONAL_PANEL = panel('dimensional', 'ribbon.panel.dimensional', [
  {
    id: 'DIMCONSTRAINT',
    labelKey: 'ribbon.parametric.smart_dimension',
    icon: 'dimlinear',
    command: 'DIMCONSTRAINT',
    hintKey: 'ribbon.parametric.smart_dimension.hint',
    large: true,
  },
  pendingItem('DCLINEAR', 'constraint.kind.linear', 'dimlinear', DIMENSIONAL_PENDING),
  pendingItem('DCALIGNED', 'constraint.kind.aligned', 'dimaligned', DIMENSIONAL_PENDING),
  pendingItem('DCHORIZONTAL', 'constraint.kind.horizontal', 'dimlinear', DIMENSIONAL_PENDING),
  pendingItem('DCVERTICAL', 'constraint.kind.vertical', 'dimlinear', DIMENSIONAL_PENDING),
  pendingItem('DCANGULAR', 'constraint.kind.angular', 'dimangular', DIMENSIONAL_PENDING),
  pendingItem('DCRADIUS', 'constraint.kind.radius', 'dimradius', DIMENSIONAL_PENDING),
  pendingItem('DCDIAMETER', 'constraint.kind.diameter', 'dimdiameter', DIMENSIONAL_PENDING),
  pendingItem('DCCONVERT', 'ribbon.parametric.convert', 'refresh', 'ribbon.parametric.convert.pending'),
]);
