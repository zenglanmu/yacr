// Project Browser single-tree structure contracts.
//
// The browser is one tree: canonical root groups with counts, expand/collapse
// and icons, a search field above it and no text tab strip. These tests pin
// the pure ordering/count/filter helpers, the accessibility and selection
// wiring in the source and the icon resolution without rendering React.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog } from './helpers.ts';
import {
  BROWSER_SECTION_ORDER,
  browserSectionCount,
  browserTreeForQuery,
  buildBrowserTree,
  sortBrowserSections,
} from '../src/domains/bim/dock-model.ts';
import {
  browserNodeOpen,
  browserSectionOpen,
  browserVisibleNodeCount,
  flattenVisibleRows,
} from '../src/domains/bim/project-browser-model.ts';

const STATUS = {
  documentLabel: 'Project.rvt',
  layouts: [
    { id: 0, name: 'Level 1', supported: true, reason: null, viewportCount: 1 },
  ],
  blocks: [{ name: 'Door', memberCount: 4, basePoint: null }],
  groups: [
    {
      name: 'Walls',
      memberCount: 1,
      members: [{ entityId: '10', instancePath: [] }],
    },
  ],
  references: [
    {
      name: 'Base.rvt',
      path: '/models/base.rvt',
      resolvedPath: null,
      status: 'loaded',
      reason: null,
      overlay: false,
      depth: 0,
    },
  ],
  views: [{ name: 'Front', is3d: true, space: 'model' }],
  sourceSurfaces: [
    {
      id: 20,
      kind: 'sheet',
      name: 'Mechanical',
      number: 'M100',
      parent: null,
      class: 'DBViewSheet',
      is3d: null,
      hasCamera: false,
      source: 'rvt',
      restore: null,
      hasView: false,
    },
  ],
};

const SOURCE_FILES = [
  'domains/bim/project-browser.tsx',
  'domains/bim/project-browser-rows.tsx',
  'domains/bim/project-browser-model.ts',
  'domains/bim/dock-model.ts',
];

test('the root groups are ordered and counted from the host rows', () => {
  const tree = buildBrowserTree(STATUS);
  assert.deepEqual(tree.map(section => section.key), [...BROWSER_SECTION_ORDER]);
  assert.deepEqual(
    tree.map(section => [section.key, browserSectionCount(section)]),
    [
      ['views', 3],
      ['legends', 0],
      ['schedules', 1],
      ['sheets', 2],
      ['families', 1],
      ['groups', 1],
      ['links', 1],
    ],
  );
  for (const section of tree) {
    assert.ok(section.titleKey.startsWith('bim.dock.tree.'), `${section.key} title key`);
    assert.ok(section.emptyKey.startsWith('bim.dock.tree.'), `${section.key} empty key`);
    assert.equal(browserSectionCount(section), section.nodes.length);
  }
});

test('sortBrowserSections restores the canonical order and keeps unknown groups last', () => {
  const tree = buildBrowserTree(STATUS);
  const shuffled = [...tree].reverse();
  assert.deepEqual(
    sortBrowserSections(shuffled).map(section => section.key),
    [...BROWSER_SECTION_ORDER],
  );
  const custom = {
    key: 'custom',
    titleKey: 'x',
    emptyKey: 'x.empty',
    nodes: [],
  };
  assert.deepEqual(
    sortBrowserSections([custom, ...shuffled]).map(section => section.key),
    [...BROWSER_SECTION_ORDER, 'custom'],
  );
  assert.equal(shuffled[0].key, 'links', 'the input order is not mutated');
});

test('browserTreeForQuery filters every group and keeps the canonical order', () => {
  const tree = buildBrowserTree(STATUS);
  const shuffled = [...tree].reverse();
  const found = browserTreeForQuery(shuffled, 'mechanical');
  assert.deepEqual(found.map(section => section.key), ['sheets']);
  assert.deepEqual(found[0].nodes.map(node => node.label), ['M100 · Mechanical']);
  assert.deepEqual(browserTreeForQuery(shuffled, 'BASE').map(section => section.key), ['links']);
  assert.deepEqual(browserTreeForQuery(shuffled, 'not-present'), []);
  assert.deepEqual(
    browserTreeForQuery(shuffled, '   ').map(section => section.key),
    [...BROWSER_SECTION_ORDER],
  );
});

test('the source renders one tree: no text tab strip and the search field above it', async () => {
  const body = await readFile(
    new URL('../src/domains/bim/project-browser.tsx', import.meta.url),
    'utf8',
  );
  const css = await readFile(
    new URL('../src/domains/bim/dock.css', import.meta.url),
    'utf8',
  );
  for (const forbidden of [
    'role="tablist"',
    'role="tab"',
    'role="tabpanel"',
    'aria-selected={entry.id === tab}',
    'BROWSER_TABS',
    'DEFAULT_BROWSER_TAB',
    'browserSectionsForView',
    'sectionsForTab',
    'bim-dock__tabs',
    'setTab(',
    'selectTab',
    'bim.dock.tabs.',
  ]) {
    assert.equal(body.includes(forbidden), false, `old tab strip remains: ${forbidden}`);
  }
  assert.equal(css.includes('.bim-dock__tab'), false, 'old tab styles remain');
  assert.equal(css.includes('.bim-dock__tabs'), false);
  assert.equal(css.includes('.bim-dock__panel'), false);
  const searchAt = body.indexOf('className="bim-dock__search"');
  const treeAt = body.indexOf('className="bim-dock__tree"');
  assert.ok(searchAt >= 0, 'search field exists');
  assert.ok(treeAt > searchAt, 'the search field sits above the tree');
  assert.ok(body.includes('type="search"'));
  assert.ok(body.includes('aria-controls="bim-pb-tree"'));
  assert.ok(body.includes('id="bim-pb-tree"'));
});

test('tree rows expose treeitem roles, group expansion and selection callbacks', async () => {
  const body = await readFile(
    new URL('../src/domains/bim/project-browser.tsx', import.meta.url),
    'utf8',
  );
  const rows = await readFile(
    new URL('../src/domains/bim/project-browser-rows.tsx', import.meta.url),
    'utf8',
  );
  for (const marker of [
    'role="tree"',
    'aria-label={t(\'bim.panel.project_browser\')}',
    'aria-activedescendant={activeId}',
    'tabIndex={0}',
    'aria-live="polite"',
    'role="status"',
    'role="menu"',
  ]) {
    assert.ok(body.includes(marker), `browser body keeps ${marker}`);
  }
  for (const marker of [
    'role="treeitem"',
    'aria-level={1}',
    'aria-level={depth + 1}',
    'aria-expanded={open}',
    'aria-expanded={hasChildren ? open : undefined}',
    'aria-selected={active}',
    'role="group"',
    'bim-dock__group-row',
    'bim-dock__group-line',
    'bim-dock__group-name',
    'bim-dock__group-count',
    'bim-dock__node-line',
    'bim-dock__chevron',
    'onToggleSection(section.key)',
    'onToggle={onToggleNode}',
    'onActivate(node)',
    'onMenuSection',
    'browserSectionCount(section)',
    't(section.titleKey)',
    't(section.emptyKey)',
    'splitBrowserHighlight(text, query)',
  ]) {
    assert.ok(rows.includes(marker), `rows keep ${marker}`);
  }
  for (const marker of [
    'shell.runCommand(node.command)',
    'shell.runAction(BIM_ACTION)',
    "focusTrayPanel('bim.schedule_view')",
    'selectBimFamilyType(invoke, node.bimTypeId)',
    'selectBimEntities(invoke, ids)',
    'const [collapsedSections, setCollapsedSections] = useState',
    'const [expandedNodes, setExpandedNodes] = useState',
    'const toggleSection = (key: string) => {',
    'const toggleNode = (key: string) => {',
    "row.kind === 'group'",
    'toggleSection(row.section.key)',
    'activate(row.node)',
  ]) {
    assert.ok(body.includes(marker), `browser body keeps ${marker}`);
  }
  assert.equal(body.includes('localStorage'), false, 'expansion is session-local');
  assert.equal(rows.includes('localStorage'), false);
});

test('group rows participate in visible-row flattening, expansion and keyboard order', () => {
  const sections = [
    {
      key: 'views',
      titleKey: 'fake.views',
      emptyKey: 'fake.views.empty',
      nodes: [
        {
          key: 'view:a',
          kind: 'view',
          label: 'Plan A',
          children: [{ key: 'view:a:child', kind: 'view', label: 'Plan Child' }],
        },
      ],
    },
    {
      key: 'legends',
      titleKey: 'fake.legends',
      emptyKey: 'fake.legends.empty',
      nodes: [],
    },
  ];
  const collapsed = flattenVisibleRows(sections, new Set(), new Set(), false);
  assert.deepEqual(collapsed.map(row => [row.kind, row.key, row.depth]), [
    ['group', 'views', 0],
    ['node', 'view:a', 1],
    ['group', 'legends', 0],
  ]);
  assert.equal(browserVisibleNodeCount(collapsed), 1);

  const closed = flattenVisibleRows(sections, new Set(['views']), new Set(), false);
  assert.deepEqual(closed.map(row => row.key), ['views', 'legends'],
    'a collapsed group keeps its header and hides its item rows');

  const expanded = flattenVisibleRows(sections, new Set(), new Set(['view:a']), false);
  assert.deepEqual(expanded.map(row => [row.key, row.depth]), [
    ['views', 0],
    ['view:a', 1],
    ['view:a:child', 2],
    ['legends', 0],
  ]);

  const searching = flattenVisibleRows(sections, new Set(['views']), new Set(), true);
  assert.deepEqual(searching.map(row => row.key), [
    'views', 'view:a', 'view:a:child', 'legends',
  ]);
  assert.equal(browserSectionOpen('views', new Set(['views']), true), true);
  assert.equal(browserSectionOpen('views', new Set(['views']), false), false);
  assert.equal(browserNodeOpen(sections[0].nodes[0], new Set(), true), true);
  assert.equal(browserNodeOpen(sections[0].nodes[0], new Set(), false), false);
});

test('tree icons resolve to existing icon names for every group and row kind', async () => {
  const rows = await readFile(
    new URL('../src/domains/bim/project-browser-rows.tsx', import.meta.url),
    'utf8',
  );
  const icons = await readFile(
    new URL('../src/icons.tsx', import.meta.url),
    'utf8',
  );
  const sectionIcons = {
    views: 'view',
    legends: 'bimColorScheme',
    schedules: 'properties',
    sheets: 'drawing',
    families: 'layers',
    groups: 'bim',
    links: 'bimLinkIfc',
  };
  for (const [key, icon] of Object.entries(sectionIcons)) {
    assert.ok(rows.includes(`case '${key}': return '${icon}';`), `section ${key} -> ${icon}`);
    assert.ok(new RegExp(`^  ${icon}:`, 'm').test(icons), `${icon} is an existing icon`);
  }
  const nodeIcons = {
    model: 'view',
    view: 'view',
    layout: 'drawing',
    family: 'layers',
    group: 'bim',
    member: 'dot',
    link: 'bimLinkIfc',
    schedule: 'properties',
    source: 'reference',
  };
  for (const [kind, icon] of Object.entries(nodeIcons)) {
    assert.ok(rows.includes(`case '${kind}': return '${icon}';`), `node ${kind} -> ${icon}`);
    assert.ok(new RegExp(`^  ${icon}:`, 'm').test(icons), `${icon} is an existing icon`);
  }
  assert.ok(rows.includes("name={open ? 'chevronDown' : 'chevronRight'}"));
  assert.ok(rows.includes('<Icon'));
});

test('the browser sources carry no product name and no hard-coded CJK text', async () => {
  for (const path of SOURCE_FILES) {
    const source = await readFile(new URL(`../src/${path}`, import.meta.url), 'utf8');
    assert.equal(/Revit/i.test(source), false, `${path} has no product name`);
    assert.equal(/[\u4e00-\u9fff]/u.test(source), false, `${path} has no hard-coded CJK`);
    // The top filter row reuses the existing All label (`bim.dock.tabs.all`);
    // no other old tab key may return to the browser sources.
    assert.equal(
      source.replaceAll('bim.dock.tabs.all', '').includes('bim.dock.tabs.'),
      false,
      `${path} uses no old tab keys`,
    );
  }
});

test('every root group title and empty sentence resolves in both catalogs', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const tree = buildBrowserTree(STATUS);
  for (const section of tree) {
    for (const key of [section.titleKey, section.emptyKey]) {
      assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
      assert.equal(typeof en[key], 'string', `en missing ${key}`);
      assert.ok(zh[key].trim().length > 0, key);
      assert.ok(en[key].trim().length > 0, key);
      assert.equal(/Revit/i.test(zh[key]), false, `no product name in ${key}`);
      assert.equal(/Revit/i.test(en[key]), false, `no product name in ${key}`);
    }
  }
  assert.equal(Object.keys(zh).length, Object.keys(en).length, 'both catalogs stay in step');
});
