// The mechanical simple vertical Hole surface contract.
//
// `HOLE <x> <y> <diameter> <depth|THROUGH>` is the already-typed host command.
// The builder only refuses inputs the grammar cannot carry (non-finite centre,
// non-positive diameter/depth); the tray row and ribbon entry are chrome-local
// and open the panel, which owns the typed values and sends the line through
// the one `cad_command` funnel. This is the simple vertical hole slice, not a
// Hole Wizard.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { holeCommand } from '../src/domains/mechanical/hole.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';

const items = MECHANICAL_RIBBON_TABS.flatMap(tab => tab.panels).flatMap(panel => [...panel.items]);

function physicalLines(text: string): number {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('the hole line is the exact four-value typed form with depth or THROUGH', () => {
  assert.equal(holeCommand(0, 0, 10, 5, false), 'HOLE 0 0 10 5');
  assert.equal(holeCommand('1.5', '-2', '3.5', '0.25', false), 'HOLE 1.5 -2 3.5 0.25');
  assert.equal(holeCommand(0, 0, 10, '', true), 'HOLE 0 0 10 THROUGH');
  assert.equal(holeCommand('0', '0', '4', 'ignored', true), 'HOLE 0 0 4 THROUGH');
});

test('the hole builder refuses non-finite input and non-positive sizes', () => {
  for (const [x, y, diameter, depth, through] of [
    [NaN, 0, 10, 5, false],
    [0, Infinity, 10, 5, false],
    ['x', 0, 10, 5, false],
    [0, '', 10, 5, false],
    [0, 0, 0, 5, false],
    [0, 0, -1, 5, false],
    [0, 0, 'x', 5, false],
    [0, 0, NaN, 5, false],
    [0, 0, 10, 0, false],
    [0, 0, 10, -2, false],
    [0, 0, 10, '', false],
    [0, 0, 10, 'x', false],
    [0, 0, 10, NaN, false],
  ]) {
    assert.equal(
      holeCommand(x, y, diameter, depth, through),
      null,
      `${String(x)},${String(y)} d=${String(diameter)} z=${String(depth)} through=${String(through)}`,
    );
  }
});

test('the command line admits HOLE with four tokens and the THROUGH word', () => {
  const parse = ARGUMENT_COMMANDS.HOLE.parse;
  for (const admitted of [
    '1 2 10 5',
    '-1.5 2.25 0.5 THROUGH',
    '0 0 4 through',
    '0.5 0.5 2 0.25',
  ]) {
    assert.equal(parse(admitted), true, admitted);
  }
  for (const refused of [
    '',
    '1 2 10',
    '1 2 10 5 6',
    'x 2 10 5',
    '1 y 10 5',
    '1 2 0 5',
    '1 2 -2 5',
    '1 2 10 0',
    '1 2 10 -3',
    '1 2 10 UP',
  ]) {
    assert.equal(parse(refused), false, refused);
  }
});

test('the hole tray panel is a real hole body', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'feature.hole');
  assert.ok(panel, 'the hole panel is in the mechanical tray');
  assert.equal(panel.kind, 'hole');
  assert.equal(panel.titleKey, 'mechanical.panel.hole');
  assert.equal(panel.pendingKey, undefined, 'the panel is a real body, not a pending row');
});

test('the hole ribbon row opens the tray panel through the shell action', () => {
  const item = items.find(entry => entry.id === 'mechanical.hole');
  assert.ok(item, 'the Hole row exists');
  assert.equal(item.action, SHELL_ACTIONS.hole);
  assert.equal(item.labelKey, 'draw.kind.hole');
  assert.equal(item.icon, 'circle');
  assert.equal(item.hintKey, 'draw.kind.hole.hint');
  assert.equal(item.command, undefined, 'the panel owns the typed command');
  assert.equal(item.pendingKey, undefined);
});

test('the tray, action table and body dispatcher register the hole panel', async () => {
  const actions = await readModule('chrome/panel-actions.ts');
  assert.match(actions, /hole: \(\) => focusTrayPanel\('feature\.hole'\)/);
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.match(body, /case 'hole': return <HolePanel \/>;/);
  const registry = await readModule('domains/ui/registry.ts');
  assert.match(registry, /'sketchSlot', 'hole', 'transform3d'/);
});

test('the panel builds the typed line through holeCommand and shows host refusals verbatim', async () => {
  const source = await readModule('domains/mechanical/HolePanel.tsx');
  assert.match(source, /const command = holeCommand\(x, y, diameter, depth, through\);/);
  assert.equal((source.match(/invoke\(/g) ?? []).length, 1, 'one cad_command IPC');
  assert.match(source, /invoke\('cad_command', \{ command \}\)/);
  assert.match(source, /\.accepted !== true/);
  assert.match(source, /throw new Error\(refusalText\(answer, command\)\)/);
  assert.match(source, /role="alert"/);
  assert.match(source, /t\('hole\.invalid'\)/, 'unusable input is refused locally');
  assert.match(source, /disabled=\{blank \|\| busy\}/, 'the submit is gated on local validity');
  assert.doesNotMatch(source, /localStorage|sessionStorage/);
  assert.doesNotMatch(source, /<style/);
  assert.doesNotMatch(source, /\.css['"]/, 'no new CSS scoping is introduced');
  assert.match(source, /className="drawing-fields"/, 'the panel reuses the shared drawing fields');
});

test('HOLE belongs to the mechanical application domain', () => {
  assert.deepEqual([...commandOwnerDomains('HOLE')], ['mechanical']);
  assert.equal(commandAllowedInDomain('HOLE', 'mechanical'), true);
  assert.equal(commandAllowedInDomain('HOLE', 'bim'), false);
  assert.equal(commandAllowedInDomain('HOLE', 'concept'), false);
  assert.equal(commandAllowedInDomain('HOLE', 'cad2d'), false);
});

test('the HOLE keys exist in both i18n catalogs and the key sets stay equal', async () => {
  const zh = await readCatalog('zh-CN') as Record<string, string>;
  const en = await readCatalog('en') as Record<string, string>;
  const keys = [
    'draw.kind.hole',
    'draw.kind.hole.hint',
    'mechanical.panel.hole',
    'hole.hint',
    'hole.x',
    'hole.y',
    'hole.diameter',
    'hole.depth',
    'hole.through',
    'hole.invalid',
    'hole.apply',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is non-empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is non-empty`);
  }
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
});

test('the new hole files stay under the 1000-line code ceiling', async () => {
  for (const [label, text] of [
    ['hole.ts', await readModule('domains/mechanical/hole.ts')],
    ['HolePanel.tsx', await readModule('domains/mechanical/HolePanel.tsx')],
    ['app_hole.rs', await readFile(new URL('../../../crates/cad-app/src/app_hole.rs', import.meta.url), 'utf8')],
    ['hole.rs', await readFile(new URL('../../../crates/cad-app/src/tests/drawing/hole.rs', import.meta.url), 'utf8')],
  ] as const) {
    assert.ok(physicalLines(text) <= 1000, `${label} is ${physicalLines(text)} lines`);
  }
});
