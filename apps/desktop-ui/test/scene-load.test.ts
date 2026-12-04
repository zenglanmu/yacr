import test from 'node:test';
import assert from 'node:assert/strict';
import { parseSceneLoad, sceneLoadView } from '../src/cad/scene-load.ts';

const base = {
  phase: 'paginating',
  done: 3,
  total: 120,
  unit: 'batches',
  complete: false,
  paused: false,
};

// The view only needs key/param interpolation; it never reads the catalog.
const t = (key: string, params?: Record<string, unknown>): string =>
  params ? `${key}(${Object.values(params).join('/')})` : key;

test('sceneLoad parses a live block and a null block', () => {
  assert.deepEqual(parseSceneLoad(base), base);
  assert.equal(parseSceneLoad(null), null);
  assert.equal(parseSceneLoad(undefined), null);
});

test('sceneLoad rejects a malformed block', () => {
  const malformed = [
    {},
    { ...base, phase: '' },
    { ...base, phase: 1 },
    { ...base, done: -1 },
    { ...base, done: 1.5 },
    { ...base, total: -2 },
    { ...base, total: '120' },
    { ...base, unit: '' },
    { ...base, complete: 'yes' },
    { ...base, paused: 1 },
  ];
  for (const value of malformed) {
    assert.throws(() => parseSceneLoad(value), /CAD_STATUS_INVALID/);
  }
});

test('sceneLoadView is determinate and names the paused phase honestly', () => {
  const paused = sceneLoadView({ ...base, paused: true, phase: 'paused' }, t)!;
  assert.equal(paused.phase, 'scene.phase.paused');
  assert.equal(paused.determinate, true);
  assert.equal(paused.ratio, 3 / 120);
  assert.equal(paused.paused, true);
  assert.equal(paused.complete, false);
  assert.match(paused.detail, /scene\.progress\.count/);
});

test('sceneLoadView is indeterminate when the plan has no total', () => {
  const view = sceneLoadView({ ...base, total: null }, t)!;
  assert.equal(view.determinate, false);
  assert.equal(view.ratio, null);
  assert.match(view.detail, /scene\.progress\.indeterminate/);
});

test('sceneLoadView disappears once the scene is complete', () => {
  assert.equal(sceneLoadView({ ...base, done: 120, complete: true }, t), null);
  assert.equal(sceneLoadView(null, t), null);
});
