// Contracts for the BIM application domain's original color ribbon artwork.
//
// The color glyphs live in the same `P` map as the line set, so every row
// resolves through `Icon` and gets the shared 24x24 wrapper. These tests pin
// three properties the look depends on: every color name is a real `IconName`,
// each glyph carries its own explicit palette (no `currentColor`, no external
// image), and the primary BIM tool panels really point at those names.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

// Every color glyph added for the BIM ribbon. Kept as one list so a deleted or
// renamed entry fails here instead of silently rendering the `dot` fallback.
const COLOR_ICONS = [
  'bimWall', 'bimDoor', 'bimWindow', 'bimStair', 'bimRamp', 'bimRailing',
  'bimFloor', 'bimCeiling', 'bimRoof', 'bimOpening', 'bimRoom', 'bimArea',
  'bimColorScheme', 'bimLevel', 'bimGrid', 'bimReferencePlane',
  'bimBeam', 'bimBrace', 'bimColumn', 'bimTruss',
  'bimIsolatedFoundation', 'bimWallFoundation', 'bimPileFoundation',
  'bimRebar', 'bimRebarSet', 'bimCover',
  'bimConnection', 'bimModifyConnection', 'bimStructuralConnection',
  'bimPlate', 'bimBolts', 'bimWelds',
  'bimPrecastElement', 'bimPrecastRebar', 'bimPrecastConnection', 'bimSegmentation',
  'bimDuct', 'bimDuctFitting', 'bimMechanicalEquipment', 'bimHvacZone',
  'bimPipe', 'bimPipeFitting', 'bimPlumbingFixture',
  'bimCableTray', 'bimConduit', 'bimElectricalEquipment', 'bimLightingFixture',
  'bimSystemBrowser', 'bimCheckSystems',
  'bimTag', 'bimMaterialTag', 'bimSymbol', 'bimColorFillLegend',
  'bimMassInsitu', 'bimToposurface', 'bimBuildingPad', 'bimSiteSplit',
  'bimAddin',
  // Round 10: the remaining primary tool rows — Modify, Annotate/Detail,
  // View/Graphics/Create, Insert, Collaborate, Manage, Analyze, Massing &
  // Site and Steel. Every row gets its own colored name, one per tool.
  'bimMove', 'bimCopy', 'bimRotate', 'bimMirror', 'bimArrayRect', 'bimAlign',
  'bimTrim', 'bimOffset', 'bimErase', 'bimMatchProp',
  'bimDimLinear', 'bimDimAligned', 'bimDimAngular', 'bimDimRadius',
  'bimDimBaseline', 'bimDimContinue', 'bimLeader', 'bimDetailLine',
  'bimHatch', 'bimRevCloud',
  'bimViewOverview', 'bimViewPlan', 'bimVisualStyle', 'bimProjection',
  'bimCamera', 'bimSection', 'bimPlanView', 'bimElevation', 'bimCallout',
  'bimLinkRevit', 'bimLinkIfc', 'bimLinkCad', 'bimLoadFamily',
  'bimLoadFamilyType', 'bimBlock', 'bimInsertBlock', 'bimBedit', 'bimWblock',
  'bimCopyMonitor', 'bimCoordinationReview', 'bimWorksets', 'bimSync',
  'bimReloadLatest',
  'bimUnits', 'bimPhasing', 'bimSchedule', 'bimSpace', 'bimZone',
  'bimExtrude', 'bimRevolve', 'bimSweep', 'bimLoft',
  'bimWallByFace', 'bimRoofByFace', 'bimCurtainByFace',
  'bimSteelAutomation', 'bimCornerCut', 'bimCope', 'bimShorten', 'bimMiter',
  // Round 12: the remaining selection, text/annotation, measurement,
  // view/navigation and view-management rows.
  'bimSelect', 'bimSelectProperties', 'bimSelectSimilar', 'bimQuickSelect',
  'bimProperties', 'bimHideSelection',
  'bimText', 'bimMtext', 'bimQleader', 'bimDimStyle',
  'bimMeasureDistance', 'bimMeasureArea', 'bimMeasureAngle',
  'bimViewFront', 'bimViewBack', 'bimViewLeft', 'bimViewRight',
  'bimOrbit', 'bimPan', 'bimZoomIn', 'bimZoomOut', 'bimFit',
  'bimZoomPrevious', 'bimSwitch2d3d', 'bimGridToggle', 'bimCleanScreen',
  'bimPurge', 'bimLayers', 'bimSystemVariables', 'bimImportPdf',
  // Round 13: the last rows that still borrowed shared monochrome chrome —
  // model line, work plane, import/attach, project browser, material takeoff,
  // link-model variants, walkthrough, duplicate view, viewports, domain tray,
  // visibility, isolate/unhide, parameters and block list.
  'bimModelLine', 'bimWorkPlaneSet', 'bimWorkPlaneShow',
  'bimImportImage', 'bimAttachDgn', 'bimBrowse', 'bimMaterialTakeoff',
  'bimLinkRevitModel', 'bimLinkIfcModel', 'bimWalkthrough', 'bimDuplicateView',
  'bimViewports', 'bimDomainTray', 'bimVisibility', 'bimIsolateSelection',
  'bimUnhideAll', 'bimParameters', 'bimBlockList',
];

// The BIM rows that own a colored glyph. ids/commands/labels stay the domain
// contract; only the `icon` field is expected to point at the color set.
const BIM_COLOR_ROWS = {
  'bim.wall': 'bimWall',
  'bim.door': 'bimDoor',
  'bim.window': 'bimWindow',
  'bim.stair': 'bimStair',
  'bim.ramp': 'bimRamp',
  'bim.railing': 'bimRailing',
  'bim.floor': 'bimFloor',
  'bim.ceiling': 'bimCeiling',
  'bim.roof': 'bimRoof',
  'bim.opening': 'bimOpening',
  'bim.room': 'bimRoom',
  'bim.area': 'bimArea',
  'bim.color_scheme': 'bimColorScheme',
  'bim.level': 'bimLevel',
  'bim.grid': 'bimGrid',
  'bim.reference_plane': 'bimReferencePlane',
  'bim.beam': 'bimBeam',
  'bim.brace': 'bimBrace',
  'bim.column': 'bimColumn',
  'bim.truss': 'bimTruss',
  'bim.isolated_foundation': 'bimIsolatedFoundation',
  'bim.wall_foundation': 'bimWallFoundation',
  'bim.pile_foundation': 'bimPileFoundation',
  'bim.rebar': 'bimRebar',
  'bim.rebar_set': 'bimRebarSet',
  'bim.cover': 'bimCover',
  'bim.connection': 'bimConnection',
  'bim.modify_connection': 'bimModifyConnection',
  'bim.structural_connection': 'bimStructuralConnection',
  'bim.plate': 'bimPlate',
  'bim.bolts': 'bimBolts',
  'bim.welds': 'bimWelds',
  'bim.precast_element': 'bimPrecastElement',
  'bim.precast_rebar': 'bimPrecastRebar',
  'bim.precast_connection': 'bimPrecastConnection',
  'bim.segmentation': 'bimSegmentation',
  'bim.duct': 'bimDuct',
  'bim.duct_fitting': 'bimDuctFitting',
  'bim.mechanical_equipment': 'bimMechanicalEquipment',
  'bim.hvac_zone': 'bimHvacZone',
  'bim.pipe': 'bimPipe',
  'bim.pipe_fitting': 'bimPipeFitting',
  'bim.plumbing_fixture': 'bimPlumbingFixture',
  'bim.cable_tray': 'bimCableTray',
  'bim.conduit': 'bimConduit',
  'bim.electrical_equipment': 'bimElectricalEquipment',
  'bim.lighting_fixture': 'bimLightingFixture',
  'bim.system_browser': 'bimSystemBrowser',
  'bim.check_systems': 'bimCheckSystems',
  'bim.tag': 'bimTag',
  'bim.material_tag': 'bimMaterialTag',
  'bim.symbol': 'bimSymbol',
  'bim.color_fill_legend': 'bimColorFillLegend',
  'bim.mass_insitu': 'bimMassInsitu',
  'bim.toposurface': 'bimToposurface',
  'bim.building_pad': 'bimBuildingPad',
  'bim.site_split': 'bimSiteSplit',
  'bim.addin_manifest': 'bimAddin',
  // Round 10 rows: Modify panel (shared by the discipline tabs), Annotate +
  // Detail, View/Graphics/Create, Insert/Library, Collaborate, Manage,
  // Analyze, Massing & Site and Steel.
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
  'bim.view_overview': 'bimViewOverview',
  'bim.view_plan': 'bimViewPlan',
  'bim.visual_style': 'bimVisualStyle',
  'bim.projection': 'bimProjection',
  'bim.camera': 'bimCamera',
  'bim.section': 'bimSection',
  'bim.plan': 'bimPlanView',
  'bim.elevation': 'bimElevation',
  'bim.callout': 'bimCallout',
  'bim.link_revit': 'bimLinkRevit',
  'bim.link_ifc': 'bimLinkIfc',
  'bim.link_cad': 'bimLinkCad',
  'bim.load_family': 'bimLoadFamily',
  'bim.load_family_type': 'bimLoadFamilyType',
  'bim.block': 'bimBlock',
  'bim.insert': 'bimInsertBlock',
  'bim.bedit': 'bimBedit',
  'bim.wblock': 'bimWblock',
  'bim.copy_monitor': 'bimCopyMonitor',
  'bim.coordination_review': 'bimCoordinationReview',
  'bim.worksets': 'bimWorksets',
  'bim.sync': 'bimSync',
  'bim.reload_latest': 'bimReloadLatest',
  'bim.units': 'bimUnits',
  'bim.phasing': 'bimPhasing',
  'bim.schedule': 'bimSchedule',
  'bim.space': 'bimSpace',
  'bim.zone': 'bimZone',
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
  // Round-12 rows: selection, text/annotation, measurement, view/navigation
  // and view-management.
  'bim.select_tool': 'bimSelect',
  'bim.select_properties': 'bimSelectProperties',
  'bim.select_similar': 'bimSelectSimilar',
  'bim.qselect': 'bimQuickSelect',
  'bim.properties': 'bimProperties',
  'bim.hide_selection': 'bimHideSelection',
  'bim.text': 'bimText',
  'bim.mtext': 'bimMtext',
  'bim.qleader': 'bimQleader',
  'bim.dimstyle': 'bimDimStyle',
  'bim.dist': 'bimMeasureDistance',
  'bim.area_measure': 'bimMeasureArea',
  'bim.measuregeom': 'bimMeasureAngle',
  'bim.view_front': 'bimViewFront',
  'bim.view_back': 'bimViewBack',
  'bim.view_left': 'bimViewLeft',
  'bim.view_right': 'bimViewRight',
  'bim.orbit': 'bimOrbit',
  'bim.pan': 'bimPan',
  'bim.zoomin': 'bimZoomIn',
  'bim.zoomout': 'bimZoomOut',
  'bim.fit': 'bimFit',
  'bim.viewback': 'bimZoomPrevious',
  'bim.switch2d3d': 'bimSwitch2d3d',
  'bim.grid_toggle': 'bimGridToggle',
  'bim.clean_screen': 'bimCleanScreen',
  'bim.purge': 'bimPurge',
  'bim.layers': 'bimLayers',
  'bim.sysvdlg': 'bimSystemVariables',
  'bim.import_pdf': 'bimImportPdf',
  // Round-13 rows: the final rows that still borrowed shared monochrome
  // chrome. Every BIM ribbon row now points at its own colored glyph.
  'bim.model_line': 'bimModelLine',
  'bim.work_plane_set': 'bimWorkPlaneSet',
  'bim.work_plane_show': 'bimWorkPlaneShow',
  'bim.import_image': 'bimImportImage',
  'bim.attach_dgn': 'bimAttachDgn',
  'bim.browse': 'bimBrowse',
  'bim.material_takeoff': 'bimMaterialTakeoff',
  'bim.link_revit_model': 'bimLinkRevitModel',
  'bim.link_ifc_model': 'bimLinkIfcModel',
  'bim.walkthrough': 'bimWalkthrough',
  'bim.duplicate_view': 'bimDuplicateView',
  'bim.vports': 'bimViewports',
  'bim.domain_tray': 'bimDomainTray',
  'bim.visibility': 'bimVisibility',
  'bim.isolate_selection': 'bimIsolateSelection',
  'bim.unhide_all': 'bimUnhideAll',
  'bim.parameters': 'bimParameters',
  'bim.block_list': 'bimBlockList',
};

function mapBody(source) {
  const map = source.match(/const P = \{([\s\S]*?)\n\};/);
  assert.ok(map, 'expected the icon name map in icons.tsx');
  return map[1];
}

// One entry per top-level key in `P`. Entries are single-line in this file, but
// slicing to the next key also tolerates a glyph being spread over several lines.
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

function escapeRegExp(text) {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

function rowIcon(source, id) {
  const escaped = escapeRegExp(id);
  const row = new RegExp(`\\{[^{}]*\\bid:\\s*'${escaped}'[^{}]*\\}`, 's').exec(source);
  if (row) {
    const icon = /\bicon:\s*'([^']+)'/.exec(row[0]);
    if (icon) return icon[1];
  }
  const pending = new RegExp(
    `\\bpending\\(\\s*'${escaped}'\\s*,\\s*'[^']*'\\s*,\\s*'([^']+)'`,
  ).exec(source);
  return pending ? pending[1] : null;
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

test('the color names are real entries in the shared Icon map', async () => {
  const source = await readModule('icons.tsx');
  assert.match(source, /export type IconName = keyof typeof P;/);
  const entries = entriesOf(mapBody(source));
  assert.equal(new Set(COLOR_ICONS).size, COLOR_ICONS.length, 'color names are unique');
  assert.ok(COLOR_ICONS.length >= 100, 'the color set covers the whole tool catalogue');
  for (const name of COLOR_ICONS) {
    assert.ok(entries.has(name), `${name} must be a key of the Icon map`);
    assert.ok(name.startsWith('bim') && name.length > 3, `${name} is BIM-specific`);
  }
});

test('each color glyph has its own fill/stroke palette and stays inline', async () => {
  const source = await readModule('icons.tsx');
  const entries = entriesOf(mapBody(source));
  for (const name of COLOR_ICONS) {
    const glyph = entries.get(name);
    assert.ok(glyph, `${name} must exist`);
    const colors = new Set(glyph.match(/#[0-9a-fA-F]{6}/g) ?? []);
    assert.ok(colors.size >= 2, `${name} needs at least a fill/outline pair`);
    assert.match(glyph, /(?:fill|stroke)="#[0-9a-fA-F]{6}"/, `${name} sets an explicit paint`);
    assert.equal(glyph.includes('currentColor'), false, `${name} must not fall back to text color`);
    assert.equal(/url\(|<image\b|href=|https?:|data:/i.test(glyph), false,
      `${name} uses inline vector primitives only`);
  }
  assert.equal(/<image\b|<img\b/i.test(source), false, 'icons.tsx embeds no raster art');
});

test('primary BIM ribbon rows use distinct color icons', async () => {
  const iconsSource = await readModule('icons.tsx');
  const entries = entriesOf(mapBody(iconsSource));
  const tabs = await readModule('domains/bim/bim-tabs.ts');
  const expected = Object.entries(BIM_COLOR_ROWS);
  for (const [id, icon] of expected) {
    assert.equal(rowIcon(tabs, id), icon, `${id} must use ${icon}`);
    assert.ok(entries.has(icon), `${icon} must resolve in the Icon map`);
  }
  const uses = expected.map(([, icon]) => icon);
  assert.equal(new Set(uses).size, uses.length, 'no two colored rows share an icon name');
  assert.ok(uses.length >= 100, 'the primary tool panels use color, not a token row');
  for (const icon of uses) {
    assert.ok(COLOR_ICONS.includes(icon), `${icon} is listed in the color set`);
  }
  const wired = allIcons(tabs).filter(icon => COLOR_ICONS.includes(icon));
  assert.ok(wired.length >= uses.length, 'every listed row is wired to a color icon');
  const wiredNames = new Set(allIcons(tabs));
  for (const icon of COLOR_ICONS) {
    assert.ok(wiredNames.has(icon), `${icon} must be wired to a BIM ribbon row`);
  }
  for (const icon of allIcons(tabs)) {
    assert.ok(entries.has(icon), `${icon} must resolve so no row falls back to dot`);
  }
});

test('the contextual Modify tab still resolves to real icons', async () => {
  const entries = entriesOf(mapBody(await readModule('icons.tsx')));
  const contextual = await readModule('domains/bim/contextual.ts');
  const icons = allIcons(contextual);
  assert.ok(icons.length >= 10, 'the contextual tab keeps its tool rows');
  for (const icon of icons) {
    assert.ok(entries.has(icon), `contextual ${icon} must resolve in the Icon map`);
  }
});
