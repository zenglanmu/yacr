'use strict';

/*
 * The named steps of `scripts/web-ui-command-case.cjs` (`LINE`, panels/Options,
 * About), kept in their own module so every code file stays under the 500-line
 * bound. Each step records through the caller's `record`, in the same order.
 */

const { measureCanvasPixels } = require('../../canvas-pixels.cjs');
const { LINE_PICKS } = require('./config.cjs');
const {
  clickPartition,
  clickRibbonItem,
  grabCanvas,
  partitionBox,
  readSetting,
  readShellStatus,
  readToolPoints,
  typeCommand,
  waitForChromeTool,
  waitForEntityCount,
  waitForNoTool,
  waitForSettingChange,
  waitForToolPoints,
} = require('./helpers.cjs');

/**
 * The `LINE` step: start the tool, pick two points, finish it.
 *
 * `true` when the session's own status shows the whole gesture: a tool with two
 * captured points after the clicks, and one more entity after Enter.
 */
async function runLineStep(page, options, checks, record, helpers) {
  const { checkNoErrorBanner, readErrorAlerts } = helpers;
  const box = await partitionBox(page);
  record(checks, box !== null && box.width > 50 && box.height > 50, 'the CAD partition has a clickable box', box);
  const before = await readShellStatus(page);
  const entityBefore = typeof before?.entityCount === 'number' ? before.entityCount : null;
  record(checks, entityBefore !== null, 'the live session reports an entity count to grow', {
    entityCount: before?.entityCount,
  });
  const pixelsBefore = await measureCanvasPixels(page, options.evidence, 'line-before');
  // The raw PNG is the other half of the evidence: `nonModalPixels` counts the ink,
  // the bytes prove the composite really differs.
  const shotBefore = await grabCanvas(page);

  const echo = await typeCommand(page, options, 'LINE');
  record(checks, echo === 'LINE', 'the command field echoes LINE', { typed: 'LINE', echoed: echo });
  const started = await waitForToolPoints(page, 0, options.timeout);
  const startedStatus = await readShellStatus(page);
  record(
    checks,
    started && startedStatus?.tool != null,
    'LINE starts a tool in the session (the command funnel reaches the router)',
    { tool: startedStatus?.tool ?? null },
  );
  // Enter is the tool's confirm key **only once the chrome's own status has the
  // tool**: the key handler reads the polled `cad_status` (4 Hz), not the session
  // directly, and a chord pressed before that poll reloads the handler belongs to
  // nobody. The status bar's tool chip is that fact made visible, so the case waits
  // for the affordance instead of sleeping.
  record(checks, await waitForChromeTool(page, options.timeout), 'the chrome shows the active tool it can confirm', null);

  if (box !== null) {
    // Two real mouse clicks on the partition: this is the pointer lane
    // (`probe_input`), not a synthetic session call.
    await clickPartition(page, box, LINE_PICKS[0]);
    const first = await waitForToolPoints(page, 1, options.timeout);
    record(checks, first, 'the first canvas click is accepted as a pick', { points: await readToolPoints(page) });
    await clickPartition(page, box, LINE_PICKS[1]);
    const second = await waitForToolPoints(page, 2, options.timeout);
    record(checks, second, 'the second canvas click is accepted as a pick', { points: await readToolPoints(page) });
  }

  // The press that confirms must not be aimed at a text field: the same Enter in
  // the command line is the line's submit, not the tool's confirm.
  const focusBefore = await page.evaluate(() => {
    const active = document.activeElement;
    return {
      hasFocus: document.hasFocus(),
      tag: active === null ? null : active.tagName,
      isTextField: active !== null && ['INPUT', 'TEXTAREA', 'SELECT'].includes(active.tagName),
    };
  });
  record(checks, focusBefore.hasFocus && focusBefore.isTextField === false, 'the keyboard belongs to the drawing, not a text field', focusBefore);
  await page.keyboard.press('Enter');
  const grew = entityBefore === null ? false : await waitForEntityCount(page, entityBefore, options.timeout);
  const ended = await waitForNoTool(page, options.timeout);
  const after = await readShellStatus(page);
  const logTail = (after?.commandLog ?? []).slice(-3).map(entry => ({
    kind: entry.kind, command: entry.command, code: entry.code,
  }));
  record(checks, grew, 'Enter finishes LINE and the session holds one more entity', {
    before: entityBefore,
    after: after?.entityCount,
    focusBefore,
    commandLogTail: logTail,
  });
  record(checks, ended, 'the tool ends after the command is finished', { tool: after?.tool ?? null });

  // The frame loop is what makes the click visible: an input asks for frames, and
  // the composited pixels must change (a session state that never repaints would
  // pass every status assertion above and still show nothing).
  const pixelsAfter = await measureCanvasPixels(page, options.evidence, 'line-after');
  record(checks, pixelsAfter.ok, 'the canvas still shows a frame after the gesture', pixelsAfter.detail);
  const inkBefore = pixelsBefore.detail?.nonModalPixels ?? null;
  const inkAfter = pixelsAfter.detail?.nonModalPixels ?? null;
  record(
    checks,
    typeof inkBefore === 'number' && typeof inkAfter === 'number' && inkAfter > inkBefore,
    'the new line adds ink to the composited canvas (the frame loop repainted)',
    { nonModalPixelsBefore: inkBefore, nonModalPixelsAfter: inkAfter },
  );
  const shotAfter = await grabCanvas(page);
  record(
    checks,
    shotBefore.length > 0 && shotAfter.length > 0 && !shotBefore.equals(shotAfter),
    'the composited canvas differs before and after the gesture',
    { bytesBefore: shotBefore.length, bytesAfter: shotAfter.length, identical: shotBefore.equals(shotAfter) },
  );
  const alerts = await readErrorAlerts(page);
  checkNoErrorBanner(checks, alerts, 'the LINE gesture');
  return { entityBefore, entityAfter: after?.entityCount ?? null, inkBefore, inkAfter };
}

/**
 * The palette / settings step: the two docked surfaces and the Options dialog.
 *
 * Both used to be hidden or refused on this carrier (`palettesAvailable: false`,
 * `cad_settings`/`cad_set_setting` unmapped). They are the session's own data now,
 * so the check is the ordinary one: `LAYER` fills the palette from `cad_layers`, and
 * the Options dialog's Apply really writes through `cad_set_setting`.
 */
async function runPanelsStep(page, options, checks, record, helpers) {
  const { checkNoErrorBanner, readErrorAlerts } = helpers;
  // `LAYER` is a chrome-local selector: the palette opens from the chrome and reads
  // the session's layer table itself.
  await typeCommand(page, options, 'LAYER');
  const palette = page.locator('section.palette.layers');
  let paletteVisible = false;
  try {
    await palette.waitFor({ state: 'visible', timeout: options.timeout });
    paletteVisible = true;
  } catch (error) {
    paletteVisible = false;
  }
  record(checks, paletteVisible, 'LAYER opens the docked layers palette on this carrier', null);
  if (paletteVisible) {
    const rows = await page.locator('.layers__list li').count();
    record(checks, rows >= 1, 'the palette is filled from the session\'s own layer table', { rows });
  }
  checkNoErrorBanner(checks, await readErrorAlerts(page), 'LAYER');

  // The Options dialog reads `cad_settings` and writes `cad_set_setting` on Apply.
  const gridBefore = await readSetting(page, 'grid');
  await clickRibbonItem(page, options, 'File', 'Options', 'Utilities');
  const overlay = page.locator('.popup-overlay[data-yacr-popup="options"]');
  let opened = false;
  try {
    await overlay.waitFor({ state: 'visible', timeout: options.timeout });
    opened = true;
  } catch (error) {
    opened = false;
  }
  record(checks, opened, 'the ribbon Options entry opens the in-DOM Options dialog', null);
  if (!opened) return;
  const gridBox = page.locator('#options-field-grid').first();
  record(checks, await gridBox.count() === 1, 'the dialog is populated from cad_settings', null);
  await gridBox.click();
  await page.getByRole('button', { name: 'Apply', exact: true }).click();
  const changed = await waitForSettingChange(page, 'grid', gridBefore, options.timeout);
  const gridAfter = await readSetting(page, 'grid');
  record(checks, changed, 'Apply writes the setting through the session (cad_set_setting)', {
    before: gridBefore, after: gridAfter,
  });
  checkNoErrorBanner(checks, await readErrorAlerts(page), 'the Options dialog');
  await page.getByRole('button', { name: 'OK', exact: true }).click();
  let closed = false;
  try {
    await overlay.waitFor({ state: 'detached', timeout: options.timeout });
    closed = true;
  } catch (error) {
    closed = false;
  }
  record(checks, closed, 'OK closes the Options dialog', null);
  record(
    checks,
    (await readShellStatus(page))?.popup == null,
    'the session cleared its modal gate after OK',
    (await readShellStatus(page))?.popup ?? null,
  );
}

/**
 * The About step: open the dialog from the ribbon, prove the gate, close it.
 *
 * The overlay is the chrome's own in-DOM layer (`data-yacr-popup`), and the gate is
 * the **session's**: while a modal popup is open every CAD interaction is refused by
 * name, so a click that reaches `.native-input` can never move the drawing.
 */
async function runAboutStep(page, options, checks, record, helpers) {
  const { checkNoErrorBanner, readErrorAlerts } = helpers;
  const opened = await readShellStatus(page);
  await clickRibbonItem(page, options, 'File', 'About', 'Utilities');

  const overlay = page.locator('.popup-overlay');
  let visible = false;
  try {
    await overlay.waitFor({ state: 'visible', timeout: options.timeout });
    visible = true;
  } catch (error) {
    visible = false;
  }
  record(checks, visible, 'the ribbon About entry opens the in-DOM overlay', visible ? null : 'overlay absent');
  if (!visible) return;
  record(
    checks,
    (await overlay.getAttribute('data-yacr-popup')) === 'about',
    'the overlay is the About dialog',
    await overlay.getAttribute('data-yacr-popup'),
  );
  record(checks, (await page.locator('.popup-dialog').count()) === 1, 'exactly one dialog is rendered', null);

  // The session's own modal gate: a CAD interaction is refused by name while the
  // dialog is open (ADR-0021 D2). Asked of the session, not of the DOM.
  const gate = await page.evaluate(() => {
    const module = window.__YACR_CANVAS_MODULE__;
    if (!module || typeof module.probe_input !== 'function') return null;
    try {
      return JSON.parse(module.probe_input(JSON.stringify({
        sequence: 1, kind: 'pointer_down', x: 10, y: 10, button: 0, shift: false,
      })));
    } catch (error) {
      return { threw: String(error) };
    }
  });
  record(
    checks,
    gate !== null && gate.accepted === false && typeof gate.reason === 'string' && gate.reason.length > 0,
    'the session refuses a CAD interaction while the dialog is open',
    gate,
  );

  // And a real click on the partition changes nothing: the overlay owns the
  // pointer, and the lane is suspended for as long as the dialog is up.
  const box = await partitionBox(page);
  const before = await readShellStatus(page);
  if (box !== null) {
    await clickPartition(page, box, LINE_PICKS[0]);
    await page.waitForTimeout(400);
  }
  const after = await readShellStatus(page);
  record(
    checks,
    before !== null && after !== null
      && before.entityCount === after.entityCount
      && JSON.stringify(before.tool ?? null) === JSON.stringify(after.tool ?? null),
    'a canvas click while the dialog is open changes nothing in the session',
    { before: { entityCount: before?.entityCount, tool: before?.tool ?? null }, after: { entityCount: after?.entityCount, tool: after?.tool ?? null } },
  );
  checkNoErrorBanner(checks, await readErrorAlerts(page), 'the About dialog');

  await page.keyboard.press('Escape');
  let closed = false;
  try {
    await overlay.waitFor({ state: 'detached', timeout: options.timeout });
    closed = true;
  } catch (error) {
    closed = false;
  }
  record(checks, closed, 'Escape closes the dialog (the overlay is gone)', null);
  record(
    checks,
    (await readShellStatus(page))?.popup == null,
    'the session cleared its modal gate',
    (await readShellStatus(page))?.popup ?? null,
  );
  return opened;
}

module.exports = { runLineStep, runPanelsStep, runAboutStep };
