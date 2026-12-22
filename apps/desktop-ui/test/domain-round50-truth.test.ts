// Round50 domain truth cleanup contracts.
//
// These cases pin the documentation and source comments to the code that ships:
// the mechanical entry-point baseline, the concept Tags/Replace-selected docs,
// the round34 application-domain record, the BIM pending copy and the domain
// ribbon/shortcut header comments. A capability that already runs must not be
// described as pending in any of them.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readModule } from './helpers.ts';

function read(relative) {
  return readFile(new URL(relative, import.meta.url), 'utf8');
}

test('the mechanical command-target baseline matches the 115-command surface', async () => {
  const doc = await read('../../../docs/mechanical-command-target.md');
  assert.match(doc, /\*\*Baseline \(2026-12-21\):\*\* 115 distinct real commands/);
  assert.match(doc, /\*\*Target:\*\* add \*\*100 new real commands\*\*, reaching 215 distinct real commands\./);
  assert.match(doc, /mechanical\.feature\.primitives/);
  assert.doesNotMatch(doc, /108 distinct real commands/);
  assert.doesNotMatch(doc, /reaching 208 distinct real commands/);
});

test('the concept-sketchup docs name the real Replace selected and independent Tags panel', async () => {
  const doc = await read('../../../docs/concept-sketchup.md');
  assert.match(doc, /\*\*Replace selected\*\* 走 `REPLACECOMPONENT <name>`/);
  assert.match(doc, /不是 BREPLACE 语义/);
  assert.match(doc, /独立概念 Tags 面板（`conceptTags`/);
  assert.match(doc, /`cad_set_layer_visible`/);
  assert.doesNotMatch(doc, /\| Tags \| full \| 走图层面板 \|/);
});

test('application-domains records round34 Primitives, truth cleanup, conceptTags and BIMEXPORT', async () => {
  const doc = await read('../../../docs/application-domains.md');
  for (const needle of [
    'mechanical.feature.primitives',
    '`BOX`/`CONE`/`CYLINDER`/`SPHERE`/`TORUS`/`WEDGE`/`PYRAMID`',
    'round34',
    'conceptTags',
    'BIMEXPORT <path.csv>',
    'domain-pending-copy.test.ts',
    'SHELL_ACTIONS.drawingSymbols',
    'REPLACECOMPONENT',
  ]) {
    assert.ok(doc.includes(needle), `application-domains must mention ${needle}`);
  }
  assert.match(doc, /`REPLACECOMPONENT` 与 concept 重叠/);
});

test('the domain source comments no longer list implemented tools as pending or refused', async () => {
  const mechanical = await readModule('domains/mechanical/ribbon.ts');
  assert.match(mechanical, /only the two tools with no kernel operation left/);
  assert.doesNotMatch(mechanical, /revolve\/sweep\/loft\/fillet-edge\/hole\/pattern\/shell, some sketch relations/);
  assert.doesNotMatch(mechanical, /drawing views\/annotations with no producer/);

  const bim = await readModule('domains/bim/ribbon.ts');
  assert.ok(bim.includes('Structural framing'));
  assert.ok(bim.includes('(`BEAM`/`BRACE`/`COLUMN`) is live as exact solids'));
  assert.ok(bim.includes('the Schedules panel is'));
  assert.equal(bim.includes('schedules,'), false, 'the header must not list schedules as pending');
  assert.equal(bim.includes('Railings, structural'), false, 'railings and framing are split');

  const shortcuts = await readModule('domains/concept/shortcuts.ts');
  // The default table moved to shortcut-defaults.ts; shortcuts.ts still owns
  // the resolution entry point and names the real dispatch funnel.
  assert.ok(shortcuts.includes('resolved name still goes through `shell.canCommand` + `shell.submitCommand`'));
  assert.ok(shortcuts.includes('the same one funnel the band/menu use'));
  assert.equal(shortcuts.includes('explicit host refusals'), false);
  const defaults = await readModule('domains/concept/shortcut-defaults.ts');
  assert.ok(defaults.includes('Paint Bucket = B'));
  assert.ok(defaults.includes('have no real command in this build, so they stay unbound'));
  assert.match(defaults, /b:\s*'MATERIALS'/);
  assert.equal(defaults.includes('explicit host refusals'), false);
});

test('the domain fixtures keep the honest pending sets after Symbols and Replace selected', async () => {
  const mechanical = JSON.parse(await read('./fixtures/mechanical-2024.json'));
  assert.deepEqual([...mechanical.pendingTools].sort(), ['mechanical.new_part', 'mechanical.pierce']);
  assert.ok(mechanical.tray.includes('drawing.symbols'));

  const concept = JSON.parse(await read('./fixtures/sketchup-2024-concept.json'));
  assert.deepEqual(
    [...concept.pendingTools].sort(),
    [
      'COLLABORATIONBAR',
      'COMPONENTATTRIBUTES',
      'COMPONENTOPTIONS',
      'EXTENSIONMANAGER',
      'EXTENSIONWAREHOUSE',
      'HELPCENTER',
      'HIDDENGEOMETRY',
      'SHORTCUTS',
      'WAREHOUSE3D',
    ],
  );
});
