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

test('every ribbon tab maps to menu entries in panel order', () => {
  for (const tab of RIBBON_TABS) {
    // Both carrier states: unknown/`true` keeps the ribbon as shipped, `false`
    // drops the palette panels. Either way the surviving panels keep their order.
    for (const palettesAvailable of [true, false, undefined]) {
      const entries = ribbonMenuEntriesFor(tab, palettesAvailable);
      const panels = offeredPanels(tab.panels, palettesAvailable)
        .filter(panel => offeredItems(panel.items, palettesAvailable).length > 0);
      assert.deepEqual(entries.map(entry => entry.id), panels.map(panel => panel.id),
        `${tab.id} (palettes=${palettesAvailable}): the menu must keep the ribbon's panel order`);
      assert.equal(entries.length, panels.length, `${tab.id}: no offered panel may be lost`);
      for (const entry of entries) {
        assert.ok(entry.rows.length > 0, `${tab.id}/${entry.id}: an empty panel is dropped, never titled`);
        assert.equal(
          entry.kind,
          entry.rows.length >= RIBBON_MENU_SUBMENU_MIN ? 'panel' : 'section',
          `${tab.id}/${entry.id}: the kind must follow the shared threshold`,
        );
      }
    }
  }
  assert.equal(ribbonMenuEntriesAt(0).length, ribbonMenuEntriesFor(RIBBON_TABS[0]).length);
  assert.deepEqual(ribbonMenuEntriesAt(RIBBON_TABS.length + 5), []);
});

test('the inline/submenu boundary is exact and empty panels are dropped', () => {
  assert.equal(RIBBON_MENU_SUBMENU_MIN, 7);
  assert.equal(ribbonMenuEntryKind(RIBBON_MENU_SUBMENU_MIN - 1), 'section');
  assert.equal(ribbonMenuEntryKind(RIBBON_MENU_SUBMENU_MIN), 'panel');
  assert.equal(ribbonMenuEntryKind(0), 'section');

  const entries = ribbonMenuEntriesFor(tabWithCounts(0, 6, 7));
  assert.deepEqual(entries.map(entry => entry.id), ['panel-1', 'panel-2'],
    'an empty panel is dropped; six items stay inline; seven become a submenu');
  assert.deepEqual(entries.map(entry => entry.kind), ['section', 'panel']);
});

test('a carrier without palettes loses the palette panels and their rows', () => {
  const home = RIBBON_TABS.find(tab => tab.id === 'home');
  assert.ok(home, 'the Home tab must exist');
  const full = ribbonMenuEntriesFor(home, true);
  const reduced = ribbonMenuEntriesFor(home, false);
  const fullIds = full.map(entry => entry.id);
  assert.ok(fullIds.includes('layers'), 'the palette panel is part of the full menu');
  assert.ok(!reduced.some(entry => entry.id === 'layers'), 'a palette-only panel is dropped whole');
  // A panel that keeps any non-palette row survives, minus the palette toggles.
  const properties = reduced.find(entry => entry.id === 'properties');
  assert.ok(properties, 'the Properties panel keeps its inquiry rows');
  assert.ok(properties.rows.length < full.find(entry => entry.id === 'properties').rows.length);
  assert.deepEqual(reduced.map(entry => entry.id), fullIds.filter(id => id !== 'layers'),
    'every other panel keeps its order');

  // The surviving rows carry no palette toggle, on every tab: a menu entry that
  // opens a panel the carrier never renders would be a dead affordance.
  for (const tab of RIBBON_TABS) {
    for (const entry of ribbonMenuEntriesFor(tab, false)) {
      for (const row of entry.rows) {
        const item = row.item;
        assert.ok(!(typeof item.action === 'string' && PALETTE_ACTIONS.includes(item.action)), `${item.id} is a palette toggle`);
        assert.ok(!(typeof item.command === 'string' && PALETTE_COMMANDS.includes(item.command)), `${item.id} is a palette command`);
      }
    }
  }
});

test('an item keeps its variants as one more menu level', () => {
  const draw = ribbonMenuEntries('home').find(entry => entry.id === 'draw');
  assert.ok(draw, 'the Home tab must carry the Draw panel');
  assert.equal(draw.kind, 'panel', 'the Draw panel is far past the inline threshold');
  const circle = draw.rows.find(row => row.id === 'CIRCLE');
  assert.ok(circle, 'the Circle split button must be a menu row');
  assert.deepEqual(circle.children.map(child => child.id), ['CIRCLE', 'CIRCLE 2P', 'CIRCLE 3P', 'CIRCLE D'],
    'the variant flyout is the model list verbatim, never a re-invented one');
  assert.ok(circle.children.every(child => child.item.command === child.id),
    'variant rows keep their own dispatch tokens');
  // A plain item has no deeper level.
  const line = draw.rows.find(row => row.id === 'LINE');
  assert.deepEqual(line.children, []);
});

test('a section caption that repeats the menu title is suppressed', async () => {
  const fileTab = RIBBON_TABS.find(tab => tab.id === 'file');
  assert.ok(fileTab, 'the File tab must exist');
  const file = ribbonMenuEntriesFor(fileTab, true);
  const fileEntry = file.find(entry => entry.id === 'file');
  assert.ok(fileEntry, 'the File panel is the first section');
  assert.equal(fileEntry.titleKey, fileTab.labelKey, 'the panel repeats the trigger words');
  assert.equal(fileEntry.caption, false, 'File > File must not print a header');
  // Only the caption goes: every offered item still renders. Counted from the
  // model, not spelled out, so a command added to the File panel (CLOSE,
  // currently) cannot be silently swallowed by a suppressed caption.
  const filePanel = fileTab.panels.find(panel => panel.id === 'file');
  assert.ok(filePanel, 'the File tab must carry the File panel');
  assert.equal(fileEntry.rows.map(row => row.id).join(','),
    offeredItems(filePanel.items, true).map(item => item.id).join(','),
    'the rows render without the caption, one per offered item');

  // A distinct panel title keeps its caption (and a big panel is never a caption).
  const home = RIBBON_TABS.find(tab => tab.id === 'home');
  const entries = ribbonMenuEntriesFor(home, true);
  assert.equal(entries.find(entry => entry.id === 'clipboard').caption, true);
  assert.equal(entries.find(entry => entry.id === 'draw').caption, false, 'a submenu row is its own label');

  // The same emptiness rule covers the caption that repeats the **first row**
  // of its own section: Home > Properties printed 属性 over an 属性 item.
  const properties = entries.find(entry => entry.id === 'properties');
  assert.ok(properties, 'the Properties section must exist');
  assert.equal(properties.rows[0].item.labelKey, properties.titleKey, 'the first row carries the panel name');
  assert.equal(properties.caption, false, 'a caption repeating its own first row is dropped');
  assert.equal(properties.rows.length, 4, 'every row still renders (PROPERTIES, MATCHPROP, LIST, MASSPROP)');
  // A caption that names something the first row does not keeps its header.
  // (Home > Annotation grew to the reference's seven rows — the Dimension Style
  // manager — so it now renders as a submenu; Home > Block is the short inline
  // section that keeps its caption.)
  const block = entries.find(entry => entry.id === 'block');
  assert.ok(block, 'the Block section must exist');
  assert.notEqual(block.rows[0].item.labelKey, block.titleKey);
  assert.equal(block.caption, true);

  // The projection (in `ribbon-menu-views.ts`) computes the flag; the renderer
  // consumes it instead of re-deriving the rule.
  const source = [
    await readModule('components/RibbonMenuBar.tsx'),
    await readModule('components/ribbon-menu-views.ts'),
  ].join('\n');
  assert.ok(source.includes('if (entry.caption)'), 'the caption row is conditional on the projection');
  assert.ok(source.includes('!entry.caption && position === 0'), 'a suppressed caption still opens its group');
});

test('consecutive panel submenus are one visual block', async () => {
  const home = RIBBON_TABS.find(tab => tab.id === 'home');
  const entries = ribbonMenuEntriesFor(home, true);
  const at = id => {
    const index = entries.findIndex(entry => entry.id === id);
    assert.ok(index !== -1, `the Home tab must carry the ${id} panel`);
    return index;
  };
  assert.equal(entries[at('clipboard')].kind, 'section');
  assert.equal(panelStartsGroup(entries, at('draw')), false,
    'the first row never needs a rule');
  assert.equal(panelStartsGroup(entries, at('modify')), false,
    'a panel after a panel is a sibling submenu, not a new section');
  // Home > Annotation, Layers, Utilities … are submenu rows now (seven or more
  // offered items); the inline section above a submenu still rules off its
  // block, so Utilities opens a new group after the Groups section.
  assert.equal(panelStartsGroup(entries, at('utilities')), true,
    'the section above Utilities rules off its block');
  assert.equal(panelStartsGroup(entries, 0), false, 'the first row never needs a rule');

  // Home opens with two sibling panel submenus: Draw then Modify, one block.
  assert.deepEqual(entries.slice(0, 2).map(entry => entry.kind), ['panel', 'panel']);
  assert.equal(panelStartsGroup(entries, 1), false, 'two sibling submenus keep the block open');
  // The File tab is a section, the utilities submenu, then the one-row domain
  // section; the section/submenu boundary rules, the trailing row keeps the block
  // open because it follows a submenu.
  const fileTab = RIBBON_TABS.find(tab => tab.id === 'file');
  const fileEntries = ribbonMenuEntriesFor(fileTab, true);
  assert.deepEqual(fileEntries.map(entry => entry.kind), ['section', 'panel', 'section']);
  assert.equal(panelStartsGroup(fileEntries, 1), true);
  assert.equal(panelStartsGroup(fileEntries, 2), false,
    'the application-domain row follows the utilities submenu block');

  // The projection asks the shared rule instead of hard-coding `startsGroup: true`.
  const source = [
    await readModule('components/RibbonMenuBar.tsx'),
    await readModule('components/ribbon-menu-views.ts'),
  ].join('\n');
  assert.ok(source.includes('startsGroup: panelStartsGroup(entries, entryIndex)'),
    'the panel row takes its group rule from the projection');
  assert.doesNotMatch(source.slice(source.indexOf('kind: \'panel\','), source.indexOf('kind: \'panel\'') + 320),
    /startsGroup:\s*true/, 'no unconditional hairline above a panel row');

  // A no-icon panel row is heavier than a caption, so it reads as a submenu.
  const css = await readCss();
  assert.match(block(css, '\\.ribbon-menu__row\\.is-panel'), /font-weight:\s*500/);
});

test('the dropdown hangs from the trigger bottom-left and never flips upward', () => {
  const viewport = { width: 1280, height: 800 };
  const anchor = { left: 100, right: 168, top: 0, bottom: 26 };
  const placed = placeRibbonMenuLevel({ anchor, depth: 0, size: { width: 240, height: 300 }, viewport });
  assert.deepEqual(placed, { left: anchor.left, top: anchor.bottom + RIBBON_MENU_TRIGGER_GAP });

  // With the height budget applied, a tall dropdown still opens downward: the
  // top stays on the trigger's bottom edge instead of flipping over the bar.
  const tall = placeRibbonMenuLevel({
    anchor,
    depth: 0,
    viewport,
    size: { width: 240, height: ribbonMenuMaxHeight({ anchor, depth: 0, viewport }) },
  });
  assert.equal(tall.top, anchor.bottom + RIBBON_MENU_TRIGGER_GAP);
  assert.ok(tall.top + ribbonMenuMaxHeight({ anchor, depth: 0, viewport }) <= viewport.height - 8,
    'the budget leaves the bottom margin intact');
});

test('a flyout opens flush right, or flips beside the parent row, never over it', () => {
  const viewport = { width: 1280, height: 800 };
  const size = { width: 240, height: 300 };

  const room = { left: 300, right: 520, top: 100, bottom: 124 };
  const beside = placeRibbonMenuLevel({ anchor: room, depth: 1, size, viewport });
  assert.equal(beside.left, room.right, 'flush to the parent row\'s right edge');
  assert.equal(beside.top, room.top, 'top-aligned with the row');

  // The row sits near the right edge: the flyout must flip to the row's left
  // edge, i.e. its right side touches `anchor.left`. Anchoring at `anchor.left`
  // would instead paint it back over the parent dropdown.
  const crowded = { left: 1000, right: 1272, top: 100, bottom: 124 };
  const flipped = placeRibbonMenuLevel({ anchor: crowded, depth: 1, size, viewport });
  assert.equal(flipped.left, crowded.left - size.width);
  assert.ok(flipped.left + size.width <= crowded.left, 'the flyout never overlaps the parent');
  assert.ok(flipped.left >= 8, 'and stays inside the window margin');
});

test('a menu wider than the window is clamped to the margin', () => {
  const viewport = { width: 1280, height: 800 };
  const placed = placeRibbonMenuLevel({
    anchor: { left: 100, right: 168, top: 0, bottom: 26 },
    depth: 0,
    size: { width: 2000, height: 300 },
    viewport,
  });
  assert.equal(placed.left, 8, 'pinned to the 8px margin');
});

test('resting on a submenu parent opens its flyout, and only a parent', async () => {
  assert.equal(RIBBON_MENU_HOVER_OPEN_MS, 220, 'the intent delay is the shared constant');
  const source = await readModule('components/RibbonMenuBar.tsx');
  assert.ok(source.includes('RIBBON_MENU_HOVER_OPEN_MS'), 'the renderer uses the shared delay');

  // The timer: armed by `scheduleSubmenu`, opened after the delay, and every
  // cancellation point clears it.
  const scheduleAt = source.indexOf('const scheduleSubmenu = (depth: number, index: number) => {');
  assert.ok(scheduleAt !== -1, 'hover opens are scheduled in one place');
  const schedule = source.slice(scheduleAt, scheduleAt + 420);
  assert.ok(schedule.includes('cancelHover();'), 'a new schedule clears the previous one');
  assert.ok(schedule.includes('hoverTimer.current = window.setTimeout('), 'the open is delayed');
  assert.ok(schedule.includes('}, RIBBON_MENU_HOVER_OPEN_MS);'), 'the delay is the shared constant');
  assert.ok(schedule.includes('openSubmenu(depth, index, false);'), 'the timer opens the same flyout');

  const cancelAt = source.indexOf('const cancelHover = () => {');
  assert.ok(cancelAt !== -1, 'one cancellation helper');
  assert.ok(source.slice(cancelAt, cancelAt + 220).includes('window.clearTimeout(hoverTimer.current)'));
  // Unmount clears a pending open.
  const cleanupAt = source.indexOf('useEffect(() => () => {');
  assert.ok(cleanupAt !== -1, 'an unmount cleanup exists');
  assert.ok(source.slice(cleanupAt, cleanupAt + 220).includes('window.clearTimeout(hoverTimer.current)'),
    'a pending open never fires after unmount');

  // Hover dispatch: a parent row schedules; a leaf only clears; the row leaving
  // and the caption both clear.
  const hoverAt = source.indexOf('const hoverRow = (depth: number, index: number) => {');
  assert.ok(hoverAt !== -1, 'row hover has one handler');
  const hover = source.slice(hoverAt, hoverAt + 900);
  assert.ok(hover.includes('if (!view.enabled || !view.hasSubmenu) return;'),
    'a plain leaf row never arms a timer');
  assert.ok(hover.includes('scheduleSubmenu(depth, index);'), 'a parent row arms one');
  assert.ok(hover.includes('closeDeeper(depth);'), 'a foreign row retires the open flyout');
  assert.ok(hover.includes('state.path.length > depth && openParent !== index'),
    'only a row that is not the open flyout\'s parent collapses deeper levels');
  // The rows (and their handlers) are the menu surface component; the timer
  // itself stays in the bar.
  const surface = await readModule('components/RibbonMenuSurface.tsx');
  assert.ok(surface.includes('onMouseEnter={() => onHoverRow(depth, index)}'), 'rows are wired to the hover handler');
  assert.ok(surface.includes('onMouseLeave={() => onCancelHover()}'), 'leaving a row cancels a pending open');
  assert.ok(surface.includes('onMouseEnter={() => onCloseDeeper(depth)}'), 'a caption retires a foreign flyout');

  // Explicit activation still opens immediately and cancels a pending hover.
  const openAt = source.indexOf('const openSubmenu = (depth: number, index: number, activateFirst: boolean) => {');
  assert.ok(source.slice(openAt, openAt + 420).includes('cancelHover();'),
    'click/Enter/ArrowRight cancel the hover timer');
  // Close paths cancel too.
  const closeAt = source.indexOf('const closeAll = (restoreFocus: boolean) => {');
  assert.ok(source.slice(closeAt, closeAt + 160).includes('cancelHover();'), 'closing the menu clears the timer');
  const deepestAt = source.indexOf('const closeDeepest = () => {');
  assert.ok(source.slice(deepestAt, deepestAt + 160).includes('cancelHover();'), 'Escape clears the timer');
  const dismissAt = source.indexOf('const onPointerDown = (event: PointerEvent) =>');
  assert.ok(source.slice(dismissAt, dismissAt + 160).includes('cancelHover();'), 'dismissal clears the timer');
});

test('each level is capped to the space below its anchor', async () => {
  const viewport = { width: 1280, height: 800 };
  const trigger = { left: 0, right: 68, top: 0, bottom: 26 };
  assert.equal(
    ribbonMenuMaxHeight({ anchor: trigger, depth: 0, viewport }),
    viewport.height - (trigger.bottom + RIBBON_MENU_TRIGGER_GAP) - 8,
  );
  const row = { left: 300, right: 520, top: 100, bottom: 124 };
  assert.equal(ribbonMenuMaxHeight({ anchor: row, depth: 1, viewport }), viewport.height - row.top - 8);
  // A short window keeps a usable, scrolling menu instead of a sliver.
  assert.equal(
    ribbonMenuMaxHeight({ anchor: { left: 0, right: 0, top: 0, bottom: 600 }, depth: 0, viewport: { width: 800, height: 640 } }),
    RIBBON_MENU_MIN_HEIGHT,
  );
  // The components write the computed budget and hold no placement math themselves.
  const source = [
    await readModule('components/RibbonMenuBar.tsx'),
    await readModule('components/RibbonMenuSurface.tsx'),
  ].join('\n');
  assert.ok(source.includes('maxHeight: `${maxHeight}px`'), 'the level writes its computed max-height');
  assert.ok(source.includes('ribbonMenuMaxHeight('), 'the budget comes from the pure helper');
  assert.ok(source.includes('placeRibbonMenuLevel('), 'placement comes from the pure helper');
  assert.ok(!source.includes('placeContextMenu('), 'no placement arithmetic in the component');
});

test('Ribbon mounts the menubar instead of the band when collapsed', async () => {
  const source = await readModule('components/Ribbon.tsx');
  assert.ok(source.includes("import { RibbonMenuBar } from './RibbonMenuBar.tsx';"));
  const branchAt = source.indexOf('{shell.ribbonCollapsed ? (');
  const menubarAt = source.indexOf('<RibbonMenuBar');
  assert.ok(branchAt !== -1, 'the collapsed branch must be explicit');
  assert.ok(menubarAt > branchAt, 'the menubar is what the collapsed branch mounts');
  // The tab strip lives in the expanded branch; the band is not mounted collapsed.
  assert.ok(source.includes('{shell.ribbonCollapsed ? null : ('), 'the band stays behind the expanded guard');
  assert.ok(source.indexOf('className="ribbon__band"') > source.indexOf('{shell.ribbonCollapsed ? null : ('));
  // The region keeps its collapsed flag and gains the menu stacking class.
  assert.ok(source.includes('shell.ribbonCollapsed ? \'is-collapsed\' : \'\''));
  assert.ok(source.includes("menubarOpen ? 'is-menu-open' : ''"));
});

test('the menubar dispatches only through the band\'s own funnel', async () => {
  // The row helpers moved to the projection (`ribbon-menu-views.ts`), the row
  // activation stays in the bar.
  const source = [
    await readModule('components/RibbonMenuBar.tsx'),
    await readModule('components/ribbon-menu-views.ts'),
  ].join('\n');
  assert.ok(source.includes("import { itemEnabled, runItem } from './Ribbon.tsx';"),
    'the shared helpers are the only dispatch path');
  assert.ok(source.includes("import { itemEnabled, unavailable } from './Ribbon.tsx';"),
    'the projection shares the same helpers');
  assert.ok(source.includes('runItem(shell, view.item)'), 'running a row uses `runItem`');
  assert.ok(source.includes('itemEnabled(shell, row.item)'), 'enablement uses `itemEnabled`');
  assert.ok(source.includes('unavailable(t, item, shell)'), 'the refusal sentence uses `unavailable`');
  // No second admission rule may grow here.
  assert.ok(!source.includes('canCommand('), 'admission must not be re-derived locally');
  assert.ok(!source.includes('DOCUMENT_SCOPED_COMMANDS'), 'document gating belongs to `unavailable`');
  assert.ok(!source.includes('panelLauncherCommand'), 'the band launcher has no menu equivalent');
  // The same model, one trigger per tab. The component defaults to `RIBBON_TABS`
  // and a domain may pass its own menu model (the concept profile does).
  assert.ok(source.includes('tabs = RIBBON_TABS'), 'the drafting model stays the default');
  assert.ok(source.includes('tabs.map'), 'the triggers are the model\'s tabs');
  assert.ok(source.includes('ribbonMenuEntriesFor('), 'the menus come from the shared projection');
});

test('the menubar keeps the menu roles, the chevron and the dismissal wiring', async () => {
  // The bar owns the menubar chrome; the menu roles/rows are the surface.
  const source = [
    await readModule('components/RibbonMenuBar.tsx'),
    await readModule('components/RibbonMenuSurface.tsx'),
  ].join('\n');
  for (const marker of [
    'role="menubar"',
    'role="menu"',
    'role="menuitem"',
    'aria-haspopup="menu"',
    'aria-expanded',
    'aria-disabled',
    'aria-activedescendant',
  ]) {
    assert.ok(source.includes(marker), `expected ${marker}`);
  }
  // The collapsed row keeps the expand affordance at its right end.
  assert.ok(source.includes('icon="chevronDown"'));
  assert.ok(source.includes("t('ribbon.expand')"));
  // Escape is owned in the capture phase, and it restores the trigger's focus.
  assert.ok(source.includes("window.addEventListener('keydown', onKeyDown, true)"), 'Escape must be capture-phase');
  assert.ok(source.includes("case 'Escape'"));
  assert.ok(source.includes('focusTrigger(tabIndex)'), 'closing returns focus to the invoking trigger');
  // Outside press / blur / resize all dismiss.
  assert.ok(source.includes("document.addEventListener('pointerdown', onPointerDown, true)"));
  assert.ok(source.includes("window.addEventListener('blur', dismiss)"));
  assert.ok(source.includes("window.addEventListener('resize', dismiss)"));
  // Multi-level keyboard rules.
  for (const key of ["case 'ArrowDown'", "case 'ArrowUp'", "case 'Home'", "case 'End'", "case 'ArrowRight'", "case 'ArrowLeft'", "case 'Tab'"]) {
    assert.ok(source.includes(key), `expected ${key}`);
  }
});

test('the tab strip and the menubar share one 26px row token', async () => {
  const css = await readCss();
  assert.match(css, /--ribbon-bar-h:\s*26px/, 'the row height is one token');
  assert.match(block(css, '\\.ribbon__tabs'), /height:\s*var\(--ribbon-bar-h\)/);
  assert.match(block(css, '\\.ribbon__menubar'), /height:\s*var\(--ribbon-bar-h\)/);
  // Neither row may fall back to a literal height or to the band height.
  assert.doesNotMatch(block(css, '\\.ribbon__tabs'), /height:\s*\d+px/);
  assert.doesNotMatch(block(css, '\\.ribbon__menubar'), /height:\s*\d+px/);
  assert.doesNotMatch(block(css, '\\.ribbon__menubar'), /var\(--ribbon-h\)/);
});
