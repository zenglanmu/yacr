// BIM Project Browser audit.
//
// The browser is one role=tree over the host's own status rows: seven root
// groups, search/filter, expand/collapse, keyboard navigation, a clamped
// context menu and Ctrl+wheel zoom. This suite pins the audited contract:
// the real row activation targets (named/source views, drawing layouts,
// schedule leaf, family type, group member ids), the document fact that gates
// document-derived rows, the ARIA/title/keyboard wiring, the honest empty and
// missing-status states, the stable keys, the single command/selection seam
// (no status writes, no file I/O, no new catalog key, no hard-coded copy) and
// the scoped CSS conventions (22px touch targets, ellipsis, narrow tray).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  BROWSER_SECTION_ORDER,
  browserSectionCount,
  browserSectionIsEmpty,
  browserTreeForQuery,
  buildBrowserTree,
  referenceStateKey,
} from '../src/domains/bim/dock-model.ts';
import {
  browserEdgeActiveRow,
  browserFilterButtons,
  browserMenuItems,
  browserNodeIsActionable,
  browserNodeOpen,
  browserRowToggleFor,
  browserSectionOpen,
  browserTreeForFilter,
  browserVisibleNodeCount,
  clampMenuPosition,
  collapseAllBrowser,
  expandAllBrowser,
  flattenVisibleRows,
  nextBrowserFilter,
  splitBrowserHighlight,
  stepBrowserActiveRow,
} from '../src/domains/bim/project-browser-model.ts';
import { layoutSpaceCommand } from '../src/layout/layout-tabs.ts';

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:Revit|AutoCAD|YACR|SolidWorks|ArchiCAD)\b/i;
const FILE_IO = /\bfetch\s*\(|\bXMLHttpRequest\b|localStorage|sessionStorage|@tauri-apps|node:fs|\breadFile\b|\bwriteFile\b/;
const STATUS_WRITE = /shell\.status(?:\.[A-Za-z0-9_]+)?\s*(?:=(?!=)|\+\+|--)/;

const SOURCE_FILES = [
  'domains/bim/project-browser.tsx',
  'domains/bim/project-browser-rows.tsx',
  'domains/bim/project-browser-model.ts',
  'domains/bim/dock-model.ts',
];

function fakeTranslate(key, params) {
  let out = key;
  for (const [name, value] of Object.entries(params ?? {})) {
    out = out.replaceAll(`{${name}}`, String(value));
  }
  return out;
}

const RICH_STATUS = {
  documentLabel: 'Project.rvt',
  layouts: [
    { id: 0, name: 'Level 1', supported: true, reason: null, viewportCount: 2 },
    { id: 1, name: 'Unsupported Sheet', supported: false, reason: 'sheet.unsupported', viewportCount: 1 },
  ],
  blocks: [
    { name: 'Door', memberCount: 4, basePoint: null },
    { name: null, memberCount: 1, basePoint: null },
  ],
  groups: [
    {
      name: 'Walls',
      memberCount: 3,
      members: [
        { entityId: '10', instancePath: [] },
        { entityId: '11', instancePath: ['BLOCK'] },
        { entityId: 'not-a-number', instancePath: [] },
      ],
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
    {
      name: 'Gone.rvt',
      path: '/models/gone.rvt',
      resolvedPath: null,
      status: 'browser-unavailable',
      reason: null,
      overlay: false,
      depth: 1,
    },
  ],
  views: [
    { name: 'Front', is3d: true, space: 'model' },
    { name: 'Plan A', is3d: false, space: 'paper' },
  ],
  sourceSurfaces: [
    {
      id: 10,
      kind: 'view',
      name: 'Plan 10',
      number: null,
      parent: null,
      class: 'DBViewPlan',
      is3d: false,
      hasCamera: false,
      source: 'rvt',
      restore: null,
      hasView: true,
    },
    {
      id: 11,
      kind: 'view',
      name: '3D Duct',
      number: null,
      parent: null,
      class: 'DBView3d',
      is3d: true,
      hasCamera: true,
      source: 'rvt',
      restore: 'RVT · 3D Duct',
      hasView: false,
    },
    {
      id: 12,
      kind: 'view',
      name: 'Metadata View',
      number: null,
      parent: null,
      class: 'DBViewDrafting',
      is3d: null,
      hasCamera: false,
      source: 'rvt',
      restore: null,
      hasView: false,
    },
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
    {
      id: 21,
      kind: 'viewport',
      name: 'Viewport 1',
      number: null,
      parent: 20,
      class: 'Viewport',
      is3d: null,
      hasCamera: false,
      source: 'rvt',
      restore: null,
      hasView: false,
    },
  ],
  bimFamilies: [
    {
      name: 'Door Family',
      category: 'Doors',
      source: 'rvt',
      types: [
        {
          id: 'type-1',
          name: '900 mm',
          category: 'Doors',
          class: 'FamilySymbol',
          source: 'rvt',
          instanceCount: 3,
          parameterCount: 2,
          parameters: [],
        },
      ],
    },
  ],
};

function section(tree, key) {
  return tree.find(entry => entry.key === key);
}

function nodeKeys(nodes) {
  const keys = [];
  for (const node of nodes ?? []) {
    keys.push(node.key);
    keys.push(...nodeKeys(node.children));
  }
  return keys;
}

function stripComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');
}

function rulesOf(css) {
  const code = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const rules = [];
  const pattern = /([^{}]+)\{([^{}]*)\}/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    const selectors = match[1].split(',').map(part => part.trim()).filter(Boolean);
    if (selectors.length > 0) rules.push({ selectors, body: match[2] });
  }
  return rules;
}

function declarationsOf(rules, selector) {
  const out = {};
  for (const rule of rules) {
    if (!rule.selectors.includes(selector)) continue;
    for (const part of rule.body.split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).replace(/\s+/g, ' ').trim();
    }
  }
  return out;
}

function px(value) {
  const match = /^(-?[\d.]+)px$/.exec(value ?? '');
  return match === null ? Number.NaN : Number(match[1]);
}

const TREE_SECTIONS = [
  {
    key: 'views',
    titleKey: 'fake.views',
    emptyKey: 'fake.views.empty',
    nodes: [
      { key: 'view:model', kind: 'model', label: 'Model' },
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
  {
    key: 'groups',
    titleKey: 'fake.groups',
    emptyKey: 'fake.groups.empty',
    nodes: [
      {
        key: 'group:1',
        kind: 'group',
        label: 'Walls',
        children: [
          { key: 'group:1:m1', kind: 'member', label: 'Member 1', entityIds: [10] },
          { key: 'group:1:m2', kind: 'member', label: 'Member 2' },
        ],
      },
    ],
  },
];

test('the tree keeps the seven canonical groups, real counts and unique stable keys', () => {
  const tree = buildBrowserTree(RICH_STATUS);
  assert.deepEqual(tree.map(entry => entry.key), [...BROWSER_SECTION_ORDER]);
  assert.deepEqual(
    tree.map(entry => [entry.key, browserSectionCount(entry)]),
    [
      ['views', 8],
      ['legends', 0],
      ['schedules', 1],
      ['sheets', 3],
      ['families', 3],
      ['groups', 1],
      ['links', 2],
    ],
  );
  for (const entry of tree) {
    assert.equal(browserSectionCount(entry), entry.nodes.length);
    assert.ok(entry.titleKey.startsWith('bim.dock.tree.'));
    assert.ok(entry.emptyKey.startsWith('bim.dock.tree.'));
  }
  const keys = [
    ...tree.map(entry => entry.key),
    ...tree.flatMap(entry => nodeKeys(entry.nodes)),
  ];
  assert.equal(new Set(keys).size, keys.length, 'every section and row key is unique');
  assert.ok(keys.every(key => typeof key === 'string' && key.length > 0));
  assert.equal(browserSectionIsEmpty(section(tree, 'legends')), true);
  assert.deepEqual(section(tree, 'legends').nodes, []);
});

test('rows activate only real host targets: views, layouts, schedule, family type and member ids', () => {
  const tree = buildBrowserTree(RICH_STATUS);

  const named = section(tree, 'views').nodes.filter(node => node.kind === 'view');
  assert.deepEqual(named.map(node => node.label), ['Front', 'Plan A']);
  assert.deepEqual(named.map(node => node.command), [
    'VIEW RESTORE Front',
    'VIEW RESTORE Plan A',
  ]);

  const sourceViews = section(tree, 'views').nodes.filter(node => node.key.startsWith('view:source:'));
  assert.deepEqual(sourceViews.map(node => [node.key, node.command]), [
    ['view:source:10', 'VIEWSOURCE 10'],
    ['view:source:11', 'VIEW RESTORE RVT · 3D Duct'],
    ['view:source:12', undefined],
  ]);
  assert.equal(browserNodeIsActionable(sourceViews[0]), true);
  assert.equal(browserNodeIsActionable(sourceViews[1]), true);
  assert.equal(browserNodeIsActionable(sourceViews[2]), false);

  const viewLayouts = section(tree, 'views').nodes.filter(node => node.kind === 'layout');
  assert.deepEqual(viewLayouts.map(node => node.key), ['view:layout:0', 'view:layout:1']);
  assert.equal(viewLayouts[0].command, layoutSpaceCommand(0));
  assert.equal(viewLayouts[0].command, 'SPACE #0');
  assert.equal(viewLayouts[0].metaCount, 2);
  assert.equal(browserNodeIsActionable(viewLayouts[0]), true);
  assert.equal(viewLayouts[1].command, undefined, 'unsupported layout stays informational');
  assert.equal(browserNodeIsActionable(viewLayouts[1]), false);

  const sheetLayouts = section(tree, 'sheets').nodes.filter(node => node.kind === 'layout');
  assert.deepEqual(sheetLayouts.map(node => node.key), ['layout:layout:0', 'layout:layout:1']);
  assert.deepEqual(sheetLayouts.map(node => node.command), ['SPACE #0', undefined]);

  const sourceSheet = section(tree, 'sheets').nodes.find(node => node.key === 'sheet:source:20');
  assert.equal(sourceSheet.label, 'M100 · Mechanical');
  assert.equal(sourceSheet.command, undefined, 'source sheets stay metadata-only');
  assert.deepEqual(sourceSheet.children.map(node => [node.key, node.command]), [
    ['sheet:viewport:21', undefined],
  ]);

  const schedule = section(tree, 'schedules').nodes[0];
  assert.equal(schedule.action, 'bimSchedule');
  assert.equal(browserNodeIsActionable(schedule), true);

  const families = section(tree, 'families').nodes;
  assert.deepEqual(families.map(node => node.key), [
    'family:0:Door',
    'family:1:unnamed',
    'family:bim:rvt:Door Family',
  ]);
  assert.equal(families[1].labelKey, 'bim.dock.tree.unnamed_block');
  assert.equal(families[2].metaCount, 1);
  const type = families[2].children[0];
  assert.equal(type.action, 'bimFamilyType');
  assert.equal(type.bimTypeId, 'type-1');
  assert.equal(browserNodeIsActionable(type), true);

  const group = section(tree, 'groups').nodes[0];
  assert.deepEqual(group.children.map(node => node.key), [
    'group:0:member:0',
    'group:0:member:1',
  ]);
  assert.equal(group.children[0].entityIds[0], 10);
  assert.equal(group.children[1].entityIds, undefined,
    'a block-instance member has no top-level selectable id');
  assert.equal(browserNodeIsActionable(group.children[0]), true);
  assert.equal(browserNodeIsActionable(group.children[1]), false);

  const links = section(tree, 'links').nodes;
  assert.deepEqual(links.map(node => [node.label, node.metaKey]), [
    ['Base.rvt', 'bim.dock.ref.loaded'],
    ['Gone.rvt', 'bim.dock.ref.browser_unavailable'],
  ]);
  assert.equal(browserNodeIsActionable(links[0]), false);
});

test('the document fact gates model/source/schedule rows and missing status stays honest', () => {
  for (const status of [null, undefined, { documentLabel: null }, { documentLabel: '' }]) {
    const tree = buildBrowserTree(status);
    assert.deepEqual(tree.map(entry => entry.key), [...BROWSER_SECTION_ORDER]);
    for (const entry of tree) {
      assert.equal(entry.nodes.length, 0, `${entry.key} has no invented rows`);
      assert.ok(entry.emptyKey.startsWith('bim.dock.tree.'));
    }
  }

  // The shell document fact can be ahead of the host status block (dom-canvas):
  // passing it in still exposes the document-derived rows when the status has
  // no label of its own.
  const opened = buildBrowserTree({ layouts: RICH_STATUS.layouts }, true);
  assert.equal(section(opened, 'views').nodes.some(node => node.key === 'view:model'), true);
  assert.equal(section(opened, 'schedules').nodes.length, 1);
  assert.equal(section(opened, 'views').nodes.some(node => node.key === 'view:layout:0'), true);

  // Conversely an explicit closed document hides every document-derived row
  // even if a stale status block still carries rows.
  const closed = buildBrowserTree(RICH_STATUS, false);
  assert.equal(section(closed, 'views').nodes.some(node => node.key === 'view:model'), false);
  assert.equal(section(closed, 'views').nodes.some(node => node.key === 'view:source:10'), false);
  assert.equal(section(closed, 'sheets').nodes.some(node => node.key === 'sheet:source:20'), false);
  assert.equal(section(closed, 'schedules').nodes.length, 0);
  // Named views and layouts are host rows of their own; they stay visible.
  assert.equal(section(closed, 'views').nodes.some(node => node.key.startsWith('view:named:')), true);
  assert.equal(section(closed, 'views').nodes.some(node => node.key === 'view:layout:0'), true);
});

test('filter and search stack, keep canonical order and preserve expansion state', () => {
  const tree = buildBrowserTree(RICH_STATUS);

  const sheets = browserTreeForFilter(tree, 'sheets', '', fakeTranslate);
  assert.deepEqual(sheets.map(entry => entry.key), ['sheets']);
  assert.equal(browserSectionCount(sheets[0]), 3);
  assert.deepEqual(sheets[0].nodes, section(tree, 'sheets').nodes);

  const viewsLevel = browserTreeForFilter(tree, 'views', 'level', fakeTranslate);
  assert.deepEqual(viewsLevel.map(entry => entry.key), ['views']);
  assert.deepEqual(viewsLevel[0].nodes.map(node => node.key), ['view:layout:0']);

  const namedFront = browserTreeForQuery(tree, 'front', fakeTranslate);
  assert.deepEqual(namedFront.map(entry => entry.key), ['views']);
  assert.deepEqual(namedFront[0].nodes.map(node => node.key), ['view:named:0:Front']);

  const linksBase = browserTreeForFilter(tree, 'links', 'base', fakeTranslate);
  assert.deepEqual(linksBase.map(entry => entry.key), ['links']);
  assert.deepEqual(linksBase[0].nodes.map(node => node.label), ['Base.rvt']);

  const mechanical = browserTreeForQuery(tree, 'mechanical', fakeTranslate);
  assert.deepEqual(mechanical.map(entry => entry.key), ['sheets']);
  assert.deepEqual(mechanical[0].nodes.map(node => node.key), ['sheet:source:20']);

  assert.deepEqual(browserTreeForFilter(tree, 'views', 'mechanical', fakeTranslate), []);
  assert.deepEqual(browserTreeForQuery(tree, 'not-present', fakeTranslate), []);
  assert.deepEqual(
    browserTreeForFilter(tree, 'groups', '   ', fakeTranslate).map(entry => entry.key),
    ['groups'],
  );

  assert.equal(nextBrowserFilter('all', 'all'), 'all');
  assert.equal(nextBrowserFilter('all', 'views'), 'views');
  assert.equal(nextBrowserFilter('views', 'views'), 'all');
  assert.equal(nextBrowserFilter('views', 'sheets'), 'sheets');

  assert.deepEqual(splitBrowserHighlight('A101 Sheet', 'a1'), [
    { text: 'A1', match: true },
    { text: '01 Sheet', match: false },
  ]);
  assert.deepEqual(splitBrowserHighlight('Walls', 'zz'), [{ text: 'Walls', match: false }]);

  // While searching the filtered result is forced open without mutating the
  // stored collapse/expand sets; clearing the query restores them.
  const collapsed = new Set(['views', 'groups']);
  const expanded = new Set(['view:a']);
  const found = browserTreeForFilter(tree, 'all', 'plan a', fakeTranslate);
  const searchRows = flattenVisibleRows(found, collapsed, expanded, true);
  assert.deepEqual(searchRows.map(row => row.key), ['views', 'view:named:1:Plan A']);
  assert.deepEqual([...collapsed], ['views', 'groups']);
  assert.deepEqual([...expanded], ['view:a']);
  assert.equal(
    flattenVisibleRows(tree, collapsed, expanded, false).some(row => row.key === 'view:named:1:Plan A'),
    false,
    'clearing the query restores the stored collapsed section',
  );
  assert.equal(browserSectionOpen('views', collapsed, true), true);
  assert.equal(browserSectionOpen('views', collapsed, false), false);
});

test('Left/Right expand/collapse targets follow the visible hierarchy without mutating sets', () => {
  const rows = flattenVisibleRows(
    TREE_SECTIONS,
    new Set(),
    new Set(['view:a', 'group:1']),
    false,
  );
  assert.deepEqual(rows.map(row => [row.key, row.depth]), [
    ['views', 0],
    ['view:model', 1],
    ['view:a', 1],
    ['view:a:child', 2],
    ['legends', 0],
    ['groups', 0],
    ['group:1', 1],
    ['group:1:m1', 2],
    ['group:1:m2', 2],
  ]);
  assert.equal(browserVisibleNodeCount(rows), 6);

  const views = rows[0];
  const plan = rows[2];
  const leaf = rows[1];
  assert.deepEqual(browserRowToggleFor(views, 'collapse', new Set(), new Set()), {
    kind: 'section',
    key: 'views',
  });
  assert.equal(browserRowToggleFor(views, 'expand', new Set(), new Set()), null);
  assert.deepEqual(browserRowToggleFor(views, 'expand', new Set(['views']), new Set()), {
    kind: 'section',
    key: 'views',
  });
  assert.equal(browserRowToggleFor(views, 'collapse', new Set(['views']), new Set()), null);

  assert.deepEqual(browserRowToggleFor(plan, 'collapse', new Set(), new Set(['view:a'])), {
    kind: 'node',
    key: 'view:a',
  });
  assert.equal(browserRowToggleFor(plan, 'expand', new Set(), new Set(['view:a'])), null);
  assert.deepEqual(browserRowToggleFor(plan, 'expand', new Set(), new Set()), {
    kind: 'node',
    key: 'view:a',
  });
  assert.equal(browserRowToggleFor(plan, 'collapse', new Set(), new Set()), null);
  assert.equal(browserRowToggleFor(leaf, 'expand', new Set(), new Set()), null);
  assert.equal(browserRowToggleFor(leaf, 'collapse', new Set(), new Set()), null);

  const collapsed = new Set(['views']);
  const expanded = new Set(['view:a']);
  assert.deepEqual(browserRowToggleFor(plan, 'expand', collapsed, new Set()), {
    kind: 'node',
    key: 'view:a',
  });
  assert.deepEqual([...collapsed], ['views']);
  assert.deepEqual([...expanded], ['view:a']);

  assert.equal(browserNodeOpen(TREE_SECTIONS[0].nodes[1], new Set(), true), true);
  assert.equal(browserNodeOpen(TREE_SECTIONS[0].nodes[1], new Set(), false), false);

  assert.equal(stepBrowserActiveRow(rows, null, 'down'), 'views');
  assert.equal(stepBrowserActiveRow(rows, null, 'up'), 'group:1:m2');
  assert.equal(stepBrowserActiveRow(rows, 'views', 'down'), 'view:model');
  assert.equal(stepBrowserActiveRow(rows, 'view:model', 'down'), 'view:a');
  assert.equal(stepBrowserActiveRow(rows, 'group:1:m2', 'down'), 'group:1:m2');
  assert.equal(stepBrowserActiveRow(rows, 'missing', 'down'), 'views');
  assert.equal(browserEdgeActiveRow(rows, 'first'), 'views');
  assert.equal(browserEdgeActiveRow(rows, 'last'), 'group:1:m2');
  assert.equal(browserEdgeActiveRow([], 'first'), null);

  const expandedAll = expandAllBrowser(TREE_SECTIONS);
  assert.deepEqual([...expandedAll.collapsedSections], []);
  assert.deepEqual([...expandedAll.expandedNodes].sort(), ['group:1', 'view:a']);
  const collapsedAll = collapseAllBrowser(TREE_SECTIONS);
  assert.deepEqual([...collapsedAll.collapsedSections], ['views', 'legends', 'groups']);
  assert.deepEqual([...collapsedAll.expandedNodes], []);

  assert.deepEqual(browserMenuItems({ kind: 'blank' }, false).map(item => item.id), [
    'expand-all',
    'collapse-all',
  ]);
  assert.deepEqual(browserMenuItems({ kind: 'node', key: 'view:model' }, false).map(item => item.disabled), [
    true,
    true,
    false,
    false,
  ]);
  assert.deepEqual(clampMenuPosition(950, 780, 100, 80, 1000, 800), { x: 900, y: 720 });
});

test('the browser body wires real commands, selection I/O, titles, styling and keyboard navigation', async () => {
  const body = await readModule('domains/bim/project-browser.tsx');
  const rows = await readModule('domains/bim/project-browser-rows.tsx');
  const model = await readModule('domains/bim/project-browser-model.ts');
  const treeModel = await readModule('domains/bim/dock-model.ts');
  const css = await readModule('domains/bim/dock.css');

  // The shell's document fact drives both the hint and the tree gate.
  assert.match(body, /const documentLabel = shell\.documentLabel \?\? null;/);
  assert.match(
    body,
    /buildBrowserTree\(\s*shell\.status as BrowserHostStatus \| null,\s*documentLabel !== null\s*\)/,
  );
  assert.match(body, /t\('bim\.dock\.browser\.no_document'\)/);
  assert.match(body, /t\('bim\.dock\.browser\.no_match'\)/);

  // Every row activation goes through the one existing dispatch/action seam.
  for (const marker of [
    'shell.runCommand(node.command)',
    'shell.runAction(BIM_ACTION)',
    "focusTrayPanel('bim.schedule_view')",
    'selectBimFamilyType(invoke, node.bimTypeId)',
    'selectBimEntities(invoke, ids)',
    'node.entityIds ?? []',
    'node.bimTypeId === undefined',
    'browserNodeIsActionable(row.node)',
    "row.kind === 'group'",
    'toggleSection(row.section.key)',
    'toggleSection(target.key)',
    'toggleNode(target.key)',
    'setSelectError(familySelectErrorText(t, result.reason))',
    'setSelectError(result.reason)',
    'role="alert"',
  ]) {
    assert.ok(body.includes(marker), `body keeps ${marker}`);
  }
  assert.doesNotMatch(body, /invoke\(\s*['"]/, 'no direct IPC call in the browser body');
  assert.equal(body.includes('localStorage'), false);
  assert.equal(rows.includes('localStorage'), false);

  // Keyboard + active row: tree roles, the expand/collapse arrows, scroll-into-
  // view, stale active cleanup, Home/End, search caret safety.
  for (const marker of [
    'role="tree"',
    'aria-activedescendant={activeId}',
    'aria-controls="bim-pb-tree"',
    'id="bim-pb-tree"',
    'tabIndex={0}',
    'role="status"',
    'aria-live="polite"',
    'role="menu"',
    'aria-label={t(\'bim.panel.project_browser\')}',
    'key={section.key}',
  ]) {
    assert.ok(body.includes(marker), `body keeps ${marker}`);
  }
  for (const marker of [
    "event.key === 'ArrowDown'",
    "event.key === 'ArrowUp'",
    "event.key === 'ArrowLeft'",
    "event.key === 'ArrowRight'",
    "event.key === 'Home'",
    "event.key === 'End'",
    "event.key === 'Enter'",
    "event.key === 'Escape'",
    'moveHorizontal(event.key === \'ArrowRight\' ? \'expand\' : \'collapse\')',
    'browserRowToggleFor(row, direction, collapsedSections, expandedNodes)',
    'browserEdgeActiveRow(rows, edge)',
    'scrollIntoView({ block: \'nearest\' })',
    'tree.querySelector<HTMLElement>',
    'if (activeKey !== null && !rowIds.has(activeKey)) setActiveKey(null);',
    'treeRef.current?.focus()',
    'event.preventDefault()',
  ]) {
    assert.ok(body.includes(marker), `body keeps ${marker}`);
  }
  assert.match(model, /export function browserRowToggleFor\(/);

  // Search must not hijack Left/Right/Home/End text editing, and the menu
  // closes on Escape/outside pointerdown.
  assert.ok(body.includes('if (event.key === \'Enter\' && target.tagName === \'BUTTON\') return;'));
  assert.ok(body.includes("document.addEventListener('pointerdown', handlePointerDown, true)"));
  assert.ok(body.includes("document.addEventListener('keydown', handleKeyDown)"));
  assert.ok(body.includes('clampMenuPosition('));
  assert.ok(body.includes('useLayoutEffect'));
  assert.ok(body.includes('event.ctrlKey'));
  assert.ok(body.includes('{ passive: false }'));
  assert.ok(body.includes('stepBrowserFont(current, event.deltaY)'));

  // Row markup: treeitems, levels, expanded/selected, titles for ellipsized
  // labels/meta and the real toggle callbacks.
  for (const marker of [
    'role="treeitem"',
    'role="group"',
    'aria-level={1}',
    'aria-level={depth + 1}',
    'aria-expanded={open}',
    'aria-expanded={hasChildren ? open : undefined}',
    'aria-selected={active}',
    'aria-label={toggleLabel}',
    'title={toggleLabel}',
    'title={label}',
    'title={meta}',
    'title={title}',
    'const title = t(section.titleKey);',
    'browserSectionCount(section)',
    't(section.emptyKey)',
    'splitBrowserHighlight(text, query)',
    'browserNodeIsActionable(node)',
    'onToggleSection(section.key)',
    'onToggle={onToggleNode}',
    'onActivate(node)',
    'key={node.key}',
    'key={child.key}',
  ]) {
    assert.ok(rows.includes(marker), `rows keep ${marker}`);
  }
  for (const marker of [
    'role="toolbar"',
    'aria-pressed={active}',
    'aria-label={label}',
    'title={label}',
    'browserFilterButtons.map',
    'onClick={() => onSelect(button.filter)}',
  ]) {
    assert.ok(rows.includes(marker), `filter bar keeps ${marker}`);
  }
  assert.equal(rows.includes('aria-expanded={open}'), true);
  assert.equal(rows.includes('aria-selected={active}'), true);

  // No browser row may dispatch anything without a real target.
  assert.equal(browserNodeIsActionable({ key: 'm', kind: 'model', label: 'Model' }), false);
  assert.equal(browserNodeIsActionable({ key: 'm2', kind: 'member', entityIds: [] }), false);

  // Unknown/case-insensitive statuses still map through the existing helper
  // and every mapped key exists in both catalogs.
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const status of ['loaded', 'browser-unavailable', 'refused-path', 'depth-exceeded', 'skipped-overlay']) {
    const key = referenceStateKey(status);
    assert.equal(typeof zh[key], 'string', `zh ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
  }
  for (const button of browserFilterButtons) {
    assert.equal(typeof zh[button.labelKey], 'string', `zh ${button.labelKey}`);
    assert.equal(typeof en[button.labelKey], 'string', `en ${button.labelKey}`);
  }
});

test('the browser sources stay scoped: no CJK/product name, no file I/O, no status writes, no new keys', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const path of SOURCE_FILES) {
    const source = await readModule(path);
    assert.equal(CJK.test(source), false, `${path} has no hard-coded CJK`);
    assert.doesNotMatch(source, PRODUCT, `${path} has no product name`);
    assert.doesNotMatch(source, FILE_IO, `${path} has no file/browser I/O`);
    assert.doesNotMatch(source, STATUS_WRITE, `${path} never writes shell.status`);
    assert.equal(source.includes('localStorage'), false, `${path} is session-local`);
    assert.equal(
      source.replaceAll('bim.dock.tabs.all', '').includes('bim.dock.tabs.'),
      false,
      `${path} reuses only the existing All label`,
    );
    const keys = new Set(
      [...source.matchAll(/'((?:bim\.(?:dock|panel))\.[a-z0-9_.]+)'/g)].map(match => match[1]),
    );
    for (const key of keys) {
      assert.equal(typeof zh[key], 'string', `${path}: zh-CN missing ${key}`);
      assert.equal(typeof en[key], 'string', `${path}: en missing ${key}`);
      assert.ok(zh[key].trim().length > 0, `${path}: zh-CN empty ${key}`);
      assert.ok(en[key].trim().length > 0, `${path}: en empty ${key}`);
      assert.doesNotMatch(zh[key], PRODUCT, `${path}: product name in zh ${key}`);
      assert.doesNotMatch(en[key], PRODUCT, `${path}: product name in en ${key}`);
    }
  }

  const model = await readModule('domains/bim/project-browser-model.ts');
  const treeModel = await readModule('domains/bim/dock-model.ts');
  for (const source of [model, treeModel]) {
    assert.doesNotMatch(source, /from ['"]react|require\s*\(|invoke\(|fetch\(/);
  }
  assert.equal(stripComments(model).includes('Math.random'), false);
});

test('the browser CSS is block-scoped, narrow-tray safe, ellipsized and keeps 22px touch targets', async () => {
  const css = await readModule('domains/bim/dock.css');
  const rules = rulesOf(css);
  const browserClass = /\.bim-dock__(?:browser|tree|search|filters?|filter-button|empty|error|group-|node-|chevron|list|match|menu|visually-hidden)/;
  const browserRules = rules.filter(rule => rule.selectors.some(selector =>
    browserClass.test(selector) || selector.includes("data-palette='browser'")));
  assert.ok(browserRules.length > 0, 'browser CSS rules exist');
  for (const rule of browserRules) {
    for (const selector of rule.selectors) {
      if (!browserClass.test(selector) && !selector.includes("data-palette='browser'")) continue;
      assert.ok(selector.startsWith('.bim-dock'), `browser selector ${selector} is scoped`);
    }
  }
  const browserCss = browserRules
    .map(rule => `${rule.selectors.join(', ')}{${rule.body}}`)
    .join('\n');
  assert.equal(CJK.test(browserCss), false, 'browser CSS has no CJK');
  assert.doesNotMatch(browserCss, PRODUCT, 'browser CSS has no product name');

  const decl = selector => declarationsOf(rules, selector);
  const search = decl('.bim-dock__search');
  assert.equal(search.flex, '0 0 auto');
  assert.equal(search.width, '100%');
  assert.ok(px(search['min-height']) >= 22, 'search field height');

  const filters = decl('.bim-dock__filters');
  assert.equal(filters.display, 'flex');
  assert.equal(filters['min-width'], '0');
  const filterButton = decl('.bim-dock__filter-button');
  assert.equal(filterButton.flex, '1 1 0');
  assert.equal(filterButton['min-width'], '0');
  assert.ok(px(filterButton.height) >= 22, 'filter button touch target');

  const browser = decl('.bim-dock__browser');
  assert.equal(browser.display, 'flex');
  assert.equal(browser['min-width'], '0');
  assert.equal(browser['min-height'], '0');

  const groupLine = decl('.bim-dock__group-line');
  assert.equal(groupLine['min-width'], '0');
  assert.equal(groupLine['min-height'], '22px');
  const groupName = decl('.bim-dock__group-name');
  assert.equal(groupName['min-width'], '0');
  assert.ok(px(groupName['min-height']) >= 22, 'group name touch target');
  assert.equal(groupName.overflow, 'hidden');
  assert.equal(groupName['text-overflow'], 'ellipsis');
  assert.equal(groupName['white-space'], 'nowrap');

  const nodeLine = decl('.bim-dock__node-line');
  assert.equal(nodeLine['min-width'], '0');
  const nodeName = decl('.bim-dock__node-name');
  assert.equal(nodeName['min-width'], '0');
  assert.equal(nodeName.overflow, 'hidden');
  assert.equal(nodeName['text-overflow'], 'ellipsis');
  assert.equal(nodeName['white-space'], 'nowrap');
  const nodeAction = decl('.bim-dock__node-name.is-action');
  assert.ok(px(nodeAction['min-height']) >= 22, 'node action touch target');
  const nodeMeta = decl('.bim-dock__node-meta');
  assert.equal(nodeMeta['flex'], '0 1 auto');
  assert.equal(nodeMeta['min-width'], '0');
  assert.equal(nodeMeta.overflow, 'hidden');
  assert.equal(nodeMeta['text-overflow'], 'ellipsis');
  assert.equal(nodeMeta['white-space'], 'nowrap');

  const chevron = decl('.bim-dock__chevron');
  assert.ok(px(chevron.width) >= 22 && px(chevron.height) >= 22, 'chevron touch target');
  const chevronGap = decl('.bim-dock__chevron-gap');
  assert.equal(chevronGap.width, chevron.width);
  assert.equal(chevronGap.height, chevron.height);

  const tree = decl('.bim-dock__tree');
  assert.equal(tree['min-height'], '0');
  assert.equal(tree['overflow-y'], 'auto');
  assert.equal(tree['overflow-x'], 'hidden');
  assert.equal(tree['overscroll-behavior'], 'contain');

  const menuItem = decl('.bim-dock__menu-item');
  assert.ok(px(menuItem['min-height']) >= 22, 'menu item touch target');
  const menu = decl('.bim-dock__menu');
  assert.equal(menu.position, 'fixed');
  assert.equal(menu['z-index'], '1000');

  // No fixed rem width in a browser rule may exceed the ~274px dock inner
  // width without a 100% cap.
  for (const rule of browserRules) {
    const width = /(?:^|;)\s*width:\s*([\d.]+)rem/.exec(rule.body);
    if (width === null) continue;
    const rem = Number(width[1]);
    if (rem * 16 <= 274) continue;
    assert.match(rule.body, /max-width:\s*100%/, `${rem}rem browser width needs a 100% cap`);
  }
});
