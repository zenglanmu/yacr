import test from 'node:test';
import assert from 'node:assert/strict';
import {
  parsePointCloudAttachProgress,
  pointCloudAttachProgressView,
} from '../src/cad/pointcloud-progress.ts';
import { bannerTone, statusBannerText } from '../src/host/notice.ts';

const t = (key: string, params?: Record<string, unknown>): string =>
  params ? `${key}(${Object.values(params).join('/')})` : key;

test('pointCloudAttachProgress parses a live block and absent block', () => {
  const base = { phase: 'decode', done: 0, total: 0 };
  assert.deepEqual(parsePointCloudAttachProgress(base), base);
  assert.equal(parsePointCloudAttachProgress(null), null);
  assert.equal(parsePointCloudAttachProgress(undefined), null);
});

test('pointCloudAttachProgress rejects malformed blocks', () => {
  for (const value of [
    {},
    { phase: '', done: 0, total: 0 },
    { phase: 1, done: 0, total: 0 },
    { phase: 'decode', done: -1, total: 0 },
    { phase: 'decode', done: 0, total: 1.5 },
    { phase: 'decode', done: 0, total: '0' },
  ]) {
    assert.throws(() => parsePointCloudAttachProgress(value), /CAD_STATUS_INVALID/);
  }
});

test('pointCloudAttachProgress stays indeterminate without a measured total', () => {
  const decode = pointCloudAttachProgressView({ phase: 'decode', done: 0, total: 0 }, t)!;
  assert.equal(decode.percent, null);
  assert.equal(decode.ratio, null);
  assert.equal(decode.label, 'pointcloudattach.progress.decode');
  const finalize = pointCloudAttachProgressView({ phase: 'finalize', done: 0, total: 0 }, t)!;
  assert.equal(finalize.label, 'pointcloudattach.progress.finalize');
  const unknown = pointCloudAttachProgressView({ phase: 'future', done: 0, total: 0 }, t)!;
  assert.equal(unknown.label, 'pointcloudattach.progress.measuring');
  assert.equal(pointCloudAttachProgressView(null, t), null);
});

test('pointCloudAttachProgress reports a real percentage when measured', () => {
  const view = pointCloudAttachProgressView({ phase: 'decode', done: 25, total: 100 }, t)!;
  assert.equal(view.percent, 25);
  assert.equal(view.ratio, 0.25);
  assert.equal(view.label, 'pointcloudattach.progress.count(25)');
});

test('POINTCLOUDATTACH settlement uses success/notice tones, never errors', () => {
  assert.equal(bannerTone('pointcloudattach.done'), 'success');
  assert.equal(bannerTone('pointcloudattach.stale'), 'notice');
  assert.equal(bannerTone('pointcloudattach.cancelled'), 'notice');
  assert.equal(bannerTone('pointcloud.corrupt: header'), 'error');
  assert.equal(statusBannerText('pointcloudattach.done', t), 'pointcloudattach.done');
  assert.equal(statusBannerText('pointcloudattach.stale', t), 'pointcloudattach.stale');
  assert.equal(statusBannerText('pointcloudattach.cancelled', t), 'pointcloudattach.cancelled');
});
