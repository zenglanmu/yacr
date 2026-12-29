// The BIM left dock's pure model: sample `cad_status` blocks in, tree/filter and
// selection grouping out.
//
// No DOM and no React: these are the helpers `BimDock.tsx` renders. The point of
// this suite is the honest-data contract — a category with no host rows keeps its
// empty sentence key, a row carries exact entity ids only when the host reported
// them, and the search keeps the parent chain of a matching descendant.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  EMPTY_VALUE,
  browserSectionIsEmpty,
  buildBrowserTree,
  filterBrowserTree,
  groupSelectionRows,
  referenceStateKey,
  selectionValue,
} from '../src/domains/bim/dock-model.ts';

const STATUS = {
  documentLabel: 'Project.rvt',
  layouts: [
    { id: 0, name: 'Level 1', supported: true, reason: null, viewportCount: 2 },
    { id: 1, name: 'A101', supported: true, reason: null, viewportCount: 3 },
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
        { entityId: '11', instancePath: [] },
        { entityId: '12', instancePath: ['CLUSTER'] },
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
  ],
  sourceSurfaces: [
    {
      id: 10,
      kind: 'view',
      name: 'Level 1',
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
      name: '1',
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
};

function fakeTranslate(key, params) {
  const table = {
    'bim.dock.tree.model_space': 'Model space',
    'bim.dock.tree.member': 'Member {id}',
    'bim.dock.tree.unnamed_block': 'Unnamed block',
    'bim.dock.tree.views': 'Views',
    'bim.dock.tree.sheets': 'Sheets',
    'bim.dock.tree.families': 'Families',
    'bim.dock.tree.groups': 'Groups',
    'bim.dock.tree.links': 'Links/References',
    'bim.dock.tree.schedules': 'Schedules',
    'bim.dock.tree.members': '{count} members',
    'bim.dock.tree.viewports': '{count} viewports',
    'bim.dock.tree.source_view_openable': 'Source view · openable',
  };
  let out = table[key] ?? key;
  for (const [name, value] of Object.entries(params ?? {})) {
    out = out.replaceAll(`{${name}}`, String(value));
  }
  return out;
}

test('the tree uses the host blocks in the fixed group order', () => {
  const tree = buildBrowserTree(STATUS);
  assert.deepEqual(tree.map(section => section.key), [
    'views', 'legends', 'schedules', 'sheets', 'families', 'groups', 'links',
  ]);

  const views = tree.find(section => section.key === 'views');
  assert.deepEqual(views?.nodes.map(node => node.key), [
    'view:model',
    'view:source:10',
    'view:source:11',
    'view:layout:0',
    'view:layout:1',
  ]);
  assert.equal(views?.nodes[0].labelKey, 'bim.dock.tree.model_space');
  // A plan row with a derived camera opens through VIEWSOURCE.
  assert.equal(views?.nodes[1].label, 'Level 1');
  assert.equal(views?.nodes[1].metaKey, 'bim.dock.tree.source_view_openable');
  assert.equal(views?.nodes[1].command, 'VIEWSOURCE 10');
  assert.equal(views?.nodes[2].label, '3D Duct');
  assert.equal(views?.nodes[2].metaKey, 'bim.dock.tree.source_camera');
  assert.equal(views?.nodes[2].command, 'VIEW RESTORE RVT · 3D Duct');
  assert.equal(views?.nodes[3].label, 'Level 1');
  assert.equal(views?.nodes[3].metaKey, 'bim.dock.tree.viewports');
  assert.equal(views?.nodes[3].metaCount, 2);

  const sheets = tree.find(section => section.key === 'sheets');
  assert.deepEqual(sheets?.nodes.map(node => node.label), [
    'M100 · Mechanical', 'Level 1', 'A101',
  ]);
  assert.equal(sheets?.nodes[0].metaKey, 'bim.dock.tree.source_sheet');
  assert.deepEqual(sheets?.nodes[0].children?.map(node => node.label), ['1']);
  assert.equal(sheets?.nodes[0].children?.[0].metaKey, 'bim.dock.tree.source_viewport');

  const families = tree.find(section => section.key === 'families');
  assert.equal(families?.nodes[0].label, 'Door');
  assert.equal(families?.nodes[0].metaCount, 4);
  assert.equal(families?.nodes[1].labelKey, 'bim.dock.tree.unnamed_block');

  const groups = tree.find(section => section.key === 'groups');
  assert.equal(groups?.nodes[0].label, 'Walls');
  assert.deepEqual(groups?.nodes[0].children?.map(node => node.entityIds), [[10], [11], undefined]);
  assert.equal(groups?.nodes[0].children?.[0].labelKey, 'bim.dock.tree.member');
  assert.equal(groups?.nodes[0].children?.[2].entityIds, undefined);

  const links = tree.find(section => section.key === 'links');
  assert.equal(links?.nodes[0].label, 'Base.rvt');
  assert.equal(links?.nodes[0].metaKey, 'bim.dock.ref.loaded');

  const schedules = tree.find(section => section.key === 'schedules');
  assert.equal(schedules?.nodes[0].action, 'bimSchedule');
  assert.equal(schedules?.nodes[0].labelKey, 'bim.dock.tree.schedule_open');
});

test('an empty status keeps every category and its explicit empty sentence', () => {
  const tree = buildBrowserTree({ documentLabel: null });
  assert.deepEqual(tree.map(section => section.key), [
    'views', 'legends', 'schedules', 'sheets', 'families', 'groups', 'links',
  ]);
  for (const section of tree) {
    assert.equal(section.emptyKey.startsWith('bim.dock.tree.'), true, section.key);
    assert.equal(browserSectionIsEmpty(section), true, section.key);
  }
});

test('selection rows group by the host group key in first-seen order', () => {
  const rows = [
    { key: 'type', group: 'entity', value: 'Line', mixed: false },
    { key: 'layer', group: 'entity', value: '0', mixed: false },
    { key: 'length', group: 'geometry', value: null, mixed: true },
  ];
  const groups = groupSelectionRows(rows);
  assert.deepEqual(groups.map(group => group.group), ['entity', 'geometry']);
  assert.deepEqual(groups[0].rows.map(row => row.key), ['type', 'layer']);
  assert.deepEqual(groups[1].rows.map(row => row.key), ['length']);
  assert.deepEqual(groupSelectionRows([]), []);
});

test('null and mixed values render the em dash, never a fabricated value', () => {
  assert.equal(selectionValue({ key: 'a', group: 'g', value: null, mixed: false }), EMPTY_VALUE);
  assert.equal(selectionValue({ key: 'a', group: 'g', value: 'x', mixed: true }), EMPTY_VALUE);
  assert.equal(selectionValue({ key: 'a', group: 'g', value: 'x', mixed: false }), 'x');
  assert.equal(EMPTY_VALUE, '\u2014');
});

test('search is case-insensitive and keeps matching descendants reachable', () => {
  const tree = buildBrowserTree(STATUS);
  const byName = filterBrowserTree(tree, 'a101', fakeTranslate);
  assert.deepEqual(byName.map(section => section.key), ['views', 'sheets']);
  assert.deepEqual(byName[0].nodes.map(node => node.label), ['A101']);
  assert.deepEqual(byName[1].nodes.map(node => node.label), ['A101']);

  const member = filterBrowserTree(tree, 'member 10', fakeTranslate);
  assert.deepEqual(member.map(section => section.key), ['groups']);
  assert.equal(member[0].nodes[0].label, 'Walls');
  assert.deepEqual(member[0].nodes[0].children?.map(node => node.entityIds), [[10]]);
});

test('a matching parent keeps all of its children', () => {
  const tree = buildBrowserTree(STATUS);
  const groups = filterBrowserTree(tree, 'walls', fakeTranslate);
  assert.deepEqual(groups.map(section => section.key), ['groups']);
  assert.equal(groups[0].nodes[0].children?.length, 3);
});

test('an empty query is a no-op and a miss returns no categories', () => {
  const tree = buildBrowserTree(STATUS);
  assert.equal(filterBrowserTree(tree, '   ', fakeTranslate), tree);
  assert.deepEqual(filterBrowserTree(tree, 'not-present', fakeTranslate), []);
});

test('reference states map onto their stable catalog keys', () => {
  assert.equal(referenceStateKey('loaded'), 'bim.dock.ref.loaded');
  assert.equal(referenceStateKey('browser-unavailable'), 'bim.dock.ref.browser_unavailable');
  assert.equal(referenceStateKey('refused-path'), 'bim.dock.ref.refused_path');
  assert.equal(referenceStateKey('depth-exceeded'), 'bim.dock.ref.depth_exceeded');
  assert.equal(referenceStateKey('skipped-overlay'), 'bim.dock.ref.skipped_overlay');
});

test('imported family definitions append after block definitions with type selection children', () => {
  const tree = buildBrowserTree({
    ...STATUS,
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
            parameters: [
              { group: 'Dimensions', name: 'Width', value: '900' },
              { group: 'Identity', name: 'Type', value: '900 mm' },
            ],
          },
        ],
      },
    ],
  });
  const families = tree.find(section => section.key === 'families');
  assert.equal(families?.nodes.length, 3, 'block definitions come first, imported family appends');
  const node = families?.nodes[2];
  assert.equal(node.key, 'family:bim:rvt:Door Family');
  assert.equal(node.label, 'Door Family');
  assert.equal(node.kind, 'family');
  assert.equal(node.metaKey, 'bim.dock.tree.types');
  assert.equal(node.metaCount, 1);
  const child = node.children?.[0];
  assert.equal(child.key, 'family:bim-type:type-1');
  assert.equal(child.label, '900 mm');
  assert.equal(child.kind, 'family');
  assert.equal(child.metaKey, 'bim.dock.tree.instances');
  assert.equal(child.metaCount, 3);
  assert.equal(child.action, 'bimFamilyType');
  assert.equal(child.bimTypeId, 'type-1');
});

test('document named views are rows that restore through VIEW RESTORE', () => {
  const tree = buildBrowserTree({
    documentLabel: 'Project.rvt',
    views: [
      { name: 'Front', is3d: true, space: 'model' },
      { name: 'Plan A', is3d: false, space: 'paper' },
    ],
  });
  const views = tree.find(section => section.key === 'views');
  assert.ok(views, 'the Views category is always present');
  const rows = views.nodes.filter(node => node.kind === 'view');
  assert.deepEqual(rows.map(row => row.label), ['Front', 'Plan A']);
  assert.equal(rows[0].command, 'VIEW RESTORE Front');
  assert.equal(rows[0].metaKey, 'bim.dock.tree.view_3d');
  assert.equal(rows[1].command, 'VIEW RESTORE Plan A');
  assert.equal(rows[1].metaKey, 'bim.dock.tree.view_2d');
  // A named view is neither a selection target nor an invented entity row.
  assert.equal(rows[0].entityIds, undefined);
});
