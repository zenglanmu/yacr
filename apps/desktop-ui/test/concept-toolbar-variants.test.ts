// Round 123: the Getting Started toolbar's real split-button dropdowns and the
// official Chinese/English tool, menu and panel terminology.
//
// The data side is the shipped toolbar model: only tools with commands the host
// already admits get a `variants` list, and each row is admitted by the same
// `admitCommandText` funnel the button click uses. The renderer side is checked
// as source (the repository convention for .tsx): the menu is a fixed overlay
// placed with `placeContextMenu`, moves over enabled rows with the shared
// `nextEnabledIndex`/`edgeEnabledIndex`, closes on Escape, and dispatches via
// `runItem` — never a direct invoke and never a second `canCommand` gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readCss, readModule } from './helpers.ts';
import {
  CONCEPT_TOOLBAR,
  CONCEPT_TOP_TOOLBAR,
} from '../src/domains/concept/toolbar.ts';
import {
  SECTION_PLANE_ITEM,
  SECTION_PLANE_VARIANTS,
} from '../src/domains/concept/section-menu.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { nextEnabledIndex, edgeEnabledIndex } from '../src/commands/context-menu.ts';

setCommandCatalog(HOST_NAMES);

const LOADED = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 3, empty: false, rows: [], mixedKeys: [] },
};

const TOP_ITEMS = CONCEPT_TOP_TOOLBAR.flatMap(group => [...group.items]);
const TOOL_ITEMS = CONCEPT_TOOLBAR.flatMap(group => [...group.items]);

function topItem(id) {
  const item = TOP_ITEMS.find(entry => entry.id === id);
  assert.ok(item, `missing top-bar item ${id}`);
  return item;
}

function toolItem(id) {
  const item = TOOL_ITEMS.find(entry => entry.id === id);
  assert.ok(item, `missing toolbar item ${id}`);
  return item;
}

function variantsOf(id) {
  const item = topItem(id);
  assert.ok(Array.isArray(item.variants) && item.variants.length > 0, `${id} must have a real variant list`);
  return item.variants;
}

function rule(css, selector) {
  const at = css.indexOf(`${selector} {`);
  assert.ok(at !== -1, `expected a rule for ${selector}`);
  const end = css.indexOf('}', at);
  assert.ok(end !== -1, `unterminated rule for ${selector}`);
  return css.slice(at + selector.length, end);
}

test('only the official Getting Started top-bar splits carry variants, and every row is a real command', () => {
  assert.deepEqual(
    variantsOf('LINE').map(row => [row.id, row.command]),
    [['LINE', 'LINE'], ['FREEHAND', 'SKETCH']],
  );
  assert.deepEqual(
    variantsOf('ARC').map(row => [row.id, row.command]),
    [['ARC', 'ARC'], ['ARC2POINT', 'ARC2POINT'], ['ARC3POINT', 'ARC'], ['PIE', 'PIE']],
  );
  assert.deepEqual(
    variantsOf('RECTANG').map(row => [row.id, row.command]),
    [['RECTANG', 'RECTANG'], ['RECTANGROTATED', 'RECTANGROTATED']],
  );
  // Select has no Lasso in this build, so it has no dropdown; the other
  // Getting Started buttons have no official split either (Eraser, Push/Pull,
  // navigation). The filter must not invent a caret for them.
  for (const id of [
    'concept.select', 'ERASE', 'PRESSPULL', 'OFFSET', 'MOVE', 'ROTATE',
    'SCALE', 'MIRROR', 'DIST', 'MATERIALS', 'ORBIT', 'PAN', 'ZOOMIN',
    'ZOOMOUT', 'ZOOM WINDOW', 'FIT',
  ]) {
    assert.equal(topItem(id).variants, undefined, `${id} must not show a dead caret`);
  }
  // Every split is the registered toolbar row itself, so the top bar is still
  // one presentation order over the left column rows (identity, not a copy).
  for (const id of ['LINE', 'ARC', 'RECTANG']) {
    assert.ok(TOOL_ITEMS.includes(topItem(id)), `${id} must be the registered toolbar item`);
  }
  // In the left column the one extra split is Section Plane, which reuses the
  // View submenu variants instead of inventing a Getting Started dropdown.
  const columnSplits = [...new Set(
    TOOL_ITEMS
      .filter(item => item.variants?.length && !TOP_ITEMS.includes(item))
      .map(item => item.id),
  )];
  assert.deepEqual(columnSplits, ['SECTIONPLANES']);
});

test('every variant row carries exactly one admitted token; Getting Started splits repeat the main button first', () => {
  const knownCommands = new Set(['SKETCH', 'ARC2POINT', 'RECTANGROTATED', 'PIE']);
  const local = new Set(LOCAL_CHROME_COMMANDS);
  const actions = new Set(Object.values(SHELL_ACTIONS));
  const splitParents = ['LINE', 'ARC', 'RECTANG'];
  const allWithVariants = [
    ...TOP_ITEMS.filter(item => item.variants?.length),
    ...TOOL_ITEMS.filter(item => item.variants?.length),
  ];
  for (const parent of allWithVariants) {
    if (splitParents.includes(parent.id)) {
      const first = parent.variants[0];
      assert.equal(first.command, parent.command, `${parent.id}: first row must repeat the main action`);
    }
    for (const variant of parent.variants) {
      assert.equal(variant.pendingKey, undefined, `${parent.id}/${variant.id} must not be pending`);
      const tokens = [
        typeof variant.command === 'string' ? variant.command : null,
        typeof variant.standardView === 'string' ? variant.standardView : null,
        typeof variant.action === 'string' ? variant.action : null,
      ].filter(value => value !== null);
      assert.equal(tokens.length, 1, `${parent.id}/${variant.id} must carry one dispatch token`);
      if (typeof variant.command === 'string') {
        const admitted = admitCommandText(variant.command, { status: LOADED });
        assert.equal(admitted.kind, 'admitted', `${parent.id}/${variant.id}: ${variant.command} is refused`);
        assert.equal(admitted.command, variant.command);
        if (!knownCommands.has(variant.command)) {
          assert.ok(
            local.has(variant.command) || variant.command === 'LINE' || variant.command === 'ARC'
              || variant.command === 'RECTANG' || variant.command === 'CIRCLE'
              || variant.command === 'CIRCLE 2P' || variant.command === 'CIRCLE 3P'
              || variant.command === 'CIRCLE D' || variant.command === 'POLYGON'
              || variant.command === 'POLYGON CIRCUMSCRIBED'
              || SECTION_PLANE_VARIANTS.some(row => row.command === variant.command),
            `${parent.id}/${variant.id}: unexpected command ${variant.command}`,
          );
        }
      }
      if (typeof variant.action === 'string') {
        assert.ok(actions.has(variant.action), `${parent.id}/${variant.id}: unknown action ${variant.action}`);
      }
    }
  }
  // Section Plane is the one non-Getting-Started split in the column: the
  // parent keeps the bare toggle and the rows are the shared View submenu
  // variants, including the Set dialog action.
  const section = toolItem('SECTIONPLANES');
  assert.equal(section, SECTION_PLANE_ITEM);
  assert.equal(section.command, 'SECTIONPLANE');
  assert.equal(section.variants, SECTION_PLANE_VARIANTS);
  assert.notEqual(
    section.variants[0].command,
    section.command,
    'the parent toggle stays its own real command instead of being repeated as a variant',
  );
  assert.deepEqual(
    section.variants.map(variant => variant.command ?? variant.action),
    [
      'SECTIONPLANE ON',
      'SECTIONPLANE OFF',
      'SECTIONPLANE TOGGLE',
      'SECTIONPLANE LIST',
      'SECTIONPLANE CLEAR',
      SHELL_ACTIONS.conceptSectionPlane,
    ],
  );
  // Circle and Polygon stay single-command tools here: their shared AutoCAD
  // 2P/3P/D split buttons are not SketchUp toolbar variants.
  assert.equal(TOOL_ITEMS.find(item => item.id === 'CIRCLE')?.variants, undefined);
  assert.equal(TOOL_ITEMS.find(item => item.id === 'POLYGON')?.variants, undefined);
});

test('the variant menu is keyboard operable and dispatches through runItem', async () => {
  const source = await readModule('domains/concept/ConceptToolVariantMenu.tsx');
  assert.match(source, /import \{ itemEnabled, runItem, unavailable \} from '\.\.\/\.\.\/components\/Ribbon\.tsx';/);
  assert.match(source, /itemEnabled\(shell, variant\)/);
  assert.match(source, /runItem\(shell, variant\)/);
  assert.match(source, /placeContextMenu\(/);
  assert.match(source, /nextEnabledIndex\(rows, activeIndex/);
  assert.match(source, /edgeEnabledIndex\(rows, /);
  assert.match(source, /const variants = item\.variants \?\? \[\];/);
  assert.match(source, /role="menu"/);
  assert.match(source, /role="menuitem"/);
  assert.match(source, /aria-haspopup="menu"/);
  assert.match(source, /aria-expanded=\{open\}/);
  assert.match(source, /aria-activedescendant=/);
  assert.match(source, /event\.key === 'Escape'/);
  assert.match(source, /event\.key === 'ArrowDown' \|\| event\.key === 'ArrowUp'/);
  assert.match(source, /event\.key === 'Enter' \|\| event\.key === ' '/);
  assert.match(source, /document\.addEventListener\('pointerdown'/);
  assert.match(source, /window\.addEventListener\('blur'/);
  assert.match(source, /window\.addEventListener\('resize'/);
  assert.match(source, /disabled=\{!enabled\}/);
  assert.equal(source.includes('invoke('), false, 'variant rows must not call invoke directly');
  assert.equal(source.includes('canCommand('), false, 'the variant menu must not re-derive admission');
  assert.equal(source.includes('command.badge.unwired'), false, 'no developer badge in the concept menu');

  // The shared movement helper skips disabled rows and wraps at both ends.
  const rows = [{ enabled: true }, { enabled: false }, { enabled: true }, { enabled: true }];
  assert.equal(nextEnabledIndex(rows, -1, 1), 0);
  assert.equal(nextEnabledIndex(rows, -1, -1), 3);
  assert.equal(nextEnabledIndex(rows, 0, 1), 2);
  assert.equal(nextEnabledIndex(rows, 2, 1), 3);
  assert.equal(nextEnabledIndex(rows, 3, 1), 0);
  assert.equal(nextEnabledIndex(rows, 0, -1), 3);
  assert.equal(edgeEnabledIndex(rows, 'first'), 0);
  assert.equal(edgeEnabledIndex(rows, 'last'), 3);
  assert.equal(nextEnabledIndex([{ enabled: false }], -1, 1), -1);
});

test('top bar and left column render a caret only when the item has variants', async () => {
  const top = await readModule('domains/concept/ConceptTopToolbar.tsx');
  assert.match(top, /import \{ ConceptVariantButton \} from '\.\/ConceptToolVariantMenu\.tsx';/);
  assert.match(top, /const hasVariants = Boolean\(item\.variants\?\.length\);/);
  assert.match(top, /hasVariants \? \(/);
  assert.match(top, /<ConceptVariantButton item=\{item\} className="concept-topbar__caret" iconSize=\{10\} tooltips=\{tooltips\} \/>/);
  assert.match(top, /itemEnabled\(shell, item\)/);
  assert.match(top, /runItem\(shell, item\)/);

  const left = await readModule('domains/ui/DomainToolbar.tsx');
  assert.match(left, /import \{ ConceptVariantButton \} from '\.\.\/concept\/ConceptToolVariantMenu\.tsx';/);
  assert.match(left, /const hasVariants = Boolean\(item\.variants\?\.length\);/);
  assert.match(left, /hasVariants \? \(/);
  assert.match(left, /<ConceptVariantButton item=\{item\} className="concept-tool__caret" iconSize=\{8\} tooltips=\{tooltips\} \/>/);
  assert.match(left, /itemEnabled\(shell, item\)/);
  assert.match(left, /runItem\(shell, item\)/);
  assert.equal(left.includes('canCommand('), false, 'the left column keeps the shared admission');
});

test('official toolbar, menu and tray terms are the 2026 Help labels in both catalogs', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const expected = [
    ['concept.toolbar.getting_started', '使用入门', 'Getting Started'],
    ['concept.tool.tape_measure', '卷尺', 'Tape Measure'],
    ['concept.tool.eraser', '橡皮擦', 'Eraser'],
    ['concept.tool.paint_bucket', '颜料桶', 'Paint Bucket'],
    ['concept.tool.orbit', '环绕观察', 'Orbit'],
    ['concept.tool.zoom_extents', '缩放范围', 'Zoom Extents'],
    ['concept.tool.arc_2point', '2 点弧形', '2-Point Arc'],
    ['concept.tool.arc_3point', '3 点弧形', '3-Point Arc'],
    ['concept.tool.rotated_rectangle', '旋转矩形', 'Rotated Rectangle'],
    ['concept.tool.default_tray', '默认面板', 'Default Tray'],
    ['concept.panel.entity_info', '实体信息', 'Entity Info'],
    ['concept.menu.extensions', '扩展程序', 'Extensions'],
    ['concept.section.extensions', '扩展程序', 'Extensions'],
  ];
  for (const [key, zhValue, enValue] of expected) {
    assert.equal(zh[key], zhValue, `zh-CN ${key}`);
    assert.equal(en[key], enValue, `en ${key}`);
  }

  // The top bar shows the tool name, never the internal distance alias.
  const dist = topItem('DIST');
  assert.equal(dist.labelKey, 'concept.tool.tape_measure');
  assert.notEqual(zh[dist.labelKey], zh['measure.kind.distance']);
  assert.equal(topItem('ERASE').labelKey, 'concept.tool.eraser');
  assert.equal(topItem('LINE').labelKey, 'draw.kind.line');
  assert.equal(topItem('ARC').labelKey, 'draw.kind.arc');
  assert.equal(topItem('RECTANG').labelKey, 'draw.kind.rectang');
  assert.equal(topItem('MATERIALS').labelKey, 'concept.tool.paint_bucket');
  assert.equal(topItem('ORBIT').labelKey, 'concept.tool.orbit');
  assert.equal(topItem('ZOOMIN').labelKey, 'concept.tool.zoom_in');
  assert.equal(topItem('ZOOMOUT').labelKey, 'concept.tool.zoom_out');
  assert.equal(topItem('FIT').labelKey, 'concept.tool.zoom_extents');
});

test('variant labels resolve without brand or developer copy', async () => {
  const allWithVariants = [
    ...TOP_ITEMS.filter(item => item.variants?.length),
    ...TOOL_ITEMS.filter(item => item.variants?.length),
  ];
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const parent of allWithVariants) {
      for (const variant of parent.variants) {
        const label = catalog[variant.labelKey];
        assert.ok(label, `${locale} is missing ${variant.labelKey}`);
        assert.doesNotMatch(
          label,
          /SketchUp|Trimble|2026|2027|not implemented|pending|not modeled|未建模|尚未实现|ADR|stub/i,
          `${locale} ${variant.labelKey} leaks brand or developer copy`,
        );
        if (variant.hintKey) assert.ok(catalog[variant.hintKey], `${locale} is missing ${variant.hintKey}`);
      }
    }
  }
});

test('variant caret and menu metrics match the measured reference chrome', async () => {
  const css = await readCss();
  const slot = rule(css, '.concept-topbar__slot');
  assert.match(slot, /position:\s*relative/);
  assert.match(slot, /display:\s*inline-flex/);
  const caret = rule(css, '.concept-topbar__caret');
  assert.match(caret, /width:\s*13px/);
  assert.match(caret, /height:\s*31px/);

  const toolSlot = rule(css, '.concept-tool__slot');
  assert.match(toolSlot, /width:\s*31px/);
  assert.match(toolSlot, /height:\s*31px/);
  const toolCaret = rule(css, '.concept-tool__caret');
  assert.match(toolCaret, /position:\s*absolute/);
  assert.match(toolCaret, /width:\s*12px/);
  assert.match(toolCaret, /height:\s*12px/);

  const menu = rule(css, '.concept-variant-menu');
  assert.match(menu, /position:\s*fixed/);
  assert.match(menu, /z-index:\s*52/);
  assert.match(menu, /min-width:\s*160px/);
  assert.match(menu, /padding:\s*4px/);
  assert.match(menu, /background:\s*#ffffff/);
  assert.match(menu, /border:\s*1px solid #9a9da3/);
  assert.match(menu, /box-shadow:\s*0 6px 18px rgba\(var\(--shadow-rgb\), \.24\)/);
  const row = rule(css, '.concept-variant-menu__item');
  assert.match(row, /min-height:\s*24px/);
  assert.match(row, /padding:\s*3px 8px 3px 10px/);
  assert.match(row, /font-size:\s*12\.5px/);
  assert.match(rule(css, '.concept-variant-menu.is-unplaced'), /visibility:\s*hidden/);

  // New rules use the theme tokens; no bare black shadow or #fff shorthand.
  const start = css.indexOf('.concept-topbar__slot {');
  assert.ok(start > 0);
  const region = css.slice(start);
  assert.equal(/rgba\(0,\s*0,\s*0,/.test(region), false, 'shadows use --shadow-rgb');
  assert.equal(/#fff\b/.test(region), false, 'white stays #ffffff or a token');
});
