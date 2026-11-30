'use strict';

/*
 * The click-built 3D part of the concept-domain acceptance case.
 *
 * The deployed Web bundle compiles only the DWG/DXF connectors, so this case
 * cannot open the committed CC0 glTF cube; the mesh path is instead exercised
 * end to end through SketchUp's own **Follow Me** tool (a closed profile plus an
 * open LINE path), then **Union** on the two resulting `AcDbSubDMesh` rows.
 * The external `fixtures/gltf/BoxVertexColors.glb` fixture is covered by
 * `cargo test -p cad-connector-gltf --test cc0_box_vertex_colors`.
 *
 * Every point is a real Playwright click on the CAD partition; the only reads
 * are the session's own `shell_status()`.
 */

const {
  clickTool,
  drawTool,
  outlinerLabels,
  readStatus,
  selectOutliner,
  toolEnabled,
  waitForStatus,
} = require('./driver.cjs');

/** Wait until the Outliner lists at least `minimum` rows containing `text`. */
async function waitForOutliner(page, text, minimum, timeout) {
  const started = Date.now();
  while (Date.now() - started < timeout) {
    const labels = await outlinerLabels(page);
    if (labels.filter(label => label.includes(text)).length >= minimum) return labels;
    await page.waitForTimeout(100);
  }
  return outlinerLabels(page);
}

/** One Follow Me body: rectangle profile + straight LINE path, then Enter. */
async function followMeMesh(page, box, timeout, profile, path) {
  const labelsBefore = await outlinerLabels(page);
  const polylinesBefore = labelsBefore.filter(label => label.includes('AcDbPolyline')).length;
  const linesBefore = labelsBefore.filter(label => label.includes('AcDbLine')).length;
  const rectangle = await drawTool(page, box, 'Rectangle', profile, timeout);
  const line = await drawTool(page, box, 'Line', path, timeout);
  if (!rectangle.started || !line.started) {
    return { ok: false, rectangle, line, reason: 'draw tool did not start' };
  }
  await waitForOutliner(page, 'AcDbPolyline', polylinesBefore + 1, timeout);
  await waitForOutliner(page, 'AcDbLine', linesBefore + 1, timeout);
  // Newest rectangle and newest line: the two rows this body was drawn from.
  if (!(await selectOutliner(page, 'AcDbPolyline', { index: null }))) {
    return { ok: false, rectangle, line, reason: 'no polyline row' };
  }
  if (!(await selectOutliner(page, 'AcDbLine', { modifier: true, index: null }))) {
    return { ok: false, rectangle, line, reason: 'no line row' };
  }
  const selected = await waitForStatus(page, s => (s.selection?.count ?? 0) === 2, timeout, 'profile+path selection');
  if (selected?.selection?.count !== 2) {
    return { ok: false, rectangle, line, reason: 'profile+path selection did not reach 2' };
  }
  if (!(await toolEnabled(page, 'Follow me', timeout))) {
    return { ok: false, rectangle, line, reason: 'Follow me stayed disabled with a profile and a path selected' };
  }
  const before = (await readStatus(page))?.entityCount ?? null;
  const press = await clickTool(page, 'Follow me');
  if (!press.found || press.disabled) {
    return { ok: false, rectangle, line, reason: 'Follow me cell did not run' };
  }
  const started = await waitForStatus(page, s => s.tool != null, timeout, 'Follow me tool');
  if (started?.tool == null) {
    return { ok: false, rectangle, line, reason: 'Follow me did not start a tool' };
  }
  // Follow Me is a zero-point tool: it needs the selection and Enter.
  await page.keyboard.press('Enter');
  const done = await waitForStatus(
    page,
    s => s.tool == null && s.entityCount === (before ?? 0) + 1,
    timeout,
    'Follow me commit',
  );
  return {
    ok: done?.entityCount === (before ?? 0) + 1,
    rectangle,
    line,
    before,
    after: done?.entityCount ?? null,
    error: done?.error ?? null,
  };
}

/**
 * Build two Follow Me meshes and union them.
 *
 * Returns every fact the case asserts, including the refusal/alerts surface, so
 * a failure identifies which gesture stopped working instead of only the last
 * count.
 */
async function buildBooleanScene(page, box, timeout) {
  const first = await followMeMesh(
    page, box, timeout,
    [[0.20, 0.55], [0.36, 0.70]],
    [[0.28, 0.62], [0.28, 0.85]],
  );
  if (!first.ok) return { first, second: null, union: null };
  const second = await followMeMesh(
    page, box, timeout,
    [[0.30, 0.50], [0.46, 0.65]],
    [[0.38, 0.57], [0.38, 0.30]],
  );
  if (!second.ok) return { first, second, union: null };

  const labels = await waitForOutliner(page, 'AcDbSubDMesh', 2, timeout);
  const meshRows = labels.filter(label => label.includes('AcDbSubDMesh'));
  if (meshRows.length < 2) {
    return { first, second, union: { ok: false, reason: 'fewer than two mesh rows', labels } };
  }
  if (!(await selectOutliner(page, 'AcDbSubDMesh', { index: 0 }))) {
    return { first, second, union: { ok: false, reason: 'first mesh row missing', labels } };
  }
  if (!(await selectOutliner(page, 'AcDbSubDMesh', { modifier: true, index: 1 }))) {
    return { first, second, union: { ok: false, reason: 'second mesh row missing', labels } };
  }
  const selected = await waitForStatus(page, s => (s.selection?.count ?? 0) === 2, timeout, 'two-mesh selection');
  if (selected?.selection?.count !== 2) {
    return { first, second, union: { ok: false, reason: 'two-mesh selection did not reach 2', labels } };
  }
  const enabled = await toolEnabled(page, 'Union', timeout);
  const before = (await readStatus(page))?.entityCount ?? null;
  if (!enabled) {
    return { first, second, union: { ok: false, reason: 'Union stayed disabled with two meshes', labels } };
  }
  const press = await clickTool(page, 'Union');
  if (!press.found || press.disabled) {
    return { first, second, union: { ok: false, reason: 'Union cell did not run', labels } };
  }
  // A boolean replaces both operands with one product (count -1). dom-canvas
  // computes inline but commits on the next owner tick, so poll the session.
  const settled = await waitForStatus(
    page,
    s => s.tool == null && s.entityCount === (before ?? 0) - 1,
    Math.max(timeout, 20000),
    'Union commit',
  );
  // The entity count changes before the Outliner's host read refreshes; wait for
  // the row projection, not just the count.
  let afterMeshes = [];
  const rowStarted = Date.now();
  while (Date.now() - rowStarted < timeout) {
    const labelsAfterUnion = await outlinerLabels(page);
    afterMeshes = labelsAfterUnion.filter(label => label.includes('AcDbSubDMesh'));
    if (afterMeshes.length === 1) break;
    await page.waitForTimeout(100);
  }
  return {
    first,
    second,
    union: {
      ok: settled?.entityCount === (before ?? 0) - 1 && afterMeshes.length === 1,
      before,
      after: settled?.entityCount ?? null,
      error: settled?.error ?? null,
      meshRowsBefore: meshRows,
      meshRowsAfter: afterMeshes,
    },
  };
}

module.exports = { buildBooleanScene, followMeMesh };
