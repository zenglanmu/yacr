// DesignCenter Redefine contract.
//
// Pins the trailing `REDEFINE` command construction, the local quoting grammar
// (three tokens plus an optional fourth `REDEFINE`), the current-drawing block
// status helpers (`cad_status.blocks`) used for the enable check, the panel
// wiring for top/row Redefine actions, and the bilingual catalog keys. Redefine
// is enabled only when the current drawing really has a same-name block; an
// older host without `blocks` answers unknown and stays disabled.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  DESIGN_CENTER_PENDING_ACTIONS,
  designCenterCurrentBlockExists,
  designCenterCurrentBlockMemberCount,
  designCenterCurrentBlocks,
  designCenterInsertCommand,
  designCenterRedefineCommand,
} from '../src/tools/design-center.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;

test('designCenterRedefineCommand quotes the path and name and appends REDEFINE', () => {
  assert.equal(
    designCenterRedefineCommand('/work/My Drawings/plan.dwg', 'TITLE BLOCK'),
    'ADCINSERT "/work/My Drawings/plan.dwg" BLOCK "TITLE BLOCK" REDEFINE',
  );
  assert.equal(
    designCenterInsertCommand('/work/plan.dwg', 'TITLE'),
    'ADCINSERT "/work/plan.dwg" BLOCK "TITLE"',
    'the insert command stays without the flag',
  );
  for (const [path, name] of [
    ['/work/plan.dwg', 'BAD"NAME'],
    ['/work/plan.dwg', 'bad\nname'],
    ['/work/plan.dwg', 'bad\u0000name'],
    ['', 'TITLE'],
    ['   ', 'TITLE'],
    ['/work/plan.dwg', ''],
    ['/work/plan.dwg', '  '],
  ]) {
    assert.equal(designCenterRedefineCommand(path, name), null, `${path} / ${name}`);
  }
});

test('REDEFINE is removed from the disabled pending actions', () => {
  assert.deepEqual(DESIGN_CENTER_PENDING_ACTIONS.map(action => action.id), ['search', 'favorites']);
  assert.equal(DESIGN_CENTER_PENDING_ACTIONS.length, 2);
  assert.equal(DESIGN_CENTER_PENDING_ACTIONS.some(action => action.id === 'redefine'), false);
});

test('the ADCINSERT grammar accepts an optional trailing REDEFINE and keeps the insert form', () => {
  const parse = ARGUMENT_COMMANDS.ADCINSERT.parse;
  assert.ok(parse('"/work/My Drawings/plan.dwg" BLOCK "TITLE BLOCK" REDEFINE'));
  assert.ok(parse('/work/plan.dwg BLOCK TITLE redefine'), 'the flag is case-insensitive');
  assert.ok(parse('/work/plan.dwg layer WALLS REDEFINE'), 'kind semantics stay on the host');
  assert.ok(parse('/work/plan.dwg BLOCK REDEFINE'), 'three tokens name a block REDEFINE');
  assert.ok(parse('/work/plan.dwg BLOCK TITLE'));
  assert.equal(parse('/work/plan.dwg BLOCK TITLE EXTRA'), false);
  assert.equal(parse('/work/plan.dwg BLOCK TITLE NOTREDEFINE'), false);
  assert.equal(parse('/work/plan.dwg BLOCK TITLE REDEFINED'), false);
  assert.equal(parse('/work/plan.dwg BLOCK TITLE REDEFINE EXTRA'), false);
  assert.equal(parse('/work/plan.dwg BLOCK TITLE REDEFINE REDEFINE'), false);
  assert.equal(parse('/work/plan.dwg BLOCK "" REDEFINE'), false);
  assert.equal(parse('/work/plan.dwg BLOCK "bad\nname" REDEFINE'), false);
  assert.equal(parse('/work/plan.dwg BLOCK'), false);
});

test('current-drawing block status helpers answer only from a well-formed cad_status.blocks', () => {
  const status = {
    blocks: [
      { name: 'TITLE', memberCount: 3, basePoint: null },
      { name: null, memberCount: 0, basePoint: null },
      { name: 'Inner', memberCount: 1, basePoint: [0, 0, 0] },
    ],
  };
  assert.equal(designCenterCurrentBlockExists(status, 'TITLE'), true);
  assert.equal(designCenterCurrentBlockExists(status, ' title '), true, 'ASCII case-insensitive, trimmed');
  assert.equal(designCenterCurrentBlockExists(status, 'inner'), true);
  assert.equal(designCenterCurrentBlockExists(status, 'MISSING'), false);
  assert.equal(designCenterCurrentBlockExists(status, ''), null);
  assert.equal(designCenterCurrentBlockExists(null, 'TITLE'), null);
  assert.equal(designCenterCurrentBlockExists({}, 'TITLE'), null, 'old host without blocks');
  assert.equal(designCenterCurrentBlockExists({ blocks: null }, 'TITLE'), null);
  assert.equal(designCenterCurrentBlockExists({ blocks: 'nope' }, 'TITLE'), null);
  assert.equal(
    designCenterCurrentBlockExists({ blocks: [{ name: 'TITLE', memberCount: -1 }] }, 'TITLE'),
    null,
    'malformed row is unknown, never a guess',
  );
  assert.equal(
    designCenterCurrentBlockExists({ blocks: [{ name: 7, memberCount: 1 }] }, 'TITLE'),
    null,
  );
  assert.equal(
    designCenterCurrentBlockExists({ blocks: [{ name: 'TITLE', memberCount: 1.5 }] }, 'TITLE'),
    null,
  );

  assert.equal(designCenterCurrentBlockMemberCount(status, 'title'), 3);
  assert.equal(designCenterCurrentBlockMemberCount(status, 'MISSING'), null);
  assert.equal(designCenterCurrentBlockMemberCount({}, 'TITLE'), null);
  const rows = designCenterCurrentBlocks(status);
  assert.ok(rows !== null);
  assert.deepEqual(rows.map(row => row.memberCount), [3, 0, 1]);
  assert.equal(Object.isFrozen(rows), true);
  assert.equal(designCenterCurrentBlocks({}), null);
});

test('the panel wires top and row Redefine actions with real host status checks and verbatim errors', async () => {
  const panel = await readModule('components/DesignCenterPanel.tsx');
  const model = await readModule('tools/design-center.ts');

  // Real Redefine action: top button + row action use the one command funnel.
  assert.ok(panel.includes('designCenterRedefineCommand'));
  assert.ok(panel.includes('data-testid="design-center-redefine"'));
  assert.ok(panel.includes('disabled={!canRedefine}'));
  assert.ok(panel.includes('disabled={!canRedefineRow}'));
  assert.ok(panel.includes('onClick={() => { void redefineBlock(content.path, block.name, block.memberCount); }}'));
  assert.ok(panel.includes('data-action="redefine"'));
  assert.ok(panel.includes('design_center.action.redefine'));
  assert.ok(panel.includes('design_center.redefine.action'));
  assert.ok(panel.includes('shell.submitCommand(line)'));
  assert.ok(panel.includes('inspectContent(sourcePath, true)'), 'success refreshes content and keeps selection');
  assert.ok(model.includes('ADCINSERT "${cleanPath}" BLOCK "${cleanName}" REDEFINE'));

  // Enable check reads the host's current-drawing blocks and stays conservative.
  assert.ok(panel.includes('designCenterCurrentBlockExists(shell.status, selectedBlock)'));
  assert.ok(panel.includes('designCenterCurrentBlockExists(shell.status, block.name)'));
  assert.ok(panel.includes('designCenterCurrentBlockMemberCount(shell.status, target.name)'));
  assert.ok(panel.includes('const redefineReady = contentPhase === \'ready\''));
  assert.ok(panel.includes('redefineTargetExists === true'));
  assert.ok(panel.includes('design_center.redefine.target_missing'));
  assert.ok(panel.includes('design_center.redefine.target_unknown'));
  assert.ok(panel.includes('design_center.redefine.select_block'));
  assert.ok(panel.includes('design_center.redefine.unavailable'));
  assert.ok(panel.includes('design_center.redefine.invalid_name'));

  // Pending/running/error/success states are real, never a fabricated success.
  assert.ok(panel.includes('design_center.redefine.redefining'));
  assert.ok(panel.includes('design_center.redefine.succeeded'));
  assert.ok(panel.includes('design_center.redefine.failed'));
  assert.ok(panel.includes('data-testid="design-center-redefine-error"'));
  assert.ok(panel.includes('<pre className="design-center__reason">{redefineError}</pre>'));
  assert.ok(panel.includes('setRedefineError(current)'), 'host refusal words shown unchanged');
  assert.ok(panel.includes('shell.commandResult'));
  assert.ok(panel.includes('redefineWatch.current'));

  // Insert stays the original non-redefine path with its own error block.
  assert.ok(panel.includes('design-center-insert'));
  assert.ok(panel.includes('designCenterInsertCommand(content.path, selectedBlock)'));
  assert.ok(panel.includes('disabled={!canInsert}'));
  assert.ok(panel.includes('design_center.insert.failed'));
  assert.ok(panel.includes('data-testid="design-center-insert-error"'));
  assert.ok(panel.includes('DESIGN_CENTER_PENDING_ACTIONS.map'));
  assert.equal(panel.includes('cad_command'), false, 'Redefine never reaches the router directly');
  assert.equal(panel.includes('BEDIT'), false);
  assert.equal(panel.includes('BLOCKICON'), false);
  assert.equal(panel.includes('cad_insert'), false);
  assert.equal(CJK.test(panel), false, 'no hardcoded CJK in the component');
  assert.equal(panel.includes('AutoCAD'), false, 'no vendor copy in the component');
  assert.equal(panel.includes('2024'), false, 'no year copy in the component');
  assert.equal(
    /not modelled|not modeled|this build|reference implementation|未建模|本构建|本版本/.test(panel),
    false,
    'no development-in-progress copy in the component',
  );
});

test('the Redefine catalog keys exist in both languages with matching placeholders and no product copy', () => {
  const keys = [
    'design_center.action.redefine',
    'design_center.redefine.action',
    'design_center.redefine.failed',
    'design_center.redefine.invalid_name',
    'design_center.redefine.redefining',
    'design_center.redefine.select_block',
    'design_center.redefine.succeeded',
    'design_center.redefine.target_missing',
    'design_center.redefine.target_unknown',
    'design_center.redefine.unavailable',
  ];
  const placeholder = /(?<!\\)\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    const a = [...zh[key].matchAll(placeholder)].map(match => match[1]).sort();
    const b = [...en[key].matchAll(placeholder)].map(match => match[1]).sort();
    assert.deepEqual(a, b, `placeholders differ for ${key}`);
    for (const [locale, text] of [['zh-CN', zh[key]], ['en', en[key]]]) {
      assert.equal(/AutoCAD/i.test(text), false, `${locale} ${key} must not name the reference product`);
      assert.equal(/2024/.test(text), false, `${locale} ${key} must not name a release year`);
    }
    const devCopy = /not modelled|not modeled|this build|reference implementation|未建模|本构建|本版本/;
    assert.equal(devCopy.test(`${zh[key]} ${en[key]}`), false, `${key} stays user-facing`);
  }
  // The existing insert keys stay available for the unchanged Insert path.
  for (const key of [
    'design_center.insert.action',
    'design_center.insert.failed',
    'design_center.insert.inserting',
    'design_center.insert.invalid_name',
    'design_center.insert.select_block',
    'design_center.insert.unavailable',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
  }
});
