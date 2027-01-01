// MLEADER multi-vertex interactive capture prompts and MLEADEREDIT vertex
// grammar (Round 61).
//
// The interactive tool is open-ended: the arrowhead first, further leader
// points (bends) whose last is the landing, then the annotation text. Once the
// two-point minimum is captured the host opens the text step, whose MLEADER copy
// names both "another leader point" and "type the text" — never the shared TEXT
// sentence, which would hide that more points are accepted.
import test from 'node:test';
import assert from 'node:assert/strict';
import { TOOL_READY_PROMPTS, TOOL_STEP_PROMPTS, toolStepPromptKey } from '../src/cad/cad.ts';
import { MLEADER_NEXT_OR_TEXT_PROMPT_KEY, TEXT_STEP_PROMPT_KEY } from '../src/tools/text.ts';
import { isMLeaderEditArgument } from '../src/commands/argument-mleader-grammar.ts';
import { readCatalog } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const ARROW = 'tool.prompt.mleader.arrow';
const LANDING = 'tool.prompt.mleader.landing';
const NEXT_OR_TEXT = 'tool.prompt.mleader.next_or_text';
const tool = (points, extra = {}) => ({ key: 'draw.mleader', points, ready: false, ...extra });

test('MLEADER keeps its two named leading picks and names the open-ended text step', () => {
  assert.equal(MLEADER_NEXT_OR_TEXT_PROMPT_KEY, NEXT_OR_TEXT);
  assert.deepEqual(TOOL_STEP_PROMPTS['draw.mleader'], [ARROW, LANDING]);
  assert.equal(TOOL_READY_PROMPTS['draw.mleader'], NEXT_OR_TEXT);
  // Before the two-point minimum the positional names still lead.
  assert.equal(toolStepPromptKey(tool(0)), ARROW);
  assert.equal(toolStepPromptKey(tool(1)), LANDING);
  // Past the minimum the text step is open; its copy names both remaining
  // actions for every captured count (3, 4 or more leader points).
  for (const points of [2, 3, 4, 9]) {
    assert.equal(
      toolStepPromptKey(tool(points, { awaiting_text: true, ready: true })),
      NEXT_OR_TEXT,
      `awaiting text with ${points} point(s)`,
    );
    // A race where `ready` is true before the text flag lands still names the
    // MLEADER ready copy, never the shared dimension sentence.
    assert.equal(toolStepPromptKey(tool(points, { ready: true })), NEXT_OR_TEXT);
  }
  assert.notEqual(NEXT_OR_TEXT, TEXT_STEP_PROMPT_KEY);
});

test('MLEADER open-ended copy is bilingual, user-facing and names both actions', () => {
  for (const catalog of [zh, en]) {
    const copy = catalog[NEXT_OR_TEXT];
    assert.equal(typeof copy, 'string');
    assert.ok(copy.trim().length > 0);
  }
  // The English copy says both what more clicks do and how the text finishes.
  assert.match(en[NEXT_OR_TEXT], /leader point/i);
  assert.match(en[NEXT_OR_TEXT], /annotation text/i);
  assert.match(en[NEXT_OR_TEXT], /Enter/i);
  // The Chinese copy names the leader point, the annotation text and Enter.
  assert.match(zh[NEXT_OR_TEXT], /引线点/);
  assert.match(zh[NEXT_OR_TEXT], /注释文字/);
  assert.match(zh[NEXT_OR_TEXT], /回车/);
  // No development wording leaks into user-visible copy.
  for (const copy of [zh[NEXT_OR_TEXT], en[NEXT_OR_TEXT]]) {
    assert.doesNotMatch(copy, /TODO|FIXME|not implemented|未实现|R\d\d|bends|typed/i);
  }
  // The older two-point copy remains present in both catalogs (nothing is
  // deleted); the active key is the open-ended one.
  for (const catalog of [zh, en]) {
    assert.equal(typeof catalog['tool.prompt.mleader.type_text'], 'string');
  }
});

test('MLEADEREDIT ADDVERTEX / REMOVEVERTEX mirror the host token shape', () => {
  // ADDVERTEX <line> <index> <x> <y>: both indices ASCII digits, signed
  // coordinate pair, exactly five tokens.
  assert.equal(isMLeaderEditArgument('ADDVERTEX 0 1 5 -2'), true);
  assert.equal(isMLeaderEditArgument('addvertex 2 3 1.5 2.5'), true);
  assert.equal(isMLeaderEditArgument('ADDVERTEX 12 34 +5 -2.5'), true);
  // REMOVEVERTEX <line> <index>: exactly three digit-only tokens.
  assert.equal(isMLeaderEditArgument('REMOVEVERTEX 0 1'), true);
  assert.equal(isMLeaderEditArgument('removevertex 12 34'), true);
  // The pre-existing whole-line options are untouched.
  assert.equal(isMLeaderEditArgument('ADD 1 2'), true);
  assert.equal(isMLeaderEditArgument('REMOVE 0'), true);
  // Malformed shapes stay outside the grammar; the host owns every semantic
  // refusal (range, endpoints, budget, degeneracy).
  for (const bad of [
    'ADDVERTEX 0 1 5',
    'ADDVERTEX 0 1 a b',
    'ADDVERTEX -1 0 1 2',
    'ADDVERTEX 0 1.5 1 2',
    'ADDVERTEX 0 1 1 2 3',
    'ADDVERTEX 0 1',
    'REMOVEVERTEX 0',
    'REMOVEVERTEX 0 1 2',
    'REMOVEVERTEX -1 2',
    'REMOVEVERTEX 0 1.5',
    'ADDPOINT 0 1 2',
    'REMOVEPOINT 0 1',
  ]) {
    assert.equal(isMLeaderEditArgument(bad), false, bad);
  }
});
