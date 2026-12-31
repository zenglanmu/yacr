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

test('resize is an ordered barrier that move coalescing cannot erase', async () => {
  const sent = [];
  let unblock;
  const lane = createInputLane(async input => {
    sent.push(input);
    if (sent.length === 1) await new Promise(resolve => { unblock = resolve; });
  }, assert.fail);
  lane.push({ kind: 'pointer_down' });
  lane.push({ kind: 'pointer_move', x: 10 });
  lane.push({ kind: 'resize', x: 0, y: 101, width: 800, height: 420, dpr: 2 });
  for (let i = 0; i < 1000; i++) lane.push({ kind: 'pointer_move', x: i });
  lane.push({ kind: 'pointer_up' });
  unblock(); await settle();
  assert.deepEqual(sent.map(input => input.kind), ['pointer_down', 'pointer_move', 'resize', 'pointer_move', 'pointer_up']);
  assert.equal(sent[2].y, 101);
  assert.equal(sent[3].x, 999);
  assert.ok(sent.every((input, i) => !i || input.sequence > sent[i - 1].sequence));
});

test('pointermove is still delivered by the timer fallback when rAF never ticks', () => {
  const { env, element, frames, timers } = mockEnvironment();
  const inputs = [];
  const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
  const before = inputs.length;
  element.emit('pointermove', { pointerId: 7, clientX: 11, clientY: 22, button: -1, buttons: 0 });
  // A frame is pending, but an occluded/unfocused webview never runs it.
  assert.equal(frames.size, 1);
  assert.equal(timers.size, 1);
  assert.equal(inputs.length, before, 'nothing is delivered before a flush');
  env.runTimers();
  assert.deepEqual(inputs.slice(before), [{ kind: 'pointer_move', x: 11, y: 22 }]);
  // The fallback cancelled the still-pending frame: delivering once, not twice.
  assert.equal(frames.size, 0);
  assert.equal(timers.size, 0);
  binding.dispose();
});

test('the fallback coalesces several moves into one latest-position delivery', () => {
  const { env, element, timers } = mockEnvironment();
  const inputs = [];
  const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
  const before = inputs.length;
  for (let x = 1; x <= 20; x++) element.emit('pointermove', { pointerId: 7, clientX: x, clientY: 1, button: -1, buttons: 0 });
  // One fallback for the whole burst, not one per move.
  assert.equal(timers.size, 1);
  env.runTimers();
  const moves = inputs.slice(before).filter(input => input.kind === 'pointer_move');
  assert.equal(moves.length, 1);
  assert.equal(moves[0].x, 20);
  binding.dispose();
});

test('a pending fallback is cancelled by pointerup, pointerleave and blur', () => {
  // pointerup: the buffered move flushes before the up, then the fallback is gone.
  {
    const { env, element, frames, timers } = mockEnvironment();
    const inputs = [];
    const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
    element.emit('pointerdown', { pointerId: 7, clientX: 1, clientY: 1, button: 0 });
    element.emit('pointermove', { pointerId: 7, clientX: 2, clientY: 1, button: -1, buttons: 1 });
    assert.equal(timers.size, 1);
    const before = inputs.length;
    element.emit('pointerup', { pointerId: 7, clientX: 2, clientY: 1, button: 0 });
    assert.equal(timers.size, 0);
    assert.equal(frames.size, 0);
    assert.deepEqual(inputs.slice(before).map(input => input.kind), ['pointer_move', 'pointer_up']);
    env.runTimers(); // a straggler must not deliver a second, stale move
    assert.deepEqual(inputs.slice(before).map(input => input.kind), ['pointer_move', 'pointer_up']);
    binding.dispose();
  }
  // pointerleave while idle: flush then leave, no stale move after.
  {
    const { env, element, timers } = mockEnvironment();
    const inputs = [];
    const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
    element.emit('pointermove', { pointerId: 7, clientX: 5, clientY: 5, button: -1, buttons: 0 });
    assert.equal(timers.size, 1);
    const before = inputs.length;
    element.emit('pointerleave', { pointerId: 7, clientX: 6, clientY: 5, button: 0, buttons: 0 });
    assert.equal(timers.size, 0);
    assert.deepEqual(inputs.slice(before).map(input => input.kind), ['pointer_move', 'pointer_leave']);
    env.runTimers();
    assert.deepEqual(inputs.slice(before).map(input => input.kind), ['pointer_move', 'pointer_leave']);
    binding.dispose();
  }
  // blur: the buffered move flushes before the cancel/blur, and nothing follows.
  {
    const { env, element, timers } = mockEnvironment();
    const inputs = [];
    const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
    element.emit('pointerdown', { pointerId: 7, clientX: 1, clientY: 1, button: 0 });
    element.emit('pointermove', { pointerId: 7, clientX: 9, clientY: 1, button: -1, buttons: 1 });
    assert.equal(timers.size, 1);
    const before = inputs.length;
    env.emit('blur');
    assert.equal(timers.size, 0);
    assert.deepEqual(inputs.slice(before).map(input => input.kind), ['pointer_move', 'pointer_cancel', 'blur']);
    env.runTimers();
    assert.deepEqual(inputs.slice(before).map(input => input.kind), ['pointer_move', 'pointer_cancel', 'blur']);
    binding.dispose();
  }
});

test('when rAF fires the pending fallback is cancelled, so a move is delivered once', () => {
  const { env, element, frames, timers } = mockEnvironment();
  const inputs = [];
  const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
  const before = inputs.length;
  for (let x = 1; x <= 5; x++) element.emit('pointermove', { pointerId: 7, clientX: x, clientY: 3, button: -1, buttons: 0 });
  assert.equal(frames.size, 1);
  assert.equal(timers.size, 1);
  env.tick();
  assert.equal(timers.size, 0);
  assert.deepEqual(inputs.slice(before).map(input => input.kind), ['pointer_move']);
  assert.equal(inputs.at(-1).x, 5);
  env.runTimers(); // the cancelled fallback must not deliver a duplicate
  assert.deepEqual(inputs.slice(before).map(input => input.kind), ['pointer_move']);
  binding.dispose();
});

test('the first move after an idle period is still delivered promptly by the fallback', () => {
  const { env, element, timers } = mockEnvironment();
  const inputs = [];
  const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
  // Idle: no buffered move, no pending fallback.
  assert.equal(timers.size, 0);
  element.emit('pointermove', { pointerId: 7, clientX: 100, clientY: 200, button: -1, buttons: 0 });
  assert.equal(timers.size, 1);
  env.runTimers();
  assert.deepEqual(inputs.at(-1), { kind: 'pointer_move', x: 100, y: 200 });
  // A later move on a fresh dirty buffer is delivered just the same.
  element.emit('pointermove', { pointerId: 7, clientX: 101, clientY: 201, button: -1, buttons: 0 });
  assert.equal(timers.size, 1);
  env.runTimers();
  assert.deepEqual(inputs.at(-1), { kind: 'pointer_move', x: 101, y: 201 });
  binding.dispose();
});

test('deviceField reads pointerType and never guesses', () => {
  assert.deepEqual(deviceField({ pointerType: 'touch' }), { device: 'touch' });
  assert.deepEqual(deviceField({ pointerType: 'pen' }), { device: 'pen' });
  assert.deepEqual(deviceField({ pointerType: 'mouse' }), { device: 'mouse' });
  // Absent/empty/unknown is not a guess: the field is omitted (host reads mouse).
  for (const event of [undefined, null, {}, { pointerType: '' }, { pointerType: 'unknown' }]) {
    assert.deepEqual(deviceField(event), {});
  }
});

test('a touch pointer carries device on down/move/up; a missing or empty pointerType omits it', () => {
  const { env, element } = mockEnvironment();
  const inputs = [];
  const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
  element.emit('pointerdown', { pointerId: 1, clientX: 5, clientY: 5, button: 0, pointerType: 'touch' });
  assert.equal(inputs.at(-1).device, 'touch');
  element.emit('pointermove', { pointerId: 1, clientX: 6, clientY: 5, button: -1, pointerType: 'touch' });
  env.tick();
  assert.equal(inputs.at(-1).device, 'touch');
  element.emit('pointerup', { pointerId: 1, clientX: 6, clientY: 5, button: 0, pointerType: 'touch' });
  assert.equal(inputs.at(-1).device, 'touch');
  // Old hosts/synthetic events report no pointerType: no field, not a guessed one.
  element.emit('pointerdown', { pointerId: 2, clientX: 1, clientY: 1, button: 0 });
  assert.ok(!('device' in inputs.at(-1)));
  element.emit('pointermove', { pointerId: 2, clientX: 2, clientY: 1, button: -1 });
  env.tick();
  assert.ok(!('device' in inputs.at(-1)));
  element.emit('pointerup', { pointerId: 2, clientX: 2, clientY: 1, button: 0 });
  assert.ok(!('device' in inputs.at(-1)));
  // An explicitly empty pointerType is the same as absent.
  element.emit('pointerdown', { pointerId: 3, clientX: 1, clientY: 1, button: 0, pointerType: '' });
  assert.ok(!('device' in inputs.at(-1)));
  element.emit('pointerup', { pointerId: 3, clientX: 1, clientY: 1, button: 0, pointerType: '' });
  assert.ok(!('device' in inputs.at(-1)));
  binding.dispose();
});

test('one touch contact behaves as before: down, coalesced move, up', () => {
  const { env, element, frames } = mockEnvironment();
  const inputs = [];
  const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
  const before = inputs.length;
  element.emit('pointerdown', { pointerId: 4, clientX: 100, clientY: 100, button: 0, pointerType: 'touch' });
  for (let x = 101; x <= 120; x++) element.emit('pointermove', { pointerId: 4, clientX: x, clientY: 100, button: -1, pointerType: 'touch' });
  assert.equal(frames.size, 1);
  element.emit('pointerup', { pointerId: 4, clientX: 120, clientY: 100, button: 0, pointerType: 'touch' });
  assert.deepEqual(inputs.slice(before), [
    { kind: 'pointer_down', x: 100, y: 100, button: 0, shift: false, control: false, device: 'touch' },
    { kind: 'pointer_move', x: 120, y: 100, device: 'touch' },
    { kind: 'pointer_up', x: 120, y: 100, button: 0, shift: false, control: false, device: 'touch' },
  ]);
  binding.dispose();
});

test('a second touch contact cancels once, then a parallel drag is a pure pan', () => {
  const { env, element, frames } = mockEnvironment();
  const inputs = [];
  const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
  const before = inputs.length;
  element.emit('pointerdown', { pointerId: 1, clientX: 100, clientY: 100, button: 0, pointerType: 'touch' });
  element.emit('pointermove', { pointerId: 1, clientX: 100, clientY: 100, button: -1, pointerType: 'touch' });
  assert.equal(frames.size, 1);
  element.emit('pointerdown', { pointerId: 2, clientX: 200, clientY: 100, button: 0, pointerType: 'touch' });
  // The pending single-contact move is flushed, the gesture ends exactly once,
  // and no pointer_down is sent for the second finger.
  assert.deepEqual(inputs.slice(before).map(input => input.kind), ['pointer_down', 'pointer_move', 'pointer_cancel']);
  assert.equal(inputs.slice(before).filter(input => input.kind === 'pointer_cancel').length, 1);
  assert.equal(frames.size, 0);
  const afterSecond = inputs.length;
  // Baseline: p1(100,100), p2(200,100) => midpoint (150,100), distance 100.
  // The first contact alone is ambiguous (it changes the distance), so the
  // arbiter waits for the other contact before committing.
  element.emit('pointermove', { pointerId: 2, clientX: 220, clientY: 100, button: -1, pointerType: 'touch' });
  assert.equal(inputs.length, afterSecond, 'one contact alone is not a decision');
  element.emit('pointermove', { pointerId: 1, clientX: 120, clientY: 100, button: -1, pointerType: 'touch' });
  // Both contacts moved +20 in parallel: midpoint (170,100), distance 100.
  assert.deepEqual(inputs.at(-1), { kind: 'pinch', x: 170, y: 100, dx: 20, dy: 0, scale: 1, phase: 'begin' });
  element.emit('pointermove', { pointerId: 2, clientX: 230, clientY: 100, button: -1, pointerType: 'touch' });
  assert.deepEqual(inputs.at(-1), { kind: 'pinch', x: 175, y: 100, dx: 5, dy: 0, scale: 1, phase: 'update' });
  // Neither contact emits a pointer move/up while pinching, and the pan never
  // carries a zoom ratio.
  assert.deepEqual(inputs.slice(afterSecond).map(input => input.kind), ['pinch', 'pinch']);
  binding.dispose();
});

test('a symmetric two-finger pinch is a pure zoom with a fixed baseline anchor', () => {
  const { env, element } = mockEnvironment();
  const inputs = [];
  const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
  element.emit('pointerdown', { pointerId: 1, clientX: 100, clientY: 100, button: 0, pointerType: 'touch' });
  element.emit('pointerdown', { pointerId: 2, clientX: 200, clientY: 100, button: 0, pointerType: 'touch' });
  const afterSecond = inputs.length;
  // Baseline: midpoint (150,100), distance 100. One contact alone is ambiguous.
  element.emit('pointermove', { pointerId: 1, clientX: 80, clientY: 100, button: -1, pointerType: 'touch' });
  assert.equal(inputs.length, afterSecond, 'the first contact alone is not a decision');
  element.emit('pointermove', { pointerId: 2, clientX: 220, clientY: 100, button: -1, pointerType: 'touch' });
  // Distance 140 vs 100, midpoint still (150,100): pure zoom.
  assert.deepEqual(inputs.at(-1), { kind: 'pinch', x: 150, y: 100, dx: 0, dy: 0, scale: 1.4, phase: 'begin' });
  // An asymmetric continuation moves the midpoint to (170,100), but the zoom
  // stays anchored at the baseline midpoint and emits no pan.
  element.emit('pointermove', { pointerId: 2, clientX: 260, clientY: 100, button: -1, pointerType: 'touch' });
  assert.equal(inputs.at(-1).x, 150);
  assert.equal(inputs.at(-1).y, 100);
  assert.equal(inputs.at(-1).dx, 0);
  assert.equal(inputs.at(-1).dy, 0);
  assert.equal(inputs.at(-1).scale, 180 / 140);
  binding.dispose();
});

test('the binding reads the two-finger policy from its provider', () => {
  const { env, element } = mockEnvironment();
  const inputs = [];
  let options = { panDeadzonePx: 8, zoomDeadzonePx: 30, switchChannel: false };
  const binding = bindProbeInput(
    element,
    { canStart: () => true, push: input => { inputs.push(input); return true; } },
    env,
    () => options,
  );
  element.emit('pointerdown', { pointerId: 1, clientX: 0, clientY: 0, button: 0, pointerType: 'touch' });
  element.emit('pointerdown', { pointerId: 2, clientX: 100, clientY: 0, button: 0, pointerType: 'touch' });
  const afterSecond = inputs.length;
  // A 10 px distance change is inside the configured 30 px zoom deadzone.
  element.emit('pointermove', { pointerId: 2, clientX: 110, clientY: 0, button: -1, pointerType: 'touch' });
  element.emit('pointermove', { pointerId: 1, clientX: -10, clientY: 0, button: -1, pointerType: 'touch' });
  assert.equal(inputs.length, afterSecond, 'the configured deadzone is honoured');
  // 40 px crosses it and commits to a pure zoom at the baseline midpoint.
  element.emit('pointermove', { pointerId: 2, clientX: 130, clientY: 0, button: -1, pointerType: 'touch' });
  assert.deepEqual(inputs.at(-1), { kind: 'pinch', x: 50, y: 0, dx: 0, dy: 0, scale: 1.4, phase: 'begin' });
  binding.dispose();
});

test('pinch end cancels once and ignores the remaining contact until it lifts', () => {
  const { env, element } = mockEnvironment();
  const inputs = [];
  const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
  element.emit('pointerdown', { pointerId: 1, clientX: 0, clientY: 0, button: 0, pointerType: 'touch' });
  element.emit('pointerdown', { pointerId: 2, clientX: 100, clientY: 0, button: 0, pointerType: 'touch' });
  assert.deepEqual(inputs.map(input => input.kind), ['resize', 'pointer_down', 'pointer_cancel']);
  element.emit('pointermove', { pointerId: 2, clientX: 200, clientY: 0, button: -1, pointerType: 'touch' });
  element.emit('pointermove', { pointerId: 1, clientX: 20, clientY: 0, button: -1, pointerType: 'touch' });
  assert.equal(inputs.at(-1).kind, 'pinch');
  element.emit('pointerup', { pointerId: 1, clientX: 0, clientY: 0, button: 0, pointerType: 'touch' });
  assert.deepEqual(inputs.at(-1), { kind: 'pointer_cancel' });
  const afterEnd = inputs.length;
  // The remaining finger must not pan, move or select after the pinch ended.
  element.emit('pointermove', { pointerId: 2, clientX: 400, clientY: 0, button: -1, pointerType: 'touch' });
  element.emit('pointerup', { pointerId: 2, clientX: 400, clientY: 0, button: 0, pointerType: 'touch' });
  assert.equal(inputs.length, afterEnd);
  // Once every contact is released a fresh gesture starts cleanly.
  element.emit('pointerdown', { pointerId: 3, clientX: 5, clientY: 6, button: 0, pointerType: 'touch' });
  assert.equal(inputs.at(-1).kind, 'pointer_down');
  assert.equal(inputs.at(-1).device, 'touch');
  element.emit('pointerup', { pointerId: 3, clientX: 5, clientY: 6, button: 0, pointerType: 'touch' });
  assert.equal(inputs.at(-1).kind, 'pointer_up');
  binding.dispose();
});

test('a two-finger pinch is one begin/update/end run and pointercancel closes it once', () => {
  const { env, element } = mockEnvironment();
  const inputs = [];
  const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
  element.emit('pointerdown', { pointerId: 1, clientX: 100, clientY: 100, button: 0, pointerType: 'touch' });
  element.emit('pointerdown', { pointerId: 2, clientX: 200, clientY: 100, button: 0, pointerType: 'touch' });
  const afterSecond = inputs.length;
  // Parallel drag: both contacts move +20, midpoint (150,100) -> (170,100).
  element.emit('pointermove', { pointerId: 1, clientX: 120, clientY: 100, button: -1, pointerType: 'touch' });
  element.emit('pointermove', { pointerId: 2, clientX: 220, clientY: 100, button: -1, pointerType: 'touch' });
  element.emit('pointermove', { pointerId: 2, clientX: 230, clientY: 100, button: -1, pointerType: 'touch' });
  const pinches = inputs.slice(afterSecond).filter(input => input.kind === 'pinch');
  assert.deepEqual(pinches.map(input => input.phase), ['begin', 'update']);
  // A pointercancel (or lost capture) ends the gesture: one terminal end frame
  // (no camera movement) followed by the host's cancel, never a second end.
  element.emit('pointercancel', { pointerId: 1, clientX: 120, clientY: 100, button: 0, pointerType: 'touch' });
  const tail = inputs.slice(-2);
  assert.deepEqual(tail.map(input => input.kind), ['pinch', 'pointer_cancel']);
  assert.deepEqual(tail[0], { kind: 'pinch', x: 175, y: 100, dx: 0, dy: 0, scale: 1, phase: 'end' });
  const ends = () => inputs.filter(input => input.kind === 'pinch' && input.phase === 'end').length;
  assert.equal(ends(), 1);
  // A later blur has nothing left to close: the run is not ended twice.
  env.emit('blur');
  assert.equal(ends(), 1);
  binding.dispose();
  assert.equal(ends(), 1);
});

test('a zero pinch baseline distance commits to zoom with scale 1 instead of dividing by zero', () => {
  const { env, element } = mockEnvironment();
  const inputs = [];
  const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
  element.emit('pointerdown', { pointerId: 1, clientX: 10, clientY: 10, button: 0, pointerType: 'touch' });
  element.emit('pointerdown', { pointerId: 2, clientX: 10, clientY: 10, button: 0, pointerType: 'touch' });
  const afterSecond = inputs.length;
  // Only the second contact moves; the sample cap commits after three events.
  element.emit('pointermove', { pointerId: 2, clientX: 30, clientY: 10, button: -1, pointerType: 'touch' });
  element.emit('pointermove', { pointerId: 2, clientX: 50, clientY: 10, button: -1, pointerType: 'touch' });
  assert.equal(inputs.length, afterSecond, 'still undecided before the cap');
  element.emit('pointermove', { pointerId: 2, clientX: 70, clientY: 10, button: -1, pointerType: 'touch' });
  // A zero baseline has no ratio, so the commit reports the honest "no zoom".
  assert.deepEqual(inputs.at(-1), { kind: 'pinch', x: 10, y: 10, dx: 0, dy: 0, scale: 1, phase: 'begin' });
  // Later samples are incremental again and keep the baseline anchor.
  element.emit('pointermove', { pointerId: 2, clientX: 90, clientY: 10, button: -1, pointerType: 'touch' });
  assert.deepEqual(inputs.at(-1), { kind: 'pinch', x: 10, y: 10, dx: 0, dy: 0, scale: 80 / 60, phase: 'update' });
  binding.dispose();
});

test('the lane coalesces consecutive pinch samples by summing deltas and multiplying scale', async () => {
  const sent = [];
  let unblock;
  const lane = createInputLane(async input => {
    sent.push(input);
    if (sent.length === 1) await new Promise(resolve => { unblock = resolve; });
  }, assert.fail);
  lane.push({ kind: 'pointer_down' });
  lane.push({ kind: 'pinch', x: 1, y: 2, dx: 3, dy: 4, scale: 2 });
  lane.push({ kind: 'pinch', x: 5, y: 6, dx: 7, dy: 8, scale: 0.5 });
  unblock();
  await settle();
  assert.deepEqual(sent.map(input => input.kind), ['pointer_down', 'pinch']);
  assert.equal(sent[1].x, 5);
  assert.equal(sent[1].y, 6);
  assert.equal(sent[1].dx, 10);
  assert.equal(sent[1].dy, 12);
  assert.equal(sent[1].scale, 1);
});

test('the lane keeps pinch boundaries: a merged begin stays begin and end stays separate', async () => {
  const sent = [];
  let unblock;
  const lane = createInputLane(async input => {
    sent.push(input);
    if (sent.length === 1) await new Promise(resolve => { unblock = resolve; });
  }, assert.fail);
  lane.push({ kind: 'pointer_down' });
  lane.push({ kind: 'pinch', x: 1, y: 2, dx: 3, dy: 4, scale: 2, phase: 'begin' });
  lane.push({ kind: 'pinch', x: 5, y: 6, dx: 7, dy: 8, scale: 0.5, phase: 'update' });
  lane.push({ kind: 'pinch', x: 9, y: 10, dx: 0, dy: 0, scale: 1, phase: 'end' });
  unblock();
  await settle();
  assert.deepEqual(sent.map(input => input.kind), ['pointer_down', 'pinch', 'pinch']);
  assert.equal(sent[1].phase, 'begin', 'the merged sample still opens the run');
  assert.equal(sent[1].x, 5);
  assert.equal(sent[1].dx, 10);
  assert.equal(sent[1].scale, 1);
  assert.equal(sent[2].phase, 'end', 'the terminal frame is never merged away');
  assert.equal(sent[2].scale, 1);
});

test('mouse and pen keep their single-contact semantics; a second mouse contact is ignored', () => {
  const { env, element } = mockEnvironment();
  const inputs = [];
  const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
  element.emit('pointerdown', { pointerId: 1, clientX: 1, clientY: 2, button: 0, pointerType: 'mouse', shiftKey: true });
  assert.deepEqual(inputs.at(-1), { kind: 'pointer_down', x: 1, y: 2, button: 0, shift: true, control: false, device: 'mouse' });
  element.emit('pointermove', { pointerId: 1, clientX: 2, clientY: 2, button: -1, pointerType: 'mouse' });
  env.tick();
  assert.deepEqual(inputs.at(-1), { kind: 'pointer_move', x: 2, y: 2, device: 'mouse' });
  // A second mouse press is still ignored (never a pinch, never a cancel).
  element.emit('pointerdown', { pointerId: 2, clientX: 9, clientY: 9, button: 0, pointerType: 'mouse' });
  assert.equal(inputs.at(-1).kind, 'pointer_move');
  assert.equal(inputs.filter(input => input.kind === 'pointer_cancel').length, 0);
  element.emit('pointerup', { pointerId: 1, clientX: 2, clientY: 2, button: 0, pointerType: 'mouse' });
  assert.deepEqual(inputs.at(-1), { kind: 'pointer_up', x: 2, y: 2, button: 0, shift: false, control: false, device: 'mouse' });
  // Pen is a mouse with its own device tag: middle press stays middle.
  element.emit('pointerdown', { pointerId: 3, clientX: 3, clientY: 3, button: 1, pointerType: 'pen' });
  assert.deepEqual(inputs.at(-1), { kind: 'pointer_down', x: 3, y: 3, button: 1, shift: false, control: false, device: 'pen' });
  element.emit('pointerup', { pointerId: 3, clientX: 3, clientY: 3, button: 1, pointerType: 'pen' });
  assert.deepEqual(inputs.at(-1), { kind: 'pointer_up', x: 3, y: 3, button: 1, shift: false, control: false, device: 'pen' });
  binding.dispose();
});

test('a mouse plus touch prefers the touch contact and pinches', () => {
  const { env, element } = mockEnvironment();
  const inputs = [];
  const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
  element.emit('pointerdown', { pointerId: 1, clientX: 0, clientY: 0, button: 0, pointerType: 'mouse' });
  element.emit('pointerdown', { pointerId: 2, clientX: 100, clientY: 0, button: 0, pointerType: 'touch' });
  assert.deepEqual(inputs.map(input => input.kind), ['resize', 'pointer_down', 'pointer_cancel']);
  // Baseline midpoint (50,0), distance 100; the touch finger drives the pinch.
  // The mouse never moves, so the sample cap commits the gesture.
  const afterSecond = inputs.length;
  element.emit('pointermove', { pointerId: 2, clientX: 200, clientY: 0, button: -1, pointerType: 'touch' });
  element.emit('pointermove', { pointerId: 2, clientX: 220, clientY: 0, button: -1, pointerType: 'touch' });
  assert.equal(inputs.length, afterSecond, 'still undecided before the cap');
  element.emit('pointermove', { pointerId: 2, clientX: 240, clientY: 0, button: -1, pointerType: 'touch' });
  assert.deepEqual(inputs.at(-1), { kind: 'pinch', x: 50, y: 0, dx: 0, dy: 0, scale: 2.4, phase: 'begin' });
  // Lifting the finger ends the pinch; the leftover mouse press is not a tap.
  element.emit('pointerup', { pointerId: 2, clientX: 200, clientY: 0, button: 0, pointerType: 'touch' });
  assert.deepEqual(inputs.at(-1), { kind: 'pointer_cancel' });
  const afterEnd = inputs.length;
  element.emit('pointerup', { pointerId: 1, clientX: 0, clientY: 0, button: 0, pointerType: 'mouse' });
  assert.equal(inputs.length, afterEnd);
  binding.dispose();
});

test('wheel still reaches the lane when no gesture is active', () => {
  const { env, element } = mockEnvironment();
  const inputs = [];
  const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
  let prevented = false;
  element.emit('wheel', {
    clientX: 4, clientY: 5, deltaX: 0, deltaY: 3, deltaMode: 0,
    preventDefault() { prevented = true; },
  });
  assert.equal(prevented, true);
  assert.deepEqual(inputs.at(-1), { kind: 'wheel', x: 4, y: 5, dx: 0, dy: 3 });
  binding.dispose();
});

test('a ctrl+wheel pinch is one pinch record, never a wheel, and the page default is blocked', () => {
  const { env, element } = mockEnvironment();
  const inputs = [];
  const binding = bindProbeInput(element, { canStart: () => true, push: input => { inputs.push(input); return true; } }, env);
  let prevented = 0;
  // WebView2/Chromium synthesize `ctrl`+wheel for a trackpad pinch; a negative
  // deltaY is the pinch-out (zoom-in) direction.
  element.emit('wheel', {
    clientX: 4, clientY: 5, deltaX: 0, deltaY: -100, deltaMode: 0, ctrlKey: true,
    preventDefault() { prevented++; },
  });
  assert.equal(prevented, 1);
  const pinches = inputs.filter(input => input.kind === 'pinch');
  assert.equal(pinches.length, 1);
  assert.equal(inputs.filter(input => input.kind === 'wheel').length, 0);
  assert.ok(pinches[0].scale > 1);
  assert.deepEqual(pinches[0], { kind: 'pinch', x: 4, y: 5, dx: 0, dy: 0, scale: wheelPinchScale(-100), phase: 'begin' });
  // A plain wheel is untouched by that branch: same record shape and deltas as
  // before, including the line-mode normalization.
  element.emit('wheel', {
    clientX: 6, clientY: 7, deltaX: 1, deltaY: 3, deltaMode: 1, ctrlKey: false,
    preventDefault() {},
  });
  assert.deepEqual(inputs.at(-1), { kind: 'wheel', x: 6, y: 7, dx: 16, dy: 48 });
  binding.dispose();
});
