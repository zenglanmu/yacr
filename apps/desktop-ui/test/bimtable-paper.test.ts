// `BIMTABLE <x> <y>`: the Schedules tray's static paper BIM schedule.
//
// The typed line is the only new surface: the host reads the document's real
// BIM components (the same full component projection as `cad_bim_query`), writes
// ordinary paper LINE/TEXT cells on the active sheet in its own `draw_order`
// band and owns every semantic refusal. These contracts pin the local
// coordinate grammar, the BIM-only domain admission, the document scoping, the
// bilingual static-snapshot copy and the panel wiring to the one command funnel
// — never a second IPC path, never a dynamic schedule table and never a fake
// success.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import {
  NO_DOCUMENT_KEY, admitCommandText, setCommandCatalog,
} from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS, DOCUMENT_SCOPED_COMMANDS } from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import {
  bimTableCommand,
  bimTableReady,
} from '../src/domains/bim/schedule-model.ts';

setCommandCatalog(HOST_NAMES);

const loaded = {
  documentLabel: 'fixture.ifc',
  entityCount: 4,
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

const noDocument = { ...loaded, documentLabel: null };

test('bimTableCommand builds two finite paper coordinates and refuses the rest', () => {
  assert.equal(bimTableCommand(35, 200), 'BIMTABLE 35 200');
  assert.equal(bimTableCommand('10.5', '-2'), 'BIMTABLE 10.5 -2');
  assert.equal(bimTableCommand(0, 0), 'BIMTABLE 0 0');
  for (const [x, y] of [
    [NaN, 0],
    [0, Infinity],
    ['x', 0],
    [0, ''],
    ['', 0],
  ] as const) {
    assert.equal(bimTableCommand(x, y), null, `${String(x)} ${String(y)}`);
  }
});

test('the paper-table action requires a drawing, paper space, admission, BIM rows and finite coordinates', () => {
  const base = {
    x: 35,
    y: 200,
    documentOpen: true,
    paperSpace: true,
    commandAdmitted: true,
    componentTotal: 3,
  };
  assert.equal(bimTableReady(base), true);
  assert.equal(bimTableReady({ ...base, documentOpen: false }), false);
  assert.equal(bimTableReady({ ...base, paperSpace: false }), false);
  assert.equal(bimTableReady({ ...base, commandAdmitted: false }), false);
  assert.equal(bimTableReady({ ...base, componentTotal: 0 }), false);
  assert.equal(bimTableReady({ ...base, componentTotal: null }), false);
  assert.equal(bimTableReady({ ...base, x: NaN }), false);
  assert.equal(bimTableReady({ ...base, y: Infinity }), false);
  assert.equal(bimTableReady({ ...base, x: '' }), false);
});

test('BIMTABLE is an admitted argument command with the two-decimal paper grammar', () => {
  assert.ok('BIMTABLE' in ARGUMENT_COMMANDS);
  assert.equal(ARGUMENT_COMMANDS.BIMTABLE.parse('35 -12.5'), true);
  for (const text of ['', '35', '35 200 1', 'x 2', '1e3 2']) {
    assert.equal(ARGUMENT_COMMANDS.BIMTABLE.parse(text), false, JSON.stringify(text));
  }
  const typed = 'BIMTABLE 35 200';
  const admission = admitCommandText(typed, { status: loaded, domain: 'bim' });
  assert.equal(admission.kind, 'admitted');
  assert.equal(admission.reasonKey, null);
  assert.equal(admission.command, typed);
});

test('BIMTABLE belongs to the BIM domain only', () => {
  assert.deepEqual(commandOwnerDomains('BIMTABLE'), ['bim']);
  assert.equal(commandAllowedInDomain('BIMTABLE', 'bim'), true);
  assert.equal(commandAllowedInDomain('bimtable', 'bim'), true, 'case-insensitive');
  for (const other of ['cad2d', 'concept', 'mechanical']) {
    assert.equal(commandAllowedInDomain('BIMTABLE', other), false, other);
    const refusal = admitCommandText('BIMTABLE 35 200', { status: loaded, domain: other });
    assert.equal(refusal.kind, 'unsupported', other);
    assert.equal(refusal.reasonKey, 'command.domain', other);
  }
});

test('BIMTABLE is document-scoped: the start page refuses it before IPC', () => {
  assert.ok(DOCUMENT_SCOPED_COMMANDS.includes('BIMTABLE'));
  const start = admitCommandText('BIMTABLE 35 200', { status: noDocument, domain: 'bim' });
  assert.equal(start.kind, 'unavailable');
  assert.equal(start.reasonKey, NO_DOCUMENT_KEY);
});

test('the Schedules panel advertises BIMTABLE with bilingual static-snapshot copy', async () => {
  const entry = COMMAND_CATALOG.find(command => command.id === 'BIMTABLE');
  assert.deepEqual(
    { ...entry },
    { id: 'BIMTABLE', labelKey: 'draw.kind.bimtable', icon: 'table', group: 'annotate' },
  );
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'draw.kind.bimtable',
    'bim.schedule.table',
    'bim.schedule.table_x',
    'bim.schedule.table_y',
    'bim.schedule.table_hint',
    'bim.schedule.table_no_document',
    'bim.schedule.table_no_sheet',
    'bim.schedule.table_empty',
    'bim.schedule.table_unavailable',
    'bim.schedule.table_invalid',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim() !== '', `zh ${key}`);
    assert.ok(en[key].trim() !== '', `en ${key}`);
    for (const value of [zh[key], en[key]]) {
      assert.equal(/autocad/i.test(value), false, `${key} names a reference product`);
      assert.equal(/revit/i.test(value), false, `${key} names a reference product`);
      assert.equal(value.includes('2024'), false, `${key} pins a release year`);
    }
  }
  assert.notEqual(zh['bim.schedule.table_hint'], en['bim.schedule.table_hint']);
  assert.match(zh['bim.schedule.table_hint'], /静态/);
  assert.match(zh['bim.schedule.table_hint'], /不创建明细表对象/);
  assert.match(zh['bim.schedule.table_hint'], /不随 BIM 数据自动更新/);
  assert.match(en['bim.schedule.table_hint'], /static/);
  assert.match(en['bim.schedule.table_hint'], /creates no schedule object/);
  assert.match(en['bim.schedule.table_hint'], /does not update when the BIM data changes/);
});

test('the Schedules panel wires the X/Y inputs and paper-table button to the one command funnel', async () => {
  const source = await readModule('domains/bim/BimSchedule.tsx');
  assert.ok(source.includes("shell.canCommand('BIMTABLE')"));
  assert.ok(source.includes('bimTableCommand(tableX, tableY)'));
  assert.ok(source.includes('bimTableReady({'));
  assert.ok(source.includes('shell.runCommand(tableCommand)'));
  assert.ok(source.includes("t('bim.schedule.table_x')"));
  assert.ok(source.includes("t('bim.schedule.table_y')"));
  assert.ok(source.includes("t('bim.schedule.table')"));
  assert.ok(source.includes("t('bim.schedule.table_hint')"));
  assert.ok(source.includes("t('bim.schedule.table_no_document')"));
  assert.ok(source.includes("t('bim.schedule.table_no_sheet')"));
  assert.ok(source.includes("t('bim.schedule.table_empty')"));
  assert.ok(source.includes("t('bim.schedule.table_unavailable')"));
  assert.ok(source.includes('disabled={!canWriteTable}'));
  assert.equal(source.includes("invoke('cad_command'"), false, 'no second command channel');
  assert.equal(/[\u4e00-\u9fff]/.test(source), false, 'no hard-coded CJK in the panel');
  const model = await readModule('domains/bim/schedule-model.ts');
  assert.equal(/[\u4e00-\u9fff]/.test(model), false, 'no hard-coded CJK in the schedule model');
});
