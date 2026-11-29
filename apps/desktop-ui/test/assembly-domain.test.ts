// Assembly-domain contracts: the narrowed SolidWorks shell (insert component /
// coincident mate / move) plus the mate list panel.
//
// The profile adds no commands; INSERTCOMPONENT / MATE / DELMATE are ordinary
// catalog commands and the mate rows come from the shared `cad_mechanical_tree`
// projection. The tray kind must be accepted by the registry's runtime
// whitelist, otherwise the whole chrome fails to boot (this test is the guard).
import test from 'node:test';
import assert from 'node:assert/strict';
import { ASSEMBLY_RIBBON_TABS } from '../src/domains/assembly/ribbon.ts';
import { ASSEMBLY_TRAY } from '../src/domains/assembly/tray.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { ASSEMBLY_ARGUMENT_COMMANDS } from '../src/commands/argument-assembly-grammar.ts';
import { DOMAIN_PROFILES } from '../src/domains/domains.ts';
import {
  registerPluginUi,
  resetDomainUi,
  uiLayoutFor,
} from '../src/domains/ui/registry.ts';

function items() {
  return ASSEMBLY_RIBBON_TABS.flatMap(tab => tab.panels).flatMap(panel => [...panel.items]);
}

test('the assembly ribbon exposes exactly insert-component, mate and move', () => {
  assert.deepEqual(
    items().map(item => item.command ?? null),
    ['INSERTCOMPONENT', 'MATE COINCIDENT', 'MATE PARALLEL', null, 'MOVE'],
  );
  for (const item of items()) {
    if (item.id === 'assembly.more_mates') {
      assert.equal(item.pendingKey, 'assembly.pending.more_mates');
    } else {
      assert.equal(item.pendingKey, undefined, `${item.id} must be live`);
    }
  }
  assert.deepEqual(
    ASSEMBLY_RIBBON_TABS.flatMap(tab => tab.panels).map(panel => panel.id),
    ['assembly.components'],
  );
});

test('the mate grammar admits the three kinds and rejects bad distances', () => {
  const parse = ASSEMBLY_ARGUMENT_COMMANDS.MATE.parse;
  for (const text of ['COINCIDENT', 'coincidence', 'PARALLEL', 'DISTANCE 10', 'distance 0', 'DISTANCE 2.5']) {
    assert.equal(parse(text), true, text);
  }
  for (const text of ['', 'DISTANCE', 'DISTANCE -1', 'DISTANCE 1 2', 'ANGLE 30', 'PARALLEL 3', 'DISTANCE x']) {
    assert.equal(parse(text), false, text);
  }
});

test('the assembly tray is the FeatureManager, the mate list and the PropertyManager', () => {
  assert.deepEqual(
    ASSEMBLY_TRAY.map(panel => [panel.id, panel.kind]),
    [
      ['assembly.tree', 'mechanicalTree'],
      ['assembly.mates', 'assemblyMates'],
      ['assembly.properties', 'entityInfo'],
    ],
  );
  assert.equal(DOMAIN_PROFILES.assembly.surface, 'domain-ribbon');
  assert.equal(DOMAIN_PROFILES.assembly.commandLine, false);
});

test('the catalog carries INSERTCOMPONENT, MATE and DELMATE', () => {
  const ids = new Set(COMMAND_CATALOG.map(command => command.id));
  for (const id of ['INSERTCOMPONENT', 'MATE', 'DELMATE']) assert.ok(ids.has(id), id);
  assert.equal(COMMAND_CATALOG.find(command => command.id === 'DELMATE')?.labelKey, 'draw.kind.delmate');
});

test('the registry accepts the assemblyMates tray kind and still rejects unknown kinds', () => {
  resetDomainUi();
  try {
    registerPluginUi({
      id: 'test.assembly-mates',
      domain: 'assembly',
      tray: [{ id: 'test.mates', titleKey: 'assembly.panel.mates', kind: 'assemblyMates' }],
    });
    assert.deepEqual(
      uiLayoutFor('assembly').tray?.map(panel => panel.kind),
      ['assemblyMates'],
    );
    assert.throws(
      () => registerPluginUi({
        id: 'test.unknown-kind',
        domain: 'assembly',
        tray: [{ id: 'test.bad', titleKey: 'assembly.panel.mates', kind: 'not-a-kind' }],
      }),
      /domain\.ui: patch test\.unknown-kind/,
    );
  } finally {
    resetDomainUi();
  }
});
