// The drawing Drawing Tables surface contract.
//
// The panel sends the already-typed `WELDCUTLIST <x> <y>`, `SHEETLIST <x> <y>`
// and `MATLIST <x> <y>` lines; the builder refuses only a non-finite coordinate
// or an unknown table command. The tray row and the three ribbon entries are
// chrome-local: they open the panel, which owns the coordinates and the paper
// sheet gate, so none carries a router command or a pending sentence.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import {
  paperTableCommand,
  weldCutListExportCommand,
} from '../src/domains/drawing/tables.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';

const items = MECHANICAL_RIBBON_TABS.flatMap(tab => tab.panels).flatMap(panel => [...panel.items]);

test('each table line names its selector and a finite paper coordinate', () => {
  assert.equal(paperTableCommand('WELDCUTLIST', 35, 200), 'WELDCUTLIST 35 200');
  assert.equal(paperTableCommand('SHEETLIST', '10.5', '-2'), 'SHEETLIST 10.5 -2');
  assert.equal(paperTableCommand('MATLIST', 0, 0), 'MATLIST 0 0');
});

test('the table builder refuses non-finite coordinates and unknown commands', () => {
  for (const [command, x, y] of [
    ['WELDCUTLIST', NaN, 0],
    ['SHEETLIST', 0, Infinity],
    ['MATLIST', 'x', 0],
    ['MATLIST', 0, ''],
    ['NOPE', 0, 0],
  ]) {
    assert.equal(paperTableCommand(command, x, y), null, `${command} ${String(x)} ${String(y)}`);
  }
});

test('the command line admits two finite decimals for each table selector', () => {
  for (const id of ['WELDCUTLIST', 'SHEETLIST', 'MATLIST']) {
    assert.equal(ARGUMENT_COMMANDS[id].parse('35 -12.5'), true, id);
    for (const text of ['', '35', '35 200 1', 'x 2', '1e3 2']) {
      assert.equal(ARGUMENT_COMMANDS[id].parse(text), false, `${id} ${JSON.stringify(text)}`);
    }
  }
});

test('the drawing-tables tray panel is a real drawingTables body', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'drawing.tables');
  assert.ok(panel, 'the drawing-tables panel is in the mechanical tray');
  assert.equal(panel.kind, 'drawingTables');
  assert.equal(panel.titleKey, 'drawing.panel.tables');
  assert.equal(panel.pendingKey, undefined, 'the panel is a real body, not a pending row');
});

test('the WELDCUTLIST/SHEETLIST/MATLIST ribbon rows open the tray panel through the shell action', () => {
  const rows = [
    ['mechanical.weldcutlist', 'draw.kind.weldcutlist'],
    ['mechanical.sheetlist', 'draw.kind.sheetlist'],
    ['mechanical.matlist', 'draw.kind.matlist'],
  ] as const;
  for (const [id, labelKey] of rows) {
    const item = items.find(entry => entry.id === id);
    assert.ok(item, `${id} exists`);
    assert.equal(item.action, SHELL_ACTIONS.drawingTables);
    assert.equal(item.labelKey, labelKey);
    assert.equal(item.command, undefined, 'the panel owns the typed command');
    assert.equal(item.pendingKey, undefined);
  }
});

test('the panel gates the buttons on the active paper space', async () => {
  const source = await readModule('domains/drawing/DrawingTablesPanel.tsx');
  assert.match(source, /activeSpaceOf\(shell\.status\)\.kind === 'paper'/);
  assert.match(source, /drawing\.tables\.no_sheet/);
  assert.match(source, /drawing\.tables\.invalid/);
});

test('the panel also dispatches the cut-list CSV export through the same funnel', async () => {
  assert.equal(
    weldCutListExportCommand('/tmp/Cut List.csv'),
    'WELDCUTLISTEXPORT /tmp/Cut List.csv',
  );
  assert.equal(weldCutListExportCommand('a.txt'), null);
  assert.equal(ARGUMENT_COMMANDS.WELDCUTLISTEXPORT.parse('cut.csv'), true);
  assert.equal(ARGUMENT_COMMANDS.WELDCUTLISTEXPORT.parse('cut.txt'), false);
  const source = await readModule('domains/drawing/DrawingTablesPanel.tsx');
  assert.match(source, /weldCutListExportCommand\(exportPath\)/);
  assert.match(source, /drawing\.tables\.export_path/);
  assert.match(source, /drawing\.tables\.export_invalid/);
  assert.match(source, /invoke\('cad_command', \{ command \}\)/);
});
