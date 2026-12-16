// Contract tests for the shared floating-window arithmetic and the responsive
// default reflow in FloatingWindow.
//
// The pure clamping tests pin the smaller-layer rule (a window never keeps a
// minimum size larger than a shrunk viewport/layer), and the source assertions
// pin the reflow contract: the default re-applies on layer/viewport changes
// while the user has not dragged/resized, and never after.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import {
  clampFloatingGeometry,
  clampFloatingHeight,
  clampFloatingWidth,
  moveFloatingGeometry,
} from '../src/layout/floating-window.ts';

const LIMITS = { minWidth: 320, maxWidth: 900, minHeight: 320 };

test('a smaller positive layer wins over the declared minimum size', () => {
  assert.equal(clampFloatingWidth(480, 300, LIMITS), 300);
  assert.equal(clampFloatingWidth(480, 240, LIMITS), 240);
  assert.equal(clampFloatingHeight(688, 200, LIMITS), 200);
  const clamped = clampFloatingGeometry(
    { left: 16, top: 48, width: 480, height: 688 },
    { width: 300, height: 200 },
    LIMITS,
    'both',
  );
  assert.equal(clamped.width, 300);
  assert.equal(clamped.height, 200);
  assert.ok(clamped.top + (clamped.height ?? 0) <= 200);
  // A layer larger than the minimum still clamps to the declared bounds.
  assert.equal(clampFloatingWidth(5000, 1200, LIMITS), LIMITS.maxWidth);
  assert.equal(clampFloatingHeight(10, 800, LIMITS), LIMITS.minHeight);
});

test('an unknown layer keeps the declared minimum for pre-measurement renders', () => {
  assert.equal(clampFloatingWidth(480, 0, LIMITS), 480);
  assert.equal(clampFloatingWidth(Number.NaN, Number.NaN, LIMITS), LIMITS.minWidth);
  assert.equal(clampFloatingHeight(688, 0, LIMITS), LIMITS.minHeight);
  assert.equal(clampFloatingHeight(10, 0, LIMITS), LIMITS.minHeight);
});

test('moving a both-axis window keeps its box inside the layer bottom edge', () => {
  const start = { left: 16, top: 48, width: 480, height: 688 };
  const moved = moveFloatingGeometry(start, 0, 10000, { width: 1280, height: 800 }, LIMITS, 'both');
  assert.equal(moved.top + (moved.height ?? 0), 800);
});

test('the container reflows the default on every layer change until touched', async () => {
  const source = await readModule('components/FloatingWindow.tsx');
  assert.ok(source.includes('if (current.touched) return;'), 'a touched window is never overwritten');
  assert.ok(source.includes('touched: true'), 'drag/resize/preset marks the window as user-owned');
  assert.equal(source.includes('sized:'), false, 'no one-time sized latch freezes the default');
  assert.equal(source.includes('current.sized'), false, 'the default is not gated on a one-time latch');
  assert.ok(
    source.includes('}, [measuredWidth, measuredHeight, windowKey]);'),
    'the measured layer size is the effect dependency, so resizing re-solves',
  );
  assert.ok(
    source.includes('STATES.set(ctx.key, { ...current, geometry });'),
    'an untouched window stores the new responsive geometry',
  );
});
