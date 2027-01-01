// Round 61: multi-edge FILLETEDGE / CHAMFEREDGE prompts and hint copy.
//
// The capture accepts one or more edge picks (up to 32) and Enter applies the
// whole ordered list as one transaction. The positional table has exactly one
// entry (the first pick), after which the tool reports ready **and still
// accepts more picks**; the ready copy is therefore the one that must say
// "pick another edge or press Enter". No new catalog key was added: the six
// existing prompt/hint keys keep their ids and only their text changed.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  TOOL_READY_PROMPTS,
  TOOL_STEP_PROMPTS,
  toolStepPromptKey,
} from '../src/cad/cad.ts';
import { readCatalog } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const EDGE_TOOLS = [
  ['draw.chamferedge', 'tool.prompt.chamferedge'],
  ['draw.filletedge', 'tool.prompt.filletedge'],
];
const HINTS = ['draw.kind.chamferedge.hint', 'draw.kind.filletedge.hint'];

test('edge tools keep one positional pick step and a ready copy that invites more picks', () => {
  for (const [toolKey, prefix] of EDGE_TOOLS) {
    assert.deepEqual(
      TOOL_STEP_PROMPTS[toolKey],
      [`${prefix}.pick_edge`],
      `${toolKey} names only its first edge pick`,
    );
    assert.equal(
      TOOL_READY_PROMPTS[toolKey],
      `${prefix}.ready`,
      `${toolKey} has its own ready sentence`,
    );
    // No pick yet: the first-pick prompt.
    assert.equal(
      toolStepPromptKey({ key: toolKey, points: 0, ready: false }),
      `${prefix}.pick_edge`,
      `${toolKey} starts with its pick prompt`,
    );
    // One or more picks: the ready sentence. The open-ended capture still
    // accepts further picks, so this sentence must say "pick another edge".
    for (const points of [1, 2, 32]) {
      assert.equal(
        toolStepPromptKey({ key: toolKey, points, ready: true }),
        `${prefix}.ready`,
        `${toolKey} with ${points} picks stays on its ready copy`,
      );
    }
  }
  for (const [loc, cat] of [['en', en], ['zh-CN', zh]]) {
    for (const [, prefix] of EDGE_TOOLS) {
      const ready = cat[`${prefix}.ready`];
      assert.match(ready, /Enter|回车/, `${loc} ${prefix}.ready names Enter`);
      assert.match(
        ready,
        /another edge|more edges|继续拾取更多边/,
        `${loc} ${prefix}.ready says more edges may be picked`,
      );
    }
  }
});

test('edge hints state the multi-edge contract and no longer promise one edge per run', () => {
  for (const key of HINTS) {
    for (const [loc, cat] of [['en', en], ['zh-CN', zh]]) {
      const text = cat[key];
      assert.match(text, /32/, `${loc} ${key} names the 32-edge budget`);
    }
    assert.match(en[key], /in pick order/, `${key} names pick order`);
    assert.match(en[key], /one transaction/, `${key} names one transaction`);
    assert.match(en[key], /one undo entry/, `${key} names one undo entry`);
    assert.match(en[key], /nothing is written/, `${key} names the all-or-nothing rule`);
    assert.match(zh[key], /按拾取顺序/, `${key} names pick order`);
    assert.match(zh[key], /一步撤销/, `${key} names one undo entry`);
    assert.match(zh[key], /不修改实体/, `${key} names the all-or-nothing rule`);
    assert.doesNotMatch(en[key], /one edge per run/i, `${key} no longer claims one edge`);
    assert.doesNotMatch(zh[key], /每次只倒一条边/, `${key} no longer claims one edge`);
  }
});
