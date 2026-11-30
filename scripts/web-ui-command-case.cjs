#!/usr/bin/env node
/*
 * The **command** acceptance case of `scripts/web-ui-smoke.cjs`: the desktop
 * command set, driven through the real chrome on the `dom-canvas` carrier.
 *
 * Split into its own file because `scripts/check-file-size.py` bounds every code
 * file at 1000 lines; this module owns one case and nothing else. It is not a
 * second harness: `web-ui-smoke.cjs` passes its page helpers in, so the browser
 * launch, the server, the reporting and every other assertion stay where they were.
 *
 * What the case proves (and only this):
 *   - the session advertises the three camera selectors and reports `canFit: true`
 *     with a document;
 *   - `ZOOMIN`/`FIT`/`ZOOMOUT` typed into `#cad-command` + Enter change the live
 *     camera scale by exactly one step, with no error banner;
 *   - **`LINE` runs end to end through the UI**: the tool starts from the command
 *     line, two Playwright clicks on the CAD partition are accepted by the
 *     session's own input seam (`tool.points` 1 → 2, which only the shared
 *     `probe_input` lane can produce), Enter finishes the command, the session's
 *     `entityCount` grows and the composited canvas pixels change (the frame loop
 *     repaints after an input, which is what makes the click visible at all);
 *   - **`OPEN` runs through the picker**: the chosen DWG's bytes reach the
 *     session's `open_bytes`, and the session then reports that file as its
 *     `documentLabel`, its `entityCount` and a larger `importCount` — the document
 *     really was replaced;
 *   - **the About overlay opens from the ribbon** as an in-DOM dialog whose gate
 *     refuses CAD input: a canvas click while it is open changes nothing, and the
 *     session's own `probe_input` answer is `accepted: false` with the modal reason;
 *   - **a refused command has one surface**: no line under the field, exactly one
 *     red row in the history popup, and that popup opens **above** the input row as
 *     an overlay — measured, not assumed: the status bar is still fully on screen,
 *     the workspace box does not move, and both popup edges are inside the window.
 *
 * What it does NOT prove: pixels as *visual correctness*, GPU behaviour,
 * performance, the X11 host or a shipped product. The run is SwiftShader (software
 * rasterisation), exactly like the rest of the smoke suite.
 */
'use strict';

const { measureCanvasPixels } = require('./canvas-pixels.cjs');
const { runHistoryPopupStep } = require('./web-ui-history-case.cjs');

const {
  COMMAND_VIEWPORT,
  FIELD_ID,
  LINE_PICKS,
  OPEN_DWG,
  OPEN_DWG_ENTITY_COUNT,
  OPEN_DWG_LABEL,
  ZOOM_IN_FACTOR,
} = require('./lib/web-ui-command/config.cjs');
const {
  clickPartition,
  dismissFormatNotice,
  partitionBox,
  readShellStatus,
  relativeDifference,
  typeCommand,
  waitForImportCount,
  waitForLabel,
  waitForScale,
  waitForToolPoints,
} = require('./lib/web-ui-command/helpers.cjs');
const { runAboutStep, runLineStep, runPanelsStep } = require('./lib/web-ui-command/steps.cjs');

/**
 * One labelled case: the desktop command set, through the chrome.
 *
 * `helpers` are the smoke's own page utilities, so this module owns no second
 * browser harness (see the header).
 */
async function runCommandCase(browser, options, helpers) {
  const { record, newPage, waitForSession, readErrorAlerts, checkNoErrorBanner, takeScreenshot } = helpers;
  const checks = [];
  const bucket = { pageErrors: [], failedRequests: [], consoleLines: [] };
  const name = 'commands FIT/ZOOMIN/ZOOMOUT, LINE, OPEN, LAYER, Options, About, refusal history';
  const screenshots = [];
  const observations = [];
  // `locale` is pinned so the ribbon's tab/item names are the English catalog's
  // own words: the case clicks real affordances by their accessible names.
  const container = await browser.newContext({
    viewport: { ...COMMAND_VIEWPORT },
    deviceScaleFactor: 1,
    locale: 'en-US',
  });
  const page = await newPage(container, bucket);
  let renderer = { webgl2: false, renderer: null };
  try {
    const response = await page.goto(options.url, { waitUntil: 'load', timeout: options.timeout });
    if (response === null || !response.ok()) {
      throw new Error(`the bundle URL did not load: ${options.url} -> ${response?.status() ?? 'no response'}`);
    }
    await waitForSession(page, options.timeout);

    const advertisement = await page.evaluate(() => {
      const module = window.__YACR_CANVAS_MODULE__;
      return module && typeof module.shell_commands === 'function' ? module.shell_commands() : null;
    });
    const commands = advertisement === null ? null : JSON.parse(advertisement);
    record(
      checks,
      Array.isArray(commands) && ['FIT', 'ZOOMIN', 'ZOOMOUT', 'LINE', 'OPEN'].every(selector => commands.includes(selector)),
      'the session advertises the camera selectors and the drawing commands',
      Array.isArray(commands) ? { count: commands.length, sample: commands.slice(0, 6) } : commands,
    );
    // The production page starts on its start panel (no document). The command
    // cases need a drawing, so open the authorized fixture through the real picker
    // once. The OPEN case below opens it again and still proves `importCount` grows.
    const setupChooserPromise = page.waitForEvent('filechooser', { timeout: options.timeout });
    await typeCommand(page, options, 'OPEN');
    const setupChooser = await setupChooserPromise;
    await setupChooser.setFiles(OPEN_DWG);
    await waitForLabel(page, OPEN_DWG_LABEL, options.timeout);
    record(checks, await dismissFormatNotice(page, options.timeout),
      'the DWG provenance notice is dismissed before the drawing gestures', null);

    const before = await readShellStatus(page);
    record(
      checks,
      before !== null && before.canFit === true && before.documentLabel !== null,
      'the live session reports canFit and a document (the gates FIT needs)',
      { canFit: before?.canFit, documentLabel: before?.documentLabel, entityCount: before?.entityCount },
    );

    // `FIT` first: it establishes the framing the current viewport really produces
    // (the start dock collapses after the first status, which resizes the canvas
    // without refitting), so the later comparison is like with like.
    const fitEcho = await typeCommand(page, options, 'FIT');
    record(checks, fitEcho === 'FIT', 'the command field echoes the typed selector', { typed: 'FIT', echoed: fitEcho });
    const fitted = await waitForScale(page, null, 0, options.timeout);
    record(checks, fitted !== null, 'FIT leaves the session with a usable camera', { scale: fitted });

    // ZOOMIN: one 1.25x step in, about the viewport centre.
    await typeCommand(page, options, 'ZOOMIN');
    const expectedIn = fitted === null ? null : fitted / ZOOM_IN_FACTOR;
    const zoomed = expectedIn === null
      ? null
      : await waitForScale(page, expectedIn, Math.abs(expectedIn) * 1e-9, options.timeout);
    record(
      checks,
      zoomed !== null && relativeDifference(zoomed, expectedIn) <= 1e-9,
      'ZOOMIN changes the live camera scale by exactly one step',
      { before: fitted, after: zoomed, expected: expectedIn },
    );
    const alertsAfterZoom = await readErrorAlerts(page);
    checkNoErrorBanner(checks, alertsAfterZoom, 'ZOOMIN');

    // FIT again: a refit must undo the zoom step (same rule, same retained bounds).
    await typeCommand(page, options, 'FIT');
    const refitted = fitted === null
      ? null
      : await waitForScale(page, fitted, Math.abs(fitted) * 1e-9, options.timeout);
    record(
      checks,
      refitted !== null && relativeDifference(refitted, fitted) <= 1e-9,
      'FIT returns the camera to the framing the zoom moved away from',
      { zoomed, refitted, fitted },
    );
    const alertsAfterFit = await readErrorAlerts(page);
    checkNoErrorBanner(checks, alertsAfterFit, 'FIT');

    // ZOOMOUT: the reciprocal step of ZOOMIN.
    await typeCommand(page, options, 'ZOOMOUT');
    const expectedOut = refitted === null ? null : refitted * ZOOM_IN_FACTOR;
    const zoomedOut = expectedOut === null
      ? null
      : await waitForScale(page, expectedOut, Math.abs(expectedOut) * 1e-9, options.timeout);
    record(
      checks,
      zoomedOut !== null && relativeDifference(zoomedOut, expectedOut) <= 1e-9,
      'ZOOMOUT applies the reciprocal step',
      { before: refitted, after: zoomedOut, expected: expectedOut },
    );
    const alertsAfterZoomOut = await readErrorAlerts(page);
    checkNoErrorBanner(checks, alertsAfterZoomOut, 'ZOOMOUT');

    // LINE: the whole drawing gesture through the shared input lane.
    const line = await runLineStep(page, options, checks, record, helpers);

    // OPEN: the host's file picker, then the session's own `open_bytes`.
    const importCountBefore = (await readShellStatus(page))?.importCount ?? null;
    const chooserPromise = page.waitForEvent('filechooser', { timeout: options.timeout });
    await typeCommand(page, options, 'OPEN');
    let chooser = null;
    try {
      chooser = await chooserPromise;
    } catch (error) {
      observations.push(`no file chooser: ${error.message}`);
    }
    record(checks, chooser !== null, 'OPEN opens the host file picker', chooser === null ? null : OPEN_DWG);
    if (chooser !== null) {
      await chooser.setFiles(OPEN_DWG);
      // The picker's bytes are read, then imported: `importCount` is the session's
      // own completion signal (the label is the same fixture either way).
      const imported = await waitForImportCount(page, typeof importCountBefore === 'number' ? importCountBefore : -1, options.timeout);
      record(checks, imported, 'the picked file is imported into the session', { before: importCountBefore });
      await waitForLabel(page, OPEN_DWG_LABEL, options.timeout);
      await dismissFormatNotice(page, options.timeout);
      const opened = await readShellStatus(page);
      record(
        checks,
        opened !== null && opened.documentLabel === OPEN_DWG_LABEL,
        'the session reports the opened file as its document label',
        { expected: OPEN_DWG_LABEL, label: opened?.documentLabel },
      );
      record(
        checks,
        opened?.entityCount === OPEN_DWG_ENTITY_COUNT,
        'the opened drawing is the fixture, with its four LINE entities',
        { expected: OPEN_DWG_ENTITY_COUNT, entityCount: opened?.entityCount, afterLine: line.entityAfter },
      );
      record(
        checks,
        typeof opened?.importCount === 'number' && typeof importCountBefore === 'number'
          && opened.importCount > importCountBefore,
        'the open installed another document (importCount grew)',
        { before: importCountBefore, after: opened?.importCount },
      );
    }
    const alertsAfterOpen = await readErrorAlerts(page);
    checkNoErrorBanner(checks, alertsAfterOpen, 'OPEN');

    // The docked palettes and the Options dialog: the surfaces that used to be
    // hidden because the carrier reported no document state of its own.
    await runPanelsStep(page, options, checks, record, helpers);

    // About: the in-DOM dialog, and the modal gate that refuses CAD input.
    await runAboutStep(page, options, checks, record, helpers);

    // The refusal path: one row, no line under the field, and the history popup
    // as an upward overlay that leaves the status bar on screen. Its own module,
    // so this one stays under the 1000-line bound.
    await runHistoryPopupStep(page, options, {
      checks, record, helpers, observations, typeCommand, fieldId: FIELD_ID,
      // The pointer lane, so the expanded record can be shown with real output.
      partitionBox: () => partitionBox(page),
      clickPartition,
      waitForToolPoints,
    });

    for (const text of [...alertsAfterZoom, ...alertsAfterFit, ...alertsAfterZoomOut, ...alertsAfterOpen]) {
      observations.push(`visible alert: ${text}`);
    }

    record(checks, bucket.pageErrors.length === 0, 'no uncaught page error during the commands', bucket.pageErrors);
    renderer = await page.evaluate(() => {
      const scratch = document.createElement('canvas');
      const gl = scratch.getContext('webgl2');
      if (!gl) return { webgl2: false, renderer: null };
      const info = gl.getExtension('WEBGL_debug_renderer_info');
      const reported = info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER);
      gl.getExtension('WEBGL_lose_context')?.loseContext();
      return { webgl2: true, renderer: reported === null ? null : String(reported) };
    });
    const pixels = await measureCanvasPixels(page, options.evidence, 'presented-commands');
    record(checks, pixels.ok, 'the CAD canvas still shows a frame after the commands', pixels.detail);
    if (options.evidence) {
      const shot = await takeScreenshot(page, options.evidence, 'commands-open.png');
      screenshots.push(shot);
      record(checks, shot.bytes > 0, 'screenshot commands-open.png written', shot.file);
    }
  } catch (error) {
    record(checks, false, 'command case ran to completion', error.message);
  } finally {
    await container.close();
  }
  return { name, checks, bucket, renderer, screenshots, observations };
}

module.exports = {
  runCommandCase,
  OPEN_DWG,
  OPEN_DWG_LABEL,
  OPEN_DWG_ENTITY_COUNT,
  ZOOM_IN_FACTOR,
  COMMAND_VIEWPORT,
};
