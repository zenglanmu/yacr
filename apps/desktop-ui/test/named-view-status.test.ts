// Contract tests for the additive `cad_status.views[]` read-back fields
// (`camera`, `workPlane`, `viewRange`): strict validation of a present block,
// and tolerance of an older host that omits the keys.
//
// These are wire-model tests, not screenshots. An older host's row must parse
// with the keys absent (the View Manager then says "not projected"), while a
// malformed present block must be rejected rather than turned into a guessed
// camera, work plane or view range.
import test from 'node:test';
import assert from 'node:assert/strict';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import type { CadStatus } from '../src/cad/cad-status.ts';

/** The required fields `parseCadStatus` enforces (same shape as other status tests). */
const base = {
  documentLabel: null, entityCount: null, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: false, canPlot: false, canFit: false,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

const status = (views: unknown) => ({ ...base, views });

const rejects = (views: unknown, message: string): void => {
  assert.throws(() => parseCadStatus(status(views)), /CAD_STATUS_INVALID/, message);
};

const orthoCamera = {
  eye: [1.5, -2, 3], target: [0, 0, 0.5], up: [0, 0, 1],
  projection: 'orthographic', orthoScale: 2.5,
};
const perspCamera = {
  eye: [10, 20, 30], target: [0, 0, 0], up: [0, 1, 0],
  projection: 'perspective', perspectiveFovRadians: Math.PI / 4,
};
const workPlane = { origin: [0, 0, 0.5], u: [1, 0, 0], v: [0, 1, 0] };
const viewRange = {
  top: 3, cut: 1.5, bottom: 0, depth: -1.5,
  crop: { minX: -10, minY: -5, maxX: 10, maxY: 5 },
};
const orthoRow = {
  name: 'Plan', is3d: false, space: 'model',
  camera: orthoCamera, workPlane, viewRange,
};
const perspRow = {
  name: 'Iso', is3d: true, space: 'model',
  camera: perspCamera, workPlane,
};
const legacyRow = { name: 'Old', is3d: false, space: 'model' };

test('an older host row with only name/is3d/space still parses', () => {
  const payload = status([legacyRow]);
  assert.equal(parseCadStatus(payload), payload);
  const parsed = parseCadStatus(payload) as CadStatus;
  assert.equal(parsed.views?.[0]?.name, 'Old');
  assert.equal(parsed.views?.[0]?.camera, undefined);
  assert.equal(parsed.views?.[0]?.workPlane, undefined);
  assert.equal(parsed.views?.[0]?.viewRange, undefined);
});

test('full additive read-back rows parse and keep every value verbatim', () => {
  const payload = status([orthoRow, perspRow]);
  assert.equal(parseCadStatus(payload), payload);
  const parsed = parseCadStatus(payload) as CadStatus;
  assert.deepEqual(parsed.views?.[0], orthoRow);
  assert.deepEqual(parsed.views?.[1], perspRow);
  assert.equal(parsed.views?.[0]?.camera?.orthoScale, 2.5);
  assert.equal(parsed.views?.[1]?.camera?.perspectiveFovRadians, Math.PI / 4);
});

test('explicit null additive blocks parse as absent values', () => {
  const payload = status([
    { name: 'Null', is3d: false, space: 'model', camera: null, workPlane: null, viewRange: null },
  ]);
  assert.equal(parseCadStatus(payload), payload);
});

test('a view without a crop but with a range parses', () => {
  const payload = status([
    { name: 'Range', is3d: false, space: 'model', camera: orthoCamera,
      workPlane, viewRange: { top: 2, cut: 1, bottom: 0, depth: -1 } },
  ]);
  assert.equal(parseCadStatus(payload), payload);
});

test('malformed camera blocks are rejected, never guessed', () => {
  for (const bad of [42, 'camera', [], true]) {
    rejects([{ ...orthoRow, camera: bad }], `non-object camera: ${String(bad)}`);
  }
  rejects([{ ...orthoRow, camera: { ...orthoCamera, eye: [1, 2] } }], 'short eye');
  rejects([{ ...orthoRow, camera: { ...orthoCamera, eye: [1, 2, Number.NaN] } }], 'NaN eye');
  rejects([{ ...orthoRow, camera: { ...orthoCamera, target: null } }], 'null target');
  rejects([{ ...orthoRow, camera: { ...orthoCamera, up: [0, 0, 0] } }], 'zero up vector');
  rejects([{ ...orthoRow, camera: { ...orthoCamera, projection: 'isometric' } }], 'unknown projection');
  rejects([{ ...orthoRow, camera: { ...orthoCamera, orthoScale: undefined } }], 'missing ortho scale');
  rejects([{ ...orthoRow, camera: { ...orthoCamera, orthoScale: 0 } }], 'zero ortho scale');
  rejects([{ ...orthoRow, camera: { ...orthoCamera, orthoScale: -1 } }], 'negative ortho scale');
  rejects([{ ...orthoRow, camera: { ...orthoCamera, perspectiveFovRadians: 0.5 } }],
    'orthographic camera with a perspective FOV');
  rejects([{ ...perspRow, camera: { ...perspCamera, perspectiveFovRadians: undefined } }],
    'missing perspective FOV');
  rejects([{ ...perspRow, camera: { ...perspCamera, perspectiveFovRadians: 0 } }],
    'zero perspective FOV');
  rejects([{ ...perspRow, camera: { ...perspCamera, perspectiveFovRadians: Math.PI } }],
    'perspective FOV at pi');
  rejects([{ ...perspRow, camera: { ...perspCamera, orthoScale: 2 } }],
    'perspective camera with an orthographic scale');
});

test('malformed work plane and view range blocks are rejected', () => {
  rejects([{ ...orthoRow, workPlane: 'plane' }], 'non-object work plane');
  rejects([{ ...orthoRow, workPlane: { ...workPlane, origin: [0, 0] } }], 'short work plane origin');
  rejects([{ ...orthoRow, workPlane: { ...workPlane, u: [1, Number.POSITIVE_INFINITY, 0] } }],
    'non-finite work plane U');
  rejects([{ ...orthoRow, workPlane: { origin: [0, 0, 0], u: [1, 0, 0] } }], 'missing work plane V');

  rejects([{ ...orthoRow, viewRange: 'range' }], 'non-object view range');
  rejects([{ ...orthoRow, viewRange: { top: 3, cut: 1.5, bottom: 0 } }], 'missing view range depth');
  rejects([{ ...orthoRow, viewRange: { top: 0, cut: 1, bottom: 2, depth: 3 } }],
    'view range out of order');
  rejects([{ ...orthoRow, viewRange: { ...viewRange, crop: { minX: 10, minY: -5, maxX: 10, maxY: 5 } } }],
    'crop with zero X extent');
  rejects([{ ...orthoRow, viewRange: { ...viewRange, crop: { minX: -10, minY: -5, maxX: 10, maxY: -5 } } }],
    'crop with zero Y extent');
  rejects([{ ...orthoRow, viewRange: { ...viewRange, crop: { minX: -10, minY: -5, maxX: Number.NaN, maxY: 5 } } }],
    'non-finite crop');
});

test('the view row identity fields stay strict', () => {
  rejects([{ name: '   ', is3d: false, space: 'model' }], 'blank name');
  rejects([{ name: 'Plan', is3d: 'no', space: 'model' }], 'non-boolean is3d');
  rejects([{ name: 'Plan', is3d: false, space: 'layout' }], 'unknown space');
  rejects([{ name: 'Plan', is3d: false }], 'missing space');
  rejects([42], 'non-object row');
  rejects(orthoRow, 'views must be an array');
});
