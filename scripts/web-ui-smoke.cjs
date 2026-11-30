#!/usr/bin/env node
/*
 * Responsive-chrome acceptance for the browser bundle (`apps/app-web/dist-ui`).
 *
 * What it proves (and only this):
 *   - the static server here serves the built chrome bundle, and the page loads
 *     with no uncaught error and no failed (non-favicon) request;
 *   - the layout switch (`MOBILE_MAX_WIDTH = 1024`, `matchMedia`, `data-layout`
 *     on `document.documentElement`)
 *     resolves to `mobile` at 390, 914 and 1024 CSS px (phone portrait, phone
 *     landscape, 4:3 tablet) and to `desktop` at the first width past the
 *     threshold, 1025, and at 1280;
 *   - on `mobile` only the compact chrome is rendered (`.mobile-topbar` and the
 *     floating `.mobile-commandbar-toggle`; the command bar itself starts hidden
 *     and is revealed by that trigger; no `.ribbon`, no `.statusbar`) and the CAD
 *     partition (`.native-input`) still gets >= 70 % of the viewport area at full
 *     width;
 *   - on `desktop` the band and the status bar are back and no mobile bar exists;
 *   - the `dom-canvas` carrier's backing store is non-zero and equals its CSS
 *     size x devicePixelRatio (the session is sized from one measurement);
 *   - **the CAD canvas is not a uniform colour**: a screenshot of its box is
 *     decoded and must contain more than one colour, so a present that draws
 *     nothing fails loudly even though the session reports success. This is the
 *     regression guard for the Android WebView present defect
 *     (`docs/validation-android-present-2026-10-28.md`); it is checked at every
 *     viewport, after the live resize and after the resize back;
 *   - the mobile drawer opens from the top-bar button (`aria-expanded` flips),
 *     a tab chip switches the panel, Escape closes it, and typed text reaches the
 *     shared command draft (the field echoes it and the completion sheet is
 *     filtered by it);
 *   - a **live** breakpoint crossing (no reload) flips the layout in both
 *     directions: a `window.__yacrProbe` marker set before the resize survives;
 *   - no error banner is painted: after load/settle (and after both crossings of
 *     the live resize) no visible `[role="alert"]` carries text. The canvas carrier
 *     serves the whole desktop command set, so a refusal must never reach
 *     `setError`; the banner is asserted absent, never suppressed;
 *   - the desktop command set runs **through the chrome**: one labelled case types
 *     `ZOOMIN`, `FIT`, `ZOOMOUT`, `LINE` and `OPEN` into `#cad-command` and presses
 *     Enter, then reads the session's own `shell_status()`: the camera scale must
 *     move by exactly one zoom step (`FIT` returns it, `ZOOMOUT` applies the
 *     reciprocal), `LINE` must capture two real Playwright clicks on the CAD
 *     partition (`tool.points` 1 → 2), grow `entityCount` and change the composited
 *     canvas pixels, `OPEN` must open the real file picker (Playwright's
 *     `filechooser`) — after which the session reports the chosen fixture's name,
 *     its entity count and a larger `importCount` — and the About ribbon entry must
 *     open the in-DOM overlay with the session's modal gate refusing CAD input.
 *     Every step also asserts no `[role="alert"]` appeared. A **refused** line is
 *     the last step (`web-ui-history-case.cjs`): no line under the field, exactly
 *     one red history row, and the history popup measured as an upward overlay
 *     that leaves the workspace and the status bar where they were.
 *   - the **Concept modelling** profile runs its own click case
 *     (`web-ui-concept-case.cjs`): the dock switcher writes the domain, 69 toolbar
 *     cells / 9 menus / 13 tray panels render, `Line`/`Rectangle`/`Erase` change
 *     the session through real picks, two Follow Me bodies are built from clicked
 *     rectangle+LINE pairs, and Union replaces them with one `AcDbSubDMesh`; a
 *     bounded sweep then clicks every enabled cell once. It is UI/command evidence
 *     only - the 30 cells that start a tool are cancelled, not fully exercised.
 *
 * What it does NOT prove - and must never be read as:
 *   - anything about GPU hardware **by default**: without `--gpu` the launch
 *     forces ANGLE/SwiftShader and is labelled `rendering=software`; `--gpu` uses
 *     the real adapter but is still neither performance nor pixel/golden evidence;
 *   - pixel/visual **correctness**: the non-uniform-colour check only proves that
 *     *some* frame reached the canvas (colour space, geometry, camera and
 *     antialiasing are not asserted here), and the screenshots are debugging
 *     artefacts, not visual acceptance;
 *   - the native hosts: the Tauri/React desktop windows, the Wayland subsurface
 *     path and the Win32 child HWND are not exercised here at all;
 *   - a shipped web product: this is one Chromium build against one bundle.
 *
 * Usage:
 *   node scripts/web-ui-smoke.cjs
 *   node scripts/web-ui-smoke.cjs --url http://127.0.0.1:8090/ \
 *     --evidence /tmp/opencode/yacr-mobile-web-20261028T000000Z [--timeout 120000]
 *   node scripts/web-ui-smoke.cjs --port 8091 --evidence /tmp/opencode/evidence
 *   node scripts/web-ui-smoke.cjs --verbose   # print every passing check too
 *   node scripts/web-ui-smoke.cjs --gpu       # headed real GPU (needs a display)
 *   node scripts/web-ui-smoke.cjs --case concept   # only the concept case
 *     # X11/XWayland example for the Quadro P620:
 *     # DISPLAY=:0 XAUTHORITY=<xauth> VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/nvidia_icd.json
 *
 * The script starts and stops `scripts/serve-web.py` itself. `playwright` is not
 * a repository dependency: install it outside the repo and point `NODE_PATH` at
 * its `node_modules` (see `docs/ci.md` / the originating entry in `docs/handoff-archive/`).
 *
 * Requires the bundle to exist already (`bash scripts/build-web-ui.sh`); this
 * script never builds it, and a missing bundle is a loud non-zero exit.
 */
'use strict';

const fs = require('node:fs');
const path = require('node:path');
const { spawn } = require('node:child_process');

const { runCommandCase } = require('./web-ui-command-case.cjs');
const { runConceptCase } = require('./web-ui-concept-case.cjs');
const { stopServer, waitForServer } = require('./web-ui-server.cjs');

const {
  BROWSER_ARGS,
  GPU_BROWSER_ARGS,
  BUNDLE_DIR,
  DEFAULT_PORT,
  DEFAULT_TIMEOUT_MS,
  REPO_ROOT,
  SERVER_SCRIPT,
  VIEWPORT_CASES,
} = require('./lib/web-ui-smoke/config.cjs');
const { runResizeCase, runViewportCase } = require('./lib/web-ui-smoke/cases.cjs');
const {
  checkNoErrorBanner,
  describe,
  loadPlaywright,
  newPage,
  readErrorAlerts,
  record,
  softwareRenderer,
  takeScreenshot,
  waitForSession,
} = require('./lib/web-ui-smoke/page-helpers.cjs');

function parseArgs(argv) {
  const options = {
    url: null,
    port: null,
    evidence: null,
    timeout: DEFAULT_TIMEOUT_MS,
    verbose: false,
    gpu: false,
    case: 'all',
  };
  for (let index = 0; index < argv.length; index += 1) {
    const flag = argv[index];
    const value = argv[index + 1];
    if (flag === '--url' && value) {
      let parsed;
      try {
        parsed = new URL(value);
      } catch (error) {
        throw new Error(`--url is not a URL: ${value} (${error.message})`);
      }
      options.url = parsed.toString();
      if (parsed.port) options.port = Number(parsed.port);
      index += 1;
    } else if (flag === '--port' && value) {
      const port = Number(value);
      if (!Number.isInteger(port) || port <= 0 || port > 65535) {
        throw new Error(`--port expects a TCP port, got ${value}`);
      }
      if (options.port !== null && options.port !== port) {
        throw new Error(`--url names port ${options.port} but --port names ${port}`);
      }
      options.port = port;
      index += 1;
    } else if (flag === '--evidence' && value) {
      options.evidence = path.resolve(value);
      index += 1;
    } else if (flag === '--timeout' && value) {
      const parsed = Number(value);
      if (!Number.isFinite(parsed) || parsed <= 0) {
        throw new Error(`--timeout expects a positive number of milliseconds, got ${value}`);
      }
      options.timeout = parsed;
      index += 1;
    } else if (flag === '--verbose') {
      options.verbose = true;
    } else if (flag === '--gpu') {
      options.gpu = true;
    } else if (flag === '--case' && value) {
      if (!['all', 'chrome', 'command', 'concept'].includes(value)) {
        throw new Error(`--case expects all|chrome|command|concept, got ${value}`);
      }
      options.case = value;
      index += 1;
    } else {
      throw new Error(`unknown argument: ${flag}`);
    }
  }
  if (options.port === null) options.port = DEFAULT_PORT;
  if (options.url === null) options.url = `http://127.0.0.1:${options.port}/`;
  return options;
}

function printCase(result, verbose) {
  const failed = result.checks.filter(check => !check.ok);
  const passed = result.checks.length - failed.length;
  const head = failed.length === 0 ? 'PASS' : 'FAIL';
  const rendering = softwareRenderer(result.renderer?.renderer)
    ? `software (SwiftShader: ${result.renderer.renderer})`
    : `real adapter reported (${result.renderer?.renderer ?? 'no WebGL2'}); not performance/pixel acceptance`;
  console.log(
    `${head} ${result.name} (${passed}/${result.checks.length} checks) ` +
      `gl_renderer=${describe(result.renderer?.renderer ?? 'unknown')} rendering=${rendering}`,
  );
  if (verbose) {
    for (const check of result.checks) {
      const mark = check.ok ? 'ok' : 'FAILED';
      console.log(`  ${mark} ${check.label}${check.detail === null ? '' : ` -> ${describe(check.detail)}`}`);
    }
  }
  for (const check of failed) {
    if (verbose) break;
    console.log(`  FAILED ${check.label}${check.detail === null ? '' : ` -> ${describe(check.detail)}`}`);
  }
  for (const shot of result.screenshots) {
    console.log(`  screenshot ${shot.file} (${shot.bytes} bytes)`);
  }
  for (const observation of result.observations) {
    console.log(`  observed (not asserted): ${observation}`);
  }
  if (failed.length > 0) {
    for (const line of result.bucket.pageErrors.slice(-10)) console.log(`  pageerror: ${line}`);
    for (const line of result.bucket.failedRequests.slice(-10)) console.log(`  requestfailed: ${line}`);
    for (const line of result.bucket.consoleLines.slice(-15)) console.log(`  console: ${line}`);
  }
  return failed.length === 0;
}

async function main() {
  const options = parseArgs(process.argv.slice(2));
  if (!fs.existsSync(path.join(BUNDLE_DIR, 'index.html'))) {
    throw new Error(
      `no browser bundle at ${BUNDLE_DIR} (build it first: bash scripts/build-web-ui.sh)`,
    );
  }
  if (!fs.existsSync(SERVER_SCRIPT)) {
    throw new Error(`the static server script is missing: ${SERVER_SCRIPT}`);
  }
  if (options.evidence) fs.mkdirSync(options.evidence, { recursive: true });

  const serverLog = [];
  const child = spawn(
    'python3',
    [SERVER_SCRIPT, '--directory', BUNDLE_DIR, '--port', String(options.port)],
    { cwd: REPO_ROOT, stdio: ['ignore', 'pipe', 'pipe'] },
  );
  child.stdout.setEncoding('utf8');
  child.stderr.setEncoding('utf8');
  child.stdout.on('data', chunk => serverLog.push(String(chunk)));
  child.stderr.on('data', chunk => serverLog.push(String(chunk)));
  // Belt and braces: a killed process must still take the server down.
  process.on('exit', () => {
    if (child.exitCode === null) child.kill('SIGKILL');
  });

  let browser = null;
  const results = [];
  try {
    await waitForServer(options.url, child, options.timeout, serverLog);
    if (child.exitCode !== null) {
      throw new Error(
        `the static server exited with code ${child.exitCode} after answering; ` +
          `is port ${options.port} already in use by another process?`,
      );
    }
    console.log(
      `[probe] serving ${BUNDLE_DIR} at ${options.url} ` +
        `(playwright chromium, ${options.gpu ? 'real GPU (headed)' : 'SwiftShader'})`,
    );
    if (options.evidence) console.log(`[probe] evidence directory ${options.evidence}`);

    if (options.gpu && !process.env.DISPLAY) {
      throw new Error(
        '--gpu needs an X11/XWayland DISPLAY (this suite runs headed with the X11 ozone ' +
          'platform so Chromium uses the real adapter, not SwiftShader)',
      );
    }
    const { chromium } = loadPlaywright();
    browser = await chromium.launch({
      headless: !options.gpu,
      args: options.gpu ? [...GPU_BROWSER_ARGS] : [...BROWSER_ARGS],
    });
    if (options.case === 'all' || options.case === 'chrome') {
      for (const spec of VIEWPORT_CASES) {
        results.push(await runViewportCase(browser, options, spec));
      }
      results.push(await runResizeCase(browser, options));
    }
    // The desktop command set (`FIT`/`ZOOMIN`/`ZOOMOUT`/`LINE` on the wasm session,
    // `OPEN` through the host picker, the About overlay through the ribbon), driven
    // through the real chrome. The case lives in `web-ui-command-case.cjs` with these
    // page helpers.
    if (options.case === 'all' || options.case === 'command') {
      results.push(await runCommandCase(browser, options, {
        record, newPage, waitForSession, readErrorAlerts, checkNoErrorBanner, takeScreenshot,
      }));
    }
    // The Concept modelling profile: its own click-built 2D gestures, two Follow
    // Me meshes and a mesh Union, then a bounded 69-cell toolbar sweep. It is a
    // separate context so the command case's document cannot leak into it.
    if (options.case === 'all' || options.case === 'concept') {
      results.push(await runConceptCase(browser, options, {
        record, newPage, waitForSession, readErrorAlerts, checkNoErrorBanner, takeScreenshot,
      }));
    }
  } finally {
    if (browser !== null) await browser.close();
    await stopServer(child);
  }

  let passed = 0;
  let checks = 0;
  let failedChecks = 0;
  let observations = 0;
  for (const result of results) {
    if (printCase(result, options.verbose)) passed += 1;
    checks += result.checks.length;
    failedChecks += result.checks.filter(check => !check.ok).length;
    observations += result.observations.length;
  }
  console.log(
    `${failedChecks === 0 ? 'PASS' : 'FAIL'} ${passed}/${results.length} cases ` +
      `(${checks - failedChecks}/${checks} checks)`,
  );
  if (observations > 0) {
    console.log(
      `note: ${observations} observation(s) printed above are visible page state this suite does not ` +
        'assert (they are not part of the responsive-chrome contract).',
    );
  }

  const software = results.some(result => softwareRenderer(result.renderer?.renderer));
  if (software) {
    console.log(
      'note: this run rendered through SwiftShader (software rasterisation). ' +
        'It is layout/DOM evidence only - not GPU, pixel, performance or native-host acceptance.',
    );
  } else {
    console.log(
      'note: the reported adapter is real hardware. This is still UI/command evidence only - ' +
        'not pixel/golden, performance or native-host acceptance.',
    );
  }
  if (options.evidence) {
    console.log('note: the screenshots above are diagnostic artefacts, not visual acceptance.');
  }
  return failedChecks === 0 ? 0 : 1;
}

main()
  .then(code => {
    process.exitCode = code;
  })
  .catch(error => {
    console.error(`web-ui-smoke FAILED: ${error.message}`);
    process.exitCode = 1;
  });
