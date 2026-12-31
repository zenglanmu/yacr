// Round-52 BIM registry contracts for `ASSEMBLYVIEW <name...>` and the
// `bim.assembly.view` copy.
//
// `ASSEMBLYVIEW` is host-admitted, catalogued, BIM-owned and argument-backed.
// Its local grammar mirrors `ASSEMBLY`: at least one token, the joined name is
// `1..=64` code points without C0/C1 controls, inner spaces are preserved and
// keyword-looking words stay name text. The host owns every semantic refusal
// (`assemblyview.name`/`payload`/`not_found`/`duplicate`/`members`/`ambiguous`,
// the hidden-entity reconciliation, the named-view write and the undo step).
// The assembly panel gains a per-row view action that dispatches
// `ASSEMBLYVIEW ${row.name}` and references `bim.assembly.view`; the tray,
// existing panels and the fixture keep no pending tool.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import {
  admitCommandText,
  filterCommandSuggestions,
  isSupportedCommand,
  setCommandCatalog,
} from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import {
  DOMAIN_COMMANDS,
  commandAllowedInDomain,
  commandOwnerDomains,
} from '../src/commands/command-domains.ts';
import { ARCHITECTURE_ARGUMENT_COMMANDS } from '../src/commands/argument-architecture-grammar.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import { AGENT_DOMAIN_COMMANDS } from '../../../plugins/ai-agent/src/domains/command-ownership.ts';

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

const parse = ARCHITECTURE_ARGUMENT_COMMANDS.ASSEMBLYVIEW.parse;

test('round-52 ASSEMBLYVIEW stays host-admitted, catalogued, BIM-owned and in the argument tables', () => {
  assert.ok(HOST_NAMES.includes('ASSEMBLYVIEW'), 'ASSEMBLYVIEW in the host mirror');
  assert.equal(isSupportedCommand('ASSEMBLYVIEW'), true, 'ASSEMBLYVIEW admitted');
  assert.equal(isSupportedCommand('assemblyview'), true, 'ASSEMBLYVIEW is case-insensitive');
  assert.equal(
    COMMAND_CATALOG.filter(entry => entry.id === 'ASSEMBLYVIEW').length,
    1,
    'ASSEMBLYVIEW appears exactly once',
  );
  assert.deepEqual(
    { ...COMMAND_CATALOG.find(entry => entry.id === 'ASSEMBLYVIEW') },
    {
      id: 'ASSEMBLYVIEW',
      labelKey: 'bim.assembly.view',
      icon: 'bimViewFront',
      group: 'draw',
    },
    'ASSEMBLYVIEW catalog row reuses the front-view glyph and the view label key',
  );
  assert.deepEqual(commandOwnerDomains('ASSEMBLYVIEW'), ['bim'], 'ASSEMBLYVIEW is BIM-owned');
  assert.equal(DOMAIN_COMMANDS.bim.has('ASSEMBLYVIEW'), true, 'ASSEMBLYVIEW in BIM domain table');
  assert.equal(commandAllowedInDomain('ASSEMBLYVIEW', 'bim'), true, 'ASSEMBLYVIEW allowed in bim');
  for (const other of ['cad2d', 'concept', 'mechanical'] as const) {
    assert.equal(commandAllowedInDomain('ASSEMBLYVIEW', other), false, `ASSEMBLYVIEW not ${other}`);
  }
  assert.ok(AGENT_DOMAIN_COMMANDS.bim.has('ASSEMBLYVIEW'), 'ASSEMBLYVIEW in the plugin mirror');
  assert.ok(ARGUMENT_COMMANDS.ASSEMBLYVIEW, 'ASSEMBLYVIEW in ARGUMENT_COMMANDS');
  assert.equal(
    ARGUMENT_COMMANDS.ASSEMBLYVIEW,
    ARCHITECTURE_ARGUMENT_COMMANDS.ASSEMBLYVIEW,
    'ASSEMBLYVIEW shares the architecture grammar row',
  );
  assert.equal(ARGUMENT_COMMANDS.ASSEMBLYVIEW.requiresArgument, true, 'ASSEMBLYVIEW requires an argument');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).length, 428, 'the argument table now has 428 entries');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-1), 'ASSEMBLYVIEW');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-2), 'CURTAINGRID');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-3), 'MULLIONH');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-4), 'MULLION');
});

test('round-52 grammar admits names with spaces and keyword-looking words', () => {
  for (const argument of [
    'View 1',
    'Assembly 1',
    '  Curtain   Wall   Assembly  ',
    'myAssembly',
    'A-1 / B.2',
    '"Acme" "Tower"',
    'ASSEMBLY ASSEMBLYDELETE ASSEMBLYVIEW VIEW',
    'PANEL NAME MATERIAL',
    '图元 装配',
    'a'.repeat(64),
    '图'.repeat(64),
    '\u{1F600}'.repeat(64),
  ]) {
    assert.equal(parse(argument), true, JSON.stringify(argument));
  }
});

test('round-52 grammar refuses blank, overlong and control-bearing names', () => {
  for (const argument of [
    '',
    '   ',
    '\t\n',
    'a'.repeat(65),
    '图'.repeat(65),
    '\u{1F600}'.repeat(65),
    'A\u0000B',
    'A\u0007B',
    'A\u001fB',
    'A\u007fB',
    'A\u0085B',
    'A\u009fB',
  ]) {
    assert.equal(parse(argument), false, JSON.stringify(argument));
  }
});

test('round-52 ASSEMBLYVIEW lines are admitted in BIM only and keep typed spelling on the wire', () => {
  for (const typed of [
    'ASSEMBLYVIEW View 1',
    'assemblyview Assembly 1',
    'AssemblyView Curtain Wall Assembly',
    'ASSEMBLYVIEW   Curtain   Wall   Assembly  ',
    'assemblyview ASSEMBLY DELETE VIEW',
    'ASSEMBLYVIEW 图元 装配',
  ]) {
    const admission = admitCommandText(typed, { status: loaded, domain: 'bim' });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.reasonKey, null, typed);
    for (const other of ['cad2d', 'concept', 'mechanical']) {
      const refusal = admitCommandText(typed, { status: loaded, domain: other });
      assert.equal(refusal.kind, 'unsupported', `${typed} ${other}`);
      assert.equal(refusal.reasonKey, 'command.domain', `${typed} ${other}`);
    }
  }
  for (const bad of [
    'ASSEMBLYVIEW',
    'ASSEMBLYVIEW   ',
    `ASSEMBLYVIEW ${'a'.repeat(65)}`,
    'ASSEMBLYVIEW A\u0000B',
  ]) {
    const refusal = admitCommandText(bad, { status: loaded, domain: 'bim' });
    assert.equal(refusal.kind, 'unsupported', bad);
    assert.equal(refusal.reasonKey, 'command.unsupported', bad);
  }
  assert.equal(
    commandTextForHost(
      splitCommandText('assemblyview   Curtain   Wall '),
      'assemblyview   Curtain   Wall ',
    ),
    'ASSEMBLYVIEW   Curtain   Wall',
    'the selector is canonical and the typed tail keeps its spacing and case',
  );
  assert.equal(
    commandTextForHost(
      splitCommandText('AssemblyView Assembly 1'),
      'AssemblyView Assembly 1',
    ),
    'ASSEMBLYVIEW Assembly 1',
  );
  assert.equal(
    splitCommandText('assemblyview Assembly 1').name,
    'ASSEMBLYVIEW',
    'the split name is canonical',
  );
});

test('round-52 ASSEMBLYVIEW is suggested by the ASSEMBLY prefixes and marked supported', () => {
  for (const query of ['ASSEMBLYVIEW', 'ASSEMBLYVIE', 'ASSEMBLYVI', 'ASSEMBLYV', 'ASSEMBLY', 'ASSEMBL']) {
    const rows = filterCommandSuggestions(query, { limit: 64 });
    const row = rows.find(suggestion => suggestion.id === 'ASSEMBLYVIEW');
    assert.ok(row, `ASSEMBLYVIEW is suggested for ${query}`);
    assert.equal(row.supported, true, `ASSEMBLYVIEW is supported for ${query}`);
  }
});

test('the round-52 assembly view key carries exact bilingual copy with 11526 keys', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(Object.keys(zh).length, 11526, 'zh-CN key count');
  assert.equal(Object.keys(en).length, 11526, 'en key count');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'catalogs stay in step');
  assert.equal(zh['bim.assembly.view'], '创建视图', 'zh-CN bim.assembly.view');
  assert.equal(en['bim.assembly.view'], 'Create View', 'en bim.assembly.view');
  const product = /revit|autocad|autodesk|solidworks|sketchup|archicad|yacr/i;
  const dev = /尚未实现|未实现|未建模|未接线|宿主|本构建|本宿主|本版本|待定|占位|\bpending\b|not implemented|not modeled|not modelled|not wired|\bhost\b|\bADR\b|this build|this host|placeholder/i;
  for (const [key, copy] of Object.entries({
    'bim.assembly.view': { zh: '创建视图', en: 'Create View' },
  })) {
    assert.doesNotMatch(copy.zh, product, `zh-CN ${key} names no product`);
    assert.doesNotMatch(copy.en, product, `en ${key} names no product`);
    assert.doesNotMatch(copy.zh, dev, `zh-CN ${key} uses no development wording`);
    assert.doesNotMatch(copy.en, dev, `en ${key} uses no development wording`);
  }
});

test('the assembly panel gains a per-row view action without a new tray panel or pending tool', async () => {
  const panel = await readModule('domains/bim/BimAssemblyTools.tsx');
  const model = await readModule('domains/bim/assembly-tools-model.ts');
  const combined = `${panel}\n${model}`;
  assert.ok(combined.includes('bim.assembly.view'), 'the view action references bim.assembly.view');
  assert.match(combined, /ASSEMBLYVIEW/, 'the view action dispatches ASSEMBLYVIEW');
  assert.match(panel, /export function BimAssemblyToolsBody\(\)/, 'the existing panel stays');
  assert.match(panel, /shell\.runCommand\(/, 'the action uses the one command funnel');
  const matches = BIM_TRAY.filter(entry => entry.id === 'bim.assembly');
  assert.equal(matches.length, 1, 'bim.assembly appears once in BIM_TRAY');
  assert.deepEqual(
    { ...matches[0] },
    { id: 'bim.assembly', titleKey: 'bim.assembly.title', kind: 'bimAssembly' },
    'the assembly tray entry is unchanged',
  );
  assert.equal(
    BIM_TRAY.some(entry => entry.id === 'bim.assembly_view' || entry.kind === 'bimAssemblyView'),
    false,
    'the view action lives in the existing assembly panel, not a new tray panel',
  );
  const fixture = JSON.parse(
    await readFile(new URL('./fixtures/revit-2024-bim.json', import.meta.url), 'utf8'),
  ) as { tray: string[]; pendingTools: string[] };
  assert.deepEqual(fixture.tray, BIM_TRAY.map(entry => entry.id), 'fixture tray follows BIM_TRAY');
  assert.deepEqual(fixture.pendingTools, [], 'fixture pendingTools stays empty');
});
