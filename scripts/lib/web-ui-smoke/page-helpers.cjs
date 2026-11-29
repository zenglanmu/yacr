'use strict';

/*
 * Page helpers and the check recorder of `scripts/web-ui-smoke.cjs`, kept in their
 * own module so every code file stays under the 500-line bound.
 */

const fs = require('node:fs');
const path = require('node:path');

function loadPlaywright() {
  try {
    return require('playwright');
  } catch (error) {
    throw new Error(
      `cannot resolve 'playwright': ${error.message}\n` +
        'install it outside the repo (`npm i playwright@1.64.1` in a scratch dir) and run with ' +
        'NODE_PATH=<that dir>/node_modules',
    );
  }
}

function parseArgs(argv) {
  const options = {
    url: null,
    port: null,
    evidence: null,
    timeout: DEFAULT_TIMEOUT_MS,
    verbose: false,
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
    } else {
      throw new Error(`unknown argument: ${flag}`);
    }
  }
  if (options.port === null) options.port = DEFAULT_PORT;
  if (options.url === null) options.url = `http://127.0.0.1:${options.port}/`;
  return options;
}

/** One recorded check: `ok` plus the label (and an optional measured detail). */
function record(checks, ok, label, detail) {
  checks.push({ ok: Boolean(ok), label, detail: detail === undefined ? null : detail });
  return Boolean(ok);
}

function describe(value) {
  if (typeof value === 'string') return value;
  try {
    return JSON.stringify(value);
  } catch (error) {
    return String(value);
  }
}

// --- page helpers ----------------------------------------------------------

function newPage(context, bucket) {
  return context.newPage().then(page => {
    page.setDefaultTimeout(30000);
    page.on('pageerror', error => bucket.pageErrors.push(String(error)));
    page.on('console', message => bucket.consoleLines.push(`${message.type()}: ${message.text()}`));
    page.on('requestfailed', request => {
      // A favicon 404 is not an asset the bundle needs; everything else is.
      if (!request.url().endsWith('/favicon.ico')) {
        bucket.failedRequests.push(`${request.url()} (${request.failure()?.errorText ?? 'failed'})`);
      }
    });
    return page;
  });
}

/** The resolved layout attribute, written once on `<html>` (`document.documentElement`). */
function readLayout(page) {
  return page.evaluate(() => {
    return {
      documentElement: document.documentElement.getAttribute('data-layout') ?? null,
      viewport: {
        width: window.innerWidth,
        height: window.innerHeight,
        dpr: window.devicePixelRatio || 1,
      },
    };
  });
}

/** The session is sized from one measurement: backing store = round(css * dpr). */
function canvasMatchesCss() {
  const canvas = document.getElementById('cad-canvas');
  if (!canvas) return false;
  const rect = canvas.getBoundingClientRect();
  const dpr = window.devicePixelRatio || 1;
  if (!(rect.width > 0) || !(rect.height > 0)) return false;
  return canvas.width > 0 && canvas.height > 0
    && Math.abs(canvas.width - Math.round(rect.width * dpr)) <= 1
    && Math.abs(canvas.height - Math.round(rect.height * dpr)) <= 1;
}

/**
 * Readiness: `<html>` has painted its layout attribute **and** the `dom-canvas`
 * carrier is live (the `<canvas>` only mounts once the host reports
 * `surfaceMode: "dom-canvas"`, and it only has a backing store once the wasm
 * session started and was handed a size).
 *
 * The last step waits for the geometry to *settle*: the start dock also collapses
 * once the session reports its document, so measuring the first matching frame
 * would assert the canvas size of a layout that is still moving. `settleMs` of an
 * unchanged `layout|rect|backing|dpr` key is the point being measured.
 */
async function waitForSession(page, timeout) {
  await page.waitForFunction(
    () => document.documentElement.hasAttribute('data-layout'),
    undefined,
    { timeout },
  );
  await page.waitForFunction(canvasMatchesCss, undefined, { timeout });
  await page.waitForFunction(
    settleMs => {
      const root = document.documentElement;
      const canvas = document.getElementById('cad-canvas');
      if (!canvas) return false;
      const rect = canvas.getBoundingClientRect();
      const dpr = window.devicePixelRatio || 1;
      const probe = window;
      if (!(canvas.width > 0) || !(canvas.height > 0)) return false;
      if (Math.abs(canvas.width - Math.round(rect.width * dpr)) > 1) return false;
      if (Math.abs(canvas.height - Math.round(rect.height * dpr)) > 1) return false;
      const key = [
        root.getAttribute('data-layout'),
        rect.width.toFixed(2),
        rect.height.toFixed(2),
        canvas.width,
        canvas.height,
        dpr,
      ].join('|');
      const state = probe.__yacrUiSmokeStable;
      if (!state || state.key !== key) {
        probe.__yacrUiSmokeStable = { key, since: performance.now() };
        return false;
      }
      return performance.now() - state.since >= settleMs;
    },
    250,
    { timeout },
  );
}

function readSurface(page) {
  return page.evaluate(() => {
    const rectOf = element => {
      if (!element) return null;
      const rect = element.getBoundingClientRect();
      return { x: rect.x, y: rect.y, width: rect.width, height: rect.height };
    };
    const canvas = document.getElementById('cad-canvas');
    return {
      surface: rectOf(document.querySelector('.native-input')),
      canvas: canvas === null
        ? null
        : {
          css: rectOf(canvas),
          backing: { width: canvas.width, height: canvas.height },
          inlineWidth: canvas.getAttribute('width'),
        },
      viewport: {
        width: window.innerWidth,
        height: window.innerHeight,
        dpr: window.devicePixelRatio || 1,
      },
    };
  });
}

/** A raw WebGL2 context on a scratch canvas: it only names the renderer. */
function readRenderer(page) {
  return page.evaluate(() => {
    const scratch = document.createElement('canvas');
    const gl = scratch.getContext('webgl2');
    if (!gl) return { webgl2: false, renderer: null };
    const info = gl.getExtension('WEBGL_debug_renderer_info');
    const renderer = info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER);
    gl.getExtension('WEBGL_lose_context')?.loseContext();
    return { webgl2: true, renderer: renderer === null ? null : String(renderer) };
  });
}

function softwareRenderer(renderer) {
  return /swiftshader|llvmpipe|softpipe|software/i.test(renderer ?? '');
}

async function takeScreenshot(page, directory, name) {
  const file = path.join(directory, name);
  await page.screenshot({ path: file, fullPage: false });
  const stats = fs.statSync(file);
  return { file, bytes: stats.size };
}

/**
 * The **visible** `role="alert"` text the page is showing right now.
 *
 * Every error surface the chrome has is one of these nodes: the desktop
 * `.statusbar__error`, the compact command bar's error row, the diagnostics
 * palette. A visible, non-empty one is the error banner; that is what this suite
 * asserts absent (`checkNoErrorBanner`) and also prints as an observation, so a
 * regression names itself instead of only failing a check.
 *
 * Hidden or empty alert nodes are not an error surface (the components render
 * `null` rather than an empty banner), and a read that throws returns a marker
 * that fails the assertion instead of quietly reporting "no banner".
 */
async function readErrorAlerts(page) {
  try {
    const alerts = page.locator('[role="alert"]');
    const count = await alerts.count();
    const texts = [];
    for (let index = 0; index < count; index += 1) {
      const alert = alerts.nth(index);
      if (!(await alert.isVisible())) continue;
      const text = (await alert.innerText()).trim();
      if (text.length > 0) texts.push(text);
    }
    return texts;
  } catch (error) {
    return [`<alert unreadable: ${error.message}>`];
  }
}

/** The banner must be absent: no visible `role="alert"` carries text. */
function checkNoErrorBanner(checks, alerts, when) {
  record(checks, alerts.length === 0, `no visible error banner after ${when}`, alerts);
}

/** `dom-canvas` sizing: the backing store must equal the CSS box x DPR. */
function canvasSizing(surface) {
  const canvas = surface.canvas;
  if (canvas === null) return { ok: false, detail: 'canvas#cad-canvas is missing' };
  const expectedWidth = Math.round(canvas.css.width * surface.viewport.dpr);
  const expectedHeight = Math.round(canvas.css.height * surface.viewport.dpr);
  const ok = canvas.backing.width > 0 && canvas.backing.height > 0
    && Math.abs(canvas.backing.width - expectedWidth) <= 1
    && Math.abs(canvas.backing.height - expectedHeight) <= 1;
  return {
    ok,
    detail: {
      backing: `${canvas.backing.width}x${canvas.backing.height}`,
      expected: `${expectedWidth}x${expectedHeight}`,
      css: `${canvas.css.width}x${canvas.css.height}`,
      dpr: surface.viewport.dpr,
    },
  };
}

/** All checks that do not depend on the layout mode. */
function checkCommon(checks, bucket, layoutInfo, surface, renderer, expectedLayout) {
  record(checks, bucket.pageErrors.length === 0, 'no uncaught page error', bucket.pageErrors);
  record(checks, bucket.failedRequests.length === 0, 'no failed non-favicon request', bucket.failedRequests);
  record(
    checks,
    layoutInfo.documentElement === expectedLayout,
    `data-layout is ${expectedLayout} on <html>`,
    { documentElement: layoutInfo.documentElement },
  );
  record(
    checks,
    renderer.webgl2 && typeof renderer.renderer === 'string' && renderer.renderer.length > 0,
    'WebGL2 renderer string is readable',
    renderer,
  );

  record(checks, surface.canvas !== null, 'canvas#cad-canvas exists', surface.canvas === null ? 'missing' : null);
  const sizing = canvasSizing(surface);
  record(checks, sizing.ok, 'canvas backing store is non-zero and equals CSS size x DPR', sizing.detail);
}

/** Existence / visibility / box of one region, without waiting for it to appear. */
async function regionInfo(page, selector) {
  const locator = page.locator(selector).first();
  const count = await page.locator(selector).count();
  if (count === 0) return { count, visible: false, box: null };
  const visible = await locator.isVisible();
  const box = visible ? await locator.boundingBox() : null;
  return { count, visible, box };
}

module.exports = {
  loadPlaywright,
  record,
  describe,
  newPage,
  readLayout,
  canvasMatchesCss,
  waitForSession,
  readSurface,
  readRenderer,
  softwareRenderer,
  takeScreenshot,
  readErrorAlerts,
  checkNoErrorBanner,
  checkCommon,
  canvasSizing,
  regionInfo,
};
