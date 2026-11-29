'use strict';

/*
 * Page helpers of `scripts/web-flip-evidence.cjs`: everything that talks to the
 * harness page through one `evaluate`, kept in its own module so every code file
 * stays under the 500-line bound.
 */

const { CANVAS_ID } = require('./config.cjs');

/** The canvas box in CSS pixels, or `null` when there is no measurable canvas. */
function canvasBox(page) {
  return page.evaluate(id => {
    const canvas = document.getElementById(id);
    if (!canvas) return null;
    const box = canvas.getBoundingClientRect();
    return {
      x: Math.round(box.x + window.scrollX),
      y: Math.round(box.y + window.scrollY),
      width: Math.round(box.width),
      height: Math.round(box.height),
    };
  }, CANVAS_ID);
}

/**
 * Store the quantised pixels of one screenshot as the diff baseline (in the page:
 * two images must be compared in one realm).
 */
async function rememberPixels(page, buffer) {
  return page.evaluate(async base64 => {
    const bytes = Uint8Array.from(atob(base64), character => character.charCodeAt(0));
    const bitmap = await createImageBitmap(new Blob([bytes], { type: 'image/png' }));
    const scratch = new OffscreenCanvas(bitmap.width, bitmap.height);
    const context = scratch.getContext('2d', { willReadFrequently: true });
    context.drawImage(bitmap, 0, 0);
    const data = context.getImageData(0, 0, bitmap.width, bitmap.height).data;
    // 5 bits per channel: antialiasing and DPR scaling must not read as a change.
    const quantised = new Uint32Array(bitmap.width * bitmap.height);
    for (let index = 0, pixel = 0; index < data.length; index += 4, pixel += 1) {
      quantised[pixel] =
        ((data[index] >> 3) << 10) | ((data[index + 1] >> 3) << 5) | (data[index + 2] >> 3);
    }
    window.__FLIP_BASE__ = {
      width: bitmap.width,
      height: bitmap.height,
      quantised,
    };
    const counts = new Map();
    for (const value of quantised) counts.set(value, (counts.get(value) ?? 0) + 1);
    return {
      width: bitmap.width,
      height: bitmap.height,
      pixels: quantised.length,
      distinctColours: counts.size,
    };
  }, buffer.toString('base64'));
}

/** Compare one screenshot against the stored baseline; returns the pixel diff. */
async function diffPixels(page, buffer) {
  return page.evaluate(async base64 => {
    const base = window.__FLIP_BASE__;
    if (!base) return { reason: 'no baseline was stored' };
    const bytes = Uint8Array.from(atob(base64), character => character.charCodeAt(0));
    const bitmap = await createImageBitmap(new Blob([bytes], { type: 'image/png' }));
    if (bitmap.width !== base.width || bitmap.height !== base.height) {
      return {
        reason: 'size changed',
        before: [base.width, base.height],
        after: [bitmap.width, bitmap.height],
      };
    }
    const scratch = new OffscreenCanvas(bitmap.width, bitmap.height);
    const context = scratch.getContext('2d', { willReadFrequently: true });
    context.drawImage(bitmap, 0, 0);
    const data = context.getImageData(0, 0, bitmap.width, bitmap.height).data;
    let changed = 0;
    for (let index = 0, pixel = 0; index < data.length; index += 4, pixel += 1) {
      const value =
        ((data[index] >> 3) << 10) | ((data[index + 1] >> 3) << 5) | (data[index + 2] >> 3);
      if (value !== base.quantised[pixel]) changed += 1;
    }
    return {
      width: bitmap.width,
      height: bitmap.height,
      pixels: bitmap.width * bitmap.height,
      changedPixels: changed,
      changedShare: Number((changed / (bitmap.width * bitmap.height)).toFixed(6)),
    };
  }, buffer.toString('base64'));
}

/** Render `frames` frames, each on its own animation frame (the host's loop). */
async function render(page, frames) {
  return page.evaluate(async count => {
    const { mod } = window.__FLIP__;
    const reports = [];
    for (let index = 0; index < count; index += 1) {
      reports.push(JSON.parse(mod.frame()));
      await new Promise(resolve => requestAnimationFrame(() => resolve(null)));
    }
    const last = reports[reports.length - 1] ?? null;
    return {
      frames: reports.length,
      presented: reports.filter(report => report.presented === true).length,
      waited: reports.filter(report => report.presented === false).length,
      last,
    };
  }, frames);
}

/** One wire command through `invoke`, parsed. */
function invoke(page, name, args) {
  return page.evaluate(
    async payload => JSON.parse(await window.__FLIP__.mod.invoke(payload.name, JSON.stringify(payload.args ?? {}))),
    { name, args },
  );
}

function shellStatus(page) {
  return page.evaluate(() => JSON.parse(window.__FLIP__.mod.shell_status()));
}

function documentStatus(page) {
  return page.evaluate(() => JSON.parse(window.__FLIP__.mod.document()));
}

/** One `probe_input`, parsed. */
function probe(page, input) {
  return page.evaluate(args => JSON.parse(window.__FLIP__.mod.probe_input(JSON.stringify(args))), input);
}

// ---------------------------------------------------------------------------
// Recording
// ---------------------------------------------------------------------------

function makeRecorder(verbose) {
  const checks = [];
  return {
    checks,
    record(ok, label, detail) {
      checks.push({ ok: Boolean(ok), label, detail: detail ?? null });
      const line = `${ok ? 'PASS' : 'FAIL'} ${label}`;
      console.log(verbose || !ok ? `${line} ${detail === undefined ? '' : JSON.stringify(detail)}` : line);
      return Boolean(ok);
    },
  };
}

module.exports = {
  canvasBox,
  rememberPixels,
  diffPixels,
  render,
  invoke,
  shellStatus,
  documentStatus,
  probe,
  makeRecorder,
};
