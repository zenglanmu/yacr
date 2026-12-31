// `SPLINEDIT <option>` typed NURBS-edit grammar. Local admission mirrors the
// host parser's token shape only; selection, space, index, knot-span, closure,
// degree and NURBS refusals stay on the host (`splinedit.*`). `ELEVATE
// [<new_degree>]` mirrors the host grammar's 2..=8 target-degree bound (a bare
// `ELEVATE` is admitted; whether the target exceeds the selected spline's
// degree is the host's call). `FIT` is admitted so the host answers its named
// `splinedit.unsupported` reason.
import test from 'node:test';
import assert from 'node:assert/strict';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { HOST_NAMES, readCatalog } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const loaded = {
  documentLabel: 'fixture.dwg',
  entityCount: 1,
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
  selection: { count: 0 },
};

const ACCEPTED = [
  ['SPLINEDIT MOVE 2 4 2.5', 'SPLINEDIT MOVE 2 4 2.5'],
  ['splinedit MOVE 2 -1.5 2 +3', 'SPLINEDIT MOVE 2 -1.5 2 +3'],
  ['SPLINEDIT move 1 2 3 4', 'SPLINEDIT move 1 2 3 4'],
  ['SPLINEDIT ADD 1', 'SPLINEDIT ADD 1'],
  ['splinedit ADD 1 2 4', 'SPLINEDIT ADD 1 2 4'],
  ['SPLINEDIT ADD 1 2 4 5', 'SPLINEDIT ADD 1 2 4 5'],
  ['SPLINEDIT DELETE 2', 'SPLINEDIT DELETE 2'],
  ['SPLINEDIT CLOSE', 'SPLINEDIT CLOSE'],
  ['splinedit open', 'SPLINEDIT open'],
  ['SPLINEDIT REVERSE', 'SPLINEDIT REVERSE'],
  ['SPLINEDIT WEIGHT 2 2.5', 'SPLINEDIT WEIGHT 2 2.5'],
  ['SPLINEDIT weight 2 -1', 'SPLINEDIT weight 2 -1'],
  ['SPLINEDIT ELEVATE', 'SPLINEDIT ELEVATE'],
  ['SPLINEDIT ELEVATE 5', 'SPLINEDIT ELEVATE 5'],
  ['splinedit elevate 8', 'SPLINEDIT elevate 8'],
  ['SPLINEDIT ELEVATE 2', 'SPLINEDIT ELEVATE 2'],
  ['SPLINEDIT FIT', 'SPLINEDIT FIT'],
  ['SPLINEDIT fit join 1 2', 'SPLINEDIT fit join 1 2'],
];

const REFUSED = [
  'SPLINEDIT MOVE',
  'SPLINEDIT MOVE 2 4',
  'SPLINEDIT MOVE 2 4 2.5 1 2',
  'SPLINEDIT MOVE x 4 2.5',
  'SPLINEDIT MOVE -1 4 2.5',
  'SPLINEDIT MOVE 2 4 nan',
  'SPLINEDIT ADD',
  'SPLINEDIT ADD 1 2',
  'SPLINEDIT ADD x 2 4',
  'SPLINEDIT DELETE',
  'SPLINEDIT DELETE 1 2',
  'SPLINEDIT DELETE -1',
  'SPLINEDIT CLOSE 1',
  'SPLINEDIT OPEN x',
  'SPLINEDIT REVERSE 1',
  'SPLINEDIT WEIGHT 2',
  'SPLINEDIT WEIGHT 2 2.5 1',
  'SPLINEDIT WEIGHT 2 two',
  'SPLINEDIT ELEVATE 0',
  'SPLINEDIT ELEVATE 1',
  'SPLINEDIT ELEVATE 9',
  'SPLINEDIT ELEVATE 5 6',
  'SPLINEDIT ELEVATE -1',
  'SPLINEDIT ELEVATE x',
  'SPLINEDIT REFINE 1',
  'SPLINEDIT TANGENCY 1 2',
];

test('SPLINEDIT typed forms are admitted by their option grammar', () => {
  assert.equal(typeof ARGUMENT_COMMANDS.SPLINEDIT.parse, 'function');
  for (const [typed, expected] of ACCEPTED) {
    const admission = admitCommandText(typed, { status: loaded });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.command, expected, typed);
  }
  for (const typed of REFUSED) {
    const admission = admitCommandText(typed, { status: loaded });
    assert.equal(admission.kind, 'unsupported', typed);
    assert.equal(admission.reasonKey, 'command.unsupported', typed);
  }
});

test('bare SPLINEDIT stays an admitted document-scoped selector', () => {
  const admission = admitCommandText('SPLINEDIT', { status: loaded });
  assert.equal(admission.kind, 'admitted');
  assert.equal(admission.command, 'SPLINEDIT');
  const noDocument = admitCommandText('SPLINEDIT', {
    status: { ...loaded, documentLabel: null },
  });
  assert.equal(noDocument.kind, 'unavailable');
  assert.equal(noDocument.reasonKey, 'plot.no_document');
});

test('both catalogs describe the typed SPLINEDIT options in the existing hint key', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  assert.match(en['draw.kind.splinedit.hint'], /SPLINEDIT edits one selected SPLINE/);
  assert.match(en['draw.kind.splinedit.hint'], /MOVE <index> <x> <y> \[<z>\]/);
  assert.match(en['draw.kind.splinedit.hint'], /ELEVATE \[<new_degree>\] raises the spline degree exactly/);
  assert.match(en['draw.kind.splinedit.hint'], /FIT DATA edits are not available/);
  assert.match(zh['draw.kind.splinedit.hint'], /SPLINEDIT 通过键入选项编辑当前选中的单个 SPLINE/);
  assert.match(zh['draw.kind.splinedit.hint'], /MOVE <索引> <x> <y> \[<z>\]/);
  assert.match(zh['draw.kind.splinedit.hint'], /ELEVATE \[<新阶数>\] 精确提升样条阶数/);
  assert.match(zh['draw.kind.splinedit.hint'], /FIT DATA 编辑暂不可用/);
});
