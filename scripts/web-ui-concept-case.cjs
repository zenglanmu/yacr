#!/usr/bin/env node
/*
 * Concept-domain acceptance case of `scripts/web-ui-smoke.cjs`.
 *
 * What this case proves (and only this):
 *   - the **Concept modelling** profile is reachable through the real dock
 *     switcher and writes `concept` into the document's `application_domain`;
 *   - its chassis renders: the eight documented toolbar groups (69 cells), the
 *     menu bar, and the default tray;
 *   - `Line`, `Rectangle` and `Erase` run end to end through toolbar clicks and
 *     real canvas picks (`probe_input`), changing the session's entity count;
 *   - **Follow Me** builds two closed `AcDbSubDMesh` bodies from click-drawn
 *     rectangle profiles and LINE paths, and **Union** replaces the two operands
 *     with one mesh body (one fewer entity, one mesh row left);
 *   - every top-level menu opens, and every enabled toolbar cell is clickable
 *     (the bounded sweep classifies tool starts, refusals, disabled cells and
 *     file commands it deliberately skips).
 *
 * What it does NOT prove: pixels as visual correctness, GPU behaviour, native
 * carriers, `.skp` import, or the external glTF fixture. The browser bundle is
 * SwiftShader software rendering and the deployed bundle is DWG/DXF-only, so
 * the 3D bodies are built by Follow Me, not imported. The committed CC0 glTF
 * cube is covered by `cargo test -p cad-connector-gltf --test cc0_box_vertex_colors`.
 */
'use strict';

const {
  clickCanvas,
  clickTool,
  drawTool,
  readStatus,
  waitForStatus,
} = require('./lib/web-ui-concept/driver.cjs');
const { buildBooleanScene } = require('./lib/web-ui-concept/scene.cjs');
const { runToolbarSweep } = require('./lib/web-ui-concept/sweep.cjs');
const { canvasBox } = require('./lib/web-ui-concept/driver.cjs');

const CONCEPT_VIEWPORT = Object.freeze({ width: 1600, height: 1000 });
const LINE_PICKS = Object.freeze([[0.35, 0.60], [0.55, 0.45]]);
const RECT_PICKS = Object.freeze([[0.60, 0.65], [0.72, 0.75]]);
/** The midpoint of {@link LINE_PICKS}, used to select the line. */
const LINE_MIDPOINT = Object.freeze([0.45, 0.525]);

/**
 * Run the concept case on an already-running browser/server pair.
 *
 * `helpers` are the smoke suite's own page utilities, so this module owns no
 * second harness (browser launch, server, reporting and buckets stay there).
 */
async function runConceptCase(browser, options, helpers) {
  const { record, newPage, waitForSession, readErrorAlerts, checkNoErrorBanner, takeScreenshot } = helpers;
  const checks = [];
  const bucket = { pageErrors: [], failedRequests: [], consoleLines: [] };
  const observations = [];
  const screenshots = [];
  const name = 'concept domain: 2D clicks, Follow Me meshes, mesh Union, toolbar sweep';
  const container = await browser.newContext({
    viewport: { ...CONCEPT_VIEWPORT },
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

    // ---- start a document and switch the profile through real clicks --------
    await page.getByRole('button', { name: 'New blank drawing', exact: true })
      .click({ timeout: options.timeout });
    let status = await waitForStatus(page, s => s.documentLabel != null, options.timeout, 'NEW');
    record(checks, status?.documentLabel != null, 'NEW click starts a document', {
      label: status?.documentLabel ?? null,
      entities: status?.entityCount ?? null,
    });
    record(checks, status?.applicationDomain === 'cad2d', 'a new document starts in cad2d',
      status?.applicationDomain ?? null);

    await page.locator('.domain-switcher__button').click({ timeout: options.timeout });
    const dialog = page.getByRole('dialog', { name: 'Application domain' });
    await dialog.waitFor({ state: 'visible', timeout: options.timeout });
    await dialog.getByRole('radio', { name: /Concept modelling/ }).click();
    await page.getByRole('button', { name: 'OK', exact: true }).click();
    status = await waitForStatus(page, s => s.applicationDomain === 'concept', options.timeout, 'concept domain');
    record(checks, status?.applicationDomain === 'concept',
      'the dock switcher writes concept into application_domain', status?.applicationDomain ?? null);
    await page.waitForFunction(() => document.documentElement.dataset.domain === 'concept', null,
      { timeout: options.timeout });

    // ---- chassis ------------------------------------------------------------
    const toolbar = page.locator('.concept-toolbar');
    const menubar = page.locator('.domain-menubar');
    const tray = page.locator('.concept-tray');
    record(checks, await toolbar.isVisible(), 'concept toolbar renders', null);
    record(checks, await menubar.isVisible(), 'concept menu bar renders', null);
    record(checks, await tray.isVisible(), 'concept default tray renders', null);
    const groups = await page.locator('.concept-toolgroup').evaluateAll(nodes =>
      nodes.map(node => node.getAttribute('aria-label')));
    const cellCount = await page.locator('.concept-tool').count();
    record(checks, groups.length === 8, 'the eight documented toolbar groups render', groups);
    record(checks, cellCount === 69, 'the large tool set renders its 69 cells', { cellCount });
    const menuCount = await page.locator('.domain-menubar [role="menuitem"]').count();
    record(checks, menuCount === 9, 'the nine documented top-level menus render', { menuCount });
    const sectionCount = await page.locator('.concept-tray__section').count();
    record(checks, sectionCount >= 10, 'the default-tray panels render', { sectionCount });
    if (options.evidence) {
      const shot = await takeScreenshot(page, options.evidence, 'concept-domain.png');
      screenshots.push(shot);
      record(checks, shot.bytes > 0, 'screenshot concept-domain.png written', shot.file);
    }
    checkNoErrorBanner(checks, await readErrorAlerts(page), 'the profile switch');

    const box = await canvasBox(page);
    record(checks, box !== null && box.width > 500 && box.height > 400,
      'the CAD partition has a usable click box',
      box ? { width: Math.round(box.width), height: Math.round(box.height) } : null);

    // ---- 2D through clicks --------------------------------------------------
    let line = await drawTool(page, box, 'Line', LINE_PICKS, options.timeout);
    record(checks, line.started && line.after === (line.before ?? 0) + 1,
      'Line: two canvas clicks + Enter add one entity',
      { before: line.before, after: line.after, picks: line.picks });
    let rectangle = await drawTool(page, box, 'Rectangle', RECT_PICKS, options.timeout);
    record(checks, rectangle.started && rectangle.after === (rectangle.before ?? 0) + 1,
      'Rectangle: two canvas clicks add one entity',
      { before: rectangle.before, after: rectangle.after, picks: rectangle.picks });

    const beforeErase = (await readStatus(page))?.entityCount ?? null;
    await clickCanvas(page, box, LINE_MIDPOINT[0], LINE_MIDPOINT[1]);
    status = await waitForStatus(page, s => (s.selection?.count ?? 0) >= 1, options.timeout, 'line selection');
    record(checks, (status?.selection?.count ?? 0) >= 1,
      'a canvas click selects the drawn line', status?.selection?.count ?? 0);
    if ((status?.selection?.count ?? 0) >= 1) {
      await clickTool(page, 'Erase');
      status = await waitForStatus(page, s => s.entityCount === beforeErase - 1,
        options.timeout, 'erase');
      record(checks, status?.entityCount === beforeErase - 1,
        'Erase deletes the selected line', { before: beforeErase, after: status?.entityCount });
    }
    checkNoErrorBanner(checks, await readErrorAlerts(page), 'the 2D gestures');

    // ---- Follow Me meshes + Union ------------------------------------------
    const scene = await buildBooleanScene(page, box, options.timeout);
    record(checks, scene.first.ok, 'Follow Me #1: rectangle profile + LINE path add one mesh',
      scene.first.ok ? { before: scene.first.before, after: scene.first.after } : scene.first);
    record(checks, scene.second?.ok === true, 'Follow Me #2: a second click-built mesh body',
      scene.second?.ok ? { before: scene.second.before, after: scene.second.after } : scene.second);
    // `buildBooleanScene` already consumed the two meshes in the union; the
    // pre-union projection it captured is what proves both rows existed.
    const meshRowsBefore = scene.union?.meshRowsBefore ?? [];
    record(checks, meshRowsBefore.length >= 2, 'the Outliner listed both AcDbSubDMesh rows before the union',
      { meshRowsBefore });
    record(checks, scene.union?.ok === true,
      'Union replaces two selected meshes with one body (entity count -1)',
      scene.union?.ok ? {
        before: scene.union.before,
        after: scene.union.after,
        meshes: scene.union.meshRowsAfter,
      } : scene.union);
    if (scene.union?.ok) {
      record(checks, scene.union.meshRowsAfter.length === 1,
        'exactly one AcDbSubDMesh row survives the union', scene.union.meshRowsAfter);
    }
    checkNoErrorBanner(checks, await readErrorAlerts(page), 'Follow Me and Union');

    // Put the result in a real 3D view (the view switch is a session command).
    await clickTool(page, 'Isometric');
    status = await waitForStatus(page, s => s.view?.mode === '3d', options.timeout, '3d view');
    record(checks, status?.view?.mode === '3d', 'Isometric switches the session to a 3D view',
      status?.view ?? null);
    if (options.evidence) {
      const shot = await takeScreenshot(page, options.evidence, 'concept-3d-union.png');
      screenshots.push(shot);
      record(checks, shot.bytes > 0, 'screenshot concept-3d-union.png written', shot.file);
    }

    // ---- menus and tray -----------------------------------------------------
    let openedMenus = 0;
    for (let index = 0; index < menuCount; index += 1) {
      const item = page.locator('.domain-menubar [role="menuitem"]').nth(index);
      await item.click();
      await page.waitForTimeout(100);
      if (await page.locator('[role="menu"]').count() > 0) openedMenus += 1;
      await page.keyboard.press('Escape');
    }
    record(checks, openedMenus === menuCount, 'every top-level concept menu opens',
      { menus: menuCount, openedMenus });
    const outliner = page.locator('.concept-tray__section[data-kind="outliner"]');
    record(checks, await outliner.count() === 1, 'the Outliner tray section exists', null);
    // Default Tray panels start collapsed (the 2026 tray opens a panel from its
    // header chevron), so expand the two panels whose bodies are inspected.
    await outliner.locator('.concept-tray__toggle').click();
    await page.waitForTimeout(100);
    const trayRows = await page.locator('.concept-tray__section[data-kind="outliner"] .concept-outliner__name').count();
    record(checks, trayRows > 0, 'the Outliner lists the document after the union', { trayRows });
    const styles = page.locator('.concept-tray__section[data-kind="styles"]');
    record(checks, await styles.count() === 1, 'the Styles tray section exists', null);
    await styles.locator('.concept-tray__toggle').click();
    await page.waitForTimeout(100);
    record(checks, await styles.locator('button').count() >= 1,
      'the Styles panel renders real controls', null);

    // ---- bounded toolbar sweep ---------------------------------------------
    // It runs last: some cells (Undo/Redo, palettes) intentionally change state.
    const sweep = await runToolbarSweep(page);
    const failedClicks = sweep.rows.filter(row => row.outcome === 'click-failed');
    const silentRefusals = sweep.rows.filter(row =>
      row.outcome === 'refusal' && !row.alert && !row.logError);
    record(checks, sweep.total === 69, 'the sweep clicked the whole 69-cell tool set',
      { total: sweep.total, outcomes: sweep.outcomes });
    record(checks, failedClicks.length === 0, 'every enabled concept toolbar cell is clickable',
      { outcomes: sweep.outcomes, failed: failedClicks.map(row => row.label) });
    record(checks, silentRefusals.length === 0,
      'every refusal carries a named alert or command-log error',
      { outcomes: sweep.outcomes, silent: silentRefusals.map(row => row.label) });
    observations.push(
      `toolbar sweep: ${JSON.stringify(sweep.outcomes)}; ` +
      `chrome-local: ${JSON.stringify(sweep.rows
        .filter(row => row.outcome === 'no-observable-change')
        .map(row => row.label))}`,
    );
    record(checks, bucket.pageErrors.length === 0, 'no uncaught page error during the sweep',
      bucket.pageErrors.slice(-5));

    // ---- renderer + screenshot ---------------------------------------------
    renderer = await page.evaluate(() => {
      const scratch = document.createElement('canvas');
      const gl = scratch.getContext('webgl2');
      if (!gl) return { webgl2: false, renderer: null };
      const info = gl.getExtension('WEBGL_debug_renderer_info');
      const reported = info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER);
      gl.getExtension('WEBGL_lose_context')?.loseContext();
      return { webgl2: true, renderer: reported === null ? null : String(reported) };
    });
    if (options.evidence) {
      const shot = await takeScreenshot(page, options.evidence, 'concept-after-sweep.png');
      screenshots.push(shot);
      record(checks, shot.bytes > 0, 'screenshot concept-after-sweep.png written', shot.file);
    }
  } catch (error) {
    record(checks, false, 'concept case ran to completion', error.message);
  } finally {
    await container.close();
  }
  return { name, checks, bucket, renderer, screenshots, observations };
}

module.exports = { runConceptCase, CONCEPT_VIEWPORT };
