// Drawing-symbols panel contracts: the five typed write lines, the tray row, the
// Drawing ribbon entry and the copy boundaries.
//
// The builders are the only thing the panel adds; the commands already exist on
// the host. These cases pin the exact spelling the host grammar accepts and the
// `null` (report-before-IPC) set for unusable inputs.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import {
  balloonCommand,
  datumFeatureCommand,
  geomTolCommand,
  holeCalloutCommand,
  surfaceFinishCommand,
} from '../src/domains/drawing/symbols.ts';

setCommandCatalog(HOST_NAMES);

const LOADED = {
  documentLabel: 'fixture.dwg',
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('a balloon line names a positive item and finite paper coordinates', () => {
  assert.equal(balloonCommand(1, 35, 200), 'BALLOON 1 35 200');
  assert.equal(balloonCommand('7', '10.5', '-2'), 'BALLOON 7 10.5 -2');
  assert.equal(balloonCommand(' 12 ', 0, 0), 'BALLOON 12 0 0');
});

test('a balloon item must be a positive integer', () => {
  for (const item of [0, -1, 1.5, '0', '-1', '1.5', 'x', ''] as const) {
    assert.equal(balloonCommand(item, 35, 200), null, `item ${String(item)}`);
  }
});

test('a datum-feature line trims a 1-2 character uppercase label', () => {
  assert.equal(datumFeatureCommand('A', 35, 200), 'DATUMFEATURE A 35 200');
  assert.equal(datumFeatureCommand(' Z9 ', '12', '34.5'), 'DATUMFEATURE Z9 12 34.5');
  assert.equal(datumFeatureCommand('12', 0, 0), 'DATUMFEATURE 12 0 0');
});

test('a datum label rejects lowercase, overlong, non-ASCII and empty letters', () => {
  for (const letter of ['', '  ', 'a', 'ab', 'abc', 'A-', 'A1B', 'Ä'] as const) {
    assert.equal(datumFeatureCommand(letter, 35, 200), null, `letter ${JSON.stringify(letter)}`);
  }
});

test('a tolerance line carries trimmed free text after finite coordinates', () => {
  assert.equal(geomTolCommand(35, 200, 'Flatness 0.05'), 'GEOMTOL 35 200 Flatness 0.05');
  assert.equal(geomTolCommand('35', '200', '  Profile 0.1  '), 'GEOMTOL 35 200 Profile 0.1');
  assert.equal(geomTolCommand(0, 0, 'a'.repeat(128)), `GEOMTOL 0 0 ${'a'.repeat(128)}`);
  assert.equal(geomTolCommand(0, 0, 'é'.repeat(64)), `GEOMTOL 0 0 ${'é'.repeat(64)}`);
});

test('a tolerance text rejects empty, control and over-budget text', () => {
  for (const text of ['', '   ', 'a\nb', 'a\tb', 'a\u007fb'] as const) {
    assert.equal(geomTolCommand(35, 200, text), null, `text ${JSON.stringify(text)}`);
  }
  assert.equal(geomTolCommand(35, 200, 'a'.repeat(129)), null, 'over 128 ASCII bytes');
  assert.equal(geomTolCommand(35, 200, 'é'.repeat(65)), null, 'over 128 encoded bytes');
});

test('a surface-finish line carries a ≤64-byte text after finite paper coordinates', () => {
  assert.equal(surfaceFinishCommand(35, 200, 'Ra 3.2'), 'SURFACEFINISH 35 200 Ra 3.2');
  assert.equal(surfaceFinishCommand('35', '200.5', '  Profile 0.1  '), 'SURFACEFINISH 35 200.5 Profile 0.1');
  assert.equal(surfaceFinishCommand(0, 0, 'a'.repeat(64)), `SURFACEFINISH 0 0 ${'a'.repeat(64)}`);
  assert.equal(surfaceFinishCommand(0, 0, 'é'.repeat(32)), `SURFACEFINISH 0 0 ${'é'.repeat(32)}`);
});

test('a surface-finish text rejects empty, control and over-64-byte text', () => {
  for (const text of ['', '   ', 'a\nb', 'a\tb', 'a\u007fb'] as const) {
    assert.equal(surfaceFinishCommand(35, 200, text), null, `text ${JSON.stringify(text)}`);
  }
  assert.equal(surfaceFinishCommand(35, 200, 'a'.repeat(65)), null, 'over 64 ASCII bytes');
  assert.equal(surfaceFinishCommand(35, 200, 'é'.repeat(33)), null, 'over 64 encoded bytes');
});

test('a hole-callout line carries a ≤128-byte text after finite paper coordinates', () => {
  assert.equal(holeCalloutCommand(35, 200, 'M6 x 1 - 6H'), 'HOLECALLOUT 35 200 M6 x 1 - 6H');
  assert.equal(holeCalloutCommand('35', '200', '  4x Ø8 THRU  '), 'HOLECALLOUT 35 200 4x Ø8 THRU');
  assert.equal(holeCalloutCommand(0, 0, 'a'.repeat(128)), `HOLECALLOUT 0 0 ${'a'.repeat(128)}`);
  assert.equal(holeCalloutCommand(0, 0, 'é'.repeat(64)), `HOLECALLOUT 0 0 ${'é'.repeat(64)}`);
});

test('a hole-callout text rejects empty, control and over-128-byte text', () => {
  for (const text of ['', '   ', 'a\nb', 'a\tb', 'a\u007fb'] as const) {
    assert.equal(holeCalloutCommand(35, 200, text), null, `text ${JSON.stringify(text)}`);
  }
  assert.equal(holeCalloutCommand(35, 200, 'a'.repeat(129)), null, 'over 128 ASCII bytes');
  assert.equal(holeCalloutCommand(35, 200, 'é'.repeat(65)), null, 'over 128 encoded bytes');
});

test('the shared argument grammar recognizes both callout tails', () => {
  for (const id of ['SURFACEFINISH', 'HOLECALLOUT'] as const) {
    const parse = ARGUMENT_COMMANDS[id].parse;
    assert.equal(parse('35 200 Ra 3.2'), true, id);
    assert.equal(parse('35 200.5 M6 x 1 - 6H'), true, id);
    for (const text of ['', '35', '35 200', 'x 200 text', '35 y text']) {
      assert.equal(parse(text), false, `${id} ${JSON.stringify(text)}`);
    }
  }
});

test('every symbol builder refuses non-finite coordinates', () => {
  for (const [x, y] of [[Infinity, 0], [0, -Infinity], [NaN, 0], [0, NaN], ['x', 'y']] as const) {
    assert.equal(balloonCommand(1, x, y), null, `balloon ${String(x)}/${String(y)}`);
    assert.equal(datumFeatureCommand('A', x, y), null, `datum ${String(x)}/${String(y)}`);
    assert.equal(geomTolCommand(x, y, 'ok'), null, `geomtol ${String(x)}/${String(y)}`);
    assert.equal(surfaceFinishCommand(x, y, 'ok'), null, `surfacefinish ${String(x)}/${String(y)}`);
    assert.equal(holeCalloutCommand(x, y, 'ok'), null, `holecallout ${String(x)}/${String(y)}`);
  }
});

test('SURFACEFINISH and HOLECALLOUT are mechanical-owned and admitted there', () => {
  for (const line of [
    surfaceFinishCommand(35, 200, 'Ra 3.2'),
    holeCalloutCommand(35, 200, 'M6 x 1 - 6H'),
  ]) {
    assert.ok(line);
    assert.equal(admitCommandText(line, { status: LOADED, domain: 'mechanical' }).kind, 'admitted', line);
    for (const domain of ['cad2d', 'concept', 'bim']) {
      const admission = admitCommandText(line, { status: LOADED, domain });
      assert.equal(admission.kind, 'unsupported', `${line} must not run in ${domain}`);
      assert.equal(admission.reasonKey, 'command.domain', `${line} in ${domain}`);
    }
  }
});

test('the Symbols panel exposes all five typed writers, stays paper-only and shows host refusals', async () => {
  const source = await readModule('domains/drawing/SymbolsPanel.tsx');
  for (const builder of [
    'balloonCommand(',
    'datumFeatureCommand(',
    'geomTolCommand(',
    'surfaceFinishCommand(',
    'holeCalloutCommand(',
  ]) {
    assert.ok(source.includes(builder), `the panel dispatches ${builder}`);
  }
  for (const key of [
    'drawing.symbols.item',
    'drawing.symbols.letter',
    'drawing.symbols.text',
    'drawing.symbols.surface_text',
    'drawing.symbols.hole_text',
    'drawing.symbols.balloon',
    'drawing.symbols.datum',
    'drawing.symbols.geomtol',
    'drawing.symbols.surface',
    'drawing.symbols.hole',
  ]) {
    assert.ok(source.includes(`t('${key}')`), `the panel renders ${key}`);
  }
  assert.match(source, /activeSpaceOf\(shell\.status\)\.kind === 'paper'/);
  assert.match(source, /disabled=\{!canInsert\}/);
  assert.match(source, /invoke\('cad_command', \{ command \}\)/);
  assert.match(source, /refusalText\(answer, command\)/);
  assert.match(source, /role="alert"/);
  assert.match(source, /drawing\.symbols\.invalid/);
});

test('the drawing symbols tray panel is a live drawingSymbols body', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'drawing.symbols');
  assert.ok(panel, 'the symbols panel is in the mechanical tray');
  assert.equal(panel.kind, 'drawingSymbols');
  assert.equal(panel.titleKey, 'drawing.panel.symbols');
  assert.equal(panel.pendingKey, undefined);
});

test('the Drawing annotate row opens the Symbols panel through the shell action', () => {
  const item = MECHANICAL_RIBBON_TABS
    .flatMap(tab => tab.panels)
    .flatMap(entry => [...entry.items])
    .find(entry => entry.id === 'mechanical.drawing_symbols');
  assert.ok(item, 'the Drawing Symbols row exists');
  assert.equal(item.action, SHELL_ACTIONS.drawingSymbols);
  assert.equal(item.labelKey, 'drawing.panel.symbols');
  assert.equal(item.command, undefined, 'the panel owns the typed command');
  assert.equal(item.pendingKey, undefined);
  assert.equal(typeof PANEL_ACTIONS.drawingSymbols, 'function');
  resetDomainStore();
  PANEL_ACTIONS.drawingSymbols();
  assert.equal(domainStoreSnapshot().focusedPanel, 'drawing.symbols');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  resetDomainStore();
});

test('the symbols copy is bilingual and describes the real static underline and leader', async () => {
  const keys = [
    'drawing.symbols.hint',
    'drawing.symbols.surface_text',
    'drawing.symbols.hole_text',
    'drawing.symbols.surface',
    'drawing.symbols.hole',
    'drawing.symbols.invalid',
  ];
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) {
      assert.equal(typeof catalog[key], 'string', `${locale} is missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is empty`);
      assert.doesNotMatch(catalog[key], /AutoCAD|2024|SolidWorks|SketchUp|Revit/i, `${locale} ${key} names a product`);
    }
  }
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  assert.match(en['drawing.symbols.hint'], /SURFACEFINISH adds an 8 mm underline/);
  assert.match(en['drawing.symbols.hint'], /HOLECALLOUT adds one short 12 x 8 mm leader/);
  assert.doesNotMatch(en['drawing.symbols.hint'], /no leader/i);
  assert.match(zh['drawing.symbols.hint'], /SURFACEFINISH 带 8 mm 下划线/);
  assert.match(zh['drawing.symbols.hint'], /HOLECALLOUT 带一条 12 x 8 mm 短引线/);
  assert.doesNotMatch(zh['drawing.symbols.hint'], /没有引线/);
});
