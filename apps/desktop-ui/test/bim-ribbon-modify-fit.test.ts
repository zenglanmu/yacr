// BIM ribbon width/height contract for the 1920px reference window.
//
// The Architecture tab's permanent Modify panel holds ten small tools
// (Move/Copy/Rotate/Mirror/Rectangular array/Align/Trim/Offset/Delete/Match
// properties). With the old 108px small column plus the two-column Model panel
// added in round 13 the tab measured ~1986px, so the end cue (`>`) clipped the
// last tools at 1920px. The contract below computes the real layout from the
// BIM stylesheet metrics and the model's item groups, then runs the shared
// overflow predicate on the result: 1920 must show all ten tools with no cue,
// while a narrow window still gets the end/start cues (overflow is not
// disabled). It also proves the 32px large glyph and its two-line label fit
// the unchanged 97px band.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { offeredPanels } from '../src/ribbon/ribbon-model.ts';
import { ribbonBandOverflow } from '../src/ribbon/ribbon-overflow.ts';

const CSS = 'domains/bim/ribbon.css';
const BIM = ':root[data-domain="bim"]';
const PANELS = `${BIM} .domain-ribbon .ribbon__panels`;
const PANEL = `${BIM} .domain-ribbon .ribbon-panel`;
const BODY = `${BIM} .domain-ribbon .ribbon-panel__body`;
const TITLE = `${BIM} .domain-ribbon .ribbon-panel__title`;
const LARGE_GROUP = `${BIM} .domain-ribbon .ribbon-panel__group.is-large`;
const LARGE_BUTTON = `${LARGE_GROUP} .ribbon-button`;
const LARGE_ICON = `${LARGE_BUTTON} .icon`;
const LARGE_LABEL = `${LARGE_BUTTON}__label`;
const SMALL_GROUP = `${BIM} .domain-ribbon .ribbon-panel__group.is-small`;
const SMALL_BUTTON = `${SMALL_GROUP} .ribbon-button`;
const SMALL_ICON = `${SMALL_BUTTON} .icon`;
const SMALL_LABEL = `${SMALL_BUTTON}__label`;

function stripComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

function splitSelectors(selectorList) {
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

function rules(css) {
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

function bodyOf(css, selector) {
  const found = rules(css).find(entry => entry.selector === selector);
  assert.ok(found, `missing BIM rule: ${selector}`);
  return found.body;
}

function declarations(body) {
  const map = new Map();
  for (const part of body.split(';')) {
    const colon = part.indexOf(':');
    if (colon === -1) continue;
    map.set(part.slice(0, colon).trim(), part.slice(colon + 1).trim());
  }
  return map;
}

function px(value) {
  // CSS shorthands write a zero length as bare `0` (`padding: 2px 4px 0`,
  // `padding: 0 5px`), so accept unitless zero alongside `Npx`; any other
  // unitless number is still rejected rather than silently read as px.
  const match = /^(-?\d+(?:\.\d+)?)(px)?(?:\s|$)/.exec(String(value ?? '').trim());
  assert.ok(match, `expected a px value, got: ${value}`);
  assert.ok(match[2] === 'px' || Number(match[1]) === 0, `expected a px value, got: ${value}`);
  return Number(match[1]);
}

/** CSS box shorthand -> `{top, right, bottom, left}` in px. */
function box(value) {
  const parts = String(value).trim().split(/\s+/).map(px);
  if (parts.length === 1) return { top: parts[0], right: parts[0], bottom: parts[0], left: parts[0] };
  if (parts.length === 2) return { top: parts[0], right: parts[1], bottom: parts[0], left: parts[1] };
  if (parts.length === 3) return { top: parts[0], right: parts[1], bottom: parts[2], left: parts[1] };
  assert.equal(parts.length, 4, `unexpected box shorthand: ${value}`);
  return { top: parts[0], right: parts[1], bottom: parts[2], left: parts[3] };
}

/** CSS `gap` shorthand -> `{row, column}` in px. */
function gap(value) {
  const parts = String(value).trim().split(/\s+/).map(px);
  if (parts.length === 1) return { row: parts[0], column: parts[0] };
  return { row: parts[0], column: parts[1] };
}

function metric(body, property) {
  const value = declarations(body).get(property);
  assert.ok(value !== undefined, `missing declaration: ${property}`);
  return value;
}

function labelOf(item, catalog) {
  return item.label ?? catalog[item.labelKey] ?? item.labelKey;
}

/**
 * Approximate width of one label at the ribbon font size: every CJK glyph is
 * one em wide (Chinese is the 1920 reference locale and every label in the
 * Architecture tab is Chinese); ASCII glyphs are billed at 0.55em, which is
 * an upper bound for the Latin labels of the other locales.
 */
function labelWidth(label, fontSize) {
  let width = 0;
  for (const char of label) width += char.codePointAt(0) < 0x80 ? fontSize * 0.55 : fontSize;
  return width;
}

/**
 * The grouping the shared renderer builds (`itemGroups` in
 * `item-unavailable.tsx`): each large item is its own group, while consecutive
 * small items share one column-major grid.
 */
function itemGroups(items) {
  const groups = [];
  for (const item of items) {
    if (item.large) groups.push([item]);
    else if (groups.length && !groups.at(-1).some(entry => entry.large)) groups.at(-1).push(item);
    else groups.push([item]);
  }
  return groups;
}

async function metrics() {
  const css = await readModule(CSS);
  const vars = declarations(bodyOf(css, BIM));
  const panelsPad = box(metric(bodyOf(css, PANELS), 'padding'));
  const panelPad = box(metric(bodyOf(css, PANEL), 'padding'));
  const borderRight = px(metric(bodyOf(css, PANEL), 'border-right'));
  const bodyGap = gap(metric(bodyOf(css, BODY), 'gap')).column;
  const titleMinHeight = px(metric(bodyOf(css, TITLE), 'min-height'));
  const largePad = box(metric(bodyOf(css, LARGE_BUTTON), 'padding'));
  const largeGap = gap(metric(bodyOf(css, LARGE_BUTTON), 'gap')).row;
  const largeMin = px(metric(bodyOf(css, LARGE_BUTTON), 'min-width'));
  const largeMax = px(metric(bodyOf(css, LARGE_BUTTON), 'max-width'));
  const largeIcon = px(metric(bodyOf(css, LARGE_ICON), 'width'));
  const largeFont = px(metric(bodyOf(css, LARGE_LABEL), 'font-size'));
  const largeLine = Number(metric(bodyOf(css, LARGE_LABEL), 'line-height'));
  const smallRows = Number(/repeat\((\d+),/.exec(metric(bodyOf(css, SMALL_GROUP), 'grid-template-rows'))?.[1]);
  const smallColumn = px(metric(bodyOf(css, SMALL_GROUP), 'grid-auto-columns'));
  const smallGap = gap(metric(bodyOf(css, SMALL_GROUP), 'gap'));
  const smallPad = box(metric(bodyOf(css, SMALL_BUTTON), 'padding'));
  const smallButtonGap = gap(metric(bodyOf(css, SMALL_BUTTON), 'gap')).column;
  const smallButtonMin = px(metric(bodyOf(css, SMALL_BUTTON), 'min-width'));
  const smallButtonMax = px(metric(bodyOf(css, SMALL_BUTTON), 'max-width'));
  const smallIcon = px(metric(bodyOf(css, SMALL_ICON), 'width'));
  const smallFont = px(metric(bodyOf(css, SMALL_LABEL), 'font-size'));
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

/** Width of one panel in the flex row, from the model items and CSS metrics. */
function panelWidth(panel, catalog, m, last) {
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

function architectureTab() {
  const tab = BIM_RIBBON_TABS.find(entry => entry.id === 'bim.architecture');
  assert.ok(tab, 'the Architecture tab is registered');
  return tab;
}

function modifyPanelOf(tab) {
  const panel = tab.panels.find(entry => entry.id === 'bim.modify');
  assert.ok(panel, 'the Architecture tab carries the permanent Modify panel');
  return panel;
}

test('the BIM compact metrics stay scoped and match the 1920 fit arithmetic', async () => {
  const m = await metrics();
  assert.equal(m.ribbonH, 97);
  assert.equal(m.panelsPad.left, 4);
  assert.equal(m.panelsPad.right, 4);
  assert.equal(m.panelPad.left, 8);
  assert.equal(m.panelPad.right, 8);
  assert.equal(m.panelPad.left, m.panelPad.right);
  assert.equal(m.borderRight, 1);
  assert.equal(m.largeMin, 60);
  assert.equal(m.largeIcon, 32);
  assert.equal(m.smallRows, 3);
  assert.equal(m.smallColumn, 104);
  assert.equal(m.smallIcon, 16);
  assert.ok(m.smallButtonMin >= 96, 'small buttons keep their 96px minimum');
  assert.ok(m.smallButtonMax <= 120, 'small buttons keep their 120px cap');
  // The column must be at least the largest small button's min-width so the
  // button does not overhang the grid track.
  assert.ok(m.smallColumn >= m.smallButtonMin);
});

test('the ten Modify tools fit 1920px with no cue, including Match Properties', async () => {
  const m = await metrics();
  const catalog = await readCatalog('zh-CN');
  const tab = architectureTab();
  const modify = modifyPanelOf(tab);
  const ids = modify.items.map(item => item.id);
  assert.deepEqual(ids, [
    'bim.move', 'bim.copy', 'bim.rotate', 'bim.mirror', 'bim.arrayrect',
    'bim.align', 'bim.trim', 'bim.offset', 'bim.erase', 'bim.matchprop',
  ]);
  assert.equal(modify.items.length, 10, 'all ten tools remain in the panel');
  assert.equal(modify.items.some(item => item.large), false, 'the Modify panel stays a three-row small grid');
  // No tool is hidden by a display rule in the BIM stylesheet.
  assert.equal(/\.ribbon-panel__group\.is-small[^{]*\{[^}]*display:\s*none/.test(stripComments(m.css)), false);

  // Every small label must fit its 104px track without ellipsis at 11.5px; the
  // longest is 选择类似对象 (6 CJK glyphs = 69px).
  for (const panel of offeredPanels(tab.panels, true)) {
    for (const group of itemGroups(panel.items)) {
      if (group[0].large) {
        for (const item of group) {
          const label = labelOf(item, catalog);
          const needed = Math.max(m.largeIcon, labelWidth(label, m.largeFont)) + m.largePad.left + m.largePad.right + 2;
          assert.ok(needed <= m.largeMin, `large label ${label} should keep the 60px tile: ${needed}px`);
        }
      } else {
        for (const item of group) {
          const label = labelOf(item, catalog);
          const needed = m.smallIcon + m.smallButtonGap + labelWidth(label, m.smallFont) + m.smallPad.left + m.smallPad.right + 2;
          assert.ok(needed <= m.smallColumn, `small label ${label} overflows its 104px track: ${needed}px`);
        }
      }
    }
  }

  const panels = offeredPanels(tab.panels, true);
  const widths = panels.map((panel, index) => panelWidth(panel, catalog, m, index === panels.length - 1));
  const total = m.panelsPad.left + m.panelsPad.right + widths.reduce((sum, width) => sum + width, 0);
  const modifyIndex = panels.findIndex(panel => panel.id === 'bim.modify');
  const modifyWidth = widths[modifyIndex];
  // Four columns x 104 + three 2px gaps + 8px gutters = 438px (the last panel
  // has no right border).
  assert.equal(modifyWidth, 4 * m.smallColumn + 3 * m.smallGap.column + m.panelPad.left + m.panelPad.right);
  assert.equal(modifyWidth, 438);
  assert.ok(total <= 1920, `Architecture tab needs ${total}px at 1920`);

  const consistent = ribbonBandOverflow({ scrollWidth: total, bandWidth: 1920, scrollLeft: 0 });
  assert.equal(consistent.overflowing, false, `1920 must show every panel without a cue (${total}px)`);
  assert.equal(consistent.start, false);
  assert.equal(consistent.end, false);
});

test('a narrow window still overflows and pages with the shared cues', async () => {
  const m = await metrics();
  const catalog = await readCatalog('zh-CN');
  const panels = offeredPanels(architectureTab().panels, true);
  const total = m.panelsPad.left + m.panelsPad.right
    + panels.map((panel, index) => panelWidth(panel, catalog, m, index === panels.length - 1)).reduce((a, b) => a + b, 0);
  const narrow = ribbonBandOverflow({ scrollWidth: total, bandWidth: 1366, scrollLeft: 0 });
  assert.equal(narrow.overflowing, true);
  assert.equal(narrow.start, false);
  assert.equal(narrow.end, true);
  const hidden = total - 1366;
  const paged = ribbonBandOverflow({ scrollWidth: total, bandWidth: 1366, scrollLeft: hidden });
  assert.equal(paged.start, true);
  assert.equal(paged.end, false);
  // Overflow is still a horizontal scroller in the shared stylesheet, and the
  // BIM scope does not switch it off.
  const base = await readCss();
  assert.match(base, /\.ribbon__panels\s*\{[^}]*overflow-x:\s*auto;/);
  const bimPanels = declarations(bodyOf(m.css, PANELS));
  assert.equal(bimPanels.has('overflow-x'), false);
});

test('the 32px large glyph plus a two-line label fits the unchanged 97px band', async () => {
  const m = await metrics();
  const bodyHeight = m.ribbonH - m.panelsPad.top - m.titleMinHeight;
  assert.equal(bodyHeight, 75);
  const largeButtonHeight = m.largePad.top + m.largePad.bottom + 2
    + m.largeIcon + m.largeGap + 2 * m.largeFont * m.largeLine;
  assert.ok(
    largeButtonHeight <= bodyHeight,
    `large button needs ${largeButtonHeight}px inside a ${bodyHeight}px panel body`,
  );
  const smallGridHeight = m.smallRows * 20 + (m.smallRows - 1) * m.smallGap.row;
  assert.ok(smallGridHeight <= bodyHeight, `three 20px rows (${smallGridHeight}px) fit ${bodyHeight}px`);
  // The band token itself is still the sampled 97px; no shared geometry moved.
  assert.equal(m.ribbonH, 97);
});
