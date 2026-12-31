// Round-13 BIM registry contracts: `VIEWTEMPLATE` is host-admitted, catalogued,
// BIM-owned, translated through an existing label key, covered by the local
// argument grammar, and its name tail keeps the typed case for the host. The
// AI-agent plugin ownership mirror is maintained by the integration lead.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { ARCHITECTURE_ARGUMENT_COMMANDS } from '../src/commands/argument-architecture-grammar.ts';
import { isSupportedCommand } from '../src/commands/command-support.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';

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

const ROW = { command: 'VIEWTEMPLATE', labelKey: 'bim.panel.views', icon: 'settings' } as const;

const STATUS_BASE = {
  documentLabel: null, entityCount: null, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: false, canPlot: false, canFit: false,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

function parse(argument: string): boolean {
  const spec = ARCHITECTURE_ARGUMENT_COMMANDS.VIEWTEMPLATE;
  assert.ok(spec, 'VIEWTEMPLATE is registered in the architecture grammar');
  return spec.parse(argument);
}

test('VIEWTEMPLATE is host-admitted, catalogued, BIM-owned and in the argument tables', () => {
  assert.ok(HOST_NAMES.includes(ROW.command), 'VIEWTEMPLATE in the host mirror');
  assert.equal(isSupportedCommand(ROW.command), true, 'VIEWTEMPLATE admitted');
  assert.deepEqual(
    { ...COMMAND_CATALOG.find(entry => entry.id === ROW.command) },
    { id: ROW.command, labelKey: ROW.labelKey, icon: ROW.icon, group: 'draw' },
    'VIEWTEMPLATE catalog row',
  );
  assert.equal(
    COMMAND_CATALOG.filter(entry => entry.id === ROW.command).length,
    1,
    'VIEWTEMPLATE appears exactly once',
  );
  assert.deepEqual(commandOwnerDomains(ROW.command), ['bim'], 'VIEWTEMPLATE BIM-owned');
  assert.equal(commandAllowedInDomain(ROW.command, 'bim'), true, 'VIEWTEMPLATE allowed in bim');
  for (const other of ['cad2d', 'concept', 'mechanical']) {
    assert.equal(commandAllowedInDomain(ROW.command, other), false, `VIEWTEMPLATE not ${other}`);
  }
  assert.ok(ARGUMENT_COMMANDS[ROW.command], 'VIEWTEMPLATE in ARGUMENT_COMMANDS');
  assert.ok(ARCHITECTURE_ARGUMENT_COMMANDS[ROW.command], 'VIEWTEMPLATE architecture grammar');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-9), 'PROJECTINFO');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-8), 'ASSEMBLY');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-11), 'LEGENDREFRESH');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-10), 'FAMILYTYPE');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-12), 'SCHEDULEREFRESH');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-13), 'SPACETAG');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-30), 'SCOPEBOX');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-34), 'VIEWTEMPLATE');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-35), 'LOADFAMILYGEOM');
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-20, -18),
    ['KEYNOTELEADER', 'SPOTELEVATION'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-18, -15),
    ['KEYNOTEKEY', 'SETTYPE', 'SPOTCOORDINATE'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-15, -14),
    ['DETAIL'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-14, -12),
    ['AREATAG', 'SPACETAG'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-12, -11),
    ['SCHEDULEREFRESH'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-11, -10),
    ['LEGENDREFRESH'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-10, -9),
    ['FAMILYTYPE'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-9, -8),
    ['PROJECTINFO'],
  );
  assert.deepEqual(
    Object.keys(ARGUMENT_COMMANDS).slice(-8, -7),
    ['ASSEMBLY'],
  );
});

test('the reused label exists in both catalogs', async () => {
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    const key = 'bim.panel.views';
    assert.equal(typeof catalog[key], 'string', `${locale} ${key}`);
    assert.ok(catalog[key].length > 0, `${locale} ${key}`);
  }
});

test('VIEWTEMPLATE grammar takes SAVE|APPLY|DELETE with a name, LIST, or nothing', () => {
  for (const ok of [
    '',
    '   ',
    'LIST',
    'list',
    'SAVE Plan',
    'save plan 1:100',
    'APPLY Door Plan',
    'DELETE Zeta',
    'SAVE   Two  Spaces ',
  ]) {
    assert.equal(parse(ok), true, JSON.stringify(ok));
  }
  for (const bad of [
    'SAVE',
    'APPLY',
    'DELETE',
    'LIST Plan',
    'RENAME Plan',
    'SAVEX Plan',
    'BOGUS',
  ]) {
    assert.equal(parse(bad), false, JSON.stringify(bad));
  }
});

test('round-13 typed lines are admitted in the BIM domain only', () => {
  const lines = [
    'VIEWTEMPLATE',
    'VIEWTEMPLATE LIST',
    'VIEWTEMPLATE SAVE Plan 1:100',
    'VIEWTEMPLATE APPLY Door Plan',
    'VIEWTEMPLATE DELETE Zeta',
  ];
  for (const typed of lines) {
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
    'VIEWTEMPLATE SAVE',
    'VIEWTEMPLATE LIST Plan',
    'VIEWTEMPLATE RENAME Plan',
  ]) {
    const refusal = admitCommandText(bad, { status: loaded, domain: 'bim' });
    assert.equal(refusal.kind, 'unsupported', bad);
    assert.equal(refusal.reasonKey, 'command.unsupported', bad);
  }
});

test('VIEWTEMPLATE keeps the typed case of its tail for the host', () => {
  for (const [typed, expected] of [
    ['viewtemplate save Plan 1:100', 'VIEWTEMPLATE save Plan 1:100'],
    ['viewtemplate apply Door Plan', 'VIEWTEMPLATE apply Door Plan'],
    ['viewtemplate delete Zeta', 'VIEWTEMPLATE delete Zeta'],
    ['viewtemplate list', 'VIEWTEMPLATE list'],
  ]) {
    assert.equal(commandTextForHost(splitCommandText(typed), typed), expected, typed);
    const admission = admitCommandText(typed, { status: loaded, domain: 'bim' });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.command, expected, typed);
  }
});

test('cad_status.viewTemplates is optional and accepts only an array of strings', () => {
  // Older hosts omit the key; the panel then has no template list to show.
  assert.equal(parseCadStatus(STATUS_BASE).viewTemplates, undefined);
  assert.deepEqual(
    parseCadStatus({ ...STATUS_BASE, viewTemplates: ['Alpha', 'Zeta'] }).viewTemplates,
    ['Alpha', 'Zeta'],
  );
  // An explicitly empty list is still a legal string array.
  assert.deepEqual(parseCadStatus({ ...STATUS_BASE, viewTemplates: [] }).viewTemplates, []);
  for (const bad of [null, 'Alpha', 42, true, {}, ['Alpha', 1], [{}]]) {
    assert.throws(
      () => parseCadStatus({ ...STATUS_BASE, viewTemplates: bad }),
      /CAD_STATUS_INVALID/,
      `viewTemplates ${JSON.stringify(bad)} must be refused`,
    );
  }
});
