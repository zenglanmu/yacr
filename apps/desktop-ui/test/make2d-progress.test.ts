import test from 'node:test';
import assert from 'node:assert/strict';
import { make2dProgressView, parseMake2DProgress } from '../src/cad/make2d-progress.ts';
import { bannerTone, statusBannerText } from '../src/host/notice.ts';

const base = { phase: 'classify', done: 50, total: 200 };

// Interpolate from the params the view actually passes; no catalog is needed.
const t = (key: string, params?: Record<string, unknown>): string =>
  params ? `${key}(${Object.values(params).join('/')})` : key;

test('make2dProgress parses a live block and an absent block', () => {
  assert.deepEqual(parseMake2DProgress(base), base);
  assert.equal(parseMake2DProgress(null), null);
  assert.equal(parseMake2DProgress(undefined), null);
});

test('make2dProgress rejects a malformed block', () => {
  for (const value of [
    {},
    { ...base, phase: '' },
    { ...base, phase: 1 },
    { ...base, done: -1 },
    { ...base, done: 1.5 },
    { ...base, total: '200' },
  ]) {
    assert.throws(() => parseMake2DProgress(value), /CAD_STATUS_INVALID/);
  }
});

test('make2dProgressView reports the real phase percentage', () => {
  const view = make2dProgressView(base, t)!;
  assert.equal(view.phase, 'classify');
  assert.equal(view.percent, 25);
  assert.equal(view.ratio, 0.25);
  assert.match(view.label, /^make2d\.progress\.classify\(25\)$/);
});

test('make2dProgressView stays indeterminate until the phase has a total', () => {
  const view = make2dProgressView({ ...base, done: 0, total: 0 }, t)!;
  assert.equal(view.percent, null);
  assert.equal(view.ratio, null);
  assert.equal(view.label, 'make2d.progress.measuring');
  assert.equal(make2dProgressView(null, t), null);
});

test('Make 2D settlement uses a success/notice tone, never an error tone', () => {
  assert.equal(bannerTone('make2d.done'), 'success');
  assert.equal(bannerTone('make2d.done_insert_skipped'), 'success');
  assert.equal(bannerTone('make2d.stale'), 'notice');
  assert.equal(bannerTone('make2d.cancelled'), 'notice');
  assert.equal(bannerTone('command.failed'), 'error');
  assert.equal(statusBannerText('make2d.done', t), 'make2d.done');
  assert.equal(statusBannerText('make2d.stale', t), 'make2d.stale');
});
