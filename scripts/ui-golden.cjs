#!/usr/bin/env node
/*
 * Domain chrome golden screenshots (ADR-0053 D7).
 *
 * Captures the four domain profiles at one fixed viewport and compares them with
 * the checked-in baseline in `apps/desktop-ui/test/golden/ui/`. The baselines are
 * **our own** screenshots (never the reference applications' manual images,
 * which are copyrighted and not in this repository).
 *
 * What this proves: the rendered DOM chrome (tabs, panels, palette, placeholder
 * card) is stable at the captured viewport and that switching domains still
 * changes the profile. What it does NOT prove: GPU rendering, pixels of the CAD
 * surface, performance, or any real Windows/macOS/Android/Web acceptance. The
 * page is Chromium + SwiftShader/software; treat every diff as layout evidence.
 *
 * Usage:
 *   node scripts/ui-golden.cjs --url http://127.0.0.1:8090/ --out /tmp/ui-golden
 *   node scripts/ui-golden.cjs --url ... --update     # rewrite the baselines
 *   node scripts/ui-golden.cjs --url ... --out DIR --open fixtures/dwg/synthetic-four-lines.dwg
 *       # acceptance capture with a live document; never compares/rewrites baselines
 *   node scripts/ui-golden.cjs ... --open <file> --menu 3
 *       # also capture `mechanical-menu.png` with the fourth menu bar menu open
 *
 * Requires a Chromium build. `CHROME_BIN` wins; otherwise the newest
 * `~/.cache/ms-playwright/chromium_headless_shell-<build>/chrome-headless-shell-linux64/chrome-headless-shell`
 * is used. Chromium's CDP is spoken directly (no Playwright dependency).
 */
'use strict';

const { spawn } = require('node:child_process');
const { once } = require('node:events');
const { existsSync, readdirSync, mkdirSync, writeFileSync, readFileSync } = require('node:fs');
const { tmpdir, homedir } = require('node:os');
const { join, basename } = require('node:path');
const { pathToFileURL } = require('node:url');
const { setTimeout: sleep } = require('node:timers/promises');

const ROOT = join(__dirname, '..');
const BASELINE_DIR = join(ROOT, 'apps', 'desktop-ui', 'test', 'golden', 'ui');
const VIEWPORT = { width: 1600, height: 1000 };
const DOMAINS = [
  { id: 'cad2d', row: 0, label: '2D drafting (AutoCAD profile)' },
  { id: 'bim', row: 1, label: 'BIM ribbon (Revit profile)' },
  { id: 'concept', row: 2, label: 'Concept domain (SketchUp profile)' },
  { id: 'mechanical', row: 3, label: 'Mechanical CommandManager (SolidWorks profile)' },
  { id: 'assembly', row: 4, label: 'Assembly CommandManager (SolidWorks profile)' },
  { id: 'drawing', row: 5, label: 'Drawing sheet (SolidWorks profile)' },
];
// A pixel is "different" when any channel moves more than this. Anti-aliasing
// and font hinting move a few pixels around glyph edges; the ratio gate below is
// what catches a real layout/profile change.
const PIXEL_DELTA = 12;
const MAX_DIFF_RATIO = 0.02;

function parseArgs(argv) {
  const options = { update: false, url: 'http://127.0.0.1:8090/', out: null, open: null, menu: null, background: null, manager: null, managerRow: null, trayScroll: null, view: null, commands: [], postCommands: [], layoutTab: null, tab: null, variants: false, status: false };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === '--update') options.update = true;
    else if (arg === '--url') options.url = argv[++i];
    else if (arg === '--out') options.out = argv[++i];
    // Acceptance capture: open one fixture in the live wasm session, then take
    // the four profile shots with a document. This mode never compares or
    // rewrites the checked-in baselines (they are the document-less layout
    // baseline); it is explicit evidence, not a golden update.
    else if (arg === '--open') options.open = argv[++i];
    else if (arg === '--menu') options.menu = Number.parseInt(argv[++i], 10);
    else if (arg === '--background') options.background = argv[++i];
    else if (arg === '--manager') options.manager = Number.parseInt(argv[++i], 10);
    // Optional follow-up click inside the opened manager panel (a real row button).
    else if (arg === '--manager-row') options.managerRow = Number.parseInt(argv[++i], 10);
    // Optional scroll of the left tray (so a capture can show a lower panel).
    else if (arg === '--tray-scroll') options.trayScroll = Number.parseInt(argv[++i], 10);
    else if (arg === '--view') options.view = argv[++i];
    else if (arg === '--command') options.commands.push(argv[++i]);
    else if (arg === '--layout-tab') options.layoutTab = Number.parseInt(argv[++i], 10);
    else if (arg === '--post-command') options.postCommands.push(argv[++i]);
    else if (arg === '--tab') options.tab = Number.parseInt(argv[++i], 10);
    else if (arg === '--variants') options.variants = true;
    else if (arg === '--status') options.status = true;
    else throw new Error(`unknown argument ${arg}`);
  }
  if (!options.out) options.out = join(tmpdir(), 'yacr-ui-golden');
  return options;
}

function findChrome() {
  if (process.env.CHROME_BIN) return process.env.CHROME_BIN;
  const cache = join(homedir(), '.cache', 'ms-playwright');
  if (!existsSync(cache)) {
    throw new Error('no Chromium found: set CHROME_BIN or install a Playwright Chromium');
  }
  const candidates = readdirSync(cache)
    .filter(name => name.startsWith('chromium_headless_shell-'))
    .sort()
    .reverse()
    .map(name => join(cache, name, 'chrome-headless-shell-linux64', 'chrome-headless-shell'))
    .filter(existsSync);
  if (!candidates.length) throw new Error('no chrome-headless-shell under ~/.cache/ms-playwright');
  return candidates[0];
}

async function launchChrome(bin, userDataDir) {
  const child = spawn(bin, [
    '--headless',
    '--disable-gpu',
    '--no-sandbox',
    '--hide-scrollbars',
    `--window-size=${VIEWPORT.width},${VIEWPORT.height}`,
    '--remote-debugging-port=0',
    `--user-data-dir=${userDataDir}`,
    'about:blank',
  ], { stdio: ['ignore', 'ignore', 'pipe'] });
  const endpoint = await new Promise((resolve, reject) => {
    let buffer = '';
    const timer = setTimeout(() => reject(new Error(`Chromium did not announce CDP:\n${buffer}`)), 15000);
    child.stderr.setEncoding('utf8');
    child.stderr.on('data', chunk => {
      buffer += chunk;
      const match = buffer.match(/DevTools listening on (ws:\/\/\S+)/);
      if (match) {
        clearTimeout(timer);
        resolve(match[1]);
      }
    });
    child.on('exit', code => reject(new Error(`Chromium exited early (${code}):\n${buffer}`)));
  });
  const host = new URL(endpoint).host;
  return { child, httpBase: `http://${host}` };
}

function connect(url) {
  return new Promise((resolve, reject) => {
    const socket = new WebSocket(url);
    const pending = new Map();
    let next = 0;
    socket.onmessage = event => {
      const message = JSON.parse(event.data);
      const waiter = pending.get(message.id);
      if (!waiter) return;
      pending.delete(message.id);
      message.error ? waiter.reject(new Error(JSON.stringify(message.error))) : waiter.resolve(message.result);
    };
    socket.onerror = reject;
    socket.onopen = () => resolve({
      socket,
      send(method, params = {}) {
        return new Promise((res, rej) => {
          const id = ++next;
          pending.set(id, { resolve: res, reject: rej });
          socket.send(JSON.stringify({ id, method, params }));
        });
      },
    });
  });
}

async function evaluate(client, expression) {
  const result = await client.send('Runtime.evaluate', {
    expression,
    returnByValue: true,
    awaitPromise: true,
  });
  if (result.exceptionDetails) throw new Error(JSON.stringify(result.exceptionDetails));
  return result.result.value;
}

async function waitFor(client, expression, label, timeout = 20000) {
  const deadline = Date.now() + timeout;
  while (Date.now() < deadline) {
    if (await evaluate(client, expression)) return;
    await sleep(150);
  }
  throw new Error(`timed out waiting for ${label}`);
}

async function capture(client, path) {
  const result = await client.send('Page.captureScreenshot', { format: 'png', captureBeyondViewport: false });
  writeFileSync(path, Buffer.from(result.data, 'base64'));
}

async function chooseDomain(client, row) {
  await evaluate(client, `document.querySelector('.domain-switcher__button').click()`);
  await waitFor(client, `document.querySelectorAll('.domain-switcher__row').length >= 4`, 'domain menu');
  await evaluate(client, `document.querySelectorAll('.domain-switcher__row')[${row}].click()`);
  await sleep(350);
}

/**
 * Open one drawing file in the live wasm session (acceptance capture only).
 *
 * The page's `OPEN` uses a file input; CDP can drive that, but the session's own
 * `open_bytes` export is the same entry that input reaches, so this calls it
 * directly with the fixture's bytes. It is not a command shortcut: the label and
 * entity count still come from the session's status after the open.
 */
async function openFixture(client, file) {
  const label = basename(file);
  const encoded = readFileSync(file).toString('base64');
  const answer = await evaluate(client, `(async () => {
    const module = window.__YACR_CANVAS_MODULE__;
    if (!module || typeof module.open_bytes !== 'function') throw new Error('no open_bytes export');
    const canvas = document.getElementById('cad-canvas');
    if (!canvas) throw new Error('no #cad-canvas element');
    const rect = canvas.getBoundingClientRect();
    const binary = atob(${JSON.stringify(encoded)});
    const bytes = new Uint8Array(binary.length);
    for (let i = 0; i < binary.length; i += 1) bytes[i] = binary.charCodeAt(i);
    return String(await module.open_bytes(
      'cad-canvas', ${JSON.stringify(label)}, rect.width, rect.height,
      window.devicePixelRatio || 1, bytes,
    ));
  })()`);
  await waitFor(client, `(() => {
    const module = window.__YACR_CANVAS_MODULE__;
    if (!module || typeof module.shell_status !== 'function') return false;
    try {
      const status = JSON.parse(module.shell_status());
      return typeof status.documentLabel === 'string' && status.documentLabel.length > 0;
    } catch (error) { return false; }
  })()`, 'the opened document');
  // The provenance card is a real notice, not chrome; dismiss it so the
  // acceptance shot shows the shell rather than the one-time card.
  await evaluate(client, `(() => {
    const button = document.querySelector('.format-notice__actions button');
    if (button) button.click();
    return true;
  })()`);
  await sleep(900);
  return answer;
}

async function compare(actual, expected) {
  const { decodePng } = await import(pathToFileURL(join(ROOT, 'scripts', 'web-pixels.mjs')).href);
  const a = decodePng(actual);
  const b = decodePng(expected);
  if (a.width !== b.width || a.height !== b.height) {
    return { ok: false, reason: `size ${a.width}x${a.height} != ${b.width}x${b.height}` };
  }
  let different = 0;
  for (let i = 0; i < a.pixels.length; i += a.channels) {
    const delta = Math.max(
      Math.abs(a.pixels[i] - b.pixels[i]),
      Math.abs(a.pixels[i + 1] - b.pixels[i + 1]),
      Math.abs(a.pixels[i + 2] - b.pixels[i + 2]),
    );
    if (delta > PIXEL_DELTA) different += 1;
  }
  const total = a.width * a.height;
  const ratio = different / total;
  return { ok: ratio <= MAX_DIFF_RATIO, ratio, different, total };
}

async function main() {
  const options = parseArgs(process.argv.slice(2));
  const bin = findChrome();
  mkdirSync(options.out, { recursive: true });
  mkdirSync(BASELINE_DIR, { recursive: true });
  const profile = join(tmpdir(), `yacr-ui-golden-profile-${process.pid}`);
  const { child, httpBase } = await launchChrome(bin, profile);
  let failures = 0;
  try {
    const targets = await (await fetch(`${httpBase}/json/list`)).json();
    const page = targets.find(target => target.type === 'page');
    if (!page) throw new Error('Chromium exposed no page target');
    const client = await connect(page.webSocketDebuggerUrl);
    await client.send('Page.enable');
    await client.send('Runtime.enable');
    await client.send('Page.navigate', { url: options.url });
    await waitFor(client, `Boolean(document.querySelector('.domain-switcher__button'))`, 'the domain switcher');
    await evaluate(client, `document.fonts ? document.fonts.ready.then(() => true) : true`);
    await sleep(600);
    if (options.open) {
      await openFixture(client, options.open);
      console.log(`opened ${basename(options.open)} in the live session`);
      if (options.background) {
        const answer = await evaluate(client, `(() => {
          const module = window.__YACR_CANVAS_MODULE__;
          return String(module.invoke('cad_set_setting', JSON.stringify({
            key: 'backgroundModel', value: ${JSON.stringify(options.background)},
          })));
        })()`);
        if (/"ok"\s*:\s*false/.test(answer)) throw new Error(`background write refused: ${answer}`);
        console.log(`model background: ${options.background}`);
        await sleep(400);
      }
      if (options.view) {
        const answer = await evaluate(client, `(() => {
          const module = window.__YACR_CANVAS_MODULE__;
          return String(module.invoke('cad_standard_view', JSON.stringify({ view: ${JSON.stringify(options.view)} })));
        })()`);
        if (/"ok"\s*:\s*false/.test(answer)) throw new Error(`standard view refused: ${answer}`);
        console.log(`standard view: ${options.view}`);
        await sleep(900);
      }
      if (options.status) {
        const status = await evaluate(client, `window.__YACR_CANVAS_MODULE__.shell_status()`);
        const parsed = JSON.parse(status);
        console.log(`constraintGlyphs: ${JSON.stringify(parsed.constraintGlyphs ?? null)} count=${parsed.constraintCount ?? 0}`);
      }
      for (const command of options.commands) {
        const answer = await evaluate(client, `(async () => {
          const module = window.__YACR_CANVAS_MODULE__;
          return String(await module.invoke('cad_command', JSON.stringify({ command: ${JSON.stringify(command)} })));
        })()`);
        if (/"ok"\s*:\s*false/.test(answer)) throw new Error(`command refused: ${answer}`);
        console.log(`command: ${command}`);
        await sleep(900);
      }
    }

    for (const domain of DOMAINS) {
      const before = await evaluate(client, `document.documentElement.dataset.domain`);
      if (before !== domain.id) await chooseDomain(client, domain.row);
      const current = await evaluate(client, `document.documentElement.dataset.domain`);
      if (current !== domain.id) throw new Error(`${domain.id}: rendered domain is ${current}`);
      if (Number.isInteger(options.layoutTab)) {
        await evaluate(client, `document.querySelectorAll('.layout-tab')[${options.layoutTab}].click()`);
        await sleep(900);
        console.log(`layout tab (${domain.id}): ${options.layoutTab}`);
        for (const command of options.postCommands) {
          const answer = await evaluate(client, `(async () => {
            const module = window.__YACR_CANVAS_MODULE__;
            return String(await module.invoke('cad_command', JSON.stringify({ command: ${JSON.stringify(command)} })));
          })()`);
          if (/"ok"\s*:\s*false/.test(answer)) throw new Error(`post command refused: ${answer}`);
          console.log(`post command (${domain.id}): ${command}`);
          await sleep(900);
        }
      }
      if ((domain.id === 'mechanical' || domain.id === 'assembly' || domain.id === 'drawing') && Number.isInteger(options.tab)) {
        await evaluate(client, `document.querySelectorAll('.ribbon-tab')[${options.tab}].click()`);
        await sleep(250);
      }
      if (Number.isInteger(options.trayScroll)) {
        await evaluate(client, `(() => {
          const tray = document.querySelector('.concept-tray');
          if (!tray) return false;
          tray.scrollTop = ${options.trayScroll};
          return true;
        })()`);
        await sleep(300);
      }
      if (domain.id === 'mechanical' && options.variants) {
        await evaluate(client, `(() => {
          const carets = [...document.querySelectorAll('.ribbon-item__caret')];
          const target = carets.find(button => (button.getAttribute('aria-label') || '').includes('几何关系'))
            ?? carets[carets.length - 1];
          if (target) target.click();
          return Boolean(target);
        })()`);
        await sleep(200);
      }
      const shot = join(options.out, `${domain.id}.png`);
      await capture(client, shot);
      if (options.open) {
        console.log(`capture ${domain.id}: ${shot} (acceptance run: no baseline comparison)`);
        if ((domain.id === 'mechanical' || domain.id === 'drawing') && Number.isInteger(options.manager)) {
          await evaluate(client, `document.querySelectorAll('.sw-tray__tab')[${options.manager}].click()`);
          await sleep(350);
          if (Number.isInteger(options.managerRow)) {
            await evaluate(client, `document.querySelectorAll('.configuration-manager__select')[${options.managerRow}].click()`);
            await sleep(1200);
          }
          const managerShot = join(options.out, 'mechanical-manager.png');
          await capture(client, managerShot);
          console.log(`capture mechanical manager: ${managerShot}`);
        }
        if (domain.id === 'mechanical' && Number.isInteger(options.menu)) {
          await evaluate(client, `document.querySelectorAll('.ribbon-menubar__item')[${options.menu}].click()`);
          await waitFor(client, `Boolean(document.querySelector('[data-yacr-ribbon-menu]'))`, 'the mechanical menu');
          await sleep(250);
          const menuShot = join(options.out, 'mechanical-menu.png');
          await capture(client, menuShot);
          console.log(`capture mechanical menu: ${menuShot}`);
        }
        continue;
      }
      const baseline = join(BASELINE_DIR, `${domain.id}.png`);
      if (options.update || !existsSync(baseline)) {
        writeFileSync(baseline, readFileSync(shot));
        console.log(`baseline ${domain.id}: ${baseline}`);
        continue;
      }
      const result = await compare(readFileSync(shot), readFileSync(baseline));
      if (result.ok) {
        console.log(`ok ${domain.id}: ${(result.ratio * 100).toFixed(3)}% pixels differ`);
      } else {
        failures += 1;
        console.log(`FAIL ${domain.id}: ${(result.ratio * 100).toFixed(3)}% pixels differ (${result.different}/${result.total})`);
      }
    }
  } finally {
    child.kill('SIGTERM');
    await Promise.race([once(child, 'exit'), sleep(3000)]);
  }
  console.log('layout-only evidence: software Chromium; not GPU, pixel or performance acceptance');
  if (failures) process.exitCode = 1;
}

main().catch(error => {
  console.error(error);
  process.exitCode = 2;
});
