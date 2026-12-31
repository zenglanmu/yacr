// The BIM curtain-grid-tools panel: pure command construction, component
// source contract, stylesheet scope, tray/ribbon wiring and the Massing tab
// fit.
//
// The host owns the curtain grid geometry, its frame naming and every refusal;
// these tests pin the line the panel emits, the input gates and the
// source-level facts a UI edit could otherwise break. The i18n catalogs are
// shared with the rest of the shell, so this suite never pins a key total.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  CURTAIN_GRID_FIELDS,
  CURTAIN_GRID_MATERIAL_MAX_CHARS,
  CURTAIN_GRID_NAME_MAX_CHARS,
  CURTAIN_GRID_TOOLS_INVALID_KEY,
  CURTAIN_GRID_TOOLS_MAX_EXTENT,
  curtainGridCommand,
  curtainGridFieldValid,
  curtainGridInputError,
  curtainGridMaterial,
  curtainGridName,
  isCurtainGridCoordinate,
  isCurtainGridPositiveLength,
  isCurtainGridSignedDecimal,
} from '../src/domains/bim/curtaingrid-tools-model.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';
import { offeredPanels } from '../src/ribbon/ribbon-model.ts';
import { ribbonBandOverflow } from '../src/ribbon/ribbon-overflow.ts';
import {
  bimTabRibbonMetrics,
  bodyOf,
  declarations,
  panelsWidth,
  px,
  rules,
} from './helpers-bim-ribbon.ts';

const BAD_DECIMALS = [
  '', '   ', 'NaN', 'Infinity', '-Infinity', '1e3', '1E3', '1e-3', '.5', '1.',
  '--1', '1 2', '0x10', '1,5', '1_000', '\u0000', '\n', '\t', '9'.repeat(400),
];

const VALID = {
  x: '1',
  y: '-2',
  z: '3.5',
  width: '+5',
  height: '4',
  spacing: '600',
  mullion: '0.05',
  depth: '0.1',
};

const NEGATIVE_SIZES = ['0', '-0', '+0', '-1', '1000000.0001'];

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /revit|autocad|autodesk|solidworks|archicad|sketchup|yacr/i;
const IO = /\bfetch\s*\(|\binvoke\s*\(|XMLHttpRequest|localStorage|sessionStorage|@tauri-apps|readFile|writeFile|node:fs|pickFile/;

test('curtain grid coordinates and sizes follow the shared decimal and extent contract', () => {
  assert.equal(CURTAIN_GRID_TOOLS_INVALID_KEY, 'bim.curtaingrid.invalid');
  assert.equal(CURTAIN_GRID_TOOLS_MAX_EXTENT, 1_000_000);
  for (const good of ['0', '1', '+1', '-1', '-1.25', '+0.5', '0001.50', '-0']) {
    assert.equal(isCurtainGridSignedDecimal(good), true, JSON.stringify(good));
  }
  for (const bad of BAD_DECIMALS) {
    assert.equal(isCurtainGridSignedDecimal(bad), false, JSON.stringify(bad));
  }
  for (const bad of ['+', '-', '.', '1.2.3', '--0.5', '+ 1', '1\r']) {
    assert.equal(isCurtainGridSignedDecimal(bad), false, JSON.stringify(bad));
  }
  assert.equal(isCurtainGridCoordinate(' 1000000 '), true);
  assert.equal(isCurtainGridCoordinate('-1000000'), true);
  assert.equal(isCurtainGridCoordinate('1000000.0001'), false);
  assert.equal(isCurtainGridCoordinate('-1000000.0001'), false);
  assert.equal(isCurtainGridCoordinate(''), false);
  assert.equal(isCurtainGridPositiveLength('0.0001'), true);
  assert.equal(isCurtainGridPositiveLength('1000000'), true);
  assert.equal(isCurtainGridPositiveLength('1000000.0001'), false);
  for (const bad of NEGATIVE_SIZES) {
    assert.equal(isCurtainGridPositiveLength(bad), false, bad);
  }
});

test('the panel exposes the thirteen contracted fields in command order', () => {
  assert.equal(CURTAIN_GRID_FIELDS.length, 13);
  assert.deepEqual(
    CURTAIN_GRID_FIELDS.map(field => field.key),
    [
      'x', 'y', 'z', 'width', 'height', 'spacing', 'mullion', 'depth',
      'panel', 'xpos', 'zpos', 'material', 'name',
    ],
  );
  assert.deepEqual(
    CURTAIN_GRID_FIELDS.map(field => field.labelKey),
    [
      'bim.mullion.x',
      'bim.mullion.y',
      'bim.mullion.z',
      'bim.mullion.width',
      'bim.mullion.height',
      'bim.curtaingrid.spacing',
      'bim.mullion.title',
      'bim.mullion.depth',
      'bim.curtaingrid.panel',
      'bim.curtaingrid.xpos',
      'bim.curtaingrid.zpos',
      'bim.curtaingrid.material',
      'bim.curtaingrid.name',
    ],
  );
  assert.deepEqual(
    CURTAIN_GRID_FIELDS.map(field => field.kind),
    [
      'coordinate',
      'coordinate',
      'coordinate',
      'positive-length',
      'positive-length',
      'positive-length',
      'positive-length',
      'positive-length',
      'positive-length',
      'positions',
      'positions',
      'material',
      'name',
    ],
  );
  assert.deepEqual(
    CURTAIN_GRID_FIELDS.map(field => field.optional === true),
    [false, false, false, false, false, false, false, false, true, true, true, true, true],
    'only the trailing panel, position, material and name fields are optional',
  );
  const x = CURTAIN_GRID_FIELDS[0];
  const width = CURTAIN_GRID_FIELDS[3];
  const panel = CURTAIN_GRID_FIELDS[8];
  const xpos = CURTAIN_GRID_FIELDS[9];
  const zpos = CURTAIN_GRID_FIELDS[10];
  const material = CURTAIN_GRID_FIELDS[11];
  const name = CURTAIN_GRID_FIELDS[12];
  assert.equal(curtainGridFieldValid(x, '-12.5'), true);
  assert.equal(curtainGridFieldValid(x, '1000000.0001'), false);
  assert.equal(curtainGridFieldValid(width, '0.0001'), true);
  assert.equal(curtainGridFieldValid(width, '0'), false);
  assert.equal(panel.key, 'panel');
  assert.equal(panel.labelKey, 'bim.curtaingrid.panel');
  assert.equal(panel.kind, 'positive-length');
  assert.equal(panel.optional, true);
  assert.equal(curtainGridFieldValid(panel, ''), true, 'a blank optional panel is valid');
  assert.equal(curtainGridFieldValid(panel, '   '), true, 'a blank optional panel is valid');
  assert.equal(curtainGridFieldValid(panel, ' 0.05 '), true);
  for (const bad of ['0', '-0', '-1', 'NaN', 'Infinity', '1e3', 'abc', '1000000.0001']) {
    assert.equal(curtainGridFieldValid(panel, bad), false, `panel=${bad}`);
  }
  assert.equal(xpos.key, 'xpos');
  assert.equal(xpos.labelKey, 'bim.curtaingrid.xpos');
  assert.equal(xpos.kind, 'positions');
  assert.equal(xpos.optional, true);
  assert.equal(zpos.key, 'zpos');
  assert.equal(zpos.labelKey, 'bim.curtaingrid.zpos');
  assert.equal(zpos.kind, 'positions');
  assert.equal(zpos.optional, true);
  for (const field of [xpos, zpos]) {
    assert.equal(curtainGridFieldValid(field, ''), true, 'a blank optional position list is valid');
    assert.equal(curtainGridFieldValid(field, '   '), true, 'a blank optional position list is valid');
    assert.equal(curtainGridFieldValid(field, ' 0 2.5 '), true);
    assert.equal(curtainGridFieldValid(field, '0, 2.5'), true, 'commas separate positions');
    assert.equal(curtainGridFieldValid(field, '+0 1 1000000'), true, 'values up to the extent bound');
    for (const bad of [
      '0', '1 1', '2 1', '-1 2', '0,,2', ',0 2', '0 2,', 'NaN 2', 'Infinity 2', '1e3 2',
      '.5 2', '1. 2', 'abc 2', '1000000.0001 1000000',
    ]) {
      assert.equal(curtainGridFieldValid(field, bad), false, `${field.key}=${bad}`);
    }
  }
  assert.equal(material.key, 'material');
  assert.equal(material.labelKey, 'bim.curtaingrid.material');
  assert.equal(material.kind, 'material');
  assert.equal(material.optional, true);
  assert.equal(curtainGridFieldValid(material, ''), true, 'a blank optional material is valid');
  assert.equal(curtainGridFieldValid(material, '   '), true, 'a blank optional material is valid');
  for (const good of [
    '  Glass A  ', 'Low-E Glass', 'a'.repeat(64), 'PANEL', 'XPOS ZPOS', 'Glass NameX',
  ]) {
    assert.equal(curtainGridFieldValid(material, good), true, `material=${good}`);
  }
  for (const bad of [
    'a'.repeat(65), 'NAME', 'name', 'Name', 'Glass NAME', 'Glass  Name  Panel',
    'A\u0000B', 'A\tB', 'A\nB', '\u007f', 'A\u009fB', 'A\u2028B', 'A\u2029B',
  ]) {
    assert.equal(curtainGridFieldValid(material, bad), false, `material=${JSON.stringify(bad)}`);
  }
  assert.equal(name.key, 'name');
  assert.equal(name.labelKey, 'bim.curtaingrid.name');
  assert.equal(name.kind, 'name');
  assert.equal(name.optional, true);
  assert.equal(curtainGridFieldValid(name, ''), true, 'a blank optional name is valid');
  assert.equal(curtainGridFieldValid(name, '   '), true, 'a blank optional name is valid');
  assert.equal(curtainGridFieldValid(name, '  Corner   Post '), true);
  assert.equal(curtainGridFieldValid(name, 'a'.repeat(64)), true);
  for (const bad of [
    'a'.repeat(65), 'A\u0000B', 'A\tB', 'A\nB', '\u007f', 'A\u009fB', 'A\u2028B', 'A\u2029B',
  ]) {
    assert.equal(curtainGridFieldValid(name, bad), false, `name=${JSON.stringify(bad)}`);
  }
});

test('curtain grid emits CURTAINGRID x y z width height spacing mullion depth with an optional PANEL tail', () => {
  assert.equal(
    curtainGridCommand(VALID),
    'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1',
  );
  assert.equal(
    curtainGridCommand({
      x: ' 1000000 ',
      y: ' -1000000 ',
      z: ' 0.0001 ',
      width: ' 1000000 ',
      height: ' 0.0001 ',
      spacing: ' +2 ',
      mullion: ' 0.5 ',
      depth: ' 0.25 ',
    }),
    'CURTAINGRID 1000000 -1000000 0.0001 1000000 0.0001 +2 0.5 0.25',
  );
  assert.equal(
    curtainGridCommand({
      x: '-0', y: '+0', z: '0', width: '1', height: '2', spacing: '3', mullion: '4', depth: '5',
    }),
    'CURTAINGRID -0 +0 0 1 2 3 4 5',
  );
  assert.equal(
    curtainGridCommand({ ...VALID, name: 'Frame' }),
    'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1 NAME Frame',
    'a non-blank name appends the NAME tail',
  );
  for (const blank of [undefined, '', '   ', ' \t ']) {
    assert.equal(
      curtainGridCommand({ ...VALID, panel: blank }),
      'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1',
      `a blank panel ${JSON.stringify(blank)} keeps the historical command verbatim`,
    );
  }
  assert.equal(
    curtainGridCommand({ ...VALID, panel: '0.05' }),
    'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1 PANEL 0.05',
  );
  assert.equal(
    curtainGridCommand({ ...VALID, panel: ' 0.05 ' }),
    'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1 PANEL 0.05',
    'the panel token is trimmed, not quoted',
  );
  assert.equal(
    curtainGridCommand({
      x: '-0', y: '+0', z: '0', width: '1', height: '2', spacing: '3', mullion: '4', depth: '5',
      panel: ' 1000000 ',
    }),
    'CURTAINGRID -0 +0 0 1 2 3 4 5 PANEL 1000000',
  );
  assert.equal(
    curtainGridCommand({ ...VALID, panel: '0.0001' }),
    'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1 PANEL 0.0001',
  );
  for (const bad of [
    '0', '-0', '+0', '-1', '-0.05', 'NaN', 'Infinity', '-Infinity', '∞', '1e3', '.5', '1.',
    'abc', '1 2', '0x10', '1,5', '1000000.0001', '-1000000.0001', '9'.repeat(400),
  ]) {
    assert.equal(
      curtainGridCommand({ ...VALID, panel: bad }),
      null,
      `panel=${JSON.stringify(bad)}`,
    );
  }
  for (const bad of BAD_DECIMALS.filter(token => token.trim() !== '')) {
    assert.equal(
      curtainGridCommand({ ...VALID, panel: bad }),
      null,
      `panel=${JSON.stringify(bad)}`,
    );
  }
  for (const bad of NEGATIVE_SIZES) {
    assert.equal(curtainGridCommand({ ...VALID, panel: bad }), null, `panel=${bad}`);
  }
  for (const field of ['x', 'y', 'z']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(
        curtainGridCommand({ ...VALID, [field]: bad }),
        null,
        `${field}=${JSON.stringify(bad)}`,
      );
    }
    for (const bad of ['1000000.0001', '-1000000.0001']) {
      assert.equal(curtainGridCommand({ ...VALID, [field]: bad }), null, `${field}=${bad}`);
    }
  }
  for (const field of ['width', 'height', 'spacing', 'mullion', 'depth']) {
    for (const bad of BAD_DECIMALS) {
      assert.equal(
        curtainGridCommand({ ...VALID, [field]: bad }),
        null,
        `${field}=${JSON.stringify(bad)}`,
      );
    }
    for (const bad of NEGATIVE_SIZES) {
      assert.equal(curtainGridCommand({ ...VALID, [field]: bad }), null, `${field}=${bad}`);
    }
  }
  assert.equal(
    curtainGridCommand({
      x: '1', y: '2', z: '3', width: '4', height: '5', spacing: '6', mullion: '7',
    }),
    null,
    'a missing depth field is refused',
  );
  assert.equal(curtainGridCommand({ ...VALID, spacing: undefined }), null);
  assert.equal(curtainGridCommand({}), null);
});

test('curtain grid appends optional XPOS and ZPOS position tails in PANEL, XPOS, ZPOS order', () => {
  const base = 'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1';
  assert.equal(curtainGridCommand(VALID), base, 'no new field keeps the old command verbatim');
  assert.equal(curtainGridCommand({ ...VALID, xpos: undefined, zpos: undefined }), base);
  for (const blank of [undefined, '', '   ', ' \t ']) {
    assert.equal(curtainGridCommand({ ...VALID, xpos: blank }), base, `blank xpos ${JSON.stringify(blank)}`);
    assert.equal(curtainGridCommand({ ...VALID, zpos: blank }), base, `blank zpos ${JSON.stringify(blank)}`);
    assert.equal(
      curtainGridCommand({ ...VALID, panel: '', xpos: blank, zpos: blank }),
      base,
      `all optional fields blank ${JSON.stringify(blank)} keep the old command verbatim`,
    );
  }
  assert.equal(curtainGridCommand({ ...VALID, xpos: '0 2.5 5' }), `${base} XPOS 0 2.5 5`);
  assert.equal(curtainGridCommand({ ...VALID, zpos: '0 4' }), `${base} ZPOS 0 4`);
  assert.equal(
    curtainGridCommand({ ...VALID, xpos: '0 2.5 5', zpos: '0 1 4' }),
    `${base} XPOS 0 2.5 5 ZPOS 0 1 4`,
  );
  assert.equal(
    curtainGridCommand({ ...VALID, panel: '0.05', xpos: '0 2.5 5', zpos: '0 4' }),
    `${base} PANEL 0.05 XPOS 0 2.5 5 ZPOS 0 4`,
    'PANEL precedes XPOS before ZPOS',
  );
  assert.equal(
    curtainGridCommand({ ...VALID, panel: '0.05', zpos: '0 4' }),
    `${base} PANEL 0.05 ZPOS 0 4`,
  );
  assert.equal(
    curtainGridCommand({ ...VALID, panel: '0.05', xpos: '0 2.5' }),
    `${base} PANEL 0.05 XPOS 0 2.5`,
  );
  assert.equal(
    curtainGridCommand({ ...VALID, xpos: '0 2.5 5', zpos: '' }),
    `${base} XPOS 0 2.5 5`,
    'a blank ZPOS omits only its own tail',
  );
  assert.equal(
    curtainGridCommand({ ...VALID, xpos: '', zpos: '0 4' }),
    `${base} ZPOS 0 4`,
    'a blank XPOS omits only its own tail',
  );
  // Spaces, commas and mixed separators all normalize to single spaces.
  assert.equal(curtainGridCommand({ ...VALID, xpos: '0,2.5,5' }), `${base} XPOS 0 2.5 5`);
  assert.equal(curtainGridCommand({ ...VALID, xpos: '0, 2.5 5' }), `${base} XPOS 0 2.5 5`);
  assert.equal(curtainGridCommand({ ...VALID, xpos: '0 , 2.5   5' }), `${base} XPOS 0 2.5 5`);
  assert.equal(curtainGridCommand({ ...VALID, zpos: ' 0 ,1, 4 ' }), `${base} ZPOS 0 1 4`);
  // Explicit plus signs, decimals, zero and the axis endpoint are preserved verbatim.
  assert.equal(curtainGridCommand({ ...VALID, xpos: ' +0 2.50 +5 ' }), `${base} XPOS +0 2.50 +5`);
  assert.equal(curtainGridCommand({ ...VALID, zpos: '0.0 4.0' }), `${base} ZPOS 0.0 4.0`);
  assert.equal(curtainGridCommand({ ...VALID, xpos: '0 5' }), `${base} XPOS 0 5`);
  assert.equal(curtainGridCommand({ ...VALID, zpos: '0 4' }), `${base} ZPOS 0 4`);
  assert.equal(
    curtainGridCommand({ ...VALID, xpos: '0 1 2 3 4 5' }),
    `${base} XPOS 0 1 2 3 4 5`,
    'a position list may carry more than two tokens',
  );
});

test('curtain grid refuses malformed, non-increasing or out-of-axis XPOS and ZPOS lists', () => {
  const base = 'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1';
  const badLists = [
    '0', '+0', '1 1', '2 1', '0 2 2', '0 2 1', '0 +0',
    '-1 2', '-0.5 1', '0 -1', 'NaN 2', 'Infinity 2', '-Infinity 2', '1e1 2', '1E1 2',
    '.5 2', '1. 2', 'abc 2', '0 2abc', '0x10 2', '1,5 2', '0,,2', '0, ,2', ',0 2',
    '0 2,', ',,0 2', '0 ++2', '0 2.5.5', '0 2.5,', '0,2,,3', '0 1 2 3 4 5,',
  ];
  for (const bad of badLists) {
    assert.equal(curtainGridCommand({ ...VALID, xpos: bad }), null, `xpos=${JSON.stringify(bad)}`);
    assert.equal(curtainGridCommand({ ...VALID, zpos: bad }), null, `zpos=${JSON.stringify(bad)}`);
  }
  // X positions are bounded by width (+5); Z positions by height (4).
  assert.equal(curtainGridCommand({ ...VALID, xpos: '0 5' }), `${base} XPOS 0 5`);
  assert.equal(curtainGridCommand({ ...VALID, zpos: '0 4' }), `${base} ZPOS 0 4`);
  for (const bad of ['0 5.0001', '5 6', '0 6', '4 6', '-0.0001 1', '0 1000000.0001']) {
    assert.equal(curtainGridCommand({ ...VALID, xpos: bad }), null, `xpos=${bad}`);
  }
  for (const bad of ['0 4.0001', '4 5', '0 5', '5 6', '3 3.5 4.5', '0 1000000.0001']) {
    assert.equal(curtainGridCommand({ ...VALID, zpos: bad }), null, `zpos=${bad}`);
  }
  assert.equal(
    curtainGridCommand({ ...VALID, xpos: '0 5' }),
    `${base} XPOS 0 5`,
    'x width bound is width even when it exceeds height',
  );
  assert.equal(
    curtainGridCommand({ ...VALID, zpos: '0 4' }),
    `${base} ZPOS 0 4`,
    'z height bound is height even when it is below width',
  );
  assert.equal(curtainGridCommand({ ...VALID, panel: '0.05', xpos: '0' }), null);
  assert.equal(curtainGridCommand({ ...VALID, xpos: '0 2', zpos: '0' }), null);
  assert.equal(curtainGridCommand({ ...VALID, xpos: '0 2', zpos: '4 3' }), null);
  // The bound follows the parsed width/height token, not a fixed constant.
  assert.equal(
    curtainGridCommand({ ...VALID, width: '10', xpos: '0 10' }),
    'CURTAINGRID 1 -2 3.5 10 4 600 0.05 0.1 XPOS 0 10',
  );
  assert.equal(
    curtainGridCommand({ ...VALID, height: '8', zpos: '0 8' }),
    'CURTAINGRID 1 -2 3.5 +5 8 600 0.05 0.1 ZPOS 0 8',
  );
});

test('curtain grid name contract: 1..64 code points, spaces collapse, controls refused', () => {
  assert.equal(CURTAIN_GRID_NAME_MAX_CHARS, 64);
  assert.equal(curtainGridName('Corner Post'), 'Corner Post');
  assert.equal(curtainGridName('  Corner   Post  '), 'Corner Post');
  assert.equal(curtainGridName('Box\u00a0One'), 'Box One', 'non-breaking space collapses');
  assert.equal(curtainGridName('One Two Three'), 'One Two Three', 'multiple tokens stay joined');
  assert.equal(curtainGridName('a'.repeat(64)), 'a'.repeat(64));
  assert.equal(curtainGridName('a'.repeat(65)), null);
  assert.equal(curtainGridName('😀'.repeat(64)), '😀'.repeat(64), '64 astral characters fit');
  assert.equal(curtainGridName('😀'.repeat(65)), null, '65 astral characters are too long');
  for (const bad of [
    '', '   ', 'A\u0000B', '\u0000', 'A\u001fB', '\u007f', 'A\u0080B', 'A\u009fB',
    'A\tB', 'A\nB', 'A\rB', 'A\u0085B', 'A\u2028B', 'A\u2029B',
  ]) {
    assert.equal(curtainGridName(bad), null, JSON.stringify(bad));
  }
  assert.equal(
    curtainGridCommand({ ...VALID, name: '  Corner   Post  ' }),
    'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1 NAME Corner Post',
    'internal whitespace collapses to the single-space token join the host parser applies',
  );
  assert.equal(
    curtainGridCommand({ ...VALID, name: 'a'.repeat(64) }),
    `CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1 NAME ${'a'.repeat(64)}`,
  );
  assert.equal(curtainGridCommand({ ...VALID, name: 'a'.repeat(65) }), null);
  assert.equal(curtainGridCommand({ ...VALID, name: '😀'.repeat(65) }), null);
  for (const bad of ['A\u0000B', 'A\tB', 'A\nB', '\u007f', 'A\u009fB', 'A\u2028B', 'A\u2029B']) {
    assert.equal(curtainGridCommand({ ...VALID, name: bad }), null, JSON.stringify(bad));
  }
  // No parser reads a trailing keyword out of the free name.
  assert.equal(
    curtainGridCommand({ ...VALID, name: 'Corner ASSIGN' }),
    'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1 NAME Corner ASSIGN',
  );
  assert.equal(
    curtainGridCommand({ ...VALID, name: 'A B C' }),
    'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1 NAME A B C',
    'a multi-token name keeps its single-space join',
  );
});

test('curtain grid material contract: 1..64 code points, spaces collapse, controls and standalone NAME refused', () => {
  assert.equal(CURTAIN_GRID_MATERIAL_MAX_CHARS, 64);
  for (const [raw, expected] of [
    ['Glass', 'Glass'],
    ['  Glass   A  ', 'Glass A'],
    ['Low-E\u00a0Glass', 'Low-E Glass'],
    ['a'.repeat(64), 'a'.repeat(64)],
    ['Glass NameX', 'Glass NameX'],
    ['Glass NAME,', 'Glass NAME,'],
    ['PANEL XPOS ZPOS', 'PANEL XPOS ZPOS'],
  ] as const) {
    assert.equal(curtainGridMaterial(raw), expected, JSON.stringify(raw));
  }
  assert.equal(curtainGridMaterial('a'.repeat(65)), null);
  assert.equal(curtainGridMaterial('😀'.repeat(64)), '😀'.repeat(64), '64 astral characters fit');
  assert.equal(curtainGridMaterial('😀'.repeat(65)), null, '65 astral characters are too long');
  for (const bad of [
    '', '   ', 'NAME', 'name', 'Name', 'nAmE', 'Glass NAME', 'Glass  name', 'NAME Glass',
    'Glass\tNAME', 'A\u0000B', '\u0000', 'A\u001fB', '\u007f', 'A\u0080B', 'A\u009fB',
    'A\tB', 'A\nB', 'A\rB', 'A\u0085B', 'A\u2028B', 'A\u2029B',
  ]) {
    assert.equal(curtainGridMaterial(bad), null, JSON.stringify(bad));
  }
});

test('curtain grid appends NAME last after PANEL, XPOS and ZPOS and keeps the old line without it', () => {
  const base = 'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1';
  assert.equal(curtainGridCommand(VALID), base, 'no name keeps the old command verbatim');
  assert.equal(curtainGridCommand({ ...VALID, name: undefined }), base);
  for (const blank of [undefined, '', '   ', ' \t ']) {
    assert.equal(
      curtainGridCommand({ ...VALID, name: blank }),
      base,
      `a blank or omitted name ${JSON.stringify(blank)} keeps the historical command verbatim`,
    );
  }
  assert.equal(
    curtainGridCommand({ ...VALID, panel: '0.05', xpos: '0 2.5 5', zpos: '0 4', name: 'Grid A' }),
    `${base} PANEL 0.05 XPOS 0 2.5 5 ZPOS 0 4 NAME Grid A`,
    'NAME follows PANEL, XPOS and ZPOS',
  );
  assert.equal(
    curtainGridCommand({ ...VALID, panel: '', xpos: '0 2.5 5', zpos: '', name: 'Grid' }),
    `${base} XPOS 0 2.5 5 NAME Grid`,
    'blank optional tails before NAME are omitted',
  );
  assert.equal(
    curtainGridCommand({ ...VALID, xpos: '0 5', name: '  Wall   Grid ' }),
    `${base} XPOS 0 5 NAME Wall Grid`,
  );
  assert.equal(curtainGridCommand({ ...VALID, xpos: '0 5', name: 'a'.repeat(65) }), null);
});

test('curtain grid appends MATERIAL after ZPOS and before NAME only with a panel', () => {
  const base = 'CURTAINGRID 1 -2 3.5 +5 4 600 0.05 0.1';
  for (const blank of [undefined, '', '   ', ' \t ']) {
    assert.equal(
      curtainGridCommand({ ...VALID, panel: '0.04', material: blank }),
      `${base} PANEL 0.04`,
      `a blank or omitted material ${JSON.stringify(blank)} omits only its tail`,
    );
    assert.equal(
      curtainGridCommand({ ...VALID, material: blank }),
      base,
      `a blank material ${JSON.stringify(blank)} keeps the historical command verbatim`,
    );
  }
  assert.equal(curtainGridCommand({ ...VALID, panel: '0.04', material: 'Glass A' }),
    `${base} PANEL 0.04 MATERIAL Glass A`);
  assert.equal(
    curtainGridCommand({ ...VALID, panel: '0.04', material: '  Glass   A  ' }),
    `${base} PANEL 0.04 MATERIAL Glass A`,
    'the material text is trimmed and whitespace-collapsed, not quoted',
  );
  assert.equal(
    curtainGridCommand({ ...VALID, panel: ' 0.04 ', material: 'Low-E\u00a0Glass' }),
    `${base} PANEL 0.04 MATERIAL Low-E Glass`,
  );
  assert.equal(
    curtainGridCommand({
      ...VALID, panel: '0.04', xpos: '0 2.5 5', zpos: '0 4', material: 'Glass A', name: 'Grid A',
    }),
    `${base} PANEL 0.04 XPOS 0 2.5 5 ZPOS 0 4 MATERIAL Glass A NAME Grid A`,
    'MATERIAL follows ZPOS and precedes NAME',
  );
  assert.equal(
    curtainGridCommand({ ...VALID, panel: '0.04', zpos: '0 4', material: 'Glass' }),
    `${base} PANEL 0.04 ZPOS 0 4 MATERIAL Glass`,
  );
  assert.equal(curtainGridCommand({ ...VALID, panel: '0.04', material: 'Glass', name: 'Grid' }),
    `${base} PANEL 0.04 MATERIAL Glass NAME Grid`);
  // Material is only emitted with a panel thickness.
  for (const blank of [undefined, '', '   ']) {
    assert.equal(curtainGridCommand({ ...VALID, panel: blank, material: 'Glass A' }), null);
  }
  assert.equal(curtainGridCommand({ ...VALID, material: 'Glass' }), null);
  assert.equal(curtainGridCommand({ ...VALID, panel: '0', material: 'Glass' }), null);
  assert.equal(curtainGridCommand({ ...VALID, panel: '0.04', material: 'a'.repeat(65) }), null);
  // Keyword-shaped material tokens stay material text, except the standalone NAME keyword.
  assert.equal(
    curtainGridCommand({ ...VALID, panel: '0.04', material: 'PANEL XPOS ZPOS' }),
    `${base} PANEL 0.04 MATERIAL PANEL XPOS ZPOS`,
    'only NAME terminates the material text in the host parser',
  );
  assert.equal(
    curtainGridCommand({ ...VALID, panel: '0.04', material: 'PANEL XPOS ZPOS', name: 'Grid' }),
    `${base} PANEL 0.04 MATERIAL PANEL XPOS ZPOS NAME Grid`,
  );
  assert.equal(curtainGridCommand({ ...VALID, panel: '0.04', material: 'Glass NameX' }),
    `${base} PANEL 0.04 MATERIAL Glass NameX`);
  for (const bad of [
    'NAME', 'name', 'Name', 'nAmE', 'Glass NAME', 'Glass name', 'Glass  Name', 'NAME Glass',
  ]) {
    assert.equal(curtainGridCommand({ ...VALID, panel: '0.04', material: bad }), null, bad);
    assert.equal(
      curtainGridCommand({ ...VALID, panel: '0.04', material: bad, name: 'Grid' }),
      null,
      `${bad} with a name`,
    );
  }
});

test('the curtain grid group stays quiet when empty and reports the shared invalid key', () => {
  const empty = {
    x: '', y: '', z: '', width: '', height: '', spacing: '', mullion: '', depth: '', panel: '',
    xpos: '', zpos: '', material: '', name: '',
  };
  assert.equal(curtainGridInputError(empty), null);
  assert.equal(curtainGridInputError({}), null);
  assert.equal(curtainGridInputError({ ...empty, x: '   ' }), null);
  assert.equal(curtainGridInputError({ ...empty, panel: '   ' }), null, 'blank panel stays quiet');
  assert.equal(curtainGridInputError({ ...empty, xpos: '   ' }), null, 'blank xpos stays quiet');
  assert.equal(curtainGridInputError({ ...empty, zpos: ' \t ' }), null, 'blank zpos stays quiet');
  assert.equal(curtainGridInputError({ ...empty, material: '   ' }), null, 'blank material stays quiet');
  assert.equal(curtainGridInputError({ ...empty, name: '   ' }), null, 'blank name stays quiet');
  assert.equal(
    curtainGridInputError({
      ...empty, panel: '  ', xpos: ' ', zpos: '', material: ' ', name: ' \t ',
    }),
    null,
    'the whole optional group blank stays quiet',
  );
  for (const value of [
    { ...empty, material: 'Glass' },
    { ...empty, panel: '0.04', material: 'Glass' },
    { ...empty, material: 'NAME' },
  ]) {
    assert.equal(curtainGridInputError(value), CURTAIN_GRID_TOOLS_INVALID_KEY);
  }
  assert.equal(
    curtainGridInputError({ ...empty, name: 'Group' }),
    CURTAIN_GRID_TOOLS_INVALID_KEY,
    'a name without the required fields reports invalid',
  );
  assert.equal(
    curtainGridInputError({ ...empty, name: 'a'.repeat(65) }),
    CURTAIN_GRID_TOOLS_INVALID_KEY,
    'an invalid name alone reports invalid',
  );
  assert.equal(
    curtainGridInputError({ ...empty, name: 'A\u0000B' }),
    CURTAIN_GRID_TOOLS_INVALID_KEY,
    'a control character in the name alone reports invalid',
  );
  assert.equal(
    curtainGridInputError({ ...empty, xpos: '0 2' }),
    CURTAIN_GRID_TOOLS_INVALID_KEY,
    'xpos without the required fields reports invalid',
  );
  assert.equal(
    curtainGridInputError({ ...empty, zpos: '0 2' }),
    CURTAIN_GRID_TOOLS_INVALID_KEY,
    'zpos without the required fields reports invalid',
  );
  assert.equal(
    curtainGridInputError({ ...empty, xpos: '0,,2' }),
    CURTAIN_GRID_TOOLS_INVALID_KEY,
    'an invalid optional xpos alone reports invalid',
  );
  assert.equal(curtainGridInputError({ ...empty, x: '1' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(curtainGridInputError({ ...empty, spacing: '600' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(curtainGridInputError({ ...empty, panel: '0' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(curtainGridInputError({ ...empty, panel: '-1' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(curtainGridInputError({ ...empty, panel: 'NaN' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(curtainGridInputError({ ...empty, panel: 'Infinity' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(curtainGridInputError({ ...empty, panel: '1e3' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(
    curtainGridInputError({ ...empty, panel: '1000000.0001' }),
    CURTAIN_GRID_TOOLS_INVALID_KEY,
  );
  assert.equal(
    curtainGridInputError({ ...empty, panel: '0.05' }),
    CURTAIN_GRID_TOOLS_INVALID_KEY,
    'a panel without the required fields reports invalid',
  );
  assert.equal(curtainGridInputError(VALID), null);
  assert.equal(curtainGridInputError({ ...VALID, panel: '' }), null);
  assert.equal(curtainGridInputError({ ...VALID, panel: '   ' }), null);
  assert.equal(curtainGridInputError({ ...VALID, xpos: '' }), null);
  assert.equal(curtainGridInputError({ ...VALID, xpos: '   ' }), null);
  assert.equal(curtainGridInputError({ ...VALID, zpos: '   ' }), null);
  assert.equal(curtainGridInputError({ ...VALID, material: '' }), null);
  assert.equal(curtainGridInputError({ ...VALID, material: '   ' }), null);
  assert.equal(
    curtainGridInputError({ ...VALID, material: 'Glass A' }),
    CURTAIN_GRID_TOOLS_INVALID_KEY,
    'material without a panel reports invalid',
  );
  assert.equal(
    curtainGridInputError({ ...VALID, material: 'Glass A', name: 'Grid' }),
    CURTAIN_GRID_TOOLS_INVALID_KEY,
    'material without a panel stays invalid even with a name',
  );
  assert.equal(curtainGridInputError({ ...VALID, panel: '0.04', material: 'Glass A' }), null);
  assert.equal(
    curtainGridInputError({ ...VALID, panel: '0.04', material: 'Glass A', name: 'Grid' }),
    null,
  );
  for (const bad of ['a'.repeat(65), 'Glass NAME', 'A\u2028B']) {
    assert.equal(
      curtainGridInputError({ ...VALID, panel: '0.04', material: bad }),
      CURTAIN_GRID_TOOLS_INVALID_KEY,
      `material=${JSON.stringify(bad)}`,
    );
  }
  assert.equal(curtainGridInputError({ ...VALID, name: '' }), null);
  assert.equal(curtainGridInputError({ ...VALID, name: '   ' }), null);
  assert.equal(curtainGridInputError({ ...VALID, name: 'Group A' }), null);
  assert.equal(curtainGridInputError({ ...VALID, name: 'a'.repeat(64) }), null);
  assert.equal(
    curtainGridInputError({ ...VALID, name: 'a'.repeat(65) }),
    CURTAIN_GRID_TOOLS_INVALID_KEY,
    'an over-long optional name is enough to report invalid',
  );
  assert.equal(
    curtainGridInputError({ ...VALID, name: 'A\u2028B' }),
    CURTAIN_GRID_TOOLS_INVALID_KEY,
    'a line-separator control in the name reports invalid',
  );
  assert.equal(curtainGridInputError({ ...VALID, xpos: '0 2.5 5', zpos: '0 4' }), null);
  assert.equal(curtainGridInputError({ ...VALID, panel: '0.05' }), null);
  assert.equal(curtainGridInputError({ ...VALID, panel: '0' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(curtainGridInputError({ ...VALID, panel: 'NaN' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(curtainGridInputError({ ...VALID, spacing: '0' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(curtainGridInputError({ ...VALID, mullion: 'NaN' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(
    curtainGridInputError({ ...VALID, depth: '1000000.0001' }),
    CURTAIN_GRID_TOOLS_INVALID_KEY,
  );
  assert.equal(
    curtainGridInputError({ ...VALID, x: '1000000.0001' }),
    CURTAIN_GRID_TOOLS_INVALID_KEY,
  );
  assert.equal(curtainGridInputError({ ...VALID, xpos: '0' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(curtainGridInputError({ ...VALID, xpos: '0 6' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(curtainGridInputError({ ...VALID, zpos: '0 5' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(curtainGridInputError({ ...VALID, xpos: '0,,2' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(curtainGridInputError({ ...VALID, zpos: '5 4' }), CURTAIN_GRID_TOOLS_INVALID_KEY);
  assert.equal(
    curtainGridInputError({ ...VALID, panel: '0.05', xpos: '0 2.5', zpos: '1' }),
    CURTAIN_GRID_TOOLS_INVALID_KEY,
  );
  assert.equal(
    curtainGridInputError({
      x: '1', y: '2', z: '3', width: '4', height: '5', spacing: '6', mullion: '7',
    }),
    CURTAIN_GRID_TOOLS_INVALID_KEY,
    'a partial group with a missing field reports invalid',
  );
});

test('the panel dispatches through useShell and keeps the contracted source shape', async () => {
  const source = await readModule('domains/bim/BimCurtainGridTools.tsx');
  assert.match(source, /export function BimCurtainGridToolsBody\(\)/);
  assert.match(source, /useI18n\(\)/);
  assert.match(source, /useShell\(\)/);
  assert.match(source, /const input = \{ \.\.\.values \}/);
  assert.match(source, /const command = curtainGridCommand\(input\)/);
  assert.match(source, /const error = curtainGridInputError\(input\)/);
  assert.match(source, /shell\.runCommand\(command\)/);
  assert.match(source, /disabled=\{command === null\}/);
  assert.match(source, /t\(error\)/);
  assert.match(source, /t\('bim\.curtaingrid\.invalid'\)/);
  assert.match(source, /t\('bim\.curtaingrid\.hint'\)/);
  assert.match(source, /t\('bim\.curtaingrid\.create'\)/);
  // The thirteen fields render through the model's ordered descriptor list.
  assert.match(source, /CURTAIN_GRID_FIELDS\.map\(field => \(/);
  assert.match(source, /key=\{field\.key\}/);
  assert.match(source, /value=\{values\[field\.key\]\}/);
  assert.match(source, /title=\{t\(field\.labelKey\)\}/);
  assert.match(source, /aria-label=\{t\(field\.labelKey\)\}/);
  assert.match(
    source,
    /aria-invalid=\{typed && !curtainGridFieldValid\(field, values\[field\.key\]\)\s*\?\s*true\s*:\s*undefined\}/,
  );
  assert.match(
    source,
    /inputMode=\{field\.kind === 'name' \|\| field\.kind === 'material' \? 'text' : 'decimal'\}/,
  );
  assert.match(source, /type="text"/);
  assert.match(source, /panel: ''/, 'the panel state starts blank');
  assert.match(source, /xpos: ''/, 'the XPOS state starts blank');
  assert.match(source, /zpos: ''/, 'the ZPOS state starts blank');
  assert.match(source, /material: ''/, 'the material state starts blank');
  assert.match(source, /name: ''/, 'the NAME state starts blank');
  assert.equal(CURTAIN_GRID_FIELDS.length, 13, 'the map renders thirteen inputs');
  assert.equal(CURTAIN_GRID_FIELDS.at(-1)?.key, 'name', 'the optional NAME input comes last');
  assert.equal(
    CURTAIN_GRID_FIELDS.at(-2)?.key,
    'material',
    'the optional material input sits directly before NAME',
  );
  assert.match(source, /bim-curtaingrid__input/, 'the optional input keeps the shared class');
  // One create button gates on the built command and the one dispatch call.
  const buttons = source.match(/<button\b[^>]*>/g) ?? [];
  assert.equal(buttons.length, 1, 'one create button');
  for (const button of buttons) {
    assert.match(button, /type="button"/);
    assert.match(button, /title=/);
    assert.match(button, /aria-label=\{t\('bim\.curtaingrid\.create'\)\}/);
    assert.match(button, /disabled=\{command === null\}/);
  }
  assert.match(
    source,
    /title=\{command === null[\s\S]*?t\('bim\.curtaingrid\.invalid'\)[\s\S]*?t\('bim\.curtaingrid\.create'\)\}/,
  );
  assert.equal((source.match(/role="alert"/g) ?? []).length, 1, 'one alert paragraph');
  assert.equal((source.match(/shell\.runCommand\(/g) ?? []).length, 1, 'one dispatch call');
  assert.equal((source.match(/<select\b/g) ?? []).length, 0, 'no orientation select');
  assert.equal((source.match(/<input\b/g) ?? []).length, 1, 'one shared input inside the field map');
  assert.doesNotMatch(source, /bim\.mullion\.name/);
  assert.match(source, /from '\.\/curtaingrid-tools-model\.ts'/);
  assert.match(source, /import '\.\/curtaingrid-tools\.css'/);
  assert.doesNotMatch(source, CJK);
  assert.doesNotMatch(source, PRODUCT);
  assert.doesNotMatch(source, /\bTODO\b|\bFIXME\b|\bHACK\b|\bXXX\b/);
  assert.doesNotMatch(source, IO);
  assert.doesNotMatch(
    source,
    /shell\.status\s*=(?!=)|shell\.status\.\w+\s*=(?!=)|setStatus\s*\(|setError\s*\(|setSuccess\s*\(/,
  );
  assert.doesNotMatch(source, /<form\b|onSubmit=|onKeyDown=/);
  assert.doesNotMatch(source, /<ul\b|<ol\b|<li\b/);

  const model = await readModule('domains/bim/curtaingrid-tools-model.ts');
  assert.ok(model.includes("'bim.curtaingrid.invalid'"));
  assert.ok(model.includes('CURTAIN_GRID_TOOLS_INVALID_KEY'));
  assert.ok(model.includes("'bim.curtaingrid.spacing'"));
  assert.ok(model.includes("'bim.curtaingrid.panel'"));
  assert.ok(model.includes("'bim.curtaingrid.xpos'"));
  assert.ok(model.includes("'bim.curtaingrid.zpos'"));
  assert.ok(model.includes("'bim.curtaingrid.material'"));
  assert.ok(model.includes("'bim.curtaingrid.name'"));
  assert.ok(model.includes('panel?: string'), 'the panel field is optional in the input type');
  assert.ok(model.includes('xpos?: string'), 'the XPOS field is optional in the input type');
  assert.ok(model.includes('zpos?: string'), 'the ZPOS field is optional in the input type');
  assert.ok(model.includes('material?: string'), 'the material field is optional in the input type');
  assert.ok(model.includes('name?: string'), 'the name field is optional in the input type');
  assert.ok(model.includes("PANEL ${panel}"), 'the PANEL tail is only built for a non-blank panel');
  assert.ok(model.includes("XPOS ${xpos.join(' ')}"), 'the XPOS tail joins the tokens with one space');
  assert.ok(model.includes("ZPOS ${zpos.join(' ')}"), 'the ZPOS tail joins the tokens with one space');
  assert.ok(model.includes("MATERIAL ${material}"), 'the MATERIAL tail is only built for a non-blank material');
  assert.ok(model.includes("NAME ${name}"), 'the NAME tail is appended last for a non-blank name');
  for (const key of [
    'bim.mullion.x',
    'bim.mullion.y',
    'bim.mullion.z',
    'bim.mullion.width',
    'bim.mullion.height',
    'bim.mullion.title',
    'bim.mullion.depth',
  ]) {
    assert.ok(model.includes(`'${key}'`), `model reuses ${key}`);
  }
  assert.doesNotMatch(model, /bim\.mullion\.name/);
  assert.doesNotMatch(model, /from ['"]|require\s*\(/);
  assert.doesNotMatch(model, IO);
  assert.doesNotMatch(model, CJK);
  assert.doesNotMatch(model, PRODUCT);
  assert.doesNotMatch(model, /\bTODO\b|\bFIXME\b|\bHACK\b|\bXXX\b/);
  assert.ok(model.includes('CURTAIN_GRID_NAME_MAX_CHARS'), 'the model bounds the name length');

  const text = `${source}\n${model}`;
  const referenced = new Set(
    [...text.matchAll(/bim\.curtaingrid\.[a-z0-9_]+/g)].map(match => match[0]),
  );
  assert.deepEqual([...referenced].sort(), [
    'bim.curtaingrid.create',
    'bim.curtaingrid.hint',
    'bim.curtaingrid.invalid',
    'bim.curtaingrid.material',
    'bim.curtaingrid.name',
    'bim.curtaingrid.panel',
    'bim.curtaingrid.spacing',
    'bim.curtaingrid.xpos',
    'bim.curtaingrid.zpos',
  ]);
});

test('the curtain grid stylesheet stays scoped, wraps in a narrow tray and keeps 22px inputs', async () => {
  const css = await readModule('domains/bim/curtaingrid-tools.css');
  const cssRules = rules(css);
  assert.ok(cssRules.length > 0, 'the stylesheet has rules');
  for (const entry of cssRules) {
    for (const part of entry.selector.split(',')) {
      assert.ok(
        part.trim().startsWith('.bim-curtaingrid'),
        `unscoped selector: ${part.trim()}`,
      );
    }
  }
  const root = declarations(bodyOf(css, '.bim-curtaingrid'));
  assert.equal(root.get('min-width'), '0');
  assert.equal(root.get('max-width'), '100%');
  const fields = declarations(bodyOf(css, '.bim-curtaingrid__fields'));
  assert.equal(fields.get('flex-wrap'), 'wrap');
  assert.equal(fields.get('min-width'), '0');
  assert.equal(fields.get('max-width'), '100%');
  const field = declarations(bodyOf(css, '.bim-curtaingrid__field'));
  assert.equal(field.get('min-width'), '0');
  assert.equal(field.get('max-width'), '100%');
  const inputSelector = '.bim-curtaingrid__field .bim-curtaingrid__input';
  const input = declarations(bodyOf(css, inputSelector));
  assert.ok(px(input.get('height'), inputSelector, 'height') >= 22, 'input height >= 22px');
  assert.match(input.get('width') ?? '', /^\d+(?:\.\d+)?rem$/);
  assert.equal(input.get('max-width'), '100%');
  assert.equal(input.get('min-width'), '0');
  const error = declarations(bodyOf(css, '.bim-curtaingrid__error'));
  assert.equal(error.get('overflow-wrap'), 'anywhere');
});

test('the curtain grid tray panel is registered, dispatched and recorded in the fixture', async () => {
  const matches = BIM_TRAY.filter(panel => panel.id === 'bim.curtaingrid');
  assert.equal(matches.length, 1, 'bim.curtaingrid tray panel appears once');
  const panel = matches[0];
  assert.equal(panel.kind, 'bimCurtainGrid');
  assert.equal(panel.titleKey, 'bim.curtaingrid.title');
  assert.equal(panel.pendingKey, undefined, 'the tray panel is live');
  const ids = BIM_TRAY.map(entry => entry.id);
  assert.equal(ids.indexOf('bim.curtaingrid'), ids.indexOf('bim.mullion') + 1, 'curtaingrid sits next to mullion');
  const slots = await readModule('domains/ui/slots.ts');
  assert.match(slots, /\|\s*'bimCurtainGrid'/);
  const registry = await readModule('domains/ui/registry.ts');
  assert.match(registry, /'bimCurtainGrid'/);
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.match(body, /import \{ BimCurtainGridToolsBody \} from '\.\.\/bim\/BimCurtainGridTools\.tsx'/);
  assert.match(body, /case 'bimCurtainGrid': return <BimCurtainGridToolsBody \/>/);
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  );
  assert.deepEqual(fixture.tray, ids, 'fixture tray follows BIM_TRAY');
  assert.ok(fixture.tray.includes('bim.curtaingrid'));
  assert.deepEqual(fixture.pendingTools, [], 'fixture pendingTools stays empty');
});

test('the Massing curtain-grid ribbon row opens its panel exactly once', async () => {
  const tab = BIM_RIBBON_TABS.find(entry => entry.id === 'bim.massing');
  assert.ok(tab, 'bim.massing tab');
  const panel = tab.panels.find(entry => entry.id === 'bim.model_by_face');
  assert.ok(panel, 'bim.model_by_face panel');
  assert.deepEqual(
    panel.items.map(item => item.id),
    ['bim.wall_by_face', 'bim.roof_by_face', 'bim.curtain_by_face', 'bim.mullion', 'bim.curtaingrid'],
    'the curtain-grid row appends to the existing Model by Face panel',
  );
  const rows = panel.items.filter(item => item.id === 'bim.curtaingrid');
  assert.equal(rows.length, 1);
  const row = rows[0];
  assert.equal(row.labelKey, 'bim.curtaingrid.title');
  assert.equal(row.icon, 'bimCurtainByFace');
  assert.ok(row.icon.startsWith('bim'), 'the row keeps a BIM color glyph');
  assert.equal(row.action, SHELL_ACTIONS.curtainGrid);
  assert.equal(row.command, undefined, 'the row opens a panel, not a bare command');
  assert.equal(row.pendingKey, undefined, 'the row is live');
  assert.equal(row.large, undefined, 'the row is a small button in the same column');
  const all = BIM_RIBBON_TABS
    .flatMap(entry => entry.panels)
    .flatMap(entry => entry.items)
    .filter(item => item.id === 'bim.curtaingrid');
  assert.equal(all.length, 1, 'the curtain-grid row appears once in the ribbon');
  const icons = await readModule('icons.tsx');
  const map = /const P = \{([\s\S]*?)\n\};/.exec(icons);
  assert.ok(map, 'expected the icon name map in icons.tsx');
  assert.match(map[1], /\n  bimCurtainByFace:/, 'bimCurtainByFace resolves');
  assert.equal(SHELL_ACTIONS.curtainGrid, 'curtainGrid');
  assert.equal(
    Object.values(SHELL_ACTIONS).filter(value => value === 'curtainGrid').length,
    1,
    'the shell action token appears once',
  );
  assert.equal(typeof PANEL_ACTIONS.curtainGrid, 'function');
  assert.equal(PANEL_ACTIONS[SHELL_ACTIONS.curtainGrid], PANEL_ACTIONS.curtainGrid);
  resetDomainStore();
  try {
    PANEL_ACTIONS.curtainGrid();
    const snapshot = domainStoreSnapshot();
    assert.equal(snapshot.focusedPanel, 'bim.curtaingrid');
    assert.equal(snapshot.trayHidden, false);
  } finally {
    resetDomainStore();
  }
});

test('the Massing tab keeps its recorded width after adding the fourth small row', async () => {
  const tab = BIM_RIBBON_TABS.find(entry => entry.id === 'bim.massing');
  assert.ok(tab);
  const panels = offeredPanels(tab.panels, true);
  const metrics = await bimTabRibbonMetrics('bim.massing');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
    const { total } = panelsWidth(panels, catalog, metrics);
    const expected = locale === 'zh-CN' ? 783.5 : 798.0;
    assert.ok(
      Math.abs(total - expected) <= 0.05,
      `${locale} Massing width moved: ${total}px (expected ${expected}px)`,
    );
    assert.ok(total <= 1920, `${locale} Massing tab needs ${total}px at 1920`);
    assert.ok(1920 - total >= 100, `${locale} Massing tab keeps ${1920 - total}px of margin`);
    const state = ribbonBandOverflow({ scrollWidth: total, bandWidth: 1920, scrollLeft: 0 });
    assert.equal(state.overflowing, false, `${locale} Massing tab shows every panel without a cue`);
    assert.equal(state.start, false);
    assert.equal(state.end, false);
  }
});
