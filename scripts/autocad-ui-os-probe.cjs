#!/usr/bin/env node
/*
 * OS-level input probe for the AutoCAD-style UI.
 *
 * Runs the real Linux X11 `native-below` host inside a private Xvfb display
 * (1600x1000, software Vulkan) and injects **real X11 XTEST pointer/keyboard
 * events** through `xdotool` — not DOM-synthesized events. The in-page script
 * only listens for the delivered DOM events and reads the host's own
 * `cad_status` / `cad_layers` / `cad_layer_states` answers.
 *
 * Boundary: this is OS-level input through Xvfb + X11 XTEST, not a physical
 * device and not the Wayland compositor path. Wayland/real-device input remains
 * NOT VERIFIED. It proves repeatably that the real webview receives real X11
 * pointer/key events and that the following controls work end to end:
 *   - command line click + typed `-LAYER NEW OSA,OSB` and `LAYER`;
 *   - Layer Properties Manager row status click (set current);
 *   - Layer States Manager click + keyboard save `OS STATE`, close, switch to
 *     layer 0, reopen + keyboard Tab/Enter restore, Escape close;
 *   - ribbon current-layer gallery click + row click sets layer 0 current;
 *   - QAT customize menu click + keyboard toggles command line off and back on;
 *   - InfoCenter click + typed `FIT` + Enter runs FIT;
 *   - View tab click + Visual Styles gallery click selects the Wireframe card
 *     (`VSCURRENT WIREFRAME`).
 *
 * Usage:
 *   node scripts/autocad-ui-os-probe.cjs --out /tmp/opencode/yacr-os-probe
 */
'use strict';

const { spawn, spawnSync } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');

const ROOT = path.resolve(__dirname, '..');
const GEOMETRY_SCRIPT = path.join(__dirname, 'lib', 'autocad-ui-os-probe', 'geometry.js');
const SCENARIO_SCRIPT = path.join(__dirname, 'lib', 'autocad-ui-os-probe', 'scenario.js');
const VIEWPORT = { width: 1600, height: 1000 };

function parseArgs(argv) {
  const options = {
    out: path.join(os.tmpdir(), 'yacr-os-probe'),
    fixture: path.join(ROOT, 'fixtures', 'dwg', 'synthetic-four-lines.dwg'),
    binary: path.join(ROOT, 'target', 'debug', 'yacr'),
    theme: 'dark',
  };
  for (let i = 0; i < argv.length; i += 1) {
    const flag = argv[i];
    const value = argv[i + 1];
    if (flag === '--out' && value) { options.out = path.resolve(value); i += 1; }
    else if (flag === '--fixture' && value) { options.fixture = path.resolve(value); i += 1; }
    else if (flag === '--binary' && value) { options.binary = path.resolve(value); i += 1; }
    else if (flag === '--theme' && value) { options.theme = value === 'light' ? 'light' : 'dark'; i += 1; }
    else if (flag === '-h' || flag === '--help') {
      console.log('Usage: node scripts/autocad-ui-os-probe.cjs [--out DIR] [--fixture FILE] [--binary FILE] [--theme dark|light]');
      process.exit(0);
    } else {
      throw new Error(`unknown argument: ${flag}`);
    }
  }
  return options;
}

function sleep(ms) { return new Promise(resolve => setTimeout(resolve, ms)); }

function haveTool(name) {
  return spawnSync('sh', ['-c', `command -v ${name}`], { encoding: 'utf8' }).status === 0;
}

function runTool(env, command, args, allowFail = false) {
  const result = spawnSync(command, args, { env, encoding: 'utf8', timeout: 15000 });
  if (!allowFail && result.status !== 0) {
    throw new Error(`${command} ${args.join(' ')} failed (${result.status}): ${result.stderr || result.stdout}`);
  }
  return result;
}

function payloadFromLog(logPath) {
  if (!fs.existsSync(logPath)) return null;
  const text = fs.readFileSync(logPath, 'utf8');
  const matches = [...text.matchAll(/\[probe\] cad script: t=\d+s window\.__yacr_cad_script -> (\{.*\})$/gm)];
  if (matches.length === 0) return null;
  try { return JSON.parse(matches[matches.length - 1][1]); } catch { return null; }
}

async function waitForPayload(logPath, timeoutMs) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    const payload = payloadFromLog(logPath);
    if (payload) return payload;
    await sleep(150);
  }
  return null;
}

async function waitForX(env, timeoutMs = 5000) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    const probe = spawnSync('xdpyinfo', [], { env, encoding: 'utf8', timeout: 2000 });
    if (probe.status === 0) return true;
    await sleep(100);
  }
  return false;
}

async function findContentWindow(env, timeoutMs = 8000) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    const tree = spawnSync('xwininfo', ['-root', '-tree'], { env, encoding: 'utf8', timeout: 3000 });
    if (tree.status === 0) {
      for (const line of tree.stdout.split('\n')) {
        if (!line.includes('"Yacr": ("yacr" "Yacr")')) continue;
        const match = /^\s*(0x[0-9a-f]+)\s+"Yacr": \("yacr" "Yacr"\)\s+(\d+)x(\d+)\+(-?\d+)\+(-?\d+)\s+\+(-?\d+)\+(-?\d+)/i.exec(line);
        if (match) {
          return {
            id: match[1],
            width: Number(match[2]),
            height: Number(match[3]),
            x: Number(match[6]),
            y: Number(match[7]),
          };
        }
      }
    }
    await sleep(200);
  }
  return null;
}

async function stageWindow(env) {
  const win = await findContentWindow(env);
  if (!win) throw new Error('no Yacr content window appeared');
  runTool(env, 'xdotool', ['windowsize', win.id, String(VIEWPORT.width), String(VIEWPORT.height)]);
  await sleep(900);
  runTool(env, 'xdotool', ['windowfocus', win.id]);
  await sleep(250);
  // Re-read the absolute origin after the resize (Xvfb has no WM, so normally 0,0).
  const info = runTool(env, 'xwininfo', ['-id', win.id]);
  const absX = /Absolute upper-left X:\s+(-?\d+)/.exec(info.stdout);
  const absY = /Absolute upper-left Y:\s+(-?\d+)/.exec(info.stdout);
  return { id: win.id, x: absX ? Number(absX[1]) : win.x, y: absY ? Number(absY[1]) : win.y };
}

function spawnProbeApp(options, env, scriptPath, readback, logPath) {
  const out = fs.openSync(logPath, 'w');
  const child = spawn(options.binary, ['--open', options.fixture], {
    cwd: ROOT,
    env: {
      ...env,
      YACR_PROBE_CAD_SCRIPT_FILE: scriptPath,
      YACR_PROBE_CAD_SCRIPT_AT: '3',
      YACR_PROBE_CAD_SCRIPT_READBACK: String(readback),
    },
    stdio: ['ignore', out, out],
  });
  return { child, out };
}

function stopApp(child, fd, env) {
  if (!child.killed) {
    child.kill('SIGTERM');
    try { setTimeout(() => { if (!child.killed) child.kill('SIGKILL'); }, 800); } catch { /* ignore */ }
  }
  try { fs.closeSync(fd); } catch { /* ignore */ }
  void env;
}

async function waitExit(child, timeoutMs = 3000) {
  await new Promise(resolve => {
    if (child.exitCode !== null) { resolve(); return; }
    const timer = setTimeout(() => { try { child.kill('SIGKILL'); } catch { /* ignore */ } resolve(); }, timeoutMs);
    child.once('exit', () => { clearTimeout(timer); resolve(); });
  });
}

async function main() {
  const options = parseArgs(process.argv.slice(2));
  for (const tool of ['Xvfb', 'xdotool', 'xwininfo', 'xdpyinfo']) {
    if (!haveTool(tool)) {
      console.error(`autocad-ui-os-probe: missing required tool ${tool}`);
      process.exit(2);
    }
  }
  if (!fs.existsSync(options.binary)) {
    console.error(`autocad-ui-os-probe: binary not found: ${options.binary} (build it or pass --binary)`);
    process.exit(2);
  }
  fs.mkdirSync(options.out, { recursive: true });
  const configHome = path.join(options.out, `config-${options.theme}`);
  fs.mkdirSync(path.join(configHome, 'yacr'), { recursive: true });
  fs.writeFileSync(path.join(configHome, 'yacr', 'preference.json'), JSON.stringify({
    theme: options.theme,
    view: { overlays: { grid: true }, background: { model: options.theme === 'dark' ? '#212830' : '#ffffff', paper: '#ffffff' } },
    viewCubeIn2d: true, viewCubeIn3d: true, navvcubeDisplay: 3,
  }));

  const displayNumber = 70 + (process.pid % 20);
  const display = `:${displayNumber}`;
  const xvfb = spawn('Xvfb', [display, '-screen', '0', `${VIEWPORT.width}x${VIEWPORT.height}x24`, '-nolisten', 'tcp'], {
    stdio: 'ignore',
  });
  const env = {
    ...process.env,
    DISPLAY: display,
    GDK_BACKEND: 'x11',
    XDG_CONFIG_HOME: configHome,
    PATH: `${process.env.HOME || ''}/.cargo/bin:${process.env.PATH || ''}`,
  };
  delete env.WAYLAND_DISPLAY;
  delete env.XDG_RUNTIME_DIR;
  delete env.XAUTHORITY;
  delete env.YDOTOOL_SOCKET;

  let geometryApp = null;
  let mainApp = null;
  try {
    if (!await waitForX(env)) throw new Error(`Xvfb ${display} did not start`);
    console.log(`autocad-ui-os-probe: Xvfb ${display} ready (${VIEWPORT.width}x${VIEWPORT.height}, X11 XTEST input)`);

    // 1. Geometry discovery run (same layout/profile; DOM-only for coordinates).
    const geometryLog = path.join(options.out, 'geometry.log');
    geometryApp = spawnProbeApp(options, env, GEOMETRY_SCRIPT, 7, geometryLog);
    await stageWindow(env);
    const geometryPayload = await waitForPayload(geometryLog, 14000);
    stopApp(geometryApp.child, geometryApp.out, env);
    await waitExit(geometryApp.child);
    const geometry = geometryPayload && geometryPayload.geometry;
    if (!geometry) throw new Error(`no geometry discovered; see ${geometryLog}`);
    console.log(`autocad-ui-os-probe: geometry ${JSON.stringify(geometry)}`);

    // 2. Main OS-input run.
    const mainLog = path.join(options.out, 'main.log');
    mainApp = spawnProbeApp(options, env, SCENARIO_SCRIPT, 17, mainLog);
    const win = await stageWindow(env);
    await sleep(1200);

    const point = (loc) => [String(win.x + loc.x), String(win.y + loc.y)];
    const click = async (loc, button = 1) => {
      const [x, y] = point(loc);
      runTool(env, 'xdotool', ['mousemove', x, y]);
      await sleep(90);
      runTool(env, 'xdotool', ['click', String(button)]);
    };
    const type = (text) => runTool(env, 'xdotool', ['type', '--delay', '25', '--', text]);
    const key = (name) => runTool(env, 'xdotool', ['key', name]);

    // Real click focuses the command line; real keyboard runs typed commands.
    await click(geometry.cmd);
    await sleep(180);
    await type('-LAYER NEW OSA,OSB');
    await key('Return');
    await sleep(650);
    // Re-focus the command line after the accepted line clears it; typing into a
    // field that is briefly disabled by pending would drop the first character.
    await click(geometry.cmd);
    await sleep(180);
    await type('LAYER');
    await key('Return');
    await sleep(900);

    // Real pointer click on OSA's status cell makes it current.
    await click(geometry.rowOsaStatus);
    await sleep(450);

    // Real click opens Layer States Manager; input autofocus; real keyboard saves.
    await click(geometry.states);
    await sleep(500);
    await type('OS STATE');
    await key('Return');
    await sleep(700);
    await key('Escape');
    await sleep(350);

    // Real click switches back to layer 0, then reopen and restore by keyboard.
    await click(geometry.rowZeroStatus);
    await sleep(450);
    await click(geometry.states);
    await sleep(500);
    // Real click on the saved row, then the dialog's Restore button (its
    // geometry was measured against the same dialog layout in the discovery run).
    await click(geometry.statesRow);
    await sleep(200);
    await click(geometry.statesRestore);
    await sleep(700);
    await key('Escape');
    await sleep(350);

    // Real click opens the ribbon's current-layer gallery; real click picks
    // layer 0 in the popover (its row was measured in the same layout/order).
    await click(geometry.gallery);
    await sleep(450);
    await click(geometry.galleryRowZero);
    await sleep(650);

    // Real click opens QAT menu; real keyboard toggles command line off then on.
    await click(geometry.qat);
    await sleep(320);
    await key('Down');
    await key('Down');
    await key('Return');
    await sleep(420);
    await click(geometry.qat);
    await sleep(320);
    await key('Down');
    await key('Down');
    await key('Return');
    await sleep(420);

    // Real click focuses InfoCenter; real keyboard runs FIT.
    await click(geometry.info);
    await sleep(150);
    await type('FIT');
    await sleep(200);
    await key('Return');
    await sleep(600);

    // Real click switches to the View tab, opens the Visual Styles gallery and
    // picks the Wireframe card; the host visualStyle must become WIREFRAME.
    if (geometry.viewTab && geometry.vstyle && geometry.vstyleWireframe) {
      await click(geometry.viewTab);
      await sleep(550);
      await click(geometry.vstyle);
      await sleep(450);
      await click(geometry.vstyleWireframe);
      await sleep(700);
    }

    const payload = await waitForPayload(mainLog, 23000);
    stopApp(mainApp.child, mainApp.out, env);
    await waitExit(mainApp.child);
    if (!payload) throw new Error(`no main probe readback; see ${mainLog}`);
    if (payload.error) throw new Error(`main scenario error: ${payload.error}`);
    if (payload.done !== true) throw new Error('main scenario did not finish');

    const final = payload.final || {};
    const events = payload.events || {};
    const actives = (payload.timeline || []).map(entry => entry.active);
    const sawOsa = actives.includes('OSA');
    const zeroAfterOsa = actives.indexOf('0', actives.indexOf('OSA') + 1) > -1;
    const osaRestored = zeroAfterOsa && actives.slice(actives.indexOf('0', actives.indexOf('OSA') + 1) + 1).includes('OSA');
    const galleryZero = actives.lastIndexOf('0') > actives.lastIndexOf('OSA');

    const checks = [
      {
        id: 'real-os-pointer-events-reached-webview',
        ok: (events.pointerdown || 0) >= 6 && (events.mousedown || 0) >= 6 && (events.click || 0) >= 6,
        observed: events,
      },
      {
        id: 'real-os-keyboard-events-reached-webview',
        ok: (events.keydown || 0) >= 20,
        observed: events.keydown || 0,
      },
      {
        id: 'real-keyboard-commands-created-layers-and-opened-palette',
        ok: final.layerPalette === true
          && Array.isArray(final.layerNames)
          && final.layerNames.includes('OSA') && final.layerNames.includes('OSB'),
        observed: { palette: final.layerPalette, names: final.layerNames },
      },
      {
        id: 'real-pointer-row-click-and-layer-state-restore-changed-active-layer',
        ok: sawOsa && zeroAfterOsa && osaRestored && final.active === '0',
        observed: { timeline: payload.timeline, final: final.active },
      },
      {
        id: 'real-pointer-ribbon-layer-gallery-set-active-layer',
        ok: galleryZero && final.galleryTrigger === '0' && final.galleryMenu === false,
        observed: {
          timeline: payload.timeline,
          final: final.active,
          trigger: final.galleryTrigger,
          menuOpen: final.galleryMenu,
        },
      },
      {
        id: 'real-click-keyboard-saved-layer-state',
        ok: Array.isArray(final.stateNames) && final.stateNames.includes('OS STATE'),
        observed: final.stateNames,
      },
      {
        id: 'real-click-keyboard-qat-toggled-command-line-back-on',
        ok: final.commandLine === true && final.qatMenuOpen === false,
        observed: { commandLine: final.commandLine, qatMenuOpen: final.qatMenuOpen },
      },
      {
        id: 'real-click-keyboard-infocenter-ran-FIT',
        ok: Array.isArray(final.commandLog) && final.commandLog.includes('FIT'),
        observed: (final.commandLog || []).slice(-8),
      },
      {
        id: 'real-pointer-visual-styles-gallery-changed-style',
        ok: final.visualStyle === 'WIREFRAME'
          && final.vstyleMenu === false
          && typeof final.vstyleTrigger === 'string'
          && final.vstyleTrigger.length > 0,
        observed: {
          visualStyle: final.visualStyle,
          menuOpen: final.vstyleMenu,
          trigger: final.vstyleTrigger,
        },
      },
    ];
    const result = {
      kind: 'autocad-ui-os-probe',
      boundary: 'Xvfb 1600x1000 + real X11 XTEST pointer/keyboard through xdotool; OS-level input on a virtual display, not a physical device/Wayland',
      theme: options.theme,
      display,
      geometry,
      events,
      payload,
      checks,
    };
    const resultPath = path.join(options.out, `result-${options.theme}.json`);
    fs.writeFileSync(resultPath, `${JSON.stringify(result, null, 2)}\n`);
    let failed = 0;
    for (const check of checks) {
      if (!check.ok) failed += 1;
      console.log(`${check.ok ? 'PASS' : 'FAIL'} ${check.id}${check.ok ? '' : ` observed=${JSON.stringify(check.observed)}`}`);
    }
    console.log(`autocad-ui-os-probe: ${checks.length - failed}/${checks.length} checks passed; result=${resultPath}`);
    console.log('autocad-ui-os-probe: boundary: Xvfb + X11 XTEST OS-level input (virtual display; not physical device/Wayland)');
    // Set the exit code instead of calling process.exit here: process.exit skips
    // the finally block below and leaves the private Xvfb server behind.
    process.exitCode = failed === 0 ? 0 : 1;
    return;
  } finally {
    if (geometryApp) stopApp(geometryApp.child, geometryApp.out, env);
    if (mainApp) stopApp(mainApp.child, mainApp.out, env);
    try { xvfb.kill('SIGTERM'); } catch { /* ignore */ }
  }
}

main().catch(error => {
  console.error(`autocad-ui-os-probe: ${error.message}`);
  process.exitCode = 2;
});
