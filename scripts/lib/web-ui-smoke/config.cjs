'use strict';

/*
 * Paths, viewport cases and pinned constants of `scripts/web-ui-smoke.cjs`, kept
 * in their own module so every code file stays under the 500-line bound.
 *
 * `REPO_ROOT` is the repository the entry script lives in: this file sits at
 * `scripts/lib/web-ui-smoke/`, three levels below it.
 */

const path = require('node:path');

const REPO_ROOT = path.resolve(__dirname, '..', '..', '..');
const SERVER_SCRIPT = path.join(REPO_ROOT, 'scripts', 'serve-web.py');
const BUNDLE_DIR = path.join(REPO_ROOT, 'apps', 'app-web', 'dist-ui');

/** The layout breakpoint, mirrored from `layout-mode.ts` (inclusive). */
const MOBILE_MAX_WIDTH = 1024;
/**
 * The widths this acceptance pins.
 *
 * 390 = phone portrait, 914x412 = the same phone in landscape (the width that used
 * to fall to the desktop band and leave the drawing 37 % of a 412px-tall window),
 * 1024 = the last `mobile` width (a 4:3 tablet in portrait), 1025 = the first
 * `desktop` one, 1280 = a desktop window. 768 is kept because it was the old
 * threshold and is still a `mobile` width.
 */
const VIEWPORT_CASES = Object.freeze([
  { width: 390, height: 844 },
  { width: 768, height: 1024 },
  { width: 914, height: 412 },
  { width: 1024, height: 900 },
  { width: 1025, height: 900 },
  { width: 1280, height: 800 },
]);
/** The resize case starts (and ends) here. */
const DESKTOP_VIEWPORT = Object.freeze({ width: 1280, height: 800 });
const MOBILE_VIEWPORT = Object.freeze({ width: 390, height: 844 });
/** The area the CAD partition must keep on the compact layout. */
const MIN_SURFACE_AREA_RATIO = 0.7;
/** Chromium flags: SwiftShader is the only WebGL2 path without a GPU. */
const BROWSER_ARGS = Object.freeze([
  '--use-gl=angle',
  '--use-angle=swiftshader',
  '--enable-unsafe-swiftshader',
  '--disable-dev-shm-usage',
]);
/**
 * Chromium flags for `--gpu`: a headed X11 window on the real adapter.
 *
 * ANGLE's Vulkan backend is used because it reaches the NVIDIA driver through
 * `VK_ICD_FILENAMES` as well as the default Mesa stack; the suite still reads the
 * actual `WEBGL_debug_renderer_info` string and labels the run, so this is not a
 * promise that the adapter is discrete. A machine with no display cannot use
 * this mode (the suite refuses it before launch).
 */
const GPU_BROWSER_ARGS = Object.freeze([
  '--ozone-platform=x11',
  '--use-angle=vulkan',
  '--enable-gpu',
  '--ignore-gpu-blocklist',
  '--no-sandbox',
  '--disable-dev-shm-usage',
]);
const DEFAULT_PORT = 8090;
const DEFAULT_TIMEOUT_MS = 120000;
/** The text typed into the mobile command bar (a catalog prefix: `LINE`…). */
const TYPED_COMMAND = 'LI';


module.exports = {
  REPO_ROOT,
  SERVER_SCRIPT,
  BUNDLE_DIR,
  MOBILE_MAX_WIDTH,
  VIEWPORT_CASES,
  DESKTOP_VIEWPORT,
  MOBILE_VIEWPORT,
  MIN_SURFACE_AREA_RATIO,
  BROWSER_ARGS,
  GPU_BROWSER_ARGS,
  DEFAULT_PORT,
  DEFAULT_TIMEOUT_MS,
  TYPED_COMMAND,
};
