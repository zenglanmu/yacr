'use strict';

/*
 * Click targeting for the command-conformance workflow.
 *
 * `fractions` is the legacy guessed-grid fallback. The row-derived pick reads an
 * entity's own production selection rows (`position`, optional `height`) before
 * the measured command and converts that world point to a click-time CSS pixel,
 * so the measurement targets the real object instead of a stale canvas fraction.
 */

const {
  parseNumber,
  parsePointLabel,
  selectAllRows,
  sleep,
  worldToScreen,
} = require('./session.cjs');

const DEFAULT_CLICK_FRACTIONS = Object.freeze([
  Object.freeze([0.32, 0.34]),
  Object.freeze([0.58, 0.46]),
  Object.freeze([0.44, 0.62]),
  Object.freeze([0.70, 0.58]),
]);

function fractions(list) {
  if (!Array.isArray(list)) return [];
  return list.map((entry, index) => {
    if (Array.isArray(entry) && entry.length === 2 && entry.every(Number.isFinite)) return entry;
    return DEFAULT_CLICK_FRACTIONS[index] ?? DEFAULT_CLICK_FRACTIONS[DEFAULT_CLICK_FRACTIONS.length - 1];
  });
}

/**
 * Prepare a row-derived pick from the entity's production selection rows.
 *
 * Returns `{ clickWorld, observed }`; `observed` is the caller's object with the
 * `entityPick` field added. A missing/unparseable row returns
 * `{ error: { expected }, observed }` where `observed` already carries the
 * caller's fields plus the stable refusal detail. Mutating and returning the
 * same `observed` keeps the workflow's reported shape unchanged.
 */
async function prepareEntityPick(page, ctx, check, observed) {
  const rowKey = check.clickEntityRow ?? null;
  if (rowKey === null) return { clickWorld: null, observed };
  const heightRowKey = check.clickEntityHeightRow ?? null;
  // SELECTALL is a production command; the rows are the property rows the
  // selection panel shows. The selection is left in place: TEXTEDIT's capture
  // starts regardless and the pick is a fresh pointer click on that entity.
  const selection = await selectAllRows(page, ctx.timeout);
  const rows = selection?.rows ?? [];
  const valueOf = key => (rows.find(row => row.key === key) ?? null)?.value ?? null;
  const position = parsePointLabel(valueOf(rowKey));
  if (position === null) {
    return {
      error: { expected: { clickEntityRow: rowKey } },
      observed: {
        ...observed,
        error: `no parseable '${rowKey}' row in the production selection`,
        selectionRows: rows,
      },
    };
  }
  let worldY = position[1];
  let height = null;
  if (heightRowKey !== null) {
    height = parseNumber(valueOf(heightRowKey));
    if (height === null) {
      return {
        error: { expected: { clickEntityHeightRow: heightRowKey } },
        observed: {
          ...observed,
          error: `no parseable '${heightRowKey}' row in the production selection`,
          selectionRows: rows,
        },
      };
    }
    // `position` is the text anchor (baseline); half the box height lands the
    // pick inside the glyphs rather than on the baseline.
    worldY = position[1] + height / 2;
  }
  const clickWorld = { x: position[0], y: worldY };
  observed.entityPick = { key: rowKey, heightRow: heightRowKey, position, height, world: clickWorld };
  return { clickWorld, observed };
}

/**
 * Convert the prepared world point with the *click-time* canvas rect/camera
 * (`worldToScreen` re-reads both and syncs the surface) and click it through the
 * real pointer. Records the screen point on `observed.clickScreen`.
 */
async function clickEntityPick(page, world, observed) {
  const screen = await worldToScreen(page, world);
  observed.clickScreen = screen;
  await page.mouse.click(screen.x, screen.y);
  await sleep(220);
  return { screen };
}

module.exports = { DEFAULT_CLICK_FRACTIONS, fractions, prepareEntityPick, clickEntityPick };
