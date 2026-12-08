import test from 'node:test';
import assert from 'node:assert/strict';
import { DEFAULT_PINCH_OPTIONS, PINCH_ARM_SAMPLES, PinchArbiter, normalizePinchOptions } from '../src/cad/pinch-intent.ts';
import { pinchOptionsFromNavigation } from '../src/cad/navigation.ts';

const at = (x: number, y: number) => ({ x, y });

test('a parallel drag commits to pan and never emits a zoom ratio', () => {
  const arbiter = new PinchArbiter();
  arbiter.begin(at(100, 100), at(200, 100));
  // The first contact alone is ambiguous: it changes both the midpoint and the
  // distance, so the arbiter waits for the partner.
  assert.equal(arbiter.sample(at(100, 100), at(220, 100)), null);
  assert.equal(arbiter.channel, 'undecided');
  // Both contacts moved +20 in parallel: pure pan.
  assert.deepEqual(arbiter.sample(at(120, 100), at(220, 100)), {
    x: 170, y: 100, dx: 20, dy: 0, scale: 1,
  });
  assert.equal(arbiter.channel, 'pan');
  // A later distance change is ignored: the channel is locked until reset.
  assert.deepEqual(arbiter.sample(at(120, 100), at(260, 100)), {
    x: 190, y: 100, dx: 20, dy: 0, scale: 1,
  });
});

test('a symmetric pinch commits to zoom anchored at the baseline midpoint', () => {
  const arbiter = new PinchArbiter();
  arbiter.begin(at(100, 100), at(200, 100));
  assert.equal(arbiter.sample(at(80, 100), at(200, 100)), null);
  // Distance 140 vs 100, midpoint still (150, 100): pure zoom.
  assert.deepEqual(arbiter.sample(at(80, 100), at(220, 100)), {
    x: 150, y: 100, dx: 0, dy: 0, scale: 1.4,
  });
  assert.equal(arbiter.channel, 'zoom');
  // The midpoint moved to (170, 100), but the anchor stays at the baseline and
  // no pan is emitted: that drift is exactly what this module removes.
  assert.deepEqual(arbiter.sample(at(80, 100), at(260, 100)), {
    x: 150, y: 100, dx: 0, dy: 0, scale: 180 / 140,
  });
});

test('motion inside the deadzone moves nothing', () => {
  const arbiter = new PinchArbiter();
  arbiter.begin(at(100, 100), at(200, 100));
  assert.equal(arbiter.sample(at(103, 100), at(203, 100)), null);
  assert.equal(arbiter.sample(at(105, 100), at(205, 100)), null);
  assert.equal(arbiter.channel, 'undecided');
});

test('a one-finger-anchored pinch commits to zoom at the sample cap', () => {
  const arbiter = new PinchArbiter();
  arbiter.begin(at(0, 0), at(100, 0));
  assert.equal(arbiter.sample(at(0, 0), at(120, 0)), null);
  assert.equal(arbiter.sample(at(0, 0), at(140, 0)), null);
  // The third sample reaches the cap even though only one contact moved.
  const committed = arbiter.sample(at(0, 0), at(160, 0));
  assert.equal(arbiter.channel, 'zoom');
  assert.deepEqual(committed, { x: 50, y: 0, dx: 0, dy: 0, scale: 1.6 });
  assert.deepEqual(arbiter.sample(at(0, 0), at(180, 0)), {
    x: 50, y: 0, dx: 0, dy: 0, scale: 180 / 160,
  });
});

test('a zero baseline distance commits at scale 1 and then zooms incrementally', () => {
  const arbiter = new PinchArbiter();
  arbiter.begin(at(10, 10), at(10, 10));
  assert.equal(arbiter.sample(at(10, 10), at(40, 10)), null);
  assert.equal(arbiter.sample(at(10, 10), at(70, 10)), null);
  // No ratio exists against a zero baseline: the honest "no zoom" is 1.
  assert.deepEqual(arbiter.sample(at(10, 10), at(100, 10)), {
    x: 10, y: 10, dx: 0, dy: 0, scale: 1,
  });
  // Later samples are incremental again.
  assert.deepEqual(arbiter.sample(at(10, 10), at(130, 10)), {
    x: 10, y: 10, dx: 0, dy: 0, scale: 120 / 90,
  });
});

test('reset forgets the committed channel and the baseline', () => {
  const arbiter = new PinchArbiter();
  arbiter.begin(at(0, 0), at(100, 0));
  arbiter.sample(at(0, 0), at(60, 0));
  arbiter.sample(at(20, 0), at(60, 0));
  assert.notEqual(arbiter.channel, 'undecided');
  arbiter.reset();
  assert.equal(arbiter.channel, 'undecided');
  assert.equal(arbiter.sample(at(50, 0), at(150, 0)), null, 'no baseline after reset');
});

test('non-finite input is refused instead of poisoning a camera', () => {
  const arbiter = new PinchArbiter();
  arbiter.begin(at(0, 0), at(100, 0));
  assert.equal(arbiter.sample(at(Number.NaN, 0), at(100, 0)), null);
  arbiter.begin(at(Number.NaN, 0), at(100, 0));
  assert.equal(arbiter.channel, 'undecided');
  assert.equal(arbiter.sample(at(0, 0), at(100, 0)), null);
});

test('the arm cap is small enough to decide a normal two-contact gesture quickly', () => {
  // A contract on the constant, so tuning it stays a deliberate choice: three
  // events is one or two input frames at the rates the binding runs at.
  assert.equal(PINCH_ARM_SAMPLES, 3);
});

test('normalizePinchOptions keeps the host range and replaces unusable values', () => {
  assert.deepEqual(normalizePinchOptions({}), DEFAULT_PINCH_OPTIONS);
  assert.deepEqual(
    normalizePinchOptions({ panDeadzonePx: 20, zoomDeadzonePx: 40, switchChannel: true }),
    { panDeadzonePx: 20, zoomDeadzonePx: 40, switchChannel: true },
  );
  // Out of range, non-finite and wrong-typed values fall back per field.
  assert.deepEqual(
    normalizePinchOptions({ panDeadzonePx: 0, zoomDeadzonePx: 999, switchChannel: 'yes' }),
    DEFAULT_PINCH_OPTIONS,
  );
  assert.deepEqual(
    normalizePinchOptions({ panDeadzonePx: Number.NaN, zoomDeadzonePx: 12.6, switchChannel: false }),
    { panDeadzonePx: 8, zoomDeadzonePx: 13, switchChannel: false },
  );
});

test('a configured pan deadzone changes when the gesture commits', () => {
  const arbiter = new PinchArbiter({ panDeadzonePx: 20 });
  arbiter.begin(at(0, 0), at(100, 0));
  assert.equal(arbiter.sample(at(0, 0), at(110, 0)), null);
  // Both contacts moved, but the centroid travelled only 10 px: still inside
  // the configured deadzone.
  assert.equal(arbiter.sample(at(10, 0), at(110, 0)), null);
  assert.equal(arbiter.channel, 'undecided');
  // 20 px of centroid travel commits to pan.
  assert.equal(arbiter.channel, 'undecided');
  assert.deepEqual(arbiter.sample(at(20, 0), at(120, 0)), {
    x: 70, y: 0, dx: 20, dy: 0, scale: 1,
  });
  assert.equal(arbiter.channel, 'pan');
});

test('the default policy keeps a committed pan through a later pinch', () => {
  const arbiter = new PinchArbiter();
  arbiter.begin(at(0, 0), at(100, 0));
  assert.equal(arbiter.sample(at(0, 0), at(120, 0)), null);
  assert.deepEqual(arbiter.sample(at(20, 0), at(120, 0)), {
    x: 70, y: 0, dx: 20, dy: 0, scale: 1,
  });
  // The contacts now spread, but the default lock keeps panning.
  assert.deepEqual(arbiter.sample(at(0, 0), at(120, 0)), {
    x: 60, y: 0, dx: -10, dy: 0, scale: 1,
  });
  assert.equal(arbiter.channel, 'pan');
});

test('switchChannel re-commits on a dominant opposite motion', () => {
  const arbiter = new PinchArbiter({ switchChannel: true });
  arbiter.begin(at(0, 0), at(100, 0));
  assert.equal(arbiter.sample(at(0, 0), at(120, 0)), null);
  assert.deepEqual(arbiter.sample(at(20, 0), at(120, 0)), {
    x: 70, y: 0, dx: 20, dy: 0, scale: 1,
  });
  // Spread the contacts: the distance step (20) dominates the midpoint step
  // (10), so the gesture re-commits to zoom and anchors at the current midpoint.
  assert.deepEqual(arbiter.sample(at(0, 0), at(120, 0)), {
    x: 60, y: 0, dx: 0, dy: 0, scale: 1.2,
  });
  assert.equal(arbiter.channel, 'zoom');
  // Continue zooming: the anchor does not follow the midpoint.
  assert.deepEqual(arbiter.sample(at(0, 0), at(140, 0)), {
    x: 60, y: 0, dx: 0, dy: 0, scale: 140 / 120,
  });
  // A parallel step (perpendicular to the pair line, so the distance barely
  // changes) now dominates, so it re-commits to pan.
  assert.deepEqual(arbiter.sample(at(0, 20), at(140, 0)), {
    x: 70, y: 10, dx: 0, dy: 10, scale: 1,
  });
  assert.equal(arbiter.channel, 'pan');
});

test('the navigation block fills the pinch policy with documented fallbacks', () => {
  assert.deepEqual(pinchOptionsFromNavigation(undefined), DEFAULT_PINCH_OPTIONS);
  assert.deepEqual(
    pinchOptionsFromNavigation({
      navbarVisible: true,
      viewCubeDisplay: 3,
      viewCubeIn2d: true,
      viewCubeIn3d: true,
      pinchPanDeadzonePx: 20,
      pinchZoomDeadzonePx: 12,
      pinchSwitchChannel: true,
    }),
    { panDeadzonePx: 20, zoomDeadzonePx: 12, switchChannel: true },
  );
  assert.deepEqual(
    pinchOptionsFromNavigation({
      navbarVisible: true,
      viewCubeDisplay: 3,
      viewCubeIn2d: true,
      viewCubeIn3d: true,
      pinchPanDeadzonePx: 0,
      pinchZoomDeadzonePx: 999,
      pinchSwitchChannel: false,
    }),
    DEFAULT_PINCH_OPTIONS,
  );
});
