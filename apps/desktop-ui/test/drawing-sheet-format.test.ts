// `MAKEDRAWING [A4|A3|A2|A1|A0]` / `NEWSHEET [A4|A3|A2|A1|A0]` and the required
// `SHEETFORMAT <A4|A3|A2|A1|A0> [ALL]`: local syntax only. The host owns sheet
// creation, the paper frame, the format migration and the payload refusal.
import test from 'node:test';
import assert from 'node:assert/strict';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { readCatalog } from './helpers.ts';

test('MAKEDRAWING and NEWSHEET accept one optional A-series format', () => {
  for (const selector of ['MAKEDRAWING', 'NEWSHEET']) {
    const spec = ARGUMENT_COMMANDS[selector];
    assert.ok(spec, `${selector} has an argument row`);
    assert.equal(spec.requiresArgument, undefined, `${selector} keeps its bare command`);
    for (const token of ['A4', 'a4', 'A3', 'a2', 'A1', 'a0', '  A3  ']) {
      assert.equal(spec.parse(token), true, `${selector} ${token}`);
    }
    for (const argument of ['', 'A5', 'A4 X', 'A', 'A40', 'A4,A3', 'A3 ALL', 'ALL']) {
      assert.equal(spec.parse(argument), false, `${selector} ${JSON.stringify(argument)}`);
    }
  }
});

test('SHEETFORMAT accepts an A-series format token and an optional ALL keyword', () => {
  const spec = ARGUMENT_COMMANDS.SHEETFORMAT;
  assert.ok(spec, 'SHEETFORMAT has an argument row');
  assert.equal(
    spec.requiresArgument,
    undefined,
    'bare SHEETFORMAT keeps the name-only funnel and the host refuses the missing payload',
  );
  for (const token of ['A4', 'a4', 'A3', 'a2', 'A1', 'a0', '  A3  ']) {
    assert.equal(spec.parse(token), true, `SHEETFORMAT ${token}`);
  }
  for (const token of ['A4 ALL', 'a3 all', ' A2  aLl ', 'a0 ALL']) {
    assert.equal(spec.parse(token), true, `SHEETFORMAT ${token}`);
  }
  for (const argument of [
    '',
    'A5',
    'A4 X',
    'A',
    'A40',
    'A4,A3',
    'ALL',
    'A3 ALL X',
    'A3 ALL ALL',
    'ALL A3',
    'A4 ALLX',
  ]) {
    assert.equal(spec.parse(argument), false, `SHEETFORMAT ${JSON.stringify(argument)}`);
  }
});

test('SHEETFORMAT is mechanical-only and carries one catalog label in both catalogs', async () => {
  assert.deepEqual(commandOwnerDomains('SHEETFORMAT'), ['mechanical']);
  assert.equal(commandAllowedInDomain('SHEETFORMAT', 'mechanical'), true);
  for (const domain of ['cad2d', 'bim', 'concept'] as const) {
    assert.equal(commandAllowedInDomain('SHEETFORMAT', domain), false, domain);
  }
  const rows = COMMAND_CATALOG.filter(entry => entry.id === 'SHEETFORMAT');
  assert.equal(rows.length, 1, 'SHEETFORMAT is catalogued once');
  assert.equal(rows[0].labelKey, 'draw.kind.sheetformat');
  assert.equal(rows[0].icon, 'table');
  assert.equal(rows[0].group, 'annotate');
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(typeof zh['draw.kind.sheetformat'], 'string');
  assert.ok(zh['draw.kind.sheetformat'].trim().length > 0, 'zh-CN label exists');
  assert.equal(en['draw.kind.sheetformat'], 'Sheet format');
});
