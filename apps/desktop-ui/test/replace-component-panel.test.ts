// The assembly "Replace Component" surface contract.
//
// The panel sends exactly `REPLACECOMPONENT <name>` (the host owns the tail
// grammar), so the builder must trim, allow spaces and refuse only what cannot
// be sent. The tray row and the ribbon entry are chrome-local: the panel owns
// the block choice, so neither carries a router command or a pending sentence.
import test from 'node:test';
import assert from 'node:assert/strict';
import { replaceComponentCommand } from '../src/domains/assembly/replace.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';

test('the replace line keeps the trimmed name tail verbatim', () => {
  assert.equal(replaceComponentCommand('Bracket'), 'REPLACECOMPONENT Bracket');
  assert.equal(replaceComponentCommand('  Bracket  '), 'REPLACECOMPONENT Bracket');
  // Spaces inside the name are legal: the host takes the whole trimmed tail.
  assert.equal(replaceComponentCommand('Weldment Bracket'), 'REPLACECOMPONENT Weldment Bracket');
  assert.equal(replaceComponentCommand('  Weldment Bracket '), 'REPLACECOMPONENT Weldment Bracket');
  assert.equal(replaceComponentCommand('x'.repeat(128)), `REPLACECOMPONENT ${'x'.repeat(128)}`);
});

test('an unusable name builds no line at all', () => {
  for (const value of ['', '   ', '\t\n', 'bad\nname', 'bad\u0000name', 'bad\u007fname', 'x'.repeat(129)]) {
    assert.equal(replaceComponentCommand(value), null, JSON.stringify(value));
  }
  // The bound is bytes, not UTF-16 units: 43 three-byte characters are 129 bytes.
  assert.equal(replaceComponentCommand('\u96f6'.repeat(43)), null);
  assert.equal(replaceComponentCommand(`\u96f6${'x'.repeat(125)}`), `REPLACECOMPONENT \u96f6${'x'.repeat(125)}`);
});

test('the replace tray panel is a real body directly after the mates panel', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'assembly.replace');
  assert.ok(panel, 'the replace panel exists');
  assert.equal(panel.kind, 'assemblyReplace');
  assert.equal(panel.titleKey, 'assembly.panel.replace');
  assert.equal(panel.pendingKey, undefined, 'the panel is a real body, not a pending row');
  const ids = MECHANICAL_TRAY.map(entry => entry.id);
  assert.equal(ids.indexOf('assembly.replace'), ids.indexOf('mechanical.mates') + 1);
});

test('the ribbon Replace Component row opens the tray panel through the shell action', () => {
  const item = MECHANICAL_RIBBON_TABS
    .flatMap(tab => tab.panels)
    .flatMap(panel => panel.items)
    .find(entry => entry.id === 'mechanical.replace_component');
  assert.ok(item, 'the Replace Component row exists');
  assert.equal(item.action, SHELL_ACTIONS.replaceComponent);
  assert.equal(item.labelKey, 'draw.kind.replacecomponent');
  assert.equal(item.command, undefined, 'the panel owns the typed command');
  assert.equal(item.pendingKey, undefined);
});
