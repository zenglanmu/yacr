// The command-window prompt row: the full prompt above the command field, not a
// clipped status-bar chip (AutoCAD's status bar carries coordinates and drawing
// aids; its command window carries the prompt). These assertions pin the split:
// the status bar keeps tool identity/progress, the command row and the
// near-cursor dynamic input receive the whole sentence.
import test from 'node:test';
import assert from 'node:assert/strict';
import { toolStepPromptKey } from '../src/cad/cad.ts';
import { readCatalog, readCss, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

test('CIRCLE and HATCH expose their full prompt through the shared resolver', () => {
  // The two cases the status bar used to clip: CIRCLE's circle options and
  // HATCH's boundary rule. Both are real catalog strings, not local literals.
  const circle = toolStepPromptKey({ key: 'draw.circle', points: 0, ready: false });
  const hatch = toolStepPromptKey({ key: 'draw.hatch', points: 0, ready: false });
  const polyline = toolStepPromptKey({ key: 'draw.polyline', points: 1, ready: true });
  assert.equal(circle, 'tool.prompt.circle.center');
  assert.equal(hatch, 'tool.prompt.hatch.select_boundary');
  assert.equal(polyline, 'tool.prompt.polyline.next');
  for (const key of [circle, hatch]) {
    for (const locale of [zh, en]) {
      assert.equal(typeof locale[key], 'string', `missing ${key}`);
      assert.ok(locale[key].length > 24, `${key} must be long enough to need a prompt row`);
    }
  }
  for (const locale of [zh, en]) assert.ok(locale[polyline].length > 0);
  // The English CIRCLE prompt keeps the bracketed options a one-line chip loses.
  assert.match(en[circle], /\[.*3P.*2P.*Ttr.*\]/);
});

test('the controller composes one full prompt line for plugin, text and tool steps', async () => {
  const hook = await readModule('commands/use-command-line.ts');
  // Plugin prompts own the line first; the terminal text step next; the active
  // tool's named step last. Only the tool key is derived from the host status.
  assert.match(hook, /const promptLine = promptMode\s*\?/);
  assert.ok(hook.includes('prompt?.message'));
  assert.ok(hook.includes('t(TEXT_STEP_PROMPT_KEY)'));
  assert.ok(hook.includes('const toolStepKey = toolStepPromptKey(tool, shell.status?.selection);'));
  assert.ok(hook.includes('t(toolStepKey)'));
  // HATCH's *Pick points* capture appends its real captured count as its own
  // sentence (the shared prompt keys stay parameter-free for the status bar's
  // hover title, which calls the same resolver without parameters).
  assert.ok(hook.includes('hatchPickCapturedPoints(tool)'));
  assert.ok(hook.includes('HATCHPICK_CAPTURED_POINTS_KEY'));
  // It is published on the shared controller so both presentations read it.
  assert.ok(hook.includes('promptLine,'));
});

test('the command row renders the whole sentence and the status bar does not', async () => {
  const desktop = await readModule('components/CommandLine.tsx');
  const statusbar = await readModule('components/StatusBar.tsx');
  const dynamic = await readModule('components/DynamicInput.tsx');
  // The one full-prompt surface in the docked command line.
  assert.ok(desktop.includes('className="commandline__prompt-row"'));
  assert.ok(desktop.includes('data-tool-prompt=""'));
  assert.ok(desktop.includes('{line.promptLine}'));
  // The status bar no longer draws the sentence: identity + progress only, with
  // the same sentence left in `title` for hover.
  assert.equal(statusbar.includes('className="statusbar__tool-step"'), false);
  assert.ok(statusbar.includes('const toolStepKey = tool ? toolStepPromptKey(tool, shell.status?.selection) : null;'));
  assert.ok(statusbar.includes('t(toolStepKey)'));
  assert.ok(statusbar.includes('title={toolTitle}'));
  // Dynamic input still repeats the active prompt at the cursor.
  assert.ok(dynamic.includes('toolStepPromptKey(tool, shell.status?.selection)'));
});

test('the prompt row is two lines, wraps, and never becomes a status-bar chip', async () => {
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
  // The old status-bar step chip is gone, including its narrow-window hiding.
  assert.equal(css.includes('.statusbar__tool-step'), false);
});
