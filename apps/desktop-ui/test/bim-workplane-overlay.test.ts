// Contract tests for the BIM work-plane grid overlay: the pure projection
// model (2D exact plan, 3D camera basis, edge-on, fallback), the
// `WORKPLANESHOW` visibility gate, the additive `cad_status.ucs.workPlaneVisible`
// parser, and the component/Workspace wiring.
import test from 'node:test';
import assert from 'node:assert/strict';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { parseCadUcs } from '../src/cad/view-orientation.ts';
import {
  WORK_PLANE_GRID_CELLS,
  projectWorkPlaneGrid,
  workPlaneGridCellSize,
  workPlaneOverlayVisible,
} from '../src/cad/work-plane-overlay.ts';
import { readModule } from './helpers.ts';

const WORLD_UCS = {
  name: 'World',
  origin: [0, 0, 0],
  xAxis: [1, 0, 0],
  yAxis: [0, 1, 0],
  zAxis: [0, 0, 1],
  iconVisible: false,
  workPlaneVisible: true,
};

const topView = {
  mode: '2d',
  projection: 'orthographic',
  eye: [0, 0, 10],
  target: [0, 0, 0],
  up: [0, 1, 0],
};

const isoView = {
  mode: '3d',
  projection: 'perspective',
  eye: [10, 10, 10],
  target: [0, 0, 0],
  up: [0, 0, 1],
};

const emptyStatus = {
  documentLabel: null, entityCount: null, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: false, canPlot: false,
  canFit: false, backend: null, adapter: null,
  camera: null, importCount: 0, frameCount: 0, cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

const approx = (actual, expected, epsilon = 1e-6, message = '') => {
  assert.ok(
    Number.isFinite(actual) && Math.abs(actual - expected) <= epsilon,
    `${message}: expected ${expected}, got ${actual}`,
  );
};

const assertFiniteLines = (projection) => {
  assert.equal(projection.visible, true);
  for (const line of projection.lines) {
    for (const value of [line.x1, line.y1, line.x2, line.y2]) {
      assert.equal(Number.isFinite(value), true, `${line.key} coordinate ${value}`);
    }
  }
  if (projection.origin) {
    assert.equal(Number.isFinite(projection.origin[0]), true);
    assert.equal(Number.isFinite(projection.origin[1]), true);
  }
};

test('the overlay is hidden unless WORKPLANESHOW is on and the plane is finite', () => {
  assert.equal(workPlaneOverlayVisible(null), false);
  assert.equal(workPlaneOverlayVisible(undefined), false);
  assert.equal(workPlaneOverlayVisible({ workPlaneVisible: false }), false);
  assert.equal(workPlaneOverlayVisible({ workPlaneVisible: 'yes' }), false);
  assert.equal(workPlaneOverlayVisible({ workPlaneVisible: true }), true);

  for (const ucs of [
    null,
    undefined,
    { ...WORLD_UCS, workPlaneVisible: false },
    { ...WORLD_UCS, workPlaneVisible: undefined },
    { ...WORLD_UCS, origin: [0, 0, Number.NaN] },
    { ...WORLD_UCS, xAxis: [1, 0, 0, 0] },
  ]) {
    const projection = projectWorkPlaneGrid({
      ucs,
      view: topView,
      camera: { center: [0, 0], scale: 2 },
      width: 800,
      height: 600,
    });
    assert.equal(projection.visible, false, JSON.stringify(ucs));
    assert.equal(projection.lines.length, 0);
    assert.equal(projection.origin, null);
    assert.equal(projection.basis, 'none');
  }
  for (const [width, height] of [[0, 600], [800, 0], [Number.NaN, 600]]) {
    const projection = projectWorkPlaneGrid({
      ucs: WORLD_UCS,
      view: topView,
      width,
      height,
    });
    assert.equal(projection.visible, false);
  }
});

test('a 2D plan projects the grid with the exact camera center/scale mapping', () => {
  const projection = projectWorkPlaneGrid({
    ucs: WORLD_UCS,
    view: topView,
    camera: { center: [0, 0], scale: 2 },
    width: 800,
    height: 600,
  });
  assertFiniteLines(projection);
  assert.equal(projection.basis, '2d');
  assert.equal(projection.fallback, false);
  assert.equal(projection.lines.length, (WORK_PLANE_GRID_CELLS + 1) * 2);
  assert.deepEqual(projection.origin, [400, 300]);

  const byKey = new Map(projection.lines.map(line => [line.key, line]));
  // The central `u` line runs along the plane V axis (world +Y, screen up).
  const centralU = byKey.get('u:5');
  assert.ok(centralU);
  assert.equal(centralU.major, true);
  approx(centralU.x1, 400, 1e-9, 'central u x1');
  approx(centralU.x2, 400, 1e-9, 'central u x2');
  approx(centralU.y1, 302.5, 1e-9, 'central u y1');
  approx(centralU.y2, 297.5, 1e-9, 'central u y2');
  // The central `v` line runs along the plane U axis (world +X, screen right).
  const centralV = byKey.get('v:5');
  assert.ok(centralV);
  assert.equal(centralV.major, true);
  approx(centralV.x1, 397.5, 1e-9, 'central v x1');
  approx(centralV.x2, 402.5, 1e-9, 'central v x2');
  approx(centralV.y1, 300, 1e-9, 'central v y1');
  approx(centralV.y2, 300, 1e-9, 'central v y2');
  // A non-central line sits at its real world offset.
  const outerU = byKey.get('u:0');
  assert.ok(outerU);
  assert.equal(outerU.major, false);
  approx(outerU.x1, 397.5, 1e-9, 'outer u x');

  // A translated plane origin follows the same mapping.
  const shifted = projectWorkPlaneGrid({
    ucs: { ...WORLD_UCS, origin: [10, -4, 0] },
    view: topView,
    camera: { center: [0, 0], scale: 2 },
    width: 800,
    height: 600,
  });
  assert.deepEqual(shifted.origin, [405, 302]);
});

test('a 3D camera orientation projects the plane on the live camera basis', () => {
  const projection = projectWorkPlaneGrid({
    ucs: WORLD_UCS,
    view: isoView,
    width: 400,
    height: 400,
  });
  assertFiniteLines(projection);
  assert.equal(projection.basis, 'camera');
  assert.equal(projection.fallback, false);
  assert.equal(projection.lines.length, (WORK_PLANE_GRID_CELLS + 1) * 2);
  approx(projection.origin[0], 200, 1e-9, 'iso origin x');
  approx(projection.origin[1], 200, 1e-9, 'iso origin y');

  // Top camera basis: X right, Y up; a vertical Y work plane is edge-on, so its
  // grid collapses to segments along world X and lines parallel to the view
  // direction stay finite zero-length segments rather than a fake face-on grid.
  const top3d = {
    mode: '3d',
    projection: 'orthographic',
    eye: [0, 5, 10],
    target: [0, 5, 0],
    up: [0, 1, 0],
  };
  const yPlane = {
    ...WORLD_UCS,
    origin: [0, 5, 0],
    xAxis: [1, 0, 0],
    yAxis: [0, 0, 1],
    zAxis: [0, -1, 0],
  };
  const edgeOn = projectWorkPlaneGrid({
    ucs: yPlane,
    view: top3d,
    width: 400,
    height: 400,
  });
  assertFiniteLines(edgeOn);
  assert.equal(edgeOn.basis, 'camera');
  approx(edgeOn.origin[0], 200, 1e-9, 'edge origin x');
  approx(edgeOn.origin[1], 200, 1e-9, 'edge origin y');
  const alongView = edgeOn.lines.filter(line => line.key.startsWith('u:'));
  assert.ok(
    alongView.some(line => Math.abs(line.x1 - line.x2) < 1e-9 && Math.abs(line.y1 - line.y2) < 1e-9),
    'lines parallel to the view direction collapse to a point',
  );
  const acrossView = edgeOn.lines.filter(line => line.key.startsWith('v:'));
  assert.ok(
    acrossView.some(line => Math.abs(line.y1 - line.y2) < 1e-9 && Math.abs(line.x1 - line.x2) > 1),
    'the edge-on plane keeps its real projected line',
  );
});

test('without a usable view/camera the grid falls back to world X/Y screen axes', () => {
  const projection = projectWorkPlaneGrid({
    ucs: WORLD_UCS,
    view: null,
    camera: null,
    width: 400,
    height: 300,
  });
  assertFiniteLines(projection);
  assert.equal(projection.basis, 'xy');
  assert.equal(projection.fallback, true);
  assert.deepEqual(projection.origin, [200, 150]);
  assert.equal(projection.lines.length, (WORK_PLANE_GRID_CELLS + 1) * 2);
});

test('the 2D plan picks a readable 1/2/5 step for the current zoom', () => {
  assert.equal(workPlaneGridCellSize(null), 1);
  assert.equal(workPlaneGridCellSize({ center: [0, 0], scale: 0 }), 1);
  assert.equal(workPlaneGridCellSize({ center: [0, 0], scale: 2 }), 50);
  assert.equal(workPlaneGridCellSize({ center: [0, 0], scale: 0.1 }), 2);
  assert.equal(workPlaneGridCellSize({ center: [0, 0], scale: 1 }), 20);
  // The chosen cell projects the 10×10 grid into a readable on-screen band.
  const projection = projectWorkPlaneGrid({
    ucs: WORLD_UCS,
    view: topView,
    camera: { center: [0, 0], scale: 2 },
    width: 800,
    height: 600,
    cellSize: workPlaneGridCellSize({ center: [0, 0], scale: 2 }),
  });
  const xs = projection.lines.flatMap(line => [line.x1, line.x2]);
  const span = Math.max(...xs) - Math.min(...xs);
  assert.ok(span >= 150 && span <= 450, `grid screen span ${span}`);
});

test('cad_status.ucs.workPlaneVisible is additive and strictly validated', () => {
  // Older host: absent field still parses.
  const { workPlaneVisible: _omitted, ...legacy } = WORLD_UCS;
  assert.doesNotThrow(() => parseCadUcs(legacy));
  assert.doesNotThrow(() => parseCadUcs({ ...WORLD_UCS, workPlaneVisible: false }));
  assert.doesNotThrow(() => parseCadStatus({ ...emptyStatus, ucs: WORLD_UCS }));
  assert.doesNotThrow(() => parseCadStatus({ ...emptyStatus, ucs: legacy }));
  for (const bad of ['yes', 1, null]) {
    assert.throws(
      () => parseCadUcs({ ...WORLD_UCS, workPlaneVisible: bad }),
      /CAD_STATUS_INVALID/,
      `workPlaneVisible=${JSON.stringify(bad)}`,
    );
    assert.throws(
      () => parseCadStatus({ ...emptyStatus, ucs: { ...WORLD_UCS, workPlaneVisible: bad } }),
      /CAD_STATUS_INVALID/,
    );
  }
});

test('the overlay component and Workspace wiring are real and pointer-transparent', async () => {
  const component = await readModule('components/WorkPlaneOverlay.tsx');
  assert.ok(component.includes("from '../cad/work-plane-overlay.ts'"));
  assert.ok(component.includes('workPlaneOverlayVisible('));
  assert.ok(component.includes('projectWorkPlaneGrid('));
  assert.ok(component.includes('workPlaneGridCellSize(camera)'));
  assert.ok(component.includes('<svg'));
  assert.ok(component.includes('aria-hidden="true"'));
  assert.ok(component.includes("pointerEvents: 'none'"));
  assert.ok(component.includes('ResizeObserver'));
  assert.ok(component.includes('volatileStatusStore.getView'));
  const workspace = await readModule('components/Workspace.tsx');
  assert.ok(workspace.includes("import { WorkPlaneOverlay } from './WorkPlaneOverlay.tsx'"));
  const canvasAt = workspace.indexOf('<div className="workspace__canvas">');
  const overlayAt = workspace.indexOf('<WorkPlaneOverlay />');
  const ucsAt = workspace.indexOf('<UcsIcon />');
  const paletteAt = workspace.indexOf('<div className="palette-layer">');
  assert.ok(canvasAt >= 0);
  assert.ok(overlayAt > canvasAt, 'WorkPlaneOverlay renders inside .workspace__canvas');
  assert.ok(ucsAt > overlayAt, 'the grid paints under the UCS icon');
  assert.ok(paletteAt > ucsAt, 'the grid paints under the floating palette layer');
});
