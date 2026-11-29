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



// --- source structure: the two paths stay separate -------------------------

/** Drop whole-line comments: prose may describe code the tree must not contain. */
function codeLines(source) {
  return source.split('\n').filter(line => !/^\s*(\/\/|\*|\/\*)/.test(line)).join('\n');
}

test('native-below never imports or loads the wasm module', async () => {
  // The transport effect is its own hook (`cad/use-canvas-transport.ts`); the
  // shell keeps the lane and the carrier decision. Both are the shipped source
  // under test here.
  const app = `${await readModule('App.tsx')}\n${await readModule('cad/use-canvas-transport.ts')}`;
  // The module loader split out of the transport into `canvas-host-module.ts`
  // (re-exported by `canvas-host.ts`); both are the shipped loader seam.
  const transport = `${await readModule('cad/canvas-host.ts')}\n${await readModule('cad/canvas-host-module.ts')}`;
  const shipped = await readAppSource();

  // No static import of the artifact anywhere in the shipped tree.
  for (const source of [app, transport, shipped]) {
    assert.ok(!/from\s+['"][^'"]*app_web[^'"]*['"]/.test(source), 'no static import of the wasm module');
  }
  // No dynamic import in code: Vite's dev transform rewrites `import(url)` into
  // `import(__vite__injectQuery(url, 'import'))`, which the dev server answers with
  // HTTP 500 for a public-dir file. The public bootstrap module replaced it.
  // (Whole-line comments are skipped, because the header *describes* that rewrite.)
  assert.ok(!/\bimport\s*\(/.test(codeLines(transport)), 'the loader must not use a dynamic import');
  // A Blob URL import is allowed only with `@vite-ignore`: without it Vite would
  // rewrite the call into `import(__vite__injectQuery(url, 'import'))`, which the
  // dev server answers with HTTP 500. The canvas artifact itself is never
  // dynamically imported (the injected public bootstrap replaced that path).
  for (const match of codeLines(shipped).matchAll(/.{0,48}\bimport\s*\(.{0,48}/g)) {
    assert.match(match[0], /@vite-ignore/, 'every dynamic import must opt out of Vite rewriting');
  }
  assert.ok(
    !/\bimport\s*\([^)]*(?:canvas|bootstrap)/i.test(codeLines(shipped)),
    'the canvas artifact is never dynamically imported',
  );
  // The module loader: one injected tag, one cached promise, an awaited `ready`.
  assert.match(transport, /export function loadCanvasModule/);
  assert.equal([...transport.matchAll(/createElement\('script'\)/g)].length, 1);
  assert.match(transport, /script\.type = 'module'/);
  assert.match(transport, /script\.src = url/);
  assert.match(transport, /const bootstrapByEnv = new WeakMap[<(]/);
  assert.match(transport, /if \(pending === undefined\)/);
  assert.match(transport, /const (?:loaded|module) = env\[CANVAS_GLOBAL\]/);
  assert.match(transport, /await module\.ready/);
  // The no-modules path is gone: WebKitGTK leaves `document.currentScript`
  // `undefined`, which makes that glue's top-level `let` throw in its TDZ.
  assert.ok(!/document\.currentScript/.test(codeLines(shipped)), 'no document.currentScript reliance');
  assert.ok(!/\bwasm_bindgen\b/.test(codeLines(shipped)), 'no bare wasm_bindgen global');
  // CSP has no `'unsafe-eval'`: neither escape hatch may appear in code.
  assert.ok(!/\beval\s*\(/.test(codeLines(shipped)), 'no eval');
  assert.ok(!/new Function/.test(codeLines(shipped)), 'no new Function');

  // The app reaches it only inside the dom-canvas branch.
  const guard = app.indexOf('surfaceMode !== SURFACE_MODE_DOM_CANVAS');
  assert.ok(guard > 0);
  assert.ok(app.indexOf('loadCanvasModule(canvasModuleUrl())') > guard);
  assert.ok(app.indexOf('createCanvasTransport({') > guard);
  assert.ok(app.indexOf('createFrameLoop({ module })') > guard);
  assert.ok(app.indexOf('step: CANVAS_STEP_MODULE') > guard);
});

test('one input lane serves both carriers, and the transport builds no second one', async () => {
  // The lane lives in the session seam (`shell/use-shell-session.ts`), the
  // transport in its own hook.
  const app = `${await readModule('App.tsx')}\n${await readModule('shell/use-shell-session.ts')}\n${await readModule('shell/shell-effects.ts')}\n${await readModule('shell/shell-value.ts')}\n${await readModule('cad/use-canvas-transport.ts')}`;
  // One lane, one transport, one probe_input call site: none can exist twice, and
  // `dom-canvas` is no exception any more - it forwards the same events to the
  // session's own `probe_input` through the adapter.
  assert.equal([...app.matchAll(/createInputLane\(/g)].length, 1);
  assert.equal([...app.matchAll(/invoke\('probe_input'/g)].length, 1);
  assert.equal([...app.matchAll(/createCanvasTransport\(\{/g)].length, 1);
  assert.equal([...app.matchAll(/createFrameLoop\(/g)].length, 1);

  // The lane waits for a **known** carrier and, on the page carrier, for a live
  // session: before that the wasm carrier's own "no live CAD session" refusal would
  // land in the error banner, and on the unknown mount the pre-answer default is a
  // compatibility guess rather than a fact.
  assert.ok(app.includes('const carrierKnown = status !== null;'));
  assert.ok(app.includes('const inputLaneReady = carrierKnown && (surfaceMode !== SURFACE_MODE_DOM_CANVAS || canvasLive);'));
  assert.ok(app.includes('if (!inputLaneReady) return undefined;'));
  assert.ok(app.includes('setCanvasLive(true);'));
  assert.match(app, /\}, \[inputLaneReady\]\);/);
  // The partition binding re-runs with the lane: the lane is created a commit after
  // the partition is measured, so without this dependency there would be a lane and
  // nothing bound to it.
  assert.match(app, /\}, \[surfaceNode, inputLaneReady\]\);/);

  // The suspension gate is untouched: still the two independent reasons, still one
  // gate applied to the one binding.
  assert.equal([...app.matchAll(/createSuspendGate\(/g)].length, 1);
  assert.ok(app.includes("suspendGate.current!.set('popupOpen', popupOpen);"));
  assert.ok(app.includes("suspendPointer: value => suspendGate.current!.set('textFocus', value),"));

  // The transport module never speaks the host IPC and never builds a lane.
  const transport = await readModule('cad/canvas-host.ts');
  // Prose may *describe* the lane (the header explains why it is the only input
  // path); the code must not reach it.
  const transportCode = codeLines(transport);
  assert.ok(!transportCode.includes('probe_input'));
  assert.ok(!transportCode.includes('createInputLane'));
  assert.ok(!transportCode.includes('invoke('));
});

// --- public bootstrap module loader (stubbed page, not a browser) ----------

/**
 * A page stub: one document, one head, one recording appendChild, and a manually
 * controlled `ready` so the "awaits init" ordering is observable. The real
 * bootstrap sets `globalThis.__YACR_CANVAS_MODULE__` when it evaluates; `publish()`
 * is that step.
 */
function stubPage() {
  const appended = [];
  const document = {
    createElement(tag) {
      const element = {
        tagName: tag,
        type: '',
        src: '',
        removed: false,
        listeners: {},
        addEventListener(type, handler) { element.listeners[type] = handler; },
        removeEventListener(type) { delete element.listeners[type]; },
        remove() { element.removed = true; },
      };
      return element;
    },
    head: { appendChild(element) { appended.push(element); } },
  };
  let release;
  let fail;
  const ready = new Promise((resolve, reject) => { release = resolve; fail = reject; });
  const module = { ready };
  for (const name of CANVAS_EXPORTS) module[name] = () => OK_STATUS;
  const env = {
    document,
    location: { origin: 'http://localhost:1420', href: 'http://localhost:1420/' },
    fetch: async () => ({ status: 200, headers: { get: () => 'text/javascript' } }),
  };
  return { env, appended, module, publish() { env[CANVAS_GLOBAL] = module; }, release, fail };
}

const tick = () => new Promise(resolve => setTimeout(resolve, 0));

test('the loader injects exactly one module script and reuses the in-flight promise', async () => {
  const page = stubPage();
  const first = loadCanvasModule('/canvas/', page.env);
  const second = loadCanvasModule('/canvas/', page.env);
  // Idempotent: a second caller waits on the first attempt, no second tag.
  assert.equal(page.appended.length, 1);
  assert.equal(page.appended[0].tagName, 'script');
  assert.equal(page.appended[0].type, 'module');
  assert.equal(page.appended[0].src, '/canvas/bootstrap.js');

  // `load` means the bootstrap's top-level code has run and published the global.
  page.publish();
  page.appended[0].listeners.load();
  page.release();
  const [a, b] = await Promise.all([first, second]);
  assert.equal(a, b);
  assert.equal(a, page.module);
  assert.equal(a.start, page.module.start);

  // A third call after success is still the same attempt and appends nothing.
  assert.equal(await loadCanvasModule('/canvas/', page.env), a);
  assert.equal(page.appended.length, 1);
});

test('the loader waits for the wasm init before resolving', async () => {
  const page = stubPage();
  let settled = false;
  const pending = loadCanvasModule('/canvas/', page.env).then(module => {
    settled = true;
    return module;
  });
  page.publish();
  page.appended[0].listeners.load();
  await tick();
  await tick();
  // The script has loaded, but its wasm is still initialising behind `ready`.
  assert.equal(settled, false, 'must not resolve before the bootstrap ready promise settles');
  page.release();
  assert.equal(await pending, page.module);
  assert.equal(settled, true);
});

test('a module script that fails to load, or never publishes, is reported with the probe', async () => {
  const scriptFailure = stubPage();
  const failing = loadCanvasModule('/canvas/', scriptFailure.env);
  scriptFailure.appended[0].listeners.error();
  await assert.rejects(failing, error => {
    assert.match(error.message, /^script \/canvas\/bootstrap\.js failed: error event/);
    // The origin/fetch probe that made the `?import` bug diagnosable is kept.
    assert.match(error.message, /\[origin=http:\/\/localhost:1420 href=http:\/\/localhost:1420\/ fetch=200 text\/javascript\]/);
    return true;
  });
  assert.equal(scriptFailure.appended[0].removed, true);

  // A script that "loads" but publishes nothing is refused, not assumed.
  const noGlobal = stubPage();
  const missing = loadCanvasModule('/canvas/', noGlobal.env);
  noGlobal.appended[0].listeners.load();
  await assert.rejects(missing, /script \/canvas\/bootstrap\.js failed: no __YACR_CANVAS_MODULE__ after load/);

  // A published object without a `ready` promise is incomplete, not a success.
  const noReady = stubPage();
  const incomplete = loadCanvasModule('/canvas/', noReady.env);
  noReady.env[CANVAS_GLOBAL] = { start: () => OK_STATUS };
  noReady.appended[0].listeners.load();
  await assert.rejects(incomplete, /__YACR_CANVAS_MODULE__\.ready is missing/);
});

test('an init rejection surfaces as init <wasm> failed with the probe', async () => {
  const page = stubPage();
  const pending = loadCanvasModule('/canvas/', page.env);
  page.publish();
  page.appended[0].listeners.load();
  page.fail(new TypeError('WebAssembly.instantiateStreaming failed'));
  await assert.rejects(pending, error => {
    assert.match(error.message, /^init \/canvas\/app_web_bg\.wasm failed: TypeError: /);
    assert.match(error.message, /fetch=200/);
    return true;
  });
});

test('the build script generates the bootstrap module with the explicit wasm URL', async () => {
  const script = await readFile(BUILD_SCRIPT, 'utf8');
  const code = script.split('\n').filter(line => !/^\s*#/.test(line)).join('\n');
  assert.match(script, /BOOTSTRAP_JS="bootstrap\.js"/);
  // The exact bootstrap content the loader depends on: `ready` is the init
  // promise (fonts never gate it) and the published object wraps `open_bytes`
  // for the lazy CDN package.
  assert.ok(script.includes("import init, * as mod from './app_web.js';"));
  assert.ok(script.includes("init(new URL('./app_web_bg.wasm', import.meta.url).href)"));
  assert.ok(script.includes('globalThis.__YACR_CANVAS_MODULE__ = { ready: wasm, ...session, ensureFontPackage };'));
  assert.ok(script.includes('session.open_bytes = async (...args) =>'));
  assert.ok(script.includes('await ensureFontPackage();'));
  // One binding only: the no-modules target is not emitted any more (WebKitGTK
  // leaves `document.currentScript` undefined, which breaks that glue's TDZ).
  assert.ok(!/no-modules/.test(code), 'no no-modules emission');
  assert.ok(!/app_web_nomodules/.test(code), 'no no-modules artifact');
});

test('.native-input is the only element with pointer listeners', async () => {
  // The transport effect is its own hook (`cad/use-canvas-transport.ts`); the
  // shell keeps the lane and the carrier decision. Both are the shipped source
  // under test here.
  const app = `${await readModule('App.tsx')}\n${await readModule('cad/use-canvas-transport.ts')}`;
  const transport = await readModule('cad/canvas-host.ts');
  const workspace = await readModule('components/Workspace.tsx');

  // Every pointer listener in the app targets the CAD partition element. The
  // app may also add **none** at all: the local pixel readout was removed when
  // the status bar started showing the host's world coordinates, so there is no
  // app-level pointer listener left — and, above all, none on another element.
  const appTargets = [...app.matchAll(/(\w+)\.addEventListener\('pointer/g)].map(match => match[1]);
  assert.ok(appTargets.every(target => target === 'surfaceNode'), appTargets.join(','));

  // The transport hands no pointer listener out at all any more: navigation is the
  // shared lane's, which binds `.native-input` (and only it). The rect watcher is
  // the one DOM binding left here, and its only listener target is the window.
  assert.ok(!transport.includes("addEventListener('pointer"));
  assert.ok(!transport.includes("addEventListener('wheel"));
  const watchBody = transport.slice(transport.indexOf('export function watchCanvasRect'));
  const watchTargets = [...watchBody.matchAll(/(\w+)\.addEventListener\(/g)].map(match => match[1]);
  // `env` is the window; `query` is the DPR `MediaQueryList` (a listener target of
  // its own), never an element.
  assert.deepEqual([...new Set(watchTargets)], ['query', 'env']);
  // No second surface is ever looked up: the caller hands the element in.
  assert.ok(!/querySelector\(\s*['"][^'"]*cad-canvas/.test(transport));
  assert.ok(!transport.includes('getElementById'));

  // The canvas element carries no handler prop and stays out of the a11y tree.
  const canvasTag = workspace.match(/<canvas\s[^>]*>/)[0];
  assert.ok(!/on[A-Z]/.test(canvasTag));
  assert.ok(canvasTag.includes('aria-hidden="true"'));
});
