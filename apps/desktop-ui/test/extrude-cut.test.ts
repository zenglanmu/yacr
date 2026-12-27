// The mechanical Extruded Cut surface contract.
//
// `EXTRUDECUT` is the selection-based host command: bare cuts through all along
// the profile plane normal, `EXTRUDECUT <depth>` cuts blind from the profile
// plane toward the target body, and `EXTRUDECUT SYMMETRIC <total>` cuts a total
// width centred about the profile plane. The tray panel offers all three modes,
// validates the depth against the host grammar before IPC and dispatches the
// built line on the shared `cad_command` funnel; the ribbon and menu rows open
// the panel instead of firing the command.
import test from 'node:test';
import assert from 'node:assert/strict';
import { extrudeCutCommand } from '../src/domains/mechanical/extrude-cut.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { readCatalog, readModule } from './helpers.ts';

const items = MECHANICAL_RIBBON_TABS.flatMap(tab => tab.panels).flatMap(panel => [...panel.items]);
const menuItems = MECHANICAL_MENU.flatMap(tab => tab.panels).flatMap(panel => [...panel.items]);

test('the extruded cut line is bare through-all or a blind depth', () => {
  assert.equal(extrudeCutCommand(), 'EXTRUDECUT');
  assert.equal(extrudeCutCommand('through'), 'EXTRUDECUT');
  assert.equal(extrudeCutCommand('through', 'ignored'), 'EXTRUDECUT');
  assert.equal(extrudeCutCommand('blind', '5'), 'EXTRUDECUT 5');
  assert.equal(extrudeCutCommand('blind', ' 2.5 '), 'EXTRUDECUT 2.5');
  assert.equal(extrudeCutCommand('blind', '+0.5'), 'EXTRUDECUT +0.5');
  assert.equal(extrudeCutCommand('blind', '1000000'), 'EXTRUDECUT 1000000');
  assert.equal(extrudeCutCommand('symmetric', '10'), 'EXTRUDECUT SYMMETRIC 10');
  assert.equal(extrudeCutCommand('symmetric', ' 2.5 '), 'EXTRUDECUT SYMMETRIC 2.5');
  assert.equal(extrudeCutCommand('symmetric', '+0.5'), 'EXTRUDECUT SYMMETRIC +0.5');
  assert.equal(extrudeCutCommand('symmetric', '1000000'), 'EXTRUDECUT SYMMETRIC 1000000');
});

test('the blind depth builder refuses what the host grammar refuses', () => {
  for (const depth of [
    '', '   ', '0', '-1', 'NaN', 'inf', '-inf', 'abc', '5 6', '5,6',
    '1e3', '.5', '5.', '1000000.1', '1000001',
  ]) {
    assert.equal(
      extrudeCutCommand('blind', depth),
      null,
      `blind depth ${JSON.stringify(depth)} is refused`,
    );
    assert.equal(
      extrudeCutCommand('symmetric', depth),
      null,
      `symmetric total width ${JSON.stringify(depth)} is refused`,
    );
  }
});

test('the extruded cut ribbon and menu rows open the tray panel through the shell action', () => {
  assert.equal(SHELL_ACTIONS.extrudeCut, 'extrudeCut');
  const item = items.find(entry => entry.id === 'mechanical.extrude_cut');
  assert.ok(item, 'the Extruded Cut ribbon row exists');
  assert.equal(item.action, SHELL_ACTIONS.extrudeCut);
  assert.equal(item.labelKey, 'mechanical.item.extrude_cut');
  assert.equal(item.icon, 'trim');
  assert.equal(item.hintKey, 'draw.kind.extrudecut.hint');
  assert.equal(item.large, true);
  assert.equal(item.command, undefined, 'the panel owns the command dispatch');
  const menu = menuItems.find(entry => entry.id === 'mechanical.menu.extrudecut');
  assert.ok(menu, 'the Insert > Extruded Cut menu row exists');
  assert.equal(menu.action, SHELL_ACTIONS.extrudeCut);
  assert.equal(menu.labelKey, 'draw.kind.extrudecut');
  assert.equal(menu.icon, 'trim');
  assert.equal(menu.command, undefined, 'the menu row also opens the panel');
});

test('the extruded cut tray panel is a real extrudeCut body appended last', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'feature.extrudeCut');
  assert.ok(panel, 'the extruded cut panel is in the mechanical tray');
  assert.equal(panel.kind, 'extrudeCut');
  assert.equal(panel.titleKey, 'extrudecut.panel.title');
  assert.equal(panel.pendingKey, undefined, 'the panel is a real body, not a pending row');
  assert.equal(MECHANICAL_TRAY[MECHANICAL_TRAY.length - 1]?.id, 'feature.extrudeCut');
  assert.equal(MECHANICAL_TRAY[MECHANICAL_TRAY.length - 2]?.id, 'assembly.mirrorComponent');
});

test('the action table, tray body, slots and registry know the extrudeCut kind', async () => {
  const actions = await readModule('chrome/panel-actions.ts');
  assert.match(actions, /extrudeCut: \(\) => focusTrayPanel\('feature\.extrudeCut'\)/);
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.match(body, /import \{ ExtrudeCutPanel \} from '\.\.\/mechanical\/ExtrudeCutPanel\.tsx';/);
  assert.match(body, /case 'extrudeCut': return <ExtrudeCutPanel \/>;/);
  const slots = await readModule('domains/ui/slots.ts');
  assert.match(slots, /\| 'extrudeCut'/);
  const registry = await readModule('domains/ui/registry.ts');
  assert.match(registry, /'hole', 'extrudeCut', 'transform3d'/);
});

test('the panel builds the mode line, validates blind depth and shows host refusals verbatim', async () => {
  const source = await readModule('domains/mechanical/ExtrudeCutPanel.tsx');
  assert.match(source, /import \{ invoke \} from '\.\.\/\.\.\/host\/invoke\.ts';/);
  assert.match(source, /invoke\('cad_command', \{ command \}\)/);
  assert.match(source, /refusalText\(answer, command\)/);
  assert.match(source, /role="alert"/);
  assert.match(source, /extrudeCutCommand\(mode, depth\)/);
  assert.match(source, /useState<ExtrudeCutMode>\('through'\)/);
  assert.match(source, /const invalid = command === null;/);
  assert.match(source, /t\('extrudecut\.hint'\)/);
  assert.match(source, /t\('extrudecut\.apply'\)/);
  assert.match(source, /t\('extrudecut\.no_document'\)/);
  assert.match(source, /t\('extrudecut\.mode'\)/);
  assert.match(source, /t\('extrudecut\.depth'\)/);
  assert.match(source, /t\('extrudecut\.invalid'\)/);
  assert.ok(source.includes('extrudecut.mode.${value}'), 'both mode labels come from the catalog');
  assert.match(source, /const hasDocument = \(shell\.status\?\.documentLabel \?\? null\) !== null;/);
  assert.match(source, /if \(!hasDocument\) \{\s*setError\(t\('extrudecut\.no_document'\)\);\s*return;\s*\}/);
  assert.match(source, /if \(command === null\) \{\s*setError\(t\('extrudecut\.invalid'\)\);\s*return;\s*\}/);
  assert.match(source, /disabled=\{locked \|\| invalid\}/);
  assert.match(source, /<fieldset className="drawing-fields__field" disabled=\{!hasDocument \|\| busy\}>/);
  assert.match(source, /<legend>\{t\('extrudecut\.mode'\)\}<\/legend>/);
  assert.match(source, /type="radio"/);
  assert.match(source, /type="number"/);
  assert.match(source, /\{mode !== 'through' \? \(/);
  assert.ok(source.includes("'through', 'blind', 'symmetric'"), 'all three modes are offered');
  assert.match(source, /\{hasDocument && invalid \? \(/);
  assert.equal((source.match(/invoke\(/g) ?? []).length, 1, 'one command funnel only');
  assert.equal(source.includes('localStorage'), false);
  assert.equal(source.includes('sessionStorage'), false);
});

test('both catalogs carry every extruded-cut copy key and the existing label', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  const keys = [
    'draw.kind.extrudecut',
    'mechanical.item.extrude_cut',
    'extrudecut.panel.title',
    'extrudecut.hint',
    'extrudecut.mode',
    'extrudecut.mode.through',
    'extrudecut.mode.blind',
    'extrudecut.mode.symmetric',
    'extrudecut.depth',
    'extrudecut.apply',
    'extrudecut.invalid',
    'extrudecut.no_document',
  ];
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.ok(en[key].trim().length > 0, `en ${key} non-empty`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} non-empty`);
  }
  assert.equal(en['draw.kind.extrudecut'], 'Extruded Cut');
  assert.equal(zh['draw.kind.extrudecut'], '拉伸切除');
  assert.match(en['draw.kind.extrudecut.hint'], /EXTRUDECUT <depth>/);
  assert.match(zh['draw.kind.extrudecut.hint'], /EXTRUDECUT <深度>/);
  assert.match(en['extrudecut.hint'], /symmetric/i);
  assert.match(zh['extrudecut.hint'], /两侧对称/);
  assert.equal(en['extrudecut.mode.symmetric'], 'Symmetric (mid-plane)');
  assert.equal(zh['extrudecut.mode.symmetric'], '两侧对称');
  assert.deepEqual(Object.keys(en).sort(), Object.keys(zh).sort());
});

test('the extruded cut source files stay inside the code-file ceiling', async () => {
  for (const name of [
    'domains/mechanical/extrude-cut.ts',
    'domains/mechanical/ExtrudeCutPanel.tsx',
  ]) {
    const source = await readModule(name);
    assert.ok(source.split('\n').length <= 1000, `${name} stays at or below 1000 lines`);
  }
});
