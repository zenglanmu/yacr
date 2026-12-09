'use strict';

/*
 * Paths and pinned constants of the command-conformance harness.
 *
 * This lane checks **behaviour against the official command reference**, not
 * whether a command name exists in the vocabulary. It therefore needs its own
 * spec directory and its own report, and it reuses the browser bundle and the
 * project's screenshot contract rather than inventing a second one.
 */

const path = require('node:path');

const {
  BROWSER_ARGS,
  BUNDLE_DIR,
  DEFAULT_TIMEOUT_MS,
  REPO_ROOT,
  SERVER_SCRIPT,
} = require('../web-ui-smoke/config.cjs');

const SPEC_DIR = path.join(REPO_ROOT, 'docs', 'command-conformance', 'specs');
const CATALOG_PATH = path.join(REPO_ROOT, 'docs', 'command-conformance', 'catalog.json');
const STATUS_PATH = path.join(REPO_ROOT, 'docs', 'command-conformance', 'status.md');
const CATALOG_STATUS_PATH = path.join(REPO_ROOT, 'docs', 'command-conformance', 'catalog-status.md');
const NATIVE_STATUS_PATH = path.join(REPO_ROOT, 'docs', 'command-conformance', 'native-status.md');
const DEFAULT_PORT = 8091;

/** The desktop viewport the command line exists at. */
const VIEWPORT = Object.freeze({ width: 1280, height: 800 });

/**
 * The screenshot contract this harness uses.
 *
 * `page.screenshot({clip})` of the CAD canvas is exactly what
 * `scripts/web-ui-smoke.cjs` / `scripts/canvas-pixels.cjs` already use. It is the
 * page's own composited output, not a system screenshot tool and not the desktop
 * framebuffer. The native Wayland `cad_capture_full` path is a different carrier
 * and is not exercised here (it has no automated pointer lane).
 */
const SCREENSHOT_CONTRACT = 'Playwright page.screenshot clipped to #cad-canvas (the same contract as web-ui-smoke/canvas-pixels); no system screenshot tool';

const CHECK_KINDS = Object.freeze([
  'start-tool',
  'prompt-text',
  'methods-advertised',
  'method-starts',
  'near-cursor-coordinate',
  'statusbar-coordinate',
  'typed-coordinate',
  'typed-value',
  'option-effect',
  'preview-color',
  'create-mode',
  'selection-command',
  'workflow',
  'payload-required',
  'router-smoke',
  'chrome-smoke',
]);

module.exports = {
  REPO_ROOT,
  SERVER_SCRIPT,
  BUNDLE_DIR,
  SPEC_DIR,
  CATALOG_PATH,
  STATUS_PATH,
  CATALOG_STATUS_PATH,
  NATIVE_STATUS_PATH,
  DEFAULT_TIMEOUT_MS,
  DEFAULT_PORT,
  VIEWPORT,
  SCREENSHOT_CONTRACT,
  BROWSER_ARGS,
  CHECK_KINDS,
};
