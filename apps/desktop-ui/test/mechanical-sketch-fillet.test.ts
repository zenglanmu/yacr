// The mechanical Sketch Fillet surface contract.
//
// `SKETCHFILLET <radius>` is the already-typed host command; the builder only
// refuses inputs the grammar cannot carry (empty, non-finite or non-positive
// radius). The tray row and ribbon entry are chrome-local: both open the panel,
// which owns the radius and dispatches the typed line on the shared
// `cad_command` funnel. No new IPC, storage key or command name is introduced.
import test from 'node:test';
import assert from 'node:assert/strict';
import { sketchFilletCommand } from '../src/domains/mechanical/sketch-fillet.ts';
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

test('the sketch fillet line is the exact typed radius form', () => {
  assert.equal(sketchFilletCommand(2), 'SKETCHFILLET 2');
  assert.equal(sketchFilletCommand('2'), 'SKETCHFILLET 2');
  assert.equal(sketchFilletCommand('0.5'), 'SKETCHFILLET 0.5');
  assert.equal(sketchFilletCommand('2.0'), 'SKETCHFILLET 2');
  assert.equal(sketchFilletCommand(' 12.25 '), 'SKETCHFILLET 12.25');
});

test('the sketch fillet builder refuses empty, non-finite and non-positive radii', () => {
  for (const radius of [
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
    assert.equal(sketchFilletCommand(radius), null, JSON.stringify(String(radius)));
  }
});

test('the sketch fillet ribbon row opens the tray panel through the shell action', () => {
  assert.equal(SHELL_ACTIONS.sketchFillet, 'sketchFillet');
  const item = items.find(entry => entry.id === 'mechanical.sketch_fillet');
  assert.ok(item, 'the Sketch Fillet row exists');
  assert.equal(item.action, SHELL_ACTIONS.sketchFillet);
  assert.equal(item.labelKey, 'draw.kind.sketchfillet');
  assert.equal(item.icon, 'fillet');
  assert.equal(item.command, undefined, 'the panel owns the typed command');
  assert.equal(item.pendingKey, undefined);
  assert.equal(item.hintKey, undefined, 'the row adds no explicit hint');
  const help = mechanicalHelpEntryFor('action', SHELL_ACTIONS.sketchFillet);
  assert.ok(help && help.kind === 'action');
  assert.equal(help.id, 'mechanical.sketch_fillet');
  assert.equal(help.labelKey, 'draw.kind.sketchfillet');
  assert.ok(
    MECHANICAL_HELP_ENTRIES.some(
      entry => entry.kind === 'action' && entry.action === SHELL_ACTIONS.sketchFillet,
    ),
  );
});

test('the sketch fillet tray panel is a real sketchFillet body appended before the sketch-chamfer and mirror-component rows', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'sketch.fillet');
  assert.ok(panel, 'the sketch fillet panel is in the mechanical tray');
  assert.equal(panel.kind, 'sketchFillet');
  assert.equal(panel.titleKey, 'sketchfillet.panel.title');
  assert.equal(panel.pendingKey, undefined, 'the panel is a real body, not a pending row');
  assert.equal(MECHANICAL_TRAY[MECHANICAL_TRAY.length - 3]?.id, 'sketch.fillet');
});

test('the action table, tray body, slots and registry know the sketchFillet kind', async () => {
  const actions = await readModule('chrome/panel-actions.ts');
  assert.match(actions, /sketchFillet: \(\) => focusTrayPanel\('sketch\.fillet'\)/);
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.match(
    body,
    /import \{ SketchFilletPanel \} from '\.\.\/mechanical\/SketchFilletPanel\.tsx';/,
  );
  assert.match(body, /case 'sketchFillet': return <SketchFilletPanel \/>;/);
  const slots = await readModule('domains/ui/slots.ts');
  assert.match(slots, /\| 'sketchFillet'/);
  const registry = await readModule('domains/ui/registry.ts');
  assert.match(registry, /'sketchFillet'/);
});

test('the panel dispatches the typed line and shows host refusals verbatim', async () => {
  const source = await readModule('domains/mechanical/SketchFilletPanel.tsx');
  assert.match(source, /import \{ invoke \} from '\.\.\/\.\.\/host\/invoke\.ts';/);
  assert.match(source, /invoke\('cad_command', \{ command \}\)/);
  assert.match(source, /refusalText\(answer, command\)/);
  assert.match(source, /role="alert"/);
  assert.match(source, /sketchFilletCommand\(radius\)/);
  assert.match(source, /const \[radius, setRadius\] = useState\(''\);/, 'no fabricated default radius');
  assert.match(source, /const hasDocument = \(shell\.status\?\.documentLabel \?\? null\) !== null;/);
  assert.match(
    source,
    /if \(command === null\) \{\s*setError\(t\('sketchfillet\.invalid'\)\);\s*return;/,
    'local validation refuses before IPC',
  );
  assert.match(source, /t\('sketchfillet\.no_document'\)/);
  assert.match(source, /disabled=\{locked \|\| invalid\}/);
  assert.equal((source.match(/invoke\(/g) ?? []).length, 1, 'one command funnel only');
  assert.equal(source.includes('localStorage'), false);
  assert.equal(source.includes('sessionStorage'), false);
});

test('SKETCHFILLET is mechanical-only and the argument grammar mirrors the host', () => {
  assert.deepEqual(commandOwnerDomains('SKETCHFILLET'), ['mechanical']);
  const row = COMMAND_CATALOG.find(command => command.id === 'SKETCHFILLET');
  assert.ok(row, 'the catalog row exists');
  assert.equal(row.labelKey, 'draw.kind.sketchfillet');
  assert.equal(row.icon, 'fillet');
  assert.equal(row.group, 'modify');
  const parse = ARGUMENT_COMMANDS.SKETCHFILLET.parse;
  for (const text of ['2', '0.5', '12.25', ' 2 ']) {
    assert.equal(parse(text), true, text);
  }
  for (const text of ['', '2 3', '0', '-1', 'NaN', 'inf', 'x', '1e3', '+2']) {
    assert.equal(parse(text), false, text);
  }
});

test('both catalogs carry every sketch-fillet copy key', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  const keys = [
    'draw.kind.sketchfillet',
    'sketchfillet.panel.title',
    'sketchfillet.hint',
    'sketchfillet.radius',
    'sketchfillet.apply',
    'sketchfillet.invalid',
    'sketchfillet.no_document',
  ];
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.ok(en[key].trim().length > 0, `en ${key} non-empty`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} non-empty`);
  }
  assert.equal(en['draw.kind.sketchfillet'], 'Sketch Fillet');
  assert.deepEqual(Object.keys(en).sort(), Object.keys(zh).sort());
});

test('the sketch fillet source files stay inside the code-file ceiling', async () => {
  for (const name of [
    'domains/mechanical/sketch-fillet.ts',
    'domains/mechanical/SketchFilletPanel.tsx',
  ]) {
    const source = await readModule(name);
    assert.ok(source.split('\n').length <= 1000, `${name} stays at or below 1000 lines`);
  }
});
