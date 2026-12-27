// The mechanical Assembly Mirror Components surface contract.
//
// `MIRRORCOMPONENT <X|Y|Z> [<offset>]` is the already-typed host command; the
// builder only refuses inputs the grammar cannot carry (a plane other than
// X/Y/Z, a non-decimal or non-finite offset). The tray row and the ribbon entry
// are chrome-local: both open the panel, which owns the plane/offset choice and
// dispatches the typed line on the shared `cad_command` funnel. No new IPC,
// storage key or CSS file is introduced.
import test from 'node:test';
import assert from 'node:assert/strict';
import { mirrorComponentCommand } from '../src/domains/mechanical/mirror-component.ts';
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

test('the mirror component line is the exact typed plane and optional offset form', () => {
  assert.equal(mirrorComponentCommand('X', ''), 'MIRRORCOMPONENT X');
  assert.equal(mirrorComponentCommand('X', '  '), 'MIRRORCOMPONENT X');
  assert.equal(mirrorComponentCommand('x', ''), 'MIRRORCOMPONENT X', 'the plane is case-insensitive');
  assert.equal(mirrorComponentCommand('Y', '-3'), 'MIRRORCOMPONENT Y -3');
  assert.equal(mirrorComponentCommand('Z', '2.5'), 'MIRRORCOMPONENT Z 2.5');
  assert.equal(mirrorComponentCommand(' X ', ' 2.50 '), 'MIRRORCOMPONENT X 2.5');
  assert.equal(mirrorComponentCommand('z', '+0.25'), 'MIRRORCOMPONENT Z 0.25');
  assert.equal(mirrorComponentCommand('X', 5), 'MIRRORCOMPONENT X 5');
});

test('the mirror component builder refuses bad planes and non-finite offsets', () => {
  for (const plane of ['', ' ', 'W', 'X Y', 'XY', '1', '-X']) {
    assert.equal(mirrorComponentCommand(plane, ''), null, JSON.stringify(plane));
  }
  for (const offset of [
    'abc',
    'NaN',
    'Infinity',
    '-Infinity',
    '1e3',
    '5.',
    '.5',
    '1 2',
    '0x10',
    NaN,
    Infinity,
    -Infinity,
    '9'.repeat(400),
  ]) {
    assert.equal(
      mirrorComponentCommand('X', offset),
      null,
      JSON.stringify(String(offset)),
    );
  }
});

test('the mirror component ribbon row opens the tray panel through the shell action', () => {
  assert.equal(SHELL_ACTIONS.mirrorComponent, 'mirrorComponent');
  const item = items.find(entry => entry.id === 'mechanical.mirror_component');
  assert.ok(item, 'the Mirror Components row exists');
  assert.equal(item.action, SHELL_ACTIONS.mirrorComponent);
  assert.equal(item.labelKey, 'draw.kind.mirrorcomponent');
  assert.equal(item.icon, 'mirror');
  assert.equal(item.command, undefined, 'the panel owns the typed command');
  assert.equal(item.pendingKey, undefined);
  assert.equal(item.hintKey, undefined, 'the row adds no explicit hint');
  const help = mechanicalHelpEntryFor('action', SHELL_ACTIONS.mirrorComponent);
  assert.ok(help && help.kind === 'action');
  assert.equal(help.id, 'mechanical.mirror_component');
  assert.equal(help.labelKey, 'draw.kind.mirrorcomponent');
  assert.ok(
    MECHANICAL_HELP_ENTRIES.some(
      entry => entry.kind === 'action' && entry.action === SHELL_ACTIONS.mirrorComponent,
    ),
  );
});

test('the mirror component tray panel is a real mirrorComponent body in the mechanical tray', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'assembly.mirrorComponent');
  assert.ok(panel, 'the mirror component panel is in the mechanical tray');
  assert.equal(panel.kind, 'mirrorComponent');
  assert.equal(panel.titleKey, 'mirrorcomponent.panel.title');
  assert.equal(panel.pendingKey, undefined, 'the panel is a real body, not a pending row');
  assert.equal(MECHANICAL_TRAY[MECHANICAL_TRAY.length - 2]?.id, 'assembly.mirrorComponent');
  assert.equal(MECHANICAL_TRAY[MECHANICAL_TRAY.length - 3]?.id, 'sketch.chamfer');
});

test('the action table, tray body, slots and registry know the mirrorComponent kind', async () => {
  const actions = await readModule('chrome/panel-actions.ts');
  assert.match(actions, /mirrorComponent: \(\) => focusTrayPanel\('assembly\.mirrorComponent'\)/);
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.match(
    body,
    /import \{ MirrorComponentPanel \} from '\.\.\/mechanical\/MirrorComponentPanel\.tsx';/,
  );
  assert.match(body, /case 'mirrorComponent': return <MirrorComponentPanel \/>;/);
  const slots = await readModule('domains/ui/slots.ts');
  assert.match(slots, /\| 'mirrorComponent'/);
  const registry = await readModule('domains/ui/registry.ts');
  assert.match(registry, /'componentPattern', 'mirrorComponent', 'assemblyInsert'/);
});

test('the panel dispatches the typed line and shows host refusals verbatim', async () => {
  const source = await readModule('domains/mechanical/MirrorComponentPanel.tsx');
  assert.match(source, /import \{ invoke \} from '\.\.\/\.\.\/host\/invoke\.ts';/);
  assert.match(source, /invoke\('cad_command', \{ command \}\)/);
  assert.match(source, /refusalText\(answer, command\)/);
  assert.match(source, /role="alert"/);
  assert.match(source, /mirrorComponentCommand\(axis, offset\)/);
  assert.match(source, /useState<'X' \| 'Y' \| 'Z'>\('X'\)/, 'the default plane is X');
  assert.match(source, /const \[offset, setOffset\] = useState\(''\);/, 'no fabricated default offset');
  assert.match(source, /t\('mirrorcomponent\.hint'\)/);
  assert.match(source, /t\('mirrorcomponent\.axis'\)/);
  assert.match(source, /t\('mirrorcomponent\.offset'\)/);
  assert.match(source, /const hasDocument = \(shell\.status\?\.documentLabel \?\? null\) !== null;/);
  assert.match(source, /<fieldset[^>]*disabled=\{!hasDocument \|\| busy\}/, 'no-document fieldset is disabled');
  assert.match(
    source,
    /if \(command === null\) \{\s*setError\(t\('mirrorcomponent\.invalid'\)\);\s*return;/,
    'local validation refuses before IPC',
  );
  assert.match(source, /t\('mirrorcomponent\.no_document'\)/);
  assert.match(source, /disabled=\{locked \|\| invalid\}/);
  assert.equal((source.match(/invoke\(/g) ?? []).length, 1, 'one command funnel only');
  assert.equal(source.includes('localStorage'), false);
  assert.equal(source.includes('sessionStorage'), false);
});

test('MIRRORCOMPONENT is mechanical-only and the argument grammar mirrors the host', () => {
  assert.deepEqual(commandOwnerDomains('MIRRORCOMPONENT'), ['mechanical']);
  const row = COMMAND_CATALOG.find(command => command.id === 'MIRRORCOMPONENT');
  assert.ok(row, 'the catalog row exists');
  assert.equal(row.labelKey, 'draw.kind.mirrorcomponent');
  assert.equal(row.icon, 'mirror');
  assert.equal(row.group, 'modify');
  const parse = ARGUMENT_COMMANDS.MIRRORCOMPONENT.parse;
  for (const text of ['X', 'x', 'Z 2.5', 'Y -3', ' X ', ' Z +2.5 ', 'y 0']) {
    assert.equal(parse(text), true, text);
  }
  for (const text of [
    '',
    ' ',
    'W',
    'X Y',
    'X 1 2',
    'X abc',
    'X NaN',
    'X inf',
    'X 1e3',
    'X 5.',
    'X .5',
    'X ' + '9'.repeat(400),
  ]) {
    assert.equal(parse(text), false, text);
  }
});

test('both catalogs carry every mirror-component copy key', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  const keys = [
    'draw.kind.mirrorcomponent',
    'mirrorcomponent.panel.title',
    'mirrorcomponent.hint',
    'mirrorcomponent.axis',
    'mirrorcomponent.axis.x',
    'mirrorcomponent.axis.y',
    'mirrorcomponent.axis.z',
    'mirrorcomponent.offset',
    'mirrorcomponent.apply',
    'mirrorcomponent.invalid',
    'mirrorcomponent.no_document',
  ];
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.ok(en[key].trim().length > 0, `en ${key} non-empty`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} non-empty`);
  }
  assert.equal(en['draw.kind.mirrorcomponent'], 'Mirror Components');
  assert.equal(zh['draw.kind.mirrorcomponent'], '镜像零部件');
  assert.deepEqual(Object.keys(en).sort(), Object.keys(zh).sort());
});

test('the mirror component source files stay inside the code-file ceiling', async () => {
  for (const name of [
    'domains/mechanical/mirror-component.ts',
    'domains/mechanical/MirrorComponentPanel.tsx',
  ]) {
    const source = await readModule(name);
    assert.ok(source.split('\n').length <= 1000, `${name} stays at or below 1000 lines`);
  }
});
