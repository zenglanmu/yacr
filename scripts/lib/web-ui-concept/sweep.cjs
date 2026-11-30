'use strict';

/*
 * The bounded toolbar sweep of the concept-domain case: one real click per
 * `.concept-tool` cell, then classify what the **session** did.
 *
 * File commands (`New`, `Open drawing`, `Save`, `Plot`) are skipped because a
 * blind sweep would replace the document or open a native picker. Everything
 * else is clicked in place. A classification is deliberately conservative: a
 * refusal must carry a *new* alert or a *new* command-log error, so a stale
 * status line from the previous cell is never attributed to this one.
 */

const { alertsText, readStatus, waitForStatus } = require('./driver.cjs');

const SKIP_SIDE_EFFECT = new Set(['New', 'Open drawing', 'Save', 'Plot']);

async function runToolbarSweep(page) {
  const rows = [];
  const cells = page.locator('.concept-tool');
  const total = await cells.count();
  for (let index = 0; index < total; index += 1) {
    const cell = cells.nth(index);
    const label = (await cell.getAttribute('aria-label')) ?? `#${index}`;
    const title = (await cell.getAttribute('title')) ?? '';
    if ((await cell.getAttribute('aria-disabled')) === 'true') {
      rows.push({ label, outcome: 'disabled', title });
      continue;
    }
    if (SKIP_SIDE_EFFECT.has(label)) {
      rows.push({ label, outcome: 'skipped-side-effect', title });
      continue;
    }
    const before = await readStatus(page);
    const beforeAlerts = await alertsText(page);
    const beforeLog = before?.commandLog?.length ?? 0;
    try {
      await cell.click({ timeout: 5000 });
      await page.waitForTimeout(200);
      const after = await readStatus(page);
      const afterAlerts = await alertsText(page);
      const newAlert = afterAlerts.find(text => !beforeAlerts.includes(text)) ?? null;
      const newEntries = (after?.commandLog ?? []).slice(beforeLog);
      const logError = newEntries.find(entry =>
        String(entry.kind).toLowerCase() === 'error')?.code ?? null;
      const errorChanged = Boolean(after?.error) && after.error !== before?.error;
      const logGrew = newEntries.length > 0;
      const countChanged = (after?.entityCount ?? null) !== (before?.entityCount ?? null);
      let outcome = 'no-observable-change';
      if (after?.tool != null) outcome = 'tool-started';
      else if (newAlert || logError || errorChanged) outcome = 'refusal';
      else if (logGrew || countChanged) outcome = 'answered';
      rows.push({
        label,
        outcome,
        tool: after?.tool?.kind ?? null,
        error: after?.error ?? null,
        logError,
        alert: newAlert,
        entities: [before?.entityCount ?? null, after?.entityCount ?? null],
      });
      if (after?.tool != null) {
        await page.keyboard.press('Escape');
        await waitForStatus(page, status => status.tool == null, 20000, 'sweep cancel');
      }
      // A cell may open a palette or the quick-access toolbar; Escape closes it
      // before the next cell is clicked.
      await page.keyboard.press('Escape');
      await page.waitForTimeout(50);
    } catch (error) {
      rows.push({ label, outcome: 'click-failed', error: String(error) });
    }
  }
  const outcomes = rows.reduce((acc, row) => {
    acc[row.outcome] = (acc[row.outcome] ?? 0) + 1;
    return acc;
  }, {});
  return { rows, outcomes, total };
}

module.exports = { runToolbarSweep };
