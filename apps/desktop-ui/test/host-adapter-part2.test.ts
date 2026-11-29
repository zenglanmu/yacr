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



// --- the host OPEN flow (fake DOM: a real file picker cannot run in Node) ---

/**
 * A fake document with just what the picker flow touches: a `#cad-canvas` with a
 * measurable box, and a `<input type="file">` whose `click()` delivers the
 * selection the way the browser does (`change` with files, or `cancel`).
 */
function fakeDocument({ cancel = false, file = null, canvas = { width: 800, height: 600 } } = {}) {
  const inputs = [];
  const doc = {
    defaultView: undefined,
    body: { appendChild() {} },
    documentElement: { appendChild() {} },
    getElementById(id) {
      if (id !== 'cad-canvas' || canvas === null) return null;
      return {
        getBoundingClientRect() {
          return { left: 0, top: 0, width: canvas.width, height: canvas.height };
        },
      };
    },
    createElement(tag) {
      const listeners = new Map();
      const input = {
        tag,
        type: '',
        accept: '',
        files: null,
        style: {},
        removed: false,
        addEventListener(type, handler) {
          listeners.set(type, [...(listeners.get(type) ?? []), handler]);
        },
        remove() { input.removed = true; },
        click() {
          if (cancel) {
            for (const handler of listeners.get('cancel') ?? []) handler();
            return;
          }
          input.files = file === null ? [] : [file];
          for (const handler of listeners.get('change') ?? []) handler();
        },
      };
      inputs.push(input);
      return input;
    },
  };
  return { doc, inputs };
}

/** A stand-in for the browser `File` (name + bytes). */
function fakeFile(name = 'plan.dwg', bytes = [1, 2, 3]) {
  return { name, arrayBuffer: async () => new Uint8Array(bytes).buffer };
}

test('OPEN is served by the host: picker, bytes, then the session open_bytes', async () => {
  const file = fakeFile('plan.dwg', [1, 2, 3, 4]);
  const page = fakeDocument({ file });
  const fake = fakeModule({ open: async () => '{"ok":true,"label":"plan.dwg"}' });
  const adapter = createWebAdapter(fake.module, { document: page.doc });

  assert.deepEqual(await adapter.invoke('cad_command', { command: 'OPEN' }), { accepted: true });

  // One hidden file input, **without** a type filter: an `accept` list sends
  // Android to the media picker (see `pickDrawingFile`), so the format is checked
  // on the selected name instead.
  assert.equal(page.inputs.length, 1);
  assert.equal(page.inputs[0].tag, 'input');
  assert.equal(page.inputs[0].type, 'file');
  assert.equal(page.inputs[0].accept ?? '', '', 'no accept attribute: it would route Android to the photo picker');
  assert.equal(page.inputs[0].multiple, false, 'opening replaces the one document, so the picker is single-file');
  assert.equal(page.inputs[0].removed, true);
  // The session was asked to open the file's bytes at the live canvas size/DPR.
  assert.equal(fake.calls.length, 1);
  const [call, ...args] = fake.calls[0];
  assert.equal(call, 'open_bytes');
  assert.deepEqual(args, ['cad-canvas', 'plan.dwg', 800, 600, 1, new Uint8Array([1, 2, 3, 4])]);
  // The session's own shell_command is never touched by OPEN.
  assert.equal(fake.calls.some(([name]) => name === 'shell_command'), false);
});

test('a cancelled file dialog is an accepted, executed command (not a failure)', async () => {
  const page = fakeDocument({ cancel: true });
  const fake = fakeModule({ open: async () => { throw new Error('must not be called'); } });
  const adapter = createWebAdapter(fake.module, { document: page.doc });

  // The command ran (the picker was opened and dismissed by the user); the
  // document simply did not change, which is not a failure to report.
  assert.deepEqual(await adapter.invoke('cad_command', { command: 'OPEN' }), { accepted: true });
  assert.equal(page.inputs.length, 1);
  assert.deepEqual(fake.calls, []);
});

test('a selected file that is not a drawing is refused by name, before any import', async () => {
  // The picker no longer filters by type, so this is the only thing standing
  // between an arbitrary file and the importer.
  const page = fakeDocument({ file: fakeFile('holiday.png', [0, 1, 2]) });
  const fake = fakeModule({ open: async () => { throw new Error('must not be called'); } });
  const adapter = createWebAdapter(fake.module, { document: page.doc });
  await assert.rejects(
    adapter.invoke('cad_command', { command: 'OPEN' }),
    (error: unknown) => {
      const message = (error as Error).message;
      // One stable refusal that names the real set, derived from the constant.
      assert.match(message, /OPEN refused "holiday\.png": only /);
      for (const extension of WEB_OPEN_EXTENSIONS) {
        assert.ok(message.includes(extension), `${extension} must be named in: ${message}`);
      }
      return true;
    },
  );
  assert.deepEqual(fake.calls, [], 'a non-drawing must never reach open_bytes');
  assert.equal(page.inputs[0].removed, true, 'the hidden input is cleaned up either way');
});

test('the extension check is case-insensitive and matches only the last dot', async () => {
  for (const name of ['PLAN.DWG', 'plan.v2.dxf', 'plan.Dwg']) {
    const page = fakeDocument({ file: fakeFile(name) });
    const fake = fakeModule({ open: async () => '{"ok":true}' });
    const adapter = createWebAdapter(fake.module, { document: page.doc });
    assert.deepEqual(await adapter.invoke('cad_command', { command: 'OPEN' }), { accepted: true }, name);
    assert.equal(fake.calls.length, 1, name);
    assert.equal(fake.calls[0][2], name, 'the picked label is passed through verbatim');
  }
  // A drawing-looking extension in the middle is not an extension.
  assert.equal(isDrawingFileName('plan.dwg.png'), false);
  assert.equal(isDrawingFileName('dwg'), false);
  assert.equal(isDrawingFileName('.dwg'), false);
  assert.equal(isDrawingFileName(undefined), false);
  assert.equal(isDrawingFileName('plan.dwg'), true);
});

test('the browser bundle advertises exactly its DWG/DXF tail plus .ymodel', () => {
  // `app-web` compiles `cad-app` with `default-features = false` and no
  // `formats-*` feature, so DWG/DXF is all the wasm connector set can read.
  // `.ymodel` is not a connector format: the session decodes it with its own
  // `cad-store-zip` adapter, so the picker must keep listing it.
  // The list is compared case-insensitively on the selected name.
  assert.deepEqual([...WEB_OPEN_EXTENSIONS], ['.ymodel', '.dwg', '.dxf']);
  for (const name of ['plan.dwg', 'PLAN.DWG', 'plan.v2.dxf', 'plan.DXF', 'plan.ymodel', 'PLAN.YMODEL']) {
    assert.equal(isDrawingFileName(name), true, name);
  }
});

test('the formats this bundle no longer compiles are refused by the page gate', () => {
  // Each was a native carrier's importer format; the wasm bundle dropped the
  // connector, so the gate must not hand the file to the session.
  const rejected = ['.stl', '.obj', '.ply', '.off', '.step', '.ifc', '.rvt', '.skp', '.glb', '.gltf', '.dgn'];
  for (const extension of rejected) {
    assert.equal(isDrawingFileName(`model${extension}`), false, extension);
    assert.equal(isDrawingFileName(`MODEL${extension.toUpperCase()}`), false, `${extension} (uppercase)`);
  }
  // And the refusal never claims one of them is openable.
  const message = drawingFileRefusal('holiday.png');
  for (const extension of rejected) {
    assert.equal(message.includes(extension), false, `${extension} must not appear in: ${message}`);
  }
});

test('the refusal names exactly the accepted set', () => {
  // The sentence is interpolated from the constant, so a shrink here cannot leave
  // a stale "supported formats" list behind.
  const message = drawingFileRefusal('holiday.png');
  assert.match(message, /OPEN refused "holiday\.png": only \.ymodel/);
  for (const extension of ['.dwg', '.dxf', '.ymodel']) {
    assert.ok(message.includes(extension), `${extension} must be named in: ${message}`);
  }
});

test('a failed open rejects with the real module error', async () => {
  const page = fakeDocument({ file: fakeFile('broken.dwg') });
  const fake = fakeModule({ open: async () => { throw new Error('import: broken.dwg: truncated header'); } });
  const adapter = createWebAdapter(fake.module, { document: page.doc });
  await assert.rejects(
    adapter.invoke('cad_command', { command: 'OPEN' }),
    /import: broken\.dwg: truncated header/,
  );
});

test('OPEN without a canvas, a document or an open_bytes export is refused by name', async () => {
  // No document injected and no page document (Node): nothing to pick a file with.
  await assert.rejects(
    createWebAdapter(fakeModule().module).invoke('cad_command', { command: 'OPEN' }),
    /web-adapter: cad_command: no document to open a file from/,
  );
  // A document without the canvas: the session cannot be sized for the open.
  await assert.rejects(
    createWebAdapter(fakeModule().module, { document: fakeDocument({ canvas: null }).doc })
      .invoke('cad_command', { command: 'OPEN' }),
    /no #cad-canvas element/,
  );
  // A module that never got the open export: refuse before showing a picker.
  const page = fakeDocument({ file: fakeFile() });
  await assert.rejects(
    createWebAdapter(fakeModule().module, { document: page.doc }).invoke('cad_command', { command: 'OPEN' }),
    /no open_bytes export/,
  );
  assert.equal(page.inputs.length, 0);
});

test('cad_command without a command name fails loudly', async () => {
  const adapter = createWebAdapter(fakeModule().module);
  await assert.rejects(adapter.invoke('cad_command'), /web-adapter: cad_command: missing command/);
  await assert.rejects(adapter.invoke('cad_command', { command: 7 }), /missing command/);
});

test('the two canvas reports are remembered and answered with no value', async () => {
  const logged = [];
  const adapter = createWebAdapter(fakeModule().module, { console: { error: (...args) => logged.push(args) } });

  assert.equal(await adapter.invoke(WEB_SESSION_COMMAND, { label: 'plan.dwg', batches: 4, draws: 3 }), undefined);
  assert.deepEqual(adapter.lastSession, { label: 'plan.dwg', batches: 4, draws: 3 });

  assert.equal(await adapter.invoke(WEB_FAILURE_COMMAND, { step: 'webgl2', detail: 'no context' }), undefined);
  assert.deepEqual(adapter.lastFailure, { step: 'webgl2', detail: 'no context', marker: 'yacr: unsupported-runtime: webgl2' });
  assert.deepEqual(logged, [['yacr: unsupported-runtime: webgl2', 'no context']]);

  // A malformed report is still loud, and never claims a step it was not given.
  assert.equal(await adapter.invoke(WEB_SESSION_COMMAND, {}), undefined);
  assert.deepEqual(adapter.lastSession, { label: null, batches: null, draws: null });
});

test('no command is refused by the adapter: the session is the only authority', async () => {
  // The whole desktop command set reaches the session's `invoke`, including the
  // ones the first browser transport refused by name (`probe_input` is a session
  // export now, and every write is served). A refusal can only come from the
  // session, with its own words.
  const forwarded = [];
  const fake = fakeModule({
    answers: new Proxy({}, { get: () => ok({ accepted: true }) }),
  });
  const module = {
    ...fake.module,
    invoke(name, argsJson) { forwarded.push(name); return fake.module.invoke(name, argsJson); },
  };
  const adapter = createWebAdapter(module);
  const served = [
    'cad_command', 'cad_standard_view', 'cad_settings', 'cad_set_setting', 'cad_layers',
    'cad_set_layer_visible', 'cad_restore_layers', 'cad_set_active_layer', 'cad_create_layer',
    'cad_rename_layer', 'cad_delete_layer', 'cad_set_layer_property', 'cad_set_tool_text',
    'cad_set_selected_text', 'cad_set_tool_parameter', 'cad_set_selected_property',
    'cad_open_popup', 'cad_close_popup',
  ];
  for (const command of served) {
    const args = command === 'cad_command' ? { command: 'FIT' } : {};
    await adapter.invoke(command, args);
  }
  assert.deepEqual(forwarded, served, 'every one is forwarded, none is short-circuited');
  // `probe_input` is a session export, not a wire name: it also reaches the session.
  await adapter.invoke(WEB_INPUT_COMMAND, { input: { kind: 'pointer_down', sequence: 1 } });
  assert.equal(fake.calls.filter(([name]) => name === 'probe_input').length, 1);
});

test('an unreadable module answer is a loud failure, never an empty success', async () => {
  const broken = fakeModule({ status: 'not json', commands: '{}', aliases: 'null' });
  const adapter = createWebAdapter(broken.module);
  await assert.rejects(adapter.invoke('cad_status'), /web-adapter: cad_status:/);
  await assert.rejects(adapter.invoke('cad_commands'), /web-adapter: cad_commands: expected a JSON array/);
  await assert.rejects(adapter.invoke('cad_command_aliases'), /web-adapter: cad_command_aliases: expected a JSON array/);
});
