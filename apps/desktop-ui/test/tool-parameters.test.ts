// Active-tool parameter contract (ADR 0016 decision A): the group renders only
// for an active tool and only for parameters with a projected value; a numeric
// step dispatches exactly one `cad_set_tool_parameter` with `{parameter, number}`;
// a flag toggle dispatches `{parameter, flag}`; bounds are enforced per parameter
// (including the fill-angle rule) by disabling a step, never clamping it; the
// bounded pending delta composes and clears as before without ever moving the
// rendered number; and the removed `cad_set_polygon_sides` name appears nowhere.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  NO_TOOL_PARAMETER_DRAFT,
  TOOL_PARAMETER_COMMAND,
  TOOL_PARAMETER_INACTIVE_KEY,
  TOOL_PARAMETER_INVALID_KEY,
  TOOL_PARAMETER_PENDING_CAP,
  cancelToolParameterDraft,
  commitToolParameterDraft,
  reconcileToolParameterPending,
  setToolParameterFlag,
  setToolParameterNumber,
  stepToolParameterDraft,
  stepToolParameterPending,
  toolParameterViews,
  typeToolParameterDraft,
} from '../src/tools/tool-parameters.ts';
import {
  SESSION_TOOL_PARAMETERS,
  TOOL_PARAMETER_SPECS,
  TOOL_PARAMETERS,
} from '../src/tools/tool-parameter-specs.ts';
import { readAppSource, readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

// Admission is the shell's command gate; every control here uses the same one.
const admitted = () => true;
const denied = () => false;
const view = (status, gate = admitted, pending = null) => toolParameterViews(status, gate, pending);
const first = (status, gate = admitted, pending = null) => view(status, gate, pending)[0];

const polygon = sides => ({ tool: { key: 'draw.polygon', points: 1, ready: false, params: { sides } } });
const polyline = width => ({ tool: { key: 'draw.polyline', points: 1, ready: false, params: { polylineWidth: width } } });
const line = (length, angle) => ({ tool: { key: 'draw.line', points: 1, ready: false, params: { lineLength: length, lineAngle: angle } } });
const fillet = radius => ({ tool: { key: 'draw.fillet', points: 0, ready: false, params: { filletRadius: radius } } });
const fillAngle = degrees => ({ tool: { key: 'draw.arraypolar', points: 0, ready: false, params: { arrayFillAngle: degrees } } });
const align = flag => ({ tool: { key: 'draw.align', points: 0, ready: false, params: { alignScale: flag } } });
const pending = (key, base, delta) => ({ key, base, delta });

test('LINE projects its typed length and angle in order, with 0 as the unset sentinel', () => {
  const views = view(line(12.5, -30));
  assert.deepEqual(views.map(entry => entry.key), ['lineLength', 'lineAngle']);
  assert.equal(views[0].typed, true);
  assert.equal(views[1].typed, true);
  assert.equal(views[0].value, 12.5);
  assert.equal(views[1].value, -30);
  // Both 0 sentinels are real projected values (the capture keeps the cursor's
  // endpoint/direction), so the controls stay visible and can be typed away.
  const unset = view(line(0, 0));
  assert.deepEqual(unset.map(entry => entry.value), [0, 0]);
  // A negative length is not renderable; the host refuses it too.
  assert.deepEqual(view(line(-1, 0)).map(entry => entry.key), ['lineAngle']);
});

test('RECTANG projects its typed width and height in order, with 0 as the unset sentinel', () => {
  const rect = (width, height) => ({ tool: { key: 'draw.rectang', points: 1, ready: false, params: { rectWidth: width, rectHeight: height } } });
  const views = view(rect(10, 4));
  assert.deepEqual(views.map(entry => entry.key), ['rectWidth', 'rectHeight']);
  assert.equal(views[0].value, 10);
  assert.equal(views[1].value, 4);
  assert.equal(views[0].typed, true);
  assert.equal(views[1].typed, true);
  assert.deepEqual(view(rect(0, 0)).map(entry => entry.value), [0, 0]);
  // A negative extent is SketchUp's "opposite direction" form, so it is a real
  // offered value (the host accepts any finite signed extent).
  assert.deepEqual(view(rect(-1, 0)).map(entry => entry.key), ['rectWidth', 'rectHeight']);
  assert.equal(view(rect(-1, 0))[0].value, -1);
});

test('CIRCLE projects its typed radius with 0 as the unset sentinel', () => {
  const circle = radius => ({ tool: { key: 'draw.circle', points: 1, ready: false, params: { circleRadius: radius } } });
  const row = first(circle(5));
  assert.equal(row.key, 'circleRadius');
  assert.equal(row.value, 5);
  assert.equal(row.typed, true);
  assert.equal(first(circle(0)).value, 0);
  assert.deepEqual(view(circle(-1)), []);
});

test('CIRCLE projects its side count, where 0 keeps the analytic circle', () => {
  const circle = (radius, sides) => ({
    tool: {
      key: 'draw.circle', points: 1, ready: false,
      params: { circleRadius: radius, circleSides: sides },
    },
  });
  const views = view(circle(5, 24));
  assert.deepEqual(views.map(entry => entry.key), ['circleRadius', 'circleSides']);
  assert.equal(views[1].value, 24);
  assert.equal(views[1].typed, true);
  assert.equal(first(circle(5, 0)).key, 'circleRadius');
  // 1/2 and values past 1024 are outside the host's documented domain, so the
  // row is not rendered rather than offering a value the host would refuse.
  for (const sides of [1, 2, 1025, 3.5]) {
    assert.deepEqual(view(circle(5, sides)).map(entry => entry.key), ['circleRadius'], String(sides));
  }
});

test('ROTATE projects its typed absolute angle with 0 as the unset sentinel', () => {
  const rotate = degrees => ({ tool: { key: 'draw.rotate', points: 1, ready: false, params: { rotateAngle: degrees } } });
  const row = first(rotate(-30));
  assert.equal(row.key, 'rotateAngle');
  assert.equal(row.value, -30);
  assert.equal(row.typed, true);
  assert.equal(first(rotate(0)).value, 0);
  assert.deepEqual(view(rotate(NaN)), []);
});

test('MOVE projects its typed distance with 0 as the unset sentinel', () => {
  const move = distance => ({ tool: { key: 'draw.move', points: 1, ready: false, params: { moveDistance: distance } } });
  const row = first(move(12.5));
  assert.equal(row.key, 'moveDistance');
  assert.equal(row.value, 12.5);
  assert.equal(row.typed, true);
  assert.equal(first(move(0)).value, 0);
  assert.deepEqual(view(move(-1)), []);
});

test('MOVE projects the array count/mode, with 0 as the no-array sentinel', () => {
  const move = (distance, count, mode) => ({
    tool: {
      key: 'draw.move', points: 1, ready: false,
      params: { moveDistance: distance, moveArrayCount: count, moveArrayMode: mode },
    },
  });
  const views = view(move(12.5, 3, 0));
  assert.deepEqual(views.map(entry => entry.key), ['moveDistance', 'moveArrayCount', 'moveArrayMode']);
  assert.equal(views[1].value, 3);
  assert.equal(views[2].value, 0);
  // Count 0 is the ordinary in-place move; 1.5/1025 are outside the domain.
  assert.deepEqual(view(move(0, 0, 0)).map(entry => entry.key), ['moveDistance', 'moveArrayCount', 'moveArrayMode']);
  for (const count of [1.5, 1025, -1]) {
    assert.deepEqual(view(move(0, count, 0)).map(entry => entry.key), ['moveDistance', 'moveArrayMode']);
  }
  assert.deepEqual(view(move(0, 3, 2)).map(entry => entry.key), ['moveDistance', 'moveArrayCount']);
});

test('a MOVE array suffix writes the count and mode, not the distance', () => {
  const commit = raw =>
    commitToolParameterDraft('moveDistance', typeToolParameterDraft(NO_TOOL_PARAMETER_DRAFT, raw));
  assert.deepEqual(commit('3x'), {
    kind: 'array', count: 3, mode: 0, draft: NO_TOOL_PARAMETER_DRAFT,
  });
  assert.equal(commit('3*').mode, 0);
  assert.equal(commit('3/').mode, 1);
  assert.equal(commit('3/').count, 3);
  for (const raw of ['0x', '1025x', '3y', 'x']) {
    assert.notEqual(commit(raw).kind, 'array', raw);
  }
});

test('SCALE projects its typed factor with 0 as the unset sentinel', () => {
  const scale = factor => ({ tool: { key: 'draw.scale', points: 2, ready: false, params: { scaleFactor: factor } } });
  const row = first(scale(2.5));
  assert.equal(row.key, 'scaleFactor');
  assert.equal(row.value, 2.5);
  assert.equal(row.typed, true);
  assert.equal(first(scale(0)).value, 0);
  assert.deepEqual(view(scale(-1)), []);
});

test('OFFSET projects its typed distance with 0 as the unset sentinel', () => {
  const offset = distance => ({ tool: { key: 'draw.offset', points: 1, ready: false, params: { offsetDistance: distance } } });
  const row = first(offset(4));
  assert.equal(row.key, 'offsetDistance');
  assert.equal(row.value, 4);
  assert.equal(row.typed, true);
  assert.equal(first(offset(0)).value, 0);
  assert.deepEqual(view(offset(-1)), []);
});

test('PRESSPULL projects its signed distance, including negative values', () => {
  const press = distance => ({ tool: { key: 'draw.presspull', points: 1, ready: true, params: { pressPullDistance: distance } } });
  const row = first(press(-3.5));
  assert.equal(row.key, 'pressPullDistance');
  assert.equal(row.value, -3.5);
  assert.equal(row.typed, true);
  assert.equal(first(press(0)).value, 0);
  assert.deepEqual(view(press(2e6)), []);
});

test('EXTRUDE projects its signed distance, including negative values', () => {
  const extrude = distance => ({ tool: { key: 'draw.extrude', points: 0, ready: true, params: { extrudeDistance: distance } } });
  const row = first(extrude(-4));
  assert.equal(row.key, 'extrudeDistance');
  assert.equal(row.value, -4);
  assert.equal(row.typed, true);
  assert.equal(first(extrude(0)).value, 0);
  assert.deepEqual(view(extrude(2e6)), []);
});

test('EXTRUDE projects its mid-plane flag as a named closed set', () => {
  assert.deepEqual(TOOL_PARAMETERS['draw.extrude'], {
    command: 'EXTRUDE',
    keys: ['extrudeDistance', 'extrudeSymmetric'],
  });
  const extrude = symmetric => ({
    tool: {
      key: 'draw.extrude', points: 0, ready: true,
      params: { extrudeDistance: 10, extrudeSymmetric: symmetric },
    },
  });
  const rows = view(extrude(1));
  assert.deepEqual(rows.map(entry => entry.key), ['extrudeDistance', 'extrudeSymmetric']);
  const row = rows[1];
  assert.equal(row.kind, 'number');
  assert.equal(row.value, 1);
  assert.equal(row.choiceLayout, 'segments');
  assert.deepEqual(
    row.choices.map(choice => [choice.value, choice.labelKey, choice.selected]),
    [
      [0, 'status.tool_parameter.extrude_symmetric.one_side', false],
      [1, 'status.tool_parameter.extrude_symmetric.both_sides', true],
    ],
  );
  // `0` is the documented one-sided default; a code outside the closed set
  // projects nothing rather than inventing a mode.
  assert.equal(view(extrude(0))[1].value, 0);
  assert.deepEqual(view(extrude(2)).map(entry => entry.key), ['extrudeDistance']);
  assert.deepEqual(view(extrude(-1)).map(entry => entry.key), ['extrudeDistance']);
  assert.deepEqual(view(extrude(0.5)).map(entry => entry.key), ['extrudeDistance']);
});

test('the parameter group renders only for an active tool with a projected value', () => {
  const v = first(polygon(8));
  assert.deepEqual(v, {
    kind: 'number', key: 'polygonSides', value: 8, delta: 0, effective: 8, text: '8',
    step: 1, typed: false,
    // A plain row is not a chooser, not a colour swatch and is not scoped to a
    // sibling code: all three facets stay explicitly false/absent rather than being
    // left off the view.
    swatch: false, choices: null, choiceLayout: null, inactive: false,
    labelKey: 'status.tool_parameter.polygon_sides',
    hintKey: 'status.tool_parameter.polygon_sides.hint',
    icon: 'polygon', disabled: false,
    decrement: 7, increment: 9, canDecrement: true, canIncrement: true,
  });
  // No tool, no map entry, or a parameter with no projected value renders
  // nothing at all — never a default.
  for (const status of [
    null,
    undefined,
    {},
    { tool: null },
    { tool: 'draw.polygon' },
    { tool: { key: 'draw.line' } },                                  // no map row
    { tool: { key: 'draw.polygon' } },                               // no params block
    { tool: { key: 'draw.polygon', params: null } },
    { tool: { key: 'draw.polygon', params: { sides: null } } },      // absent value
    { tool: { key: 'draw.polygon', params: { sides: '8' } } },       // wrong kind
    { tool: { key: 'draw.polygon', params: { sides: 4.5 } } },       // integer rule
    { tool: { key: 'draw.polygon', params: { sides: 2 } } },         // out of range
    { tool: { key: 'draw.polygon', params: { sides: 1025 } } },
    { tool: { key: 'draw.fillet', params: {} } },                    // later tool, no projection yet
  ]) {
    assert.deepEqual(view(status), []);
  }
});

test('the per-tool map and the spec table stay consistent', () => {
  // POLYGON, HATCH and the two text tools are reachable today; HATCH's row is its
  // ten parameters, and TEXT/MTEXT share the height and rotation while MTEXT alone
  // owns the attachment.
  assert.deepEqual(TOOL_PARAMETERS['draw.polygon'], { command: 'POLYGON', keys: ['polygonSides'] });
  // PLINE owns the one uniform width it reads at creation; RECTANG owns its two
  // typed extents and nothing else (a PLINE width stays a PLINE row).
  assert.deepEqual(TOOL_PARAMETERS['draw.polyline'], { command: 'PLINE', keys: ['polylineWidth'] });
  assert.deepEqual(TOOL_PARAMETERS['draw.rectang'], { command: 'RECTANG', keys: ['rectWidth', 'rectHeight'] });
  assert.deepEqual(TOOL_PARAMETERS['draw.hatch'], {
    command: 'HATCH',
    keys: [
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
  });
  // Both text-creation tools own the one shared height and the one shared
  // rotation; MTEXT alone owns the attachment (TEXT is single-line at its
  // insertion point and has no attachment code).
  assert.deepEqual(TOOL_PARAMETERS['draw.text'], { command: 'TEXT', keys: ['textHeight', 'textRotation'] });
  assert.deepEqual(TOOL_PARAMETERS['draw.mtext'], {
    command: 'MTEXT',
    keys: ['textHeight', 'textRotation', 'mtextAttachment'],
  });
  // The two zero-pick curve edits (2026-11-01): one row for DIVIDE, and the mode
  // before the amount for LENGTHEN (the amount's meaning depends on the mode).
  assert.deepEqual(TOOL_PARAMETERS['draw.divide'], {
    command: 'DIVIDE',
    keys: ['divideSegments', 'divideUseBlock', 'divideAlignBlock'],
  });
  assert.deepEqual(TOOL_PARAMETERS['draw.lengthen'], {
    command: 'LENGTHEN',
    keys: ['lengthenMode', 'lengthenValue'],
  });
  // SCALETEXT (2026-11-01) is zero-pick too: one or more selected Text/MTEXT
  // objects and the one scale factor.
  assert.deepEqual(TOOL_PARAMETERS['draw.scaletext'], {
    command: 'SCALETEXT',
    keys: ['scaleTextFactor'],
  });
  // DIMROTATED (AutoCAD 2026) owns the one dimension-line angle row.
  assert.deepEqual(TOOL_PARAMETERS['draw.dimrotated'], {
    command: 'DIMROTATED',
    keys: ['dimRotation'],
  });
  // The parameter-selected capture shapes added 2026-11-09: ALIGN's pair count,
  // BREAK's `F` override and DIVIDE's block option.
  assert.deepEqual(TOOL_PARAMETERS['draw.align'], {
    command: 'ALIGN',
    keys: ['alignPairs', 'alignScale'],
  });
  assert.deepEqual(TOOL_PARAMETERS['draw.break'], {
    command: 'BREAK',
    keys: ['breakFirstPoint'],
  });
  // STRETCH owns the one crossing-window capture-mode row (rectangle, polygon,
  // lasso); it decides how the window is captured and nothing else.
  assert.deepEqual(TOOL_PARAMETERS['draw.stretch'], {
    command: 'STRETCH',
    keys: ['stretchWindow'],
  });
  // Every key a tool maps to has a spec, and every spec is reachable through the
  // map — so a later phase only adds a row (the specs already exist).
  // INTERFERE's `interfereCreate` is a command-scoped session flag with no
  // active tool key, so it is owned by `SESSION_TOOL_PARAMETERS` instead; every
  // spec must still be reachable through one of the two tables.
  const mapped = new Set();
  for (const entry of Object.values(TOOL_PARAMETERS)) {
    for (const key of entry.keys) {
      assert.ok(TOOL_PARAMETER_SPECS[key], `no spec for ${key}`);
      mapped.add(key);
    }
  }
  for (const entry of Object.values(SESSION_TOOL_PARAMETERS)) {
    for (const key of entry.keys) {
      assert.ok(TOOL_PARAMETER_SPECS[key], `no spec for ${key}`);
      mapped.add(key);
    }
  }
  assert.deepEqual([...mapped].sort(), Object.keys(TOOL_PARAMETER_SPECS).sort());
  assert.deepEqual(SESSION_TOOL_PARAMETERS.INTERFERE, {
    command: 'INTERFERE',
    keys: ['interfereCreate'],
  });
  // The session flag has no active-tool row: no `draw.*` key may own it.
  assert.equal(
    Object.values(TOOL_PARAMETERS).some(entry => entry.keys.includes('interfereCreate')),
    false,
  );
  assert.equal(TOOL_PARAMETER_SPECS.interfereCreate.kind, 'flag');
  // The spec keys are the frozen machine keys the wire carries (ADR 0016 A).
  assert.deepEqual(Object.keys(TOOL_PARAMETER_SPECS).sort(), [
    'alignPairs', 'alignScale', 'arrayColumnSpacing', 'arrayColumns', 'arrayFillAngle', 'arrayItems',
    'arrayRotateItems', 'arrayRowSpacing', 'arrayRows', 'breakFirstPoint', 'chamferDistanceA',
    'chamferDistanceB', 'circleRadius', 'circleSides', 'datumAxisAxis', 'datumAxisOffset', 'datumPlaneAxis',
    'datumPlaneOffset', 'dimRotation', 'divideAlignBlock', 'divideSegments',
    'divideUseBlock', 'draftCheckAxis', 'draftCheckMinAngle', 'explodeDistance', 'extrudeDistance',
    'extrudeSymmetric',
    'filletRadius', 'hatchAngle',
    'hatchDouble', 'hatchGradientAngle', 'hatchGradientColorA', 'hatchGradientColorB',
    'hatchGradientKind', 'hatchPattern', 'hatchPatternType', 'hatchSpacing', 'hatchStyle',
    'interfereCreate',
    'lengthenMode', 'lengthenValue', 'lineAngle', 'lineLength', 'moveArrayCount',
    'moveArrayMode', 'moveDistance', 'mtextAttachment',
    'offsetDistance', 'polygonSides', 'polylineWidth', 'pressPullDistance', 'rectHeight', 'rectWidth',
    'revolveAngle', 'revolveAxis', 'rotateAngle', 'scaleFactor', 'scaleTextFactor',
    'stretchWindow', 'sweepTwist', 'sweepTwistLaw', 'textHeight', 'textRotation', 'thickenDistance',
    'weldSymbolAngle', 'weldSymbolKind', 'weldSymbolLength',
  ]);;
  assert.equal(TOOL_PARAMETER_SPECS.alignScale.kind, 'flag');
  assert.equal(TOOL_PARAMETER_SPECS.arrayRotateItems.kind, 'flag');
  assert.equal(TOOL_PARAMETER_SPECS.hatchDouble.kind, 'flag');
});

test('a numeric step dispatches exactly one cad_set_tool_parameter with {parameter, number}', async () => {
  const calls = [];
  const result = await setToolParameterNumber(async (...args) => { calls.push(args); return { accepted: true }; }, 'polygonSides', 9);
  assert.deepEqual(calls, [['cad_set_tool_parameter', { parameter: 'polygonSides', number: 9 }]]);
  assert.equal(TOOL_PARAMETER_COMMAND, 'cad_set_tool_parameter');
  assert.deepEqual(result, { kind: 'accepted' });
  // Acceptance is queue admission, not completion: no value/status is returned.
  assert.equal('completed' in result, false);
  assert.equal('number' in result, false);
});

test('a flag toggle dispatches cad_set_tool_parameter with {parameter, flag}', async () => {
  const calls = [];
  const result = await setToolParameterFlag(async (...args) => { calls.push(args); return { accepted: true }; }, 'alignScale', true);
  assert.deepEqual(calls, [['cad_set_tool_parameter', { parameter: 'alignScale', flag: true }]]);
  assert.deepEqual(result, { kind: 'accepted' });
  // A flag is a real boolean, and the view offers the *opposite* of the status.
  const on = first(align(true));
  assert.equal(on.kind, 'flag');
  assert.equal(on.value, true);
  assert.equal(on.next, false);
  assert.equal(first(align(false)).next, true);
});

test('an unoffered value or a wrong kind is refused before IPC', async () => {
  // polygonSides is an integer 3..=1024; anything else never reaches IPC.
  for (const number of [2, 1025, 0, -1, 4.5, NaN, Infinity, '8', null, undefined]) {
    const result = await setToolParameterNumber(() => assert.fail('unoffered value reached IPC'), 'polygonSides', number);
    assert.equal(result.kind, 'refused');
    assert.ok(result.error);
  }
  // A flag parameter refuses a number, and an unknown key is refused too.
  assert.equal((await setToolParameterNumber(() => assert.fail('flag key reached IPC'), 'alignScale', 1)).kind, 'refused');
  assert.equal((await setToolParameterNumber(() => assert.fail('unknown key reached IPC'), 'nope', 1)).kind, 'refused');
  assert.equal((await setToolParameterFlag(() => assert.fail('number key reached IPC'), 'polygonSides', true)).kind, 'refused');
  assert.equal((await setToolParameterFlag(() => assert.fail('non-boolean reached IPC'), 'alignScale', 1)).kind, 'refused');
  // A real IPC failure is reported honestly, never as a silent success.
  for (const invoke of [
    async () => { throw Error('viewer mode'); },
    async () => ({ accepted: false }),
    async () => null,
    async () => undefined,
  ]) {
    assert.equal((await setToolParameterNumber(invoke, 'polygonSides', 6)).kind, 'failed');
    assert.equal((await setToolParameterFlag(invoke, 'alignScale', true)).kind, 'failed');
  }
});

test('numeric bounds are enforced per parameter and a step is disabled, never clamped', () => {
  // polygonSides: integer 3..=1024.
  const low = first(polygon(3));
  assert.equal(low.canDecrement, false);
  assert.equal(low.canIncrement, true);
  assert.equal(low.decrement, 2); // the raw target is not clamped, just not offered
  const high = first(polygon(1024));
  assert.equal(high.canIncrement, false);
  assert.equal(high.increment, 1025);
  // filletRadius: finite >= 0, no upper bound.
  assert.equal(first(fillet(0)).canDecrement, false);
  assert.equal(first(fillet(0)).canIncrement, true);
  assert.deepEqual(view(fillet(-1)), []); // a negative radius is not renderable
  // arrayRows: integer >= 1 (no upper bound).
  const rowsOne = toolParameterViews({ tool: { key: 'draw.arrayrect', params: { arrayRows: 1 } } }, admitted)[0];
  assert.equal(rowsOne.canDecrement, false);
  assert.equal(rowsOne.canIncrement, true);
});
