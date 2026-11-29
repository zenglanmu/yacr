// Contracts for the `dom-canvas` transport (ADR 0024 D1-D3).
//
// Scope, stated honestly: everything here is a **pure function** test, a test
// against a hand-written element stub, or a **source-structure** assertion. There
// is no DOM mount, no browser run, no wasm module and no pixel evidence in this
// file; the mode is a data flag and the transport is a logic seam. What is pinned:
// the size/DPR the session is configured with, the degenerate-input guards, the
// one-shot failure routing, and the structural invariants that keep `native-below`
// and `<canvas>` untouched — plus the fact that the camera is **not** here at all
// any more (pan/zoom are the shared input lane's, `test/input.test.ts` and
// `test/frame-loop.test.ts` cover the rest).
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  CANVAS_BOOTSTRAP_FILE,
  CANVAS_EXPORTS,
  CANVAS_GLOBAL,
  CANVAS_STEP_CALL,
  CANVAS_STEP_MODULE,
  CANVAS_STEP_UNCLASSIFIED,
  CANVAS_STEP_UNREADABLE,
  CANVAS_WASM_FILE,
  canvasBaseDir,
  canvasCssSize,
  canvasModuleUrl,
  canvasScriptUrl,
  canvasWasmUrl,
  createCanvasTransport,
  loadCanvasModule,
  parseCanvasStatus,
  statusFailure,
  watchCanvasRect,
} from '../src/cad/canvas-host.ts';
import { readFile } from 'node:fs/promises';
import { readAppSource, readModule } from './helpers.ts';

/** The repo-root build entry point (source, not generated output). */
const BUILD_SCRIPT = new URL('../../../scripts/build-canvas-wasm.sh', import.meta.url);

const OK_STATUS = JSON.stringify({
  ok: true,
  backend: 'gl',
  format: 'Rgba8UnormSrgb',
  batches: 1,
  draws: 4,
  presented: 1,
  physical: [320, 200],
});

const WEBGL2_FAILURE = JSON.stringify({
  ok: false,
  step: 'webgl2',
  error: 'no webgl2 context',
  marker: 'yacr: unsupported-runtime: webgl2',
});

/** An element stub: records its own listeners, nothing else exists to record. */
function stubElement(box = { left: 40, top: 10, width: 320, height: 200 }) {
  const listeners = new Map();
  const captured = new Set();
  return {
    listeners,
    captured,
    getBoundingClientRect: () => ({ ...box }),
    addEventListener(type, handler) { listeners.set(type, handler); },
    removeEventListener(type, handler) { if (listeners.get(type) === handler) listeners.delete(type); },
    setPointerCapture(id) { captured.add(id); },
    hasPointerCapture(id) { return captured.has(id); },
    releasePointerCapture(id) { captured.delete(id); },
    dispatch(type, event) {
      const handler = listeners.get(type);
      assert.equal(typeof handler, 'function', `no ${type} listener`);
      handler(event);
    },
  };
}

/** A wasm-session stub whose every export records its arguments. */
function stubModule({
  start = async () => OK_STATUS,
  startEmpty = null,
  resize = () => OK_STATUS,
  frame = () => '{"ok":true,"presented":false}',
} = {}) {
  const calls = [];
  const module = {
    calls,
    start: (...args) => { calls.push(['start', ...args]); return start(); },
    resize: (...args) => { calls.push(['resize', ...args]); return resize(); },
    frame: (...args) => { calls.push(['frame', ...args]); return frame(); },
  };
  if (startEmpty) {
    module.start_empty = (...args) => { calls.push(['start_empty', ...args]); return startEmpty(); };
  }
  return module;
}

// --- no camera here --------------------------------------------------------

test('the transport module owns no camera: pan/zoom are the input lane\'s', async () => {
  const transport = await readModule('cad/canvas-host.ts');
  // The one camera owner on this carrier is the session itself, reached through
  // the shared `probe_input` lane. A second "zoom the camera from the transport"
  // path could only disagree with it, so it is gone: no wheel arithmetic, no drag
  // delta, no navigation binding, and no export that moves the camera.
  for (const name of ['bindCanvasNavigation', 'wheelZoomFactor', 'wheelZoomNotches', 'panDelta', 'ZOOM_STEP']) {
    assert.ok(!transport.includes(name), `${name} must not be in the transport module`);
  }
  assert.ok(!/\bpan\s*\(/.test(transport), 'no pan export');
  assert.ok(!/\bzoom_at\b/.test(transport), 'no zoom_at call');
  // The exports it does drive: one start, one resize per real size change, and the
  // frame step the pump calls.
  assert.deepEqual([...CANVAS_EXPORTS], ['start', 'resize', 'frame']);
});

// --- rect -> session size --------------------------------------------------

test('a rect becomes the CSS size and DPR the session is configured with', () => {
  assert.deepEqual(canvasCssSize({ width: 320, height: 200, dpr: 2 }), { width: 320, height: 200, dpr: 2 });
  assert.deepEqual(canvasCssSize({ width: 800.5, height: 600.25, dpr: 1.5 }), { width: 800.5, height: 600.25, dpr: 1.5 });
});

test('a degenerate rect is either clamped honestly or refused, never invented', () => {
  // A present but zero-sized element is 1 px, not 0: a surface cannot be zero.
  assert.deepEqual(canvasCssSize({ width: 0, height: 0, dpr: 1 }), { width: 1, height: 1, dpr: 1 });
  assert.deepEqual(canvasCssSize({ width: -5, height: 10, dpr: 1 }), { width: 1, height: 10, dpr: 1 });
  // An absent/non-finite/non-positive DPR falls back to 1 (the reference shell's rule).
  assert.deepEqual(canvasCssSize({ width: 10, height: 10 }), { width: 10, height: 10, dpr: 1 });
  assert.deepEqual(canvasCssSize({ width: 10, height: 10, dpr: 0 }), { width: 10, height: 10, dpr: 1 });
  assert.deepEqual(canvasCssSize({ width: 10, height: 10, dpr: NaN }), { width: 10, height: 10, dpr: 1 });
  // No rect, or an unusable axis: no size at all (and therefore no call).
  assert.equal(canvasCssSize(null), null);
  assert.equal(canvasCssSize(undefined), null);
  assert.equal(canvasCssSize({ width: NaN, height: 10, dpr: 1 }), null);
  assert.equal(canvasCssSize({ width: 10, height: undefined, dpr: 1 }), null);
});

// --- status routing --------------------------------------------------------

test('status parsing keeps only objects and reports unreadable text', () => {
  assert.deepEqual(parseCanvasStatus(OK_STATUS).physical, [320, 200]);
  assert.equal(parseCanvasStatus('not json'), null);
  assert.equal(parseCanvasStatus('[1,2]'), null);
  assert.equal(parseCanvasStatus('null'), null);
  assert.equal(parseCanvasStatus(undefined), null);
});

test('a webgl2 refusal carries its step, detail and stable marker', () => {
  const failure = statusFailure(parseCanvasStatus(WEBGL2_FAILURE), WEBGL2_FAILURE);
  assert.equal(failure.step, 'webgl2');
  assert.equal(failure.marker, 'yacr: unsupported-runtime: webgl2');
  assert.equal(failure.detail, 'no webgl2 context');
  // A success is not a failure.
  assert.equal(statusFailure(parseCanvasStatus(OK_STATUS), OK_STATUS), null);
});

test('a failure status without a step or error is not silently a success', () => {
  const failure = statusFailure(parseCanvasStatus('{"ok":false}'), '{"ok":false}');
  assert.equal(failure.step, CANVAS_STEP_UNCLASSIFIED);
  assert.equal(failure.marker, null);
  assert.equal(failure.detail, '{"ok":false}');
  // Unreadable JSON is its own step, with the raw text as the detail.
  const unreadable = statusFailure(null, '<html>');
  assert.equal(unreadable.step, CANVAS_STEP_UNREADABLE);
  assert.equal(unreadable.detail, '<html>');
});

// --- module URL ------------------------------------------------------------

test('the loader targets the public bootstrap module and one shared wasm binary', () => {
  assert.equal(CANVAS_BOOTSTRAP_FILE, 'bootstrap.js');
  assert.equal(CANVAS_WASM_FILE, 'app_web_bg.wasm');
  assert.equal(CANVAS_GLOBAL, '__YACR_CANVAS_MODULE__');
  // The injected artifact is the bootstrap module, which itself imports app_web.js.
  assert.equal(canvasScriptUrl(), '/canvas/bootstrap.js');
  assert.equal(canvasWasmUrl(), '/canvas/app_web_bg.wasm');
  assert.equal(canvasModuleUrl(), '/canvas/bootstrap.js');
  // Directory, bare directory and file URL all resolve to the same pair.
  for (const base of ['/canvas/', '/canvas', '/canvas/bootstrap.js']) {
    assert.equal(canvasScriptUrl(base), '/canvas/bootstrap.js', base);
    assert.equal(canvasWasmUrl(base), '/canvas/app_web_bg.wasm', base);
  }
  assert.equal(canvasBaseDir('/canvas'), '/canvas/');
  assert.equal(canvasBaseDir('https://host.test/artifacts/'), 'https://host.test/artifacts/');
  assert.equal(canvasScriptUrl('https://host.test/artifacts'), 'https://host.test/artifacts/bootstrap.js');
  // A non-string is not a base: the default is used rather than a broken specifier.
  assert.equal(canvasScriptUrl(''), '/canvas/bootstrap.js');
  assert.equal(canvasScriptUrl(null), '/canvas/bootstrap.js');
});

// --- transport -------------------------------------------------------------

test('the transport starts once and resizes only on a real size change', async () => {
  const module = stubModule();
  const statuses = [];
  const transport = createCanvasTransport({
    module,
    element: { id: 'native-input' },
    rect: { x: 0, y: 0, width: 320, height: 200, dpr: 2 },
    onStatus: next => statuses.push(next),
  });
  await transport.whenIdle();
  assert.deepEqual(module.calls, [['start', 'cad-canvas', 320, 200, 2]]);
  assert.equal(statuses.length, 1);
  assert.equal(statuses[0].ok, true);

  // A move within the same viewport is not a resize.
  assert.equal(transport.update({ x: 12, y: 8, width: 320, height: 200, dpr: 2 }), false);
  // A new size is.
  assert.equal(transport.update({ x: 0, y: 0, width: 640, height: 480, dpr: 2 }), true);
  assert.equal(transport.update({ x: 0, y: 0, width: 640, height: 480, dpr: 1 }), true);
  await transport.whenIdle();
  assert.deepEqual(module.calls.slice(1), [
    ['resize', 640, 480, 2],
    ['resize', 640, 480, 1],
  ]);
});

test('the production page prefers start_empty and never auto-opens the fixture', async () => {
  const module = stubModule({ startEmpty: async () => OK_STATUS });
  const transport = createCanvasTransport({
    module,
    rect: { x: 0, y: 0, width: 320, height: 200, dpr: 2 },
  });
  await transport.whenIdle();
  // The current bundle has `start_empty`: the React carrier asks for the start
  // page, not the standalone harness's compiled-in DWG.

  assert.deepEqual(module.calls, [['start_empty', 'cad-canvas', 320, 200, 2]]);
});

test('an older module without start_empty keeps its historic start', async () => {
  const module = stubModule();
  const transport = createCanvasTransport({
    module,
    rect: { x: 0, y: 0, width: 320, height: 200, dpr: 2 },
  });
  await transport.whenIdle();
  assert.deepEqual(module.calls, [['start', 'cad-canvas', 320, 200, 2]]);
});

test('a degenerate rect makes no call at all', async () => {
  const module = stubModule();
  const failures = [];
  const transport = createCanvasTransport({
    module,
    rect: { width: NaN, height: 10, dpr: 1 },
    onFailure: failure => failures.push(failure),
  });
  assert.equal(transport.update({}), false);
  await transport.whenIdle();
  assert.deepEqual(module.calls, []);
  // "No size" is a caller-side fact, not a session failure.
  assert.deepEqual(failures, []);
  assert.equal(transport.failed, false);
});

test('the transport exposes no camera surface at all', async () => {
  const module = stubModule();
  const transport = createCanvasTransport({ module, rect: { width: 320, height: 200, dpr: 1 } });
  // `native-below` keeps its pan/zoom; on the page carrier the camera belongs to
  // the session and is driven through `probe_input`, so a `pan`/`zoom` here would
  // be a second owner. The type is the contract: nothing to call.
  assert.equal('pan' in transport, false);
  assert.equal('zoom' in transport, false);
  await transport.whenIdle();
  assert.deepEqual(module.calls, [['start', 'cad-canvas', 320, 200, 1]]);
});

test('a webgl2 start failure is reported once, with the marker, and latches the transport', async () => {
  const module = stubModule({ start: async () => WEBGL2_FAILURE });
  const failures = [];
  const statuses = [];
  const transport = createCanvasTransport({
    module,
    rect: { width: 320, height: 200, dpr: 1 },
    onFailure: failure => failures.push(failure),
    onStatus: next => statuses.push(next),
  });
  await transport.whenIdle();
  assert.deepEqual(failures, [{
    step: 'webgl2',
    detail: 'no webgl2 context',
    marker: 'yacr: unsupported-runtime: webgl2',
  }]);
  // No success is ever reported for a refusal.
  assert.deepEqual(statuses, []);
  assert.equal(transport.failed, true);

  // No retry and no further calls.
  assert.equal(transport.update({ width: 400, height: 300, dpr: 1 }), false);
  await transport.whenIdle();
  await new Promise(resolve => setTimeout(resolve, 5));
  assert.equal(module.calls.length, 1);
  assert.equal(failures.length, 1);
});

test('an export that throws or an unreadable status is reported, not swallowed', async () => {
  const throwing = stubModule({ start: async () => { throw 'canvas not initialized'; } });
  const thrown = [];
  const throwingTransport = createCanvasTransport({
    module: throwing,
    rect: { width: 10, height: 10, dpr: 1 },
    onFailure: failure => thrown.push(failure),
  });
  await throwingTransport.whenIdle();
  assert.equal(thrown.length, 1);
  assert.equal(thrown[0].step, CANVAS_STEP_CALL);
  assert.equal(thrown[0].detail, 'canvas not initialized');

  const unreadable = stubModule({ start: async () => '<html>not a status</html>' });
  const unreadableFailures = [];
  const unreadableTransport = createCanvasTransport({
    module: unreadable,
    rect: { width: 10, height: 10, dpr: 1 },
    onFailure: failure => unreadableFailures.push(failure),
  });
  await unreadableTransport.whenIdle();
  assert.equal(unreadableFailures.length, 1);
  assert.equal(unreadableFailures[0].step, CANVAS_STEP_UNREADABLE);
  assert.equal(unreadableFailures[0].detail, '<html>not a status</html>');
});

test('a module without the export contract is refused up front', () => {
  assert.throws(() => createCanvasTransport({ module: null, rect: { width: 1, height: 1, dpr: 1 } }), TypeError);
  assert.throws(() => createCanvasTransport({ module: {}, rect: { width: 1, height: 1, dpr: 1 } }), TypeError);
  // `frame` is part of the contract too: a session whose frame step is missing can
  // never repaint, so it is refused at load time (see `CANVAS_EXPORTS`).
  assert.ok(CANVAS_EXPORTS.includes('frame'));
});
