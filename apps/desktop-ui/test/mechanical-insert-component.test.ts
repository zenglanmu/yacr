// The mechanical Assembly "Insert Component" surface contract.
//
// `INSERTCOMPONENT [<name>] <x> <y> [Z <z>] [ROTATE <deg>] [SCALE <factor>]`
// is the already-typed host command; the builder refuses names the line cannot
// carry, non-finite coordinates/options and a non-positive scale, keeps every
// name token before the last two numbers, and omits blank or zero `Z`/`ROTATE`
// inputs and a blank or unit `SCALE` input so the default placement keeps the
// legacy line. The panel lists only the document's named block definitions
// (`cad_status.blocks`), dispatches the typed line on the one `cad_command`
// funnel and shows a host refusal verbatim. No new IPC channel, command id,
// storage key or persistent table is introduced.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  insertComponentBlocks,
  insertComponentCommand,
  insertComponentValidationKey,
} from '../src/domains/mechanical/insert-component.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import {
  MECHANICAL_RIBBON_TABS,
  MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND,
} from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_HELP_ENTRIES, mechanicalHelpEntryFor } from '../src/domains/mechanical/mechanical-help.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { readCatalog, readModule } from './helpers.ts';

const items = MECHANICAL_RIBBON_TABS.flatMap(tab => tab.panels).flatMap(panel => [...panel.items]);
const basicAssembly = MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND.assembly
  .find(tab => tab.id === 'mechanical.basic_assembly_tools');
const basicItems = basicAssembly?.panels.flatMap(panel => [...panel.items]) ?? [];

test('the insert line is the typed INSERTCOMPONENT <name> <x> <y> [Z <z>] [ROTATE <deg>] [SCALE <factor>] form', () => {
  assert.equal(insertComponentCommand('Bracket', 0, 0), 'INSERTCOMPONENT Bracket 0 0');
  assert.equal(
    insertComponentCommand('Weldment Bracket', '12.5', '-3'),
    'INSERTCOMPONENT Weldment Bracket 12.5 -3',
  );
  assert.equal(insertComponentCommand('  Bracket  ', ' 4 ', ' -5.5 '), 'INSERTCOMPONENT Bracket 4 -5.5');
  assert.equal(insertComponentCommand('Part 1', '1', '2'), 'INSERTCOMPONENT Part 1 1 2');
  assert.equal(insertComponentCommand('Part 1 2', '0', '0'), 'INSERTCOMPONENT Part 1 2 0 0');
  assert.equal(insertComponentCommand('Bracket', '+5', '2.5'), 'INSERTCOMPONENT Bracket 5 2.5');
  // Blank or zero optional inputs keep the legacy three-token line.
  for (const [z, rotation] of [
    ['', ''],
    ['0', '0'],
    ['0.0', '-0'],
    ['   ', ' 0 '],
    [0, 0],
  ] as const) {
    assert.equal(
      insertComponentCommand('Bracket', 0, 0, z, rotation),
      'INSERTCOMPONENT Bracket 0 0',
      `${JSON.stringify(z)},${JSON.stringify(rotation)}`,
    );
  }
  // Non-default Z / rotation emit the trailing keyword pairs in Z-then-ROTATE
  // order; negative and decimal values are preserved.
  assert.equal(
    insertComponentCommand('Bracket', '1', '2', '5'),
    'INSERTCOMPONENT Bracket 1 2 Z 5',
  );
  assert.equal(
    insertComponentCommand('Bracket', 0, 0, '', '90'),
    'INSERTCOMPONENT Bracket 0 0 ROTATE 90',
  );
  assert.equal(
    insertComponentCommand('Weldment Bracket', '12.5', '-3', '5', '90'),
    'INSERTCOMPONENT Weldment Bracket 12.5 -3 Z 5 ROTATE 90',
  );
  assert.equal(
    insertComponentCommand('  Bracket  ', ' 1 ', ' 2 ', ' -2.5 ', ' 45.5 '),
    'INSERTCOMPONENT Bracket 1 2 Z -2.5 ROTATE 45.5',
  );
  assert.equal(
    insertComponentCommand('Part 1', '0', '0', '0', '180'),
    'INSERTCOMPONENT Part 1 0 0 ROTATE 180',
  );
  assert.equal(
    insertComponentCommand('Part 1', '0', '0', '7.25', '0'),
    'INSERTCOMPONENT Part 1 0 0 Z 7.25',
  );
  // The optional inputs use the same coordinate admission as X/Y: a numeric
  // spelling that canonicalizes to a plain decimal is emitted canonically.
  assert.equal(
    insertComponentCommand('Bracket', 0, 0, '1e3', ''),
    'INSERTCOMPONENT Bracket 0 0 Z 1000',
  );
  // Blank or unit SCALE inputs are omitted, preserving the old text.
  for (const scale of ['', 1, '1', '1.0', ' 1 '] as const) {
    assert.equal(
      insertComponentCommand('Bracket', '1', '2', '5', '90', scale),
      'INSERTCOMPONENT Bracket 1 2 Z 5 ROTATE 90',
      JSON.stringify(scale),
    );
  }
  // A non-default SCALE is emitted last, in Z-then-ROTATE-then-SCALE order.
  assert.equal(
    insertComponentCommand('Bracket', '1', '2', '', '', '2'),
    'INSERTCOMPONENT Bracket 1 2 SCALE 2',
  );
  assert.equal(
    insertComponentCommand('Bracket', '1', '2', '', '', '0.5'),
    'INSERTCOMPONENT Bracket 1 2 SCALE 0.5',
  );
  assert.equal(
    insertComponentCommand('Bracket', '1', '2', '5', '', '2'),
    'INSERTCOMPONENT Bracket 1 2 Z 5 SCALE 2',
  );
  assert.equal(
    insertComponentCommand('Bracket', '1', '2', '', '90', '2'),
    'INSERTCOMPONENT Bracket 1 2 ROTATE 90 SCALE 2',
  );
  assert.equal(
    insertComponentCommand('Weldment Bracket', '12.5', '-3', '5', '90', '2'),
    'INSERTCOMPONENT Weldment Bracket 12.5 -3 Z 5 ROTATE 90 SCALE 2',
  );
  // SCALE uses the same coordinate canonicalization as X/Y.
  assert.equal(
    insertComponentCommand('Bracket', 0, 0, '', '', '1e3'),
    'INSERTCOMPONENT Bracket 0 0 SCALE 1000',
  );
  // The emitted line passes the shared typed-argument admission: the trailing
  // option pairs and the last two remaining tokens are finite decimals.
  const parse = ARGUMENT_COMMANDS.INSERTCOMPONENT.parse;
  for (const [name, x, y, z, rotation, scale] of [
    ['Bracket', 0, 0],
    ['Weldment Bracket', '12.5', '-3'],
    ['Part 1', '1', '2'],
    ['Bracket', 0, 0, '5'],
    ['Bracket', 0, 0, '', '90'],
    ['Weldment Bracket', '12.5', '-3', '5', '90'],
    ['Bracket', 0, 0, '-2.5', '-45.5'],
    ['Bracket', 0, 0, '', '', '2'],
    ['Bracket', 0, 0, '5', '90', '2'],
    ['Weldment Bracket', '12.5', '-3', '5', '90', '0.5'],
  ] as const) {
    const line = insertComponentCommand(name, x, y, z, rotation, scale);
    assert.ok(line, `${name} builds a line`);
    assert.equal(parse(line.slice('INSERTCOMPONENT '.length)), true, line);
  }
});

test('the insert builder refuses empty/control-character names and non-finite coordinates', () => {
  for (const name of [
    '', '   ', '\t', null, undefined,
    'bad\nname', 'bad\tname', 'bad\u0000name', 'bad\u007fname', 'bad\u0085name',
  ]) {
    assert.equal(insertComponentCommand(name, 0, 0), null, JSON.stringify(name));
  }
  for (const [x, y] of [
    [NaN, 0],
    [0, NaN],
    [Infinity, 0],
    [0, -Infinity],
    ['', 0],
    [0, '   '],
    ['x', 0],
    [0, 'y'],
    ['1e309', 0],
    [1e21, 0],
  ] as const) {
    assert.equal(
      insertComponentCommand('Bracket', x, y),
      null,
      `${String(x)},${String(y)}`,
    );
  }
  for (const [z, rotation] of [
    ['x', ''],
    ['NaN', ''],
    ['1e21', ''],
    [NaN, 0],
    [Infinity, 0],
    ['', 'y'],
    ['', 'NaN'],
    ['', '1e21'],
    [0, -Infinity],
    ['1e309', ''],
    [1e21, ''],
  ] as const) {
    assert.equal(
      insertComponentCommand('Bracket', 0, 0, z, rotation),
      null,
      `${String(z)},${String(rotation)}`,
    );
  }
  for (const scale of [
    'x', 'NaN', '1e21', NaN, Infinity, -Infinity, '1e309', 0, '0', '-0', '-1', -2.5,
  ] as const) {
    assert.equal(
      insertComponentCommand('Bracket', 0, 0, '', '', scale),
      null,
      `scale ${String(scale)}`,
    );
  }
});

test('the validation key names the missing block before the unusable coordinates', () => {
  assert.equal(insertComponentValidationKey(null, '0', '0'), 'assembly.insert.invalid.select');
  assert.equal(insertComponentValidationKey('  ', '0', '0'), 'assembly.insert.invalid.select');
  assert.equal(insertComponentValidationKey('bad\nname', '0', '0'), 'assembly.insert.invalid.select');
  assert.equal(insertComponentValidationKey('Bracket', 'x', '0'), 'assembly.insert.invalid.coords');
  assert.equal(insertComponentValidationKey('Bracket', '0', 'y'), 'assembly.insert.invalid.coords');
  assert.equal(insertComponentValidationKey('Bracket', '0', '0'), null);
  assert.equal(insertComponentValidationKey('Weldment Bracket', '12.5', '-3'), null);
  assert.equal(insertComponentValidationKey('Bracket', '0', '0', 'x', ''), 'assembly.insert.invalid.z');
  assert.equal(insertComponentValidationKey('Bracket', '0', '0', 'NaN', ''), 'assembly.insert.invalid.z');
  assert.equal(insertComponentValidationKey('Bracket', '0', '0', '', 'y'), 'assembly.insert.invalid.rotation');
  assert.equal(insertComponentValidationKey('Bracket', '0', '0', '', 'NaN'), 'assembly.insert.invalid.rotation');
  assert.equal(insertComponentValidationKey('Bracket', '0', '0', '', '', 'x'), 'assembly.insert.invalid.scale');
  assert.equal(insertComponentValidationKey('Bracket', '0', '0', '', '', 'NaN'), 'assembly.insert.invalid.scale');
  assert.equal(insertComponentValidationKey('Bracket', '0', '0', '', '', '0'), 'assembly.insert.invalid.scale');
  assert.equal(insertComponentValidationKey('Bracket', '0', '0', '', '', '-2'), 'assembly.insert.invalid.scale');
  assert.equal(insertComponentValidationKey('Bracket', '0', '0', '', '', '1e21'), 'assembly.insert.invalid.scale');
  // Unusable X/Y still wins over an unusable option; valid options pass.
  assert.equal(insertComponentValidationKey('Bracket', 'x', '0', 'bad', 'bad'), 'assembly.insert.invalid.coords');
  assert.equal(insertComponentValidationKey('Bracket', '0', '0', 'bad', 'bad', 'bad'), 'assembly.insert.invalid.z');
  assert.equal(insertComponentValidationKey('Bracket', '0', '0', '', 'bad', 'bad'), 'assembly.insert.invalid.rotation');
  assert.equal(insertComponentValidationKey('Bracket', '0', '0', '5', '90'), null);
  assert.equal(insertComponentValidationKey('Bracket', '0', '0', '-2.5', '-45.5'), null);
  assert.equal(insertComponentValidationKey('Bracket', '0', '0', '0', '0'), null);
  assert.equal(insertComponentValidationKey('Bracket', '0', '0', '5', '90', '2'), null);
  assert.equal(insertComponentValidationKey('Bracket', '0', '0', '', '', '0.5'), null);
  assert.equal(insertComponentValidationKey('Bracket', '0', '0', '', '', '1'), null);
});

test('the block list keeps only named definitions, deduplicates and sorts them', () => {
  const rows = insertComponentBlocks([
    { name: null, memberCount: 1, basePoint: null },
    { name: '', memberCount: 2, basePoint: null },
    { name: '   ', memberCount: 2, basePoint: null },
    { name: 'bad\nname', memberCount: 2, basePoint: null },
    { name: 'Widget', memberCount: 3, basePoint: [1, 2, 3] },
    { name: '  Widget  ', memberCount: 9, basePoint: null },
    { name: 'alpha', memberCount: 4, basePoint: null },
    { name: 'Zeta', memberCount: 5, basePoint: [0, 0, 0] },
  ]);
  assert.deepEqual(rows, [
    { name: 'alpha', memberCount: 4, basePoint: null },
    { name: 'Widget', memberCount: 3, basePoint: [1, 2, 3] },
    { name: 'Zeta', memberCount: 5, basePoint: [0, 0, 0] },
  ]);
  assert.deepEqual(insertComponentBlocks([]), []);
});

test('the insert tray panel is a real assemblyInsert body kept in append order', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'assembly.insert');
  assert.ok(panel, 'the insert panel is in the mechanical tray');
  assert.equal(panel.kind, 'assemblyInsert');
  assert.equal(panel.titleKey, 'assembly.panel.insert');
  assert.equal(panel.pendingKey, undefined, 'the panel is a real body, not a pending row');
  assert.equal(MECHANICAL_TRAY[MECHANICAL_TRAY.length - 6]?.id, 'assembly.insert',
    'the round-98 insert row stays put behind the later weldment, sketch-fillet, sketch-chamfer, mirror-component and extruded-cut rows');
});

test('both insert_component ribbon rows open the panel through the shell action', () => {
  assert.equal(SHELL_ACTIONS.insertComponent, 'insertComponent');
  for (const item of [
    items.find(entry => entry.id === 'mechanical.insert_component'),
    basicItems.find(entry => entry.id === 'mechanical.basic.insert_component'),
  ]) {
    assert.ok(item, 'the insert_component row exists');
    assert.equal(item.action, SHELL_ACTIONS.insertComponent);
    assert.equal(item.command, undefined, 'the panel owns the typed command');
    assert.equal(item.labelKey, 'assembly.item.insert_component');
    assert.equal(item.icon, 'copy');
    assert.equal(item.large, true);
    assert.equal(item.pendingKey, undefined);
  }
  const help = mechanicalHelpEntryFor('action', SHELL_ACTIONS.insertComponent);
  assert.ok(help && help.kind === 'action');
  assert.equal(help.id, 'mechanical.insert_component');
  assert.equal(help.labelKey, 'assembly.item.insert_component');
  assert.ok(
    MECHANICAL_HELP_ENTRIES.some(
      entry => entry.kind === 'action' && entry.action === SHELL_ACTIONS.insertComponent,
    ),
  );
});

test('the action table, tray body and registry register the assemblyInsert kind', async () => {
  const actions = await readModule('chrome/panel-actions.ts');
  assert.match(actions, /insertComponent: \(\) => focusTrayPanel\('assembly\.insert'\)/);
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.match(body, /import \{ InsertComponentPanel \} from '\.\.\/mechanical\/InsertComponentPanel\.tsx';/);
  assert.match(body, /case 'assemblyInsert': return <InsertComponentPanel \/>;/);
  const slots = await readModule('domains/ui/slots.ts');
  assert.match(slots, /\| 'assemblyInsert'/);
  const registry = await readModule('domains/ui/registry.ts');
  assert.match(registry, /'componentPattern', 'mirrorComponent', 'assemblyInsert', 'weldmentPanel', 'configurations'/);
});

test('the panel reads the named blocks, dispatches the typed line and shows refusals verbatim', async () => {
  const source = await readModule('domains/mechanical/InsertComponentPanel.tsx');
  assert.match(source, /import \{ blocksOf \} from '\.\.\/\.\.\/cad\/cad-status-shape\.ts';/);
  assert.match(source, /const choices = insertComponentBlocks\(blocksOf\(shell\.status\)\);/);
  assert.match(source, /const hasDocument = \(shell\.status\?\.documentLabel \?\? null\) !== null;/);
  assert.match(source, /t\('assembly\.insert\.no_document'\)/);
  assert.match(source, /t\('assembly\.insert\.no_blocks'\)/);
  assert.match(source, /aria-pressed=\{selected === choice\.name\}/);
  assert.match(source, /disabled=\{!listReady\}/);
  assert.match(source, /disabled=\{!ready\}/);
  assert.match(source, /insertComponentValidationKey\(selected, x, y, z, rotation, scale\)/);
  assert.match(source, /insertComponentCommand\(selected, x, y, z, rotation, scale\)/);
  assert.match(source, /const \[z, setZ\] = useState\('0'\);/);
  assert.match(source, /const \[rotation, setRotation\] = useState\('0'\);/);
  assert.match(source, /const \[scale, setScale\] = useState\('1'\);/);
  assert.match(source, /t\('assembly\.insert\.z'\)/);
  assert.match(source, /t\('assembly\.insert\.rotation'\)/);
  assert.match(source, /t\('assembly\.insert\.scale'\)/);
  assert.match(source, /value=\{z\}/);
  assert.match(source, /value=\{rotation\}/);
  assert.match(source, /value=\{scale\}/);
  assert.match(source, /onChange=\{event => setZ\(event\.currentTarget\.value\)\}/);
  assert.match(source, /onChange=\{event => setRotation\(event\.currentTarget\.value\)\}/);
  assert.match(source, /onChange=\{event => setScale\(event\.currentTarget\.value\)\}/);
  assert.equal((source.match(/<input/g) ?? []).length, 5, 'X, Y, Z, rotation and scale inputs');
  assert.match(source, /invoke\('cad_command', \{ command \}\)/);
  assert.equal((source.match(/invoke\(/g) ?? []).length, 1, 'one cad_command IPC');
  assert.match(source, /\.accepted !== true/);
  assert.match(source, /throw new Error\(refusalText\(answer, command\)\)/);
  assert.match(source, /role="alert"/);
  assert.match(source, /t\('assembly\.insert\.invalid\.select'\)/, 'unselected block is refused locally');
  assert.match(source, /t\(problem \?\? 'assembly\.insert\.invalid\.coords'\)/, 'bad coordinates are refused locally');
  assert.equal(/localStorage|sessionStorage|indexedDB|fetch\(|WebSocket|@tauri-apps/.test(source), false);
  assert.doesNotMatch(source, /<style/);
  assert.match(source, /import '\.\/mechanical-insert-component\.css';/);

  const helper = await readModule('domains/mechanical/insert-component.ts');
  assert.equal(/invoke\(|localStorage|sessionStorage|indexedDB|fetch\(|WebSocket|@tauri-apps/.test(helper), false);
});

test('the new stylesheet stays scoped to the mechanical domain', async () => {
  const css = await readModule('domains/mechanical/mechanical-insert-component.css');
  const rules = css.replace(/\/\*[\s\S]*?\*\//g, '').trim();
  const selectors = rules.split('}').map(block => block.split('{')[0].trim()).filter(text => text !== '');
  assert.ok(selectors.length > 0, 'the stylesheet has real rules');
  for (const selector of selectors) {
    assert.ok(
      selector.startsWith(':root[data-domain="mechanical"] '),
      `stylesheet rule is mechanically scoped: ${selector}`,
    );
  }
  assert.match(css, /\.mechanical-insert-component__row\[aria-pressed="true"\]/);
});

test('INSERTCOMPONENT remains a real mechanical command with typed argument admission', () => {
  assert.ok(COMMAND_CATALOG.some(command => command.id === 'INSERTCOMPONENT'));
  assert.deepEqual([...commandOwnerDomains('INSERTCOMPONENT')], ['mechanical']);
  assert.equal(commandAllowedInDomain('INSERTCOMPONENT', 'mechanical'), true);
  assert.equal(commandAllowedInDomain('INSERTCOMPONENT', 'bim'), false);
  assert.equal(commandAllowedInDomain('INSERTCOMPONENT', 'concept'), false);
  assert.equal(commandAllowedInDomain('INSERTCOMPONENT', 'cad2d'), false);
  const parse = ARGUMENT_COMMANDS.INSERTCOMPONENT.parse;
  for (const text of [
    'Bracket 0 0',
    'Weldment Bracket 12.5 -3',
    'Part 1 1 2',
    '0 0',
    'Bracket 0 0 Z 5',
    'Bracket 0 0 ROTATE -45.5',
    'Bracket 0 0 Z 5 ROTATE 90',
    'Bracket 0 0 ROTATE 90 Z 5',
    '10 20 Z 5 ROTATE 90',
    'Z 1 2',
    'Bracket 0 0 SCALE 2',
    'Bracket 0 0 SCALE 0.5',
    'Bracket 0 0 Z 5 ROTATE 90 SCALE 2',
    'Bracket 0 0 SCALE 2 ROTATE 90 Z 5',
    '10 20 SCALE 2',
    'SCALE 1 2',
  ]) {
    assert.equal(parse(text), true, text);
  }
  for (const text of [
    '', 'Bracket', 'Bracket x 0', 'Bracket 0 y', 'Bracket NaN 0',
    'Bracket 0 0 Z', 'Bracket 0 0 ROTATE', 'Bracket 0 0 Z 5 Z 6',
    'Bracket 0 0 ROTATE 90 ROTATE 0', 'Bracket 0 0 Z x', 'Bracket 0 0 Z NaN',
    'Bracket 0 0 ROTATE inf', 'Bracket 0 0 FOO 5', 'Bracket 0 0 SCALE',
    'Bracket 0 0 SCALE 2 SCALE 3', 'Bracket 0 0 Z 5 SCALE 2 Z 6',
    'Bracket 0 0 SCALE x', 'Bracket 0 0 SCALE NaN', 'Bracket 0 0 SCALE inf',
    'Z 5',
  ]) {
    assert.equal(parse(text), false, text);
  }
});

test('the insert copy keys exist in both catalogs and the key sets stay equal', async () => {
  const zh = await readCatalog('zh-CN') as Record<string, string>;
  const en = await readCatalog('en') as Record<string, string>;
  const keys = [
    'assembly.panel.insert',
    'assembly.insert.hint',
    'assembly.insert.no_document',
    'assembly.insert.no_blocks',
    'assembly.insert.blocks',
    'assembly.insert.members',
    'assembly.insert.base_point',
    'assembly.insert.x',
    'assembly.insert.y',
    'assembly.insert.z',
    'assembly.insert.rotation',
    'assembly.insert.scale',
    'assembly.insert.apply',
    'assembly.insert.invalid.select',
    'assembly.insert.invalid.coords',
    'assembly.insert.invalid.z',
    'assembly.insert.invalid.rotation',
    'assembly.insert.invalid.scale',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is non-empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is non-empty`);
  }
  assert.equal(zh['assembly.panel.insert'], '插入零部件');
  assert.equal(en['assembly.panel.insert'], 'Insert Component');
  assert.equal(zh['assembly.insert.members'].includes('{count}'), true);
  assert.equal(en['assembly.insert.members'].includes('{count}'), true);
  for (const placeholder of ['{x}', '{y}', '{z}']) {
    assert.equal(zh['assembly.insert.base_point'].includes(placeholder), true, `zh ${placeholder}`);
    assert.equal(en['assembly.insert.base_point'].includes(placeholder), true, `en ${placeholder}`);
  }
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
});

test('the new insert files stay inside the 1000-line code ceiling', async () => {
  for (const name of [
    'domains/mechanical/insert-component.ts',
    'domains/mechanical/InsertComponentPanel.tsx',
    'domains/mechanical/mechanical-insert-component.css',
  ]) {
    const source = await readModule(name);
    assert.ok(source.split('\n').length <= 1000, `${name} stays at or below 1000 lines`);
  }
});
