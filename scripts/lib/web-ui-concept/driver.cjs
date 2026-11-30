'use strict';

/*
 * Page-side helpers of `scripts/web-ui-concept-case.cjs`.
 *
 * Everything here drives the real chrome: the session's own `shell_status()`
 * snapshot is the only authority read, and every pick is a Playwright mouse
 * click on `.native-input` (the shared `probe_input` lane), never a synthetic
 * session call. The module owns no browser/server lifecycle; the smoke suite
 * passes its page helpers in.
 */

/** The live session's parsed `shell_status()` snapshot, or `null`. */
function readStatus(page) {
  return page.evaluate(() => {
    const module = window.__YACR_CANVAS_MODULE__;
    if (!module || typeof module.shell_status !== 'function') return null;
    try {
      return JSON.parse(module.shell_status());
    } catch (error) {
      return { unreadable: String(error) };
    }
  });
}

/**
 * Poll `shell_status()` until `predicate` holds.
 *
 * Returns the last snapshot either way; callers assert the fields they need, so
 * a timeout is a failed check with detail, not a thrown test.
 */
async function waitForStatus(page, predicate, timeout, label = 'status') {
  const started = Date.now();
  let last = null;
  while (Date.now() - started < timeout) {
    last = await readStatus(page);
    if (last && predicate(last)) return last;
    await page.waitForTimeout(100);
  }
  last = await readStatus(page);
  if (last && predicate(last)) return last;
  return { __timeout: label, last };
}

/** Visible `role="alert"` text (the chrome's one error surface). */
async function alertsText(page) {
  const alerts = page.locator('[role="alert"]');
  const count = await alerts.count();
  const out = [];
  for (let index = 0; index < count; index += 1) {
    if (!(await alerts.nth(index).isVisible())) continue;
    const text = (await alerts.nth(index).innerText()).trim();
    if (text.length > 0) out.push(text);
  }
  return out;
}

/** The CAD partition box in viewport CSS px (the click target). */
async function canvasBox(page) {
  return page.evaluate(() => {
    const node = document.querySelector('.native-input');
    if (!node) return null;
    const rect = node.getBoundingClientRect();
    return { x: rect.x, y: rect.y, width: rect.width, height: rect.height };
  });
}

/** Click one fraction of the CAD partition with the real mouse. */
async function clickCanvas(page, box, fx, fy) {
  await page.mouse.click(box.x + box.width * fx, box.y + box.height * fy);
}

/**
 * Click one concept toolbar cell by its English accessible name.
 *
 * Returns the cell's state instead of clicking a disabled control: a disabled
 * cell names its precondition in `title`, and that is an answer we assert, not
 * a failure to click.
 */
async function clickTool(page, label, occurrence = 0) {
  const button = page.locator(`.concept-tool[aria-label="${label}"]`).nth(occurrence);
  if (await button.count() === 0) return { found: false, disabled: true, title: '' };
  const disabled = (await button.getAttribute('aria-disabled')) === 'true';
  const title = (await button.getAttribute('title')) ?? '';
  if (!disabled) {
    await button.scrollIntoViewIfNeeded();
    await button.click();
  }
  return { found: true, disabled, title };
}

/** Whether a toolbar cell is currently enabled (the UI polls at 4 Hz). */
async function toolEnabled(page, label, timeout) {
  const started = Date.now();
  const button = page.locator(`.concept-tool[aria-label="${label}"]`).first();
  while (Date.now() - started < timeout) {
    if (await button.count() === 0) return false;
    if ((await button.getAttribute('aria-disabled')) !== 'true') return true;
    await page.waitForTimeout(100);
  }
  return false;
}

/** All Outliner row labels, in the host's pre-order. */
function outlinerLabels(page) {
  return page.locator('.concept-outliner__name').allInnerTexts();
}

/**
 * Click one Outliner row by visible type text.
 *
 * `index === null` uses the last match (the most recently drawn entity);
 * `modifier` sends Ctrl so the second row joins the selection instead of
 * replacing it. Selection itself is still the host's `cad_select_entities`.
 */
async function selectOutliner(page, text, { modifier = false, index = null } = {}) {
  const rows = page.locator('.concept-outliner__name', { hasText: text });
  const count = await rows.count();
  if (count === 0) return false;
  const row = index === null ? rows.last() : rows.nth(index);
  await row.click(modifier ? { modifiers: ['Control'] } : undefined);
  return true;
}

/** Start a draw tool, make each pick, finish it, and require one new entity. */
async function drawTool(page, box, label, picks, timeout) {
  const before = (await readStatus(page))?.entityCount ?? null;
  const press = await clickTool(page, label);
  if (!press.found || press.disabled) {
    return { started: false, before, after: before, picks: 0, title: press.title };
  }
  let status = await waitForStatus(page, s => s.tool != null, timeout, `${label} tool`);
  if (status?.tool == null) return { started: false, before, after: before, picks: 0, title: press.title };
  let picked = 0;
  for (let index = 0; index < picks.length; index += 1) {
    const [fx, fy] = picks[index];
    await clickCanvas(page, box, fx, fy);
    // A two-point tool may finish on its last click; accept either the next pick
    // or the finished command instead of sleeping on a fixed count.
    status = await waitForStatus(
      page,
      s => s.tool == null || (s.tool?.points ?? -1) >= index + 1,
      20000,
      `${label} pick ${index + 1}`,
    );
    if (status?.tool == null) break;
    picked = status?.tool?.points ?? picked;
  }
  if ((await readStatus(page))?.tool != null) await page.keyboard.press('Enter');
  status = await waitForStatus(
    page,
    s => s.tool == null && s.entityCount === (before ?? 0) + 1,
    timeout,
    `${label} commit`,
  );
  return { started: true, before, after: status?.entityCount ?? null, picks: picked, title: press.title };
}

/** Clear the selection through the Select state and a click on empty sky. */
async function clearSelection(page, box) {
  await clickTool(page, 'Select');
  await clickCanvas(page, box, 0.10, 0.10);
  await waitForStatus(page, s => (s.selection?.count ?? 0) === 0, 5000, 'empty selection');
}

module.exports = {
  alertsText,
  canvasBox,
  clearSelection,
  clickCanvas,
  clickTool,
  drawTool,
  outlinerLabels,
  readStatus,
  selectOutliner,
  toolEnabled,
  waitForStatus,
};
