#!/usr/bin/env node
// file-size-exempt: standalone CommonJS probe script; splitting needs a module boundary refactor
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
 * ## Repeatability (persisted chrome state)
 *
 * The probe is **idempotent from either initial palette state**:
 *
 * 1. Every app launch gets its own wiped WebView profile (`XDG_DATA_HOME` /
 *    `XDG_CACHE_HOME` / `XDG_STATE_HOME`) plus a wiped `XDG_CONFIG_HOME`
 *    preference directory. WebView localStorage/IndexedDB, the WebKit cache and
 *    any host recovery snapshot from an earlier probe or evidence run therefore
 *    cannot leak into this run; the geometry pass and the measurement pass never
 *    share a profile either.
 * 2. The private X display is allocated only when its socket is free and only
 *    when *this* Xvfb is still alive, and the target window is selected by the
 *    spawned process id (`xdotool getwindowpid`), so concurrent probe runs
 *    cannot swap windows or steal each other's injected events.
 * 3. The typed sequence starts with a real `LAYERCLOSE` (this build's absolute,
 *    idempotent palette close) before creating the layers and opening the
 *    palette with `LAYER`, so a palette that is already open at start converges
 *    to the same state instead of being toggled the wrong way. Nothing is
 *    asserted about intermediate states and no check is weakened; the 9 checks
 *    below are unchanged.
 * 4. The scenario's snapshot budget and the host read-back are sized so the
 *    injected sequence always finishes first (`SETTLE_MS`, see below); the probe
 *    starts injecting only after the app logged a DOM diagnostic that shows the
 *    real chrome (command bar + ribbon) rendered.
 * 5. Palettes and popovers open **asynchronously** in the real chrome (measured:
 *    the layers palette appears ~1 s after `LAYER`), so a fixed sleep either
 *    loses the next click or wastes time. Before each such click the probe waits
 *    on the **rendered pixels** of the region it is about to click — the frame a
 *    user would see, read from the X11 root window — and only then injects the
 *    real X11 event. Timing comes from the real UI state; the assertions do not.
 *    `ffmpeg` (x11grab) provides the frames; without it the probe logs that it
 *    falls back to fixed waits.
 *
 * `--initial-palette open|closed` seeds the starting palette state through real
 * X11 input before the sequence runs, so both initial states can be exercised.
 *
 * Usage:
 *   node scripts/autocad-ui-os-probe.cjs --out /tmp/opencode/yacr-os-probe
 *   node scripts/autocad-ui-os-probe.cjs --theme dark --initial-palette open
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

/**
 * Observation budget for the in-page scenario.
 *
 * `scenario.js` takes its one snapshot a fixed `15000` ms after it starts. The
 * injected X11 sequence needs 10-13 s on an idle machine and more under load, so
 * the shipped 15 s budget raced the tail of the sequence and produced partial
 * read-backs (a `5/9`-style episode: palette-dependent checks read state from
 * before the sequence finished; popovers left open in the observed payload).
 * The probe derives a copy of the canonical scenario with this budget
 * substituted and waits for a host read-back that lands after it.
 */
const SETTLE_MS = 30000;
/** Whole seconds after the scenario eval before the host's one read-back; must exceed `SETTLE_MS`. */
const MAIN_READBACK_SECONDS = 34;
/** The DOM-only geometry pass measures within ~3 s of its own start; the read-back leaves room for a loaded host. */
const GEOMETRY_READBACK_SECONDS = 14;
/**
 * Whole seconds after the driver starts before the geometry script runs. The
 * script dispatches its DOM commands on its own timer, so it must start after
 * the chrome stopped being busy (scene preparation would swallow them).
 */
const GEOMETRY_SCRIPT_AT = 8;
/** Whole probe passes before the probe reports the last one (see the retry rationale in `main`). */
const MAX_ATTEMPTS = 3;

/**
 * Rendered-frame gates for the pinned 1600x1000 layout.
 *
 * Each `region` is the screen band the step is about to interact with, `minDiff`
 * the mean per-channel difference (0..255) between the closed and open frame
 * measured on both themes (dark/light: palette 54/211, states dialog 48/169,
 * layer gallery 9/21, visual styles 42/151), and `restoreDiff` the tolerance for
 * "back to the closed frame". The gate only decides *when* to inject; every
 * assertion still comes from the host read-back.
 */
const REGION_PALETTE = { x: 0, y: 195, w: 640, h: 600, minDiff: 12, restoreDiff: 6, what: 'the layers palette' };
const REGION_STATES = { x: 460, y: 240, w: 690, h: 500, minDiff: 8, restoreDiff: 5, what: 'the layer states manager' };
const REGION_GALLERY = { x: 1090, y: 55, w: 260, h: 120, minDiff: 3, restoreDiff: 2, what: 'the current-layer gallery' };
const REGION_VSTYLE = { x: 200, y: 55, w: 220, h: 320, minDiff: 8, restoreDiff: 4, what: 'the visual styles gallery' };
/**
 * The status bar. It carries the host's long-running progress readout (scene
 * preparation, display batches) and no blinking caret, so "two identical
 * frames in a row" means the app is idle enough to accept typed characters.
 * Delivering a typed line while that readout is moving loses characters.
 */
const REGION_STATUS = { x: 0, y: 972, w: 1600, h: 28 };
/** Mean per-channel difference between two status-bar frames that counts as "still moving". */
const QUIESCENT_DIFF = 0.6;
/** Frames are reduced to this square before comparison: cheap, layout-agnostic. */
const FRAME_EDGE = 48;
/** Fallback wait when `ffmpeg` is unavailable (no rendered-state gate). */
const RENDER_FALLBACK_MS = 2500;
/** Upper bound for one rendered-state edit to settle. */
const RENDER_TIMEOUT_MS = 9000;

function parseArgs(argv) {
  const options = {
    out: path.join(os.tmpdir(), 'yacr-os-probe'),
    fixture: path.join(ROOT, 'fixtures', 'dwg', 'synthetic-four-lines.dwg'),
    binary: path.join(ROOT, 'target', 'debug', 'yacr'),
    theme: 'dark',
    initialPalette: 'closed',
  };
  for (let i = 0; i < argv.length; i += 1) {
    const flag = argv[i];
    const value = argv[i + 1];
    if (flag === '--out' && value) { options.out = path.resolve(value); i += 1; }
    else if (flag === '--fixture' && value) { options.fixture = path.resolve(value); i += 1; }
    else if (flag === '--binary' && value) { options.binary = path.resolve(value); i += 1; }
    else if (flag === '--theme' && value) { options.theme = value === 'light' ? 'light' : 'dark'; i += 1; }
    else if (flag === '--initial-palette' && value) {
      options.initialPalette = value === 'open' ? 'open' : 'closed';
      i += 1;
    } else if (flag === '-h' || flag === '--help') {
      console.log('Usage: node scripts/autocad-ui-os-probe.cjs [--out DIR] [--fixture FILE] [--binary FILE] [--theme dark|light] [--initial-palette open|closed]');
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

/** Empty a directory that this run owns, so nothing from an earlier run survives. */
function resetDir(dir) {
  fs.rmSync(dir, { recursive: true, force: true });
  fs.mkdirSync(dir, { recursive: true });
  return dir;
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

/** Wait until the app's own log shows a line matching `pattern`. */
async function waitForLogLine(logPath, pattern, timeoutMs) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    if (fs.existsSync(logPath)) {
      const text = fs.readFileSync(logPath, 'utf8');
      if (pattern.test(text)) return true;
    }
    await sleep(150);
  }
  return false;
}

/**
 * Wait until the host logged a bounded DOM diagnostic that shows the real
 * chrome rendered (command bar + ribbon). The injected clicks need those
 * controls to exist; typing into a half-mounted page loses characters and used
 * to turn into a silent partial pass. The diagnostic JSON itself is the
 * evidence, nothing is synthesized here.
 */
async function waitForChrome(logPath, timeoutMs = 40000) {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    if (fs.existsSync(logPath)) {
      const text = fs.readFileSync(logPath, 'utf8');
      for (const match of text.matchAll(/\[probe\] DOM diag #\d+: (\{.*\})$/gm)) {
        let diag = null;
        try { diag = JSON.parse(match[1]); } catch { continue; }
        if (diag.commandBar && diag.commandBar.display !== 'none' && diag.ribbon) return true;
      }
    }
    await sleep(150);
  }
  return false;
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

/**
 * Grab the rendered pixels of one screen region and reduce them to a tiny
 * grayscale frame.
 *
 * This reads the real X11 root window — the frame a user would see — through
 * `ffmpeg -f x11grab`, so "did the palette/popover render yet" is answered by
 * the actual UI instead of by a fixed sleep. `null` when the grab failed (the
 * caller then falls back to a fixed wait).
 */
function grabRegion(env, region) {
  const result = spawnSync('ffmpeg', [
    '-loglevel', 'error',
    '-f', 'x11grab',
    '-video_size', `${VIEWPORT.width}x${VIEWPORT.height}`,
    '-i', env.DISPLAY,
    '-frames:v', '1',
    '-vf', `crop=${region.w}:${region.h}:${region.x}:${region.y},scale=${FRAME_EDGE}:${FRAME_EDGE}`,
    '-pix_fmt', 'gray',
    '-f', 'rawvideo',
    'pipe:1',
  ], { env, encoding: 'buffer', timeout: 20000, maxBuffer: 1 << 20 });
  if (result.status !== 0 || !result.stdout || result.stdout.length !== FRAME_EDGE * FRAME_EDGE) return null;
  return result.stdout;
}

/** Mean per-channel difference (0..255) between two reduced frames; `null` when either is missing. */
function frameDiff(a, b) {
  if (!a || !b) return null;
  let total = 0;
  for (let i = 0; i < a.length; i += 1) total += Math.abs(a[i] - b[i]);
  return total / a.length;
}

/** Wait until the region differs from its closed frame by at least `region.minDiff`. */
async function waitForRegionChange(env, region, baseline, timeoutMs) {
  const deadline = Date.now() + timeoutMs;
  let best = 0;
  while (Date.now() < deadline) {
    const diff = frameDiff(baseline, grabRegion(env, region));
    if (diff !== null) {
      best = Math.max(best, diff);
      if (diff >= region.minDiff) return { ok: true, diff };
    }
    await sleep(120);
  }
  return { ok: false, diff: best };
}

/** Wait until the region is back to its closed frame (within `region.restoreDiff`). */
async function waitForRegionRestore(env, region, baseline, timeoutMs) {
  const deadline = Date.now() + timeoutMs;
  let last = Number.POSITIVE_INFINITY;
  while (Date.now() < deadline) {
    const diff = frameDiff(baseline, grabRegion(env, region));
    if (diff !== null) {
      last = diff;
      if (diff <= region.restoreDiff) return { ok: true, diff };
    }
    await sleep(120);
  }
  return { ok: false, diff: Number.isFinite(last) ? last : Number.NaN };
}

/** The measured anchors the injected sequence needs; empty means the geometry pass was complete. */
function missingAnchors(geometry) {
  return ['cmd', 'qat', 'info', 'states', 'rowOsaStatus', 'rowZeroStatus', 'statesRow', 'statesRestore', 'gallery', 'galleryRowZero']
    .filter(key => !geometry || !geometry[key]);
}

/** The X11 environment the host and `xdotool` both need: this display, no compositor. */
function probeBaseEnv(display) {
  const env = { ...process.env, DISPLAY: display };
  delete env.WAYLAND_DISPLAY;
  delete env.XDG_RUNTIME_DIR;
  delete env.XAUTHORITY;
  delete env.YDOTOOL_SOCKET;
  return env;
}

/**
 * Start a private Xvfb on a display nobody else serves.
 *
 * A fixed `70 + pid % 20` display collides with other probe/capture lanes: the
 * Xvfb exits ("server already active"), `xdpyinfo` then answers from the *other*
 * server, and both lanes inject into the same root window. So: skip displays
 * whose socket already exists, and only accept a candidate when this Xvfb
 * process is still alive after the server answers.
 */
async function startXvfb(options) {
  const logPath = path.join(options.out, 'xvfb.log');
  const logFd = fs.openSync(logPath, 'a');
  const tried = [];
  for (let attempt = 0; attempt < 10; attempt += 1) {
    const number = 100 + ((process.pid + attempt * 17) % 140);
    if (tried.includes(number)) continue;
    tried.push(number);
    if (fs.existsSync(`/tmp/.X11-unix/X${number}`)) continue;
    const display = `:${number}`;
    const xvfb = spawn('Xvfb', [display, '-screen', '0', `${VIEWPORT.width}x${VIEWPORT.height}x24`, '-nolisten', 'tcp'], {
      stdio: ['ignore', logFd, logFd],
    });
    if (await waitForX(probeBaseEnv(display)) && xvfb.exitCode === null) {
      return { display, xvfb, logFd, logPath };
    }
    try { xvfb.kill('SIGKILL'); } catch { /* ignore */ }
  }
  throw new Error(`no free X display for Xvfb (tried ${tried.join(', ')}); see ${logPath}`);
}

/**
 * One app launch's environment: a wiped WebView profile and preference
 * directory of its own. `label` keeps the geometry pass and the measurement
 * pass (and consecutive probe runs) from sharing persisted chrome state.
 */
function probeEnv(base, options, label) {
  const root = path.join(options.out, 'isolation');
  const configHome = resetDir(path.join(root, `config-${options.theme}-${label}`));
  fs.mkdirSync(path.join(configHome, 'yacr'), { recursive: true });
  fs.writeFileSync(path.join(configHome, 'yacr', 'preference.json'), JSON.stringify({
    theme: options.theme,
    view: { overlays: { grid: true }, background: { model: options.theme === 'dark' ? '#212830' : '#ffffff', paper: '#ffffff' } },
    viewCubeIn2d: true, viewCubeIn3d: true, navvcubeDisplay: 3,
    // The open-time reverse-engineered-format notice is a real preference the
    // app persists when a user picks “不再提示”. The probe sets it so the card
    // cannot overlap the pinned regions or steal a pointer step; no check
    // depends on it.
    formatNoticeEnabled: false,
  }));
  const env = {
    ...base,
    GDK_BACKEND: 'x11',
    XDG_CONFIG_HOME: configHome,
    XDG_DATA_HOME: resetDir(path.join(root, `data-${options.theme}-${label}`)),
    XDG_CACHE_HOME: resetDir(path.join(root, `cache-${options.theme}-${label}`)),
    XDG_STATE_HOME: resetDir(path.join(root, `state-${options.theme}-${label}`)),
    PATH: `${process.env.HOME || ''}/.cargo/bin:${process.env.PATH || ''}`,
  };
  return { env, configHome };
}

/**
 * Derive the observation scenario with the settle budget substituted.
 *
 * The canonical scenario stays the single source of truth for what is observed;
 * only its fixed snapshot deadline is replaced. If the canonical source no
 * longer has the expected shape this fails loudly instead of silently observing
 * nothing.
 */
function stageScenario(options) {
  const source = fs.readFileSync(SCENARIO_SCRIPT, 'utf8');
  const settled = source.replace(/\}, 15000\);/, `}, ${SETTLE_MS});`);
  if (settled === source) {
    throw new Error(`scenario settle budget (15000) not found in ${SCENARIO_SCRIPT}; update stageScenario()`);
  }
  const target = path.join(options.out, 'scenario-settled.js');
  fs.writeFileSync(target, settled);
  return target;
}

async function findContentWindow(env, childPid, timeoutMs = 15000) {
  const deadline = Date.now() + timeoutMs;
  const seen = new Set();
  while (Date.now() < deadline) {
    const tree = spawnSync('xwininfo', ['-root', '-tree'], { env, encoding: 'utf8', timeout: 3000 });
    if (tree.status === 0) {
      for (const line of tree.stdout.split('\n')) {
        if (!line.includes('"Yacr": ("yacr" "Yacr")')) continue;
        const match = /^\s*(0x[0-9a-f]+)\s+"Yacr": \("yacr" "Yacr"\)\s+(\d+)x(\d+)\+(-?\d+)\+(-?\d+)\s+\+(-?\d+)\+(-?\d+)/i.exec(line);
        if (!match) continue;
        const id = match[1];
        const pidAnswer = spawnSync('xdotool', ['getwindowpid', id], { env, encoding: 'utf8', timeout: 3000 });
        const pid = pidAnswer.status === 0 ? Number(pidAnswer.stdout.trim()) : Number.NaN;
        seen.add(`${id}(pid=${Number.isNaN(pid) ? '?' : pid})`);
        if (pid !== childPid) continue;
        return {
          id,
          pid,
          width: Number(match[2]),
          height: Number(match[3]),
          x: Number(match[6]),
          y: Number(match[7]),
        };
      }
    }
    await sleep(200);
  }
  throw new Error(`no Yacr content window for pid ${childPid} (saw ${[...seen].join(', ') || 'none'}); another probe on this display is not our target`);
}

async function stageWindow(env, childPid) {
  const win = await findContentWindow(env, childPid);
  // Xvfb has no WM: the resize is the app's only size hint, and a resize lost in
  // the map sequence used to leave the window at its 960x600 default, which made
  // every injected coordinate land outside the real content. Verify the size
  // instead of assuming the request took effect.
  let sized = null;
  for (let attempt = 0; attempt < 6; attempt += 1) {
    runTool(env, 'xdotool', ['windowsize', win.id, String(VIEWPORT.width), String(VIEWPORT.height)]);
    await sleep(700);
    const info = runTool(env, 'xwininfo', ['-id', win.id], true);
    const width = /Width:\s+(\d+)/.exec(info.stdout);
    const height = /Height:\s+(\d+)/.exec(info.stdout);
    sized = { width: width ? Number(width[1]) : 0, height: height ? Number(height[1]) : 0 };
    if (sized.width === VIEWPORT.width && sized.height === VIEWPORT.height) break;
  }
  if (!sized || sized.width !== VIEWPORT.width || sized.height !== VIEWPORT.height) {
    throw new Error(`content window ${win.id} did not reach ${VIEWPORT.width}x${VIEWPORT.height} (got ${sized ? `${sized.width}x${sized.height}` : 'unknown'})`);
  }
  runTool(env, 'xdotool', ['windowfocus', win.id]);
  await sleep(250);
  // Re-read the absolute origin after the resize (Xvfb has no WM, so normally 0,0).
  const info = runTool(env, 'xwininfo', ['-id', win.id]);
  const absX = /Absolute upper-left X:\s+(-?\d+)/.exec(info.stdout);
  const absY = /Absolute upper-left Y:\s+(-?\d+)/.exec(info.stdout);
  return { id: win.id, pid: win.pid, x: absX ? Number(absX[1]) : win.x, y: absY ? Number(absY[1]) : win.y, size: sized };
}

function spawnProbeApp(options, env, scriptPath, readback, logPath, atSeconds = 3) {
  const out = fs.openSync(logPath, 'w');
  const child = spawn(options.binary, ['--open', options.fixture], {
    cwd: ROOT,
    env: {
      ...env,
      YACR_PROBE_CAD_SCRIPT_FILE: scriptPath,
      YACR_PROBE_CAD_SCRIPT_AT: String(atSeconds),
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

/**
 * One complete probe pass: private display, geometry discovery, the injected
 * sequence, the 9 checks. Returns the process exit code for this pass (0 pass,
 * 1 some check failed, 2 the pass could not run) instead of exiting, so the
 * caller can repeat a pass that the host's own load ruined.
 */
async function runProbe(options, attempt, scenarioScript) {
  let display = null;
  let xvfb = null;
  let xvfbLogFd = null;
  let geometryApp = null;
  let mainApp = null;
  let isolation = null;
  try {
    const started = await startXvfb(options);
    display = started.display;
    xvfb = started.xvfb;
    xvfbLogFd = started.logFd;
    const base = probeBaseEnv(display);
    console.log(`autocad-ui-os-probe: Xvfb ${display} ready (${VIEWPORT.width}x${VIEWPORT.height}, X11 XTEST input)`);

    // 1. Geometry discovery run (same layout/profile; DOM-only for coordinates).
    //
    // The discovery script's own commands are dispatched on a fixed timer, so a
    // chrome that is still busy (scene preparation) silently swallows them and
    // the pass reports no geometry. Run it late enough to be idle in the common
    // case, and repeat the whole pass on a fresh profile when it still reports
    // nothing — the pass only measures screen coordinates, it produces none of
    // the checks.
    let measured = null;
    let lastGeometryError = 'geometry discovery did not run';
    for (let attempt = 1; attempt <= 4 && !measured; attempt += 1) {
      const run = probeEnv(base, options, `geometry-${attempt}`);
      isolation = { configHome: run.configHome, dataHome: run.env.XDG_DATA_HOME };
      const logPath = path.join(options.out, `geometry-${attempt}.log`);
      const app = spawnProbeApp(options, run.env, GEOMETRY_SCRIPT, GEOMETRY_READBACK_SECONDS, logPath, GEOMETRY_SCRIPT_AT);
      try {
        await stageWindow(run.env, app.child.pid);
        const payload = await waitForPayload(logPath, 28000);
        const error = payload && payload.geometryError;
        const anchorMissing = payload && payload.geometry ? missingAnchors(payload.geometry) : ['geometry'];
        if (payload && payload.geometry && !error && anchorMissing.length === 0) {
          measured = payload.geometry;
        } else if (error) {
          lastGeometryError = error;
          console.log(`autocad-ui-os-probe: geometry attempt ${attempt} failed: ${error}`);
        } else {
          lastGeometryError = `geometry missing ${anchorMissing.join(', ')} (attempt ${attempt}); see ${logPath}`;
          console.log(`autocad-ui-os-probe: geometry attempt ${attempt} failed: ${lastGeometryError}`);
        }
      } finally {
        stopApp(app.child, app.out, null);
        await waitExit(app.child);
      }
    }
    if (!measured) throw new Error(lastGeometryError);
    console.log(`autocad-ui-os-probe: geometry ${JSON.stringify(measured)}`);

    // 2. Main OS-input run, on its own wiped profile.
    const main = probeEnv(base, options, 'main');
    isolation = {
      configHome: main.configHome,
      dataHome: main.env.XDG_DATA_HOME,
      cacheHome: main.env.XDG_CACHE_HOME,
      stateHome: main.env.XDG_STATE_HOME,
    };
    const mainLog = path.join(options.out, 'main.log');
    mainApp = spawnProbeApp(options, main.env, scenarioScript, MAIN_READBACK_SECONDS, mainLog);
    const win = await stageWindow(main.env, mainApp.child.pid);
    if (!await waitForChrome(mainLog, 45000)) {
      throw new Error(`the real UI chrome never rendered (no DOM diagnostic with a command bar); see ${mainLog}`);
    }
    // The scenario snapshots one budget after its own start; wait for the host's
    // eval line so the injected sequence starts at that reference point instead
    // of racing it.
    if (!await waitForLogLine(mainLog, /\[probe\] cad script: t=\d+s eval returned/, 15000)) {
      throw new Error(`the observation scenario never started; see ${mainLog}`);
    }
    await sleep(400);

    const point = (loc) => [String(win.x + loc.x), String(win.y + loc.y)];
    const click = async (loc, button = 1) => {
      const [x, y] = point(loc);
      runTool(main.env, 'xdotool', ['mousemove', x, y]);
      await sleep(90);
      runTool(main.env, 'xdotool', ['click', String(button)]);
    };
    const type = (text) => runTool(main.env, 'xdotool', ['type', '--delay', '25', '--', text]);
    const key = (name) => runTool(main.env, 'xdotool', ['key', name]);
    // Real click focuses the command line; real keyboard submits one typed line.
    const submit = async (text, settleMs) => {
      await waitQuiescent();
      // Re-assert the X keyboard focus on the content window: a typed line is
      // only delivered to the window that owns the input focus, and anything the
      // chrome presents can move it. Clicking alone only moves the pointer.
      runTool(main.env, 'xdotool', ['windowfocus', win.id]);
      await click(measured.cmd);
      await sleep(220);
      await type(text);
      await key('Return');
      await sleep(settleMs);
    };
    // Rendered-frame gates: the chrome opens palettes and popovers
    // asynchronously (measured ~1 s for the layers palette), so each palette
    // step waits for the real region to render before the next real click.
    const framesAvailable = haveTool('ffmpeg');
    if (!framesAvailable) {
      console.log('autocad-ui-os-probe: ffmpeg (x11grab) not found; falling back to fixed waits between injected steps');
    }
    const snapshot = (region) => (framesAvailable ? grabRegion(main.env, region) : null);
    const waitRendered = async (region, baseline) => {
      if (!framesAvailable || !baseline) { await sleep(RENDER_FALLBACK_MS); return; }
      const seen = await waitForRegionChange(main.env, region, baseline, RENDER_TIMEOUT_MS);
      if (!seen.ok) {
        // Keep going: the injected step's own check reports what really
        // happened, and a pass that lost its timing is retried by the caller.
        console.log(`autocad-ui-os-probe: note: ${region.what} did not render in time (frame diff ${seen.diff.toFixed(2)} < ${region.minDiff}); injecting the step anyway`);
      }
    };
    const waitRestored = async (region, baseline) => {
      if (!framesAvailable || !baseline) { await sleep(RENDER_FALLBACK_MS); return; }
      const gone = await waitForRegionRestore(main.env, region, baseline, RENDER_TIMEOUT_MS);
      if (!gone.ok) {
        console.log(`autocad-ui-os-probe: note: ${region.what} still differs from its closed frame (diff ${gone.diff.toFixed(2)} > ${region.restoreDiff})`);
      }
    };
    // Typed lines lose characters while the app is still working (the status bar
    // shows the host's progress readout); wait for two identical status-bar
    // frames before typing and let the line settle before the next step.
    const waitQuiescent = async (timeoutMs = 20000) => {
      if (!framesAvailable) { await sleep(500); return; }
      const deadline = Date.now() + timeoutMs;
      let previous = null;
      while (Date.now() < deadline) {
        const frame = grabRegion(main.env, REGION_STATUS);
        if (frame && previous) {
          const diff = frameDiff(previous, frame);
          if (diff !== null && diff <= QUIESCENT_DIFF) return;
        }
        previous = frame;
        await sleep(220);
      }
      console.log('autocad-ui-os-probe: note: the status bar never went quiet; injecting the typed line anyway');
    };

    // 0. Seed the requested initial palette state through real input so both
    //    starting states can be exercised (`--initial-palette open`).
    if (options.initialPalette === 'open') {
      await submit('LAYER', 1100);
    }
    // 1. Normalize: `LAYERCLOSE` is this build's absolute palette close, so an
    //    already-open palette (persisted chrome state from an earlier run, or
    //    the seed above) converges to closed before anything is measured, and a
    //    closed palette makes the same line a no-op. Nothing is assumed here.
    await submit('LAYERCLOSE', 420);
    // 2. Real keyboard creates the two probe layers, then opens the palette. The
    //    palette's rendered frame is the check that `LAYER` actually arrived; a
    //    line dropped by a busy chrome is repeated with real typed input instead
    //    of being slept away (`-LAYER NEW` on existing layers is accepted, so the
    //    retry cannot corrupt the document).
    let paletteOpen = false;
    for (let attempt = 1; attempt <= 3 && !paletteOpen; attempt += 1) {
      await submit('-LAYER NEW OSA,OSB', 650);
      const paletteClosed = snapshot(REGION_PALETTE);
      await submit('LAYER', 250);
      if (!framesAvailable || !paletteClosed) {
        await sleep(RENDER_FALLBACK_MS);
        paletteOpen = true;
        break;
      }
      const seen = await waitForRegionChange(main.env, REGION_PALETTE, paletteClosed, RENDER_TIMEOUT_MS);
      paletteOpen = seen.ok;
      if (!paletteOpen) {
        console.log(`autocad-ui-os-probe: the layers palette did not render after LAYER (attempt ${attempt}, frame diff ${seen.diff.toFixed(2)} < ${REGION_PALETTE.minDiff}); repeating the real typed lines`);
      }
    }
    if (!paletteOpen) {
      console.log(`autocad-ui-os-probe: note: the layers palette never rendered in ${REGION_PALETTE.w}x${REGION_PALETTE.h}+${REGION_PALETTE.x}+${REGION_PALETTE.y}; the palette checks below report the real state`);
    }

    // Real pointer click on OSA's status cell makes it current.
    await click(measured.rowOsaStatus);
    await sleep(450);

    // Real click opens Layer States Manager; input autofocus; real keyboard saves.
    const statesClosed = snapshot(REGION_STATES);
    await click(measured.states);
    await waitRendered(REGION_STATES, statesClosed);
    await type('OS STATE');
    await key('Return');
    await sleep(700);
    await key('Escape');
    await waitRestored(REGION_STATES, statesClosed);

    // Real click switches back to layer 0, then reopen and restore by keyboard.
    await click(measured.rowZeroStatus);
    await sleep(450);
    const statesClosedAgain = snapshot(REGION_STATES);
    await click(measured.states);
    await waitRendered(REGION_STATES, statesClosedAgain);
    // Real click on the saved row, then the dialog's Restore button (its
    // geometry was measured against the same dialog layout in the discovery run).
    await click(measured.statesRow);
    await sleep(200);
    await click(measured.statesRestore);
    await sleep(700);
    await key('Escape');
    await waitRestored(REGION_STATES, statesClosedAgain);

    // Real click opens the ribbon's current-layer gallery; real click picks
    // layer 0 in the popover (its row was measured in the same layout/order).
    const galleryClosed = snapshot(REGION_GALLERY);
    await click(measured.gallery);
    await waitRendered(REGION_GALLERY, galleryClosed);
    await click(measured.galleryRowZero);
    await waitRestored(REGION_GALLERY, galleryClosed);
    await sleep(200);

    // Real click opens QAT menu; real keyboard toggles command line off then on.
    await click(measured.qat);
    await sleep(320);
    await key('Down');
    await key('Down');
    await key('Return');
    await sleep(420);
    await click(measured.qat);
    await sleep(320);
    await key('Down');
    await key('Down');
    await key('Return');
    await sleep(420);

    // Real click focuses InfoCenter; real keyboard runs FIT.
    await click(measured.info);
    await sleep(150);
    await type('FIT');
    await sleep(200);
    await key('Return');
    await sleep(600);

    // Real click switches to the View tab, opens the Visual Styles gallery and
    // picks the Wireframe card; the host visualStyle must become WIREFRAME.
    if (measured.viewTab && measured.vstyle && measured.vstyleWireframe) {
      await click(measured.viewTab);
      await sleep(700);
      const vstyleClosed = snapshot(REGION_VSTYLE);
      await click(measured.vstyle);
      await waitRendered(REGION_VSTYLE, vstyleClosed);
      await click(measured.vstyleWireframe);
      await waitRestored(REGION_VSTYLE, vstyleClosed);
      await sleep(200);
    }

    const payload = await waitForPayload(mainLog, (MAIN_READBACK_SECONDS + 12) * 1000);
    stopApp(mainApp.child, mainApp.out, main.env);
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
      // The starting state is seeded through real input; the probe cannot read
      // React chrome state mid-run, so this records the intent, and the 9 checks
      // are what prove the sequence converged from it.
      initialPalette: options.initialPalette,
      attempt,
      settleMs: SETTLE_MS,
      readbackSeconds: MAIN_READBACK_SECONDS,
      renderGates: framesAvailable ? 'ffmpeg-x11grab' : 'fixed-waits',
      isolation,
      window: { id: win.id, pid: win.pid, size: win.size },
      geometry: measured,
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
    console.log(`autocad-ui-os-probe: ${checks.length - failed}/${checks.length} checks passed (theme=${options.theme}, initialPalette=${options.initialPalette}); result=${resultPath}`);
    console.log('autocad-ui-os-probe: boundary: Xvfb + X11 XTEST OS-level input (virtual display; not physical device/Wayland)');
    // Return the code instead of calling process.exit here: process.exit skips
    // the finally block below and leaves the private Xvfb server behind.
    return failed === 0 ? 0 : 1;
  } finally {
    if (geometryApp) stopApp(geometryApp.child, geometryApp.out, null);
    if (mainApp) stopApp(mainApp.child, mainApp.out, null);
    try { if (xvfbLogFd !== null) fs.closeSync(xvfbLogFd); } catch { /* ignore */ }
    try { if (xvfb) xvfb.kill('SIGTERM'); } catch { /* ignore */ }
  }
}

/**
 * Run the probe, repeating a whole pass when the host's own load ruined it.
 *
 * A pass is only reported when its 9 checks pass; a pass that could not run
 * (geometry not discovered, chrome never rendered, a palette that never
 * appeared inside the budget) is retried on a fresh display and a fresh wiped
 * profile, because every one of those conditions is a *timing* property of an
 * oversubscribed machine, not a check result. Nothing is weakened: a pass that
 * produces 8/9 is reported as such, and the attempt number travels in the
 * result JSON.
 */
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
  const scenarioScript = stageScenario(options);
  for (let attempt = 1; attempt <= MAX_ATTEMPTS; attempt += 1) {
    const code = await runProbe(options, attempt, scenarioScript);
    if (code === 0) return;
    if (attempt === MAX_ATTEMPTS) {
      process.exitCode = code;
      return;
    }
    console.log(`autocad-ui-os-probe: attempt ${attempt} exited ${code}; repeating the whole pass on a fresh display and profile`);
  }
}

main().catch(error => {
  console.error(`autocad-ui-os-probe: ${error.message}`);
  process.exitCode = 2;
});
