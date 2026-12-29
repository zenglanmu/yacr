// file-size-exempt: CommonJS session module; splitting needs a module boundary refactor
'use strict';

/*
 * The browser side of the command-conformance harness.
 *
 * It reuses the repository's existing `web-ui-smoke` page helpers for the two
 * shared operations (typing a real command and clicking the CAD partition) so
 * this lane cannot drift into a second input model. Everything else here is a
 * read-only measurement or a page-owned action (screenshot, pointer move, blur).
 */

const fs = require('node:fs');
const path = require('node:path');

const { BUNDLE_DIR } = require('./config.cjs');
const {
  clickPartition,
  partitionBox,
  readShellStatus,
} = require('../web-ui-command/helpers.cjs');
const { waitForServer, stopServer } = require('../../web-ui-server.cjs');

const sleep = ms => new Promise(resolve => { setTimeout(resolve, ms); });

function loadPlaywright() {
  try {
    return require('playwright');
  } catch (error) {
    throw new Error(
      `cannot resolve 'playwright': ${error.message}\n` +
        'install it outside the repo (e.g. npm i playwright@1.64.1 in /tmp/opencode/pw) and run with ' +
        'NODE_PATH=<that dir>/node_modules',
    );
  }
}

function startServer(serverScript, port, repoRoot) {
  const { spawn } = require('node:child_process');
  const log = [];
  const child = spawn(
    'python3',
    [serverScript, '--directory', BUNDLE_DIR, '--port', String(port)],
    { cwd: repoRoot, stdio: ['ignore', 'pipe', 'pipe'] },
  );
  child.stdout.setEncoding('utf8');
  child.stderr.setEncoding('utf8');
  child.stdout.on('data', chunk => log.push(String(chunk)));
  child.stderr.on('data', chunk => log.push(String(chunk)));
  return { child, log };
}

async function launchBrowser(browserArgs) {
  const { chromium } = loadPlaywright();
  return chromium.launch({ args: browserArgs });
}

async function newPage(browser, viewport, timeout) {
  const context = await browser.newContext({
    viewport: { ...viewport },
    deviceScaleFactor: 1,
    locale: 'en-US',
  });
  const page = await context.newPage();
  const bucket = { pageErrors: [], failedRequests: [], consoleLines: [] };
  page.on('pageerror', error => bucket.pageErrors.push(String(error)));
  page.on('requestfailed', request => {
    if (!request.url().includes('favicon')) bucket.failedRequests.push(`${request.url()}: ${request.failure()?.errorText}`);
  });
  page.on('console', message => bucket.consoleLines.push(`${message.type()}: ${message.text()}`));
  return { context, page, bucket, timeout };
}

async function gotoAndWait(page, url, timeout) {
  const response = await page.goto(url, { waitUntil: 'load', timeout });
  if (response === null || !response.ok()) {
    throw new Error(`the bundle URL did not load: ${url} -> ${response?.status() ?? 'no response'}`);
  }
  await page.waitForFunction(() => {
    const module = window.__YACR_CANVAS_MODULE__;
    return !!module && typeof module.shell_status === 'function';
  }, undefined, { timeout });
}

async function readStatus(page) {
  return readShellStatus(page);
}

/**
 * Call the live session's own `shell_command` export.
 *
 * This is the same shared gate/routing funnel the command line reaches, without
 * the completion UI. It is used only by the catalog router-smoke check, where the
 * question is "is this official name routed?", not "does the completion list
 * offer it?" (the deep specs answer the latter through the chrome).
 */
async function callShellCommand(page, command) {
  return page.evaluate(async text => {
    const module = window.__YACR_CANVAS_MODULE__;
    if (!module || typeof module.shell_command !== 'function') {
      return { ok: false, error: 'the session has no shell_command export' };
    }
    try {
      const answer = await module.shell_command(text);
      return { ok: true, answer: typeof answer === 'string' ? answer : JSON.stringify(answer) };
    } catch (error) {
      return { ok: false, error: String(error) };
    }
  }, command);
}

async function readShellCommands(page) {
  return page.evaluate(() => {
    const module = window.__YACR_CANVAS_MODULE__;
    if (!module || typeof module.shell_commands !== 'function') return null;
    try {
      const parsed = JSON.parse(module.shell_commands());
      return Array.isArray(parsed) ? parsed.map(item => String(item)) : null;
    } catch (error) {
      return null;
    }
  });
}

/**
 * End any capture/modal and create a blank document between catalog commands.
 *
 * Escape is the chrome key that can dismiss a modal; `CANCEL`/`NEW` are the
 * router's own words. The result is observed, not assumed: a command that leaves
 * a modal open would otherwise poison every later smoke.
 */
async function resetRouterState(page) {
  await page.keyboard.press('Escape').catch(() => {});
  await page.waitForTimeout(60);
  const cancel = await callShellCommand(page, 'CANCEL');
  const fresh = await callShellCommand(page, 'NEW');
  await page.waitForTimeout(40);
  return { cancel, fresh };
}

/** Whether the page still has a live CAD session (not merely a loaded module). */
async function sessionAlive(page) {
  return page.evaluate(() => {
    const module = window.__YACR_CANVAS_MODULE__;
    if (!module || typeof module.shell_status !== 'function') return false;
    try {
      const status = JSON.parse(module.shell_status());
      if (!status || typeof status !== 'object') return false;
      return !/no live CAD session/i.test(String(status.error ?? ''));
    } catch (error) {
      return false;
    }
  }).catch(() => false);
}

async function waitForTool(page, timeout, predicate) {
  try {
    await page.waitForFunction(source => {
      const module = window.__YACR_CANVAS_MODULE__;
      if (!module || typeof module.shell_status !== 'function') return false;
      let status;
      try {
        status = JSON.parse(module.shell_status());
      } catch (error) {
        return false;
      }
      const tool = status?.tool;
      if (!tool || typeof tool !== 'object') return false;
      if (source.key && tool.key !== source.key) return false;
      if (source.prefix && !String(tool.key ?? '').startsWith(source.prefix)) return false;
      return true;
    }, predicate, { timeout });
    return (await readStatus(page))?.tool ?? null;
  } catch (error) {
    return null;
  }
}

async function waitForEntityCount(page, minimum, timeout) {
  try {
    await page.waitForFunction(value => {
      const module = window.__YACR_CANVAS_MODULE__;
      if (!module || typeof module.shell_status !== 'function') return false;
      try {
        const count = JSON.parse(module.shell_status()).entityCount;
        return typeof count === 'number' && count > value;
      } catch (error) {
        return false;
      }
    }, minimum, { timeout });
    return true;
  } catch (error) {
    return false;
  }
}

async function waitForNoTool(page, timeout) {
  try {
    await page.waitForFunction(() => {
      const module = window.__YACR_CANVAS_MODULE__;
      if (!module || typeof module.shell_status !== 'function') return false;
      try {
        return JSON.parse(module.shell_status()).tool == null;
      } catch (error) {
        return false;
      }
    }, undefined, { timeout });
    return true;
  } catch (error) {
    return false;
  }
}

async function waitForField(page, timeout) {
  await page.waitForFunction(() => {
    const input = document.getElementById('cad-command');
    return !!input && !input.disabled;
  }, undefined, { timeout });
}

/** Type a real command name, select its exact completion row, and press Enter. */
async function typeCommandName(page, timeout, text) {
  const field = page.locator('#cad-command');
  await field.waitFor({ state: 'visible', timeout });
  await waitForField(page, timeout);
  await field.click();
  await field.fill('');
  await page.waitForTimeout(80);
  await field.pressSequentially(text, { delay: 20 });
  // The completion list is derived from the draft in a React effect. Wait for it
  // to settle, then pick the **exact** row: pressing Enter while a longer name is
  // highlighted submits that longer name (`OPTIONS` -> `-INPUTSEARCHOPTIONS`).
  await page.waitForTimeout(300);
  const rows = await page.evaluate(() => [...document.querySelectorAll('.completion')].map(node => ({
    id: (node.querySelector('.completion__id')?.textContent ?? '').trim(),
    selected: node.getAttribute('aria-selected') === 'true',
  })));
  const wanted = text.trim().toUpperCase();
  const index = rows.findIndex(row => row.id.toUpperCase() === wanted);
  if (index < 0) {
    // No exact row means the command line cannot select this name without
    // inventing a different command. Do not press Enter: that would run the
    // highlighted longer name and report a false result.
    await field.fill('');
    return { submitted: false, offered: false, text, rows };
  }
  if (rows[index].selected !== true) {
    await page.locator('.completion').nth(index).click();
    await page.waitForTimeout(100);
  }
  await field.press('Enter');
  await sleep(250);
  return { submitted: true, offered: true, text, rows };
}

/**
 * Submit one raw line exactly as typed.
 *
 * Used for **answers** (a coordinate, `C`, `2.5`, `3P`) where the line is not a
 * command name. The command line still owns the submit, so this measures the
 * production path; it never calls the session directly.
 */
async function submitRawLine(page, timeout, text) {
  const field = page.locator('#cad-command');
  await field.waitFor({ state: 'visible', timeout });
  await waitForField(page, timeout);
  await field.click();
  await field.fill('');
  await page.waitForTimeout(100);
  await field.pressSequentially(text, { delay: 25 });
  await page.waitForTimeout(100);
  await field.press('Enter');
  await sleep(250);
}

async function freshDocument(page, timeout) {
  // A previous check may have left a modal, a panel or a tool behind. The
  // session's own CANCEL is the production cancel for an active capture (an
  // in-canvas text editor can otherwise keep the command line from offering
  // NEW); Escape then closes any dialog. Both are cleanup only, never a
  // measurement.
  await page.evaluate(() => {
    const module = window.__YACR_CANVAS_MODULE__;
    if (module && typeof module.shell_command === 'function') {
      try { return module.shell_command('CANCEL'); } catch (error) { return String(error); }
    }
    return null;
  }).catch(() => {});
  await page.waitForTimeout(120);
  for (let attempt = 0; attempt < 3; attempt += 1) {
    await page.keyboard.press('Escape').catch(() => {});
    await page.waitForTimeout(80);
    const dialogs = await page.locator('[role="dialog"]').count().catch(() => 0);
    if (dialogs === 0) break;
  }
  const entry = await typeCommandName(page, timeout, 'NEW');
  if (!entry.submitted) throw new Error(`NEW is not offered by the command line: ${JSON.stringify(entry.rows)}`);
  await page.waitForTimeout(350);
  return readStatus(page);
}

async function moveFraction(page, box, fx, fy) {
  await page.mouse.move(box.x + box.width * fx, box.y + box.height * fy);
  await page.waitForTimeout(220);
}

async function clickFraction(page, box, fx, fy) {
  await clickPartition(page, box, { fx, fy });
  await page.waitForTimeout(220);
}

async function canvasRect(page) {
  return page.evaluate(() => {
    const canvas = document.getElementById('cad-canvas');
    if (!canvas) return null;
    const box = canvas.getBoundingClientRect();
    if (box.width < 4 || box.height < 4) return null;
    return {
      x: Math.round(box.x),
      y: Math.round(box.y),
      width: Math.round(box.width),
      height: Math.round(box.height),
    };
  });
}

/**
 * Convert a world point to viewport CSS pixels for the *current* canvas.
 *
 * The session's `cad_status.camera` is the authoritative view (`center` is the
 * world point at the canvas centre, `scale` is world units per logical pixel).
 * The rect is re-read on every call: the command line and tool chrome re-lay out
 * after a command starts, so a box captured earlier would map the same world
 * point to the wrong pixels. `deviceScaleFactor` is 1 in this harness, so CSS px
 * and logical px are the same.
 *
 * `world` may be `{x, y}` or `[x, y, z?]`; the world z is ignored.
 */
async function worldToScreen(page, world) {
  const point = Array.isArray(world)
    ? { x: Number(world[0]), y: Number(world[1]) }
    : { x: Number(world?.x), y: Number(world?.y) };
  if (!Number.isFinite(point.x) || !Number.isFinite(point.y)) {
    throw new Error(`worldToScreen needs a finite world point, got ${JSON.stringify(world)}`);
  }
  const rect = await canvasRect(page);
  if (rect === null) throw new Error('the CAD canvas has no measurable box');
  // The `dom-canvas` session learns its input surface size from the page's
  // resize report. A tool-prompt/chrome re-layout can shrink `#cad-canvas`
  // without that report reaching the session, and then the session maps pointer
  // coordinates at the previous size — the DOM rect and the live mapping would
  // disagree. Apply the *current* rect through the production `resize` export
  // (presenter + `set_canvas_metrics`) before converting, so the rect and the
  // session's mapping describe the same surface. This touches no document state
  // and does not move the camera (center/scale are unchanged).
  await page.evaluate(([width, height]) => {
    const module = window.__YACR_CANVAS_MODULE__;
    if (!module || typeof module.resize !== 'function') return;
    const dpr = typeof window.devicePixelRatio === 'number' && window.devicePixelRatio > 0
      ? window.devicePixelRatio
      : 1;
    try {
      module.resize(width, height, dpr);
    } catch (error) {
      // No live session to size: the camera read below still reports whether a
      // conversion is possible, and it fails loudly if not.
    }
  }, [rect.width, rect.height]);
  await sleep(120);
  const camera = (await readStatus(page))?.camera;
  if (!camera || !Array.isArray(camera.center) || !Number.isFinite(camera.scale)) {
    throw new Error('the live session reports no camera to convert a world point');
  }
  const [cx, cy] = camera.center;
  return {
    x: rect.x + rect.width / 2 + (point.x - cx) * camera.scale,
    y: rect.y + rect.height / 2 - (point.y - cy) * camera.scale,
  };
}

async function captureCanvas(page, rect, file) {
  const bytes = await page.screenshot({ clip: rect });
  if (file) {
    fs.mkdirSync(path.dirname(file), { recursive: true });
    fs.writeFileSync(file, bytes);
  }
  return { file, bytes: bytes.length, bytesRaw: bytes };
}

/**
 * Visible prompt text from the chrome's prompt surfaces.
 *
 * Only surfaces that can carry an **active** tool prompt are read: the status
 * bar's tool chip (identity/progress), the command window's `[data-tool-prompt]`
 * row, a dynamic-input/tooltip overlay, and the command history from this fresh
 * document. Ribbon buttons, palettes, the start panel, notices and the
 * completion list are excluded; a command name printed on a button is not a
 * prompt.
 */
async function readPromptText(page) {
  return page.evaluate(() => {
    const selectors = [
      '.statusbar__tool',
      '[data-tool-prompt]',
      '.dynamic-input',
      '[class*="dynamic-input"]',
      '[role="tooltip"]',
      '.command-history',
    ];
    const parts = [];
    const seen = new Set();
    const add = element => {
      if (!element || seen.has(element)) return;
      seen.add(element);
      const style = getComputedStyle(element);
      if (style.display === 'none' || style.visibility === 'hidden' || style.opacity === '0') return;
      const box = element.getBoundingClientRect();
      if (box.width <= 0 || box.height <= 0) return;
      const text = (element.innerText ?? element.textContent ?? '').trim();
      if (text) parts.push(text);
    };
    for (const selector of selectors) document.querySelectorAll(selector).forEach(add);
    return [...new Set(parts)].join(' \n ');
  });
}

async function readStatusbarCoords(page) {
  return page.locator('.statusbar__coords .mono').first().textContent().catch(() => null);
}

async function readVisibleAlerts(page) {
  return page.locator('[role="alert"]').allTextContents().catch(() => []);
}

/**
 * Find a coordinate-shaped visible label near `point` (viewport CSS px).
 *
 * This is the dynamic-input requirement made observable without dictating a
 * component: the label may live in any element, but it must be visible, outside
 * the status bar / command region, and within `maxDistance` of the pointer.
 */
async function findNearCursorCoordinate(page, point, maxDistance) {
  return page.evaluate(args => {
    const { x, y, maxDistance } = args;
    const excluded = ['.statusbar', '.command-line', '.command-region', '.command-history',
      '.ribbon', '.palette', '.nav-rail', '.layout-tabs', '.menu', '.start-panel',
      '.properties', '.layers-palette', '.completion'];
    const pattern = /(?:#|@)?-?\d+(?:\.\d+)?\s*,\s*-?\d+(?:\.\d+)?(?:\s*,\s*-?\d+(?:\.\d+)?)?/;
    const found = [];
    const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    while (walk.nextNode()) {
      const text = (walk.currentNode.textContent ?? '').trim();
      if (!text || !pattern.test(text)) continue;
      const element = walk.currentNode.parentElement;
      if (!element) continue;
      if (excluded.some(selector => element.closest(selector) !== null)) continue;
      const style = getComputedStyle(element);
      if (style.display === 'none' || style.visibility === 'hidden' || style.opacity === '0') continue;
      const box = element.getBoundingClientRect();
      if (box.width <= 0 || box.height <= 0) continue;
      const cx = box.x + box.width / 2;
      const cy = box.y + box.height / 2;
      const distance = Math.hypot(cx - x, cy - y);
      if (distance <= maxDistance) {
        found.push({ text, x: cx, y: cy, distance: Math.round(distance * 10) / 10 });
      }
    }
    found.sort((a, b) => a.distance - b.distance);
    return found.slice(0, 5);
  }, { x: point.x, y: point.y, maxDistance });
}

async function focusCanvas(page) {
  await page.evaluate(() => {
    const input = document.getElementById('cad-command');
    if (input) input.blur();
  });
  await page.waitForTimeout(80);
}

async function confirmWithEnter(page, timeout) {
  await focusCanvas(page);
  await page.keyboard.press('Enter');
  await page.waitForTimeout(300);
  return waitForNoTool(page, timeout);
}

async function selectAllRows(page, timeout) {
  const entry = await typeCommandName(page, timeout, 'SELECTALL');
  if (!entry.submitted) throw new Error(`SELECTALL is not offered by the command line: ${JSON.stringify(entry.rows)}`);
  await page.waitForTimeout(250);
  return (await readStatus(page))?.selection ?? null;
}

function parsePointLabel(value) {
  if (typeof value !== 'string') return null;
  const parts = value.split(',').map(part => Number(part.trim()));
  if (parts.length !== 3 || !parts.every(Number.isFinite)) return null;
  return parts;
}

function parseNumber(value) {
  if (typeof value !== 'string' && typeof value !== 'number') return null;
  const parsed = Number(value);
  return Number.isFinite(parsed) ? parsed : null;
}

async function checkBundle() {
  if (!fs.existsSync(path.join(BUNDLE_DIR, 'index.html'))) {
    throw new Error(`no browser bundle at ${BUNDLE_DIR} (build it first: bash scripts/build-web-ui.sh)`);
  }
}

module.exports = {
  sleep,
  loadPlaywright,
  startServer,
  stopServer,
  waitForServer,
  launchBrowser,
  newPage,
  gotoAndWait,
  readStatus,
  callShellCommand,
  readShellCommands,
  resetRouterState,
  sessionAlive,
  waitForTool,
  waitForEntityCount,
  waitForNoTool,
  waitForField,
  typeCommandName,
  submitRawLine,
  freshDocument,
  partitionBox,
  moveFraction,
  clickFraction,
  canvasRect,
  worldToScreen,
  captureCanvas,
  readPromptText,
  readStatusbarCoords,
  readVisibleAlerts,
  findNearCursorCoordinate,
  focusCanvas,
  confirmWithEnter,
  selectAllRows,
  parsePointLabel,
  parseNumber,
  checkBundle,
};
