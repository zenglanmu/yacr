'use strict';

/*
 * Pixel evidence for the live preview.
 *
 * The images are the page's own screenshots (`page.screenshot({clip})`), decoded
 * back inside the page with `createImageBitmap`, exactly like
 * `scripts/canvas-pixels.cjs`. No system screenshot tool, no PNG dependency.
 *
 * The measurement is a **difference between two frames**: one with the pointer
 * still on the first pick (no rubber band) and one with the pointer on the second
 * point (preview drawn). Pixels that changed outside small disks around the two
 * pointer positions are the preview; the crosshair and its snap markers are
 * inside those disks and therefore cannot be mistaken for it.
 */

const MIN_CHANGED_PIXELS = 20;
const CHANNEL_DELTA = 24;
const EXCLUSION_RADIUS_CSS_PX = 42;

/**
 * Compare two canvas screenshots and describe the pixels that changed.
 *
 * `rect` is the screenshot clip in CSS px; `p1`/`p2` are canvas-relative CSS px.
 * Returns `{ ok, changedPixels, saturatedPixels, mean, redShare, reason }`.
 */
async function analyzePreviewDiff(page, beforePng, afterPng, rect, p1, p2) {
  return page.evaluate(async args => {
    const readImage = async base64 => {
      const bytes = Uint8Array.from(atob(base64), character => character.charCodeAt(0));
      const bitmap = await createImageBitmap(new Blob([bytes], { type: 'image/png' }));
      const canvas = new OffscreenCanvas(bitmap.width, bitmap.height);
      const context = canvas.getContext('2d', { willReadFrequently: true });
      context.drawImage(bitmap, 0, 0);
      return { width: bitmap.width, height: bitmap.height, data: context.getImageData(0, 0, bitmap.width, bitmap.height).data };
    };
    let before;
    let after;
    try {
      [before, after] = await Promise.all([readImage(args.before), readImage(args.after)]);
    } catch (error) {
      return { ok: false, reason: `image decode failed: ${String(error)}` };
    }
    if (before.width !== after.width || before.height !== after.height) {
      return { ok: false, reason: `frame size changed: ${before.width}x${before.height} -> ${after.width}x${after.height}` };
    }
    const scaleX = before.width / args.rect.width;
    const scaleY = before.height / args.rect.height;
    const exclusions = [args.p1, args.p2].map(point => ({
      x: point.x * scaleX,
      y: point.y * scaleY,
      r: args.exclusionRadius * Math.max(scaleX, scaleY),
    }));
    const isExcluded = (x, y) => exclusions.some(center => Math.hypot(x - center.x, y - center.y) <= center.r);
    let changedPixels = 0;
    let saturatedPixels = 0;
    let redPixels = 0;
    let sumR = 0;
    let sumG = 0;
    let sumB = 0;
    const samples = [];
    for (let y = 0; y < before.height; y += 1) {
      for (let x = 0; x < before.width; x += 1) {
        if (isExcluded(x, y)) continue;
        const index = (y * before.width + x) * 4;
        const delta = Math.max(
          Math.abs(before.data[index] - after.data[index]),
          Math.abs(before.data[index + 1] - after.data[index + 1]),
          Math.abs(before.data[index + 2] - after.data[index + 2]),
        );
        if (delta < args.channelDelta) continue;
        changedPixels += 1;
        const r = after.data[index];
        const g = after.data[index + 1];
        const b = after.data[index + 2];
        const max = Math.max(r, g, b);
        const min = Math.min(r, g, b);
        const saturation = max === 0 ? 0 : (max - min) / max;
        if (saturation > 0.25 && max > 51) {
          saturatedPixels += 1;
          sumR += r;
          sumG += g;
          sumB += b;
          if (r >= 120 && r >= 1.5 * g && r >= 1.5 * b) redPixels += 1;
          if (samples.length < 12) samples.push([r, g, b]);
        }
      }
    }
    const mean = saturatedPixels === 0 ? null : {
      r: Math.round(sumR / saturatedPixels),
      g: Math.round(sumG / saturatedPixels),
      b: Math.round(sumB / saturatedPixels),
    };
    return {
      ok: true,
      width: before.width,
      height: before.height,
      changedPixels,
      saturatedPixels,
      redPixels,
      redShare: saturatedPixels === 0 ? 0 : Number((redPixels / saturatedPixels).toFixed(3)),
      mean,
      samples,
      minChangedPixels: args.minChangedPixels,
    };
  }, {
    before: beforePng.toString('base64'),
    after: afterPng.toString('base64'),
    rect,
    p1,
    p2,
    exclusionRadius: EXCLUSION_RADIUS_CSS_PX,
    channelDelta: CHANNEL_DELTA,
    minChangedPixels: MIN_CHANGED_PIXELS,
  });
}

module.exports = {
  analyzePreviewDiff,
  MIN_CHANGED_PIXELS,
  EXCLUSION_RADIUS_CSS_PX,
};
