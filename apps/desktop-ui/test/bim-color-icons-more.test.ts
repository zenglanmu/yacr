// Round-10 BIM color glyph contract: the remaining primary tool rows — the
// Modify panel, Annotate/Detail, View/Graphics/Create, Insert, Collaborate,
// Manage, Analyze, Massing & Site and Steel — each switch to an original
// colored glyph of their own. Selection, properties, view navigation and the
// pure text rows keep their monochrome line icons on purpose.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

// One unique colored name per tool row, grouped by the ribbon surface it
// fills. The list is exhaustive for this round so a dropped entry fails here
// instead of silently falling back to a monochrome or dot glyph.
const ROUND_TEN_ROWS = {
  modify: {
    'bim.move': 'bimMove',
    'bim.copy': 'bimCopy',
    'bim.rotate': 'bimRotate',
    'bim.mirror': 'bimMirror',
    'bim.arrayrect': 'bimArrayRect',
    'bim.align': 'bimAlign',
    'bim.trim': 'bimTrim',
    'bim.offset': 'bimOffset',
    'bim.erase': 'bimErase',
    'bim.matchprop': 'bimMatchProp',
  },
  annotate: {
    'bim.dimlinear': 'bimDimLinear',
    'bim.dimaligned': 'bimDimAligned',
    'bim.dimangular': 'bimDimAngular',
    'bim.dimradius': 'bimDimRadius',
    'bim.dimbaseline': 'bimDimBaseline',
    'bim.dimcontinue': 'bimDimContinue',
    'bim.mleader': 'bimLeader',
    'bim.detail_line': 'bimDetailLine',
    'bim.hatch': 'bimHatch',
    'bim.revcloud': 'bimRevCloud',
  },
  view: {
    'bim.view_overview': 'bimViewOverview',
    'bim.view_plan': 'bimViewPlan',
    'bim.visual_style': 'bimVisualStyle',
    'bim.projection': 'bimProjection',
    'bim.camera': 'bimCamera',
    'bim.section': 'bimSection',
    'bim.plan': 'bimPlanView',
    'bim.elevation': 'bimElevation',
    'bim.callout': 'bimCallout',
  },
  insert: {
    'bim.link_revit': 'bimLinkRevit',
    'bim.link_ifc': 'bimLinkIfc',
    'bim.link_cad': 'bimLinkCad',
    'bim.load_family': 'bimLoadFamily',
    'bim.load_family_type': 'bimLoadFamilyType',
    'bim.block': 'bimBlock',
    'bim.insert': 'bimInsertBlock',
    'bim.bedit': 'bimBedit',
    'bim.wblock': 'bimWblock',
  },
  collaborate: {
    'bim.copy_monitor': 'bimCopyMonitor',
    'bim.coordination_review': 'bimCoordinationReview',
    'bim.worksets': 'bimWorksets',
    'bim.sync': 'bimSync',
    'bim.reload_latest': 'bimReloadLatest',
  },
  manageAnalyze: {
    'bim.units': 'bimUnits',
    'bim.phasing': 'bimPhasing',
    'bim.schedule': 'bimSchedule',
    'bim.space': 'bimSpace',
    'bim.zone': 'bimZone',
  },
  massingSteel: {
    'bim.extrude': 'bimExtrude',
    'bim.revolve': 'bimRevolve',
    'bim.sweep': 'bimSweep',
    'bim.loft': 'bimLoft',
    'bim.wall_by_face': 'bimWallByFace',
    'bim.roof_by_face': 'bimRoofByFace',
    'bim.curtain_by_face': 'bimCurtainByFace',
    'bim.steel_automation': 'bimSteelAutomation',
    'bim.corner_cut': 'bimCornerCut',
    'bim.cope': 'bimCope',
    'bim.shorten': 'bimShorten',
    'bim.miter': 'bimMiter',
  },
};

const ROWS = Object.entries(ROUND_TEN_ROWS).flatMap(([group, rows]) =>
  Object.entries(rows).map(([id, icon]) => ({ group, id, icon })),
);

function mapBody(source) {
  const map = source.match(/const P = \{([\s\S]*?)\n\};/);
  assert.ok(map, 'expected the icon name map in icons.tsx');
  return map[1];
}

function entriesOf(body) {
  // Drop the prose comments first: the comment between two glyphs explains the
  // palette ("no `currentColor`") and must not be read as glyph markup.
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

// Every row occurrence in a source file, so a duplicated row (the Modify panel
// is mounted on several discipline tabs with the same id) is checked on all
// of its copies rather than only the first.
function rowOccurrences(source) {
  const rows = [];
  for (const match of source.matchAll(/\{\s*id:\s*'([^']+)'[^{}]*\}/g)) {
    const icon = /\bicon:\s*'([^']+)'/.exec(match[0]);
    if (icon) rows.push({ id: match[1], icon: icon[1] });
  }
  return rows;
}

function allIcons(source) {
  const icons = [...source.matchAll(/\bicon:\s*'([^']+)'/g)].map(match => match[1]);
  for (const match of source.matchAll(
    /\bpending\(\s*'[^']+'\s*,\s*'[^']+'\s*,\s*'([^']+)'/g,
  )) {
    icons.push(match[1]);
  }
  return icons;
}

test('round-10 rows use one distinct colored glyph each', async () => {
  const tabs = await readModule('domains/bim/bim-tabs.ts');
  const occurrences = rowOccurrences(tabs);
  assert.ok(ROWS.length >= 50, 'the round covers the remaining primary panels');
  const names = ROWS.map(row => row.icon);
  assert.equal(new Set(names).size, names.length, 'every tool row owns its own color name');
  for (const { id, icon } of ROWS) {
    const copies = occurrences.filter(row => row.id === id);
    assert.ok(copies.length >= 1, `${id} must be a real ribbon row`);
    for (const copy of copies) {
      assert.equal(copy.icon, icon, `${id} must use ${icon}`);
    }
  }
  // Each panel group really carries its share of colored rows.
  for (const [group, rows] of Object.entries(ROUND_TEN_ROWS)) {
    assert.ok(Object.keys(rows).length >= 5, `${group} keeps its primary tools colored`);
  }
});

test('round-10 glyphs are inline, explicitly multi-color SVG entries', async () => {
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

test('every BIM ribbon and contextual icon still resolves after the switch', async () => {
  const entries = entriesOf(mapBody(await readModule('icons.tsx')));
  for (const module of ['domains/bim/bim-tabs.ts', 'domains/bim/contextual.ts']) {
    const source = await readModule(module);
    for (const icon of allIcons(source)) {
      assert.ok(entries.has(icon), `${module}: ${icon} must resolve so no row falls back to dot`);
    }
  }
});
