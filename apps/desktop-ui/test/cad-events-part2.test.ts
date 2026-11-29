// Contracts for the typed push event source that replaced `cad_status` polling.
//
// Same conventions as the other suites: `.ts` by filename only, plain JavaScript
// bodies, behaviour imported directly from `src/`, structure read as source text.
// Every timer here is a **fake clock**: the source must never need a real one in
// steady state, and a recovery retry is driven by hand.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import {
  CAD_EVENT_BACKOFF_CAP_MS,
  cadEventBackoff,
  cadEventPumpsFrames,
  createTauriEventSource,
  createWasmEventSource,
  parseCadEventFrame,
} from '../src/cad/cad-events.ts';

const settle = () => new Promise(resolve => setImmediate(resolve));

/** A complete, valid `cad_status` payload (the fields `parseCadStatus` enforces). */
function status(overrides = {}) {
  return {
    documentLabel: null, entityCount: null, loading: false, importProgress: null,
    error: null, canNew: true, canOpen: true, canSave: false, canPlot: false, canFit: false,
    backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
    cursorWorld: null, gridEnabled: true, snapGridEnabled: false, snapSpacing: 10,
    orthoEnabled: false, iblEnabled: false,
    selection: { count: 0, empty: true, rows: [], mixedKeys: [], text: null, text_multiline: false },
    hostProfile: { surfaceMode: 'native-below', documentOwner: 'native', palettesAvailable: true, standardViews: null },
    ...overrides,
  };
}

/** A deterministic clock: nothing runs unless the test says so. */
function fakeClock() {
  let next = 0;
  const timers = new Map();
  return {
    setTimeout(callback, delay) {
      next += 1;
      timers.set(next, { callback, delay });
      return next;
    },
    clearTimeout(handle) {
      timers.delete(handle);
    },
    runNext() {
      const entry = timers.entries().next().value;
      if (!entry) throw new Error('no timer scheduled');
      timers.delete(entry[0]);
      entry[1].callback();
      return entry[1].delay;
    },
    get delays() {
      return [...timers.values()].map(timer => timer.delay);
    },
    get size() {
      return timers.size;
    },
  };
}

/** The `listen` seam: records handlers, exposes `emit`, and unlistens by count. */
function fakeListener() {
  const handlers = new Set();
  const calls = { listen: 0, unlisten: 0 };
  const listenJson = handler => {
    calls.listen += 1;
    handlers.add(handler);
    return Promise.resolve(() => {
      calls.unlisten += 1;
      handlers.delete(handler);
    });
  };
  return {
    calls,
    listenJson,
    emit(frame) {
      const json = typeof frame === 'string' ? frame : JSON.stringify(frame);
      for (const handler of [...handlers]) handler(json);
    },
  };
}

/** An `invoke` that answers `cad_status` with the given payload and counts calls. */
function fakeInvoke(answer = status()) {
  const calls = [];
  const invoke = async (command) => {
    calls.push(command);
    if (command === 'cad_status') return answer;
    throw new Error(`unexpected invoke ${command}`);
  };
  return { calls, invoke };
}



test('the wasm transport lifts canOpen on the initial frame, every pushed frame and the recovery read', async () => {
  const clock = fakeClock();
  const frames = [];
  let callback = null;
  let unsubscribe = 0;
  // The session's honest answer: it has no DOM, no picker and no file bytes.
  const session = (overrides = {}) => status({ canOpen: false, canNew: false, canSave: false, ...overrides });
  const module = {
    cad_subscribe(handler) {
      callback = handler;
      return JSON.stringify({ revision: 2, type: 'status-changed', status: session() });
    },
    cad_unsubscribe() { unsubscribe += 1; },
    shell_status() { return JSON.stringify(session({ frameCount: 11 })); },
  };
  const source = createWasmEventSource(module, { clock });
  const subscription = source.subscribe(frame => frames.push(frame), () => {});
  await settle();

  // The initial frame the session hands back through `cad_subscribe`.
  assert.equal(frames.length, 1);
  assert.equal(frames[0].type, 'status-changed');
  assert.equal(frames[0].revision, 2);
  assert.equal(frames[0].status.canOpen, true, 'the page owns the DOM file picker');
  assert.equal(frames[0].status.canSave, false, 'canSave stays the session\'s answer');
  assert.equal(frames[0].status.canNew, false, 'canNew stays the session\'s answer');
  assert.equal(frames[0].status.canPlot, false);
  assert.equal(frames[0].status.canFit, false);

  // A live pushed frame is a fresh session status; it must not reset the lift.
  callback(JSON.stringify({ revision: 3, type: 'status-changed', status: session({ frameCount: 5 }) }));
  assert.equal(frames.at(-1).status.frameCount, 5);
  assert.equal(frames.at(-1).status.canOpen, true, 'a pushed frame keeps the transport capability');
  assert.equal(frames.at(-1).status.canSave, false);
  assert.equal(frames.at(-1).status.canNew, false);

  // The `shell_status` recovery/refresh read goes through the same overlay.
  await subscription.requestStatus();
  assert.equal(frames.at(-1).type, 'status-changed');
  assert.equal(frames.at(-1).status.frameCount, 11);
  assert.equal(frames.at(-1).status.canOpen, true, 'the recovery read carries the overlay too');
  assert.equal(frames.at(-1).status.canSave, false);
  assert.equal(frames.at(-1).status.canNew, false);

  subscription.close();
  assert.equal(unsubscribe, 1);
});

test('the native transport relays canOpen exactly as the host reports it', async () => {
  const clock = fakeClock();
  const listener = fakeListener();
  const inv = fakeInvoke(status({ canOpen: false, canNew: false, canSave: false }));
  const source = createTauriEventSource(inv.invoke, listener.listenJson, { clock });
  const frames = [];
  source.subscribe(frame => frames.push(frame), () => {});
  await settle();

  // A native host owns its own open capability: nothing is lifted on this route.
  assert.equal(frames.length, 1);
  assert.equal(frames[0].status.canOpen, false);
  assert.equal(frames[0].status.canSave, false);

  // A pushed native frame is relayed verbatim as well.
  listener.emit(JSON.stringify({ revision: 1, type: 'status-changed', status: status({ canOpen: false, canSave: true }) }));
  assert.equal(frames.at(-1).status.canOpen, false);
  assert.equal(frames.at(-1).status.canSave, true);

  assert.equal(clock.size, 0, 'a healthy native transport schedules no timer');
});

test('a wasm module without cad_subscribe fails loudly instead of faking events', async () => {
  const clock = fakeClock();
  const source = createWasmEventSource({ shell_status() { return JSON.stringify(status()); } }, { clock });
  const errors = [];
  source.subscribe(() => {}, error => errors.push(error));
  await settle();
  assert.equal(errors.length, 1);
  assert.match(errors[0], /cad_subscribe/);
  assert.deepEqual(clock.delays, [1000]);
});

test('the carrier flip closes the native subscription and re-subscribes through the wasm adapter', async () => {
  // React hooks cannot be driven from Node, so this half is a source contract:
  // the effect observes the carrier from the status frame, then reconnects
  // through the one routing seam (`host/invoke.ts`).
  const hook = await readFile(new URL('../src/cad/use-cad-events.ts', import.meta.url), 'utf8');
  const seam = await readFile(new URL('../src/host/invoke.ts', import.meta.url), 'utf8');

  assert.match(hook, /observeCarrier\(reportedSurfaceMode\(\{ status: frame\.status \}\)\)/);
  const observed = hook.indexOf('observeCarrier(reportedSurfaceMode');
  const connected = hook.indexOf('connect();', observed);
  assert.ok(connected > observed, 'the route is re-read after the carrier observation');
  assert.ok(hook.includes('subscription?.close();'), 'a route change closes the old transport');
  assert.ok(hook.includes('cadEventSource(route).subscribe(onEvent, onError)'), 'the new transport is the seam\'s choice');
  assert.ok(hook.includes('if (route === transport && subscription !== null) return;'), 'an unchanged route never churns');

  // The seam maps a non-Tauri route to the wasm adapter, and a Tauri route to
  // the event listener - the same table, not a second one.
  assert.match(seam, /return invokeRoute\(RUNTIME, 'cad_status', isTauri\(\), carrierNow\(\)\);/);
  assert.match(seam, /route === 'tauri'[\s\S]*createTauriEventSource\(invoke, listenCadEvents\)[\s\S]*createWasmEventSource\(\(\) => loadWebShellModule\(\)\)/);
});

test('cursor-changed drives only the leaf stores, never the shell, carrier or pump', async () => {
  const hook = await readFile(new URL('../src/cad/use-cad-events.ts', import.meta.url), 'utf8');
  assert.equal(cadEventPumpsFrames('cursor-changed'), false);

  const marker = "if (frame.type === 'cursor-changed')";
  const start = hook.indexOf(marker);
  assert.ok(start > 0, 'the hook handles cursor-changed');
  const end = hook.indexOf("if (frame.type === 'vendor-pending')", start);
  assert.ok(end > start, 'the branch precedes the vendor handler');
  const branch = hook.slice(start, end);
  assert.match(branch, /publishVolatile\(frame\.cursorWorld, undefined, frame\.frameCount, !document\.hidden, frame\.view\)/);
  assert.ok(branch.includes('return;'), 'the branch returns before the pump check');
  for (const forbidden of ['setStatus(', 'observeCarrier', 'connect(', 'pump(']) {
    assert.ok(!branch.includes(forbidden), `cursor-changed must not call ${forbidden}`);
  }
  assert.ok(
    start < hook.indexOf('cadEventPumpsFrames(frame.type)'),
    'cursor-changed is handled before the pump check',
  );
  // `status-changed` keeps its semantic gate, and the volatile helper resets the
  // same 5 s stale timer used by the status path.
  assert.ok(hook.includes('sameStatusIgnoringVolatile(lastApplied, next)'));
  const helperStart = hook.indexOf('const publishVolatile');
  const helperEnd = hook.indexOf('const setStatus', helperStart);
  assert.ok(helperStart > 0 && helperEnd > helperStart, 'one shared volatile publisher');
  const helper = hook.slice(helperStart, helperEnd);
  assert.ok(helper.includes('live.current.setCursor(cursorWorld, units)'));
  assert.ok(helper.includes('sampler.sample(frameCount, performance.now(), active)'));
  assert.ok(helper.includes('staleTimer = setTimeout(resetFps, 5000)'));
  assert.ok(helper.includes('if (active)'), 'the timer is armed only while visible/healthy');
  // A truly static window therefore lets `resetFps` clear the reading after 5 s.
  const resetStart = hook.indexOf('const resetFps');
  const resetEnd = hook.indexOf('document.addEventListener', resetStart);
  const reset = hook.slice(resetStart, resetEnd);
  assert.ok(reset.includes('sampler.reset()'));
  assert.ok(reset.includes('live.current.setFps(null)'));
  assert.ok(hook.includes('document.addEventListener(\'visibilitychange\', resetFps)'));
});
