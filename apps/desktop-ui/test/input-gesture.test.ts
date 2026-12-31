import test from 'node:test';
import assert from 'node:assert/strict';
import { bindProbeInput, createInputLane, deviceField, shiftField } from '../src/cad/input.ts';
import { wheelPinchScale } from '../src/cad/dom-pinch.ts';
import { readAppSource, readCatalog } from './helpers.ts';

const settle = () => new Promise(resolve => setImmediate(resolve));


function mockEnvironment() {
  class Target {
    handlers = new Map();
    addEventListener(type, callback) { this.handlers.set(type, callback); }
    removeEventListener(type) { this.handlers.delete(type); }
    emit(type, event = {}) { this.handlers.get(type)?.(event); }
  }
  const env = new Target();
  const element = new Target();
  element.rect = { left: 0, top: 0, width: 800, height: 600 };
  element.getBoundingClientRect = () => element.rect;
  let captured = null;
  element.setPointerCapture = id => { captured = id; };
  element.hasPointerCapture = id => captured === id;
  element.releasePointerCapture = id => { captured = null; element.emit('lostpointercapture', { pointerId: id }); };
  Object.assign(env, { innerWidth: 800, innerHeight: 600, devicePixelRatio: 1, document: { documentElement: {} } });
  const frames = new Map();
  let counter = 0;
  env.requestAnimationFrame = callback => { frames.set(++counter, callback); return counter; };
  env.cancelAnimationFrame = id => frames.delete(id);
  env.tick = () => { const tasks = [...frames.values()]; frames.clear(); tasks.forEach(callback => callback()); };
  // Same env-injection style as the rAF stubs: fake timers the fallback path
  // uses, driven explicitly by `runTimers` so a throttled rAF can be simulated.
  const timers = new Map();
  let timerCounter = 0;
  env.setTimeout = callback => { timers.set(++timerCounter, callback); return timerCounter; };
  env.clearTimeout = id => timers.delete(id);
  env.runTimers = () => { const tasks = [...timers.values()]; timers.clear(); tasks.forEach(callback => callback()); };
  const media = [];
  env.matchMedia = () => { const target = new Target(); media.push(target); return target; };
  env.ResizeObserver = class {
    constructor(callback) { env.observerNotify = callback; }
    observe(target) { env.observedTarget = target; }
    disconnect() { env.observerDisconnected = true; }
  };
  return { env, element, frames, media, timers, captured: () => captured };
}


test('the WebKit gesture sequence reports incremental pinch scales at the gesture position', () => {
  const { env, element } = mockEnvironment();
  const inputs = [];
  const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
  let prevented = 0;
  const gesture = (type, clientX, clientY, scale) => ({
    type, clientX, clientY, scale, preventDefault() { prevented++; },
  });
  element.emit('gesturestart', gesture('gesturestart', 10, 20, 1));
  element.emit('gesturechange', gesture('gesturechange', 10, 20, 1.5));
  // The second sample is cumulative (2.25×) and must land as another 1.5× step.
  element.emit('gesturechange', gesture('gesturechange', 30, 40, 2.25));
  // A repeated scale is no zoom: it must not become a 1× record.
  element.emit('gesturechange', gesture('gesturechange', 30, 40, 2.25));
  element.emit('gestureend', gesture('gestureend', 30, 40, 2.25));
  assert.equal(prevented, 5);
  const pinches = inputs.filter(input => input.kind === 'pinch');
  // One gesture is one bracketed run: begin on the first committed sample,
  // update on the next, and one terminal end frame at `gestureend` (which
  // carries no camera movement: dx/dy 0, scale 1).
  assert.deepEqual(pinches, [
    { kind: 'pinch', x: 10, y: 20, dx: 0, dy: 0, scale: 1.5, phase: 'begin' },
    { kind: 'pinch', x: 30, y: 40, dx: 0, dy: 0, scale: 1.5, phase: 'update' },
    { kind: 'pinch', x: 30, y: 40, dx: 0, dy: 0, scale: 1, phase: 'end' },
  ]);
  binding.dispose();
});

test('a ctrl+wheel during or just after a WebKit gesture is dropped, still cancelling the page zoom', () => {
  const { env, element } = mockEnvironment();
  const inputs = [];
  const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
  const gesture = (type, clientX, clientY, scale) => ({
    type, clientX, clientY, scale, preventDefault() {},
  });
  const ctrlWheel = () => {
    const event = {
      clientX: 12, clientY: 13, deltaX: 0, deltaY: -120, deltaMode: 0, ctrlKey: true,
      prevented: 0, preventDefault() { event.prevented++; },
    };
    return event;
  };
  const pinchScales = () => inputs.filter(input => input.kind === 'pinch').map(input => input.scale);
  // WebKit 15+ echoes one pinch as `ctrl`+wheel: the gesture is authoritative,
  // so while it is active the wheel adds no record — but it still cancels the
  // page default.
  element.emit('gesturestart', gesture('gesturestart', 10, 20, 1));
  element.emit('gesturechange', gesture('gesturechange', 10, 20, 1.5));
  const during = ctrlWheel();
  element.emit('wheel', during);
  assert.equal(during.prevented, 1);
  assert.deepEqual(pinchScales(), [1.5]);
  assert.equal(inputs.filter(input => input.kind === 'wheel').length, 0);
  // The 500 ms tail keeps the echo out even when its wheel lands right after
  // `gestureend` (the two signals have no ordering guarantee).
  element.emit('gestureend', gesture('gestureend', 10, 20, 1.5));
  // The gesture's terminal end frame (scale 1) closes the history segment; it
  // is not a zoom sample.
  assert.deepEqual(pinchScales(), [1.5, 1]);
  const after = ctrlWheel();
  element.emit('wheel', after);
  assert.equal(after.prevented, 1);
  assert.deepEqual(pinchScales(), [1.5, 1]);
  // A plain wheel inside the guard window is not a pinch echo: unchanged.
  element.emit('wheel', { clientX: 4, clientY: 5, deltaX: 0, deltaY: 3, deltaMode: 0, ctrlKey: false, preventDefault() {} });
  assert.deepEqual(inputs.at(-1), { kind: 'wheel', x: 4, y: 5, dx: 0, dy: 3 });
  binding.dispose();
});

test('a ctrl+wheel pinch burst is one begin/update run closed by the silence timer', () => {
  const { env, element } = mockEnvironment();
  const inputs = [];
  const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
  const ctrlWheel = deltaY => {
    element.emit('wheel', { clientX: 4, clientY: 5, deltaX: 0, deltaY, deltaMode: 0, ctrlKey: true, preventDefault() {} });
  };
  ctrlWheel(-100);
  ctrlWheel(-60);
  const pinches = inputs.filter(input => input.kind === 'pinch');
  assert.deepEqual(pinches.map(input => input.phase), ['begin', 'update']);
  assert.equal(inputs.filter(input => input.kind === 'pinch' && input.phase === 'end').length, 0,
    'no end while samples keep arriving');
  env.runTimers();
  const ends = inputs.filter(input => input.kind === 'pinch' && input.phase === 'end');
  assert.equal(ends.length, 1, 'the silence timer closes the segment once');
  assert.deepEqual(ends[0], { kind: 'pinch', x: 4, y: 5, dx: 0, dy: 0, scale: 1, phase: 'end' });
  // A later burst is a fresh gesture with its own begin.
  ctrlWheel(-40);
  assert.equal(inputs.at(-1).kind, 'pinch');
  assert.equal(inputs.at(-1).phase, 'begin');
  binding.dispose();
  assert.equal(inputs.filter(input => input.kind === 'pinch' && input.phase === 'end').length, 2);
});

test('dispose removes the gesture listeners too', () => {
  const { env, element } = mockEnvironment();
  const inputs = [];
  const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
  for (const type of ['gesturestart', 'gesturechange', 'gestureend', 'wheel']) {
    assert.equal(element.handlers.has(type), true, `${type} is bound`);
  }
  binding.dispose();
  assert.equal(element.handlers.size, 0);
  const count = inputs.length;
  element.emit('gesturechange', { type: 'gesturechange', clientX: 1, clientY: 1, scale: 2, preventDefault() {} });
  assert.equal(inputs.length, count);
});

test('a changed partition schedules exactly one delayed reconciliation report', () => {
  const { env, element, timers } = mockEnvironment();
  const inputs = [];
  const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
  // The startup report is the presenter gate, not a geometry change: it arms
  // no retry, and a plain re-measure stays deduplicated.
  assert.equal(inputs.length, 1);
  assert.equal(timers.size, 0);
  element.rect = { left: 0, top: 262, width: 1764, height: 657 };
  env.observerNotify(); env.tick();
  assert.deepEqual(inputs.at(-1), { kind: 'resize', x: 0, y: 262, width: 1764, height: 657, dpr: 1 });
  // A change re-arms the single retry rather than stacking timers.
  assert.equal(timers.size, 1);
  env.runTimers();
  // The retry re-sends the unchanged rect (fresh lane sequence) and does not
  // arm itself again.
  assert.deepEqual(inputs.at(-1), { kind: 'resize', x: 0, y: 262, width: 1764, height: 657, dpr: 1 });
  assert.deepEqual(inputs.map(input => input.kind), ['resize', 'resize', 'resize']);
  assert.equal(timers.size, 0);
  binding.dispose();
});

test('a resize whose animation frame never runs is still reported by the timer fallback', () => {
  const { env, element } = mockEnvironment();
  const inputs = [];
  const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
  const before = inputs.length;
  element.rect = { left: 0, top: 262, width: 1764, height: 657 };
  env.observerNotify(); // schedules the frame that a throttled webview never runs
  assert.equal(inputs.length, before);
  env.runTimers();
  assert.deepEqual(inputs.at(-1), { kind: 'resize', x: 0, y: 262, width: 1764, height: 657, dpr: 1 });
  // The cancelled frame must not deliver a second, stale report.
  env.tick();
  assert.equal(inputs.length, before + 1);
  binding.dispose();
});

test('dispose clears the pending resize fallback and reconciliation retry', () => {
  const { env, element, timers } = mockEnvironment();
  const inputs = [];
  const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
  env.observerNotify();
  assert.equal(timers.size, 1); // this resize's fallback (no startup retry)
  const count = inputs.length;
  binding.dispose();
  assert.equal(timers.size, 0);
  env.runTimers();
  assert.equal(inputs.length, count);
});
