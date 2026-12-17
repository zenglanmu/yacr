#!/usr/bin/env node
/*
 * Reproducible AutoCAD-style UI pointer/keyboard probe through the real host.
 *
 * Runs the real Linux `native-below` host via `scripts/capture-full.sh`, injects
 * `scripts/lib/autocad-ui-probe/scenario.js` through the project's
 * `YACR_PROBE_CAD_SCRIPT_FILE` driver, and parses the host read-back.
 *
 * Boundary: the scenario dispatches synthetic DOM PointerEvent/MouseEvent/
 * KeyboardEvent inside the real WebKitGTK WebView. It is **not** an OS-level
 * mouse/keyboard device, but it is repeatable, uses the real React chrome and
 * real host IPC (`cad_status`/`cad_layers`), and writes a real `cad_capture_full`
 * screenshot (never a system screenshot).
 *
 * Usage:
 *   WAYLAND_DISPLAY=wayland-0 XDG_RUNTIME_DIR=/run/user/1000 \
 *     node scripts/autocad-ui-probe.cjs --out /tmp/opencode/yacr-ui-probe
 *   node scripts/autocad-ui-probe.cjs --theme light --fixture fixtures/dwg/...
 */
'use strict';

const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');

const ROOT = path.resolve(__dirname, '..');
const SCENARIO = path.join(__dirname, 'lib', 'autocad-ui-probe', 'scenario.js');

function parseArgs(argv) {
  const options = {
    out: path.join(os.tmpdir(), 'yacr-autocad-ui-probe'),
    fixture: path.join(ROOT, 'fixtures', 'dwg', 'synthetic-four-lines.dwg'),
    theme: 'dark',
    at: 22,
    timeout: 80,
    waylandDisplay: process.env.WAYLAND_DISPLAY || 'wayland-0',
    xdgRuntimeDir: process.env.XDG_RUNTIME_DIR || `/run/user/${process.getuid?.() ?? 1000}`,
  };
  for (let i = 0; i < argv.length; i += 1) {
    const flag = argv[i];
    const value = argv[i + 1];
    if (flag === '--out' && value) { options.out = path.resolve(value); i += 1; }
    else if (flag === '--fixture' && value) { options.fixture = path.resolve(value); i += 1; }
    else if (flag === '--theme' && value) {
      if (value !== 'dark' && value !== 'light') throw new Error('--theme expects dark or light');
      options.theme = value; i += 1;
    } else if (flag === '--at' && value) { options.at = Number(value); i += 1; }
    else if (flag === '--timeout' && value) { options.timeout = Number(value); i += 1; }
    else if (flag === '--wayland-display' && value) { options.waylandDisplay = value; i += 1; }
    else if (flag === '--xdg-runtime-dir' && value) { options.xdgRuntimeDir = value; i += 1; }
    else if (flag === '-h' || flag === '--help') {
      console.log('Usage: node scripts/autocad-ui-probe.cjs [--out DIR] [--fixture FILE] [--theme dark|light] [--at SECONDS] [--timeout SECONDS]');
      process.exit(0);
    } else {
      throw new Error(`unknown argument: ${flag}`);
    }
  }
  if (!Number.isFinite(options.at) || options.at < 2) throw new Error('--at expects a number >= 2');
  if (!Number.isFinite(options.timeout) || options.timeout < 10) throw new Error('--timeout expects a number >= 10');
  return options;
}

function lastScriptPayload(logText) {
  const matches = [...logText.matchAll(/\[probe\] cad script: t=\d+s window\.__yacr_cad_script -> (\{.*\})$/gm)];
  if (matches.length === 0) return { payload: null };
  try {
    return { payload: JSON.parse(matches[matches.length - 1][1]) };
  } catch (error) {
    return { payload: null, parseError: String(error) };
  }
}

function main() {
  const options = parseArgs(process.argv.slice(2));
  fs.mkdirSync(options.out, { recursive: true });

  // Deterministic temp preference: never mutate the user's real config.
  const configHome = path.join(options.out, `config-${options.theme}`);
  fs.mkdirSync(path.join(configHome, 'yacr'), { recursive: true });
  fs.writeFileSync(path.join(configHome, 'yacr', 'preference.json'), JSON.stringify({
    theme: options.theme,
    view: {
      overlays: { grid: true },
      background: { model: options.theme === 'dark' ? '#212830' : '#ffffff', paper: '#ffffff' },
    },
    viewCubeIn2d: true,
    viewCubeIn3d: true,
    navvcubeDisplay: 3,
  }));

  const png = path.join(options.out, `ui-probe-${options.theme}.png`);
  const resultPath = path.join(options.out, `result-${options.theme}.json`);
  const logPath = png.replace(/\.png$/, '.log');

  const env = {
    ...process.env,
    PATH: `${process.env.HOME || ''}/.cargo/bin:${process.env.PATH || ''}`,
    WAYLAND_DISPLAY: options.waylandDisplay,
    XDG_RUNTIME_DIR: options.xdgRuntimeDir,
    XDG_CONFIG_HOME: configHome,
    YACR_PROBE_CAD_SCRIPT_FILE: SCENARIO,
    YACR_PROBE_CAD_SCRIPT_AT: '4',
    YACR_PROBE_CAD_SCRIPT_READBACK: '16',
  };
  delete env.GDK_BACKEND;
  delete env.DISPLAY;
  delete env.XAUTHORITY;

  const started = Date.now();
  const run = spawnSync('bash', [
    path.join(ROOT, 'scripts', 'capture-full.sh'),
    '--no-build',
    '--dwg', options.fixture,
    '--at', String(options.at),
    '--timeout', String(options.timeout),
    '--out', png,
  ], { cwd: ROOT, env, encoding: 'utf8', timeout: (options.timeout + 20) * 1000 });

  if (run.status !== 0) {
    console.error(`autocad-ui-probe: capture-full.sh exited ${run.status}`);
    if (run.stdout) console.error(run.stdout.trim());
    if (run.stderr) console.error(run.stderr.trim());
    if (fs.existsSync(logPath)) console.error(fs.readFileSync(logPath, 'utf8').slice(-2000));
    process.exit(2);
  }

  const logText = fs.existsSync(logPath) ? fs.readFileSync(logPath, 'utf8') : '';
  const { payload, parseError } = lastScriptPayload(logText);
  const elapsedMs = Date.now() - started;
  const result = {
    kind: 'autocad-ui-probe',
    boundary: 'synthetic DOM PointerEvent/MouseEvent/KeyboardEvent through the real WebView; not an OS device',
    theme: options.theme,
    fixture: path.relative(ROOT, options.fixture),
    screenshot: png,
    elapsedMs,
    payload,
    parseError: parseError ?? null,
  };
  fs.writeFileSync(resultPath, `${JSON.stringify(result, null, 2)}\n`);

  if (!payload) {
    console.error(`autocad-ui-probe: no window.__yacr_cad_script read-back${parseError ? ` (${parseError})` : ''}`);
    console.error(logText.slice(-2000));
    process.exit(1);
  }
  if (payload.error) {
    console.error(`autocad-ui-probe: scenario error: ${payload.error}`);
    process.exit(1);
  }
  if (payload.done !== true) {
    console.error(`autocad-ui-probe: scenario did not finish (stage=${payload.stage ?? 'unknown'}); refusing a partial pass`);
    process.exit(1);
  }
  const checks = Array.isArray(payload.checks) ? payload.checks : [];
  let passed = 0;
  for (const check of checks) {
    if (check.ok) passed += 1;
    console.log(`${check.ok ? 'PASS' : 'FAIL'} ${check.id}${check.ok ? '' : ` observed=${JSON.stringify(check.observed)}`}`);
  }
  console.log(`autocad-ui-probe: ${passed}/${checks.length} checks passed; screenshot=${png}; result=${resultPath}`);
  console.log(`autocad-ui-probe: elapsed=${elapsedMs}ms; boundary: synthetic DOM events, not OS input`);
  process.exit(checks.length > 0 && passed === checks.length ? 0 : 1);
}

main();
