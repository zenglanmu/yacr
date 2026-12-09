'use strict';

/*
 * Pixel evidence for the native `cad_capture_full` image.
 *
 * The scan is restricted to the CAD band (below the ribbon, above the command
 * bar). It counts saturated preview-like pixels and classifies them as red or
 * magenta. The UI furniture contributes some saturated pixels; a preview must
 * add at least `minPreviewPixels` marked pixels to count as visible.
 */

const fs = require('node:fs');

const { decodePng } = require('./png.cjs');

function analyzeCapture(file, options = {}) {
  const image = decodePng(fs.readFileSync(file));
  const top = Number.isFinite(options.top) ? options.top : 160;
  const bottom = Number.isFinite(options.bottom) ? options.bottom : 80;
  let colored = 0;
  let red = 0;
  let magenta = 0;
  let sumR = 0;
  let sumG = 0;
  let sumB = 0;
  const samples = [];
  for (let y = top; y < image.height - bottom; y += 1) {
    for (let x = 0; x < image.width; x += 1) {
      const index = (y * image.width + x) * image.channels;
      const r = image.data[index];
      const g = image.data[index + 1];
      const b = image.data[index + 2];
      const max = Math.max(r, g, b);
      const min = Math.min(r, g, b);
      const saturation = max === 0 ? 0 : (max - min) / max;
      if (saturation <= 0.25 || max <= 51) continue;
      colored += 1;
      sumR += r;
      sumG += g;
      sumB += b;
      if (r >= 120 && r >= 1.5 * g && r >= 1.5 * b) red += 1;
      if (r >= 120 && b >= 100 && g <= 0.75 * r) magenta += 1;
      if (samples.length < 12) samples.push([r, g, b]);
    }
  }
  const preview = red + magenta;
  const mean = colored === 0 ? null : {
    r: Math.round(sumR / colored),
    g: Math.round(sumG / colored),
    b: Math.round(sumB / colored),
  };
  return {
    width: image.width,
    height: image.height,
    colored,
    red,
    magenta,
    preview,
    redShare: preview === 0 ? 0 : Number((red / preview).toFixed(3)),
    mean,
    samples,
  };
}

module.exports = { analyzeCapture };
