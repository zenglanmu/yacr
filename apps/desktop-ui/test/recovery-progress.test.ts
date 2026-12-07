import test from 'node:test';
import assert from 'node:assert/strict';
import { parseRecoveryProgress, recoveryProgressView } from '../src/cad/recovery-progress.ts';
import { bannerTone, statusBannerText } from '../src/host/notice.ts';

const t = (key: string): string => key;

test('recoveryProgress parses a live block and an absent block', () => {
  const block = { phase: 'encode', done: 0, total: 0 };
  assert.deepEqual(parseRecoveryProgress(block), block);
  assert.equal(parseRecoveryProgress(null), null);
  assert.equal(parseRecoveryProgress(undefined), null);
});

test('recoveryProgress rejects a malformed block', () => {
  for (const value of [
    {},
    { phase: '', done: 0, total: 0 },
    { phase: 1, done: 0, total: 0 },
    { phase: 'encode', done: -1, total: 0 },
    { phase: 'encode', done: 0, total: 1.5 },
    { phase: 'encode', done: 0, total: '0' },
  ]) {
    assert.throws(() => parseRecoveryProgress(value), /CAD_STATUS_INVALID/);
  }
});

test('recoveryProgressView names the stable phase and has no fake percentage', () => {
  assert.equal(recoveryProgressView({ phase: 'snapshot', done: 0, total: 0 }, t)?.label,
    'recovery.progress.snapshot');
  assert.equal(recoveryProgressView({ phase: 'encode', done: 0, total: 0 }, t)?.label,
    'recovery.progress.encode');
  assert.equal(recoveryProgressView({ phase: 'write', done: 0, total: 0 }, t)?.label,
    'recovery.progress.write');
  assert.equal(recoveryProgressView({ phase: 'future', done: 0, total: 0 }, t)?.label,
    'recovery.progress.measuring');
  assert.equal(recoveryProgressView(null, t), null);
});

test('the recovery success line is a success banner, not an error', () => {
  assert.equal(bannerTone('recovery.saved'), 'success');
  assert.equal(statusBannerText('recovery.saved', t), 'recovery.saved');
});
