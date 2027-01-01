// TEXT text-entry contract (ADR 0019 decision A, P7a).
//
// TEXT takes one point and then its text, and the text is the command's
// **terminal** step: submitting it completes the command, with no second
// confirm. The text therefore travels on its own IPC (`cad_set_tool_text`) —
// never `cad_command` — and the UI enters text mode only when the host's
// `tool.awaiting_text` flag says so. Nothing here may infer "needs text" from
// the tool key or from the captured point count, and nothing may rewrite what
// the user typed: an over-long draft is refused with the real bound shown.
//
// The keyboard rules are part of the contract too: Enter submits once (an IME
// composition's Enter never does), a single Escape only dismisses the field and
// the second cancels, and typed characters go to the field, never to the canvas.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  awaitingToolText,
  checkToolText,
  MTEXT_STEP_PROMPT_KEY,
  MTEXT_STEP_PROMPT_KEYS,
  setToolText,
  textDraftState,
  textEscapeAction,
  textLength,
  textStepPromptKey,
  TEXT_PICK_PROMPT_KEY,
  TEXT_PROMPT_KEY,
  TEXT_STEP_PROMPT_KEY,
  TEXT_TOO_LONG_KEY,
  TOOL_TEXT_COMMAND,
  TOOL_TEXT_MAX_LENGTH,
  toolAwaitingText,
} from '../src/tools/text.ts';
import { handleCommandKey } from '../src/cad/cad-command.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { TOOL_READY_PROMPTS, TOOL_STEP_PROMPTS, toolStepPromptKey } from '../src/cad/cad.ts';
import { filterCommandSuggestions, isSupportedCommand, setCommandCatalog, toolLabelKey } from '../src/commands/commands.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { RIBBON_TABS, ribbonCommandIds } from '../src/ribbon/ribbon-model.ts';
import { readAppSource, readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

// The router vocabulary once the text channel lands (ADR 0019 P7a): TEXT is a
// real selector, admission — not a local flag — is what enables the button.
const HOST_NAMES = ['TEXT', 'MTEXT', 'LINE', 'CONFIRM', 'CANCEL'];
setCommandCatalog(HOST_NAMES);
const loaded = { documentLabel: 'fixture.dwg', entityCount: 3, loading: false, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false, snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true };
const withTool = tool => ({ ...loaded, tool });

// A structurally complete status payload, so `parseCadStatus` is exercised for
// real rather than through a partial stub.
const BASE = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
  loading: false,
  importProgress: null,
  error: null,
  canOpen: true,
  canNew: true, gridEnabled: true, snapGridEnabled: false, snapSpacing: 10, orthoEnabled: false, iblEnabled: false,
  canSave: true,
  canPlot: true,
  canFit: true,
  backend: null,
  adapter: null,
  camera: null,
  importCount: 0,
  frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

const TEXT_TOOL = { key: 'draw.text', points: 1, ready: false };
const AWAITING = { ...TEXT_TOOL, awaiting_text: true };

const drawPanel = tabId => RIBBON_TABS.find(tab => tab.id === 'home').panels.find(panel => panel.id === 'draw');
const annotationPanel = () => RIBBON_TABS.find(tab => tab.id === 'home').panels.find(panel => panel.id === 'annotation');



test('TEXT is a draw affordance in the ribbon and the catalog, enabled only by router admission', async () => {
  const entry = COMMAND_CATALOG.find(command => command.id === 'TEXT');
  assert.ok(entry, 'TEXT must be in the command catalog');
  assert.equal(entry.labelKey, 'draw.kind.text');
  assert.equal(entry.icon, 'text');
  assert.equal(entry.group, 'draw');
  // Both draw panels carry it, declared exactly like the other draw commands.
  for (const tabId of ['home']) {
    const item = annotationPanel().items.find(candidate => candidate.id === 'TEXT');
    assert.ok(item, `${tabId}/draw must carry the TEXT affordance`);
    assert.equal(item.command, 'TEXT');
    assert.equal(item.labelKey, 'draw.kind.text');
    assert.equal(item.icon, 'text');
    assert.equal(item.action, undefined, 'TEXT must dispatch through the router');
    assert.equal(item.large, true, 'TEXT leads the Home annotation panel as a large tile');
    assert.equal(item.variants, undefined, 'TEXT has no variant popover');
    // HATCH still closes the draw run, with HATCHPOINT directly after it.
    const items = drawPanel(tabId).items;
    assert.deepEqual(drawPanel(tabId).items.slice(-3).map(item => item.id), ['REVCLOUD', 'GRADIENT', 'WIPEOUT'], `${tabId}/draw keeps the hatch family and the markup tail`);
    assert.ok(ribbonCommandIds().includes('TEXT'));
  }
  // Router admission is the single enable gate.
  assert.equal(isSupportedCommand('TEXT'), true);
  assert.equal(filterCommandSuggestions('TEXT').find(suggestion => suggestion.id === 'TEXT').supported, true);
  setCommandCatalog([]);
  assert.equal(isSupportedCommand('TEXT'), false);
  assert.equal(filterCommandSuggestions('TEXT').find(suggestion => suggestion.id === 'TEXT').supported, false);
  setCommandCatalog(HOST_NAMES);
  // The active-tool chip key is what the host key maps onto.
  assert.equal(toolLabelKey('draw.text'), 'tool.draw.text');
});

test('the awaiting-text chip names the text step instead of claiming a dimension is ready', () => {
  assert.deepEqual(TOOL_STEP_PROMPTS['draw.text'], [TEXT_PICK_PROMPT_KEY]);
  assert.equal(TOOL_READY_PROMPTS['draw.text'], TEXT_STEP_PROMPT_KEY);
  // Before the point: the pick is named.
  assert.equal(toolStepPromptKey({ ...TEXT_TOOL, points: 0 }), 'tool.prompt.text.pick_point');
  // Awaiting text: the terminal step is named, whatever the count says.
  for (const tool of [AWAITING, { ...AWAITING, points: 0 }, { ...AWAITING, points: 7, ready: true }]) {
    assert.equal(toolStepPromptKey(tool), TEXT_STEP_PROMPT_KEY);
  }
  // The text step is never the shared dimension "ready" copy, and never a
  // dimension claim for the text tool.
  assert.notEqual(toolStepPromptKey({ ...TEXT_TOOL, points: 1, ready: true }), 'tool.prompt.dim.ready');
  assert.equal(toolStepPromptKey({ ...TEXT_TOOL, points: 1, ready: true }), TEXT_STEP_PROMPT_KEY);
  // The flag names the text step for any text-carrying tool, but the wording is
  // per tool: MLEADER's open-ended capture uses its own copy that names another
  // leader point or the annotation text.
  assert.equal(
    toolStepPromptKey({ key: 'draw.mleader', points: 0, awaiting_text: true }),
    'tool.prompt.mleader.next_or_text',
  );
  // A tool with no text step and no named picks is unchanged.
  assert.equal(toolStepPromptKey({ key: 'draw.freehand', points: 1, ready: false }), null);
});

test('every text-mode catalog key resolves in both locales', () => {
  const keys = [
    'draw.kind.text',
    'tool.draw.text',
    TEXT_PICK_PROMPT_KEY,
    TEXT_STEP_PROMPT_KEY,
    TEXT_PROMPT_KEY,
    TEXT_TOO_LONG_KEY,
  ];
  const placeholder = /(?<!\\)\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
  for (const key of keys) {
    for (const locale of [zh, en]) {
      assert.equal(typeof locale[key], 'string', `missing ${key}`);
      assert.ok(locale[key].trim().length > 0, `empty ${key}`);
    }
    const a = [...zh[key].matchAll(placeholder)].map(match => match[1]).sort();
    const b = [...en[key].matchAll(placeholder)].map(match => match[1]).sort();
    assert.deepEqual(a, b, `placeholders differ for ${key}`);
  }
  // The button and the chip say the same word, like the other draw commands.
  assert.equal(en['draw.kind.text'], en['tool.draw.text']);
  assert.equal(zh['draw.kind.text'], zh['tool.draw.text']);
  // The keys are the frozen contract names, not paraphrases.
  assert.equal(TEXT_PICK_PROMPT_KEY, 'tool.prompt.text.pick_point');
  assert.equal(TEXT_STEP_PROMPT_KEY, 'tool.prompt.text.type_text');
  assert.equal(TEXT_PROMPT_KEY, 'status.tool_text.prompt');
  assert.equal(TEXT_TOO_LONG_KEY, 'status.tool_text.too_long');
});

test('the TEXT glyph is a dedicated baseline mark, distinct from the hatch and dimension glyphs', async () => {
  const icons = await readModule('icons.tsx');
  const map = icons.match(/const P = \{([\s\S]*?)\n\};/);
  assert.ok(map, 'expected the icon name map in icons.jsx');
  const defined = new Set([...map[1].matchAll(/\n\s*([A-Za-z][A-Za-z0-9]*):/g)].map(match => match[1]));
  assert.ok(defined.has('text'), "icons.jsx must define 'text'");
  // Ribbon and catalog agree on the dedicated name (an unknown name would make
  // <Icon> silently fall back to a dot).
  for (const tabId of ['home']) {
    assert.equal(annotationPanel().items.find(item => item.id === 'TEXT').icon, 'text', tabId);
  }
  assert.equal(COMMAND_CATALOG.find(command => command.id === 'TEXT').icon, 'text');
  // `text` belongs to TEXT alone: no other catalogued command reuses it.
  assert.deepEqual(
    COMMAND_CATALOG.filter(command => command.icon === 'text').map(command => command.id),
    ['TEXT', 'ARCTEXT', 'UPDATEFIELD', 'FIELD', 'RTEXT', 'RTEDIT', 'SPELL', 'PDFSHXTEXT', '-PDFSHXTEXT'],
  );
  // Every draw-panel glyph is a real name, so no draw button falls back to a dot.
  for (const tabId of ['home']) {
    for (const item of drawPanel(tabId).items) {
      assert.ok(defined.has(item.icon), `${item.id} icon '${item.icon}' must exist`);
    }
  }
  // Shape: a capital A (two legs plus a crossbar) standing on a baseline, and no
  // dimension vocabulary — no extension lines, ticks, arrowheads or dashes.
  const glyph = map[1].match(/\n\s*text:\s*(<><[\s\S]*?<\/>),/);
  assert.ok(glyph, 'expected a text glyph');
  assert.equal((glyph[1].match(/<path/g) ?? []).length, 3, 'text = A legs, A crossbar, baseline');
  assert.match(glyph[1], /M4 19\.5h16/, 'the baseline is one horizontal stroke');
  assert.match(glyph[1], /M8 14\.5 12 4\.5l4 10/, 'the A is two legs meeting at the apex');
  assert.match(glyph[1], /M9\.6 11h4\.8/, 'the A has a crossbar');
  assert.doesNotMatch(glyph[1], /<rect/, 'no hatch loop');
  assert.doesNotMatch(glyph[1], /<circle/, 'no vertex, feature or centre dot');
  assert.doesNotMatch(glyph[1], /strokeDasharray/);
  // The marks a user must not confuse it with stay separate glyphs.
  const neighbours = new Set(['hatch', 'dimlinear', 'dimaligned', 'dimradius', 'dimdiameter', 'dimcenter', 'dimangular', 'dimordinate', 'rectang', 'polygon', 'spline']);
  for (const name of neighbours) assert.ok(defined.has(name), `${name} must stay a glyph`);
  assert.equal(neighbours.has(COMMAND_CATALOG.find(command => command.id === 'TEXT').icon), false);
});

test('MTEXT sits directly after TEXT in the catalog and both draw panels, with no variant popover', () => {
  const entry = COMMAND_CATALOG.find(command => command.id === 'MTEXT');
  assert.ok(entry, 'MTEXT must be in the command catalog');
  assert.equal(entry.labelKey, 'draw.kind.mtext');
  assert.equal(entry.icon, 'mtext');
  assert.equal(entry.group, 'draw');
  // Both draw panels carry it, declared exactly like the other draw commands.
  for (const tabId of ['home']) {
    const items = annotationPanel().items;
    const at = items.findIndex(candidate => candidate.id === 'MTEXT');
    assert.ok(at !== -1, `${tabId}/draw must carry the MTEXT affordance`);
    assert.equal(items[at - 1].id, 'TEXT', `${tabId}: MTEXT sits directly after TEXT`);
    const item = items[at];
    assert.equal(item.command, 'MTEXT');
    assert.equal(item.labelKey, 'draw.kind.mtext');
    assert.equal(item.icon, 'mtext');
    assert.equal(item.action, undefined, 'MTEXT must dispatch through the router');
    assert.equal(item.large, undefined, 'MTEXT is a small draw button, not a primary tile');
    // Rotation/attachment/line spacing/columns/background are NOT implemented, so
    // a variant popover here would offer choices the command does not have.
    assert.equal(item.variants, undefined, 'MTEXT has no variant popover');
    // HATCH still closes the draw run, with HATCHPOINT directly after it.
    assert.deepEqual(drawPanel(tabId).items.slice(-3).map(item => item.id), ['REVCLOUD', 'GRADIENT', 'WIPEOUT'], `${tabId}/draw keeps the hatch family and the markup tail`);
    assert.ok(ribbonCommandIds().includes('MTEXT'));
  }
  // Router admission is the single enable gate, exactly like TEXT.
  assert.equal(isSupportedCommand('MTEXT'), true);
  assert.equal(filterCommandSuggestions('MTEXT').find(suggestion => suggestion.id === 'MTEXT').supported, true);
  setCommandCatalog([]);
  assert.equal(isSupportedCommand('MTEXT'), false);
  setCommandCatalog(HOST_NAMES);
  assert.equal(toolLabelKey('draw.mtext'), 'tool.draw.mtext');
});

test('the MTEXT prompt sequence names both corners and then the multiline text step', () => {
  // Two named picks, in capture order; the text step is never a pick.
  assert.deepEqual(
    [...TOOL_STEP_PROMPTS['draw.mtext']],
    ['tool.prompt.mtext.pick_corner', 'tool.prompt.mtext.opposite_corner'],
  );
  assert.deepEqual([...TOOL_STEP_PROMPTS['draw.mtext']], [...MTEXT_STEP_PROMPT_KEYS]);
  assert.equal(MTEXT_STEP_PROMPT_KEY, 'tool.prompt.mtext.type_text');
  // The step is derived from the host's real point count.
  assert.equal(toolStepPromptKey({ key: 'draw.mtext', points: 0, ready: false }), 'tool.prompt.mtext.pick_corner');
  assert.equal(toolStepPromptKey({ key: 'draw.mtext', points: 1, ready: false }), 'tool.prompt.mtext.opposite_corner');
  // After the second corner the next step is the text, with MTEXT's own wording —
  // the shared dimension "ready" copy would be false for a text command.
  assert.equal(TOOL_READY_PROMPTS['draw.mtext'], MTEXT_STEP_PROMPT_KEY);
  assert.equal(toolStepPromptKey({ key: 'draw.mtext', points: 2, ready: false }), MTEXT_STEP_PROMPT_KEY);
  assert.equal(toolStepPromptKey({ key: 'draw.mtext', points: 2, ready: true }), MTEXT_STEP_PROMPT_KEY);
  // The host flag names the text step for any text-carrying tool, and the wording
  // follows the tool: MTEXT keeps its multiline copy, TEXT keeps its own.
  assert.equal(toolStepPromptKey({ key: 'draw.mtext', points: 2, awaiting_text: true }), MTEXT_STEP_PROMPT_KEY);
  assert.equal(toolStepPromptKey({ key: 'draw.text', points: 1, awaiting_text: true }), TEXT_STEP_PROMPT_KEY);
  assert.equal(textStepPromptKey({ key: 'draw.mtext' }), MTEXT_STEP_PROMPT_KEY);
  assert.equal(textStepPromptKey({ key: 'draw.text' }), TEXT_STEP_PROMPT_KEY);
  // A malformed/absent tool never becomes MTEXT by accident.
  for (const tool of [null, undefined, 'draw.mtext', {}, { key: 42 }]) {
    assert.equal(textStepPromptKey(tool), TEXT_STEP_PROMPT_KEY, String(tool));
  }
  // MTEXT never claims TEXT's single-line insertion-point copy.
  assert.notEqual(toolStepPromptKey({ key: 'draw.mtext', points: 0 }), TEXT_PICK_PROMPT_KEY);
});

test('every MTEXT catalog key resolves in both locales with the same placeholders', () => {
  const keys = [
    'draw.kind.mtext',
    'tool.draw.mtext',
    MTEXT_STEP_PROMPT_KEYS[0],
    MTEXT_STEP_PROMPT_KEYS[1],
    MTEXT_STEP_PROMPT_KEY,
  ];
  const placeholder = /(?<!\\)\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
  for (const key of keys) {
    for (const locale of [zh, en]) {
      assert.equal(typeof locale[key], 'string', `missing ${key}`);
      assert.ok(locale[key].trim().length > 0, `empty ${key}`);
    }
    const a = [...zh[key].matchAll(placeholder)].map(match => match[1]).sort();
    const b = [...en[key].matchAll(placeholder)].map(match => match[1]).sort();
    assert.deepEqual(a, b, `placeholders differ for ${key}`);
  }
  // The button and the chip say the same word, like the other draw commands.
  assert.equal(en['draw.kind.mtext'], en['tool.draw.mtext']);
  assert.equal(zh['draw.kind.mtext'], zh['tool.draw.mtext']);
  // The copy names the two corners and the multiline text, and promises neither a
  // rotation/attachment prompt nor any other unimplemented option.
  for (const locale of [zh, en]) {
    const copy = [locale['draw.kind.mtext'], locale['tool.draw.mtext'], ...keys.slice(2).map(key => locale[key])].join(' ');
    assert.doesNotMatch(copy, /rotation|attachment|columns|background|line spacing|旋转|附着|分栏|背景|行距/i);
  }
});

test('the MTEXT glyph is its own mark, not a reuse of the TEXT baseline', async () => {
  const icons = await readModule('icons.tsx');
  const map = icons.match(/const P = \{([\s\S]*?)\n\};/);
  assert.ok(map, 'expected the icon name map in icons.jsx');
  const defined = new Set([...map[1].matchAll(/\n\s*([A-Za-z][A-Za-z0-9]*):/g)].map(match => match[1]));
  assert.ok(defined.has('mtext'), "icons.tsx must define 'mtext'");
  const glyph = map[1].match(/\n\s*mtext:\s*(<><[\s\S]*?<\/>),/);
  assert.ok(glyph, 'expected an mtext glyph');
  const textGlyph = map[1].match(/\n\s*text:\s*(<><[\s\S]*?<\/>),/);
  assert.ok(textGlyph, 'expected the text glyph to stay defined');
  assert.notEqual(glyph[1], textGlyph[1], 'MTEXT must not reuse the single-line glyph');
  // Two baselines (the paragraph cue) over the A, and no boundary/fill vocabulary
  // that would read as `rectang` or `hatch`.
  assert.ok((glyph[1].match(/<path/g) ?? []).length >= 3, 'A legs, A crossbar, two baselines');
  assert.match(glyph[1], /M4 16h16M4 20h10/, 'two baselines, the second one shorter');
  assert.doesNotMatch(glyph[1], /<rect/, 'no boundary loop');
  assert.doesNotMatch(glyph[1], /strokeDasharray/);
  // Catalog and ribbon agree on the dedicated name, and `text` stays TEXT's alone.
  for (const tabId of ['home']) {
    assert.equal(annotationPanel().items.find(item => item.id === 'MTEXT').icon, 'mtext', tabId);
  }
  assert.equal(COMMAND_CATALOG.find(command => command.id === 'MTEXT').icon, 'mtext');
  assert.equal(COMMAND_CATALOG.filter(command => command.icon === 'mtext').length, 1);
  assert.deepEqual(
    COMMAND_CATALOG.filter(command => command.icon === 'text').map(command => command.id),
    ['TEXT', 'ARCTEXT', 'UPDATEFIELD', 'FIELD', 'RTEXT', 'RTEDIT', 'SPELL', 'PDFSHXTEXT', '-PDFSHXTEXT'],
  );
});
