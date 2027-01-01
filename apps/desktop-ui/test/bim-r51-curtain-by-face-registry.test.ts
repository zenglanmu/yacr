// Round-51 BIM registry contracts for the optional curtain-by-face panel:
// `CURTAINBYFACE <spacing> <mullion> <depth> [PANEL <thickness>] [name...]`.
//
// `PANEL` is ASCII case-insensitive and recognised only in the first token
// after the depth. It requires one finite positive signed-decimal thickness;
// zero, negative, missing, malformed and non-decimal thicknesses are refused
// locally. Tokens after the thickness are the optional name text (which may
// contain `PANEL` and other keyword-looking words), and without `PANEL` the
// legacy rule keeps every token after the depth as the name text. A legacy
// name whose first token is `PANEL` is therefore reserved: the parser reads it
// as the keyword and refuses a missing/malformed thickness. The wire tail keeps
// the typed keyword/name case. The catalogs add the four
// `bim.curtainbyface.*` keys (11572 keys in both catalogs). This file covers
// the registry ownership, grammar matrix, BIM-domain admission, wire text and
// catalog contracts; the `BimCurtainByFaceTools` panel/model and ribbon/tray
// wiring are covered by the UI agent's panel tests.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog } from './helpers.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import {
  admitCommandText,
  isSupportedCommand,
  setCommandCatalog,
} from '../src/commands/commands.ts';
import { DOMAIN_COMMANDS, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { ARCHITECTURE_ARGUMENT_COMMANDS } from '../src/commands/argument-architecture-grammar.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';

setCommandCatalog(HOST_NAMES);

const loaded = {
  documentLabel: 'fixture.ymodel',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  gridEnabled: true,
  snapGridEnabled: false,
  snapSpacing: 10,
  orthoEnabled: false,
  canSave: true,
  canPlot: true,
  canFit: true,
};

const parse = ARCHITECTURE_ARGUMENT_COMMANDS.CURTAINBYFACE.parse;

const NEW_KEYS = {
  'bim.curtainbyface.title': { zh: '按面幕墙', en: 'Curtain by Face' },
  'bim.curtainbyface.hint': {
    zh: '先在模型中选择一个平面面，再输入间距、竖梃宽度、深度与可选嵌板厚度以创建按面幕墙网格。',
    en: 'Select a planar face, then enter spacing, mullion width, depth and an optional panel thickness to create a curtain grid on the face.',
  },
  'bim.curtainbyface.create': { zh: '创建按面幕墙', en: 'Create Curtain Grid on Face' },
  'bim.curtainbyface.invalid': {
    zh: '请输入有效的间距、竖梃宽度、深度、嵌板厚度与名称。',
    en: 'Enter valid spacing, mullion width, depth, panel thickness and name.',
  },
} as const;

test('round-51 CURTAINBYFACE stays host-admitted, catalogued, BIM-owned and grammar-backed', () => {
  assert.ok(HOST_NAMES.includes('CURTAINBYFACE'), 'CURTAINBYFACE in the host mirror');
  assert.equal(isSupportedCommand('CURTAINBYFACE'), true, 'CURTAINBYFACE admitted');
  const catalog = COMMAND_CATALOG.find(entry => entry.id === 'CURTAINBYFACE');
  assert.ok(catalog, 'CURTAINBYFACE catalogued');
  assert.equal(catalog.labelKey, 'bim.item.curtain_by_face', 'CURTAINBYFACE label');
  assert.equal(commandOwnerDomains('CURTAINBYFACE').includes('bim'), true, 'CURTAINBYFACE BIM-owned');
  for (const other of ['concept', 'mechanical'] as const) {
    assert.equal(DOMAIN_COMMANDS[other].has('CURTAINBYFACE'), false, `CURTAINBYFACE not ${other}`);
  }
  assert.equal(DOMAIN_COMMANDS.bim.has('CURTAINBYFACE'), true, 'CURTAINBYFACE in BIM domain table');
  assert.ok(ARCHITECTURE_ARGUMENT_COMMANDS.CURTAINBYFACE, 'CURTAINBYFACE grammar');
});

test('round-51 grammar admits the legacy line, PANEL thickness and the optional trailing name', () => {
  for (const argument of [
    '1.5 0.1 0.2',
    '-1.5 +0.1 0.2',
    '1.5 0.1 0.2 Curtain A',
    '1.5 0.1 0.2 4',
    '1.5 0.1 0.2 PANEL 0.05',
    '1.5 0.1 0.2 PANEL +0.05',
    '1.5 0.1 0.2 panel 0.5',
    '1.5 0.1 0.2 PaNeL 12.25',
    '1.5 0.1 0.2 PANEL 0.0001',
    '1.5 0.1 0.2 PANEL 0.05 Curtain A',
    '1.5 0.1 0.2 panel 0.05 Curtain A',
    '1.5 0.1 0.2 PANEL 0.05 玻璃 幕墙',
    // Every token after the thickness is name text, including PANEL.
    '1.5 0.1 0.2 PANEL 0.05 PANEL Glass',
    '1.5 0.1 0.2 PANEL 0.05 PANEL 0.1',
    '1.5 0.1 0.2 PANEL 0.05 Name with PANEL and 0.1',
    // A PANEL token after a non-PANEL name token stays name text.
    '1.5 0.1 0.2 Curtain PANEL',
    '1.5 0.1 0.2 Curtain PANEL 0.05',
    '1.5 0.1 0.2 Curtain PANEL 0.05 More',
    '  1.5   0.1  0.2   PANEL   0.05   Curtain   A  ',
  ]) {
    assert.equal(parse(argument), true, JSON.stringify(argument));
  }
});

test('round-51 grammar refuses malformed prefixes, PANEL thicknesses, the reserved leading PANEL name and control characters', () => {
  for (const argument of [
    '',
    '   ',
    '1.5 0.1',
    '1.5 wide 0.2',
    '1.5 0.1 deep',
    // PANEL needs a following positive finite signed-decimal thickness.
    '1.5 0.1 0.2 PANEL',
    '1.5 0.1 0.2 panel',
    '1.5 0.1 0.2 PANEL 0',
    '1.5 0.1 0.2 PANEL +0',
    '1.5 0.1 0.2 PANEL -0.05',
    '1.5 0.1 0.2 PANEL -1',
    '1.5 0.1 0.2 PANEL x',
    '1.5 0.1 0.2 PANEL 1e3',
    '1.5 0.1 0.2 PANEL .5',
    '1.5 0.1 0.2 PANEL 5.',
    '1.5 0.1 0.2 PANEL NaN',
    '1.5 0.1 0.2 PANEL Infinity',
    '1.5 0.1 0.2 PANEL 0.05x',
    '1.5 0.1 0.2 PANEL PANEL',
    // A legacy name whose first token is PANEL is reserved (it is read as the
    // keyword, and its next token is not a valid thickness).
    '1.5 0.1 0.2 PANEL Curtain',
    '1.5 0.1 0.2 PANEL Curtain A',
    // Raw control characters anywhere in the line (C0 and C1).
    '1.5 0.1 0.2 Curtain\u0000',
    '1.5 0.1 0.2 Curtain\u0007',
    '1.5 0.1 0.2 Curtain\u009f',
    '1.5 0.1 0.2 PANEL 0.05 Curtain\u0000',
    '1.5 0.1 0.2 PANEL 0.05\u009f',
    '1.5 0.1 0.2\tPANEL 0.05',
  ]) {
    assert.equal(parse(argument), false, JSON.stringify(argument));
  }
});

test('round-51 CURTAINBYFACE lines are admitted in BIM only', () => {
  for (const typed of [
    'CURTAINBYFACE 1.5 0.1 0.2',
    'curtainbyface 1.5 0.1 0.2 Curtain A',
    'CurtainByFace 1.5 0.1 0.2 PANEL 0.05',
    'curtainbyface 1.5 0.1 0.2 panel 0.05 Curtain A',
    'CURTAINBYFACE 1.5 0.1 0.2 PANEL 0.05 PANEL Glass',
    'CURTAINBYFACE 1.5 0.1 0.2 Curtain PANEL 0.05',
    'CURTAINBYFACE -1.5 +0.1 0.2 PaNeL +0.05 Curtain A',
  ]) {
    const admission = admitCommandText(typed, { status: loaded, domain: 'bim' });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.reasonKey, null, typed);
    for (const other of ['cad2d', 'concept', 'mechanical']) {
      const refusal = admitCommandText(typed, { status: loaded, domain: other });
      assert.equal(refusal.kind, 'unsupported', `${typed} ${other}`);
      assert.equal(refusal.reasonKey, 'command.domain', `${typed} ${other}`);
    }
  }
  for (const bad of [
    'CURTAINBYFACE 1.5 0.1',
    'CURTAINBYFACE 1.5 0.1 0.2 PANEL',
    'CURTAINBYFACE 1.5 0.1 0.2 PANEL 0',
    'CURTAINBYFACE 1.5 0.1 0.2 PANEL -0.05',
    'CURTAINBYFACE 1.5 0.1 0.2 PANEL x',
    'CURTAINBYFACE 1.5 0.1 0.2 PANEL Curtain',
    'CURTAINBYFACE 1.5 0.1 0.2 Curtain\u0000',
    'CURTAINBYFACE 1.5 0.1 0.2 PANEL 0.05 Curtain\u0007',
  ]) {
    const refusal = admitCommandText(bad, { status: loaded, domain: 'bim' });
    assert.equal(refusal.kind, 'unsupported', bad);
    assert.equal(refusal.reasonKey, 'command.unsupported', bad);
  }
});

test('round-51 CURTAINBYFACE keeps the typed keyword and name case on the wire', () => {
  for (const [typed, expected] of [
    [
      'curtainbyface 1.5 0.1 0.2 panel 0.05 Curtain A',
      'CURTAINBYFACE 1.5 0.1 0.2 panel 0.05 Curtain A',
    ],
    [
      'CurtainByFace 1.5 0.1 0.2 PaNeL +0.05 Curtain PANEL A',
      'CURTAINBYFACE 1.5 0.1 0.2 PaNeL +0.05 Curtain PANEL A',
    ],
    [
      'curtainbyface  1.5  0.1  0.2  PANEL  0.05  Curtain   A ',
      'CURTAINBYFACE  1.5  0.1  0.2  PANEL  0.05  Curtain   A',
    ],
    [
      'CURTAINBYFACE 1.5 0.1 0.2 PANEL 0.05 PANEL Glass',
      'CURTAINBYFACE 1.5 0.1 0.2 PANEL 0.05 PANEL Glass',
    ],
    [
      'curtainbyface 1.5 0.1 0.2 Curtain PANEL 0.05',
      'CURTAINBYFACE 1.5 0.1 0.2 Curtain PANEL 0.05',
    ],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
  }
  assert.equal(
    splitCommandText('curtainbyface 1.5 0.1 0.2 panel 0.05 Curtain A').name,
    'CURTAINBYFACE',
    'the split name is canonical',
  );
});

test('the round-51 curtain-by-face keys carry exact bilingual copy with 11572 keys', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(Object.keys(zh).length, 11572, 'zh-CN key count');
  assert.equal(Object.keys(en).length, 11572, 'en key count');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'catalogs stay in step');
  assert.equal(
    Object.keys(zh).filter(key => key.startsWith('bim.curtainbyface.')).length,
    4,
    'exactly four curtain-by-face keys',
  );
  for (const [key, copy] of Object.entries(NEW_KEYS)) {
    assert.equal(zh[key], copy.zh, `zh-CN ${key}`);
    assert.equal(en[key], copy.en, `en ${key}`);
  }
  // The panel reuses these existing labels.
  for (const [key, copy] of Object.entries({
    'bim.curtaingrid.spacing': { zh: '间距', en: 'Spacing' },
    'bim.mullion.width': { zh: '宽度', en: 'Width' },
    'bim.mullion.depth': { zh: '深度', en: 'Depth' },
    'bim.curtaingrid.panel': { zh: '嵌板厚度', en: 'Panel Thickness' },
    'bim.mullion.name': { zh: '名称（可选）', en: 'Name (optional)' },
  })) {
    assert.equal(zh[key], copy.zh, `zh-CN reused ${key}`);
    assert.equal(en[key], copy.en, `en reused ${key}`);
  }
});
