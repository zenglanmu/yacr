// Round-19 BIM view detail level (`DETAIL <COARSE|MEDIUM|FINE>`): catalog /
// grammar / command-domain / cad_status projection contracts. Pure logic only;
// no host call, no screenshot.
import test from 'node:test';
import assert from 'node:assert/strict';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { admitCommandText, filterCommandSuggestions, isSupportedCommand, setCommandCatalog } from '../src/commands/commands.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { ARCHITECTURE_ARGUMENT_COMMANDS } from '../src/commands/argument-architecture-grammar.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { HOST_NAMES } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const base = {
  documentLabel: null, entityCount: null, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: false, canPlot: false, canFit: false,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('DETAIL is a shared base catalog row reusing the view-bar detail label', () => {
  assert.ok(HOST_NAMES.includes('DETAIL'), 'DETAIL in the host mirror');
  assert.equal(isSupportedCommand('DETAIL'), true);
  const rows = COMMAND_CATALOG.filter(entry => entry.id === 'DETAIL');
  assert.equal(rows.length, 1, 'DETAIL appears exactly once in the catalog');
  assert.deepEqual({ ...rows[0] }, {
    id: 'DETAIL',
    labelKey: 'bim.viewbar.detail',
    icon: 'bimVisualStyle',
    group: 'view',
  });
  // Shared base: not owned by any application domain, so every profile may
  // run it (VIEWRES/VSCURRENT are likewise base commands).
  assert.deepEqual(commandOwnerDomains('DETAIL'), []);
  for (const domain of ['cad2d', 'bim', 'concept', 'mechanical']) {
    assert.equal(commandAllowedInDomain('DETAIL', domain), true, `DETAIL allowed in ${domain}`);
  }
});

test('DETAIL takes exactly one case-insensitive level token and requires it', () => {
  assert.ok(ARGUMENT_COMMANDS.DETAIL, 'DETAIL in ARGUMENT_COMMANDS');
  assert.ok(ARCHITECTURE_ARGUMENT_COMMANDS.DETAIL, 'DETAIL architecture grammar');
  assert.equal(ARGUMENT_COMMANDS.DETAIL.requiresArgument, true);
  assert.equal(ARCHITECTURE_ARGUMENT_COMMANDS.DETAIL.requiresArgument, true);
  assert.equal(Object.keys(ARGUMENT_COMMANDS).length, 432);
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-9), 'PROJECTINFO');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-8), 'ASSEMBLY');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-11), 'LEGENDREFRESH');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-10), 'FAMILYTYPE');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-12), 'SCHEDULEREFRESH');
  assert.equal(Object.keys(ARGUMENT_COMMANDS).at(-13), 'SPACETAG');
  const parse = ARCHITECTURE_ARGUMENT_COMMANDS.DETAIL.parse;
  for (const argument of ['COARSE', 'coarse', 'Medium', 'FINE', '  fine  ']) {
    assert.equal(parse(argument), true, JSON.stringify(argument));
  }
  for (const argument of ['', '   ', 'COARSE MEDIUM', 'EXTREME', 'detail', '0', 'FINEST']) {
    assert.equal(parse(argument), false, JSON.stringify(argument));
  }
  // The selector is upper-cased on the wire; the host owns the value semantics.
  assert.equal(commandTextForHost(splitCommandText('detail coarse'), 'detail coarse'), 'DETAIL COARSE');
  for (const typed of ['DETAIL COARSE', 'detail medium', 'DETAIL Fine']) {
    const admission = admitCommandText(typed, { status: base, domain: 'bim' });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.reasonKey, null, typed);
  }
  for (const bad of ['DETAIL', 'DETAIL EXTREME', 'DETAIL COARSE MEDIUM']) {
    const admission = admitCommandText(bad, { status: base, domain: 'bim' });
    assert.equal(admission.kind, 'unsupported', bad);
    assert.equal(admission.reasonKey, 'command.unsupported', bad);
  }
});

test('cad_status.detailLevel validates the three lower-case tokens and tolerates absence', () => {
  // Absent (older host / no session) parses and reads as undefined.
  assert.equal(parseCadStatus({ ...base }).detailLevel, undefined);
  for (const token of ['coarse', 'medium', 'fine']) {
    assert.equal(parseCadStatus({ ...base, detailLevel: token }).detailLevel, token);
  }
  for (const bad of ['COARSE', 'Medium', 'FINE', '', 'other', null, 0, true, ['coarse'], { token: 'coarse' }]) {
    assert.throws(
      () => parseCadStatus({ ...base, detailLevel: bad }),
      /CAD_STATUS_INVALID/,
      `${JSON.stringify(bad)} must be rejected`,
    );
  }
});

test('DETAIL is suggested by prefix and marked supported', () => {
  for (const query of ['DE', 'DETAIL']) {
    const rows = filterCommandSuggestions(query);
    const row = rows.find(suggestion => suggestion.id === 'DETAIL');
    assert.ok(row, `DETAIL is suggested for ${query}`);
    assert.equal(row.supported, true, `DETAIL is supported for ${query}`);
  }
});
