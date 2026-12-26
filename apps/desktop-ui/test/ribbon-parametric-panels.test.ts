// The Parametric tab's Geometric and Dimensional panels.
//
// Both panels used to be whole-panel pending notes. They now offer the real
// `GEOMCONSTRAINT <kind>` / `DELCONSTRAINT` / bare `DIMCONSTRAINT` commands the
// host runs, while every reference tool the 2D constraint slice does not
// implement stays a disabled row with its own refusal sentence. This suite pins
// the command strings, the absence of fake buttons, the shared admission, and
// the catalog keys the model references.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  PARAMETRIC_DIMENSIONAL_PANEL,
  PARAMETRIC_GEOMETRIC_PANEL,
  PARAMETRIC_MANAGE_PANEL,
} from '../src/ribbon/panel-items.ts';
import { RIBBON_TABS } from '../src/ribbon/tabs.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { ARGUMENT_COMMANDS, DOCUMENT_SCOPED_COMMANDS } from '../src/commands/gating.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

const DOC = { documentLabel: 'drawing.dwg', loading: false };
const NO_DOC = { documentLabel: null, loading: false };

setCommandCatalog(HOST_NAMES);

function dispatchTokens(item) {
  return [item.command, item.standardView, item.viewPreset, item.action]
    .filter(token => token !== undefined);
}

test('the Parametric tab keeps its panel order with Geometric and Dimensional wired', () => {
  const tab = RIBBON_TABS.find(entry => entry.id === 'parametric');
  assert.ok(tab, 'the Parametric tab exists');
  assert.deepEqual(tab.panels.map(panel => panel.id), ['geometric', 'dimensional', 'parametric_manage']);
  assert.equal(Boolean(PARAMETRIC_GEOMETRIC_PANEL.pending), false, 'Geometric is wired now');
  assert.equal(Boolean(PARAMETRIC_DIMENSIONAL_PANEL.pending), false, 'Dimensional is wired now');
  assert.ok(PARAMETRIC_GEOMETRIC_PANEL.items.length > 0);
  assert.ok(PARAMETRIC_DIMENSIONAL_PANEL.items.length > 0);
  // The Manage panel's Parameters Manager entry is untouched.
  assert.equal(Boolean(PARAMETRIC_MANAGE_PANEL.pending), false);
  assert.deepEqual(PARAMETRIC_MANAGE_PANEL.items.map(item => item.action), [SHELL_ACTIONS.parameters]);
  assert.equal(PARAMETRIC_MANAGE_PANEL.items[0].command, undefined);
});

test('the Geometric panel wires the real GEOMCONSTRAINT kinds and DELCONSTRAINT', () => {
  const commands = PARAMETRIC_GEOMETRIC_PANEL.items
    .filter(item => typeof item.command === 'string')
    .map(item => item.command);
  assert.deepEqual(commands, [
    'GEOMCONSTRAINT COINCIDENT',
    'GEOMCONSTRAINT CONCENTRIC',
    'GEOMCONSTRAINT FIX',
    'GEOMCONSTRAINT PARALLEL',
    'GEOMCONSTRAINT PERPENDICULAR',
    'GEOMCONSTRAINT HORIZONTAL',
    'GEOMCONSTRAINT VERTICAL',
    'GEOMCONSTRAINT TANGENT',
    'GEOMCONSTRAINT MIDPOINT',
    'GEOMCONSTRAINT SYMMETRIC',
    'GEOMCONSTRAINT PIERCE',
    'GEOMCONSTRAINT EQUAL',
    'DELCONSTRAINT',
  ]);
  const catalog = new Set(COMMAND_CATALOG.map(command => command.id));
  for (const command of commands) {
    const [base, argument] = [command.split(/\s+/)[0], command.split(/\s+/).slice(1).join(' ')];
    assert.ok(catalog.has(base), `${command}: ${base} must be a catalogued command`);
    assert.ok(DOCUMENT_SCOPED_COMMANDS.includes(base), `${base} needs an open drawing`);
    if (argument === '') continue;
    assert.equal(ARGUMENT_COMMANDS[base]?.parse(argument), true, `${command} must pass the local grammar`);
  }
});

test('CONCENTRIC rides the shared GEOMCONSTRAINT admission', () => {
  for (const command of [
    'GEOMCONSTRAINT CONCENTRIC', 'GEOMCONSTRAINT CONC',
    'GEOMCONSTRAINT TANGENT', 'GEOMCONSTRAINT TAN',
    'GEOMCONSTRAINT MIDPOINT', 'GEOMCONSTRAINT MID',
    'GEOMCONSTRAINT SYMMETRIC', 'GEOMCONSTRAINT SYM',
    'GEOMCONSTRAINT FIX', 'GEOMCONSTRAINT FIXED',
    'GEOMCONSTRAINT PIERCE',
  ]) {
    const admission = admitCommandText(command, { status: DOC });
    assert.deepEqual(admission, { kind: 'admitted', command, reasonKey: null }, command);
  }
  const refused = admitCommandText('GEOMCONSTRAINT COLLINEAR', { status: DOC });
  assert.equal(refused.kind, 'unsupported', 'an unimplemented relation never reaches IPC as a live button');
  assert.equal(refused.reasonKey, 'command.unsupported');
});

test('the Dimensional panel wires bare DIMCONSTRAINT and keeps value-taking variants pending', () => {
  const commands = PARAMETRIC_DIMENSIONAL_PANEL.items
    .filter(item => typeof item.command === 'string')
    .map(item => item.command);
  assert.deepEqual(commands, ['DIMCONSTRAINT'], 'only the bare Smart Dimension command is dispatched');
  const smart = PARAMETRIC_DIMENSIONAL_PANEL.items.find(item => item.command === 'DIMCONSTRAINT');
  assert.ok(smart, 'Smart Dimension is present');
  assert.equal(smart.labelKey, 'ribbon.parametric.smart_dimension');
  assert.equal(smart.hintKey, 'ribbon.parametric.smart_dimension.hint');
  assert.equal(smart.large, true);
  for (const id of [
    'DCLINEAR', 'DCALIGNED', 'DCHORIZONTAL', 'DCVERTICAL',
    'DCANGULAR', 'DCRADIUS', 'DCDIAMETER', 'DCCONVERT',
  ]) {
    const item = PARAMETRIC_DIMENSIONAL_PANEL.items.find(entry => entry.id === id);
    assert.ok(item, `${id} stays as a named reference row`);
    assert.equal(item.command, undefined, `${id} must not send an untyped DIMCONSTRAINT variant`);
    assert.equal(typeof item.pendingKey, 'string', `${id} names its refusal`);
  }
});

test('no Parametric item is a fake button: one dispatch token or one explicit refusal', () => {
  for (const panel of [PARAMETRIC_GEOMETRIC_PANEL, PARAMETRIC_DIMENSIONAL_PANEL]) {
    for (const item of panel.items) {
      const tokens = dispatchTokens(item);
      const pending = typeof item.pendingKey === 'string';
      assert.equal(tokens.length + (pending ? 1 : 0), 1, `${item.id} carries exactly one token or one refusal`);
      if (pending) {
        assert.equal(tokens.length, 0, `${item.id} must not dispatch behind its refusal`);
        assert.ok(item.pendingKey.length > 0, `${item.id} names its refusal`);
      } else {
        assert.equal(item.pendingKey, undefined, `${item.id} is live and has no refusal sentence`);
      }
    }
  }
});

test('every live Parametric button rides the shared admission', () => {
  for (const item of [...PARAMETRIC_GEOMETRIC_PANEL.items, ...PARAMETRIC_DIMENSIONAL_PANEL.items]) {
    if (typeof item.command !== 'string') continue;
    const document = admitCommandText(item.command, { status: DOC });
    assert.deepEqual(document, { kind: 'admitted', command: item.command, reasonKey: null }, item.command);
    const startPage = admitCommandText(item.command, { status: NO_DOC });
    assert.equal(startPage.kind, 'unavailable', item.command);
    assert.equal(startPage.reasonKey, 'plot.no_document', `${item.command} needs a drawing`);
  }
});

test('every Parametric label, hint and refusal key exists in both catalogs', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = new Set();
  for (const panel of [PARAMETRIC_GEOMETRIC_PANEL, PARAMETRIC_DIMENSIONAL_PANEL]) {
    assert.equal(typeof zh[panel.titleKey], 'string', panel.titleKey);
    assert.equal(typeof en[panel.titleKey], 'string', panel.titleKey);
    for (const item of panel.items) {
      keys.add(item.labelKey);
      if (item.hintKey) keys.add(item.hintKey);
      if (item.pendingKey) keys.add(item.pendingKey);
    }
  }
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].length > 0 && en[key].length > 0, `${key} must be non-empty`);
  }
  assert.match(zh['ribbon.parametric.geometric.hint'], /PIERCE/);
  assert.match(en['ribbon.parametric.geometric.hint'], /PIERCE/);
  for (const key of [
    'constraint.kind.concentric', 'constraint.kind.pierce', 'ribbon.parametric.geometric.hint',
    'ribbon.parametric.smart_dimension', 'ribbon.parametric.smart_dimension.hint',
    'ribbon.parametric.dimensional.pending',
  ]) {
    assert.ok(keys.has(key), `the panel references ${key}`);
  }
});

test('the Parametric panels keep their copy in the catalog and use known icons', async () => {
  const source = await readModule('ribbon/parametric-panels.ts');
  assert.ok(!/[\u3400-\u9fff]/.test(source), 'parametric-panels.ts must not carry hardcoded CJK');
  assert.ok(source.includes('GEOMCONSTRAINT ${kind}'), 'the relation buttons build the typed command');
  assert.ok(source.includes("command: 'DELCONSTRAINT'"));
  assert.ok(source.includes("command: 'DIMCONSTRAINT'"));
  const icons = await readModule('icons.tsx');
  const map = icons.match(/const P = \{([\s\S]*?)\n\};/);
  assert.ok(map, 'expected the icon name map in icons.tsx');
  const names = new Set([...map[1].matchAll(/\n\s*([A-Za-z][A-Za-z0-9]*):/g)].map(match => match[1]));
  for (const item of [...PARAMETRIC_GEOMETRIC_PANEL.items, ...PARAMETRIC_DIMENSIONAL_PANEL.items]) {
    assert.ok(names.has(item.icon), `${item.id}: icons.tsx must define '${item.icon}'`);
  }
});
