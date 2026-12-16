// The host transport contract: the Rust<->TS status wire, the runtime routing
// table, the browser adapter's **forwarding** rule, and the source/package
// structure that keeps the Tauri import in exactly one place.
//
// Like every suite here this file is `.ts` by filename only: Node's type
// stripping runs it, `tsc` never sees it. Assertions are behaviour (imported
// modules) or source text (structure), never pixels.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readdir, readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { RUNTIME, RUNTIMES, initialCarrier, isTauri, runtimeFrom, usesWasmCad } from '../src/host/runtime.ts';
import { SHELL_ONLY_COMMANDS, createInvoke, invokeRoute } from '../src/host/invoke.ts';
import {
  WEB_FAILURE_COMMAND,
  WEB_INPUT_COMMAND,
  WEB_OPEN_EXTENSIONS,
  WEB_OPEN_RECENT_COMMAND,
  WEB_RECENT_FILES_COMMAND,
  WEB_SESSION_COMMAND,
  WEB_UNAVAILABLE_PREFIX,
  createWebAdapter,
  drawingFileRefusal,
  isDrawingFileName,
  loadWebShellModule,
} from '../src/host/web-adapter.ts';
import { withTransportCapabilities } from '../src/host/transport-capabilities.ts';

const PKG_ROOT = new URL('../', import.meta.url);
const SRC_ROOT = new URL('../src/', import.meta.url);

// ---------------------------------------------------------------------------
// Fixtures: the two `shell_status()` answers a real wasm session produced
// (`apps/app-web/src/shell.rs`). These are the Rust<->TS contract: the chrome
// rejects a payload missing any field `parseCadStatus` enforces, so if the host
// stops sending one, this suite fails before a browser ever loads.
// ---------------------------------------------------------------------------

const STATUS_NO_SESSION = `{"adapter":null,"backend":null,"camera":null,"canFit":false,"canNew":false,"canOpen":false,"canPlot":false,"canSave":false,"commandLog":[],"crosshair":false,"cursorWorld":null,"documentLabel":null,"entityCount":null,"error":null,"frameCount":0,"gridEnabled":false,"gripDrag":false,"hoverPreview":false,"iblEnabled":false,"importCount":0,"importProgress":null,"loading":false,"orthoEnabled":false,"hostProfile":{"documentOwner":"wasm","palettesAvailable":true,"standardViews":[],"surfaceMode":"dom-canvas"},"popup":null,"selection":{"count":0,"empty":true,"mixedKeys":[],"rows":[],"text":null,"text_multiline":false},"snapEnabled":false,"snapGridEnabled":false,"snapKind":null,"snapSpacing":10.0,"tool":null}`;

const STATUS_LIVE = `{"adapter":"webgl2: example adapter (wasm32 session)","backend":"webgl2","camera":{"center":[10.0,-5.0],"scale":0.25},"canFit":true,"canNew":true,"canOpen":false,"canPlot":true,"canSave":true,"canvasSession":{"batches":4,"draws":4,"label":"synthetic-four-lines.dwg"},"commandLog":[],"crosshair":false,"cursorWorld":null,"documentLabel":"synthetic-four-lines.dwg","entityCount":null,"error":null,"frameCount":7,"gridEnabled":false,"gripDrag":false,"hoverPreview":false,"iblEnabled":false,"importCount":1,"importProgress":null,"loading":false,"orthoEnabled":false,"hostProfile":{"documentOwner":"wasm","palettesAvailable":true,"standardViews":[],"surfaceMode":"dom-canvas"},"popup":null,"selection":{"count":0,"empty":true,"mixedKeys":[],"rows":[],"text":null,"text_multiline":false},"snapEnabled":false,"snapGridEnabled":false,"snapKind":null,"snapSpacing":10.0,"tool":null}`;

/** A session refusal, in the session's own words (rethrow-verbatim fixture). */
const REFUSAL = 'cad_app: PAN: the tool needs a drawing';

/** The envelope the wasm `invoke` export answers with. */
function ok(value) {
  return JSON.stringify({ ok: true, value });
}

/** The envelope a refusal comes back as (never a throw on the wire). */
function refuse(error) {
  return JSON.stringify({ ok: false, error });
}

/**
 * A stand-in wasm session module: the exports the transport calls, over the two
 * status fixtures.
 *
 * `answers` maps a wire command name to either a JSON envelope string or a
 * function of the argument JSON (so a test can assert what was forwarded).
 */
function fakeModule({ status = STATUS_NO_SESSION, commands = '[]', aliases = '[]', answers = {}, open = null, input = null } = {}) {
  const calls = [];
  const module = {
    ready: Promise.resolve(),
    shell_status() { calls.push('shell_status'); return status; },
    shell_commands() { calls.push('shell_commands'); return commands; },
    shell_aliases() { calls.push('shell_aliases'); return aliases; },
    invoke(name, argsJson) {
      calls.push(['invoke', name, argsJson]);
      const answer = answers[name];
      if (typeof answer === 'function') return answer(argsJson, name);
      if (answer !== undefined) return answer;
      // The wire's own fallback for a name it does not serve.
      return refuse(`unsupported-runtime: ${name}`);
    },
    probe_input(argsJson) {
      calls.push(['probe_input', argsJson]);
      if (input !== null) return input;
      return JSON.stringify({ ok: true, accepted: true, sequence: 1, kind: 'pointer_down' });
    },
  };
  if (open !== null) {
    module.open_bytes = (...args) => {
      calls.push(['open_bytes', ...args]);
      return open(...args);
    };
  }
  return { calls, module };
}

// ---------------------------------------------------------------------------
// 1. The status wire
// ---------------------------------------------------------------------------



// ---------------------------------------------------------------------------
// 4. The lazy loader: a page that has not loaded the bootstrap gets one attempt
// ---------------------------------------------------------------------------

/** A page whose `<script>` insertion publishes `published` and fires `load`. */
function publishOnAppend(env, published, { fail = false } = {}) {
  const scripts = [];
  const document = {
    createElement(tag) {
      const listeners = {};
      const script = {
        tag,
        type: '',
        src: '',
        async: true,
        addEventListener(type, fn) { (listeners[type] ??= []).push(fn); },
        remove() {},
        fire(type) { for (const fn of listeners[type] ?? []) fn(); },
      };
      scripts.push(script);
      return script;
    },
    head: {
      appendChild(script) {
        if (fail) {
          script.fire('error');
          return;
        }
        env.__YACR_CANVAS_MODULE__ = published;
        script.fire('load');
      },
    },
  };
  return { env: Object.assign(env, { document, location: { origin: 'http://localhost:8000', href: 'http://localhost:8000/' } }), scripts };
}

/** The four navigation exports the `dom-canvas` loader also validates. */
function sessionStubs() {
  return { start() {}, resize() {}, frame() { return '{"ok":true,"presented":false}'; } };
}

test('a page without the canvas module fails with the unavailable prefix', async () => {
  await assert.rejects(loadWebShellModule({}), error => {
    assert.ok(error.message.startsWith(WEB_UNAVAILABLE_PREFIX));
    assert.match(error.message, /is not published/);
    // The loader's own words are carried, not swallowed.
    assert.match(error.message, /bootstrap did not load/);
    return true;
  });
  // A published object without `ready`, a rejected init, and a missing export
  // are all the same class of failure, and none of them answers a status.
  await assert.rejects(loadWebShellModule({ __YACR_CANVAS_MODULE__: {} }), /ready is missing/);
  await assert.rejects(
    loadWebShellModule({ __YACR_CANVAS_MODULE__: { ready: Promise.reject(new Error('no wasm')) } }),
    /init failed: Error: no wasm/,
  );
  await assert.rejects(
    loadWebShellModule({ __YACR_CANVAS_MODULE__: { ready: Promise.resolve(), shell_status() { return STATUS_NO_SESSION; } } }),
    /missing export shell_commands/,
  );
});

test('an unloaded page injects the canvas bootstrap instead of deadlocking', async () => {
  // The chrome only learns `hostProfile.surfaceMode: "dom-canvas"` from `cad_status`, so the
  // pixel transport cannot have injected the bootstrap yet: the first status
  // subscription is what brings it up. This is the browser's boot order, driven headlessly.
  const fake = fakeModule();
  const page = publishOnAppend({}, { ...sessionStubs(), ...fake.module });
  const adapter = createWebAdapter(async () => loadWebShellModule(page.env));

  const status = await adapter.invoke('cad_status');
  assert.equal(status.hostProfile.surfaceMode, 'dom-canvas');
  assert.equal(page.scripts.length, 1);
  assert.equal(page.scripts[0].src, '/canvas/bootstrap.js');
  assert.equal(page.scripts[0].type, 'module');

  // The module is published now, so later calls never inject a second tag.
  assert.deepEqual(await adapter.invoke('cad_commands'), ['OPEN']);
  assert.equal(page.scripts.length, 1);
});

test('a page that cannot load the bootstrap reports the failure loudly', async () => {
  const page = publishOnAppend({}, undefined, { fail: true });
  await assert.rejects(loadWebShellModule(page.env), error => {
    assert.ok(error.message.startsWith(WEB_UNAVAILABLE_PREFIX));
    assert.match(error.message, /bootstrap did not load/);
    assert.match(error.message, /failed: error event/);
    return true;
  });
});

test('the lazy adapter loads the published module on first use', async () => {
  const fake = fakeModule();
  const scope = { __YACR_CANVAS_MODULE__: fake.module };
  let loads = 0;
  const adapter = createWebAdapter(async () => { loads++; return loadWebShellModule(scope); });
  const status = await adapter.invoke('cad_status');
  assert.equal(status.hostProfile.surfaceMode, 'dom-canvas');
  assert.equal(loads, 1);
});

test('the lazy adapter reports an unloaded page instead of a fabricated status', async () => {
  const adapter = createWebAdapter(async () => loadWebShellModule({}));
  await assert.rejects(adapter.invoke('cad_status'), /web-adapter: canvas module unavailable/);
});

// ---------------------------------------------------------------------------
// 5. Source structure: one Tauri import, one runtime define, two build scripts
// ---------------------------------------------------------------------------

async function sourceFiles(dir) {
  const entries = await readdir(dir, { withFileTypes: true });
  const files = [];
  for (const entry of entries) {
    const url = new URL(`${entry.name}${entry.isDirectory() ? '/' : ''}`, dir);
    if (entry.isDirectory()) files.push(...await sourceFiles(url));
    else if (/\.(ts|tsx)$/.test(entry.name)) files.push(url);
  }
  return files;
}

test('only host/invoke.ts imports the Tauri API', async () => {
  const files = await sourceFiles(SRC_ROOT);
  const importers = [];
  for (const url of files) {
    const source = await readFile(url, 'utf8');
    if (/from\s+['"]@tauri-apps\/api/.test(source)) importers.push(fileURLToPath(url));
  }
  assert.equal(importers.length, 1, `importers: ${importers.join(', ')}`);
  assert.ok(importers[0].endsWith('/src/host/invoke.ts'));
});

test('the package declares the web and android builds next to the tauri one', async () => {
  const pkg = JSON.parse(await readFile(new URL('package.json', PKG_ROOT), 'utf8'));
  // Every carrier builds the standalone plugin module before its app bundle.
  assert.equal(pkg.scripts.build, 'npm run build:plugins && vite build');
  assert.equal(pkg.scripts['build:web'], 'npm run build:plugins && YACR_RUNTIME=web vite build --outDir ../app-web/dist-ui --emptyOutDir');
  // The Android host embeds its own artifact (`apps/app-android/dist`); it must
  // never overwrite the desktop hosts' `dist/`.
  assert.equal(pkg.scripts['build:android'], 'npm run build:plugins && YACR_RUNTIME=android vite build --outDir ../app-android/dist --emptyOutDir');
  // The iOS host embeds its own dom-canvas artifact (`apps/app-ios/dist`).
  assert.equal(pkg.scripts['build:ios'], 'npm run build:plugins && YACR_RUNTIME=ios vite build --outDir ../app-ios/dist --emptyOutDir');
  // The test gate stays typecheck (app + the published plugin API package + the
  // vendor plugin) + node tests (app, host adapter, and the package's own suite).
  assert.equal(
    pkg.scripts.test,
    'node ../../scripts/link-plugin-deps.mjs && tsc --noEmit && tsc -p ../cad-plugin-api/tsconfig.json --noEmit && tsc -p ../../plugins/tch/tsconfig.json --noEmit && tsc -p ../../plugins/ai-agent/tsconfig.json --noEmit && node --test test/*.test.ts test/plugin-api/*.test.ts ../cad-plugin-api/test/*.test.ts',
  );
});

test('vite.config.mjs injects and validates __YACR_RUNTIME__', async () => {
  const config = await readFile(new URL('vite.config.mjs', PKG_ROOT), 'utf8');
  assert.match(config, /__YACR_RUNTIME__:\s*JSON\.stringify\(runtime\)/);
  assert.match(config, /process\.env\.YACR_RUNTIME/);
  assert.match(config, /\['tauri', 'web', 'android', 'ios'\]/);
  assert.match(config, /throw new Error/);
  // The existing base and canvas plugin must survive.
  assert.match(config, /base: '\.\/'/);
  assert.match(config, /canvasPublicModules\(\)/);
});
