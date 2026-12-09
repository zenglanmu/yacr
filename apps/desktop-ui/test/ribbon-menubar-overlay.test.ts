// Contract test for the collapsed ribbon's menu bar.
//
// Collapsing the ribbon must not leave a dead tab strip over empty space: the
// same 26px row becomes a menu bar whose triggers are the tab names, and each
// dropdown is built from that tab's own `RIBBON_TABS` panels. These assertions
// lock the pure model (panel order, carrier reduction, the inline/submenu
// threshold, variant rows), the single dispatch funnel the component uses, the
// accessibility roles and dismissal wiring, and the CSS geometry that keeps the
// host's CAD partition rect identical across collapse/expand.
//
// Everything is a structural/model assertion, never a pixel or screenshot one.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readCss, readModule } from './helpers.ts';
import { PALETTE_ACTIONS, PALETTE_COMMANDS, RIBBON_TABS, offeredItems, offeredPanels } from '../src/ribbon/ribbon-model.ts';
import {
  RIBBON_MENU_HOVER_OPEN_MS,
  RIBBON_MENU_MIN_HEIGHT,
  RIBBON_MENU_SUBMENU_MIN,
  RIBBON_MENU_SURFACE_INSET,
  RIBBON_MENU_TRIGGER_GAP,
  panelStartsGroup,
  placeRibbonMenuLevel,
  ribbonMenuEntries,
  ribbonMenuEntriesAt,
  ribbonMenuEntriesFor,
  ribbonMenuEntryKind,
  ribbonMenuFlyoutAnchor,
  ribbonMenuMaxHeight,
} from '../src/ribbon/ribbon-menu.ts';

function block(css, selector) {
  const match = css.match(new RegExp(`${selector}\\s*\\{([^}]*)\\}`));
  assert.ok(match, `expected a rule for ${selector}`);
  return match[1];
}

/** A payload-free item stub (one dispatch token, as the model requires). */
function commandItem(id) {
  return { id, labelKey: 'draw.kind.line', icon: 'line', command: id };
}

/** A tab stub with the given item counts, one panel each. */
function tabWithCounts(...counts) {
  return {
    id: 'stub',
    labelKey: 'ribbon.home',
    panels: counts.map((count, index) => ({
      id: `panel-${index}`,
      titleKey: 'ribbon.panel.draw',
      items: Array.from({ length: count }, (_, item) => commandItem(`P${index}-${item}`)),
    })),
  };
}



test('the dropdown is an overlay above the document tabs, not part of the band', async () => {
  const css = await readCss();
  const menu = block(css, '\\.ribbon-menu');
  assert.match(menu, /position:\s*fixed/, 'the menu is viewport-anchored like the shortcut menu');
  assert.doesNotMatch(menu, /var\(--ribbon-h\)/, 'the overlay never takes the band height');
  const menuZ = Number((menu.match(/z-index:\s*(\d+)/) ?? [])[1]);
  assert.ok(Number.isFinite(menuZ) && menuZ > 0, 'the overlay carries a z-index');
  // The region lifts itself only while a menu is open, so the overlay paints
  // above the regions that follow it (document tabs, workspace).
  const lifted = block(css, '\\.ribbon\\.is-menu-open');
  assert.match(lifted, /position:\s*relative/);
  const regionZ = Number((lifted.match(/z-index:\s*(\d+)/) ?? [])[1]);
  assert.ok(Number.isFinite(regionZ) && regionZ > 0, 'the open ribbon outranks the later regions');
  assert.ok(menuZ > regionZ, 'the overlay sits above its own region');
  // A collapsed trigger must not look like a selected tab: no underline, no fill.
  const trigger = block(css, '\\.ribbon-menubar__item');
  assert.doesNotMatch(trigger, /border-bottom/, 'no tab underline');
  assert.doesNotMatch(trigger, /background:\s*var\(--chrome\)/, 'no raised tab fill');
});

test('collapsed triggers are uniform, and the open one merges with its menu', async () => {
  const css = await readCss();
  // 1. No trigger carries a stored selection: 文件 is not accent-tinted while
  // the bar is collapsed. The expanded tab strip keeps its accent tab.
  assert.doesNotMatch(css, /\.ribbon-menubar__item\.is-accent/, 'a collapsed trigger has no accent tint');
  assert.match(css, /\.ribbon-tab\.is-accent\s*\{[^}]*color:\s*var\(--accent-text\)/,
    'the expanded tab strip keeps its accent tab');
  // The bar renders its triggers; the dropdown surface (level/depth) is its own
  // component.
  const source = [
    await readModule('components/RibbonMenuBar.tsx'),
    await readModule('components/RibbonMenuSurface.tsx'),
  ].join('\n');
  assert.ok(!source.includes('is-accent'), 'the menubar applies no accent class');
  assert.ok(source.includes('className="ribbon-menubar__item"'), 'every trigger is the plain class');

  // 2. The dropdown is one step above the bar, and the trigger that owns it
  // takes the same fill, so title and menu are one shape. Hover stays --hover.
  const menu = block(css, '\\.ribbon-menu');
  assert.match(menu, /background-color:\s*var\(--chrome\)/, 'the dropdown is raised above the bar');
  assert.doesNotMatch(menu, /--chrome-2/, 'not another bar-coloured panel');
  const open = block(css, "\\.ribbon-menubar__item\\[aria-expanded='true'\\]");
  assert.match(open, /background:\s*var\(--chrome\)/, 'the open trigger takes the dropdown fill');
  assert.doesNotMatch(open, /var\(--pressed\)/, 'no recessed hole under the merged title');
  assert.match(css, /\.ribbon-menubar__item:hover:not\(\[aria-expanded='true'\]\)\s*\{[^}]*background:\s*var\(--hover\)/,
    'hover keeps the hover fill');

  // The seam: a level-0 dropdown drops its top border, and the open trigger
  // paints a 1px strip of the dropdown's fill over the bar's own hairline. The
  // bar keeps its dark delimiter everywhere else — the merge is scoped to the
  // trigger's box, not to the whole 1440px row. Nothing moves a box, so the
  // partition rect the host samples is untouched.
  const levelZero = block(css, "\\.ribbon-menu\\[data-depth='0'\\]");
  assert.match(levelZero, /border-top:\s*0/);
  assert.doesNotMatch(levelZero, /box-shadow/, 'one elevation for every level');
  assert.doesNotMatch(css, /\.ribbon__menubar\.is-open/, 'the bar is never recoloured whole');
  assert.match(css, /\.ribbon__menubar\s*\{[^}]*border-bottom:\s*1px solid var\(--line\)/,
    'the bar keeps its dark bottom delimiter');
  const strip = block(css, "\\.ribbon-menubar__item\\[aria-expanded='true'\\]::after");
  assert.match(strip, /bottom:\s*-1px/, 'the strip lies exactly over the bar hairline');
  assert.match(strip, /height:\s*1px/);
  assert.match(strip, /background:\s*var\(--chrome\)/, 'and takes the dropdown fill');
  assert.match(strip, /pointer-events:\s*none/, 'a 1px strip must not become a click target');
  assert.match(block(css, '\\.ribbon-menubar__item'), /position:\s*relative/,
    'the strip is positioned against its own trigger');
  assert.ok(source.includes('data-depth={depth}'), 'the surface publishes its level');
  assert.ok(source.includes('className="ribbon__menubar"'), 'the bar carries no open-state class');
});

test('the expand chevron is a button, not a toggle', async () => {
  const source = await readModule('components/RibbonMenuBar.tsx');
  const at = source.indexOf('icon="chevronDown"');
  assert.ok(at !== -1, 'the collapsed row keeps its expand affordance');
  const expand = source.slice(at, at + 420);
  assert.doesNotMatch(expand, /\bpressed\b/,
    'no `pressed` prop: a permanent is-on fill would make the chevron a toggle');
  assert.ok(expand.includes("label={t('ribbon.expand')}"), 'still one accessible button');
  assert.ok(expand.includes('setRibbonCollapsed(false)'), 'it still expands the band');
});

test('a flyout anchors to the parent surface, never to the row inside it', () => {
  // The surface inset is the CSS box the flyout has to compensate for.
  assert.equal(RIBBON_MENU_SURFACE_INSET, 5, '1px border + 4px padding');
  const viewport = { width: 1280, height: 900 };
  const size = { width: 240, height: 300 };

  // The row ends inside the parent's padding; its surface is 20px wider.
  const row = { left: 308, right: 500, top: 100, bottom: 124 };
  const surface = { left: 300, right: 520, top: 56, bottom: 560 };
  const anchor = ribbonMenuFlyoutAnchor(row, surface);
  assert.equal(anchor.left, surface.left, 'the horizontal edge is the surface\'s');
  assert.equal(anchor.right, surface.right);
  assert.equal(anchor.top, row.top - RIBBON_MENU_SURFACE_INSET, 'lifted by the surface inset');
  assert.equal(anchor.bottom, row.bottom - RIBBON_MENU_SURFACE_INSET);

  const right = placeRibbonMenuLevel({ anchor, depth: 1, size, viewport });
  assert.equal(right.left, surface.right, 'flush to the surface outer right edge');
  assert.ok(right.left >= surface.right, 'the flyout never overlaps the parent surface');
  assert.equal(right.top + RIBBON_MENU_SURFACE_INSET, row.top,
    'the flyout\'s first row lands level with the parent row');

  // Near the right edge the flip rule measures from the surface's left edge, so
  // the flyout's right edge abuts the surface instead of covering it.
  const crowdedSurface = { left: 1032, right: 1272, top: 56, bottom: 560 };
  const crowdedRow = { left: 1040, right: 1264, top: 100, bottom: 124 };
  const flipped = placeRibbonMenuLevel({
    anchor: ribbonMenuFlyoutAnchor(crowdedRow, crowdedSurface),
    depth: 1,
    size,
    viewport,
  });
  assert.equal(flipped.left + size.width, crowdedSurface.left, 'the flyout\'s right edge is the surface\'s left');
  assert.ok(flipped.left + size.width <= crowdedSurface.left, 'and it never paints over the parent');

  // The height budget is measured from the same lifted anchor, so placement and
  // budget cannot disagree by the inset.
  assert.equal(
    ribbonMenuMaxHeight({ anchor, depth: 1, viewport }),
    viewport.height - (row.top - RIBBON_MENU_SURFACE_INSET) - 8,
  );
});

test('the renderer anchors flyouts to the surface and to its depth', async () => {
  const source = await readModule('components/RibbonMenuBar.tsx');
  assert.ok(source.includes("rowNode?.closest?.('.ribbon-menu')"),
    'the flyout anchor reads the parent surface, not the row');
  assert.ok(source.includes('ribbonMenuFlyoutAnchor(rectOf(rowNode), rectOf(surfaceNode))'),
    'the surface-anchored rectangle comes from the shared helper');
  assert.ok(!source.includes('anchors: [...previous.anchors.slice(0, depth + 1), rectOf(node)]'),
    'a raw row rectangle is no longer stored as a flyout anchor');

  // The CSS box the constant compensates for.
  const css = await readCss();
  const menu = block(css, '\\.ribbon-menu');
  const padding = Number((menu.match(/padding:\s*(\d+)px/) ?? [])[1]);
  const border = Number((menu.match(/border:\s*(\d+)px/) ?? [])[1]);
  assert.equal(border + padding, RIBBON_MENU_SURFACE_INSET,
    'RIBBON_MENU_SURFACE_INSET must stay the surface\'s border + padding');
});

test('every menu row reserves the chevron column', async () => {
  const css = await readCss();
  const chevron = block(css, '\\.ribbon-menu__chevron');
  assert.match(chevron, /width:\s*13px/, 'one fixed slot, glyph or not');
  assert.match(chevron, /flex:\s*none/);
  assert.match(chevron, /justify-content:\s*center/);
  // The row markup is the menu surface component.
  const source = await readModule('components/RibbonMenuSurface.tsx');
  assert.ok(source.includes('<span className="ribbon-menu__chevron" aria-hidden="true">'),
    'the slot is rendered unconditionally');
  assert.ok(source.includes('{view.hasSubmenu ? <Icon name="chevronRight" size={13} /> : null}'),
    'only the glyph inside it is conditional');
});

test('a disabled row is dimmer than a caption', async () => {
  const css = await readCss();
  const disabled = block(css, '\\.ribbon-menu__row\\.is-disabled');
  assert.match(disabled, /opacity:\s*\.55/, 'a disabled row is dimmed, not merely muted');
  assert.match(disabled, /cursor:\s*not-allowed/);
  const caption = block(css, '\\.ribbon-menu__caption');
  assert.doesNotMatch(caption, /opacity/, 'a caption keeps its own tone');
  assert.match(caption, /color:\s*var\(--text-muted\)/);
  // The refusal still reaches the row, unchanged.
  const source = await readModule('components/RibbonMenuSurface.tsx');
  assert.ok(source.includes('title={rowTitle(t, shell, view)}'));
  assert.ok(source.includes("aria-disabled={view.enabled ? undefined : 'true'}"));
});

test('an open submenu parent marks its chevron glyph with the accent', async () => {
  const css = await readCss();
  // The glyph is a nested `<svg>`: `.ribbon-menu__row .icon` sets its own
  // colour, so a span-only rule paints nothing at all (the bug this locks).
  assert.match(css,
    /\.ribbon-menu__row\[aria-expanded='true'\]\s+\.ribbon-menu__chevron\s+\.icon\s*\{[^}]*color:\s*var\(--accent\)/,
    'the nested glyph takes the accent, not just its slot');
  // And the cascade has to resolve to it: the generic row-icon rule and the
  // hover/active icon rule are equal-or-stronger neighbours, so the accent rule
  // must come last (equal specificity, later wins).
  const generic = css.indexOf('.ribbon-menu__row .icon {');
  const hoverIcons = css.indexOf('.ribbon-menu__row:hover:not(.is-disabled) .icon,');
  const accentAt = css.indexOf(".ribbon-menu__row[aria-expanded='true'] .ribbon-menu__chevron .icon");
  assert.ok(generic !== -1 && hoverIcons !== -1 && accentAt !== -1, 'all three icon rules exist');
  assert.ok(accentAt > hoverIcons && hoverIcons > generic,
    'the accent rule must be declared after the generic and hover icon rules');
  // The slot keeps its width; only its colour moves.
  assert.doesNotMatch(block(css, '\\.ribbon-menu__chevron'), /var\(--accent\)/,
    'the resting chevron stays muted');
  assert.match(block(css, '\\.ribbon-menu__chevron'), /width:\s*13px/);
});

test('an overflowing level shows a scrollbar and keeps the active row reachable', async () => {
  const css = await readCss();
  // The level still scrolls inside its budget, and the budget is untouched:
  // nothing here may make a level taller or flip it upward.
  const menu = block(css, '\\.ribbon-menu');
  assert.match(menu, /overflow-y:\s*auto/, 'the level scrolls inside its budget');
  assert.doesNotMatch(menu, /overflow-y:\s*hidden/);
  assert.match(menu, /max-height:\s*calc\(100vh - 16px\)/, 'the height budget is unchanged');

  // The affordance: a compact bar on the surface's own edge. 6px is narrower
  // than the rows' 8px right padding, so it never sits on top of a label.
  assert.match(css, /\.ribbon-menu\s*\{[^}]*scrollbar-width:\s*thin/, 'a thin bar, not the OS default');
  assert.match(css, /\.ribbon-menu\s*\{[^}]*scrollbar-color:\s*var\(--line-soft\) transparent/);
  assert.match(block(css, '\\.ribbon-menu::-webkit-scrollbar'), /width:\s*6px/);
  assert.match(css, /\.ribbon-menu::-webkit-scrollbar-thumb\s*\{[^}]*background:\s*var\(--line-soft\)/,
    'the thumb belongs to the chrome, not the platform');
  const rowPadding = Number((block(css, '\\.ribbon-menu__row').match(/padding:\s*\d+px\s+(\d+)px/) ?? [])[1]);
  assert.ok(6 < rowPadding, 'the scrollbar never overlaps a row\'s right padding');

  // The cue that does not depend on the engine: the two `local` covers scroll
  // with the content, so a shadow is only visible at an edge that is actually
  // cut off — a level that fits shows none at all.
  assert.match(menu, /background-attachment:\s*local, local, scroll, scroll/,
    'the covers scroll with the content');
  assert.match(menu, /radial-gradient\(farthest-side at 50% 100%/, 'a shadow at the cut edge');
  assert.match(menu, /background-size:\s*100% 26px, 100% 26px, 100% 12px, 100% 12px/);

  // Keyboard moves reveal the active row inside the surface; hover does not
  // (the pointer can already see what it is pointing at).
  const source = await readModule('components/RibbonMenuBar.tsx');
  assert.ok(source.includes("node?.scrollIntoView?.({ block: 'nearest' })"),
    'the active row is scrolled into view, nearest edge only');
  assert.ok(source.includes("if (view.enabled) setActive(depth, index);"),
    'hover keeps the plain setter, so resting on a row never scrolls the level');
  assert.ok(source.includes('revealActive.current = true;'), 'the reveal is armed by keyboard moves only');
  for (const step of [
    'moveActive(depth, nextEnabledIndex(rows, activeIndex, 1))',
    'moveActive(depth, nextEnabledIndex(rows, activeIndex, -1))',
    "moveActive(depth, edgeEnabledIndex(rows, 'first'))",
    "moveActive(depth, edgeEnabledIndex(rows, 'last'))",
  ]) {
    assert.ok(source.includes(step), `keyboard uses the revealing setter: ${step}`);
  }
  assert.ok(source.includes('useLayoutEffect(() => {\n    if (!revealActive.current) return;'),
    'the reveal runs after layout, so the row exists at its final geometry');
});

test('a flyout\'s shadow falls away from the parent seam', async () => {
  const css = await readCss();
  const shadowOf = selector => {
    const match = block(css, selector)
      .match(/box-shadow:\s*(-?[\d.]+)(?:px)?\s+(-?[\d.]+)(?:px)?\s+(-?[\d.]+)(?:px)?\s+(-?[\d.]+)(?:px)?/);
    assert.ok(match, `expected an elevation on ${selector}`);
    const [x, y, blur, spread] = match.slice(1).map(Number);
    return { x, y, blur, spread };
  };

  // The base elevation is downward-biased: a shadow that climbed above the
  // surface would smear the bar a dropdown hangs from.
  const base = shadowOf('\\.ribbon-menu');
  assert.equal(base.x, 0, 'a dropdown casts straight down');
  assert.ok(base.blur - base.y - Math.abs(base.spread) <= 0, 'no shadow above the surface');

  // A flyout abuts a sibling surface: the horizontal offset has to cancel the
  // inset and the blur together, or the shadow lands on the parent's 1px border
  // and its 4px padding (lateral reach = |spread| + |offsetX| - blur).
  for (const [side, sign] of [['right', 1], ['left', -1]]) {
    const rule = shadowOf(`\\.ribbon-menu\\[data-side='${side}'\\]`);
    assert.equal(Math.sign(rule.x), sign, `the ${side} flyout casts away from the parent`);
    assert.equal(rule.y, base.y, 'same vertical drop as the base elevation');
    assert.equal(rule.blur, base.blur);
    assert.equal(rule.spread, base.spread);
    assert.ok(Math.abs(rule.x) + Math.abs(rule.spread) >= rule.blur,
      `the ${side} shadow must not reach back over the parent's border`);
  }

  // The surface publishes which side of the parent it opened on.
  const source = await readModule('components/RibbonMenuSurface.tsx');
  assert.ok(source.includes("placed.left >= anchor.right ? 'right' : 'left'"),
    'the side comes from the placement, not from the model');
  assert.match(source, /data-side=\{depth > 0 && placed \?/, 'a top-level level has no seam side');
});

test('both catalogs name the collapsed menu bar', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const key of ['ribbon.menubar_label']) {
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].trim() && en[key].trim(), `${key} must not be empty`);
  }
  assert.notEqual(zh['ribbon.menubar_label'], en['ribbon.menubar_label']);
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'the catalogs keep identical key sets');
});
