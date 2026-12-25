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
  WEB_OPEN_PATH_COMMAND,
  WEB_OPEN_RECENT_COMMAND,
  WEB_RECENT_FILES_COMMAND,
  WEB_SESSION_COMMAND,
  WEB_SET_RECENT_PINNED_COMMAND,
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

test('parseCadStatus accepts a real shell_status() with no session', () => {
  const status = parseCadStatus(JSON.parse(STATUS_NO_SESSION));
  assert.equal(status.hostProfile.surfaceMode, 'dom-canvas');
  assert.equal(status.documentLabel, null);
  assert.equal(status.backend, null);
  assert.equal(status.canOpen, false);
  assert.equal(status.snapSpacing, 10);
});

test('parseCadStatus accepts a real shell_status() with a live session', () => {
  const status = parseCadStatus(JSON.parse(STATUS_LIVE));
  assert.equal(status.hostProfile.surfaceMode, 'dom-canvas');
  assert.equal(status.documentLabel, 'synthetic-four-lines.dwg');
  assert.equal(status.backend, 'webgl2');
  assert.match(status.adapter, /wasm32 session/);
  assert.deepEqual(status.camera, { center: [10, -5], scale: 0.25 });
  assert.equal(status.frameCount, 7);
  assert.equal(status.importCount, 1);
  assert.deepEqual(status.canvasSession, { batches: 4, draws: 4, label: 'synthetic-four-lines.dwg' });
  // A live session can refit (the open retained its bounds), creates a local blank
  // document without a picker, and performs both exports; opening is the
  // transport's, not the session's.
  assert.equal(status.canFit, true);
  for (const key of ['canNew', 'canSave', 'canPlot']) {
    assert.equal(status[key], true, `${key} must be true`);
  }
  assert.equal(status.canOpen, false, 'opening stays the transport\'s command');
  // `entityCount` stays `null`: the database is released, so a count would be
  // invented. `FIT` must not depend on it (see `commands.ts`).
  assert.equal(status.entityCount, null);
});

test('a status missing a required field is rejected, not coerced', () => {
  const broken = JSON.parse(STATUS_LIVE);
  delete broken.frameCount;
  assert.throws(() => parseCadStatus(broken), /CAD_STATUS_INVALID/);
});

// ---------------------------------------------------------------------------
// 2. The runtime and the routing table
// ---------------------------------------------------------------------------

test('the runtime falls back to tauri when no build define is present', () => {
  // Node imports this module without Vite's `define`; that must be the desktop
  // build, and an unknown injected value must be rejected outright.
  assert.equal(RUNTIME, 'tauri');
  assert.equal(usesWasmCad(), false);
  assert.deepEqual([...RUNTIMES], ['tauri', 'web', 'android', 'ios']);
  assert.equal(runtimeFrom('web'), 'web');
  assert.equal(runtimeFrom('android'), 'android');
  assert.equal(runtimeFrom('ios'), 'ios');
  assert.equal(runtimeFrom('tauri'), 'tauri');
  assert.equal(runtimeFrom('browser'), null);
  assert.equal(runtimeFrom(undefined), null);
  // A host may be behind both the desktop and the Android bundle, so both start
  // unproven; only the browser bundle has no host to ask.
  assert.equal(initialCarrier('tauri'), 'unknown');
  assert.equal(initialCarrier('android'), 'unknown');
  assert.equal(initialCarrier('web'), 'dom-canvas');
  // The iOS bundle is native-below like Android: it starts unproven and the
  // iOS host reports `native-below` (a native CadSession owns the document).
  assert.equal(initialCarrier('ios'), 'unknown');
});

test('isTauri probes the injected bridge object, not the build', () => {
  assert.equal(isTauri({}), false);
  assert.equal(isTauri({ __TAURI_INTERNALS__: undefined }), false);
  assert.equal(isTauri({ __TAURI_INTERNALS__: {} }), true);
  assert.equal(isTauri(null), false);
});

test('every runtime x carrier x bridge x command class resolves to adapter or Tauri', () => {
  const shellOnly = 'canvas_runtime_failed';
  const shellOnlyOther = 'canvas_session_status';
  const ordinary = ['cad_status', 'cad_command', 'probe_input', 'cad_layers'];

  // A bridged `tauri` host is Tauri for everything while its carrier is unproven
  // or native; the observed `dom-canvas` carrier moves the data (not the two
  // shell-only reports) to the adapter.
  for (const command of [...ordinary, shellOnly, shellOnlyOther]) {
    assert.equal(invokeRoute('tauri', command, true, 'unknown'), 'tauri', `tauri/unknown/${command}`);
    assert.equal(invokeRoute('tauri', command, true, 'native-below'), 'tauri', `tauri/native/${command}`);
  }
  for (const command of ordinary) {
    assert.equal(invokeRoute('tauri', command, true, 'dom-canvas'), 'web', `tauri/dom-canvas/${command}`);
  }
  for (const command of SHELL_ONLY_COMMANDS) {
    assert.equal(invokeRoute('tauri', command, true, 'dom-canvas'), 'tauri', `tauri/dom-canvas/${command}`);
  }

  // Android is the same Tauri client once its native host is behind the page: its
  // unproven and `native-below` carriers route exactly like a desktop host's.
  for (const command of [...ordinary, shellOnly, shellOnlyOther]) {
    assert.equal(invokeRoute('android', command, true, 'unknown'), 'tauri', `android/unknown/${command}`);
    assert.equal(invokeRoute('android', command, true, 'native-below'), 'tauri', `android/native/${command}`);
  }
  // An Android host that reports `dom-canvas` gives the data to the adapter, and
  // still reports the two shell-only names to its bridge.
  for (const command of ordinary) {
    assert.equal(invokeRoute('android', command, true, 'dom-canvas'), 'web', `android/dom-canvas/${command}`);
  }
  for (const command of SHELL_ONLY_COMMANDS) {
    assert.equal(invokeRoute('android', command, true, 'dom-canvas'), 'tauri', `android/dom-canvas/${command}`);
  }

  // No bridge: nothing may reach Tauri, whatever the build or the carrier says.
  for (const runtime of ['tauri', 'android']) {
    for (const carrier of ['unknown', 'native-below', 'dom-canvas']) {
      for (const command of [...ordinary, shellOnly, shellOnlyOther]) {
        assert.equal(invokeRoute(runtime, command, false, carrier), 'web', `${runtime}/${carrier}/${command} (no bridge)`);
      }
    }
  }

  // The browser bundle has no host at all.
  for (const command of [...ordinary, shellOnly, shellOnlyOther]) {
    assert.equal(invokeRoute('web', command, false, 'dom-canvas'), 'web', `web/${command}`);
  }

  // iOS is a native-below Tauri client exactly like Android: unproven and
  // native carriers route every command to Tauri; a host reporting dom-canvas
  // sends data to the adapter and keeps shell-only commands on the bridge.
  for (const command of [...ordinary, shellOnly, shellOnlyOther]) {
    assert.equal(invokeRoute('ios', command, true, 'unknown'), 'tauri', `ios/unknown/${command}`);
    assert.equal(invokeRoute('ios', command, true, 'native-below'), 'tauri', `ios/native/${command}`);
  }
  for (const command of ordinary) {
    assert.equal(invokeRoute('ios', command, true, 'dom-canvas'), 'web', `ios/dom-canvas/${command}`);
  }
  for (const command of SHELL_ONLY_COMMANDS) {
    assert.equal(invokeRoute('ios', command, true, 'dom-canvas'), 'tauri', `ios/dom-canvas/${command}`);
  }
  for (const carrier of ['unknown', 'native-below', 'dom-canvas']) {
    for (const command of [...ordinary, shellOnly, shellOnlyOther]) {
      assert.equal(invokeRoute('ios', command, false, carrier), 'web', `ios/${carrier}/${command} (no bridge)`);
    }
  }
  assert.equal(invokeRoute('ios', 'cad_command', true), 'tauri');

  // The default carrier is the build's initial one, so an unobserved bridged
  // Android call is native and an unobserved browser call is the adapter.
  assert.equal(invokeRoute('android', 'cad_command', true), 'tauri');
  assert.equal(invokeRoute('web', 'cad_command', false), 'web');
  assert.equal(invokeRoute('android', 'cad_command', false), 'web');

  assert.deepEqual([...SHELL_ONLY_COMMANDS], [
    'canvas_runtime_failed', 'canvas_session_status',
    'cad_plugin_status', 'cad_plugin_install', 'cad_plugin_enable', 'cad_plugin_uninstall', 'cad_plugin_read_entry', 'cad_plugin_config_read', 'cad_plugin_config_write',
    'cad_mcp_status', 'cad_mcp_start', 'cad_mcp_stop', 'cad_mcp_poll', 'cad_mcp_respond',
    'cad_open_release_page',
  ]);
});

test('createInvoke routes per call through the injected transports', async () => {
  const calls = [];
  const tauri = async (command, args) => { calls.push(['tauri', command, args]); return 'from-tauri'; };
  const web = { invoke: async (command, args) => { calls.push(['web', command, args]); return 'from-web'; } };

  const desktop = createInvoke({ runtime: 'tauri', tauri, web, tauriPresent: () => true });
  assert.equal(await desktop('cad_status'), 'from-tauri');

  const browser = createInvoke({ runtime: 'web', tauri, web, tauriPresent: () => false });
  assert.equal(await browser('cad_status'), 'from-web');
  assert.equal(await browser('canvas_runtime_failed', { step: 'webgl2' }), 'from-web');

  // Android: the native host answers the bootstrap status, so a CAD command is
  // its own; the two shell-only reports go to the same bridge.
  const android = createInvoke({ runtime: 'android', tauri, web, tauriPresent: () => true, carrier: () => 'unknown' });
  assert.equal(await android('cad_status'), 'from-tauri');
  assert.equal(await android('cad_command', { command: 'FIT' }), 'from-tauri');
  assert.equal(await android('canvas_session_status', { label: 'x' }), 'from-tauri');

  // A bundle whose page has no Tauri bridge can only reach the adapter, whose
  // own refusal is the honest answer.
  const bridgeless = createInvoke({ runtime: 'android', tauri, web, tauriPresent: () => false });
  assert.equal(await bridgeless('cad_command', { command: 'FIT' }), 'from-web');

  assert.deepEqual(calls, [
    ['tauri', 'cad_status', undefined],
    ['web', 'cad_status', undefined],
    ['web', 'canvas_runtime_failed', { step: 'webgl2' }],
    ['tauri', 'cad_status', undefined],
    ['tauri', 'cad_command', { command: 'FIT' }],
    ['tauri', 'canvas_session_status', { label: 'x' }],
    ['web', 'cad_command', { command: 'FIT' }],
  ]);
});

// ---------------------------------------------------------------------------
// 3. The browser adapter: one thin forwarder over the session's `invoke`
// ---------------------------------------------------------------------------

test('the three shell reads answer from the session, and OPEN is the one host command', async () => {
  const fake = fakeModule({ commands: '["ZOOM"]', aliases: '[{"alias":"Z","command":"ZOOM"}]' });
  const adapter = createWebAdapter(fake.module);
  const session = JSON.parse(STATUS_NO_SESSION);

  const status = await adapter.invoke('cad_status');
  assert.equal(status.hostProfile.surfaceMode, 'dom-canvas');
  assert.equal(status.documentLabel, null);
  // The session says it cannot open; the transport can, so it lifts the flag.
  assert.equal(session.canOpen, false, 'the raw session answer is the honest one');
  assert.equal(status.canOpen, true);
  // Every other capability is the session's own answer, passed through untouched:
  // this transport serves the picker and nothing else.
  for (const key of ['canNew', 'canSave', 'canPlot', 'canFit']) {
    assert.equal(status[key], session[key], `${key} must stay the session's answer`);
  }
  // The palette capability is the session's own answer, passed through untouched.
  assert.equal(status.hostProfile.palettesAvailable, true);
  assert.deepEqual(await adapter.invoke('cad_commands'), ['ZOOM', 'OPEN']);
  assert.deepEqual(await adapter.invoke('cad_command_aliases'), [{ alias: 'Z', command: 'ZOOM' }]);
  assert.deepEqual(fake.calls, ['shell_status', 'shell_commands', 'shell_aliases']);
});

test('the overlay lifts canOpen alone, never mutates its input, and is idempotent', () => {
  const raw = parseCadStatus(JSON.parse(STATUS_LIVE));
  assert.equal(raw.canOpen, false);

  const lifted = withTransportCapabilities(raw);
  assert.equal(lifted.canOpen, true);
  for (const key of ['canNew', 'canSave', 'canPlot', 'canFit', 'documentLabel', 'frameCount']) {
    assert.equal(lifted[key], raw[key], `${key} must stay the session's answer`);
  }
  assert.equal(raw.canOpen, false, 'the input status is never mutated');

  // A native host (or an earlier overlay) that already says `true` is untouched.
  const already = { ...raw, canOpen: true };
  assert.equal(withTransportCapabilities(already), already);
});

test('the advertised vocabulary is the session list plus the host OPEN', async () => {
  const real = fakeModule({ commands: '["FIT","ZOOMIN","ZOOMOUT"]' });
  const adapter = createWebAdapter(real.module);
  const vocabulary = await adapter.invoke('cad_commands');
  for (const name of ['FIT', 'ZOOMIN', 'ZOOMOUT', 'OPEN']) {
    assert.ok(vocabulary.includes(name), `${name} must be advertised: ${vocabulary}`);
  }
  // Stable order: the session's own names first, then the host's, deduped.
  assert.deepEqual(vocabulary, ['FIT', 'ZOOMIN', 'ZOOMOUT', 'OPEN']);

  // A duplicate (or a differently-cased spelling) is advertised once.
  const duped = fakeModule({ commands: '["fit","FIT","OPEN"]' });
  assert.deepEqual(await createWebAdapter(duped.module).invoke('cad_commands'), ['FIT', 'OPEN']);

  // A non-string name is a loud failure, never a silently dropped entry.
  const broken = fakeModule({ commands: '["FIT", 7]' });
  await assert.rejects(createWebAdapter(broken.module).invoke('cad_commands'), /non-string command name/);
});

test('every wire command is forwarded to the session verbatim, one name in', async () => {
  // The same names the desktop `#[tauri::command]`s serve
  // (`apps/app-web/src/direct.rs::WIRE_COMMANDS`), with the arguments the chrome
  // really sends. No adapter table may answer one of them differently.
  const args = {
    cad_command: { command: 'LINE' },
    cad_set_tool_parameter: { parameter: 'radius', number: 2.5 },
    cad_set_tool_text: { text: 'PLAN' },
    cad_set_selected_text: { text: 'PLAN' },
    cad_set_selected_property: { key: 'layer', value: '0' },
    cad_standard_view: { view: 'top' },
    cad_settings: undefined,
    cad_set_setting: { key: 'snapSpacing', value: 5 },
    cad_layers: undefined,
    cad_set_layer_visible: { name: '0', visible: false },
    cad_restore_layers: undefined,
    cad_set_active_layer: { name: 'walls' },
    cad_create_layer: { name: 'walls' },
    cad_rename_layer: { layer: 'walls', name: 'WALLS' },
    cad_delete_layer: { layer: 'walls' },
    cad_set_layer_property: { layer: 'walls', key: 'color', value: '#ff0000' },
    cad_close_popup: undefined,
  };
  const answers = {};
  for (const name of Object.keys(args)) answers[name] = name === 'cad_layers' ? ok({ layers: [] }) : ok({ accepted: true });
  const fake = fakeModule({ answers });
  const adapter = createWebAdapter(fake.module);
  for (const [name, value] of Object.entries(args)) {
    const answer = await adapter.invoke(name, value);
    assert.deepEqual(answer, name === 'cad_layers' ? { layers: [] } : { accepted: true }, name);
  }
  // One `invoke` per command, the name unchanged and the argument object as JSON.
  assert.deepEqual(fake.calls, Object.entries(args).map(([name, value]) => [
    'invoke', name, value === undefined ? '{}' : JSON.stringify(value),
  ]));
});

test('cad_open_popup forwards the session ack (the overlay reads it)', async () => {
  const fake = fakeModule({
    answers: {
      cad_open_popup: ok({ accepted: true, kind: 'about', popup_label: 'About', existing: false, payload: { version: '0.1.0' } }),
    },
  });
  const adapter = createWebAdapter(fake.module);
  assert.deepEqual(await adapter.invoke('cad_open_popup', { kind: 'about' }), {
    accepted: true, kind: 'about', popup_label: 'About', existing: false, payload: { version: '0.1.0' },
  });
  assert.deepEqual(fake.calls, [['invoke', 'cad_open_popup', '{"kind":"about"}']]);
});

test('a refusal is rethrown verbatim: the chrome shows the host\'s own words', async () => {
  const fake = fakeModule({ answers: { cad_command: refuse(REFUSAL) } });
  const adapter = createWebAdapter(fake.module);
  await assert.rejects(adapter.invoke('cad_command', { command: 'PAN' }), error => {
    assert.ok(error instanceof Error);
    assert.equal(error.message, REFUSAL);
    return true;
  });
  assert.deepEqual(fake.calls, [['invoke', 'cad_command', '{"command":"PAN"}']]);
});

test('a name the carrier does not serve keeps the session\'s unsupported-runtime answer', async () => {
  const fake = fakeModule();
  const adapter = createWebAdapter(fake.module);
  // The adapter holds no name list: the session answers for an unknown name, and
  // its sentence reaches the caller unchanged.
  await assert.rejects(adapter.invoke('cad_something_new', {}), error => {
    assert.equal(error.message, 'unsupported-runtime: cad_something_new');
    return true;
  });
  assert.deepEqual(fake.calls, [['invoke', 'cad_something_new', '{}']]);
});

test('recent drawings are refused on the browser route, never forwarded to the session', async () => {
  const fake = fakeModule();
  const adapter = createWebAdapter(fake.module);
  // The list is the contract's explicit unsupported answer: a page cannot
  // reopen a past file without a new gesture, and an empty *supported* list
  // would read as "nothing was ever opened".
  assert.deepEqual(await adapter.invoke(WEB_RECENT_FILES_COMMAND, {}), {
    supported: false,
    entries: [],
    reason: 'unsupported-runtime: cad_recent_files',
  });
  // The reopen has no answer shape at all, so it refuses by name.
  await assert.rejects(adapter.invoke(WEB_OPEN_RECENT_COMMAND, { opaque: 'x', displayName: 'x.dwg' }), error => {
    assert.equal(error.message, 'unsupported-runtime: cad_open_recent');
    return true;
  });
  // A page cannot hand the host opener a local path either: an explicit path
  // (Task Pane file explorer file row) refuses by name, never an ack.
  await assert.rejects(adapter.invoke(WEB_OPEN_PATH_COMMAND, { path: '/work/plan.dwg' }), error => {
    assert.equal(error.message, 'unsupported-runtime: cad_open_path');
    return true;
  });
  // The pin write has no durable list to mark, so it refuses by name too —
  // never an acknowledgement that a reload would silently drop.
  await assert.rejects(adapter.invoke(WEB_SET_RECENT_PINNED_COMMAND, { opaque: 'x', displayName: 'x.dwg', pinned: true }), error => {
    assert.equal(error.message, 'unsupported-runtime: cad_set_recent_pinned');
    return true;
  });
  // None of the names reached the wasm session's `invoke`.
  assert.deepEqual(fake.calls, []);
});

test('the recent-drawings names are not shell-only and never route to a native host from dom-canvas', () => {
  // They are host file capabilities, but a browser/dom-canvas carrier has no
  // persistent handle: routing them to Tauri would answer a supported list (or
  // start an open) that this carrier cannot honour. They must stay adapter
  // commands, so they are deliberately absent from the shell-only list.
  for (const command of [WEB_RECENT_FILES_COMMAND, WEB_OPEN_RECENT_COMMAND, WEB_OPEN_PATH_COMMAND, WEB_SET_RECENT_PINNED_COMMAND]) {
    assert.ok(!SHELL_ONLY_COMMANDS.includes(command), `${command} must not be shell-only`);
    assert.equal(invokeRoute('tauri', command, true, 'dom-canvas'), 'web', `${command} on dom-canvas`);
    assert.equal(invokeRoute('tauri', command, true, 'native-below'), 'tauri', `${command} on native-below`);
  }
});

test('probe_input feeds the session export with the ProbeInput body, not the envelope', async () => {
  const fake = fakeModule({ input: JSON.stringify({ ok: true, accepted: true, sequence: 7, kind: 'pointer_down' }) });
  const adapter = createWebAdapter(fake.module);
  const body = { sequence: 7, kind: 'pointer_down', x: 10, y: 20, button: 0, shift: false };
  assert.deepEqual(await adapter.invoke(WEB_INPUT_COMMAND, { input: body }), {
    ok: true, accepted: true, sequence: 7, kind: 'pointer_down',
  });
  assert.deepEqual(fake.calls, [['probe_input', JSON.stringify(body)]]);
  // A session refusal is an answer (`accepted: false`), not an exception: the ack
  // is what the chrome (and the smoke suite) reads.
  const refusing = fakeModule({ input: JSON.stringify({ ok: false, accepted: false, reason: 'popup.modal_open', step: 'input' }) });
  assert.deepEqual(await createWebAdapter(refusing.module).invoke(WEB_INPUT_COMMAND, { input: body }), {
    ok: false, accepted: false, reason: 'popup.modal_open', step: 'input',
  });
});

test('an unreadable or shapeless answer is a loud failure, never a success', async () => {
  const broken = fakeModule({ answers: { cad_command: 'not json', cad_layers: '{"value":1}' } });
  const adapter = createWebAdapter(broken.module);
  await assert.rejects(adapter.invoke('cad_command', { command: 'FIT' }), /web-adapter: cad_command:/);
  // An envelope that is neither `ok:true` nor `ok:false` is not an answer.
  await assert.rejects(adapter.invoke('cad_layers'), /not an \{ok, value\|error\} envelope/);
  // A refusal with no reason cannot be rethrown as one, so it is a transport error.
  const silent = fakeModule({ answers: { cad_layers: JSON.stringify({ ok: false }) } });
  await assert.rejects(createWebAdapter(silent.module).invoke('cad_layers'), /refused without a reason/);
});
