'use strict';

/*
 * Page helpers of `scripts/web-ui-command-case.cjs`: everything that reads or
 * drives the live session through the page, kept in its own module so every code
 * file stays under the 500-line bound.
 */

const { FIELD_ID } = require('./config.cjs');

/** The live session's own `shell_status()` snapshot, parsed (or `null`). */
function readShellStatus(page) {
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

/** The camera scale the live session reports, or `null` when it reports none. */
async function readCameraScale(page) {
  const status = await readShellStatus(page);
  const scale = status?.camera?.scale;
  return typeof scale === 'number' && Number.isFinite(scale) ? scale : null;
}

/**
 * Wait until the session's camera scale is `target` ± `tolerance`.
 *
 * `target === null` accepts the first finite scale (used to read the settled
 * value). The predicate runs inside the page against the session's own
 * `shell_status()`; nothing in it is evaluated from a string, because the page CSP
 * has no `'unsafe-eval'`.
 */
async function waitForScale(page, target, tolerance, timeout) {
  const selectors = { target, tolerance };
  try {
    await page.waitForFunction(args => {
      const module = window.__YACR_CANVAS_MODULE__;
      if (!module || typeof module.shell_status !== 'function') return false;
      let status;
      try {
        status = JSON.parse(module.shell_status());
      } catch (error) {
        return false;
      }
      const scale = status?.camera?.scale;
      if (typeof scale !== 'number' || !Number.isFinite(scale)) return false;
      return args.target === null || Math.abs(scale - args.target) <= args.tolerance;
    }, selectors, { timeout });
  } catch (error) {
    return null;
  }
  return readCameraScale(page);
}

/** Type `text` into the command line and press Enter; returns the echoed draft. */
async function typeCommand(page, options, text) {
  const field = page.locator(`#${FIELD_ID}`);
  await field.waitFor({ state: 'visible', timeout: options.timeout });
  // A submit is in flight while the field is disabled, and the shell drops an
  // Enter that arrives then (its in-flight guard), so wait for the previous one.
  await page.waitForFunction(id => {
    const input = document.getElementById(id);
    return !!input && !input.disabled;
  }, FIELD_ID, { timeout: options.timeout });
  // Type the selector key by key instead of one programmatic `fill`: the
  // suggestion highlight is derived from the per-change draft, and a single
  // fill event after a previous command has left it on a stale row (typing LINE
  // could highlight CENTERLINE). Real typing updates it; the wait below pins
  // that the exact row is the highlighted one before Enter.
  // Focus the field like a user would, then give the focus/in-flight transition a
  // beat so the completion effect observes the new draft instead of the previous
  // list's highlight.
  await field.click();
  await page.waitForTimeout(300);
  await field.fill('');
  await page.waitForFunction(id => {
    const input = document.getElementById(id);
    return !!input && !input.disabled && input.value === '';
  }, FIELD_ID, { timeout: options.timeout });
  // Let the previous submit's focus/disable transition finish; a character typed
  // into that window can leave the derived highlight on the old row even though
  // the final value is correct.
  await page.waitForTimeout(100);
  await field.pressSequentially(text, { delay: 20 });
  const echo = await field.inputValue();
  // `fill` updates the shared draft, but the suggestion highlight is derived in
  // a React effect. Enter pressed in that window used to submit the stale first
  // suggestion (e.g. typing LINE could run CENTERLINE). Wait until the draft is
  // reflected and either the exact command row is the highlighted one or the
  // list is closed; then the submit is the typed selector, not a race winner.
  try {
    await page.waitForFunction(args => {
      const input = document.getElementById(args.id);
      if (!input || input.value !== args.text) return false;
      const selected = document.querySelector('.completion[aria-selected="true"] .completion__id');
      if (!selected) return true;
      return (selected.textContent ?? '').trim().toUpperCase() === args.text.trim().toUpperCase();
    }, { id: FIELD_ID, text }, { timeout: options.timeout });
  } catch (error) {
    const state = await page.evaluate(id => {
      const input = document.getElementById(id);
      return {
        disabled: input?.disabled ?? null,
        value: input?.value ?? null,
        active: document.activeElement?.id || document.activeElement?.tagName || null,
        expanded: input?.getAttribute('aria-expanded') ?? null,
        rows: [...document.querySelectorAll('.completion')].slice(0, 6).map(node => ({
          id: node.querySelector('.completion__id')?.textContent ?? null,
          selected: node.getAttribute('aria-selected'),
        })),
      };
    }, FIELD_ID);
    throw new Error(`completion wait failed for ${text}: ${JSON.stringify(state)}`);
  }
  await field.press('Enter');
  return echo;
}

/** `|a - b| / max(|a|, |b|, 1)` — a relative difference that tolerates tiny doubles. */
function relativeDifference(a, b) {
  return Math.abs(a - b) / Math.max(Math.abs(a), Math.abs(b), 1);
}

/** The CAD partition's box in viewport CSS px (the click target). */
async function partitionBox(page) {
  return page.evaluate(() => {
    const node = document.querySelector('.native-input');
    if (!node) return null;
    const rect = node.getBoundingClientRect();
    return { x: rect.x, y: rect.y, width: rect.width, height: rect.height };
  });
}

/** Click one fraction of the partition (Playwright's real mouse, not a synthetic event). */
async function clickPartition(page, box, { fx, fy }) {
  await page.mouse.click(box.x + box.width * fx, box.y + box.height * fy);
}

/** The live session's captured-point count for the running tool (`null` if none). */
async function readToolPoints(page) {
  const status = await readShellStatus(page);
  const tool = status?.tool;
  if (!tool || typeof tool !== 'object') return null;
  return typeof tool.points === 'number' ? tool.points : null;
}

/** Wait until the session reports a running tool with at least `points` picks. */
async function waitForToolPoints(page, points, timeout) {
  try {
    await page.waitForFunction(minimum => {
      const module = window.__YACR_CANVAS_MODULE__;
      if (!module || typeof module.shell_status !== 'function') return false;
      let status;
      try {
        status = JSON.parse(module.shell_status());
      } catch (error) {
        return false;
      }
      const tool = status?.tool;
      return !!tool && typeof tool.points === 'number' && tool.points >= minimum;
    }, points, { timeout });
    return true;
  } catch (error) {
    return false;
  }
}

/** Wait until the chrome's own status shows an active tool (`.statusbar__tool`). */
async function waitForChromeTool(page, timeout) {
  try {
    await page.locator('.statusbar__tool').first().waitFor({ state: 'visible', timeout });
    return true;
  } catch (error) {
    return false;
  }
}

/** Wait until the session reports no active tool. */
async function waitForNoTool(page, timeout) {
  try {
    await page.waitForFunction(() => {
      const module = window.__YACR_CANVAS_MODULE__;
      if (!module || typeof module.shell_status !== 'function') return false;
      try {
        return JSON.parse(module.shell_status()).tool == null;
      } catch (error) {
        return false;
      }
    }, undefined, { timeout });
    return true;
  } catch (error) {
    return false;
  }
}

/** Wait until the session reports more entities than `before`. */
async function waitForEntityCount(page, before, timeout) {
  try {
    await page.waitForFunction(minimum => {
      const module = window.__YACR_CANVAS_MODULE__;
      if (!module || typeof module.shell_status !== 'function') return false;
      try {
        const count = JSON.parse(module.shell_status()).entityCount;
        return typeof count === 'number' && count > minimum;
      } catch (error) {
        return false;
      }
    }, before, { timeout });
    return true;
  } catch (error) {
    return false;
  }
}

/**
 * Wait until the session reports more completed opens than `before`.
 *
 * This — not the label — is what says the document was **replaced**: the case opens
 * the same fixture the session started with, so the label is unchanged by design and
 * only the import counter moves.
 */
async function waitForImportCount(page, before, timeout) {
  try {
    await page.waitForFunction(minimum => {
      const module = window.__YACR_CANVAS_MODULE__;
      if (!module || typeof module.shell_status !== 'function') return false;
      try {
        const count = JSON.parse(module.shell_status()).importCount;
        return typeof count === 'number' && count > minimum;
      } catch (error) {
        return false;
      }
    }, before, { timeout });
    return true;
  } catch (error) {
    return false;
  }
}

/** Wait until `documentLabel` is `label`. */
async function waitForLabel(page, label, timeout) {
  try {
    await page.waitForFunction(expected => {
      const module = window.__YACR_CANVAS_MODULE__;
      if (!module || typeof module.shell_status !== 'function') return false;
      try {
        return JSON.parse(module.shell_status()).documentLabel === expected;
      } catch (error) {
        return false;
      }
    }, label, { timeout });
    return true;
  } catch (error) {
    return false;
  }
}

/** One value of the session's own `cad_settings` answer (through its `invoke`). */
function readSetting(page, key) {
  return page.evaluate(async name => {
    const module = window.__YACR_CANVAS_MODULE__;
    if (!module || typeof module.invoke !== 'function') return null;
    try {
      const answer = JSON.parse(await module.invoke('cad_settings', '{}'));
      const value = answer?.ok === true ? answer.value?.[name] : null;
      return value === undefined ? null : value;
    } catch (error) {
      return null;
    }
  }, key);
}

/** Wait until the session's own `cad_settings[key]` differs from `previous`. */
async function waitForSettingChange(page, key, previous, timeout) {
  try {
    await page.waitForFunction(async args => {
      const module = window.__YACR_CANVAS_MODULE__;
      if (!module || typeof module.invoke !== 'function') return false;
      try {
        const answer = JSON.parse(await module.invoke('cad_settings', '{}'));
        const value = answer?.ok === true ? answer.value?.[args.key] : null;
        return value !== args.previous;
      } catch (error) {
        return false;
      }
    }, { key, previous }, { timeout });
    return true;
  } catch (error) {
    return false;
  }
}

/** The raw PNG of the composited CAD canvas (the bytes a user would see). */
async function grabCanvas(page) {
  return page.screenshot({ clip: await page.evaluate(() => {
    const canvas = document.getElementById('cad-canvas');
    const box = canvas.getBoundingClientRect();
    return {
      x: Math.round(box.x + window.scrollX),
      y: Math.round(box.y + window.scrollY),
      width: Math.round(box.width),
      height: Math.round(box.height),
    };
  }) });
}

/**
 * Walk the chrome's ribbon to `itemId` and click it.
 *
 * The ribbon is the real affordance (no test-only hook): the tab is a `role="tab"`
 * labelled from the catalog, the item is a `role="button"` labelled the same way.
 * `locale` is pinned to `en-US` by the case's browser context, so the names are the
 * English catalog's own.
 */
async function clickRibbonItem(page, options, tabName, itemName, panelName) {
  const tab = page.getByRole('tab', { name: tabName, exact: true });
  await tab.waitFor({ state: 'visible', timeout: options.timeout });
  await tab.click();
  // The status bar repeats a few of these labels (its own Options/About buttons), so
  // the ribbon panel is named: one affordance, one click.
  const scope = panelName === undefined
    ? page
    : page.getByRole('region', { name: panelName });
  const item = scope.getByRole('button', { name: itemName, exact: true });
  await item.waitFor({ state: 'visible', timeout: options.timeout });
  await item.click();
}

module.exports = {
  dismissFormatNotice,
  readShellStatus,
  readCameraScale,
  waitForScale,
  typeCommand,
  relativeDifference,
  partitionBox,
  clickPartition,
  readToolPoints,
  waitForToolPoints,
  waitForChromeTool,
  waitForNoTool,
  waitForEntityCount,
  waitForImportCount,
  waitForLabel,
  readSetting,
  waitForSettingChange,
  grabCanvas,
  clickRibbonItem,
};


/**
 * Dismiss the format-provenance notice that a DWG open paints over the canvas.
 *
 * The notice is a real surface with a "Got it" button and it intentionally
 * overlays the lower-right of the drawing. Leaving it up makes a later canvas
 * pick at that corner hit the card instead of `.native-input`, which is a test
 * setup problem, not a CAD failure. Returns whether a visible card was dismissed.
 */
async function dismissFormatNotice(page, timeout) {
  const button = page.getByRole('button', { name: 'Got it', exact: true });
  let count = 0;
  try {
    count = await button.count();
  } catch (error) {
    return false;
  }
  if (count === 0) return false;
  try {
    await button.first().waitFor({ state: 'visible', timeout: Math.min(timeout, 5000) });
    await button.first().click();
    await page.locator('.format-notice').waitFor({ state: 'detached', timeout: 5000 });
    return true;
  } catch (error) {
    return false;
  }
}
