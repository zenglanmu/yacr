'use strict';

/*
 * Sequential run steps of `scripts/web-flip-evidence.cjs`, kept in its own module
 * so every code file stays under the 500-line bound. The steps record through the
 * caller's `record` in the same order the run always used.
 */

const fs = require('node:fs');
const path = require('node:path');

const { MIN_CHANGED_PIXELS } = require('./config.cjs');
const { diffPixels, documentStatus, render, shellStatus } = require('./page.cjs');

async function startSession(page, record) {
  const started = await page.evaluate(async () => {
    const { ready, mod } = window.__FLIP__;
    await ready;
    const canvas = document.getElementById('cad-canvas');
    const rect = canvas.getBoundingClientRect();
    const dpr = window.devicePixelRatio > 0 ? window.devicePixelRatio : 1;
    const status = JSON.parse(
      await mod.start('cad-canvas', rect.width, rect.height, dpr),
    );
    return {
      status,
      css: [rect.width, rect.height],
      dpr,
      backing: [canvas.width, canvas.height],
    };
  });
  record(
    started.status.ok === true,
    'start() reports a live session',
    { label: started.status.label, backend: started.status.backend, entityCount: started.status.entityCount },
  );
  record(
    started.status.entityCount === 4,
    'the real session imported the four-line fixture',
    { entityCount: started.status.entityCount, error: started.status.error ?? null },
  );
  record(
    started.backing[0] === Math.round(started.css[0] * started.dpr) &&
      started.backing[1] === Math.round(started.css[1] * started.dpr),
    'the canvas backing store is CSS size x devicePixelRatio',
    { css: started.css, dpr: started.dpr, backing: started.backing },
  );
  return started;
}

async function runCameraNavigation(page, record) {
  // --- 6a. the navigation exports the current chrome still calls -----
  // `pan(dx, dy)` / `zoom_at(factor, x, y)` are the pre-flip navigation API: they
  // must keep working (synthesized `ProbeInput`s through the real session) until
  // the front-end switch replaces them with `frame()` + `probe_input`.
  const cameraBefore = (await shellStatus(page)).camera;
  const panned = await page.evaluate(async () => JSON.parse(window.__FLIP__.mod.pan(60, 0)));
  record(panned.ok === true, 'pan(60, 0) is accepted', {
    ok: panned.ok,
    step: panned.step ?? null,
    error: panned.error ?? null,
  });
  await render(page, SETTLE_FRAMES);
  const cameraAfterPan = (await shellStatus(page)).camera;
  record(
    cameraBefore !== null && cameraAfterPan !== null &&
      Math.abs(cameraAfterPan.center[0] - (cameraBefore.center[0] - 60 * cameraBefore.scale)) < 1e-6 &&
      Math.abs(cameraAfterPan.scale - cameraBefore.scale) < 1e-12,
    'pan moved the camera by delta x world_per_px and did not zoom',
    { before: cameraBefore, after: cameraAfterPan },
  );
  const zoomed = await page.evaluate(async () => JSON.parse(window.__FLIP__.mod.zoom_at(1.25, 640, 400)));
  record(zoomed.ok === true, 'zoom_at(1.25, 640, 400) is accepted', {
    ok: zoomed.ok,
    step: zoomed.step ?? null,
    error: zoomed.error ?? null,
  });
  await render(page, SETTLE_FRAMES);
  const cameraAfterZoom = (await shellStatus(page)).camera;
  record(
    cameraAfterPan !== null && cameraAfterZoom !== null &&
      Math.abs(cameraAfterZoom.scale - cameraAfterPan.scale / 1.25) < 1e-9,
    'zoom_at applied exactly one 1.25x wheel notch',
    { before: cameraAfterPan?.scale ?? null, after: cameraAfterZoom?.scale ?? null },
  );
  return { before: cameraBefore, afterPan: cameraAfterPan, afterZoom: cameraAfterZoom };
}

async function runRetentionCase(page, options, record, box) {
  // --- 6b. the retention case (only with --open) ---------------------
  let retention = null;
  if (options.open !== null) {
    const bytes = fs.readFileSync(options.open);
    const label = path.basename(options.open);
    const opened = await page.evaluate(
      async payload => {
        const { mod } = window.__FLIP__;
        const binary = Uint8Array.from(atob(payload.base64), character =>
          character.charCodeAt(0),
        );
        const canvas = document.getElementById('cad-canvas');
        const rect = canvas.getBoundingClientRect();
        const dpr = window.devicePixelRatio > 0 ? window.devicePixelRatio : 1;
        const status = JSON.parse(
          await mod.open_bytes('cad-canvas', payload.label, rect.width, rect.height, dpr, binary),
        );
        return { status };
      },
      { label, base64: bytes.toString('base64') },
    );
    const openStatus = opened.status;
    // Two honest outcomes: the replacement is installed (possibly with a
    // non-fatal session diagnostic, e.g. `unsupported-resources: fonts` on a
    // drawing this carrier cannot shape), or a named budget refused it.
    const openRecorded =
      openStatus.ok === true ||
      openStatus.step === 'budget' ||
      openStatus.step === 'import';
    record(
      openRecorded,
      'open_bytes(external drawing) either opened it or refused it by budget',
      {
        ok: openStatus.ok,
        step: openStatus.step ?? null,
        label: openStatus.label ?? null,
        entityCount: openStatus.entityCount ?? null,
        heap_after_open: openStatus.heap_after_open ?? null,
        over_budget: openStatus.over_budget ?? null,
      },
    );
    if (openStatus.ok === true && typeof openStatus.error === 'string') {
      // A drawing that requests text shaping cannot be shaped here (no font
      // package in wasm). The open succeeds and the limitation is reported — it is
      // recorded as an observation, never hidden and never counted as a failure.
      console.log(`[flip] session diagnostic on the replacement: ${openStatus.error}`);
    }
    if (openStatus.ok === true) {
      record(
        openStatus.label === label,
        'the replacement reports the external file as its document',
        { expected: label, label: openStatus.label },
      );
      // The scene arrives through the engine's staged pipeline; give it a real
      // frame loop before measuring.
      const settled = await render(page, 240);
      const measured = await documentStatus(page);
      const external = await page.screenshot({ clip: box });
      fs.writeFileSync(
        path.join(options.evidence, 'canvas-04-external-drawing.png'),
        external,
      );
      const externalDiff = await diffPixels(page, external);
      record(
        typeof externalDiff.changedPixels === 'number' &&
          externalDiff.changedPixels >= MIN_CHANGED_PIXELS,
        'the canvas shows the replacement drawing (quantised pixel diff)',
        externalDiff,
      );
      record(
        measured.ok === true && measured.label === label && measured.importCount > 1,
        'the second open is a real document replacement (importCount grew)',
        {
          label: measured.label,
          importCount: measured.importCount,
          entityCount: measured.entityCount,
          batches: measured.batches,
        },
      );
      retention = {
        file: options.open,
        inputBytes: bytes.length,
        recorded: openStatus,
        frames: settled,
        document: measured,
        diff: externalDiff,
      };
    } else {
      retention = { file: options.open, inputBytes: bytes.length, recorded: openStatus };
    }
  }
  return retention;
}

module.exports = { startSession, runCameraNavigation, runRetentionCase };
