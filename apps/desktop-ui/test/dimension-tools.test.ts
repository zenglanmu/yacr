// Dimension-tool surface contract (ADR 0017 P5c): DIMLINEAR/DIMALIGNED are
// three-pick captures (two extension-line origins, then the dimension-line
// location). The status-bar tool chip names the next expected pick, derived from
// the host's real `tool.key` + captured count — never a local mirror and never a
// fabricated step. Every user-visible string comes from the shared catalogs.
import test from 'node:test';
import assert from 'node:assert/strict';
import { TOOL_STEP_PROMPTS, toolStepPromptKey } from '../src/cad/cad.ts';
import { readCatalog, readCss, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const DIMENSION_TOOLS = ['draw.dimlinear', 'draw.dimaligned'];
const SHARED_KEYS = ['tool.prompt.dim.origin_first', 'tool.prompt.dim.origin_second'];

test('the step prompt names each dimension pick from the captured count', () => {
  // Two extension-line origins, then the dimension-line location.
  for (const key of DIMENSION_TOOLS) {
    assert.equal(toolStepPromptKey({ key, points: 0 }), 'tool.prompt.dim.origin_first');
    assert.equal(toolStepPromptKey({ key, points: 1 }), 'tool.prompt.dim.origin_second');
    assert.equal(toolStepPromptKey({ key, points: 2 }), TOOL_STEP_PROMPTS[key][2]);
  }
  // DIMLINEAR's location pick also decides horizontal vs vertical; DIMALIGNED's
  // location does not, so the two location prompts are deliberately different.
  assert.equal(TOOL_STEP_PROMPTS['draw.dimlinear'][2], 'tool.prompt.dim.location_linear');
  assert.equal(TOOL_STEP_PROMPTS['draw.dimaligned'][2], 'tool.prompt.dim.location_aligned');
  assert.notEqual(TOOL_STEP_PROMPTS['draw.dimlinear'][2], TOOL_STEP_PROMPTS['draw.dimaligned'][2]);
  // The two origins are shared copy: both tools ask for the same first/second.
  for (const key of DIMENSION_TOOLS) {
    assert.deepEqual(TOOL_STEP_PROMPTS[key].slice(0, 2), SHARED_KEYS);
  }
});

test('a ready dimension capture names the confirm step, never a stale pick', () => {
  for (const key of DIMENSION_TOOLS) {
    assert.equal(toolStepPromptKey({ key, points: 3 }), 'tool.prompt.dim.ready');
    // An out-of-range count can only mean a ready capture (exact arity of three).
    assert.equal(toolStepPromptKey({ key, points: 9 }), 'tool.prompt.dim.ready');
  }
});

test('tools with no named steps render no prompt at all', () => {
  for (const key of ['draw.freehand', 'draw.donut', 'draw.solid', 'draw.move', 'measure.distance']) {
    assert.equal(toolStepPromptKey({ key, points: 1 }), null, key);
  }
  // No tool, a non-object, or a missing key yields nothing (never a guess).
  for (const tool of [null, undefined, {}, { key: 7 }, 'draw.dimlinear']) {
    assert.equal(toolStepPromptKey(tool), null);
  }
  // A missing or malformed count is read as "no points yet", not a later step.
  assert.equal(toolStepPromptKey({ key: 'draw.dimlinear' }), 'tool.prompt.dim.origin_first');
  assert.equal(toolStepPromptKey({ key: 'draw.dimlinear', points: '2' }), 'tool.prompt.dim.origin_first');
  assert.equal(toolStepPromptKey({ key: 'draw.dimlinear', points: -1 }), 'tool.prompt.dim.origin_first');
});

test('every step-prompt key exists in both catalogs with real copy', () => {
  const keys = [
    ...SHARED_KEYS,
    'tool.prompt.dim.location_linear',
    'tool.prompt.dim.location_aligned',
    'tool.prompt.dim.ready',
  ];
  for (const key of keys) {
    for (const locale of [zh, en]) {
      assert.equal(typeof locale[key], 'string', `missing ${key}`);
      assert.ok(locale[key].trim().length > 0, `empty ${key}`);
    }
  }
  // The linear location prompt tells the user the pick sets the direction; the
  // aligned one does not make that claim.
  assert.match(en['tool.prompt.dim.location_linear'], /horizontal or vertical/i);
  assert.doesNotMatch(en['tool.prompt.dim.location_aligned'], /horizontal or vertical/i);
  assert.match(zh['tool.prompt.dim.location_linear'], /水平/);
});

test('the command window prompt row carries the step prompt, not the status bar', async () => {
  const controller = await readModule('commands/use-command-line.ts');
  const desktop = await readModule('components/CommandLine.tsx');
  const statusbar = await readModule('components/StatusBar.tsx');
  // Derived from the real active tool, never a local mirror, and localized once
  // in the shared controller.
  assert.ok(controller.includes('const toolStepKey = toolStepPromptKey(tool, shell.status?.selection);'));
  assert.ok(controller.includes('promptLine,'));
  assert.ok(controller.includes('t(toolStepKey)'));
  // The full sentence is the command window's row; the status bar keeps only the
  // tool identity and count (the sentence survives in its `title`).
  assert.ok(desktop.includes('className="commandline__prompt-row"'));
  assert.ok(desktop.includes('data-tool-prompt=""'));
  assert.ok(desktop.includes('{line.promptLine}'));
  assert.equal(statusbar.includes('className="statusbar__tool-step"'), false);
  assert.ok(statusbar.includes('className="statusbar__tool"'));
  assert.ok(statusbar.includes('t(toolStepKey)'), 'the prompt stays available on hover');
});

test('the prompt row wraps to two lines and clamps instead of reflowing the shell', async () => {
  const css = await readCss();
  const row = css.match(/\.commandline__prompt-row\s*\{([^}]*)\}/);
  assert.ok(row, 'expected a .commandline__prompt-row rule');
  assert.match(row[1], /white-space:\s*normal/);
  assert.match(row[1], /overflow-wrap:\s*anywhere/);
  const text = css.match(/\.commandline__prompt-text\s*\{([^}]*)\}/);
  assert.ok(text, 'expected a .commandline__prompt-text rule');
  assert.match(text[1], /-webkit-line-clamp:\s*2/);
  assert.match(text[1], /max-height:/);
  assert.match(text[1], /overflow:\s*hidden/);
});
