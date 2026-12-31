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
//
// The CSS metrics and panel-width arithmetic live in `helpers-bim-ribbon.ts`
// so the Manage-tab fit contract (`bim-ribbon-manage-fit.test.ts`) uses the
// exact same model.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss } from './helpers.ts';
import {
  BIM_PANELS as PANELS,
  bimRibbonMetrics,
  bodyOf,
  declarations,
  itemGroups,
  labelOf,
  labelWidth,
  panelWidth,
  stripComments,
} from './helpers-bim-ribbon.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { offeredPanels } from '../src/ribbon/ribbon-model.ts';
import { ribbonBandOverflow } from '../src/ribbon/ribbon-overflow.ts';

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
  const m = await bimRibbonMetrics();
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
  const m = await bimRibbonMetrics();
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
  const m = await bimRibbonMetrics();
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
  const m = await bimRibbonMetrics();
  const bodyHeight = m.ribbonH - m.panelsPad.top - m.titleMinHeight;
  assert.equal(bodyHeight, 75);
  const largeButtonHeight = m.largePad.top + m.largePad.bottom + 2
    + m.largeIcon + m.largeGap + 2 * m.largeFont * m.largeLine;
  assert.ok(
    largeButtonHeight <= bodyHeight,
    `large button needs ${largeButtonHeight}px inside a ${bodyHeight}px panel body`,
  );
  assert.ok(m.smallRowHeight >= 22, 'each small row meets the 22px touch floor');
  const smallGridHeight = m.smallRows * m.smallRowHeight + (m.smallRows - 1) * m.smallGap.row;
  assert.ok(smallGridHeight <= bodyHeight, `three ${m.smallRowHeight}px rows (${smallGridHeight}px) fit ${bodyHeight}px`);
  // The band token itself is still the sampled 97px; no shared geometry moved.
  assert.equal(m.ribbonH, 97);
});
