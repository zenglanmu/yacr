// The mechanical Sketch Chamfer surface contract.
//
// `SKETCHCHAMFER <distance> [<distance2>]` is the already-typed host command; the
// builder only refuses inputs the grammar cannot carry (empty, non-finite or
// non-positive distances). The tray row and ribbon entry are chrome-local: both
// open the panel, which owns the distances and dispatches the typed line on the
// shared `cad_command` funnel. No new IPC, storage key or command name is
// introduced.
import test from 'node:test';
import assert from 'node:assert/strict';
import { sketchChamferCommand } from '../src/domains/mechanical/sketch-chamfer.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { commandOwnerDomains } from '../src/commands/command-domains.ts';
import {
  MECHANICAL_HELP_ENTRIES,
  mechanicalHelpEntryFor,
} from '../src/domains/mechanical/mechanical-help.ts';
import { readCatalog, readModule } from './helpers.ts';

const items = MECHANICAL_RIBBON_TABS.flatMap(tab => tab.panels).flatMap(panel => [...panel.items]);

test('the sketch chamfer line is the exact typed distance form', () => {
  assert.equal(sketchChamferCommand(2), 'SKETCHCHAMFER 2');
  assert.equal(sketchChamferCommand('2'), 'SKETCHCHAMFER 2');
  assert.equal(sketchChamferCommand('0.5'), 'SKETCHCHAMFER 0.5');
  assert.equal(sketchChamferCommand('2.0'), 'SKETCHCHAMFER 2');
  assert.equal(sketchChamferCommand(' 12.25 '), 'SKETCHCHAMFER 12.25');
  assert.equal(sketchChamferCommand('1', '3'), 'SKETCHCHAMFER 1 3');
  assert.equal(sketchChamferCommand(' 2.5 ', ' 0.25 '), 'SKETCHCHAMFER 2.5 0.25');
  assert.equal(sketchChamferCommand('2', ''), 'SKETCHCHAMFER 2', 'empty second keeps symmetry');
  assert.equal(sketchChamferCommand('2', '  '), 'SKETCHCHAMFER 2', 'blank second keeps symmetry');
});

test('the sketch chamfer builder refuses empty, non-finite and non-positive distances', () => {
  for (const distance of [
    '',
    ' ',
    '0',
    '-1',
    'x',
    'NaN',
    'Infinity',
    NaN,
    Infinity,
    -Infinity,
    0,
    -2,
  ]) {
    assert.equal(sketchChamferCommand(distance), null, JSON.stringify(String(distance)));
  }
  for (const second of ['0', '-1', 'x', 'NaN', 'Infinity', NaN, Infinity, -Infinity, 0, -2]) {
    assert.equal(
      sketchChamferCommand('2', second),
      null,
      `second ${JSON.stringify(String(second))}`,
    );
  }
});

test('the sketch chamfer ribbon row opens the tray panel through the shell action', () => {
  assert.equal(SHELL_ACTIONS.sketchChamfer, 'sketchChamfer');
  const item = items.find(entry => entry.id === 'mechanical.sketch_chamfer');
  assert.ok(item, 'the Sketch Chamfer row exists');
  assert.equal(item.action, SHELL_ACTIONS.sketchChamfer);
  assert.equal(item.labelKey, 'draw.kind.sketchchamfer');
  assert.equal(item.icon, 'chamfer');
  assert.equal(item.command, undefined, 'the panel owns the typed command');
  assert.equal(item.pendingKey, undefined);
  assert.equal(item.hintKey, undefined, 'the row adds no explicit hint');
  const help = mechanicalHelpEntryFor('action', SHELL_ACTIONS.sketchChamfer);
  assert.ok(help && help.kind === 'action');
  assert.equal(help.id, 'mechanical.sketch_chamfer');
  assert.equal(help.labelKey, 'draw.kind.sketchchamfer');
  assert.ok(
    MECHANICAL_HELP_ENTRIES.some(
      entry => entry.kind === 'action' && entry.action === SHELL_ACTIONS.sketchChamfer,
    ),
  );
});

test('the sketch chamfer tray panel is a real sketchChamfer body appended before the mirror-component row', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'sketch.chamfer');
  assert.ok(panel, 'the sketch chamfer panel is in the mechanical tray');
  assert.equal(panel.kind, 'sketchChamfer');
  assert.equal(panel.titleKey, 'sketchchamfer.panel.title');
  assert.equal(panel.pendingKey, undefined, 'the panel is a real body, not a pending row');
  assert.equal(MECHANICAL_TRAY[MECHANICAL_TRAY.length - 2]?.id, 'sketch.chamfer');
});

test('the action table, tray body, slots and registry know the sketchChamfer kind', async () => {
  const actions = await readModule('chrome/panel-actions.ts');
  assert.match(actions, /sketchChamfer: \(\) => focusTrayPanel\('sketch\.chamfer'\)/);
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.match(
    body,
    /import \{ SketchChamferPanel \} from '\.\.\/mechanical\/SketchChamferPanel\.tsx';/,
  );
  assert.match(body, /case 'sketchChamfer': return <SketchChamferPanel \/>;/);
  const slots = await readModule('domains/ui/slots.ts');
  assert.match(slots, /\| 'sketchChamfer'/);
  const registry = await readModule('domains/ui/registry.ts');
  assert.match(registry, /'sketchChamfer'/);
});

test('the panel dispatches the typed line and shows host refusals verbatim', async () => {
  const source = await readModule('domains/mechanical/SketchChamferPanel.tsx');
  assert.match(source, /import \{ invoke \} from '\.\.\/\.\.\/host\/invoke\.ts';/);
  assert.match(source, /invoke\('cad_command', \{ command \}\)/);
  assert.match(source, /refusalText\(answer, command\)/);
  assert.match(source, /role="alert"/);
  assert.match(source, /sketchChamferCommand\(distance, distance2\)/);
  assert.match(source, /const \[distance, setDistance\] = useState\(''\);/, 'no fabricated default distance');
  assert.match(source, /const \[distance2, setDistance2\] = useState\(''\);/, 'no fabricated second distance');
  assert.match(source, /t\('sketchchamfer\.hint'\)/);
  assert.match(source, /t\('sketchchamfer\.distance2'\)/);
  assert.match(source, /const hasDocument = \(shell\.status\?\.documentLabel \?\? null\) !== null;/);
  assert.match(
    source,
    /if \(command === null\) \{\s*setError\(t\('sketchchamfer\.invalid'\)\);\s*return;/,
    'local validation refuses before IPC',
  );
  assert.match(source, /t\('sketchchamfer\.no_document'\)/);
  assert.match(source, /disabled=\{locked \|\| invalid\}/);
  assert.equal((source.match(/invoke\(/g) ?? []).length, 1, 'one command funnel only');
  assert.equal(source.includes('localStorage'), false);
  assert.equal(source.includes('sessionStorage'), false);
});

test('SKETCHCHAMFER is mechanical-only and the argument grammar mirrors the host', () => {
  assert.deepEqual(commandOwnerDomains('SKETCHCHAMFER'), ['mechanical']);
  const row = COMMAND_CATALOG.find(command => command.id === 'SKETCHCHAMFER');
  assert.ok(row, 'the catalog row exists');
  assert.equal(row.labelKey, 'draw.kind.sketchchamfer');
  assert.equal(row.icon, 'chamfer');
  assert.equal(row.group, 'modify');
  const parse = ARGUMENT_COMMANDS.SKETCHCHAMFER.parse;
  for (const text of ['2', '0.5', '12.25', ' 2 ', '1 3', ' 2.5  0.25 ']) {
    assert.equal(parse(text), true, text);
  }
  for (const text of [
    '', '0', '-1', 'NaN', 'inf', 'x', '1e3', '+2', '2 3 4', '2 0', '2 -1', '2 x',
  ]) {
    assert.equal(parse(text), false, text);
  }
});

test('both catalogs carry every sketch-chamfer copy key', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  const keys = [
    'draw.kind.sketchchamfer',
    'sketchchamfer.panel.title',
    'sketchchamfer.hint',
    'sketchchamfer.distance',
    'sketchchamfer.distance2',
    'sketchchamfer.apply',
    'sketchchamfer.invalid',
    'sketchchamfer.no_document',
  ];
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.ok(en[key].trim().length > 0, `en ${key} non-empty`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} non-empty`);
  }
  assert.equal(en['draw.kind.sketchchamfer'], 'Sketch Chamfer');
  assert.deepEqual(Object.keys(en).sort(), Object.keys(zh).sort());
});

test('the sketch chamfer source files stay inside the code-file ceiling', async () => {
  for (const name of [
    'domains/mechanical/sketch-chamfer.ts',
    'domains/mechanical/SketchChamferPanel.tsx',
  ]) {
    const source = await readModule(name);
    assert.ok(source.split('\n').length <= 1000, `${name} stays at or below 1000 lines`);
  }
});
