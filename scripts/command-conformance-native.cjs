#!/usr/bin/env node
// file-size-exempt: standalone CommonJS runner; splitting needs a module boundary refactor
/*
 * Native Wayland deep-check runner.
 *
 * It uses the app's own `YACR_PROBE_CAD_SCRIPT_FILE` evidence driver: the real
 * Tauri/WebKitGTK main webview evaluates a generated JavaScript scenario, calls
 * the production `cad_command`/`cad_status`/pointer-event paths, and stashes the
 * observed results under `window.__yacr_cad_script`. The Rust host logs that
 * read-back; this script parses it.
 *
 * This is **synthetic IPC/DOM input, not a real mouse**, but it runs the real
 * native Wayland host, the real native CAD session and the real React chrome.
 * It does not use a system screenshot tool.
 *
 * Usage:
 *   WAYLAND_DISPLAY=wayland-0 XDG_RUNTIME_DIR=/run/user/1000 \
 *     node scripts/command-conformance-native.cjs --specs LINE,CIRCLE,RECTANG ...
 *
 * Exit: 0 all pass, 1 measured gap, 2 harness/Wayland blocked.
 */
'use strict';

const { spawn } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');

const { NATIVE_STATUS_PATH, REPO_ROOT } = require('./lib/command-conformance/config.cjs');
const { loadSpecs } = require('./lib/command-conformance/spec.cjs');
const { analyzeCapture } = require('./lib/command-conformance/native-visual.cjs');
const { renderNativeMarkdown } = require('./lib/command-conformance/native-report.cjs');

const DEFAULT_BINARY = path.join(REPO_ROOT, 'target', 'release', 'yacr');
const DEFAULT_FIXTURE = path.join(REPO_ROOT, 'fixtures', 'dwg', 'synthetic-four-lines.dwg');

function usage() {
  return [
    'Usage: node scripts/command-conformance-native.cjs [options]',
    '',
    '  --specs <a,b>       specs with a native scenario (default: all that have one)',
    '  --binary <path>     yacr binary (default: target/release/yacr)',
    '  --fixture <path>    drawing opened with --open (default: synthetic-four-lines.dwg)',
    '  --evidence <dir>    generated scripts, app logs and a JSON result',
    '  --wayland-display   Wayland display name (default: $WAYLAND_DISPLAY)',
    '  --xdg-runtime-dir   XDG runtime dir (default: $XDG_RUNTIME_DIR)',
    '  --at <seconds>      driver eval time (default 8)',
    '  --readback <secs>   host read-back delay (default 7)',
    '  --timeout <secs>    hard cap per app run (default 30)',
    '  --update-status     write docs/command-conformance/native-status.{md,json}',
    '  --list              print which specs have a native scenario and exit',
    '',
    'This lane requires a real native Wayland session; it refuses (exit 2)',
    'without WAYLAND_DISPLAY/XDG_RUNTIME_DIR and never falls back to X11.',
  ].join('\n');
}

function parseArgs(argv) {
  const options = {
    specs: [],
    binary: DEFAULT_BINARY,
    fixture: DEFAULT_FIXTURE,
    evidence: null,
    waylandDisplay: process.env.WAYLAND_DISPLAY ?? '',
    xdgRuntimeDir: process.env.XDG_RUNTIME_DIR ?? '',
    at: 8,
    readback: 7,
    timeout: 30,
    updateStatus: false,
    list: false,
  };
  for (let index = 0; index < argv.length; index += 1) {
    const flag = argv[index];
    const value = argv[index + 1];
    if (flag === '--specs' && value) {
      options.specs = value.split(',').map(item => item.trim()).filter(Boolean);
      index += 1;
    } else if (flag === '--binary' && value) {
      options.binary = path.resolve(value);
      index += 1;
    } else if (flag === '--fixture' && value) {
      options.fixture = path.resolve(value);
      index += 1;
    } else if (flag === '--evidence' && value) {
      options.evidence = path.resolve(value);
      index += 1;
    } else if (flag === '--wayland-display' && value) {
      options.waylandDisplay = value;
      index += 1;
    } else if (flag === '--xdg-runtime-dir' && value) {
      options.xdgRuntimeDir = value;
      index += 1;
    } else if (flag === '--at' && value) {
      options.at = Number(value);
      if (!Number.isInteger(options.at) || options.at < 1) throw new Error(`--at expects a positive integer, got ${value}`);
      index += 1;
    } else if (flag === '--readback' && value) {
      options.readback = Number(value);
      if (!Number.isInteger(options.readback) || options.readback < 2) throw new Error(`--readback expects an integer >= 2, got ${value}`);
      index += 1;
    } else if (flag === '--timeout' && value) {
      options.timeout = Number(value);
      if (!Number.isFinite(options.timeout) || options.timeout < 5) throw new Error(`--timeout expects seconds >= 5, got ${value}`);
      index += 1;
    } else if (flag === '--update-status') {
      options.updateStatus = true;
    } else if (flag === '--list') {
      options.list = true;
    } else if (flag === '-h' || flag === '--help') {
      console.log(usage());
      process.exit(0);
    } else {
      throw new Error(`unknown argument: ${flag}\n${usage()}`);
    }
  }
  return options;
}

function nativeSpecs(ids) {
  return loadSpecs(ids).filter(spec => spec.native !== undefined);
}

function assertExpr(key, value) {
  return `a[${JSON.stringify(key)}] !== undefined`;
}

function generateStep(step) {
  const wait = Number.isFinite(step.wait) ? step.wait : null;
  if (step.command !== undefined) {
    return `await typeLine(${JSON.stringify(step.command)}); await sleep(${wait ?? 600});`;
  }
  if (step.click !== undefined) {
    const [fx, fy] = step.click;
    return `await pointer(${fx}, ${fy}, 'click'); await sleep(${wait ?? 350});`;
  }
  if (step.move !== undefined) {
    const [fx, fy] = step.move;
    return `await pointer(${fx}, ${fy}, 'move'); await sleep(${wait ?? 300});`;
  }
  if (step.key !== undefined) {
    return `await key(${JSON.stringify(step.key)}); await sleep(${wait ?? 500});`;
  }
  if (step.session !== undefined) {
    const command = JSON.stringify(step.session.command);
    const args = JSON.stringify(step.session.args ?? {});
    return `await invoke(${command}, ${args}); await sleep(${wait ?? 300});`;
  }
  if (step.wait !== undefined && Object.keys(step).length === 1) {
    return `await sleep(${wait});`;
  }
  if (step.resetBase === true) {
    return `{ const s = await status(); baseEntity = s.entityCount; baseScale = s.camera && s.camera.scale; }`;
  }
  if (step.rememberSelectionRow !== undefined) {
    const key = JSON.stringify(step.rememberSelectionRow);
    return `{ const s = await status(); const row = s.selection && s.selection.rows ? s.selection.rows.find(function (item) { return item.key === ${key}; }) : null; remembered[${key}] = row ? row.value : null; }`;
  }
  if (step.assert !== undefined) {
    return `await record(${JSON.stringify(step.assert)});`;
  }
  throw new Error(`unknown native step: ${JSON.stringify(step)}`);
}

function generateScript(spec) {
  const steps = spec.native.steps.map(generateStep).join('\n        ');
  return `(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  var results = box.results = [];
  var baseEntity = null;
  var baseScale = null;
  var remembered = {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function invoke(name, args) { return window.__TAURI_INTERNALS__.invoke(name, args); }
  function status() { return invoke('cad_status'); }
  function setCommand(text) {
    var input = document.querySelector('#cad-command');
    if (!input) throw new Error('no #cad-command');
    input.focus();
    var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    setter.call(input, text);
    input.dispatchEvent(new Event('input', { bubbles: true }));
  }
  async function typeLine(text) {
    setCommand(text);
    await sleep(80);
    var input = document.querySelector('#cad-command');
    input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', code: 'Enter', bubbles: true, cancelable: true }));
  }
  async function key(name) {
    var el = document.querySelector('.native-input');
    if (el) el.focus();
    window.dispatchEvent(new KeyboardEvent('keydown', { key: name, code: name, bubbles: true, cancelable: true }));
  }
  async function pointer(fx, fy, kind) {
    var el = document.querySelector('.native-input');
    if (!el) throw new Error('no .native-input');
    var r = el.getBoundingClientRect();
    var x = r.left + r.width * fx;
    var y = r.top + r.height * fy;
    el.setPointerCapture = function () {};
    el.hasPointerCapture = function () { return false; };
    el.releasePointerCapture = function () {};
    var base = { pointerId: 1, pointerType: 'mouse', isPrimary: true, clientX: x, clientY: y, bubbles: true, cancelable: true };
    if (kind === 'move') {
      el.dispatchEvent(new PointerEvent('pointermove', Object.assign({}, base, { button: -1, buttons: 0 })));
      return;
    }
    el.dispatchEvent(new PointerEvent('pointermove', Object.assign({}, base, { button: -1, buttons: 0 })));
    el.dispatchEvent(new PointerEvent('pointerdown', Object.assign({}, base, { button: 0, buttons: 1 })));
    el.dispatchEvent(new PointerEvent('pointerup', Object.assign({}, base, { button: 0, buttons: 0 })));
  }
  function statusPath(value, path) {
    return path.split('.').reduce(function (current, key) { return current == null ? undefined : current[key]; }, value);
  }
  function promptText() {
    var parts = [];
    for (const selector of ['.statusbar__tool', '[data-tool-prompt]', '.statusbar__coords']) {
      document.querySelectorAll(selector).forEach(function (node) {
        var text = (node.innerText || node.textContent || '').trim();
        if (text) parts.push(text);
      });
    }
    return parts.join('\\n');
  }
  async function record(a) {
    var s = await status();
    var tool = s.tool;
    var points = tool ? tool.points : null;
    var checks = [];
    function add(id, ok, observed) { checks.push({ id: id, ok: !!ok, observed: observed }); }
    if (a.toolKey !== undefined) add('toolKey', tool && tool.key === a.toolKey, tool && tool.key);
    if (a.toolNull !== undefined) add('toolNull', (tool == null) === a.toolNull, tool && tool.key);
    if (a.points !== undefined) add('points', points === a.points, points);
    if (a.pointsMin !== undefined) add('pointsMin', points !== null && points >= a.pointsMin, points);
    if (a.entityDeltaMin !== undefined) add('entityDeltaMin', s.entityCount - baseEntity >= a.entityDeltaMin, { before: baseEntity, after: s.entityCount });
    if (a.entityDeltaMax !== undefined) add('entityDeltaMax', s.entityCount - baseEntity <= a.entityDeltaMax, { before: baseEntity, after: s.entityCount });
    if (a.entityDeltaExact !== undefined) add('entityDeltaExact', s.entityCount - baseEntity === a.entityDeltaExact, { before: baseEntity, after: s.entityCount });
    if (a.promptContainsAny !== undefined) {
      var text = promptText();
      var found = a.promptContainsAny.filter(function (needle) { return text.toLowerCase().includes(String(needle).toLowerCase()); });
      add('promptContainsAny', found.length > 0, { text: text, found: found });
    }
    if (a.coordsNotPlaceholder !== undefined) {
      var coords = document.querySelector('.statusbar__coords') ? document.querySelector('.statusbar__coords').innerText : '';
      add('coordsNotPlaceholder', a.coordsNotPlaceholder ? !coords.includes('\\u2014') && coords.trim().length > 0 : true, coords);
    }
    if (a.selectionCount !== undefined) add('selectionCount', s.selection && s.selection.count === a.selectionCount, s.selection && s.selection.count);
    if (a.groupCount !== undefined) add('groupCount', Array.isArray(s.groups) && s.groups.length === a.groupCount, s.groups);
    if (a.statusLength !== undefined) {
      Object.keys(a.statusLength).forEach(function (path) {
        var actual = statusPath(s, path);
        add('statusLength:' + path, Array.isArray(actual) && actual.length === a.statusLength[path], actual && actual.length);
      });
    }
    if (a.statusEquals !== undefined) {
      Object.keys(a.statusEquals).forEach(function (path) {
        var actual = statusPath(s, path);
        add('statusEquals:' + path, JSON.stringify(actual) === JSON.stringify(a.statusEquals[path]), actual);
      });
    }
    if (a.selectionRowEquals !== undefined) {
      var row = s.selection && s.selection.rows ? s.selection.rows.find(function (item) { return item.key === a.selectionRowEquals.key; }) : null;
      add('selectionRowEquals', row && String(row.value) === String(a.selectionRowEquals.value), row);
    }
    if (a.selectionRowChangedFrom !== undefined) {
      var changed = s.selection && s.selection.rows ? s.selection.rows.find(function (item) { return item.key === a.selectionRowChangedFrom; }) : null;
      var prior = remembered[a.selectionRowChangedFrom];
      add('selectionRowChangedFrom', changed && prior !== undefined && prior !== null && String(changed.value) !== String(prior), { before: prior, after: changed && changed.value });
    }
    if (a.cameraScaleChanged !== undefined) {
      var scale = s.camera && s.camera.scale;
      add('cameraScaleChanged', a.cameraScaleChanged ? scale !== baseScale : true, { before: baseScale, after: scale });
    }
    if (a.noError !== undefined) add('noError', a.noError ? s.error == null : true, s.error);
    if (a.settingsEquals !== undefined) {
      var settingsAnswer = await invoke('cad_settings');
      var settings = settingsAnswer && typeof settingsAnswer === 'object' ? settingsAnswer : null;
      Object.keys(a.settingsEquals).forEach(function (key) {
        add('settingsEquals:' + key, settings !== null && JSON.stringify(settings[key]) === JSON.stringify(a.settingsEquals[key]), settings ? settings[key] : null);
      });
    }
    if (a.layerEquals !== undefined || a.layerCount !== undefined || a.layerAbsent !== undefined) {
      var layersAnswer = await invoke('cad_layers');
      var layers = layersAnswer && layersAnswer.layers ? layersAnswer.layers : null;
      if (a.layerCount !== undefined) add('layerCount', Array.isArray(layers) && layers.length === a.layerCount, layers && layers.length);
      (a.layerAbsent || []).forEach(function (name) {
        add('layerAbsent:' + name, Array.isArray(layers) && !layers.some(function (item) { return item.name === name; }), name);
      });
      Object.keys(a.layerEquals || {}).forEach(function (name) {
        var row = layers ? layers.find(function (item) { return item.name === name; }) : null;
        var expected = a.layerEquals[name] || {};
        var ok = row !== null;
        Object.keys(expected).forEach(function (key) {
          if (JSON.stringify(row ? row[key] : null) !== JSON.stringify(expected[key])) ok = false;
        });
        add('layerEquals:' + name, ok, row);
      });
    }
    results.push({ assert: a, ok: checks.every(function (c) { return c.ok; }), checks: checks });
  }
  (async function () {
    try {
      var initial = await status();
      baseEntity = initial.entityCount;
      baseScale = initial.camera && initial.camera.scale;
      ${steps}
      box.finished = true;
    } catch (error) {
      box.error = String(error && error.stack || error);
    }
  })();
  return 'native-conformance-started';
})()`;
}

function generateVisualScript(spec) {
  const visual = spec.native.visual;
  const command = visual.command ?? spec.id;
  return `(function () {
  var box = window.__yacr_cad_script = window.__yacr_cad_script || {};
  function sleep(ms) { return new Promise(function (resolve) { setTimeout(resolve, ms); }); }
  function setCommand(text) {
    var input = document.querySelector('#cad-command');
    if (!input) throw new Error('no #cad-command');
    input.focus();
    var setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    setter.call(input, text);
    input.dispatchEvent(new Event('input', { bubbles: true }));
    input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', code: 'Enter', bubbles: true, cancelable: true }));
  }
  function pointer(fx, fy, kind) {
    var el = document.querySelector('.native-input');
    if (!el) throw new Error('no .native-input');
    var r = el.getBoundingClientRect();
    var x = r.left + r.width * fx;
    var y = r.top + r.height * fy;
    el.setPointerCapture = function () {};
    el.hasPointerCapture = function () { return false; };
    el.releasePointerCapture = function () {};
    var base = { pointerId: 1, pointerType: 'mouse', isPrimary: true, clientX: x, clientY: y, bubbles: true, cancelable: true };
    el.dispatchEvent(new PointerEvent('pointermove', Object.assign({}, base, { button: -1, buttons: 0 })));
    if (kind === 'click') {
      el.dispatchEvent(new PointerEvent('pointerdown', Object.assign({}, base, { button: 0, buttons: 1 })));
      el.dispatchEvent(new PointerEvent('pointerup', Object.assign({}, base, { button: 0, buttons: 0 })));
    }
  }
  (async function () {
    try {
      setCommand(${JSON.stringify(command)});
      await sleep(700);
      pointer(${visual.first[0]}, ${visual.first[1]}, 'click');
      await sleep(400);
      pointer(${visual.second[0]}, ${visual.second[1]}, 'move');
      await sleep(200);
      box.ready = true;
    } catch (error) {
      box.error = String(error && error.stack || error);
    }
  })();
  return 'native-visual-started';
})()`;
}

function runVisual(options, spec, scriptPath, logPath, capturePath) {
  return new Promise(resolve => {
    const out = fs.openSync(logPath, 'w');
    const child = spawn(options.binary, ['--open', options.fixture], {
      cwd: REPO_ROOT,
      env: {
        ...process.env,
        WAYLAND_DISPLAY: options.waylandDisplay,
        XDG_RUNTIME_DIR: options.xdgRuntimeDir,
        GDK_BACKEND: 'wayland',
        YACR_PROBE_CAD_SCRIPT_FILE: scriptPath,
        YACR_PROBE_CAD_SCRIPT_AT: String(options.at),
        YACR_PROBE_CAD_SCRIPT_READBACK: '2',
        YACR_PROBE_CAPTURE_FULL: capturePath,
        YACR_PROBE_CAPTURE_FULL_AT: String(options.at + 4),
        YACR_PROBE_CAPTURE_FULL_EXIT: '1',
      },
      stdio: ['ignore', out, out],
    });
    const limit = setTimeout(() => child.kill('SIGKILL'), options.timeout * 1000);
    child.on('exit', code => {
      clearTimeout(limit);
      fs.closeSync(out);
      resolve(code);
    });
    child.on('error', error => {
      clearTimeout(limit);
      fs.closeSync(out);
      fs.appendFileSync(logPath, `spawn error: ${error.message}\n`);
      resolve(-1);
    });
  });
}

function runApp(options, spec, scriptPath, logPath) {
  return new Promise(resolve => {
    const out = fs.openSync(logPath, 'w');
    const child = spawn(options.binary, ['--open', options.fixture], {
      cwd: REPO_ROOT,
      env: {
        ...process.env,
        WAYLAND_DISPLAY: options.waylandDisplay,
        XDG_RUNTIME_DIR: options.xdgRuntimeDir,
        GDK_BACKEND: 'wayland',
        YACR_PROBE_CAD_SCRIPT_FILE: scriptPath,
        YACR_PROBE_CAD_SCRIPT_AT: String(options.at),
        YACR_PROBE_CAD_SCRIPT_READBACK: String(options.readback),
      },
      stdio: ['ignore', out, out],
    });
    const limit = setTimeout(() => {
      child.kill('SIGKILL');
    }, options.timeout * 1000);
    child.on('exit', code => {
      clearTimeout(limit);
      fs.closeSync(out);
      resolve(code);
    });
    child.on('error', error => {
      clearTimeout(limit);
      fs.closeSync(out);
      fs.appendFileSync(logPath, `spawn error: ${error.message}\n`);
      resolve(-1);
    });
  });
}

function parseReadback(logPath) {
  const text = fs.readFileSync(logPath, 'utf8');
  const matches = [...text.matchAll(/\[probe\] cad script: t=\d+s window\.__yacr_cad_script -> (\{.*\})$/gm)];
  if (matches.length === 0) return { payload: null, log: text };
  const raw = matches[matches.length - 1][1];
  try {
    return { payload: JSON.parse(raw), log: text };
  } catch (error) {
    return { payload: null, log: text, parseError: String(error) };
  }
}

async function main() {
  const options = parseArgs(process.argv.slice(2));
  const specs = nativeSpecs(options.specs);
  if (options.list) {
    for (const spec of specs) console.log(`${spec.id}: ${spec.native.steps.length} step(s)`);
    return 0;
  }
  if (specs.length === 0) throw new Error('no selected spec has a native scenario');
  if (!options.waylandDisplay || !options.xdgRuntimeDir) {
    console.error('[native-conformance] native Wayland is required: set WAYLAND_DISPLAY and XDG_RUNTIME_DIR (no X11 fallback)');
    return 2;
  }
  if (!fs.existsSync(options.binary)) throw new Error(`binary not found: ${options.binary} (build it first)`);
  if (!fs.existsSync(options.fixture)) throw new Error(`fixture not found: ${options.fixture}`);
  const evidence = options.evidence ?? path.join('/tmp/opencode', `yacr-native-conformance-${Date.now()}`);
  fs.mkdirSync(evidence, { recursive: true });

  const report = {
    generatedAt: new Date().toISOString(),
    carrier: 'native-below (Linux Wayland, real Tauri/WebKitGTK + native CAD session)',
    input: 'synthetic IPC/DOM pointer events through YACR_PROBE_CAD_SCRIPT_FILE (not a real mouse)',
    binary: path.relative(REPO_ROOT, options.binary),
    fixture: path.relative(REPO_ROOT, options.fixture),
    specs: [],
  };
  for (const spec of specs) {
    const scriptPath = path.join(evidence, `${spec.id.toLowerCase()}.js`);
    const logPath = path.join(evidence, `${spec.id.toLowerCase()}.log`);
    fs.writeFileSync(scriptPath, generateScript(spec));
    console.log(`[native-conformance] ${spec.id}: running`);
    const code = await runApp(options, spec, scriptPath, logPath);
    const { payload, parseError } = parseReadback(logPath);
    const requirements = [];
    if (payload === null) {
      requirements.push({
        id: `${spec.id.toLowerCase()}.native`,
        status: 'blocked',
        error: parseError ?? 'no [probe] cad script read-back in the log',
        evidence: { script: path.basename(scriptPath), log: path.basename(logPath) },
      });
    } else {
      const rows = Array.isArray(payload.results) ? payload.results : [];
      for (let index = 0; index < rows.length; index += 1) {
        const row = rows[index];
        requirements.push({
          id: `${spec.id.toLowerCase()}.native.${index + 1}`,
          status: row.ok ? 'pass' : 'fail',
          assert: row.assert,
          checks: row.checks,
          evidence: { script: path.basename(scriptPath), log: path.basename(logPath) },
        });
      }
      if (requirements.length === 0) {
        requirements.push({
          id: `${spec.id.toLowerCase()}.native`,
          status: 'blocked',
          error: payload.error ?? 'the scenario produced no assertions',
          evidence: { script: path.basename(scriptPath), log: path.basename(logPath) },
        });
      }
      if (payload.error) {
        requirements.push({ id: `${spec.id.toLowerCase()}.native.error`, status: 'fail', error: payload.error });
      }
    }
    if (spec.native.visual !== undefined) {
      const visualScript = path.join(evidence, `${spec.id.toLowerCase()}-visual.js`);
      const visualLog = path.join(evidence, `${spec.id.toLowerCase()}-visual.log`);
      const capturePath = path.join(evidence, `${spec.id.toLowerCase()}-preview.png`);
      fs.writeFileSync(visualScript, generateVisualScript(spec));
      const visualCode = await runVisual(options, spec, visualScript, visualLog, capturePath);
      if (!fs.existsSync(capturePath)) {
        requirements.push({
          id: `${spec.id.toLowerCase()}.native.preview`,
          status: 'blocked',
          error: `no cad_capture_full PNG (exit ${visualCode}); see ${visualLog}`,
          evidence: { script: visualScript, log: visualLog },
        });
      } else {
        try {
          const analysis = analyzeCapture(capturePath);
          const minPixels = Number.isFinite(spec.native.visual.minPreviewPixels)
            ? spec.native.visual.minPreviewPixels
            : 100;
          const visible = analysis.preview >= minPixels;
          requirements.push({
            id: `${spec.id.toLowerCase()}.native.preview`,
            status: visible ? 'pass' : 'fail',
            checks: [{ id: 'previewPixels', ok: visible, observed: analysis }],
            evidence: { script: path.basename(visualScript), log: path.basename(visualLog), capture: path.basename(capturePath) },
          });
          if (spec.native.visual.requireRed === true) {
            const red = analysis.redShare >= 0.55;
            requirements.push({
              id: `${spec.id.toLowerCase()}.native.preview.red`,
              status: red ? 'pass' : 'fail',
              checks: [{
                id: 'redShare',
                ok: red,
                observed: { redShare: analysis.redShare, red: analysis.red, magenta: analysis.magenta, mean: analysis.mean },
              }],
              evidence: { capture: path.basename(capturePath) },
            });
          }
        } catch (error) {
          requirements.push({
            id: `${spec.id.toLowerCase()}.native.preview`,
            status: 'blocked',
            error: `capture decode failed: ${error.message}`,
            evidence: { capture: path.basename(capturePath) },
          });
        }
      }
    }
    report.specs.push({
      id: spec.id,
      displayName: spec.displayName,
      official: spec.official,
      exitCode: code,
      requirements,
    });
    for (const requirement of requirements) {
      if (requirement.status !== 'pass') console.log(`  ${requirement.status.toUpperCase()} ${requirement.id}: ${requirement.error ?? JSON.stringify(requirement.checks ?? null)}`);
    }
  }

  if (options.updateStatus) {
    fs.mkdirSync(path.dirname(NATIVE_STATUS_PATH), { recursive: true });
    const nativeJson = NATIVE_STATUS_PATH.replace(/\.md$/, '.json');
    // A subset run updates only those scenarios; the other rows stay in place.
    let outgoing = report;
    if (options.specs.length > 0 && fs.existsSync(nativeJson)) {
      const previous = JSON.parse(fs.readFileSync(nativeJson, 'utf8'));
      const byId = new Map((previous.specs ?? []).map(spec => [spec.id, spec]));
      for (const spec of report.specs) byId.set(spec.id, spec);
      const onDisk = new Set(nativeSpecs([]).map(spec => spec.id));
      outgoing = {
        ...report,
        specs: [...byId.values()]
          .filter(spec => onDisk.has(spec.id))
          .sort((left, right) => String(left.id).localeCompare(String(right.id))),
      };
    }
    fs.writeFileSync(NATIVE_STATUS_PATH, renderNativeMarkdown(outgoing));
    fs.writeFileSync(nativeJson, `${JSON.stringify(outgoing, null, 2)}\n`);
  }
  const jsonPath = options.evidence ? path.join(evidence, 'native-conformance.json') : null;
  if (jsonPath) fs.writeFileSync(jsonPath, `${JSON.stringify(report, null, 2)}\n`);

  let failed = 0;
  let blocked = 0;
  for (const spec of report.specs) {
    for (const requirement of spec.requirements) {
      if (requirement.status === 'fail') failed += 1;
      if (requirement.status === 'blocked') blocked += 1;
    }
  }
  console.log(`[native-conformance] evidence: ${evidence}`);
  if (failed > 0) return 1;
  if (blocked > 0) return 2;
  return 0;
}

main()
  .then(code => { process.exitCode = code; })
  .catch(error => {
    console.error(`[native-conformance] ${error.stack ?? error.message}`);
    process.exitCode = 2;
  });
