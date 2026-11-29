#!/usr/bin/env node
/*
 * Browser evidence for the **production `dom-canvas` flip** (`apps/app-web`).
 *
 * What it drives — only the exports the production session owns:
 *
 *   start(...)                        the real `CadSession` on the page `<canvas>`
 *   frame()                           one frame step (the rAF loop is the host's)
 *   invoke('cad_command', LINE)       the shared wire layer, real router
 *   probe_input(pointer_down/up × 2)  the desktop input seam (two captured points)
 *   invoke('cad_command', CONFIRM)    the confirmed LINE is a real entity
 *   shell_status()                    entityCount / tool / selection of that session
 *   invoke('cad_open_popup', about)   a real `PopupAck`, not `popup.host_unavailable`
 *   invoke('cad_close_popup')         the gate clears again
 *
 * and it asserts, in the page, that the **composited canvas changed** between the
 * frame before the LINE and the frame after it (a quantised pixel diff of two
 * screenshots of the canvas box — the same judge as `scripts/canvas-pixels.cjs`,
 * because a healthy session can present nothing and still report success).
 *
 * What it does NOT prove, and must never be read as:
 *
 *   - anything about GPU hardware: this launch forces ANGLE/SwiftShader, so the run
 *     is labelled `rendering=software` and is neither GPU nor performance evidence;
 *   - pixel/visual **correctness**: the diff only says *something was drawn*, and
 *     the screenshots are diagnostics, not visual acceptance;
 *   - the popup **overlay**: the harness page has no chrome, so the ack is asserted
 *     as data (`{accepted, kind, popup_label, payload}`) and never as pixels;
 *   - the worker (isolated) carrier, the native hosts, Android or any other engine:
 *     this is one Chromium build against one bundle, main-thread carrier;
 *   - the budget refusals: they are covered by `cargo test -p app-web` on the host
 *     (a browser run cannot allocate a 64 MiB file cheaply enough to be useful here);
 *   - anything about the **retention cost** unless `--open <dwg>` is passed: that
 *     optional case opens a real external drawing through the same in-place
 *     replacement and records the wasm heap it leaves behind (the number the
 *     released-database viewer never had to pay).
 *
 * Usage:
 *   node scripts/web-flip-evidence.cjs --bundle apps/app-web/dist \
 *     --evidence /tmp/opencode/yacr-flip-<UTC> [--port 8093] [--timeout 180000] [--verbose]
 *
 * The bundle must exist already (`bash scripts/build-web.sh`, which also leaves the
 * wasm-bindgen `web` output in `apps/app-web/web/pkg`); this script never builds it.
 * `playwright` is not a repository dependency: point `NODE_PATH` at its
 * `node_modules` (see `docs/ci.md`).
 */
'use strict';

const fs = require('node:fs');
const path = require('node:path');
const { spawn } = require('node:child_process');

const {
  BROWSER_ARGS,
  DEFAULT_PORT,
  DEFAULT_TIMEOUT_MS,
  FIRST_FRAME_FRAMES,
  LINE_POINTS,
  MIN_CHANGED_PIXELS,
  REPO_ROOT,
  SETTLE_FRAMES,
} = require('./lib/web-flip/config.cjs');
const { copyPkg, writeHarness } = require('./lib/web-flip/harness.cjs');
const {
  canvasBox,
  diffPixels,
  documentStatus,
  invoke,
  makeRecorder,
  probe,
  rememberPixels,
  render,
  shellStatus,
} = require('./lib/web-flip/page.cjs');
const { stopServer, waitForServer } = require('./lib/web-flip/server.cjs');
const { runCameraNavigation, runRetentionCase, startSession } = require('./lib/web-flip/steps.cjs');

function parseArgs(argv) {
  const options = {
    bundle: path.join(REPO_ROOT, 'apps', 'app-web', 'dist'),
    evidence: null,
    port: DEFAULT_PORT,
    timeout: DEFAULT_TIMEOUT_MS,
    open: null,
    verbose: false,
  };
  for (let index = 0; index < argv.length; index += 1) {
    const arg = argv[index];
    switch (arg) {
      case '--bundle':
        options.bundle = path.resolve(argv[++index]);
        break;
      case '--evidence':
        options.evidence = path.resolve(argv[++index]);
        break;
      case '--port':
        options.port = Number(argv[++index]);
        break;
      case '--timeout':
        options.timeout = Number(argv[++index]);
        break;
      case '--open':
        options.open = path.resolve(argv[++index]);
        break;
      case '--verbose':
        options.verbose = true;
        break;
      case '--help':
      case '-h':
        console.log(
          'usage: node scripts/web-flip-evidence.cjs [--bundle DIR] [--evidence DIR] ' +
            '[--port N] [--timeout MS] [--open FILE.dwg] [--verbose]',
        );
        process.exit(0);
        break;
      default:
        throw new Error(`unknown argument: ${arg}`);
    }
  }
  if (!Number.isInteger(options.port) || options.port <= 0) {
    throw new Error(`--port must be a positive integer, got ${options.port}`);
  }
  if (!options.evidence) {
    const stamp = new Date().toISOString().replace(/[-:]/g, '').replace(/\..*$/, 'Z');
    options.evidence = path.join('/tmp/opencode', `yacr-flip-${stamp}`);
  }
  return options;
}

function loadPlaywright() {
  try {
    return require('playwright');
  } catch (error) {
    throw new Error(
      `cannot resolve 'playwright': ${error.message}\n` +
        'install it outside the repo and run with NODE_PATH=<that dir>/node_modules',
    );
  }
}

async function main() {
  const options = parseArgs(process.argv.slice(2));
  fs.mkdirSync(options.evidence, { recursive: true });
  const site = path.join(options.evidence, 'site');
  fs.mkdirSync(site, { recursive: true });
  const artifacts = copyPkg(options.bundle, site);
  writeHarness(site);
  console.log(`[flip] evidence directory ${options.evidence}`);
  console.log(
    `[flip] bundle ${options.bundle} -> harness (wasm ${artifacts.wasmBytes} B, ` +
      `js ${artifacts.jsBytes} B)`,
  );

  const serverLog = [];
  const child = spawn(
    'python3',
    [path.join(REPO_ROOT, 'scripts', 'serve-web.py'), '--directory', site, '--port', String(options.port)],
    { cwd: REPO_ROOT, stdio: ['ignore', 'pipe', 'pipe'] },
  );
  child.stdout.setEncoding('utf8');
  child.stderr.setEncoding('utf8');
  child.stdout.on('data', chunk => serverLog.push(String(chunk)));
  child.stderr.on('data', chunk => serverLog.push(String(chunk)));
  process.on('exit', () => {
    if (child.exitCode === null) child.kill('SIGKILL');
  });

  const url = `http://127.0.0.1:${options.port}/`;
  const recorder = makeRecorder(options.verbose);
  const { record, checks } = recorder;
  let browser = null;
  let summary = null;
  try {
    await waitForServer(url, child, options.timeout, serverLog);
    const { chromium } = loadPlaywright();
    browser = await chromium.launch({ headless: true, args: [...BROWSER_ARGS] });
    const page = await browser.newPage({ viewport: { width: 1280, height: 800 } });
    const consoleLines = [];
    const pageErrors = [];
    page.on('console', message => consoleLines.push(`${message.type()}: ${message.text()}`));
    page.on('pageerror', error => pageErrors.push(String(error)));

    await page.goto(url, { waitUntil: 'load', timeout: options.timeout });
    await page.waitForFunction(() => window.__FLIP__ !== undefined, null, {
      timeout: options.timeout,
    });

    // --- 1. start the real session -------------------------------------
    const started = await startSession(page, record);

    // --- 2. the host frame loop ---------------------------------------
    const warm = await render(page, FIRST_FRAME_FRAMES);
    record(warm.presented > 0, 'frame() presented a frame', {
      presented: warm.presented,
      waited: warm.waited,
    });
    const afterWarm = await documentStatus(page);
    record(afterWarm.ok === true, 'document() is ok after the first frame', {
      label: afterWarm.label,
      batches: afterWarm.batches,
      presented: afterWarm.presented,
    });

    // --- 3. the canvas before the edit --------------------------------
    const box = await canvasBox(page);
    if (box === null || box.width < 64 || box.height < 64) {
      throw new Error(`no measurable canvas box: ${JSON.stringify(box)}`);
    }
    const before = await page.screenshot({ clip: box });
    fs.writeFileSync(path.join(options.evidence, 'canvas-01-before-line.png'), before);
    const beforeStats = await rememberPixels(page, before);

    // --- 4. LINE + two captured points + CONFIRM ----------------------
    const line = await invoke(page, 'cad_command', { command: 'LINE' });
    record(line.ok === true, 'invoke(cad_command, LINE) is accepted', line);

    const tool = await shellStatus(page);
    record(
      typeof tool.tool?.key === 'string' && tool.tool.key.startsWith('draw.'),
      'the router started a draw capture (shell_status().tool)',
      { tool: tool.tool?.key ?? null },
    );

    let sequence = 0;
    for (const [x, y] of LINE_POINTS) {
      sequence += 1;
      const down = await probe(page, {
        sequence,
        kind: 'pointer_down',
        x,
        y,
        button: 0,
      });
      sequence += 1;
      const up = await probe(page, { sequence, kind: 'pointer_up', x, y, button: 0 });
      record(
        down.ok === true && up.ok === true && down.accepted === true && up.accepted === true,
        `probe_input click (${x}, ${y}) is accepted`,
        { down, up },
      );
    }
    const confirmed = await invoke(page, 'cad_command', { command: 'CONFIRM' });
    record(confirmed.ok === true, 'invoke(cad_command, CONFIRM) is accepted', confirmed);
    await render(page, SETTLE_FRAMES);

    // --- 5. the document and the pixels really changed ----------------
    const status = await shellStatus(page);
    record(
      typeof status.entityCount === 'number' && status.entityCount > 4,
      'the confirmed LINE is a real entity (entityCount grew)',
      { entityCount: status.entityCount, tool: status.tool ?? null, error: status.error ?? null },
    );
    record(
      status.selection !== undefined && typeof status.selection.count === 'number',
      'shell_status() carries a real selection block',
      { count: status.selection?.count ?? null },
    );
    record(
      status.surfaceMode === 'dom-canvas' && status.canFit === true,
      'the carrier keys and canFit are reported',
      { surfaceMode: status.surfaceMode, canFit: status.canFit },
    );

    const after = await page.screenshot({ clip: box });
    fs.writeFileSync(path.join(options.evidence, 'canvas-02-after-line.png'), after);
    const diff = await diffPixels(page, after);
    record(
      typeof diff.changedPixels === 'number' && diff.changedPixels >= MIN_CHANGED_PIXELS,
      'the presented canvas changed (quantised pixel diff of the canvas box)',
      { ...diff, minChangedPixels: MIN_CHANGED_PIXELS, before: beforeStats },
    );

    // --- 6. the popup path -------------------------------------------
    const popup = await invoke(page, 'cad_open_popup', { kind: 'about' });
    record(
      popup.ok === true && popup.value?.accepted === true && popup.value?.kind === 'about',
      'invoke(cad_open_popup, about) returns a real PopupAck',
      popup.value ?? popup,
    );
    record(
      typeof popup.value?.popup_label === 'string' &&
        popup.value.popup_label === 'popup-1' &&
        popup.value?.existing === false,
      'the ack carries the frozen label and says this was a fresh open',
      { popup_label: popup.value?.popup_label, existing: popup.value?.existing },
    );
    record(
      popup.value?.payload?.kind === 'about' && typeof popup.value?.payload?.version === 'string',
      'the About payload is the build whose version is non-empty',
      popup.value?.payload ?? null,
    );
    const gated = await invoke(page, 'cad_command', { command: 'LINE' });
    record(
      gated.ok === false && String(gated.error).startsWith('popup.modal_open'),
      'the modal gate refuses CAD input while the popup is open',
      gated,
    );
    const gatedStatus = await shellStatus(page);
    record(
      gatedStatus.popup?.kind === 'about',
      'shell_status() projects the open popup',
      { popup: gatedStatus.popup ?? null },
    );
    const closed = await invoke(page, 'cad_close_popup', {});
    record(closed.ok === true && closed.value?.accepted === true, 'invoke(cad_close_popup) closes it', closed);
    const reopened = await invoke(page, 'cad_command', { command: 'CANCEL' });
    record(reopened.ok === true, 'input flows again once the gate is clear', reopened);
    const overlay = await page.screenshot({ fullPage: false });
    fs.writeFileSync(path.join(options.evidence, 'page-03-after-popup.png'), overlay);

    // --- 6a. the navigation exports the current chrome still calls -----
    const navigation = await runCameraNavigation(page, record);

    // --- 6b. the retention case (only with --open) ---------------------
    const retention = await runRetentionCase(page, options, record, box);

    // --- 7. the vocabulary and the refusal vocabulary -----------------
    const commands = await page.evaluate(() => JSON.parse(window.__FLIP__.mod.shell_commands()));
    record(
      Array.isArray(commands) &&
        ['LINE', 'FIT', 'ZOOMIN', 'ZOOMOUT', 'PAN'].every(name => commands.includes(name)),
      'shell_commands() advertises the router vocabulary',
      { count: commands.length, sample: commands.slice(0, 8) },
    );
    const aliases = await page.evaluate(() => JSON.parse(window.__FLIP__.mod.shell_aliases()));
    record(
      Array.isArray(aliases) && aliases.some(row => row.alias === 'L' && row.command === 'LINE'),
      'shell_aliases() carries the desktop alias rows',
      { count: aliases.length, sample: aliases.slice(0, 4) },
    );
    const shellCommand = await page.evaluate(() => {
      try {
        return { ok: true, value: JSON.parse(window.__FLIP__.mod.shell_command('ZOOMIN')) };
      } catch (error) {
        return { ok: false, error: String(error) };
      }
    });
    record(
      shellCommand.ok === true && shellCommand.value?.accepted === true,
      'shell_command(ZOOMIN) executes on the real session',
      shellCommand,
    );
    const refused = await page.evaluate(() => {
      try {
        return { ok: true, value: window.__FLIP__.mod.shell_command('FLOOPY') };
      } catch (error) {
        return { ok: false, error: String(error) };
      }
    });
    record(
      refused.ok === false && String(refused.error).includes('unsupported-runtime: cad_command'),
      'shell_command refuses an unknown name with the stable prefix',
      refused,
    );
    const notWire = await invoke(page, 'cad_status', {});
    record(notWire.ok === false, 'cad_status is not a wire command on this transport', notWire);

    // --- 8. measurements ---------------------------------------------
    const measured = await documentStatus(page);
    const final = await shellStatus(page);
    const renderer = await page.evaluate(() => {
      const scratch = document.createElement('canvas');
      const gl = scratch.getContext('webgl2');
      if (!gl) return null;
      const info = gl.getExtension('WEBGL_debug_renderer_info');
      const name = info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER);
      gl.getExtension('WEBGL_lose_context')?.loseContext();
      return String(name);
    });
    record(pageErrors.length === 0, 'no uncaught page error', pageErrors);
    record(measured.ok === true, 'document() is still ok at the end', {
      label: measured.label,
      entityCount: measured.entityCount,
      importCount: measured.importCount,
    });

    summary = {
      url,
      bundle: options.bundle,
      artifacts,
      rendering: /swiftshader|llvmpipe|software/i.test(renderer ?? '') ? 'software' : 'hardware',
      renderer,
      css: started.css,
      dpr: started.dpr,
      backing: started.backing,
      start: started.status,
      frames: { firstFrame: warm, settle: SETTLE_FRAMES },
      before: beforeStats,
      diff,
      document: measured,
      status: { entityCount: final.entityCount, camera: final.camera, canFit: final.canFit },
      navigation,
      popupAck: popup.value ?? null,
      retention,
      commands: commands.length,
      aliases: aliases.length,
      checks,
      consoleLines: consoleLines.slice(-40),
    };
  } catch (error) {
    record(false, 'the run completed without throwing', { error: String(error) });
    summary = { url, bundle: options.bundle, artifacts, checks, error: String(error) };
    process.exitCode = 1;
  } finally {
    if (browser !== null) await browser.close();
    await stopServer(child);
  }

  const failed = checks.filter(check => !check.ok).length;
  if (summary !== null) {
    fs.writeFileSync(
      path.join(options.evidence, 'summary.json'),
      `${JSON.stringify(summary, null, 2)}\n`,
    );
  }
  console.log(
    `${failed === 0 ? 'PASS' : 'FAIL'} ${checks.length - failed}/${checks.length} checks ` +
      `(evidence: ${options.evidence})`,
  );
  if (summary?.rendering === 'software') {
    console.log(
      'note: this run rendered through SwiftShader (software rasterisation): the pixel diff is ' +
        '"a frame reached the canvas", never GPU, colour or visual acceptance.',
    );
  }
  if (failed !== 0 && process.exitCode === undefined) process.exitCode = 1;
}

main().catch(error => {
  console.error(`web-flip-evidence failed: ${error.stack ?? error.message}`);
  process.exit(1);
});
