'use strict';

/*
 * Paths and pinned constants of `scripts/web-flip-evidence.cjs`, kept in its own
 * module so every code file stays under the 500-line bound.
 *
 * `REPO_ROOT` is the repository the entry script lives in: this file sits at
 * `scripts/lib/web-flip/`, three levels below it.
 */

const path = require('node:path');

const REPO_ROOT = path.resolve(__dirname, '..', '..', '..');
const CANVAS_ID = 'cad-canvas';
/** Chromium flags: SwiftShader is the only WebGL2 path without a GPU. */
const BROWSER_ARGS = Object.freeze([
  '--use-gl=angle',
  '--use-angle=swiftshader',
  '--enable-unsafe-swiftshader',
  '--disable-dev-shm-usage',
]);
const DEFAULT_PORT = 8093;
const DEFAULT_TIMEOUT_MS = 180000;
/** Frames the run may burn waiting for the first presented frame. */
const FIRST_FRAME_FRAMES = 120;
/** Frames rendered after a mutation before the canvas is measured. */
const SETTLE_FRAMES = 6;
/** The line the run draws, in canvas-local CSS pixels. */
const LINE_POINTS = [
  [320, 260],
  [900, 520],
];
/** A quantised-pixel diff below this is "nothing was drawn". */
const MIN_CHANGED_PIXELS = 200;

module.exports = {
  REPO_ROOT,
  CANVAS_ID,
  BROWSER_ARGS,
  DEFAULT_PORT,
  DEFAULT_TIMEOUT_MS,
  FIRST_FRAME_FRAMES,
  SETTLE_FRAMES,
  LINE_POINTS,
  MIN_CHANGED_PIXELS,
};
