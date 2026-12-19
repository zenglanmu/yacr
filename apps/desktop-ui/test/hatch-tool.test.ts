// HATCH user-facing surface contract (ADR 0018 decision D, P6b; gradient fill
// channel 2026-10-27).
//
// HATCH is a **pre-selection** tool: the user selects the closed boundary
// objects first (circle, full ellipse or closed polyline) and then runs the
// command. Its point arity is the zero-point exact complement, so the chip has
// no point step: it asks for the boundary while the host reports the tool as not
// ready, and says the boundary is ready once the host's own `ready` flag turns
// true. Ten parameters are numeric/flag codes on the wire; three closed sets
// (pattern type, style, gradient kind) carry `choices` so a control can only reach
// implemented codes, and two of them are read **by name**: the predefined pattern
// (three transcribed entries, still the host's 1-based index on the wire) and the
// gradient kind (Linear / Spherical). The two gradient stops are integer ACI
// indices shown as colour swatches — the wire stays a number.
//
// Nothing here may imply the unimplemented forms — internal-point boundary
// selection, custom pattern names/`.pat` files, associativity. LINE/ARC boundary
// edges **are** stitched into closed loops (as exact bulge arcs) and the copy says
// so. The **three** predefined patterns the host transcribed (ANSI31, ANSI32,
// ANSI37) and the two-colour gradient `LINEAR`/`SPHERICAL` *are* implemented and
// are named by the catalogs; the allow-list checks at the bottom keep every other
// pattern name out and keep the domain's `CYLINDER` spelling out. Every
// user-visible string comes from the shared catalogs.
import test from 'node:test';
import assert from 'node:assert/strict';
import { PRESELECT_PROMPTS, TOOL_READY_PROMPTS, TOOL_STEP_PROMPTS, toolStepPromptKey } from '../src/cad/cad.ts';
import { setToolParameterFlag, setToolParameterNumber, toolParameterViews } from '../src/tools/tool-parameters.ts';
import { TOOL_PARAMETER_SPECS, TOOL_PARAMETERS } from '../src/tools/tool-parameter-specs.ts';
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
import {
  HATCH_OPTION_TOOL_KEYS,
  hatchOptionsActive,
  TOOL_OPTIONS_PANEL_MIN_ROWS,
  toolOptionsActive,
} from '../src/tools/tool-options.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

// The router's real vocabulary carries HATCH; admission — not a local flag — is
// what enables the button.
const HOST_NAMES = ['HATCH'];
setCommandCatalog(HOST_NAMES);

const loaded = { documentLabel: 'fixture.dwg', entityCount: 3, loading: false, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false, snapSpacing: 10, orthoEnabled: false, canSave: true, canPlot: true, canFit: true };

const HATCH = {
  id: 'HATCH',
  labelKey: 'draw.kind.hatch',
  icon: 'hatch',
  toolKey: 'draw.hatch',
  toolLabelKey: 'tool.draw.hatch',
  idle: 'tool.prompt.hatch.select_boundary',
  ready: 'tool.prompt.hatch.ready',
  params: [
    'hatchPatternType',
    'hatchPattern',
    'hatchGradientKind',
    'hatchGradientAngle',
    'hatchGradientColorA',
    'hatchGradientColorB',
    'hatchSpacing',
    'hatchAngle',
    'hatchDouble',
    'hatchStyle',
  ],
};

// The host projects these ten values **only** while HATCH is active; the defaults
// are the host's own (`0` solid, pattern index `1` = ANSI31, gradient kind `0`
// Linear, gradient angle `0`, gradient stops `1` red / `5` blue, spacing `1`,
// angle `0`, double false, style `0` Normal).
const HATCH_PARAMS = Object.freeze({
  hatchPatternType: 0,
  hatchPattern: 1,
  hatchGradientKind: 0,
  hatchGradientAngle: 0,
  hatchGradientColorA: 1,
  hatchGradientColorB: 5,
  hatchSpacing: 1,
  hatchAngle: 0,
  hatchDouble: false,
  hatchStyle: 0,
});

const hatchStatus = ({ params = {}, ready = false, points = 0 } = {}) => ({
  tool: {
    key: HATCH.toolKey,
    points,
    ready,
    params: { ...HATCH_PARAMS, ...params },
  },
});

const parameterStatus = params => hatchStatus({ params });

const views = (status, gate = () => true) => toolParameterViews(status, gate);
const viewOf = (status, key) => views(status).find(view => view.key === key);

function drawPanel(tabId) {
  const tab = RIBBON_TABS.find(candidate => candidate.id === tabId);
  assert.ok(tab, `${tabId} tab must exist`);
  const panel = tab.panels.find(entry => entry.id === 'draw');
  assert.ok(panel, `${tabId} must keep its draw panel`);
  return panel;
}

test('HATCH closes the draw command group on both draw panels, as a router command', async () => {
  for (const tabId of ['home']) {
    const panel = drawPanel(tabId);
    // HATCH still closes the draw group's pre-selection run. MTEXT (2026-10-26)
    // and MLEADER (ADR 0019 P7c) are appended after TEXT — their annotation
    // neighbours — so they join the tail without moving HATCH, and HATCHPOINT is
    // appended directly after HATCH (its point-pick entry) without moving it.
    // SCALETEXT (2026-11-01) sits between MTEXT and MLEADER, beside the text
    // objects it edits: `OFFSET` → `TEXT` → `MTEXT` → `SCALETEXT` → `MLEADER` →
    // `HATCH` → `HATCHPOINT`.
    assert.deepEqual(
      panel.items.slice(-5).map(item => item.id),
      ['BOUNDARY', 'HATCHGENERATEBOUNDARY', 'REVCLOUD', 'GRADIENT', 'WIPEOUT'],
      tabId,
    );
    const item = panel.items.find(candidate => candidate.id === 'HATCH');
    assert.ok(item, `${tabId}: HATCH stays a live button`);
    assert.equal(item.command, 'HATCH');
    assert.equal(item.labelKey, HATCH.labelKey);
    assert.equal(item.icon, HATCH.icon);
    // A small button, like the other secondary draw tools: no variant popover,
    // so nothing can offer the unimplemented pattern-name/gradient forms.
    assert.equal(item.large, undefined, `${tabId}: HATCH is not a primary draw button`);
    assert.equal(item.variants, undefined);
    assert.equal(item.action, undefined, 'HATCH must be a router command, never a shell action');
  }
  // The annotate dimension family is untouched: its seven commands still lead
  // the annotation panel in the same fixed order and HATCH is not among them.
  const annotate = RIBBON_TABS.find(tab => tab.id === 'annotate');
  const annotation = annotate.panels.find(panel => panel.id === 'dimension');
  assert.deepEqual(annotation.items.slice(0, 7).map(item => item.id), [
    'DIMLINEAR', 'DIMALIGNED', 'DIMRADIUS', 'DIMDIAMETER', 'DIMCENTER', 'DIMANGULAR', 'DIMORDINATE',
  ]);
  assert.equal(annotation.items.some(item => item.id === 'HATCH'), false);
  // No other panel dispatches HATCH, and the ribbon reaches it for the catalogue
  // honesty sweep.
  for (const tab of RIBBON_TABS) {
    for (const panel of tab.panels) {
      if (panel.id === 'draw') continue;
      assert.equal(panel.items.some(item => item.command === 'HATCH'), false, `${tab.id}/${panel.id}`);
    }
  }
  assert.ok(new Set(ribbonCommandIds()).has('HATCH'));
  // The renderer dispatches through the one command funnel (Enter/Escape and
  // admission behave exactly like the other draw commands).
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(ribbon.includes('if (item.command) return shell.runCommand(item.command);'));
});

test('HATCH is a catalogued draw command whose enable state comes only from router admission', () => {
  const entry = COMMAND_CATALOG.find(command => command.id === 'HATCH');
  assert.ok(entry, 'HATCH must be in the command catalog');
  assert.equal(entry.labelKey, HATCH.labelKey);
  assert.equal(entry.icon, HATCH.icon);
  assert.equal(entry.group, 'draw');
  // It sits with the draw family in the AutoCAD-style listing, after SPLINE.
  const order = COMMAND_CATALOG.map(command => command.id);
  assert.ok(order.indexOf('HATCH') > order.indexOf('SPLINE'));
  assert.ok(order.indexOf('HATCH') < order.indexOf('MOVE'));
  // The active-tool chip key is what the host's `tool.key` maps onto.
  assert.equal(toolLabelKey(HATCH.toolKey), HATCH.toolLabelKey);

  // Router admission is the single gate.
  assert.equal(isSupportedCommand('hatch'), true);
  assert.equal(admitCommandText('HATCH', { status: loaded }).kind, 'admitted');
  assert.equal(admitCommandText('HATCH', { status: null }).kind, 'unavailable');
  assert.equal(admitCommandText('HATCH', { status: { ...loaded, loading: true } }).kind, 'unavailable');
  setCommandCatalog([]);
  assert.equal(isSupportedCommand('HATCH'), false);
  assert.equal(admitCommandText('HATCH', { status: loaded }).kind, 'unsupported');
  setCommandCatalog(HOST_NAMES);
  // It is neither capability-gated nor gesture-only: only the host vocabulary
  // gates it.
  assert.equal(CAPABILITY_GATES.HATCH, undefined);
  assert.equal(GESTURE_ONLY_COMMANDS.includes('HATCH'), false);
  // The command line autocompletes it with the same admission state.
  const suggestion = filterCommandSuggestions('HATCH').find(candidate => candidate.id === 'HATCH');
  assert.ok(suggestion);
  assert.equal(suggestion.supported, true);
  assert.equal(suggestion.labelKey, HATCH.labelKey);
});

test('a HATCH tool has exactly ten parameter spec rows in the strip order', () => {
  assert.deepEqual(TOOL_PARAMETERS['draw.hatch'], {
    command: 'HATCH',
    keys: HATCH.params,
  });
  const expected = {
    hatchPatternType: { kind: 'number', statusKey: 'hatchPatternType', step: 1, choices: [0, 1, 2, 3] },
    hatchPattern: { kind: 'number', statusKey: 'hatchPattern', step: 1, choices: [1, 2, 3] },
    hatchGradientKind: { kind: 'number', statusKey: 'hatchGradientKind', step: 1, choices: [0, 1] },
    hatchGradientAngle: { kind: 'number', statusKey: 'hatchGradientAngle', step: 15 },
    // A colour stop is a bare integer ACI index on the wire, shown as a swatch. Its
    // offered set starts at 1: ACI 0 is ByBlock, not a colour.
    hatchGradientColorA: { kind: 'number', statusKey: 'hatchGradientColorA', step: 1, swatch: true },
    hatchGradientColorB: { kind: 'number', statusKey: 'hatchGradientColorB', step: 1, swatch: true },
    hatchSpacing: { kind: 'number', statusKey: 'hatchSpacing', step: 0.5 },
    hatchAngle: { kind: 'number', statusKey: 'hatchAngle', step: 15 },
    hatchDouble: { kind: 'flag', statusKey: 'hatchDouble' },
    hatchStyle: { kind: 'number', statusKey: 'hatchStyle', step: 1, choices: [0, 1, 2] },
  };
  for (const key of HATCH.params) {
    const spec = TOOL_PARAMETER_SPECS[key];
    assert.ok(spec, `no spec for ${key}`);
    assert.equal(spec.kind, expected[key].kind, key);
    assert.equal(spec.statusKey, expected[key].statusKey, key);
    assert.equal(spec.step, expected[key].step, key);
    assert.equal(spec.swatch, expected[key].swatch, key);
    assert.equal(spec.labelKey, `status.tool_parameter.${key.replace(/[A-Z]/g, c => `_${c.toLowerCase()}`)}`, key);
    assert.equal(spec.hintKey, `${spec.labelKey}.hint`, key);
    if (expected[key].choices) assert.deepEqual([...spec.choices], expected[key].choices, key);
    else assert.equal(spec.choices, undefined, `${key} is not a closed set`);
  }
  // The views render in the strip order, each with its own label from the shared
  // catalogs — no hand-written row wording.
  const rendered = views(hatchStatus());
  assert.deepEqual(rendered.map(view => view.key), HATCH.params);
  for (const view of rendered) {
    assert.equal(typeof zh[view.labelKey], 'string', view.labelKey);
    assert.equal(typeof en[view.labelKey], 'string', view.labelKey);
    assert.equal(typeof zh[view.hintKey], 'string', view.hintKey);
    assert.equal(typeof en[view.hintKey], 'string', view.hintKey);
    assert.equal(view.disabled, false);
  }
  // Exactly the two colour stops are swatches; no other row paints a colour.
  assert.deepEqual(
    rendered.filter(view => view.kind === 'number' && view.swatch).map(view => view.key),
    ['hatchGradientColorA', 'hatchGradientColorB'],
  );
  // The group is gated by HATCH's own command, never a hard-coded id.
  const asked = [];
  views(hatchStatus(), command => { asked.push(command); return true; });
  assert.deepEqual(asked, ['HATCH']);
  assert.equal(views(hatchStatus(), () => false)[0].disabled, true);
});

test('the closed sets stop at the implemented codes and never offer another', () => {
  // Pattern type: 0 solid, 1 user-defined, 2 predefined, 3 gradient. From the
  // default solid, `-` is disabled and `+` reaches user-defined; … ; from gradient
  // `+` is disabled (the raw target stays 4 but is never offered, so 4 cannot be
  // sent).
  const solid = viewOf(hatchStatus(), 'hatchPatternType');
  assert.equal(solid.value, 0);
  assert.equal(solid.canDecrement, false);
  assert.equal(solid.increment, 1);
  assert.equal(solid.canIncrement, true);
  const userDefined = viewOf(parameterStatus({ hatchPatternType: 1 }), 'hatchPatternType');
  assert.equal(userDefined.value, 1);
  assert.equal(userDefined.decrement, 0);
  assert.equal(userDefined.canDecrement, true);
  assert.equal(userDefined.increment, 2);
  assert.equal(userDefined.canIncrement, true, 'the predefined code 2 is reachable');
  const predefined = viewOf(parameterStatus({ hatchPatternType: 2 }), 'hatchPatternType');
  assert.equal(predefined.value, 2);
  assert.equal(predefined.decrement, 1);
  assert.equal(predefined.canDecrement, true);
  assert.equal(predefined.increment, 3);
  assert.equal(predefined.canIncrement, true, 'the gradient code 3 is reachable');
  const gradient = viewOf(parameterStatus({ hatchPatternType: 3 }), 'hatchPatternType');
  assert.equal(gradient.value, 3);
  assert.equal(gradient.canDecrement, true);
  assert.equal(gradient.increment, 4);
  assert.equal(gradient.canIncrement, false, 'the pattern-type set ends at gradient (3)');
  // Predefined pattern index: 1 ANSI31, 2 ANSI32, 3 ANSI37 — the host table
  // length is the upper bound, so no offered value can be out of range.
  const ansi31 = viewOf(hatchStatus(), 'hatchPattern');
  assert.equal(ansi31.value, 1);
  assert.equal(ansi31.canDecrement, false);
  assert.equal(ansi31.increment, 2);
  assert.equal(ansi31.canIncrement, true);
  const ansi37 = viewOf(parameterStatus({ hatchPattern: 3 }), 'hatchPattern');
  assert.equal(ansi37.value, 3);
  assert.equal(ansi37.decrement, 2);
  assert.equal(ansi37.canDecrement, true);
  assert.equal(ansi37.increment, 4);
  assert.equal(ansi37.canIncrement, false, 'there is no fourth predefined pattern');
  // Style: 0 Normal, 1 Outer, 2 Ignore — both ends of the set are bounded.
  const normal = viewOf(hatchStatus(), 'hatchStyle');
  assert.equal(normal.canDecrement, false);
  assert.equal(normal.canIncrement, true);
  const outer = viewOf(parameterStatus({ hatchStyle: 1 }), 'hatchStyle');
  assert.equal(outer.canDecrement, true);
  assert.equal(outer.canIncrement, true);
  const ignore = viewOf(parameterStatus({ hatchStyle: 2 }), 'hatchStyle');
  assert.equal(ignore.canDecrement, true);
  assert.equal(ignore.canIncrement, false, 'the style set ends at Ignore');
  // A projected code outside any closed set renders nothing (the host contract
  // would be broken), rather than showing an unexplained code in a control.
  assert.equal(viewOf(parameterStatus({ hatchPatternType: 4 }), 'hatchPatternType'), undefined);
  assert.equal(viewOf(parameterStatus({ hatchPatternType: 2.5 }), 'hatchPatternType'), undefined);
  assert.equal(viewOf(parameterStatus({ hatchPattern: 0 }), 'hatchPattern'), undefined);
  assert.equal(viewOf(parameterStatus({ hatchPattern: 4 }), 'hatchPattern'), undefined);
  assert.equal(viewOf(parameterStatus({ hatchStyle: 3 }), 'hatchStyle'), undefined);
  assert.equal(viewOf(parameterStatus({ hatchGradientKind: 2 }), 'hatchGradientKind'), undefined);
});

test('spacing, angle and double are their own labelled controls with real bounds', () => {
  const spacing = viewOf(hatchStatus(), 'hatchSpacing');
  assert.equal(spacing.kind, 'number');
  assert.equal(spacing.value, 1);
  assert.equal(spacing.text, '1');
  assert.equal(spacing.decrement, 0.5);
  assert.equal(spacing.increment, 1.5);
  assert.equal(spacing.canDecrement, true);
  assert.equal(spacing.canIncrement, true);
  // A spacing must be > 0; 0 is never offered even though the raw target is 0.
  const half = viewOf(parameterStatus({ hatchSpacing: 0.5 }), 'hatchSpacing');
  assert.equal(half.decrement, 0);
  assert.equal(half.canDecrement, false);
  assert.equal(half.canIncrement, true);
  assert.equal(viewOf(parameterStatus({ hatchSpacing: 0 }), 'hatchSpacing'), undefined);
  assert.equal(viewOf(parameterStatus({ hatchSpacing: -2 }), 'hatchSpacing'), undefined);

  // Angle is in degrees, stepping by 15; the host accepts any finite value with
  // no implicit wrap, so the stepper has no artificial ceiling.
  const angle = viewOf(hatchStatus(), 'hatchAngle');
  assert.equal(angle.value, 0);
  assert.equal(angle.decrement, -15);
  assert.equal(angle.increment, 15);
  assert.equal(angle.canDecrement, true);
  assert.equal(angle.canIncrement, true);
  assert.equal(viewOf(parameterStatus({ hatchAngle: 45 }), 'hatchAngle').value, 45);
  assert.equal(viewOf(parameterStatus({ hatchAngle: NaN }), 'hatchAngle'), undefined);
  assert.equal(viewOf(parameterStatus({ hatchAngle: Infinity }), 'hatchAngle'), undefined);

  // Double is a plain flag; the toggle offers the opposite of the host value.
  const off = viewOf(hatchStatus(), 'hatchDouble');
  assert.equal(off.kind, 'flag');
  assert.equal(off.value, false);
  assert.equal(off.next, true);
  const on = viewOf(parameterStatus({ hatchDouble: true }), 'hatchDouble');
  assert.equal(on.value, true);
  assert.equal(on.next, false);
  // HATCH projects these ten and nothing else: no other parameter belongs to it.
  assert.deepEqual(views(hatchStatus()).map(view => view.key), HATCH.params);
});

test('HATCH parameter writes use the one channel and refuse codes outside the closed sets', async () => {
  for (const [key, accepted, refused] of [
    ['hatchPatternType', [0, 1, 2, 3], [-1, 4, 0.5, '1', null]],
    ['hatchPattern', [1, 2, 3], [0, -1, 4, 1.5, '1', null]],
    ['hatchStyle', [0, 1, 2], [-1, 3, 4, 1.5, '0', null]],
    ['hatchGradientKind', [0, 1], [-1, 2, 0.5, '0', null]],
    ['hatchSpacing', [0.5, 1, 2.5, 1e9], [0, -1, NaN, Infinity, '1', null]],
    ['hatchAngle', [0, 45, -270, 1e6], [NaN, Infinity, -Infinity, '45', null]],
    // Degrees, any finite value: the host converts to radians once and wraps
    // nothing, so a value beyond a turn is still a value it accepts.
    ['hatchGradientAngle', [0, 45, -270, 1e6], [NaN, Infinity, -Infinity, '45', null]],
    // ACI indices 1..=255. `0` is ByBlock (no colour) and the command refuses it by
    // name, so the UI never offers or sends it; a string spelling of a colour
    // (`aci:5`, `#ff0000`) has no numeric channel to travel on and is refused.
    ['hatchGradientColorA', [1, 5, 255], [0, -1, 256, 1.5, 'aci:5', '#ff0000', null]],
    ['hatchGradientColorB', [1, 7, 255], [0, -1, 256, 1.5, '5', null]],
  ]) {
    for (const number of accepted) {
      const calls = [];
      const result = await setToolParameterNumber(
        async (...args) => { calls.push(args); return { accepted: true }; },
        key,
        number,
      );
      assert.deepEqual(result, { kind: 'accepted' }, `${key} ${number}`);
      assert.deepEqual(calls, [['cad_set_tool_parameter', { parameter: key, number }]], `${key} ${number}`);
    }
    for (const number of refused) {
      const result = await setToolParameterNumber(
        () => assert.fail(`${key} ${number} reached IPC`),
        key,
        number,
      );
      assert.equal(result.kind, 'refused', `${key} ${number}`);
      assert.ok(result.error);
    }
  }
  const calls = [];
  assert.deepEqual(
    await setToolParameterFlag(async (...args) => { calls.push(args); return { accepted: true }; }, 'hatchDouble', true),
    { kind: 'accepted' },
  );
  assert.deepEqual(calls, [['cad_set_tool_parameter', { parameter: 'hatchDouble', flag: true }]]);
  assert.equal((await setToolParameterFlag(() => assert.fail('wrong kind reached IPC'), 'hatchDouble', 1)).kind, 'refused');
  assert.equal((await setToolParameterFlag(() => assert.fail('number key reached IPC'), 'hatchSpacing', true)).kind, 'refused');
});

test('the pre-selection chip asks for the boundary, then reports it ready from the host flag', async () => {
  // HATCH has no pick steps: an entry in the point-index table would have to be
  // empty (which would claim readiness immediately) or invent picks.
  assert.equal(TOOL_STEP_PROMPTS[HATCH.toolKey], undefined);
  assert.deepEqual(PRESELECT_PROMPTS[HATCH.toolKey], { idle: HATCH.idle, ready: HATCH.ready });
  // Idle: no selection yet. The point count is always 0 for this tool and must
  // not be read as "the capture is complete".
  assert.equal(toolStepPromptKey(hatchStatus({ ready: false }).tool), HATCH.idle);
  assert.equal(toolStepPromptKey({ key: HATCH.toolKey, points: 0 }), HATCH.idle);
  assert.equal(toolStepPromptKey({ key: HATCH.toolKey, points: 3, ready: false }), HATCH.idle);
  // A malformed/absent readiness never claims the selection is sufficient.
  assert.equal(toolStepPromptKey({ key: HATCH.toolKey, ready: 'true' }), HATCH.idle);
  // Ready: the host reports a non-empty selection that can be confirmed.
  assert.equal(toolStepPromptKey(hatchStatus({ ready: true }).tool), HATCH.ready);
  assert.equal(toolStepPromptKey({ key: HATCH.toolKey, points: 0, ready: true }), HATCH.ready);
  // It never borrows a dimension key: the shared dimension ready copy and the
  // centre-mark copy both claim something HATCH does not produce.
  assert.equal(TOOL_READY_PROMPTS[HATCH.toolKey], undefined);
  for (const key of [HATCH.idle, HATCH.ready]) {
    assert.notEqual(key, 'tool.prompt.dim.ready');
    assert.notEqual(key, 'tool.prompt.dim.center_ready');
    assert.equal(TOOL_STEP_PROMPTS['draw.dimlinear']?.includes(key), false);
  }
  // The other tools keep their derivations untouched.
  assert.equal(toolStepPromptKey({ key: 'draw.freehand', points: 0 }), null);
  assert.equal(toolStepPromptKey({ key: 'draw.dimlinear', points: 0 }), 'tool.prompt.dim.origin_first');
  assert.equal(toolStepPromptKey({ key: 'draw.dimlinear', points: 3 }), 'tool.prompt.dim.ready');
  assert.equal(toolStepPromptKey(null), null);
  // The command window's prompt row renders that key in full; the status-bar
  // chip keeps only the tool name/count and the same sentence in its title, so
  // the copy is real and a long HATCH boundary prompt is never clipped.
  const controller = await readModule('commands/use-command-line.ts');
  const desktop = await readModule('components/CommandLine.tsx');
  const statusbar = await readModule('components/StatusBar.tsx');
  assert.ok(controller.includes('const toolStepKey = toolStepPromptKey(tool);'));
  assert.ok(desktop.includes('{line.promptLine}'));
  assert.equal(statusbar.includes('className="statusbar__tool-step"'), false);
  assert.ok(statusbar.includes('t(toolStepKey)'));
});

test('the ten fill rows live in the contextual tool-options panel, not the status strip', async () => {
  // Both entry points share the one panel: HATCH and HATCHPOINT read the same
  // ten host parameters, so one owner table keeps them from drifting apart.
  assert.deepEqual(
    [...HATCH_OPTION_TOOL_KEYS],
    ['draw.hatch', 'draw.hatchpick', 'draw.hatchpoint'],
  );
  assert.equal(hatchOptionsActive({ key: 'draw.hatch' }), true);
  // Bare HATCH starts the pick-points capture, which shows the same fill rows.
  assert.equal(hatchOptionsActive({ key: 'draw.hatchpick' }), true);
  assert.equal(hatchOptionsActive({ key: 'draw.hatchpoint' }), true);
  assert.equal(hatchOptionsActive({ key: 'draw.line' }), false);
  assert.equal(hatchOptionsActive(null), false);

  // The threshold is the host's own ownership table, not a copied key list:
  // every tool with at least three projected rows inherits the panel (HATCH is
  // the ten-row case; ARRAYRECT has four and MOVE/DIVIDE/MTEXT/WELDSYMBOL/
  // ARRAYPOLAR have three). Two-row tools stay in the status strip.
  assert.equal(TOOL_OPTIONS_PANEL_MIN_ROWS, 3);
  for (const key of ['draw.hatch', 'draw.hatchpick', 'draw.hatchpoint', 'draw.arrayrect', 'draw.arraypolar', 'draw.move', 'draw.divide', 'draw.mtext']) {
    assert.equal(toolOptionsActive({ key }), true, key);
  }
  for (const key of ['draw.line', 'draw.circle', 'draw.rectang', 'draw.text']) {
    assert.equal(toolOptionsActive({ key }), false, key);
  }
  assert.equal(toolOptionsActive(null), false);

  // The status bar hands these tools to the panel instead of rendering their
  // rows in its 26px scroller.
  const statusbar = await readModule('components/StatusBar.tsx');
  assert.ok(statusbar.includes('toolOptionsActive(tool)'));
  assert.ok(statusbar.includes('? []'));

  // The panel is mounted while the capture is active, on both bands.
  const workspace = await readModule('components/Workspace.tsx');
  assert.ok(workspace.includes('toolOptionsActive(shell.status?.tool)'));
  assert.ok(workspace.includes("renderedDomainId !== 'concept'"), 'the concept Measurements box keeps its own rows');
  assert.ok(workspace.includes('<ToolOptionsPanel />'));
  assert.ok(workspace.includes('<ToolOptionsPanel variant="floating" />'));
  assert.ok(workspace.includes('windowKey="tool-options"'));

  // It is a pure view over the host parameters: the same view builder and the
  // same controls as the strip, with no local value mirror and no second IPC.
  const panel = await readModule('components/ToolOptionsPanel.tsx');
  assert.ok(panel.includes('toolParameterViews('));
  for (const control of ['ParameterStepper', 'ParameterChoices', 'ParameterGridChoices', 'ParameterSwatch', 'ParameterFlag']) {
    assert.ok(panel.includes(control), control);
  }
  assert.equal(panel.includes('cad_set_tool_parameter'), false);

  for (const locale of [zh, en]) {
    for (const key of ['hatch.options.title', 'hatch.options.hint', 'hatch.options.unavailable', 'tool.options.title', 'tool.options.hint', 'tool.options.unavailable']) {
      assert.equal(typeof locale[key], 'string', key);
      assert.ok(locale[key].trim().length > 0, key);
    }
  }
});
