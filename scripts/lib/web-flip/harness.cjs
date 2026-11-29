'use strict';

/*
 * The evidence harness page and the bundle copy step of
 * `scripts/web-flip-evidence.cjs`, kept in its own module so every code file
 * stays under the 500-line bound.
 */

const fs = require('node:fs');
const path = require('node:path');

const { CANVAS_ID } = require('./config.cjs');

const HARNESS_JS = `import init, * as mod from './pkg/app_web.js';
const ready = init();
window.__FLIP__ = { ready, mod };
`;

const HARNESS_CSS = `html, body { margin: 0; height: 100%; background: #101216; }
#${CANVAS_ID} { display: block; width: 100vw; height: 100vh; }
`;

function writeHarness(site) {
  const html = `<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta
      http-equiv="Content-Security-Policy"
      content="default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; connect-src 'self'; img-src 'self' data: blob:"
    />
    <title>yacr — production flip evidence harness</title>
    <link rel="stylesheet" href="./harness.css" />
  </head>
  <body>
    <canvas id="${CANVAS_ID}"></canvas>
    <script type="module" src="./harness.js"></script>
  </body>
</html>
`;
  fs.writeFileSync(path.join(site, 'index.html'), html);
  fs.writeFileSync(path.join(site, 'harness.js'), HARNESS_JS);
  fs.writeFileSync(path.join(site, 'harness.css'), HARNESS_CSS);
}

/** Copy the built wasm-bindgen output into the harness directory. */
function copyPkg(bundle, site) {
  const from = path.join(bundle, 'pkg');
  const to = path.join(site, 'pkg');
  if (!fs.existsSync(from)) {
    throw new Error(`the bundle has no pkg/ directory (build it first): ${from}`);
  }
  fs.mkdirSync(to, { recursive: true });
  for (const name of ['app_web.js', 'app_web_bg.wasm']) {
    const source = path.join(from, name);
    if (!fs.existsSync(source)) {
      throw new Error(`missing bundle artifact: ${source}`);
    }
    fs.copyFileSync(source, path.join(to, name));
    const size = fs.statSync(path.join(to, name)).size;
    if (size === 0) throw new Error(`empty bundle artifact: ${source}`);
  }
  const wasm = fs.statSync(path.join(to, 'app_web_bg.wasm')).size;
  return { wasmBytes: wasm, jsBytes: fs.statSync(path.join(to, 'app_web.js')).size };
}

module.exports = { writeHarness, copyPkg };
