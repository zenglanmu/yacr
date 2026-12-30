// Round-13 BIM color glyph contract: the last ribbon rows that still borrowed
// shared monochrome chrome (model line, work-plane set/show, import image,
// attach DGN, project browser, material takeoff, link-model variants,
// walkthrough, duplicate view, viewports, domain tray, visibility,
// isolate/unhide, parameters and block list) each switch to an original
// colored glyph of their own. Every BIM ribbon row now resolves to a `bim*`
// colored icon; the shared monochrome chrome glyphs themselves are untouched.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

const ROUND_THIRTEEN_ROWS = {
  model: {
    'bim.model_line': 'bimModelLine',
  },
  workPlane: {
    'bim.work_plane_set': 'bimWorkPlaneSet',
    'bim.work_plane_show': 'bimWorkPlaneShow',
  },
  insert: {
    'bim.import_image': 'bimImportImage',
    'bim.attach_dgn': 'bimAttachDgn',
    'bim.link_revit_model': 'bimLinkRevitModel',
    'bim.link_ifc_model': 'bimLinkIfcModel',
  },
  browse: {
    'bim.browse': 'bimBrowse',
    'bim.material_takeoff': 'bimMaterialTakeoff',
    'bim.parameters': 'bimParameters',
    'bim.block_list': 'bimBlockList',
  },
  view: {
    'bim.walkthrough': 'bimWalkthrough',
    'bim.duplicate_view': 'bimDuplicateView',
    'bim.vports': 'bimViewports',
    'bim.domain_tray': 'bimDomainTray',
    'bim.visibility': 'bimVisibility',
    'bim.isolate_selection': 'bimIsolateSelection',
    'bim.unhide_all': 'bimUnhideAll',
  },
};

const ROWS = Object.entries(ROUND_THIRTEEN_ROWS).flatMap(([group, rows]) =>
  Object.entries(rows).map(([id, icon]) => ({ group, id, icon })),
);

function mapBody(source) {
  const map = source.match(/const P = \{([\s\S]*?)\n\};/);
  assert.ok(map, 'expected the icon name map in icons.tsx');
  return map[1];
}

function entriesOf(body) {
  const code = body
    .replace(/^\s*\/\/[^\n]*$/gm, '')
    .replace(/\/\*[\s\S]*?\*\//g, '');
  const starts = [...code.matchAll(/^  ([A-Za-z][A-Za-z0-9]*):/gm)];
  const entries = new Map();
  starts.forEach((match, index) => {
    const end = index + 1 < starts.length ? starts[index + 1].index : code.length;
    entries.set(match[1], code.slice(match.index, end));
  });
  return entries;
}

function rowOccurrences(source) {
  const rows = [];
  for (const match of source.matchAll(/\{\s*id:\s*'([^']+)'[^{}]*\}/g)) {
    const icon = /\bicon:\s*'([^']+)'/.exec(match[0]);
    if (icon) rows.push({ id: match[1], icon: icon[1] });
  }
  return rows;
}

test('round-13 rows use one distinct colored glyph each', async () => {
  const tabs = await readModule('domains/bim/bim-tabs.ts');
  const occurrences = rowOccurrences(tabs);
  assert.equal(ROWS.length, 18, 'the round covers the last monochrome rows');
  const names = ROWS.map(row => row.icon);
  assert.equal(new Set(names).size, names.length, 'every tool row owns its own color name');
  for (const { id, icon } of ROWS) {
    assert.ok(icon.startsWith('bim') && icon.length > 3, `${icon} is BIM-specific`);
    const copies = occurrences.filter(row => row.id === id);
    assert.ok(copies.length >= 1, `${id} must be a real ribbon row`);
    for (const copy of copies) {
      assert.equal(copy.icon, icon, `${id} must use ${icon}`);
    }
  }
  for (const [group, rows] of Object.entries(ROUND_THIRTEEN_ROWS)) {
    assert.ok(Object.keys(rows).length >= 1, `${group} keeps its rows colored`);
  }
});

test('round-13 glyphs are inline, explicitly multi-color SVG entries', async () => {
  const source = await readModule('icons.tsx');
  const entries = entriesOf(mapBody(source));
  for (const { icon } of ROWS) {
    const glyph = entries.get(icon);
    assert.ok(glyph, `${icon} must be a key of the Icon map`);
    const colors = new Set(glyph.match(/#[0-9a-fA-F]{6}/g) ?? []);
    assert.ok(colors.size >= 2, `${icon} needs its own fill/outline palette`);
    assert.match(glyph, /(?:fill|stroke)="#[0-9a-fA-F]{6}"/, `${icon} sets an explicit paint`);
    assert.equal(glyph.includes('currentColor'), false, `${icon} must not inherit text color`);
    assert.equal(/url\(|<image\b|href=|https?:|data:/i.test(glyph), false,
      `${icon} uses inline vector primitives only`);
  }
});

test('no BIM ribbon row still borrows a monochrome glyph and every row resolves', async () => {
  const entries = entriesOf(mapBody(await readModule('icons.tsx')));
  const tabs = await readModule('domains/bim/bim-tabs.ts');
  const rows = rowOccurrences(tabs);
  assert.ok(rows.length >= 166, 'the BIM ribbon keeps its full row set');
  for (const { id, icon } of rows) {
    assert.ok(icon.startsWith('bim') && icon.length > 3,
      `${id} must use a color glyph, got ${icon}`);
    assert.ok(entries.has(icon), `${id}: ${icon} must resolve so no row falls back to dot`);
  }
});
