// Shared BIM ribbon fit arithmetic: read the real BIM stylesheet metrics and
// the model's item groups, then compute each panel's width in the flex row.
//
// Two contracts share this model so they can never drift apart:
//   * `bim-ribbon-modify-fit.test.ts` — the Architecture tab's ten-tool Modify
//     panel and its two-column Model panel;
//   * `bim-ribbon-manage-fit.test.ts` — the Manage tab's Project Settings panel
//     with its nine rows (units/phasing/templates/filters/parameters/options/
//     datum/sheets/title block).
//
// The grouping mirrors the shared renderer (`itemGroups` in
// `item-unavailable.tsx`): each large item is its own group, while consecutive
// small items share one column-major grid. Widths come from the CSS declarations
// the BIM scope sets on the shared renderer's boxes; nothing here is a second
// copy of the stylesheet.
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

export const BIM_RIBBON_CSS = 'domains/bim/ribbon.css';
export const BIM_SCOPE = ':root[data-domain="bim"]';
export const BIM_PANELS = `${BIM_SCOPE} .domain-ribbon .ribbon__panels`;
export const BIM_PANEL = `${BIM_SCOPE} .domain-ribbon .ribbon-panel`;
export const BIM_BODY = `${BIM_SCOPE} .domain-ribbon .ribbon-panel__body`;
export const BIM_TITLE = `${BIM_SCOPE} .domain-ribbon .ribbon-panel__title`;
export const BIM_LARGE_GROUP = `${BIM_SCOPE} .domain-ribbon .ribbon-panel__group.is-large`;
export const BIM_LARGE_BUTTON = `${BIM_LARGE_GROUP} .ribbon-button`;
export const BIM_LARGE_ICON = `${BIM_LARGE_BUTTON} .icon`;
export const BIM_LARGE_LABEL = `${BIM_LARGE_BUTTON}__label`;
export const BIM_SMALL_GROUP = `${BIM_SCOPE} .domain-ribbon .ribbon-panel__group.is-small`;
export const BIM_SMALL_BUTTON = `${BIM_SMALL_GROUP} .ribbon-button`;
export const BIM_SMALL_ICON = `${BIM_SMALL_BUTTON} .icon`;
export const BIM_SMALL_LABEL = `${BIM_SMALL_BUTTON}__label`;

export function stripComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

export function splitSelectors(selectorList) {
  const out = [];
  let depth = 0;
  let quote = null;
  let start = 0;
  for (let index = 0; index < selectorList.length; index += 1) {
    const char = selectorList[index];
    if (quote !== null) {
      if (char === '\\') index += 1;
      else if (char === quote) quote = null;
      continue;
    }
    if (char === '"' || char === "'") quote = char;
    else if (char === '(' || char === '[') depth += 1;
    else if (char === ')' || char === ']') depth -= 1;
    else if (char === ',' && depth === 0) {
      out.push(selectorList.slice(start, index).replace(/\s+/g, ' ').trim());
      start = index + 1;
    }
  }
  out.push(selectorList.slice(start).replace(/\s+/g, ' ').trim());
  return out.filter(selector => selector !== '');
}

export function rules(css) {
  const text = stripComments(css);
  const out = [];
  for (const chunk of text.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    for (const selector of splitSelectors(chunk.slice(0, open))) {
      out.push({ selector, body: chunk.slice(open + 1) });
    }
  }
  return out;
}

export function bodyOf(css, selector) {
  const found = rules(css).find(entry => entry.selector === selector);
  assert.ok(found, `missing BIM rule: ${selector}`);
  return found.body;
}

export function declarations(body) {
  const map = new Map();
  for (const part of body.split(';')) {
    const colon = part.indexOf(':');
    if (colon === -1) continue;
    map.set(part.slice(0, colon).trim(), part.slice(colon + 1).trim());
  }
  return map;
}

export function px(value) {
  // CSS shorthands write a zero length as bare `0` (`padding: 2px 4px 0`,
  // `padding: 0 5px`), so accept unitless zero alongside `Npx`; any other
  // unitless number is still rejected rather than silently read as px.
  const match = /^(-?\d+(?:\.\d+)?)(px)?(?:\s|$)/.exec(String(value ?? '').trim());
  assert.ok(match, `expected a px value, got: ${value}`);
  assert.ok(match[2] === 'px' || Number(match[1]) === 0, `expected a px value, got: ${value}`);
  return Number(match[1]);
}

/** CSS box shorthand -> `{top, right, bottom, left}` in px. */
export function box(value) {
  const parts = String(value).trim().split(/\s+/).map(px);
  if (parts.length === 1) return { top: parts[0], right: parts[0], bottom: parts[0], left: parts[0] };
  if (parts.length === 2) return { top: parts[0], right: parts[1], bottom: parts[0], left: parts[1] };
  if (parts.length === 3) return { top: parts[0], right: parts[1], bottom: parts[2], left: parts[1] };
  assert.equal(parts.length, 4, `unexpected box shorthand: ${value}`);
  return { top: parts[0], right: parts[1], bottom: parts[2], left: parts[3] };
}

/** CSS `gap` shorthand -> `{row, column}` in px. */
export function gap(value) {
  const parts = String(value).trim().split(/\s+/).map(px);
  if (parts.length === 1) return { row: parts[0], column: parts[0] };
  return { row: parts[0], column: parts[1] };
}

export function metric(body, property) {
  const value = declarations(body).get(property);
  assert.ok(value !== undefined, `missing declaration: ${property}`);
  return value;
}

export function labelOf(item, catalog) {
  return item.label ?? catalog[item.labelKey] ?? item.labelKey;
}

/**
 * Approximate width of one label at the ribbon font size: every CJK glyph is
 * one em wide (Chinese is the 1920 reference locale and every label in the
 * Architecture tab is Chinese); ASCII glyphs are billed at 0.55em, which is
 * an upper bound for the Latin labels of the other locales.
 */
export function labelWidth(label, fontSize) {
  let width = 0;
  for (const char of label) width += char.codePointAt(0) < 0x80 ? fontSize * 0.55 : fontSize;
  return width;
}

/**
 * The grouping the shared renderer builds (`itemGroups` in
 * `item-unavailable.tsx`): each large item is its own group, while consecutive
 * small items share one column-major grid.
 */
export function itemGroups(items) {
  const groups = [];
  for (const item of items) {
    if (item.large) groups.push([item]);
    else if (groups.length && !groups.at(-1).some(entry => entry.large)) groups.at(-1).push(item);
    else groups.push([item]);
  }
  return groups;
}

/** Read every CSS metric the BIM ribbon fit arithmetic depends on. */
export async function bimRibbonMetrics() {
  const css = await readModule(BIM_RIBBON_CSS);
  const vars = declarations(bodyOf(css, BIM_SCOPE));
  const panelsPad = box(metric(bodyOf(css, BIM_PANELS), 'padding'));
  const panelPad = box(metric(bodyOf(css, BIM_PANEL), 'padding'));
  const borderRight = px(metric(bodyOf(css, BIM_PANEL), 'border-right'));
  const bodyGap = gap(metric(bodyOf(css, BIM_BODY), 'gap')).column;
  const titleMinHeight = px(metric(bodyOf(css, BIM_TITLE), 'min-height'));
  const largePad = box(metric(bodyOf(css, BIM_LARGE_BUTTON), 'padding'));
  const largeGap = gap(metric(bodyOf(css, BIM_LARGE_BUTTON), 'gap')).row;
  const largeMin = px(metric(bodyOf(css, BIM_LARGE_BUTTON), 'min-width'));
  const largeMax = px(metric(bodyOf(css, BIM_LARGE_BUTTON), 'max-width'));
  const largeIcon = px(metric(bodyOf(css, BIM_LARGE_ICON), 'width'));
  const largeFont = px(metric(bodyOf(css, BIM_LARGE_LABEL), 'font-size'));
  const largeLine = Number(metric(bodyOf(css, BIM_LARGE_LABEL), 'line-height'));
  const smallRows = Number(/repeat\((\d+),/.exec(metric(bodyOf(css, BIM_SMALL_GROUP), 'grid-template-rows'))?.[1]);
  const smallRowHeight = px(/repeat\(\d+,\s*([^)]+)\)/.exec(metric(bodyOf(css, BIM_SMALL_GROUP), 'grid-template-rows'))?.[1]);
  const smallColumn = px(metric(bodyOf(css, BIM_SMALL_GROUP), 'grid-auto-columns'));
  const smallGap = gap(metric(bodyOf(css, BIM_SMALL_GROUP), 'gap'));
  const smallPad = box(metric(bodyOf(css, BIM_SMALL_BUTTON), 'padding'));
  const smallButtonGap = gap(metric(bodyOf(css, BIM_SMALL_BUTTON), 'gap')).column;
  const smallButtonMin = px(metric(bodyOf(css, BIM_SMALL_BUTTON), 'min-width'));
  const smallButtonMax = px(metric(bodyOf(css, BIM_SMALL_BUTTON), 'max-width'));
  const smallIcon = px(metric(bodyOf(css, BIM_SMALL_ICON), 'width'));
  const smallFont = px(metric(bodyOf(css, BIM_SMALL_LABEL), 'font-size'));
  const ribbonH = px(vars.get('--ribbon-h'));
  return {
    css,
    ribbonH,
    panelsPad,
    panelPad,
    borderRight,
    bodyGap,
    titleMinHeight,
    largePad,
    largeGap,
    largeMin,
    largeMax,
    largeIcon,
    largeFont,
    largeLine,
    smallRows,
    smallRowHeight,
    smallColumn,
    smallGap,
    smallPad,
    smallButtonGap,
    smallButtonMin,
    smallButtonMax,
    smallIcon,
    smallFont,
  };
}

/** Selector of a tab's large-tile override (the base rule stays untouched). */
export function bimTabLargeButtonSelector(tabId) {
  return `${BIM_SCOPE} .domain-ribbon .ribbon__panels[data-tab="${tabId}"] .ribbon-panel__group.is-large .ribbon-button`;
}

/**
 * The shared BIM metrics plus any tab-scoped override declared in the BIM
 * stylesheet. The Architecture tab lowers only its large-tile minimum so its
 * seven panels keep headroom at 1920px; callers that measure the base metrics
 * (`bimRibbonMetrics`) and the Modify/Manage contracts still see 60px.
 */
export async function bimTabRibbonMetrics(tabId) {
  const m = await bimRibbonMetrics();
  const override = rules(m.css).find(entry => entry.selector === bimTabLargeButtonSelector(tabId));
  if (override) {
    const decls = declarations(override.body);
    if (decls.has('min-width')) m.largeMin = px(decls.get('min-width'));
    if (decls.has('max-width')) m.largeMax = px(decls.get('max-width'));
  }
  return m;
}

/** Width of one panel in the flex row, from the model items and CSS metrics. */
export function panelWidth(panel, catalog, m, last) {
  const groups = itemGroups(panel.items);
  let width = 0;
  for (const group of groups) {
    if (group[0].large) {
      // One large item per group: its width is the clamped max-content width.
      const label = labelOf(group[0], catalog);
      const content = Math.max(m.largeIcon, labelWidth(label, m.largeFont)) + m.largePad.left + m.largePad.right + 2;
      width += Math.min(m.largeMax, Math.max(m.largeMin, content));
    } else {
      const rows = panel.rows === 2 ? 2 : m.smallRows;
      const columns = Math.ceil(group.length / rows);
      width += columns * m.smallColumn + (columns - 1) * m.smallGap.column;
    }
  }
  width += Math.max(0, groups.length - 1) * m.bodyGap;
  width += m.panelPad.left + m.panelPad.right;
  if (!last) width += m.borderRight;
  return width;
}

/**
 * Width of a row of offered panels: each panel's computed width plus the
 * strip's own left/right padding.
 */
export function panelsWidth(panels, catalog, m) {
  assert.ok(panels.length > 0, 'a tab always offers at least one panel');
  const widths = panels.map((panel, index) => panelWidth(panel, catalog, m, index === panels.length - 1));
  const total = m.panelsPad.left + m.panelsPad.right + widths.reduce((sum, width) => sum + width, 0);
  return { widths, total };
}
