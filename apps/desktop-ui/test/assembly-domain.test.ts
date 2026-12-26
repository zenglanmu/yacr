// Assembly-surface contracts inside the mechanical domain: the insert-component
// / mate / move tab plus the mate list panel.
//
// Mechanical design is one application domain; the assembly surface adds no
// separate profile. INSERTCOMPONENT / MATE / DELMATE are ordinary catalog
// commands and the mate rows come from the shared `cad_mechanical_tree`
// projection. The tray kind must be accepted by the registry's runtime
// whitelist, otherwise the whole chrome fails to boot (this test is the guard).
import test from 'node:test';
import assert from 'node:assert/strict';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { ASSEMBLY_ARGUMENT_COMMANDS } from '../src/commands/argument-assembly-grammar.ts';
import { DOMAIN_PROFILES } from '../src/domains/domains.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import {
  registerPluginUi,
  resetDomainUi,
  uiLayoutFor,
} from '../src/domains/ui/registry.ts';

const ASSEMBLY_TAB = MECHANICAL_RIBBON_TABS.find(tab => tab.id === 'mechanical.assembly');

function items() {
  return ASSEMBLY_TAB?.panels.flatMap(panel => [...panel.items]) ?? [];
}

test('the assembly tab exposes insert-component, mates and move', () => {
  assert.ok(ASSEMBLY_TAB, 'mechanical keeps an assembly tab');
  assert.deepEqual(
    items().filter(item => typeof item.command === 'string').map(item => item.command),
    ['INSERT', 'BLOCK', 'MATE COINCIDENT', 'MATE PARALLEL', 'INTERFERENCECHECK', 'MOVE', 'ROTATE', 'EXPLODEASSEMBLY'],
  );
  const insert = items().find(item => item.id === 'mechanical.insert_component');
  assert.ok(insert, 'the Insert Component row exists');
  assert.equal(insert.action, SHELL_ACTIONS.insertComponent);
  assert.equal(insert.command, undefined, 'Insert Component opens its panel, not a value-less INSERTCOMPONENT');
  assert.equal(insert.labelKey, 'assembly.item.insert_component');
  assert.equal(insert.icon, 'copy');
  assert.equal(insert.large, true);
  assert.equal(insert.pendingKey, undefined);
  assert.deepEqual(
    items().filter(item => typeof item.pendingKey === 'string').map(item => item.id),
    ['mechanical.new_part'],
  );
  const moreMates = items().find(item => item.id === 'mechanical.more_mates');
  assert.equal(moreMates?.action, SHELL_ACTIONS.assemblyMates);
  assert.equal(moreMates?.command, undefined, 'More mates opens the tray panel, not a value-less MATE');
  assert.equal(moreMates?.pendingKey, undefined);
  assert.deepEqual(
    ASSEMBLY_TAB?.panels.map(panel => panel.id),
    ['mechanical.assembly.components', 'mechanical.assembly.mates', 'mechanical.assembly.move'],
  );
});

test('the mate grammar admits the value-less kinds and rejects bad distances and angles', () => {
  const parse = ASSEMBLY_ARGUMENT_COMMANDS.MATE.parse;
  for (const text of [
    'COINCIDENT', 'coincidence', 'PARALLEL', 'PERPENDICULAR', 'perpendicular', 'LOCK', 'lock',
    'LOCKROTATION', 'lockrotation',
    'CONCENTRIC', 'concentric',
    'TANGENT', 'tangent',
    'SYMMETRIC', 'symmetric',
    'DISTANCE 10', 'distance 0', 'DISTANCE 2.5',
    'ANGLE 0', 'angle 45', 'ANGLE 180', 'ANGLE 22.5',
  ]) {
    assert.equal(parse(text), true, text);
  }
  for (const text of [
    '', 'DISTANCE', 'DISTANCE -1', 'DISTANCE 1 2',
    'ANGLE', 'ANGLE -1', 'ANGLE 181', 'PARALLEL 3', 'PERPENDICULAR 90', 'LOCK 1',
    'LOCKROTATION 30',
    'CONCENTRIC 30',
    'TANGENT 30',
    'SYMMETRIC 30',
    'DISTANCE x', 'ANGLE x',
  ]) {
    assert.equal(parse(text), false, text);
  }
});

test('the explode grammar admits three finite numbers and leaves the zero vector to the host', () => {
  const parse = ASSEMBLY_ARGUMENT_COMMANDS.EXPLODEASSEMBLY.parse;
  for (const text of ['1 2 3', '  -1.5 2.25 -0.5  ', '0 0 0', '10 0 0', '0.5 0.25 1']) {
    assert.equal(parse(text), true, text);
  }
  for (const text of ['', '1', '1 2', '1 2 3 4', '1 x 3', 'x 2 3', '1 2 NaN', '1 inf 3', '1 2 1e3']) {
    assert.equal(parse(text), false, text);
  }
});

test('the mechanical tray carries the design tree, the mate list and the PropertyManager', () => {
  assert.deepEqual(
    MECHANICAL_TRAY.filter(panel => ['mechanicalTree', 'mechanicalProperty', 'assemblyMates'].includes(panel.kind))
      .map(panel => [panel.id, panel.kind]),
    [
      ['mechanical.tree', 'mechanicalTree'],
      ['mechanical.properties', 'mechanicalProperty'],
      ['mechanical.mates', 'assemblyMates'],
    ],
  );
  assert.equal(DOMAIN_PROFILES.mechanical.surface, 'domain-ribbon');
  assert.equal('commandLine' in DOMAIN_PROFILES.mechanical, false, 'the command line is application-global');
});

test('the catalog carries INSERTCOMPONENT, MATE, DELMATE and MATEFLIP', () => {
  const ids = new Set(COMMAND_CATALOG.map(command => command.id));
  for (const id of ['INSERTCOMPONENT', 'MATE', 'DELMATE', 'MATEFLIP']) assert.ok(ids.has(id), id);
  assert.equal(COMMAND_CATALOG.find(command => command.id === 'DELMATE')?.labelKey, 'draw.kind.delmate');
  assert.equal(COMMAND_CATALOG.find(command => command.id === 'MATEFLIP')?.labelKey, 'draw.kind.mateflip');
});

test('the registry accepts the assemblyMates tray kind and still rejects unknown kinds', () => {
  resetDomainUi();
  try {
    registerPluginUi({
      id: 'test.assembly-mates',
      domain: 'mechanical',
      tray: [{ id: 'test.mates', titleKey: 'assembly.panel.mates', kind: 'assemblyMates' }],
    });
    assert.deepEqual(
      uiLayoutFor('mechanical').tray?.map(panel => panel.kind),
      ['assemblyMates'],
    );
    assert.throws(
      () => registerPluginUi({
        id: 'test.unknown-kind',
        domain: 'mechanical',
        tray: [{ id: 'test.bad', titleKey: 'assembly.panel.mates', kind: 'not-a-kind' }],
      }),
      /domain\.ui: patch test\.unknown-kind/,
    );
  } finally {
    resetDomainUi();
  }
});
