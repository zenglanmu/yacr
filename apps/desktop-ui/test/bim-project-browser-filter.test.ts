// Project Browser top icon filter row: 2025.2-style category icon buttons on
// the single tree.
//
// Pure-model contracts (button order/labels/icons, group filtering, filter +
// search stacking, single-active toggle back to All) plus source contracts for
// the toolbar markup, pressed state, click wiring, absence of a text tab strip
// and absence of new i18n keys. No React and no DOM are needed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog } from './helpers.ts';
import {
  BROWSER_SECTION_ORDER,
  browserSectionCount,
  buildBrowserTree,
} from '../src/domains/bim/dock-model.ts';
import {
  browserFilterButtons,
  browserTreeForFilter,
  filterBrowserSections,
  nextBrowserFilter,
} from '../src/domains/bim/project-browser-model.ts';

const STATUS = {
  documentLabel: 'Project.rvt',
  layouts: [
    { id: 0, name: 'Level 1', supported: true, reason: null, viewportCount: 1 },
    { id: 1, name: 'A101', supported: true, reason: null, viewportCount: 1 },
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

function fakeTranslate(key, params) {
  const table = {
    'fake.views': 'Views',
    'fake.legends': 'Legends',
    'fake.schedules': 'Schedules',
    'fake.sheets': 'Sheets',
    'fake.families': 'Families',
    'fake.groups': 'Groups',
    'fake.links': 'Links',
    'fake.views.empty': 'No views.',
    'fake.legends.empty': 'No legends.',
    'fake.schedules.empty': 'No schedules.',
    'fake.sheets.empty': 'No sheets.',
    'fake.families.empty': 'No families.',
    'fake.groups.empty': 'No groups.',
    'fake.links.empty': 'No links.',
  };
  let out = table[key] ?? key;
  for (const [name, value] of Object.entries(params ?? {})) {
    out = out.replaceAll(`{${name}}`, String(value));
  }
  return out;
}

const BROWSER_SOURCES = [
  'domains/bim/project-browser.tsx',
  'domains/bim/project-browser-rows.tsx',
  'domains/bim/project-browser-model.ts',
  'domains/bim/dock-model.ts',
];

test('filter buttons are All plus the seven groups in canonical order', async () => {
  assert.deepEqual(
    browserFilterButtons.map(button => button.filter),
    ['all', 'views', 'legends', 'schedules', 'sheets', 'families', 'groups', 'links'],
  );
  assert.deepEqual(
    browserFilterButtons.slice(1).map(button => button.filter),
    [...BROWSER_SECTION_ORDER],
  );
  assert.equal(
    new Set(browserFilterButtons.map(button => button.filter)).size,
    browserFilterButtons.length,
    'no duplicate filter values',
  );

  // Category buttons reuse the root group's title key; All reuses the dock's
  // existing All label (kept after the text tab strip was removed).
  const tree = buildBrowserTree(STATUS);
  const byKey = new Map(tree.map(section => [section.key, section]));
  for (const button of browserFilterButtons) {
    if (button.filter === 'all') {
      assert.equal(button.labelKey, 'bim.dock.tabs.all');
    } else {
      assert.equal(button.labelKey, byKey.get(button.filter)?.titleKey);
      assert.equal(button.labelKey.startsWith('bim.dock.tree.'), true);
    }
  }

  const icons = await readFile(
    new URL('../src/icons.tsx', import.meta.url),
    'utf8',
  );
  for (const button of browserFilterButtons) {
    assert.ok(
      new RegExp(`^  ${button.icon}:`, 'm').test(icons),
      `${button.filter} reuses the existing icon ${button.icon}`,
    );
  }

  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const button of browserFilterButtons) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[button.labelKey], 'string',
        `${locale} missing ${button.labelKey}`);
      assert.ok(catalog[button.labelKey].trim().length > 0, button.labelKey);
      assert.equal(/Revit/i.test(catalog[button.labelKey]), false,
        `no product name in ${button.labelKey}`);
    }
  }
});

test('a concrete filter keeps only that root group with its real count', () => {
  const tree = buildBrowserTree(STATUS);
  const counts = Object.fromEntries(
    tree.map(section => [section.key, browserSectionCount(section)]),
  );

  const all = browserTreeForFilter(tree, 'all', '', fakeTranslate);
  assert.deepEqual(all.map(section => section.key), [...BROWSER_SECTION_ORDER]);
  assert.deepEqual(all.map(section => browserSectionCount(section)), tree.map(browserSectionCount));

  for (const key of BROWSER_SECTION_ORDER) {
    const filtered = browserTreeForFilter(tree, key, '', fakeTranslate);
    assert.deepEqual(filtered.map(section => section.key), [key], `only ${key}`);
    assert.equal(browserSectionCount(filtered[0]), counts[key], `${key} keeps its real count`);
    assert.deepEqual(
      filtered[0].nodes,
      tree.find(section => section.key === key)?.nodes,
      `${key} rows are untouched by the filter`,
    );
  }

  // Legends has no host rows but stays present with its empty sentence.
  const legends = browserTreeForFilter(tree, 'legends', '', fakeTranslate);
  assert.deepEqual(legends.map(section => section.key), ['legends']);
  assert.equal(legends[0].nodes.length, 0);

  // The helper also canonicalizes shuffled input.
  const shuffled = [...tree].reverse();
  assert.deepEqual(
    filterBrowserSections(shuffled, 'all').map(section => section.key),
    [...BROWSER_SECTION_ORDER],
  );
  assert.deepEqual(filterBrowserSections(shuffled, 'sheets').map(section => section.key), ['sheets']);
  assert.deepEqual(filterBrowserSections(shuffled, 'links').map(section => section.key), ['links']);
});

test('search stacks on the filter: filter first, then match within kept groups', () => {
  const tree = buildBrowserTree(STATUS);

  // A query for a link row works under All and under the Links filter...
  const byLink = browserTreeForFilter(tree, 'links', 'base', fakeTranslate);
  assert.deepEqual(byLink.map(section => section.key), ['links']);
  assert.deepEqual(byLink[0].nodes.map(node => node.label), ['Base.rvt']);
  assert.deepEqual(
    browserTreeForFilter(tree, 'all', 'base', fakeTranslate).map(section => section.key),
    ['links'],
  );
  // ...but the same query under another category filter yields no group.
  assert.deepEqual(browserTreeForFilter(tree, 'views', 'base', fakeTranslate), []);

  // A query matching Views and Sheets is narrowed to the active category.
  assert.deepEqual(
    browserTreeForFilter(tree, 'all', 'a101', fakeTranslate).map(section => section.key),
    ['views', 'sheets'],
  );
  const onlySheets = browserTreeForFilter(tree, 'sheets', 'a101', fakeTranslate);
  assert.deepEqual(onlySheets.map(section => section.key), ['sheets']);
  assert.deepEqual(onlySheets[0].nodes.map(node => node.label), ['A101']);

  // Filter + miss is an empty tree (the body shows the existing no-match text).
  assert.deepEqual(browserTreeForFilter(tree, 'links', 'a101', fakeTranslate), []);
  assert.deepEqual(browserTreeForFilter(tree, 'legends', 'legend', fakeTranslate), []);

  // A whitespace query behaves like an empty one: the filtered group stays.
  assert.deepEqual(
    browserTreeForFilter(tree, 'groups', '   ', fakeTranslate).map(section => section.key),
    ['groups'],
  );
});

test('clicking the active category returns to All; All always selects All', () => {
  assert.equal(nextBrowserFilter('all', 'all'), 'all');
  assert.equal(nextBrowserFilter('all', 'views'), 'views');
  assert.equal(nextBrowserFilter('views', 'views'), 'all');
  assert.equal(nextBrowserFilter('views', 'sheets'), 'sheets');
  assert.equal(nextBrowserFilter('sheets', 'all'), 'all');
  assert.equal(nextBrowserFilter('links', 'links'), 'all');
});

test('the browser renders the toolbar between the search field and the tree', async () => {
  const body = await readFile(
    new URL('../src/domains/bim/project-browser.tsx', import.meta.url),
    'utf8',
  );
  const rows = await readFile(
    new URL('../src/domains/bim/project-browser-rows.tsx', import.meta.url),
    'utf8',
  );
  const css = await readFile(
    new URL('../src/domains/bim/dock.css', import.meta.url),
    'utf8',
  );

  const searchAt = body.indexOf('className="bim-dock__search"');
  const filterAt = body.indexOf('<BrowserFilterBar');
  const treeAt = body.indexOf('className="bim-dock__tree"');
  assert.ok(searchAt >= 0, 'search field exists');
  assert.ok(filterAt > searchAt, 'filter row sits below the search field');
  assert.ok(treeAt > filterAt, 'filter row sits above the tree');

  for (const marker of [
    "const [filter, setFilter] = useState<BrowserFilter>('all')",
    'browserTreeForFilter(sections, filter, query, t)',
    'nextBrowserFilter(current, clicked)',
    'setActiveKey(null)',
    '<BrowserFilterBar filter={filter} onSelect={selectFilter} />',
  ]) {
    assert.ok(body.includes(marker), `browser body keeps ${marker}`);
  }
  for (const marker of [
    'role="toolbar"',
    'className="bim-dock__filters"',
    "aria-label={t('bim.panel.project_browser')}",
    'browserFilterButtons.map',
    'aria-pressed={active}',
    'aria-label={label}',
    'title={label}',
    '<Icon name={button.icon}',
    "['bim-dock__filter-button', active ? 'is-active' : ''].filter(Boolean).join(' ')",
    'onClick={() => onSelect(button.filter)}',
  ]) {
    assert.ok(rows.includes(marker), `filter bar keeps ${marker}`);
  }
  for (const marker of [
    '.bim-dock__filters',
    '.bim-dock__filter-button',
    '.bim-dock__filter-button.is-active',
  ]) {
    assert.ok(css.includes(marker), `filter styles keep ${marker}`);
  }
});

test('the filter row does not resurrect the text tab strip', async () => {
  const body = await readFile(
    new URL('../src/domains/bim/project-browser.tsx', import.meta.url),
    'utf8',
  );
  const rows = await readFile(
    new URL('../src/domains/bim/project-browser-rows.tsx', import.meta.url),
    'utf8',
  );
  const model = await readFile(
    new URL('../src/domains/bim/project-browser-model.ts', import.meta.url),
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
    'BROWSER_TABS',
    'DEFAULT_BROWSER_TAB',
    'browserSectionsForView',
    'setTab(',
    'selectTab',
    'bim-dock__tabs',
  ]) {
    assert.equal(body.includes(forbidden), false, `browser body has no ${forbidden}`);
  }
  assert.equal(css.includes('.bim-dock__tab'), false, 'no tab styles were added');
  for (const source of [body, rows, model]) {
    // The one reused old key is the existing All label (`bim.dock.tabs.all`);
    // every other tab key stays absent.
    assert.equal(
      source.replaceAll('bim.dock.tabs.all', '').includes('bim.dock.tabs.'),
      false,
      'only the reused All label remains from the old tab namespace',
    );
    assert.equal(source.includes('bim-dock__tabs'), false);
  }
});

test('the browser adds no new i18n key, no product name and no hard-coded CJK', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const path of BROWSER_SOURCES) {
    const source = await readFile(new URL(`../src/${path}`, import.meta.url), 'utf8');
    assert.equal(/Revit/i.test(source), false, `${path} has no product name`);
    assert.equal(/[\u4e00-\u9fff]/u.test(source), false, `${path} has no hard-coded CJK`);
    for (const match of source.matchAll(/'((?:bim\.(?:dock|panel))\.[a-z0-9_.]+)'/g)) {
      const key = match[1];
      assert.equal(typeof zh[key], 'string', `${path} uses a key absent from zh-CN: ${key}`);
      assert.equal(typeof en[key], 'string', `${path} uses a key absent from en: ${key}`);
    }
  }
  // The All button reuses the existing label instead of a filter-specific key.
  assert.equal(typeof zh['bim.dock.tabs.all'], 'string');
  assert.equal(typeof en['bim.dock.tabs.all'], 'string');
});
