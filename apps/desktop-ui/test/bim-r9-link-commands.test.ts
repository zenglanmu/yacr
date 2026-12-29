// Round-9 BIM link-model commands: `LINKIFC`/`LINKIFCMODEL` and
// `LINKREVIT`/`LINKREVITMODEL` are host-admitted, catalogued, BIM-owned and
// carry a single-path grammar (`.ifc` for IFC, `.rvt`/`.rte` for Revit), with
// spaces and typed case preserved. The host owns the file read, the model
// parse and the link write; this suite pins the front-end command table only.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { isSupportedCommand } from '../src/commands/command-support.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';

setCommandCatalog(HOST_NAMES);

const loaded = {
  documentLabel: 'fixture.ymodel',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  gridEnabled: true,
  snapGridEnabled: false,
  snapSpacing: 10,
  orthoEnabled: false,
  canSave: true,
  canPlot: true,
  canFit: true,
};

const LINK_COMMANDS = [
  {
    command: 'LINKIFC',
    labelKey: 'bim.item.link_ifc',
    icon: 'bim',
    ok: ['model.ifc', '/tmp/My Model.IFC', 'C:\\Work\\Building.Ifc', 'a b/c.ifc'],
    bad: ['', '   ', 'model.rvt', 'model', 'model.ifc.bak', 'a\nb.ifc', 'a\u0000.ifc'],
  },
  {
    command: 'LINKIFCMODEL',
    labelKey: 'bim.item.link_ifc_model',
    icon: 'bim',
    ok: ['model.ifc', '/tmp/My Model.IFC', 'C:\\Work\\Building.Ifc', 'a b/c.ifc'],
    bad: ['', '   ', 'model.rvt', 'model', 'model.ifc.bak', 'a\nb.ifc', 'a\u0000.ifc'],
  },
  {
    command: 'LINKREVIT',
    labelKey: 'bim.item.link_revit',
    icon: 'reference',
    ok: ['model.rvt', '/tmp/My Model.RVT', 'C:\\Work\\Door.rte', 'a b/c.Rte'],
    bad: ['', '   ', 'model.ifc', 'model', 'model.rvt.bak', 'a\nb.rvt', 'a\u0000.rte'],
  },
  {
    command: 'LINKREVITMODEL',
    labelKey: 'bim.item.link_revit_model',
    icon: 'reference',
    ok: ['model.rvt', '/tmp/My Model.RVT', 'C:\\Work\\Door.rte', 'a b/c.Rte'],
    bad: ['', '   ', 'model.ifc', 'model', 'model.rvt.bak', 'a\nb.rvt', 'a\u0000.rte'],
  },
];

test('the four link commands are host-admitted, BIM-owned argument commands', () => {
  for (const entry of LINK_COMMANDS) {
    assert.ok(HOST_NAMES.includes(entry.command), `${entry.command} in the host mirror`);
    assert.equal(isSupportedCommand(entry.command), true, `${entry.command} admitted`);
    assert.ok(entry.command in ARGUMENT_COMMANDS, `${entry.command} has a grammar`);
    assert.equal(ARGUMENT_COMMANDS[entry.command].requiresArgument, undefined, entry.command);
    assert.deepEqual(commandOwnerDomains(entry.command), ['bim'], entry.command);
    assert.equal(commandAllowedInDomain(entry.command, 'bim'), true, entry.command);
    for (const other of ['cad2d', 'concept', 'mechanical']) {
      assert.equal(commandAllowedInDomain(entry.command, other), false, `${entry.command} ${other}`);
    }
  }
});

test('the link commands are catalogued with the existing bilingual keys', async () => {
  for (const entry of LINK_COMMANDS) {
    assert.deepEqual(
      { ...COMMAND_CATALOG.find(command => command.id === entry.command) },
      { id: entry.command, labelKey: entry.labelKey, icon: entry.icon, group: 'draw' },
      entry.command,
    );
    assert.equal(
      COMMAND_CATALOG.filter(command => command.id === entry.command).length,
      1,
      `${entry.command} appears exactly once`,
    );
  }
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const entry of LINK_COMMANDS) {
      assert.equal(typeof catalog[entry.labelKey], 'string', `${locale} ${entry.labelKey}`);
      assert.ok(catalog[entry.labelKey].length > 0, `${locale} ${entry.labelKey}`);
    }
  }
});

test('the link grammar accepts one spaced path with the right case-insensitive extension', () => {
  for (const entry of LINK_COMMANDS) {
    const parse = ARGUMENT_COMMANDS[entry.command].parse;
    for (const ok of entry.ok) assert.equal(parse(ok), true, `${entry.command} ${ok}`);
    for (const bad of entry.bad) {
      assert.equal(parse(bad), false, `${entry.command} ${JSON.stringify(bad)}`);
    }
  }
});

test('a link line is admitted in the BIM domain and preserves the path case and spaces', () => {
  for (const entry of LINK_COMMANDS) {
    const path = entry.command.startsWith('LINKIFC') ? '/tmp/My Model.IFC' : '/tmp/Door Model.RTE';
    const typed = `${entry.command} ${path}`;
    const admission = admitCommandText(typed, { status: loaded, domain: 'bim' });
    assert.equal(admission.kind, 'admitted', entry.command);
    assert.equal(admission.reasonKey, null, entry.command);
    assert.equal(admission.command, typed, entry.command);
    assert.equal(commandTextForHost(splitCommandText(typed), typed), typed, entry.command);
    const lower = `${entry.command.toLowerCase()} ${path}`;
    assert.equal(
      commandTextForHost(splitCommandText(lower), lower),
      typed,
      `${entry.command}: the selector is uppercased but the path keeps its typed case`,
    );
    for (const other of ['cad2d', 'concept', 'mechanical']) {
      const refusal = admitCommandText(typed, { status: loaded, domain: other });
      assert.equal(refusal.kind, 'unsupported', `${entry.command} ${other}`);
      assert.equal(refusal.reasonKey, 'command.domain', `${entry.command} ${other}`);
    }
    const bare = admitCommandText(entry.command, { status: loaded, domain: 'bim' });
    assert.equal(bare.kind, 'admitted', `${entry.command} bare`);
    assert.equal(bare.command, entry.command, `${entry.command} bare`);
  }
});
