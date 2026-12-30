// BIM tool-panel audit: annotation tools, opening tools and datum/scope tools.
//
// These panels are thin field collectors over the host's typed command lines.
// The audit locks: host-aligned validation (signed decimals, the architecture
// ±1_000_000 extent, positive opening sizes, zero-length/zero-extent rules,
// code-point name limits and C0/C1 control refusal), deterministic command
// construction, accessible names/tooltips/invalid states, honest disabled
// gates, no optimistic status writes or I/O, no new catalog keys, and the CSS
// scope / 22px hit targets / narrow-tray wrap rules.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  ANNOTATION_TOOLS_INVALID_KEY,
  ANNOTATION_TOOLS_MAX_EXTENT,
  annotationTagName,
  areaBoundaryCommand,
  areaBoundaryInputError,
  areaTagCommand,
  isAnnotationCoordinate,
  isPropertyLineSize,
  keynoteKey,
  keynoteLeaderCommand,
  keynoteLeaderInputError,
  propertyLineCommand,
  roomSeparatorCommand,
  roomSeparatorInputError,
  roomTagCommand,
  spotCoordinateCommand,
  spotCoordinateInputError,
} from '../src/domains/bim/annotation-tools-model.ts';
import {
  OPENING_TOOLS_INVALID_KEY,
  OPENING_TOOLS_MAX_EXTENT,
  isOpeningCoordinate,
  isOpeningDecimal,
  isOpeningPositiveLength,
  isOpeningSill,
  openingFreeCommand,
  openingFreeInputError,
  openingProfileCommand,
  openingProfileInputError,
  openingProfileSlabCommand,
  openingProfileSlabInputError,
} from '../src/domains/bim/opening-tools-model.ts';
import {
  DATUM_NAME_MAX_CHARS,
  DATUM_TOOLS_INVALID_KEY,
  DATUM_TOOLS_MAX_EXTENT,
  datumName,
  isDatumCoordinate,
  projectBasePointCommand,
  scopeBoxCommand,
  scopeBoxInputError,
  scopeCropCommand,
  scopeCropInputError,
  sectionBoxCommand,
  sectionBoxInputError,
  surveyPointCommand,
} from '../src/domains/bim/datum-tools-model.ts';

const PANELS = {
  annotation: {
    component: 'domains/bim/BimAnnotationTools.tsx',
    css: 'domains/bim/annotation-tools.css',
    model: 'domains/bim/annotation-tools-model.ts',
    root: '.bim-annotationtools',
    buttons: 9,
    alerts: 9,
    runCommands: 9,
    inputs: 1,
    selects: 0,
    invalidKey: ANNOTATION_TOOLS_INVALID_KEY,
    allowed: [
      'bim.annotationtools.title',
      'bim.annotationtools.hint',
      'bim.annotationtools.roomseparator',
      'bim.annotationtools.areaboundary',
      'bim.annotationtools.propertyline',
      'bim.annotationtools.keynote',
      'bim.annotationtools.x1',
      'bim.annotationtools.y1',
      'bim.annotationtools.x2',
      'bim.annotationtools.y2',
      'bim.annotationtools.x',
      'bim.annotationtools.y',
      'bim.annotationtools.width',
      'bim.annotationtools.height',
      'bim.annotationtools.key',
      'bim.annotationtools.apply',
      'bim.annotationtools.dx',
      'bim.annotationtools.dy',
      'bim.annotationtools.name',
      'bim.annotationtools.invalid',
      'bim.item.keynote_leader',
      'bim.item.spot_coordinate',
      'bim.item.area_tag',
      'bim.item.space_tag',
      'bim.item.room_tag',
    ],
  },
  opening: {
    component: 'domains/bim/BimOpeningTools.tsx',
    css: 'domains/bim/opening-tools.css',
    model: 'domains/bim/opening-tools-model.ts',
    root: '.bim-openingtools',
    buttons: 3,
    alerts: 3,
    runCommands: 3,
    inputs: 1,
    selects: 3,
    invalidKey: OPENING_TOOLS_INVALID_KEY,
    allowed: [
      'bim.openingtools.hint',
      'bim.openingtools.profile',
      'bim.openingtools.slab',
      'bim.openingtools.free',
      'bim.openingtools.offset',
      'bim.openingtools.x',
      'bim.openingtools.y',
      'bim.openingtools.z',
      'bim.openingtools.width',
      'bim.openingtools.height',
      'bim.openingtools.depth',
      'bim.openingtools.sill',
      'bim.openingtools.host',
      'bim.openingtools.shape',
      'bim.openingtools.apply',
      'bim.openingtools.invalid',
    ],
  },
  datum: {
    component: 'domains/bim/BimDatumTools.tsx',
    css: 'domains/bim/datum-tools.css',
    model: 'domains/bim/datum-tools-model.ts',
    root: '.bim-datumtools',
    buttons: 5,
    alerts: 5,
    runCommands: 5,
    inputs: 1,
    selects: 0,
    invalidKey: DATUM_TOOLS_INVALID_KEY,
    allowed: [
      'bim.datumtools.title',
      'bim.datumtools.hint',
      'bim.datumtools.name',
      'bim.datumtools.crop_name',
      'bim.datumtools.z1',
      'bim.datumtools.z2',
      'bim.datumtools.invalid',
      'bim.openingtools.x',
      'bim.openingtools.y',
      'bim.openingtools.z',
      'bim.annotationtools.apply',
      'bim.annotationtools.x1',
      'bim.annotationtools.y1',
      'bim.annotationtools.x2',
      'bim.annotationtools.y2',
      'bim.item.project_base_point',
      'bim.item.survey_point',
      'bim.item.scope_box',
      'bim.item.section_box',
      'bim.item.scope_crop',
    ],
  },
};

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /revit|autocad|autodesk|solidworks|archicad|sketchup|yacr/i;
const IO = /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage|@tauri-apps|readFile|writeFile|node:fs/;

function stripCodeComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/^\s*\/\/.*$/gm, '');
}

function stripCssComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

function cssRules(css) {
  const out = [];
  for (const chunk of stripCssComments(css).split('}')) {
    const open = chunk.indexOf('{');
    if (open < 0) continue;
    const selector = chunk.slice(0, open).replace(/\s+/g, ' ').trim();
    if (selector === '' || selector.startsWith('@')) continue;
    out.push({ selector, body: chunk.slice(open + 1) });
  }
  return out;
}

/** Merged declarations of every rule whose selector list contains `target`. */
function declarations(css, target) {
  const out = {};
  for (const entry of cssRules(css)) {
    const parts = entry.selector.split(',').map(part => part.trim());
    if (!parts.includes(target)) continue;
    for (const part of entry.body.split(';')) {
      const colon = part.indexOf(':');
      if (colon < 0) continue;
      out[part.slice(0, colon).trim()] = part.slice(colon + 1).replace(/\s+/g, ' ').trim();
    }
  }
  return out;
}

function px(value, selector, property) {
  const number = Number.parseFloat(value ?? '');
  assert.ok(Number.isFinite(number), `${selector} has no numeric ${property} (got ${value})`);
  return number;
}

function tags(source, name) {
  return source.match(new RegExp(`<${name}\\b[^>]*>`, 'g')) ?? [];
}

test('annotation validation matches host extents, zero-length lines and size bounds', () => {
  assert.equal(ANNOTATION_TOOLS_INVALID_KEY, 'bim.annotationtools.invalid');
  assert.equal(ANNOTATION_TOOLS_MAX_EXTENT, 1_000_000);
  assert.equal(isAnnotationCoordinate(' 1000000 '), true);
  assert.equal(isAnnotationCoordinate('-1000000'), true);
  assert.equal(isAnnotationCoordinate('1000000.0001'), false);
  assert.equal(isAnnotationCoordinate('-1000000.0001'), false);
  assert.equal(isPropertyLineSize('1000000'), true);
  assert.equal(isPropertyLineSize('1000000.0001'), false);
  assert.equal(isPropertyLineSize('0'), false);

  assert.equal(
    roomSeparatorCommand({ x1: '1000000', y1: '-1000000', x2: '-1000000', y2: '1000000' }),
    'ROOMSEPARATOR 1000000 -1000000 -1000000 1000000',
  );
  for (const bad of ['1000000.0001', '-1000000.0001']) {
    assert.equal(
      roomSeparatorCommand({ x1: bad, y1: '0', x2: '1', y2: '1' }),
      null,
      `ROOMSEPARATOR x1=${bad}`,
    );
    assert.equal(
      areaBoundaryCommand({ x1: '0', y1: bad, x2: '1', y2: '1' }),
      null,
      `AREABOUNDARY y1=${bad}`,
    );
  }
  assert.equal(roomSeparatorCommand({ x1: '0', y1: '0', x2: '-0', y2: '0.0' }), null);
  assert.equal(roomSeparatorCommand({ x1: '1', y1: '2', x2: '1.0', y2: '2.00' }), null);
  assert.equal(areaBoundaryCommand({ x1: '1', y1: '2', x2: '1', y2: '2' }), null);
  assert.equal(roomSeparatorInputError({ x1: '', y1: '', x2: '', y2: '' }), null);
  assert.equal(
    roomSeparatorInputError({ x1: '1', y1: '2', x2: '1', y2: '2' }),
    ANNOTATION_TOOLS_INVALID_KEY,
  );
  assert.equal(areaBoundaryInputError({ x1: '0', y1: '0', x2: '-0', y2: '0' }), ANNOTATION_TOOLS_INVALID_KEY);

  assert.equal(
    propertyLineCommand({ x: '-1000000', y: '1000000', width: '1000000', height: '0.0001' }),
    'PROPERTYLINE -1000000 1000000 1000000 0.0001',
  );
  for (const [field, bad] of [
    ['x', '1000000.0001'],
    ['y', '-1000000.0001'],
    ['width', '1000000.0001'],
    ['height', '1000000.0001'],
  ]) {
    const input = { x: '1', y: '2', width: '3', height: '4', [field]: bad };
    assert.equal(propertyLineCommand(input), null, `PROPERTYLINE ${field}=${bad}`);
  }
  for (const bad of ['0', '-0', '-1']) {
    assert.equal(
      propertyLineCommand({ x: '1', y: '2', width: bad, height: '4' }),
      null,
      `PROPERTYLINE width=${bad}`,
    );
    assert.equal(
      propertyLineCommand({ x: '1', y: '2', width: '3', height: bad }),
      null,
      `PROPERTYLINE height=${bad}`,
    );
  }

  assert.equal(
    keynoteLeaderCommand({ x: '1000000', y: '-1000000', dx: '-1000000', dy: '1000000', key: 'A1' }),
    'KEYNOTELEADER 1000000 -1000000 -1000000 1000000 A1',
  );
  for (const bad of ['1000000.0001', '-1000000.0001']) {
    assert.equal(
      keynoteLeaderCommand({ x: bad, y: '0', dx: '1', dy: '1', key: 'A1' }),
      null,
      `KEYNOTELEADER x=${bad}`,
    );
    assert.equal(
      keynoteLeaderCommand({ x: '0', y: '0', dx: bad, dy: '1', key: 'A1' }),
      null,
      `KEYNOTELEADER dx=${bad}`,
    );
    assert.equal(
      spotCoordinateCommand({ x: '0', y: bad }),
      null,
      `SPOTCOORDINATE y=${bad}`,
    );
  }
  assert.equal(spotCoordinateCommand({ x: '1000000', y: '-1000000' }), 'SPOTCOORDINATE 1000000 -1000000');
  assert.equal(spotCoordinateInputError({ x: '1000000.0001', y: '0' }), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(keynoteLeaderInputError({ x: '1', y: '2', dx: '0', dy: '0', key: 'A1' }), ANNOTATION_TOOLS_INVALID_KEY);
  assert.equal(keynoteKey('A\u0085B'), null);
  assert.equal(keynoteKey('A\u009fB'), null);
  assert.equal(keynoteKey('"A1"'), '"A1"', 'quotes stay literal punctuation');

  for (const bad of ['1000000.0001', '-1000000.0001']) {
    assert.equal(areaTagCommand(bad, '0', 'Room'), null, `AREATAG x=${bad}`);
    assert.equal(areaTagCommand('0', bad, 'Room'), null, `AREATAG y=${bad}`);
    assert.equal(roomTagCommand(bad, '0', 'Room'), null, `ROOMTAG x=${bad}`);
  }
  assert.equal(annotationTagName('A\u0080B'), null);
  assert.equal(annotationTagName('A\u009fB'), null);
  assert.equal(annotationTagName('"Room A"'), '"Room A"', 'quotes stay literal punctuation');
  assert.equal(roomTagCommand('1', '2', '"Room A"'), 'ROOMTAG 1 2 "Room A"');
  // None of these command parsers reads a trailing keyword out of the free
  // name, so an ASSIGN-looking tail stays part of the name.
  assert.equal(roomTagCommand('1', '2', 'Room ASSIGN'), 'ROOMTAG 1 2 Room ASSIGN');
});

test('opening validation matches host extents, positive sizes and shape rules', () => {
  assert.equal(OPENING_TOOLS_INVALID_KEY, 'bim.openingtools.invalid');
  assert.equal(OPENING_TOOLS_MAX_EXTENT, 1_000_000);
  assert.equal(isOpeningCoordinate('1000000'), true);
  assert.equal(isOpeningCoordinate('1000000.0001'), false);
  assert.equal(isOpeningPositiveLength('0.0001'), true);
  assert.equal(isOpeningPositiveLength('0'), false);
  assert.equal(isOpeningPositiveLength('1000000.0001'), false);
  assert.equal(isOpeningSill('0'), true);
  assert.equal(isOpeningSill('-0.0001'), false);
  assert.equal(isOpeningDecimal('1000000'), true);

  assert.equal(
    openingProfileCommand({ offset: '600', width: '1200', height: '1200', sill: '0', shape: 'CIRCLE' }),
    'OPENINGPROFILE 600 1200 1200 0 CIRCLE',
  );
  assert.equal(
    openingProfileCommand({ offset: '10', width: '20', height: '30', sill: '+0', shape: ' ellipse ' }),
    'OPENINGPROFILE 10 20 30 +0 ELLIPSE',
  );
  assert.equal(
    openingProfileCommand({ offset: '10', width: '20', height: '11', sill: '0', shape: 'ARCH' }),
    'OPENINGPROFILE 10 20 11 0 ARCH',
  );
  // Zero/negative/over-bound sizes and a negative sill are refused before the
  // host would reject them.
  for (const [field, bad] of [
    ['width', '0'],
    ['width', '-0'],
    ['width', '-1'],
    ['width', '1000000.0001'],
    ['height', '0'],
    ['height', '-1'],
    ['height', '1000000.0001'],
    ['sill', '-0.0001'],
    ['offset', '1e3'],
  ]) {
    const input = { offset: '10', width: '20', height: '30', sill: '0', shape: 'ELLIPSE', [field]: bad };
    assert.equal(openingProfileCommand(input), null, `OPENINGPROFILE ${field}=${bad}`);
  }
  // Offset is measured from the wall start; the centre must be at least
  // width/2, and CIRCLE/ARCH carry their host shape rules.
  assert.equal(
    openingProfileCommand({ offset: '9.999', width: '20', height: '30', sill: '0', shape: 'ELLIPSE' }),
    null,
  );
  assert.equal(
    openingProfileCommand({ offset: '10', width: '20', height: '20.001', sill: '0', shape: 'CIRCLE' }),
    null,
  );
  assert.equal(
    openingProfileCommand({ offset: '10', width: '20', height: '10', sill: '0', shape: 'ARCH' }),
    null,
  );
  assert.equal(
    openingProfileCommand({ offset: '10', width: '20', height: '30', sill: '0', shape: 'ELLIPSE' }),
    'OPENINGPROFILE 10 20 30 0 ELLIPSE',
  );

  assert.equal(
    openingProfileSlabCommand({ host: 'FLOOR', x: '1', y: '-2.5', width: '4', depth: '4', shape: 'CIRCLE' }),
    'OPENINGPROFILESLAB FLOOR 1 -2.5 4 4 CIRCLE',
  );
  assert.equal(
    openingProfileSlabCommand({ host: 'ROOF', x: '1', y: '2', width: '4', depth: '5', shape: 'ELLIPSE' }),
    'OPENINGPROFILESLAB ROOF 1 2 4 5 ELLIPSE',
  );
  for (const [field, bad] of [
    ['width', '0'],
    ['width', '-1'],
    ['width', '1000000.0001'],
    ['depth', '0'],
    ['depth', '-1'],
    ['depth', '1000000.0001'],
  ]) {
    const input = { host: 'FLOOR', x: '1', y: '2', width: '4', depth: '4', shape: 'CIRCLE', [field]: bad };
    assert.equal(openingProfileSlabCommand(input), null, `OPENINGPROFILESLAB ${field}=${bad}`);
  }
  assert.equal(
    openingProfileSlabCommand({ host: 'FLOOR', x: '1', y: '2', width: '4', depth: '5', shape: 'CIRCLE' }),
    null,
  );

  assert.equal(
    openingFreeCommand({ x: '1000000', y: '-1000000', z: '0', width: '1', depth: '2', height: '3' }),
    'OPENINGFREE 1000000 -1000000 0 1 2 3',
  );
  for (const bad of ['1000000.0001', '-1000000.0001']) {
    for (const field of ['x', 'y', 'z']) {
      const input = { x: '1', y: '2', z: '3', width: '4', depth: '5', height: '6', [field]: bad };
      assert.equal(openingFreeCommand(input), null, `OPENINGFREE ${field}=${bad}`);
    }
  }
  for (const field of ['width', 'depth', 'height']) {
    for (const bad of ['0', '-1', '1000000.0001']) {
      const input = { x: '1', y: '2', z: '3', width: '4', depth: '5', height: '6', [field]: bad };
      assert.equal(openingFreeCommand(input), null, `OPENINGFREE ${field}=${bad}`);
    }
  }

  assert.equal(openingProfileInputError({ offset: '', width: '', height: '', sill: '', shape: 'CIRCLE' }), null);
  assert.equal(
    openingProfileInputError({ offset: '1', width: '', height: '', sill: '', shape: 'CIRCLE' }),
    OPENING_TOOLS_INVALID_KEY,
  );
  assert.equal(openingProfileSlabInputError({ host: 'FLOOR', x: '', y: '', width: '', depth: '', shape: 'CIRCLE' }), null);
  assert.equal(
    openingProfileSlabInputError({ host: 'FLOOR', x: '1', y: '', width: '', depth: '', shape: 'CIRCLE' }),
    OPENING_TOOLS_INVALID_KEY,
  );
  assert.equal(openingFreeInputError({ x: '', y: '', z: '', width: '', depth: '', height: '' }), null);
  assert.equal(
    openingFreeInputError({ x: '1', y: '', z: '', width: '', depth: '', height: '' }),
    OPENING_TOOLS_INVALID_KEY,
  );
});

test('datum validation matches host extents, zero extents and scope-box name joins', () => {
  assert.equal(DATUM_TOOLS_INVALID_KEY, 'bim.datumtools.invalid');
  assert.equal(DATUM_TOOLS_MAX_EXTENT, 1_000_000);
  assert.equal(DATUM_NAME_MAX_CHARS, 64);
  assert.equal(isDatumCoordinate('1000000'), true);
  assert.equal(isDatumCoordinate('1000000.0001'), false);

  assert.equal(
    projectBasePointCommand({ x: '1000000', y: '-1000000', z: '0' }),
    'PROJECTBASEPOINT 1000000 -1000000 0',
  );
  assert.equal(surveyPointCommand({ x: '0', y: '0', z: '0' }), 'SURVEYPOINT 0 0 0');
  assert.equal(projectBasePointCommand({ x: '1000000.0001', y: '0', z: '0' }), null);
  assert.equal(surveyPointCommand({ x: '0', y: '-1000000.0001', z: '0' }), null);

  assert.equal(
    scopeBoxCommand({ x1: '0', y1: '0', x2: '1', y2: '1', name: '  Box   One  ' }),
    'SCOPEBOX 0 0 1 1 Box One',
  );
  assert.equal(
    scopeBoxCommand({ x1: '1', y1: '1', x2: '0', y2: '0', name: 'Box' }),
    'SCOPEBOX 1 1 0 0 Box',
  );
  assert.equal(scopeBoxCommand({ x1: '0', y1: '0', x2: '1', y2: '1', name: '   ' }), 'SCOPEBOX 0 0 1 1');
  assert.equal(scopeBoxCommand({ x1: '1000000.0001', y1: '0', x2: '1', y2: '1', name: '' }), null);
  assert.equal(scopeBoxCommand({ x1: '0', y1: '0', x2: '1', y2: '1000000.0001', name: '' }), null);
  assert.equal(scopeBoxCommand({ x1: '0', y1: '0', x2: '-0', y2: '1', name: '' }), null);
  assert.equal(scopeBoxCommand({ x1: '0', y1: '0', x2: '1', y2: '1.0', name: '' }), null);

  assert.equal(
    sectionBoxCommand({ x1: '0', y1: '1', z1: '2', x2: '3', y2: '4', z2: '5' }),
    'SECTIONBOX 0 1 2 3 4 5',
  );
  assert.equal(
    sectionBoxCommand({ x1: '1000000', y1: '-1000000', z1: '0', x2: '-1000000', y2: '1000000', z2: '1' }),
    'SECTIONBOX 1000000 -1000000 0 -1000000 1000000 1',
  );
  assert.equal(sectionBoxCommand({ x1: '1000000.0001', y1: '0', z1: '0', x2: '1', y2: '1', z2: '1' }), null);
  assert.equal(sectionBoxCommand({ x1: '0', y1: '0', z1: '0', x2: '1', y2: '1', z2: '0' }), null);

  assert.equal(datumName('Box  One'), 'Box One');
  assert.equal(datumName('Box\u00a0One'), 'Box One');
  assert.equal(datumName('A\tB'), null);
  assert.equal(datumName('A\u0080B'), null);
  assert.equal(datumName('A\u009fB'), null);
  assert.equal(datumName('a'.repeat(64)), 'a'.repeat(64));
  assert.equal(datumName('a'.repeat(65)), null);
  assert.equal(datumName('😀'.repeat(64)), '😀'.repeat(64));
  assert.equal(datumName('😀'.repeat(65)), null);
  assert.equal(datumName('"Zone A"'), '"Zone A"', 'quotes stay literal punctuation');
  assert.equal(scopeCropCommand({ name: '  Box   One  ' }), 'SCOPECROP Box One');
  assert.equal(scopeCropCommand({ name: '"Zone A"' }), 'SCOPECROP "Zone A"');
  assert.equal(scopeCropCommand({ name: 'A\u0085B' }), null);
  assert.equal(scopeCropCommand({ name: 'Box ASSIGN' }), 'SCOPECROP Box ASSIGN');

  assert.equal(scopeBoxInputError({ x1: '', y1: '', x2: '', y2: '', name: '   ' }), null);
  assert.equal(scopeBoxInputError({ x1: '', y1: '', x2: '', y2: '', name: 'Zone A' }), DATUM_TOOLS_INVALID_KEY);
  assert.equal(scopeBoxInputError({ x1: '0', y1: '0', x2: '0', y2: '1', name: '' }), DATUM_TOOLS_INVALID_KEY);
  assert.equal(scopeBoxInputError({ x1: '0', y1: '0', x2: '1', y2: '1', name: 'a'.repeat(65) }), DATUM_TOOLS_INVALID_KEY);
  assert.equal(sectionBoxInputError({ x1: '', y1: '', z1: '', x2: '', y2: '', z2: '' }), null);
  assert.equal(sectionBoxInputError({ x1: '0', y1: '0', z1: '0', x2: '1', y2: '1', z2: '0' }), DATUM_TOOLS_INVALID_KEY);
  assert.equal(scopeCropInputError({ name: '' }), null);
  assert.equal(scopeCropInputError({ name: '   ' }), null);
  assert.equal(scopeCropInputError({ name: 'Zone A' }), null);
  assert.equal(scopeCropInputError({ name: 'A\u0080B' }), DATUM_TOOLS_INVALID_KEY);
});

test('every input and button exposes a name, tooltip, invalid state and honest gate', async () => {
  for (const [name, panel] of Object.entries(PANELS)) {
    const source = await readModule(panel.component);
    const buttons = tags(source, 'button');
    assert.equal(buttons.length, panel.buttons, `${name} button count`);
    for (const button of buttons) {
      assert.match(button, /type="button"/, `${name}: button must not submit`);
      assert.match(button, /aria-label=/, `${name}: button lacks aria-label`);
      assert.match(button, /title=/, `${name}: button lacks title`);
      assert.match(button, /disabled=/, `${name}: button lacks disabled gate`);
    }
    assert.equal((source.match(/disabled=\{[^}]*=== null\}/g) ?? []).length, panel.buttons, name);
    const inputs = tags(source, 'input');
    assert.equal(inputs.length, panel.inputs, `${name} input helper count`);
    for (const input of inputs) {
      assert.match(input, /title=/, `${name}: input lacks title`);
      assert.match(input, /aria-label=/, `${name}: input lacks aria-label`);
      assert.match(input, /aria-invalid=/, `${name}: input lacks aria-invalid`);
    }
    const selects = tags(source, 'select');
    assert.equal(selects.length, panel.selects, `${name} select count`);
    for (const select of selects) {
      assert.match(select, /title=/, `${name}: select lacks title`);
      assert.match(select, /aria-label=/, `${name}: select lacks aria-label`);
    }
    assert.equal((source.match(/role="alert"/g) ?? []).length, panel.alerts, `${name} alert count`);
    assert.equal((source.match(/shell\.runCommand\(/g) ?? []).length, panel.runCommands, name);
    assert.equal((source.match(/\bt\([a-zA-Z]+Error\)/g) ?? []).length, panel.alerts, name);
    assert.ok(source.includes(`t('${panel.invalidKey}')`), `${name} uses its invalid key in a title`);
    assert.ok(source.includes('aria-invalid={invalid ? true : undefined}'), name);
    assert.doesNotMatch(source, /<form\b|onSubmit=|onKeyDown=/, name);
    assert.doesNotMatch(source, /\bsetStatus\s*\(|\bsetError\s*\(|\bsetSuccess\s*\(/, name);
  }
});

test('panels stay pure, status-free, list-free and add no catalog keys', async () => {
  const catalogs = {
    'zh-CN': await readCatalog('zh-CN'),
    en: await readCatalog('en'),
  };
  for (const [name, panel] of Object.entries(PANELS)) {
    const source = await readModule(panel.component);
    const model = await readModule(panel.model);
    for (const text of [source, model]) {
      assert.doesNotMatch(text, IO, `${name} reaches I/O`);
      assert.doesNotMatch(text, CJK, `${name} carries hard-coded CJK`);
      assert.doesNotMatch(text, PRODUCT, `${name} names a product`);
      assert.doesNotMatch(text, /\bTODO\b|\bFIXME\b|\bHACK\b|\bXXX\b/, `${name} has a developer note`);
      assert.doesNotMatch(text, /shell\.status\s*=(?!=)|shell\.status\.\w+\s*=(?!=)|shell\.status\s*\[[^\]]*\]\s*=(?!=)|Object\.assign\(shell\.status/, `${name} writes shell.status`);
    }
    assert.doesNotMatch(source, /<ul\b|<ol\b|<li\b/, `${name} must not grow a list`);
    assert.doesNotMatch(model, /from ['"]|require\s*\(/, `${name} model imports something`);

    const text = stripCodeComments(source) + '\n' + stripCodeComments(model);
    const referenced = new Set();
    for (const match of text.matchAll(/\bbim\.[a-z0-9_]+\.[a-z0-9_]+\b/g)) {
      referenced.add(match[0]);
    }
    assert.ok(referenced.size > 0, `${name} references no key`);
    const allowed = new Set(panel.allowed);
    for (const key of referenced) {
      assert.ok(allowed.has(key), `${name} invented or borrowed an unexpected key: ${key}`);
      for (const locale of ['zh-CN', 'en']) {
        const copy = catalogs[locale][key];
        assert.equal(typeof copy, 'string', `${name} ${locale} missing key ${key}`);
        assert.ok(copy.trim().length > 0, `${name} ${locale} empty key ${key}`);
      }
    }
  }
});

test('stylesheets stay scoped, wrap in a narrow tray and keep 22px controls', async () => {
  for (const [name, panel] of Object.entries(PANELS)) {
    const css = await readModule(panel.css);
    const rules = cssRules(css);
    assert.ok(rules.length > 0, `${name} has no rules`);
    for (const entry of rules) {
      for (const part of entry.selector.split(',')) {
        assert.ok(
          part.trim().startsWith(panel.root),
          `${name} selector escaped ${panel.root}: ${part.trim()}`,
        );
      }
    }
    const root = declarations(css, panel.root);
    assert.equal(root['min-width'], '0', `${name} root min-width`);
    assert.equal(root['max-width'], '100%', `${name} root max-width`);
    const fields = declarations(css, `${panel.root}__fields`);
    assert.equal(fields['flex-wrap'], 'wrap', `${name} fields wrap`);
    assert.equal(fields['min-width'], '0', `${name} fields min-width`);
    assert.equal(fields['max-width'], '100%', `${name} fields max-width`);
    const field = declarations(css, `${panel.root}__field`);
    assert.equal(field['min-width'], '0', `${name} field min-width`);
    assert.equal(field['max-width'], '100%', `${name} field max-width`);
    const title = declarations(css, `${panel.root}__group-title`);
    assert.equal(title['overflow-wrap'], 'anywhere', `${name} group title wraps`);
    const error = declarations(css, `${panel.root}__error`);
    assert.equal(error['overflow-wrap'], 'anywhere', `${name} error wraps`);
    const inputSelector = `${panel.root}__field ${panel.root}__input`;
    const input = declarations(css, inputSelector);
    assert.ok(px(input.height, inputSelector, 'height') >= 22, `${name} input height >= 22px`);
    assert.equal(input['max-width'], '100%', `${name} input max-width`);
    assert.equal(input['min-width'], '0', `${name} input min-width`);
    if (panel.selects > 0) {
      const selectSelector = `${panel.root}__field ${panel.root}__select`;
      const select = declarations(css, selectSelector);
      assert.ok(px(select.height, selectSelector, 'height') >= 22, `${name} select height >= 22px`);
      assert.equal(select['max-width'], '100%', `${name} select max-width`);
      assert.equal(select['min-width'], '0', `${name} select min-width`);
    }
  }

  // Shared dock action buttons already keep a 24px minimum hit target; the
  // panel stylesheets never shrink them.
  const dockCss = await readModule('domains/bim/dock.css');
  const action = declarations(dockCss, '.bim-dock .concept-panel__action');
  assert.ok(px(action['min-height'], 'action', 'min-height') >= 24, 'action height >= 24px');
});
