#!/usr/bin/env node
/*
 * Command-conformance runner.
 *
 * It drives the **real** browser chrome (the same command line and CAD partition
 * as `scripts/web-ui-smoke.cjs`) and checks the behaviours an official AutoCAD
 * command reference states: prompts, option keywords, coordinate entry, live
 * cursor coordinates, option effects and the preview. It does not inspect a
 * command table or a Rust function; a command can be advertised and still fail
 * every check here.
 *
 * The screenshots are the page's own composited canvas (`page.screenshot`),
 * never a system screenshot tool. See `docs/command-conformance/README.md`.
 *
 * Exit codes: 0 all selected requirements pass, 1 at least one measured gap,
 * 2 the harness could not run or a measurement was blocked.
 */
'use strict';

const { execFileSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');

const {
  BROWSER_ARGS,
  DEFAULT_PORT,
  DEFAULT_TIMEOUT_MS,
  BUNDLE_DIR,
  REPO_ROOT,
  SERVER_SCRIPT,
  STATUS_PATH,
  VIEWPORT,
  SCREENSHOT_CONTRACT,
} = require('./lib/command-conformance/config.cjs');
const { loadSpecs } = require('./lib/command-conformance/spec.cjs');
const {
  checkBundle,
  gotoAndWait,
  launchBrowser,
  newPage,
  startServer,
  stopServer,
  waitForServer,
} = require('./lib/command-conformance/session.cjs');
const { runCheck } = require('./lib/command-conformance/checks.cjs');
const { writeReport } = require('./lib/command-conformance/report.cjs');

function usage() {
  return [
    'Usage: node scripts/command-conformance.cjs [options]',
    '',
    '  --specs <a,b>       spec ids to run (default: every spec in docs/command-conformance/specs)',
    '  --requirement <id>  run only this requirement (repeatable; for fix verification)',
    '  --list              print the loaded requirements and exit (no Playwright needed)',
    '  --url <url>         use an already-running bundle; otherwise start scripts/serve-web.py',
    '  --port <port>       static-server port (default 8091)',
    '  --evidence <dir>    write screenshots and a JSON result',
    '  --json <file>       write the machine report here',
    '  --md <file>         write the Markdown report here',
    '  --update-status     write docs/command-conformance/status.{md,json}',
    '  --timeout <ms>      per-wait timeout (default 120000)',
    '  --verbose           print every requirement, not only gaps',
    '  --list-json         print the selected specs as JSON (implies --list)',
    '',
    'Exit: 0 all pass, 1 measured gap, 2 harness could not run / blocked.',
  ].join('\n');
}

function parseArgs(argv) {
  const options = {
    specs: [],
    requirements: [],
    list: false,
    listJson: false,
    url: null,
    port: DEFAULT_PORT,
    evidence: null,
    json: null,
    md: null,
    updateStatus: false,
    timeout: DEFAULT_TIMEOUT_MS,
    verbose: false,
  };
  for (let index = 0; index < argv.length; index += 1) {
    const flag = argv[index];
    const value = argv[index + 1];
    if (flag === '--specs' && value) {
      options.specs = value.split(',').map(item => item.trim()).filter(Boolean);
      index += 1;
    } else if (flag === '--requirement' && value) {
      options.requirements.push(value.trim());
      index += 1;
    } else if (flag === '--list') {
      options.list = true;
    } else if (flag === '--list-json') {
      options.list = true;
      options.listJson = true;
    } else if (flag === '--url' && value) {
      options.url = value;
      index += 1;
    } else if (flag === '--port' && value) {
      const port = Number(value);
      if (!Number.isInteger(port) || port <= 0 || port > 65535) throw new Error(`--port expects a TCP port, got ${value}`);
      options.port = port;
      index += 1;
    } else if (flag === '--evidence' && value) {
      options.evidence = path.resolve(value);
      index += 1;
    } else if (flag === '--json' && value) {
      options.json = path.resolve(value);
      index += 1;
    } else if (flag === '--md' && value) {
      options.md = path.resolve(value);
      index += 1;
    } else if (flag === '--update-status') {
      options.updateStatus = true;
    } else if (flag === '--timeout' && value) {
      const timeout = Number(value);
      if (!Number.isFinite(timeout) || timeout <= 0) throw new Error(`--timeout expects a positive number, got ${value}`);
      options.timeout = timeout;
      index += 1;
    } else if (flag === '--verbose') {
      options.verbose = true;
    } else if (flag === '-h' || flag === '--help') {
      console.log(usage());
      process.exit(0);
    } else {
      throw new Error(`unknown argument: ${flag}\n${usage()}`);
    }
  }
  if (options.listJson) options.verbose = true;
  return options;
}

function gitCommit() {
  try {
    return execFileSync('git', ['rev-parse', 'HEAD'], { cwd: REPO_ROOT, encoding: 'utf8' }).trim();
  } catch (error) {
    return 'unknown';
  }
}

function printList(specs, asJson) {
  if (asJson) {
    console.log(JSON.stringify(specs.map(spec => ({
      id: spec.id,
      displayName: spec.displayName,
      official: spec.official,
      requirements: spec.requirements.map(requirement => ({
        id: requirement.id,
        title: requirement.title,
        doc: requirement.doc,
        check: requirement.check.kind,
      })),
    })), null, 2));
    return;
  }
  for (const spec of specs) {
    console.log(`${spec.id} (${spec.displayName}) — ${spec.requirements.length} requirement(s)`);
    console.log(`  ${spec.official.url}`);
    for (const requirement of spec.requirements) {
      console.log(`  - ${requirement.id}: ${requirement.title} [${requirement.check.kind}]`);
    }
  }
}

async function readRenderer(page) {
  try {
    return await page.evaluate(() => {
      const canvas = document.createElement('canvas');
      const gl = canvas.getContext('webgl2');
      if (!gl) return { webgl2: false, renderer: null };
      const info = gl.getExtension('WEBGL_debug_renderer_info');
      const renderer = info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER);
      gl.getExtension('WEBGL_lose_context')?.loseContext();
      return { webgl2: true, renderer: renderer === null ? null : String(renderer) };
    });
  } catch (error) {
    return { webgl2: false, renderer: null };
  }
}

function labelRendering(renderer) {
  const name = renderer?.renderer ?? 'unknown';
  if (/swiftshader|software/i.test(name)) return `software (${name})`;
  return `reported adapter (${name}); not performance or pixel acceptance`;
}

async function runSpec(page, spec, options) {
  const requirements = [];
  for (const requirement of spec.requirements) {
    const ctx = {
      timeout: options.timeout,
      evidenceDir: options.evidence,
      commandId: spec.id.toLowerCase(),
    };
    let result;
    try {
      result = await runCheck(page, ctx, requirement.check);
    } catch (error) {
      result = {
        status: 'blocked',
        expected: requirement.check,
        observed: null,
        error: error.message,
      };
    }
    requirements.push({
      id: requirement.id,
      title: requirement.title,
      doc: requirement.doc,
      check: requirement.check,
      ...result,
    });
    if (options.verbose || result.status !== 'pass') {
      const mark = result.status.toUpperCase();
      console.log(`  ${mark.padEnd(7)} ${spec.id} ${requirement.id}${result.error ? `: ${result.error}` : ''}`);
    }
  }
  return {
    id: spec.id,
    displayName: spec.displayName,
    official: spec.official,
    requirements,
  };
}

async function main() {
  const options = parseArgs(process.argv.slice(2));
  let specs = loadSpecs(options.specs);
  if (options.requirements.length > 0) {
    const wanted = new Set(options.requirements);
    const missing = new Set(wanted);
    specs = specs
      .map(spec => {
        const requirements = spec.requirements.filter(requirement => {
          if (!wanted.has(requirement.id)) return false;
          missing.delete(requirement.id);
          return true;
        });
        return { ...spec, requirements };
      })
      .filter(spec => spec.requirements.length > 0);
    if (missing.size > 0) throw new Error(`unknown requirement id(s): ${[...missing].join(', ')}`);
  }
  if (specs.length === 0) throw new Error('no requirements selected');
  if (options.list) {
    printList(specs, options.listJson);
    return 0;
  }
  checkBundle();
  if (options.evidence) fs.mkdirSync(options.evidence, { recursive: true });

  let server = null;
  let browser = null;
  const report = {
    generatedAt: new Date().toISOString(),
    commit: gitCommit(),
    carrier: 'web:dom-canvas (apps/app-web/dist-ui, Chromium + WebGL2)',
    screenshotContract: SCREENSHOT_CONTRACT,
    rendering: 'unknown',
    specs: [],
  };
  try {
    if (options.url === null) {
      server = startServer(SERVER_SCRIPT, options.port, REPO_ROOT);
      options.url = `http://127.0.0.1:${options.port}/`;
      await waitForServer(options.url, server.child, options.timeout, server.log);
      console.log(`[conformance] serving ${BUNDLE_DIR} at ${options.url}`);
    } else {
      console.log(`[conformance] using ${options.url}`);
    }

    browser = await launchBrowser(BROWSER_ARGS);
    for (const spec of specs) {
      console.log(`[conformance] ${spec.id}: ${spec.requirements.length} requirement(s)`);
      const { context, page, bucket } = await newPage(browser, VIEWPORT, options.timeout);
      try {
        await gotoAndWait(page, options.url, options.timeout);
        report.rendering = labelRendering(await readRenderer(page));
        const result = await runSpec(page, spec, options);
        result.bucket = bucket;
        report.specs.push(result);
      } finally {
        await context.close();
      }
    }
  } finally {
    if (browser) await browser.close().catch(() => {});
    if (server) await stopServer(server.child);
  }

  let failed = 0;
  let blocked = 0;
  for (const spec of report.specs) {
    for (const requirement of spec.requirements) {
      if (requirement.status === 'fail') failed += 1;
      if (requirement.status === 'blocked') blocked += 1;
    }
  }
  if (options.updateStatus) {
    writeReport(report, path.join(REPO_ROOT, 'docs/command-conformance/status.json'), STATUS_PATH);
  }
  const jsonPath = options.json ?? (options.evidence ? path.join(options.evidence, 'command-conformance.json') : null);
  const mdPath = options.md ?? (options.evidence ? path.join(options.evidence, 'command-conformance.md') : null);
  if (jsonPath || mdPath) writeReport(report, jsonPath, mdPath);

  console.log('');
  for (const spec of report.specs) {
    const total = spec.requirements.length;
    const pass = spec.requirements.filter(item => item.status === 'pass').length;
    const specFailed = spec.requirements.filter(item => item.status === 'fail').length;
    const specBlocked = spec.requirements.filter(item => item.status === 'blocked').length;
    console.log(`${spec.id}: ${pass}/${total} pass · ${specFailed} gap(s) · ${specBlocked} blocked`);
  }
  console.log(`[conformance] renderer: ${report.rendering}`);
  for (const spec of report.specs) {
    for (const line of (spec.bucket?.pageErrors ?? []).slice(-5)) console.log(`  ${spec.id} pageerror: ${line}`);
    for (const line of (spec.bucket?.failedRequests ?? []).slice(-5)) console.log(`  ${spec.id} requestfailed: ${line}`);
  }
  if (failed > 0) return 1;
  if (blocked > 0) return 2;
  return 0;
}

main()
  .then(code => { process.exitCode = code; })
  .catch(error => {
    console.error(`[conformance] ${error.stack ?? error.message}`);
    process.exitCode = 2;
  });
