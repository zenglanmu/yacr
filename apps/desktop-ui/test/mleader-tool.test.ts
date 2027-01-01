// MLEADER user-facing surface contract (ADR 0019 decision F.2, P7c; open-ended
// multi-vertex capture R61).
//
// MLEADER captures an open-ended free-point run — the **arrowhead position**
// first, then any number of further leader points (the last one is the
// **landing point**, the middle ones are bends) — and then the *same* terminal
// text step `TEXT` uses (`cad_set_tool_text`, 1024 characters, no prefill, Enter
// submits, two-step Escape, IME never submits). The two-point arrow→landing
// capture is still the default and keeps the legacy leader. The command has
// **no `Options` sub-prompt** (leader type / content type / max points /
// angular constraint), so nothing in this chrome may offer or imply one: no
// variant popover, no typed tool parameter, no extra pick control.
//
// Nothing here infers a step from the tool key: the text mode is the host's
// `awaiting_text` flag alone, and the leading pick prompts come from the real
// captured count. Every user-visible string is a catalog key.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  TEXT_STEP_PROMPT_KEY,
  awaitingToolText,
  checkToolText,
  setToolText,
  textEscapeAction,
  toolTextPrefill,
} from '../src/tools/text.ts';
import { toolParameterViews } from '../src/tools/tool-parameters.ts';
import { TOOL_PARAMETER_SPECS, TOOL_PARAMETERS } from '../src/tools/tool-parameter-specs.ts';
import { TOOL_READY_PROMPTS, TOOL_STEP_PROMPTS, toolStepPromptKey } from '../src/cad/cad.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import {
  admitCommandText,
  filterCommandSuggestions,
  isSupportedCommand,
  setCommandCatalog,
  toolLabelKey,
} from '../src/commands/commands.ts';
import {
  CAPABILITY_GATES,
  GESTURE_ONLY_COMMANDS,
} from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { RIBBON_TABS, ribbonCommandIds } from '../src/ribbon/ribbon-model.ts';
import { readAppSource, readCatalog, readModule, readShellSource } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

// The router's real vocabulary once P7c lands. Admission — not a local flag — is
// what enables the button.
const HOST_NAMES = ['MLEADER', 'TEXT', 'CONFIRM', 'CANCEL'];
setCommandCatalog(HOST_NAMES);

const loaded = { documentLabel: 'fixture.dwg', entityCount: 3, loading: false, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false, snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true };
const withTool = tool => ({ ...loaded, tool });

// A structurally complete status payload, so `parseCadStatus` is exercised for
// real instead of through a partial stub.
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

// The frozen surface names, written out here so a rename cannot pass silently.
const MLEADER = Object.freeze({
  id: 'MLEADER',
  labelKey: 'draw.kind.mleader',
  icon: 'mleader',
  toolKey: 'draw.mleader',
  toolLabelKey: 'tool.draw.mleader',
  arrow: 'tool.prompt.mleader.arrow',
  landing: 'tool.prompt.mleader.landing',
  // Open-ended: once the two-point minimum is captured the host opens the text
  // step, and its copy names both "another leader point" and "type the text".
  text: 'tool.prompt.mleader.next_or_text',
});

// The three steps, in order: two picks and the terminal text.
const TOOL = points => ({ key: MLEADER.toolKey, points, ready: false });
const AWAITING = points => ({ ...TOOL(points), awaiting_text: true });

const drawPanel = tabId => RIBBON_TABS.find(tab => tab.id === 'home').panels.find(panel => panel.id === 'draw');

test('MLEADER sits in the Home Annotation panel and the Annotate Leader panel, with no variant popover', () => {
  const home = RIBBON_TABS.find(tab => tab.id === 'home');
  const annotation = home.panels.find(panel => panel.id === 'annotation');
  const ids = annotation.items.map(item => item.id);
  const at = ids.indexOf(MLEADER.id);
  assert.ok(at !== -1, 'home/annotation must carry the MLEADER affordance');
  // Home > Annotation keeps the compact reference set: TEXT, MTEXT, a dimension
  // tile, the leader and a table. MLEADER follows the dimension tile.
  assert.equal(ids[at - 1], 'DIMLINEAR', 'MLEADER follows the dimension tile');
  assert.equal(ids[at + 1], 'TABLE', 'MLEADER precedes the table tile');
  assert.equal(annotation.items.filter(item => item.id === MLEADER.id).length, 1, 'one MLEADER button');
  const item = annotation.items[at];
  assert.equal(item.command, MLEADER.id);
  assert.equal(item.labelKey, MLEADER.labelKey);
  assert.equal(item.icon, MLEADER.icon);
  assert.equal(item.action, undefined, 'MLEADER must dispatch through the router');
  assert.equal(item.large, undefined, 'the Home tile is a small button');
  assert.equal(item.variants, undefined, 'MLEADER has no variant popover');

  const annotate = RIBBON_TABS.find(tab => tab.id === 'annotate');
  const leader = annotate.panels.find(panel => panel.id === 'leader');
  // The reference Leaders panel leads with its multileader-style control; this
  // build has no leader-style list, so the real `MLEADERSTYLE` manager button
  // follows the Multileader tile instead of an invented drop-down.
  assert.deepEqual(leader.items.map(entry => entry.id), [MLEADER.id, 'MLEADERSTYLE']);
  assert.equal(leader.items[0].large, true, 'the Annotate Leader tile is the primary one');

  // No other panel smuggles the command in.
  for (const tab of RIBBON_TABS) {
    for (const panel of tab.panels) {
      if (panel.id === 'annotation' || panel.id === 'leader') continue;
      assert.equal(panel.items.some(entry => entry.command === MLEADER.id), false, `${tab.id}/${panel.id}`);
    }
  }
  assert.ok(ribbonCommandIds().includes(MLEADER.id));
});

test('MLEADER is a catalogued draw command enabled only by router admission', () => {
  const entry = COMMAND_CATALOG.find(command => command.id === MLEADER.id);
  assert.ok(entry, 'MLEADER must be in the command catalog');
  assert.equal(entry.labelKey, MLEADER.labelKey);
  assert.equal(entry.icon, MLEADER.icon);
  assert.equal(entry.group, 'draw');
  assert.equal(entry.variants, undefined, 'the listing must not imply variants either');
  // The listing keeps the draw family contiguous: TEXT, MTEXT, SCALETEXT, MLEADER, HATCH.
  const order = COMMAND_CATALOG.map(command => command.id);
  assert.equal(order.indexOf(MLEADER.id), order.indexOf('TEXT') + 3);
  assert.equal(order.indexOf(MLEADER.id), order.indexOf('SCALETEXT') + 1);
  assert.equal(order.indexOf(MLEADER.id), order.indexOf('HATCH') - 1);

  // Router admission is the single gate — the same as every other draw command.
  assert.equal(isSupportedCommand('mleader'), true);
  assert.equal(admitCommandText('MLEADER', { status: loaded }).kind, 'admitted');
  assert.equal(admitCommandText('MLEADER', { status: null }).kind, 'unavailable');
  assert.equal(admitCommandText('MLEADER', { status: { ...loaded, loading: true } }).kind, 'unavailable');
  setCommandCatalog([]);
  assert.equal(isSupportedCommand('MLEADER'), false);
  assert.equal(admitCommandText('MLEADER', { status: loaded }).kind, 'unsupported');
  setCommandCatalog(HOST_NAMES);
  // Neither capability-gated nor a gesture-only name.
  assert.equal(CAPABILITY_GATES[MLEADER.id], undefined);
  assert.equal(GESTURE_ONLY_COMMANDS.includes(MLEADER.id), false);
  // The command line offers it with the same admission state and catalog label.
  const suggestion = filterCommandSuggestions('MLEADER').find(candidate => candidate.id === MLEADER.id);
  assert.ok(suggestion);
  assert.equal(suggestion.supported, true);
  assert.equal(suggestion.labelKey, MLEADER.labelKey);
  // The active-tool chip key is what the host's `tool.key` maps onto.
  assert.equal(toolLabelKey(MLEADER.toolKey), MLEADER.toolLabelKey);
});

test('the two picks are named by the captured count and the text step is never a pick', () => {
  // Two named picks lead the open-ended run: arrowhead, then the default
  // landing. Further leader points are accepted past the minimum and are named
  // by the MLEADER text-step copy (which also says the text finishes), never by
  // growing this positional list.
  assert.deepEqual(TOOL_STEP_PROMPTS[MLEADER.toolKey], [MLEADER.arrow, MLEADER.landing]);
  assert.equal(toolStepPromptKey(TOOL(0)), MLEADER.arrow);
  assert.equal(toolStepPromptKey(TOOL(1)), MLEADER.landing);
  // A malformed/absent count is read as "no points yet" — never a later step.
  assert.equal(toolStepPromptKey({ key: MLEADER.toolKey }), MLEADER.arrow);
  assert.equal(toolStepPromptKey({ key: MLEADER.toolKey, points: '1' }), MLEADER.arrow);
  assert.equal(toolStepPromptKey({ key: MLEADER.toolKey, points: -1 }), MLEADER.arrow);

  // Between the landing pick and the host's text flag the next step is the text.
  // MLEADER must never borrow the shared dimension copy (it produces a leader,
  // not a dimension) and must never claim a centre mark was defined.
  assert.equal(TOOL_READY_PROMPTS[MLEADER.toolKey], MLEADER.text);
  assert.equal(toolStepPromptKey(TOOL(2)), MLEADER.text);
  assert.equal(toolStepPromptKey(TOOL(9)), MLEADER.text);
  for (const tool of [TOOL(2), TOOL(9), AWAITING(1), AWAITING(2)]) {
    assert.notEqual(toolStepPromptKey(tool), 'tool.prompt.dim.ready');
    assert.notEqual(toolStepPromptKey(tool), 'tool.prompt.dim.center_ready');
  }
  // The text step is the host flag's, and MLEADER keeps its own open-ended copy
  // (another leader point is still accepted, or the text finishes) instead of
  // the shared TEXT text-step sentence.
  for (const points of [0, 1, 2, 7]) {
    assert.equal(toolStepPromptKey(AWAITING(points)), MLEADER.text, `points ${points}`);
  }
  assert.notEqual(toolStepPromptKey(AWAITING(3)), TEXT_STEP_PROMPT_KEY);
  assert.equal(TOOL_STEP_PROMPTS[MLEADER.toolKey].includes(TEXT_STEP_PROMPT_KEY), false);
  assert.notEqual(MLEADER.text, TEXT_STEP_PROMPT_KEY, 'MLEADER keeps its own next-step name');
  // The neighbouring tools keep their own derivations.
  assert.equal(toolStepPromptKey({ key: 'draw.freehand', points: 1 }), null);
  assert.equal(toolStepPromptKey({ key: 'draw.text', points: 0 }), 'tool.prompt.text.pick_point');
});

test('launching MLEADER walks arrow → landing → text, and the text field starts empty', async () => {
  // 1. The command is admitted by the router vocabulary, exactly like TEXT.
  assert.equal(admitCommandText('MLEADER', { status: loaded }).kind, 'admitted');

  // 2. The host's tool block is valid for every step of the capture.
  for (const tool of [TOOL(0), TOOL(1), TOOL(2), AWAITING(0), AWAITING(2)]) {
    const status = { ...BASE, tool };
    assert.equal(parseCadStatus(status), status, JSON.stringify(tool));
  }

  // 3. The leading steps, in order (arrow, landing default, then the open-ended
  // text step which also says further leader points are accepted).
  const flow = [TOOL(0), TOOL(1), TOOL(2)].map(tool => toolStepPromptKey(tool));
  assert.deepEqual(flow, [MLEADER.arrow, MLEADER.landing, MLEADER.text]);
  // No step before the text reports text mode: the flag is the only source.
  for (const tool of [TOOL(0), TOOL(1), TOOL(2)]) {
    assert.equal(awaitingToolText(withTool(tool)), false, JSON.stringify(tool));
  }

  // 4. The text step opens on the flag, and with **no prefill** — a fresh MLEADER
  // starts empty, exactly like a fresh TEXT.
  const textStatus = withTool(AWAITING(2));
  assert.equal(awaitingToolText(textStatus), true);
  assert.equal(toolTextPrefill(textStatus.tool), null, 'MLEADER sends no prefill');
  // Only a real string from the host is a prefill; a malformed one is ignored.
  for (const prefill of [undefined, null, 0, {}, []]) {
    assert.equal(toolTextPrefill({ ...AWAITING(2), text_prefill: prefill }), null, String(prefill));
  }

  // 5. The field is seeded from that prefill-read, so MLEADER lands on ''.
  // The controller (shared by the docked field and the mobile bar) owns the draft.
  const commandline = await readModule('commands/use-command-line.ts');
  assert.ok(commandline.includes("const [textDraft, setTextDraft] = useState('')"), 'the draft starts empty');
  assert.ok(commandline.includes("setTextDraft(toolTextPrefill(tool) ?? '')"), 'the step seeds from the host prefill only');
  assert.ok(commandline.includes('awaitingToolText(shell.status)'), 'the mode is the host flag');
  assert.ok(commandline.includes('const prefill = textMode ? toolTextPrefill(tool) : null;'));
  // Nothing here is special-cased for the leader: the view knows no tool key.
  assert.doesNotMatch(commandline, /mleader/i, 'the command line must not special-case MLEADER');
});

test('the text step keeps its generic semantics for MLEADER — no special case', async () => {
  // One Enter, one `cad_set_tool_text`, the text exactly as typed (never
  // rewritten, never prefixed with the leader style).
  const calls = [];
  assert.deepEqual(
    await setToolText(async (...args) => { calls.push(args); return { accepted: true }; }, 'Ground floor'),
    { kind: 'accepted' },
  );
  assert.deepEqual(calls, [['cad_set_tool_text', { text: 'Ground floor' }]]);
  // Empty text is refused before IPC — a leader is never created without its text.
  assert.equal((await setToolText(() => assert.fail('empty text reached IPC'), '   ')).reason, 'empty');
  assert.equal(checkToolText('').kind, 'refused');
  // Two-step Escape: the first press only dismisses the field; the tool stays
  // awaiting text, so a single press never cancels a MLEADER mid-typing.
  assert.equal(textEscapeAction({ awaitingText: awaitingToolText(withTool(AWAITING(2))), focused: true }), 'dismiss');
  assert.equal(textEscapeAction({ awaitingText: awaitingToolText(withTool(AWAITING(2))), focused: false }), 'cancel');

  // The submit path is the shared one: the shell's text channel, never
  // `cad_command` with a text payload; and no leader-specific branch in the app.
  // The text submit lives in the command funnel seam.
  const app = await readShellSource();
  assert.ok(app.includes('submitToolText'), 'the shared text submit is wired');
  assert.ok(app.includes('setToolText(invoke, text)'));
  assert.equal(app.includes("invoke('cad_command', { text"), false);
  assert.doesNotMatch(app, /mleader/i, 'the app shell must not special-case MLEADER');
  // Across the whole chrome, only the model, the listing, the prompt table, the
  // glyph and the **argument grammars of the MLEDIT/MLEADERALIGN/MLEADEREDIT
  // selectors** (separate commands, never the MLEADER tool) mention the leader —
  // the text step is inherited, not reimplemented.
  // The listing is the display catalog, which lives in `catalog.ts` (split out of
  // `commands.ts` verbatim), so that is the module this scan must name.
  const all = await readAppSource();
  const owners = [...all.matchAll(/\/\* (.*?) \*\/\n([\s\S]*?)(?=\n\/\* |$)/g)]
    .filter(([, , body]) => /mleader/i.test(body))
    .map(([, path]) => path.split('/').pop())
    .sort();
  assert.deepEqual(owners, [
    // The Multileader Style Manager dialog, its three-tab Modify body and its
    // style-table/layout projections.
    'MultileaderStyleDialog.tsx',
    'MultileaderStyleModifyDialog.tsx',
    // The Ribbon imports the contextual Multileader tab module.
    'Ribbon.tsx',
    // The shared argument-command table (its PURGE kind list names the
    // MLEADERSTYLE table; no MLEADER tool logic) and the argument grammars of
    // the separate MLEDIT/MLEADER* commands.
    'argument-commands-core.ts', 'argument-commands.ts', 'argument-mleader-grammar.ts',
    'argument-shared-grammar.ts',
    // The status projection/parser rows for `mleaderStyles`, the Styles in Use
    // pair validator and the extended-field row validator split out of the
    // parser (status rows only — no leader-tool logic), and the selector
    // routing for the style manager.
    'cad-status-drawing.ts', 'cad-status-parse-mleader-style.ts',
    'cad-status-parse-styles.ts', 'cad-status-parse.ts', 'cad-status-shape.ts',
    // The display catalog, split by group (`MLEADER` in draw, `MLEADERSTYLE` in
    // the table reports) and the document-scoped capability list.
    'catalog-draw-annotate.ts', 'catalog-extended.ts', 'catalog-view-file.ts',
    'command-text.ts',
    'contextual-mleader.ts',
    'gating-document-scoped.ts',
    'icons.tsx',
    // The Instructor tray's tool-label/glyph map names MLEADER's icon; it is
    // a label/icon projection only, with no leader-tool logic.
    'instructor-panel.ts',
    'local-selectors.ts', 'mleader-style-layout.ts', 'mleader-style.ts', 'panel-items.ts',
    // The Purge dialog model lists the MLEADERSTYLE purge category; no leader
    // tool path.
    'purge-dialog.ts',
    // The BIM domain ribbon lists the generic MLEADER/QLEADER commands in its
    // annotation panel; it is a listing, not a leader-specific code path.
    'ribbon.ts', 'surfaces.ts',
    // The shared text-step module that names MLEADER's "next leader point or
    // type the text" copy (a catalog-key selector only, no leader-tool logic).
    'text.ts',
    // The tool's open-ended free-point run and its terminal text step: the
    // prompt tables split out of `cad.ts`, plus the shared text-step module
    // that names MLEADER's "next leader point or type the text" copy.
    'tool-prompt-steps.ts', 'tool-ready-prompts.ts',
  ]);
});

test('no control implies the Options sub-prompt MLEADER does not have', () => {
  // No typed tool parameter is projected for the leader: no stepper, no flag.
  assert.equal(TOOL_PARAMETERS[MLEADER.toolKey], undefined);
  assert.deepEqual(
    toolParameterViews({ tool: { key: MLEADER.toolKey, points: 0, ready: false, params: {} } }, () => true),
    [],
  );
  // Even a host that wrongly projected values renders nothing, because the group
  // has no map entry to reach a spec through.
  assert.deepEqual(
    toolParameterViews({
      tool: {
        key: MLEADER.toolKey,
        points: 1,
        params: { leaderType: 1, contentType: 2, maxPoints: 3, angularConstraint: 4 },
      },
    }, () => true),
    [],
  );
  for (const key of Object.keys(TOOL_PARAMETER_SPECS)) {
    assert.doesNotMatch(key, /leader|mleader/i, `no leader parameter spec may exist (${key})`);
  }
  // No second point-index table or pre-selection table entry sneaks a control in.
  assert.equal(TOOL_STEP_PROMPTS[MLEADER.toolKey].length, 2, 'exactly two picks — no extra point step');
});

test('every MLEADER catalog key resolves in both locales, and both locales agree', () => {
  const keys = [MLEADER.labelKey, MLEADER.toolLabelKey, MLEADER.arrow, MLEADER.landing, MLEADER.text];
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
  // The button, the command line and the active-tool chip name the same tool —
  // the same convention TEXT and HATCH follow.
  assert.equal(en[MLEADER.labelKey], en[MLEADER.toolLabelKey]);
  assert.equal(zh[MLEADER.labelKey], zh[MLEADER.toolLabelKey]);
  // The three step names are distinct copy (never one key reused for two steps).
  assert.equal(new Set([MLEADER.arrow, MLEADER.landing, MLEADER.text]).size, 3);
  // The keys are the frozen contract names, not paraphrases.
  assert.equal(MLEADER.toolKey, 'draw.mleader');
  assert.equal(MLEADER.labelKey, 'draw.kind.mleader');
  assert.equal(MLEADER.toolLabelKey, 'tool.draw.mleader');
  assert.equal(MLEADER.arrow, 'tool.prompt.mleader.arrow');
  assert.equal(MLEADER.landing, 'tool.prompt.mleader.landing');
  assert.equal(MLEADER.text, 'tool.prompt.mleader.next_or_text');
  // The old two-point text copy stays in the catalog (the text step it named is
  // now the open-ended "next point or text" step); it is not the active key.
  assert.equal(typeof zh['tool.prompt.mleader.type_text'], 'string');
  assert.equal(typeof en['tool.prompt.mleader.type_text'], 'string');
  // The active text-step copy names both accepted actions, in both locales.
  assert.match(en[MLEADER.text], /leader point/i);
  assert.match(en[MLEADER.text], /annotation text/i);
  assert.match(zh[MLEADER.text], /引线点/);
  assert.match(zh[MLEADER.text], /注释文字/);
});

test('the MLEADER glyph is a dedicated leader-with-text mark in the shared icon language', async () => {
  const icons = await readModule('icons.tsx');
  const map = icons.match(/const P = \{([\s\S]*?)\n\};/);
  assert.ok(map, 'expected the icon name map in icons.jsx');
  const defined = new Set([...map[1].matchAll(/\n\s*([A-Za-z][A-Za-z0-9]*):/g)].map(match => match[1]));
  assert.ok(defined.has(MLEADER.icon), `icons.jsx must define '${MLEADER.icon}'`);
  // Ribbon and catalog agree on the dedicated name (an unknown name would make
  // <Icon> silently fall back to a dot).
  for (const tabId of ['home']) {
    const home = RIBBON_TABS.find(tab => tab.id === 'home');
    const annotation = home.panels.find(panel => panel.id === 'annotation');
    assert.equal(annotation.items.find(item => item.id === MLEADER.id).icon, MLEADER.icon, tabId);
  }
  assert.equal(COMMAND_CATALOG.find(command => command.id === MLEADER.id).icon, MLEADER.icon);
  // `mleader` belongs to MLEADER alone, and every draw-panel glyph is real.
  assert.deepEqual(
    COMMAND_CATALOG.filter(command => command.icon === MLEADER.icon).map(command => command.id),
    ['MLEADER', 'MLEADERALIGN', 'MLEADEREDIT', 'MLEADERCOLLECT'],
  );
  for (const tabId of ['home']) {
    for (const item of drawPanel(tabId).items) {
      assert.ok(defined.has(item.icon), `${item.id} icon '${item.icon}' must exist`);
    }
  }
  // Shape: one arrowhead, one leader that runs to a horizontal landing, and two
  // text strokes above that landing. No boundary loop and no circled feature, so
  // it cannot be read as `hatch`, `rectang` or `dimordinate`.
  const glyph = map[1].match(/\n\s*mleader:\s*(<><[\s\S]*?<\/>),/);
  assert.ok(glyph, 'expected a mleader glyph');
  assert.equal((glyph[1].match(/<path/g) ?? []).length, 3, 'mleader = arrowhead, leader+landing, text lines');
  assert.doesNotMatch(glyph[1], /<rect/, 'no boundary loop');
  assert.doesNotMatch(glyph[1], /<circle/, 'no vertex, feature or centre dot');
  assert.doesNotMatch(glyph[1], /strokeDasharray/);
  // The leader ends in a horizontal landing segment (`h`), the dogleg the text
  // hangs from; a pure diagonal would read as a plain line.
  assert.match(glyph[1], /<path d="[^"]*h[\d.]+"/, 'the leader has a horizontal landing');
  // The two text strokes are two short horizontals in one path.
  assert.match(glyph[1], /<path d="M[\d.]+ [\d.]+h[\d.]+M[\d.]+ [\d.]+h[\d.]+"\s*\/>/);
  // The marks a user must not confuse it with stay separate glyphs.
  const neighbours = new Set([
    'text', 'hatch', 'dimordinate', 'dimlinear', 'dimaligned', 'dimradius', 'dimdiameter',
    'dimcenter', 'dimangular', 'rectang', 'polygon', 'line', 'spline',
  ]);
  for (const name of neighbours) assert.ok(defined.has(name), `${name} must stay a glyph`);
  assert.equal(neighbours.has(COMMAND_CATALOG.find(command => command.id === MLEADER.id).icon), false);
});
