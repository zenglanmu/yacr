// The mechanical Assembly Linear Component Pattern surface contract.
//
// `COMPONENTPATTERN LINEAR <count> <dx> <dy> <dz>` is the already-typed host
// command; the builder only refuses inputs the grammar cannot carry (a count
// outside 2..=64, non-finite offsets, a zero offset vector). The tray row and
// the ribbon entry are chrome-local: both open the panel, which owns
// count/offset and dispatches the typed line on the shared `cad_command`
// funnel. No new IPC, storage key or CSS file is introduced.
import test from 'node:test';
import assert from 'node:assert/strict';
import { componentPatternCommand } from '../src/domains/mechanical/component-pattern.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { commandOwnerDomains } from '../src/commands/command-domains.ts';
import { MECHANICAL_HELP_ENTRIES } from '../src/domains/mechanical/mechanical-help.ts';
import { readCatalog, readModule } from './helpers.ts';

const items = MECHANICAL_RIBBON_TABS.flatMap(tab => tab.panels).flatMap(panel => [...panel.items]);

test('the component pattern line is the exact LINEAR five-token form', () => {
  assert.equal(componentPatternCommand(3, 10, 0, 0), 'COMPONENTPATTERN LINEAR 3 10 0 0');
  assert.equal(
    componentPatternCommand('2', '0', '12.5', '-3'),
    'COMPONENTPATTERN LINEAR 2 0 12.5 -3',
  );
  assert.equal(
    componentPatternCommand(64, -1.5, 2.25, 0.5),
    'COMPONENTPATTERN LINEAR 64 -1.5 2.25 0.5',
  );
});

test('the pattern builder refuses bad counts, non-finite offsets and the zero vector', () => {
  for (const [count, dx, dy, dz] of [
    [1, 10, 0, 0],
    [65, 10, 0, 0],
    [2.5, 10, 0, 0],
    ['', 10, 0, 0],
    ['abc', 10, 0, 0],
    [NaN, 10, 0, 0],
    [3, NaN, 0, 0],
    [3, 0, Infinity, 0],
    [3, 0, 0, 'x'],
    [3, '', 0, 0],
    [3, 0, 0, 0],
  ]) {
    assert.equal(
      componentPatternCommand(count, dx, dy, dz),
      null,
      `${String(count)},${String(dx)},${String(dy)},${String(dz)}`,
    );
  }
});

test('the assembly pattern tray panel is a real componentPattern body', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'assembly.pattern');
  assert.ok(panel, 'the component pattern panel is in the mechanical tray');
  assert.equal(panel.kind, 'componentPattern');
  assert.equal(panel.titleKey, 'assembly.panel.pattern');
  assert.equal(panel.pendingKey, undefined, 'the panel is a real body, not a pending row');
});

test('the Assembly ribbon row opens the tray panel through the shell action', () => {
  const item = items.find(entry => entry.id === 'mechanical.component_pattern');
  assert.ok(item, 'the Linear Component Pattern row exists');
  assert.equal(item.action, SHELL_ACTIONS.componentPattern);
  assert.equal(item.labelKey, 'draw.kind.componentpattern');
  assert.equal(item.icon, 'arrayrect');
  assert.equal(item.command, undefined, 'the panel owns the typed command');
  assert.equal(item.pendingKey, undefined);
  assert.ok(MECHANICAL_HELP_ENTRIES.some(entry => entry.kind === 'action' && entry.action === SHELL_ACTIONS.componentPattern));
});

test('the panel dispatches the typed line and shows the host refusal verbatim', async () => {
  const source = await readModule('domains/mechanical/ComponentPatternPanel.tsx');
  assert.match(source, /import \{ invoke \} from '\.\.\/\.\.\/host\/invoke\.ts';/);
  assert.match(source, /invoke\('cad_command', \{ command \}\)/);
  assert.match(source, /refusalText\(answer, command\)/);
  assert.match(source, /role="alert"/);
  assert.match(source, /componentPatternCommand\(count, dx, dy, dz\)/);
  // One shared command funnel only; no storage and no second IPC channel.
  assert.equal((source.match(/invoke\(/g) ?? []).length, 1);
  assert.match(source, /t\('componentpattern\.invalid'\)/);
  assert.equal(source.includes('localStorage'), false);
  assert.equal(source.includes('sessionStorage'), false);
});

test('the tray body and registry know the componentPattern kind', async () => {
  const body = await readModule('domains/ui/tray-body.tsx');
  const registry = await readModule('domains/ui/registry.ts');
  assert.match(body, /case 'componentPattern': return <ComponentPatternPanel \/>;/);
  assert.match(registry, /'componentPattern'/);
});

test('COMPONENTPATTERN is mechanical-only and the argument grammar mirrors the host', () => {
  assert.deepEqual(commandOwnerDomains('COMPONENTPATTERN'), ['mechanical']);
  assert.ok(COMMAND_CATALOG.some(command => command.id === 'COMPONENTPATTERN'));
  const parse = ARGUMENT_COMMANDS.COMPONENTPATTERN.parse;
  for (const text of [
    'LINEAR 3 10 0 0',
    'linear 2 0 12.5 -3',
    'LINEAR 64 -1.5 2.25 0.5',
  ]) {
    assert.equal(parse(text), true, text);
  }
  for (const text of [
    '',
    'LINEAR',
    'POLAR 3 10 0 0',
    'LINEAR 1 10 0 0',
    'LINEAR 65 10 0 0',
    'LINEAR 3 NaN 0 0',
    'LINEAR 3 10 0',
    'LINEAR 3 0 0 0',
  ]) {
    assert.equal(parse(text), false, text);
  }
});

test('both catalogs carry every component-pattern copy key', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  const keys = [
    'draw.kind.componentpattern',
    'assembly.panel.pattern',
    'componentpattern.hint',
    'componentpattern.invalid',
    'componentpattern.apply',
    'componentpattern.count',
    'componentpattern.dx',
    'componentpattern.dy',
    'componentpattern.dz',
  ];
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.ok(en[key].trim().length > 0, `en ${key} non-empty`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} non-empty`);
  }
  assert.deepEqual(Object.keys(en).sort(), Object.keys(zh).sort());
});

test('the component pattern source files stay inside the code-file ceiling', async () => {
  for (const name of [
    'domains/mechanical/component-pattern.ts',
    'domains/mechanical/ComponentPatternPanel.tsx',
  ]) {
    const source = await readModule(name);
    assert.ok(source.split('\n').length <= 1000, `${name} stays at or below 1000 lines`);
  }
});
