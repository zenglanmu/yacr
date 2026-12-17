// Contract tests for the live UCS icon: the pure SVG projection (top view,
// rotated/3D orientation, finite/fallback behavior), the additive `cad_status.ucs`
// validator, and the overlay's placement/pointer-transparency wiring.
import test from 'node:test';
import assert from 'node:assert/strict';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { ucsIconGeometry } from '../src/cad/ucs-icon.ts';
import { readCss, readMobileCss, readModule } from './helpers.ts';

const WORLD_UCS = {
  name: 'World',
  origin: [0, 0, 0],
  xAxis: [1, 0, 0],
  yAxis: [0, 1, 0],
  zAxis: [0, 0, 1],
  iconVisible: true,
};

const topView = {
  mode: '2d',
  projection: 'orthographic',
  eye: [0, 0, 10],
  target: [0, 0, 0],
  up: [0, 1, 0],
};

const approx = (actual, expected, epsilon = 1e-6, message = '') => {
  assert.ok(
    Number.isFinite(actual) && Math.abs(actual - expected) <= epsilon,
    `${message}: expected ${expected}, got ${actual}`,
  );
};

const assertFiniteGeometry = geometry => {
  assert.equal(Number.isFinite(geometry.center[0]), true);
  assert.equal(Number.isFinite(geometry.center[1]), true);
  for (const axis of geometry.axes) {
    assert.equal(Number.isFinite(axis.direction[0]), true, `${axis.id} dx`);
    assert.equal(Number.isFinite(axis.direction[1]), true, `${axis.id} dy`);
    assert.equal(Number.isFinite(axis.projected[0]), true, `${axis.id} px`);
    assert.equal(Number.isFinite(axis.projected[1]), true, `${axis.id} py`);
    assert.equal(Number.isFinite(axis.length), true, `${axis.id} length`);
  }
  for (const label of geometry.labels) {
    assert.equal(Number.isFinite(label.x), true, `${label.id} label x`);
    assert.equal(Number.isFinite(label.y), true, `${label.id} label y`);
  }
};

test('a top-down view projects X right, Y up and exposes Z as edge-on', () => {
  const geometry = ucsIconGeometry(WORLD_UCS, topView);
  assert.equal(geometry.fallback, false);
  assert.deepEqual(geometry.axes.map(axis => axis.label), ['X', 'Y', 'Z']);
  assert.deepEqual(geometry.labels.map(label => label.text), ['X', 'Y', 'Z']);
  const [x, y, z] = geometry.axes;
  approx(x.direction[0], 1); approx(x.direction[1], 0, 1e-9, 'X dir');
  approx(y.direction[0], 0, 1e-9, 'Y dir'); approx(y.direction[1], -1);
  assert.equal(x.edgeOn, false);
  assert.equal(y.edgeOn, false);
  assert.equal(z.edgeOn, true, 'the top-view Z axis projects to near zero');
  assert.deepEqual([...z.direction], [0, 0]);
  assert.ok(z.length < 1e-9);
  assertFiniteGeometry(geometry);
});

test('a rotated UCS and a 3D camera projection follow the camera basis', () => {
  // UCS rotated 90 degrees about Z under the top view: X becomes world +Y,
  // Y becomes world -X, Z stays edge-on.
  const rotated = {
    ...WORLD_UCS,
    xAxis: [0, 1, 0],
    yAxis: [-1, 0, 0],
  };
  const flat = ucsIconGeometry(rotated, topView);
  approx(flat.axes[0].direction[0], 0, 1e-9, 'rotated X dx');
  approx(flat.axes[0].direction[1], -1, 1e-9, 'rotated X dy');
  approx(flat.axes[1].direction[0], -1, 1e-9, 'rotated Y dx');
  approx(flat.axes[1].direction[1], 0, 1e-9, 'rotated Y dy');
  assert.equal(flat.axes[2].edgeOn, true);
  assertFiniteGeometry(flat);

  // Isometric-style camera from (+x, +y, +z) looking at the origin with +Z up.
  const view3d = {
    mode: '3d',
    projection: 'orthographic',
    eye: [10, 10, 10],
    target: [0, 0, 0],
    up: [0, 0, 1],
  };
  const geometry = ucsIconGeometry(WORLD_UCS, view3d);
  assert.equal(geometry.fallback, false);
  approx(geometry.axes[0].direction[0], -Math.sqrt(3) / 2, 1e-6, 'X dx');
  approx(geometry.axes[0].direction[1], 0.5, 1e-6, 'X dy');
  approx(geometry.axes[1].direction[0], Math.sqrt(3) / 2, 1e-6, 'Y dx');
  approx(geometry.axes[1].direction[1], 0.5, 1e-6, 'Y dy');
  approx(geometry.axes[2].direction[0], 0, 1e-6, 'Z dx');
  approx(geometry.axes[2].direction[1], -1, 1e-6, 'Z dy');
  for (const axis of geometry.axes) assert.equal(axis.edgeOn, false, axis.id);
  assertFiniteGeometry(geometry);
});

test('missing/degenerate views fall back to XY screen axes and stay finite', () => {
  for (const view of [null, undefined]) {
    const geometry = ucsIconGeometry(WORLD_UCS, view);
    assert.equal(geometry.fallback, true);
    approx(geometry.axes[0].direction[0], 1, 1e-9, 'fallback X dx');
    approx(geometry.axes[0].direction[1], 0, 1e-9, 'fallback X dy');
    approx(geometry.axes[1].direction[0], 0, 1e-9, 'fallback Y dx');
    approx(geometry.axes[1].direction[1], -1, 1e-9, 'fallback Y dy');
    assert.equal(geometry.axes[2].edgeOn, true);
    assertFiniteGeometry(geometry);
  }
  // The single-argument view form uses the world axes.
  const viewOnly = ucsIconGeometry(topView);
  assert.equal(viewOnly.fallback, false);
  approx(viewOnly.axes[0].direction[0], 1, 1e-9, 'view-only X dx');

  // eye == target, non-finite basis and up parallel to forward never yield NaN.
  const degenerate = [
    { ...topView, eye: [0, 0, 0] },
    { ...topView, eye: [Number.NaN, 0, 1] },
    { ...topView, up: [0, 0, 1] },
  ];
  for (const view of degenerate) {
    const geometry = ucsIconGeometry(WORLD_UCS, view);
    assertFiniteGeometry(geometry);
    for (const axis of geometry.axes) {
      assert.ok(Math.abs(axis.direction[0]) <= 1);
      assert.ok(Math.abs(axis.direction[1]) <= 1);
    }
  }
  // Malformed/zero axes fall back to a finite world axis rather than NaN.
  const malformed = ucsIconGeometry({
    xAxis: [Number.NaN, 0, 0],
    yAxis: [0, 0, 0],
    zAxis: [0, 0, Number.POSITIVE_INFINITY],
  }, topView);
  assertFiniteGeometry(malformed);
  approx(malformed.axes[0].direction[0], 1, 1e-9, 'malformed X dx');
  assert.equal(malformed.axes[1].edgeOn, true);
  assert.equal(malformed.axes[2].edgeOn, true);
  assert.deepEqual([...malformed.axes[2].direction], [0, 0]);
});

const emptyStatus = {
  documentLabel: null, entityCount: null, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: false, canPlot: false,
  canFit: false, backend: null, adapter: null,
  camera: null, importCount: 0, frameCount: 0, cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('cad_status.ucs is optional for older hosts and strictly validated when present', () => {
  // Absence (and an explicit valid block) parse; a valid payload is returned as-is.
  assert.equal(parseCadStatus(emptyStatus), emptyStatus);
  const withUcs = { ...emptyStatus, ucs: WORLD_UCS };
  assert.equal(parseCadStatus(withUcs), withUcs);
  const withHidden = { ...emptyStatus, ucs: { ...WORLD_UCS, iconVisible: false } };
  assert.equal(parseCadStatus(withHidden), withHidden);

  const invalid = [
    null,
    [],
    'World',
    { ...WORLD_UCS, name: 7 },
    { ...WORLD_UCS, name: '   ' },
    { ...WORLD_UCS, origin: [0, 0] },
    { ...WORLD_UCS, xAxis: [1, 0, Number.NaN] },
    { ...WORLD_UCS, yAxis: [0, 1, '0'] },
    { ...WORLD_UCS, zAxis: [0, 0, Number.POSITIVE_INFINITY] },
    { ...WORLD_UCS, iconVisible: 'true' },
    { ...WORLD_UCS, iconVisible: 1 },
    (({ zAxis, ...rest }) => rest)(WORLD_UCS),
  ];
  for (const ucs of invalid) {
    assert.throws(
      () => parseCadStatus({ ...emptyStatus, ucs }),
      /CAD_STATUS_INVALID/,
      JSON.stringify(ucs),
    );
  }
});

test('the overlay mounts in the CAD partition and is pointer-transparent', async () => {
  const workspace = await readModule('components/Workspace.tsx');
  const component = await readModule('components/UcsIcon.tsx');
  assert.ok(workspace.includes("import { UcsIcon } from './UcsIcon.tsx'"));
  const canvasAt = workspace.indexOf('<div className="workspace__canvas">');
  const ucsAt = workspace.indexOf('<UcsIcon />');
  const paletteAt = workspace.indexOf('<div className="palette-layer">');
  assert.ok(canvasAt >= 0, 'the CAD partition exists');
  assert.ok(ucsAt > canvasAt, 'UcsIcon renders inside .workspace__canvas');
  assert.ok(paletteAt > ucsAt, 'UcsIcon paints below the floating palette layer');
  // The component gates on the host flag and renders an SVG axes indicator.
  assert.ok(component.includes('iconVisible !== true'));
  assert.ok(component.includes('ucsIconGeometry('));
  assert.ok(component.includes('<svg'));
  assert.ok(component.includes('aria-hidden="true"'));
  assert.ok(component.includes('ucs-icon__name'));
  // The overlay CSS is pointer-transparent and fits the compact layout.
  const css = await readCss();
  const rule = css.match(/\.ucs-icon\s*\{[^}]*\}/);
  assert.ok(rule, 'the .ucs-icon rule exists');
  assert.match(rule[0], /pointer-events\s*:\s*none/);
  assert.match(rule[0], /position\s*:\s*absolute/);
  assert.match(rule[0], /left\s*:\s*12px/);
  assert.match(rule[0], /bottom\s*:\s*12px/);
  const mobile = await readMobileCss();
  assert.match(mobile, /:root\[data-layout="mobile"\]\s+\.ucs-icon\s*\{[^}]*--ucs-icon-size\s*:\s*56px/s);
});
