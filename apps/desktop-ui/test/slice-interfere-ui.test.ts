// Round 58: the SLICE/INTERFERE user-visible chrome — selection gates, the
// three-point SLICE step/ready prompts and the INTERFERE `interfereCreate`
// switch. The Rust command layer is unchanged; these tests pin the desktop
// side: the selection minimum that disables the line/button with the command's
// own hint, the patched prompt tables (and the selection-phase sentence that
// keeps the point numbering honest), and the flag's wire-exact key/control.
import test from 'node:test';
import assert from 'node:assert/strict';
import { admitCommandText, setCommandCatalog, toolLabelKey, unavailableReasonKey } from '../src/commands/commands.ts';
import { DOCUMENT_SCOPED_COMMANDS, SELECTION_REQUIREMENTS } from '../src/commands/gating.ts';
import {
  PRESELECT_PROMPTS,
  TOOL_READY_PROMPTS,
  TOOL_STEP_PROMPTS,
  toolStepPromptKey,
} from '../src/cad/cad.ts';
import {
  SESSION_TOOL_PARAMETERS,
  TOOL_PARAMETER_SPECS,
  TOOL_PARAMETERS,
} from '../src/tools/tool-parameter-specs.ts';
import { setToolParameterFlag, setToolParameterNumber } from '../src/tools/tool-parameters.ts';
import {
  INTERFERE_CREATE_PARAMETER,
  interfereCreateEnabled,
  interferenceCreateView,
  recordInterfereCreateWrite,
  resetInterfereCreate,
  subscribeInterfereCreate,
} from '../src/tools/interference-create.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

function status({ documentLabel = 'fixture.dwg', selectionCount = 0 } = {}) {
  return {
    documentLabel,
    entityCount: 3,
    loading: false,
    canOpen: true,
    canNew: true,
    canSave: true,
    canPlot: true,
    canFit: true,
    selection: { count: selectionCount },
  };
}

test('SLICE and INTERFERE are document-scoped with their selection minimums', () => {
  for (const id of ['SLICE', 'INTERFERE']) {
    assert.ok(DOCUMENT_SCOPED_COMMANDS.includes(id), `${id} is document-scoped`);
  }
  // SLICE needs exactly one selected exact closed solid; the table states the
  // minimum (one) and the host refuses a plural selection by name.
  assert.deepEqual({ ...SELECTION_REQUIREMENTS.SLICE }, {
    count: 1,
    reasonKey: 'draw.kind.slice.hint',
  });
  // INTERFERE needs two to eight selected bodies; the table states the minimum
  // (two) and the host refuses counts outside 2..=8 by name.
  assert.deepEqual({ ...SELECTION_REQUIREMENTS.INTERFERE }, {
    count: 2,
    reasonKey: 'draw.kind.interfere.hint',
  });

  // No drawing: both answer the shared "no drawing" sentence, never the
  // selection hint.
  const noDocument = status({ documentLabel: null });
  for (const id of ['SLICE', 'INTERFERE']) {
    const admission = admitCommandText(id, { status: noDocument });
    assert.equal(admission.kind, 'unavailable', id);
    assert.equal(admission.reasonKey, 'plot.no_document', id);
  }

  // With a drawing but nothing selected, the line is answered locally with the
  // command's own hint — the same sentence a disabled ribbon/QAT row shows.
  const none = status({ selectionCount: 0 });
  assert.deepEqual(admitCommandText('SLICE', { status: none }), {
    kind: 'unavailable', command: 'SLICE', reasonKey: 'draw.kind.slice.hint',
  });
  assert.deepEqual(admitCommandText('INTERFERE', { status: none }), {
    kind: 'unavailable', command: 'INTERFERE', reasonKey: 'draw.kind.interfere.hint',
  });
  assert.equal(unavailableReasonKey('SLICE', { status: none }), 'draw.kind.slice.hint');
  assert.equal(unavailableReasonKey('INTERFERE', { status: none }), 'draw.kind.interfere.hint');

  // SLICE: one selected object admits it. A second one is still admitted
  // locally — the table is a minimum, the host answers the plural selection
  // with `slice.selection` (the AREA OBJECT division of labour).
  assert.equal(admitCommandText('SLICE', { status: status({ selectionCount: 1 }) }).kind, 'admitted');
  assert.equal(admitCommandText('SLICE', { status: status({ selectionCount: 2 }) }).kind, 'admitted');

  // INTERFERE: one object is still disabled with its own hint; two and eight
  // are admitted; nine is let through locally and refused by the host
  // (`interference.selection`).
  assert.deepEqual(admitCommandText('INTERFERE', { status: status({ selectionCount: 1 }) }), {
    kind: 'unavailable', command: 'INTERFERE', reasonKey: 'draw.kind.interfere.hint',
  });
  for (const count of [2, 8, 9]) {
    assert.equal(
      admitCommandText('INTERFERE', { status: status({ selectionCount: count }) }).kind,
      'admitted',
      String(count),
    );
  }
});

test('SLICE names its three plane-point steps and its own ready prompt', () => {
  // Three point picks only: the select-one-solid action is the command gate
  // (`SELECTION_REQUIREMENTS.SLICE`) and, for a capture the host started with
  // nothing selected, the selection-phase sentence below — never a positional
  // entry, because `tool.points` stays 0 in both phases.
  assert.deepEqual(TOOL_STEP_PROMPTS['draw.slice'], [
    'tool.prompt.slice.first_point',
    'tool.prompt.slice.second_point',
    'tool.prompt.slice.third_point',
  ]);
  assert.equal(TOOL_READY_PROMPTS['draw.slice'], 'tool.prompt.slice.ready');
  assert.notEqual(TOOL_READY_PROMPTS['draw.slice'], 'tool.prompt.dim.ready');
  // SLICE takes picks, so it is not a zero-pick pre-selection tool.
  assert.equal(PRESELECT_PROMPTS['draw.slice'], undefined);

  const at = (points, selection) => toolStepPromptKey(
    { key: 'draw.slice', points, ready: points >= 3 },
    selection,
  );
  // One selected solid: the three points in order, then the slice ready copy.
  assert.equal(at(0, { count: 1 }), 'tool.prompt.slice.first_point');
  assert.equal(at(1, { count: 1 }), 'tool.prompt.slice.second_point');
  assert.equal(at(2, { count: 1 }), 'tool.prompt.slice.third_point');
  assert.equal(at(3, { count: 1 }), 'tool.prompt.slice.ready');
  assert.equal(at(6, { count: 1 }), 'tool.prompt.slice.ready');

  // Host block starts the capture in its "Select objects" phase when nothing is
  // selected: the real selection slice says so, and the next action is a pick
  // (never "first plane point").
  assert.equal(at(0, { count: 0 }), 'tool.prompt.slice.select_solid');
  // Once a point exists the selection phase is over even if the slice reads 0.
  assert.equal(at(1, { count: 0 }), 'tool.prompt.slice.second_point');
  // An absent selection slice never claims the phase is open: callers without
  // a status keep the point steps.
  assert.equal(at(0, undefined), 'tool.prompt.slice.first_point');
  assert.equal(toolStepPromptKey({ key: 'draw.slice', points: 0, ready: false }), 'tool.prompt.slice.first_point');
});

test('SLICE plane options name their own capture steps by reusing the existing prompts', () => {
  const at = (tool, selection) => toolStepPromptKey(tool, selection);
  // XY/YZ/ZX/View take exactly one point: the existing first-point sentence is
  // reused and the capture is ready after that point (never a third pick).
  for (const plane of ['xy', 'yz', 'zx', 'view']) {
    const base = { key: 'draw.slice', slicePlane: plane };
    assert.equal(
      at({ ...base, points: 0, ready: false }, { count: 1 }),
      'tool.prompt.slice.first_point',
      plane,
    );
    assert.equal(
      at({ ...base, points: 1, ready: true }, { count: 1 }),
      'tool.prompt.slice.ready',
      plane,
    );
  }
  // Zaxis takes the base point and then the point on the plane's normal axis.
  const zaxis = (points: number) => at(
    { key: 'draw.slice', slicePlane: 'zaxis', points, ready: points >= 2 },
    { count: 1 },
  );
  assert.equal(zaxis(0), 'tool.prompt.slice.first_point');
  assert.equal(zaxis(1), 'tool.prompt.slice.second_point');
  assert.equal(zaxis(2), 'tool.prompt.slice.ready');
  // Object/Surface take one picked planar object/face: the pick copy names the
  // selection, and after the pick (its click point counts as 1) the ready copy
  // applies.
  for (const [plane, key] of [
    ['object', 'tool.prompt.slice.pick_object'],
    ['surface', 'tool.prompt.slice.pick_surface'],
  ] as const) {
    const base = { key: 'draw.slice', slicePlane: plane };
    assert.equal(at({ ...base, points: 0, ready: false }, { count: 1 }), key, plane);
    assert.equal(at({ ...base, points: 1, ready: true }, { count: 1 }), 'tool.prompt.slice.ready', plane);
    assert.equal(at({ ...base, points: 0, ready: false }, { count: 0 }), 'tool.prompt.slice.select_solid', plane);
  }
  // The default three-point capture (no `slicePlane` field) is unchanged.
  const dflt = (points: number) => at(
    { key: 'draw.slice', points, ready: points >= 3 },
    { count: 1 },
  );
  assert.equal(dflt(0), 'tool.prompt.slice.first_point');
  assert.equal(dflt(1), 'tool.prompt.slice.second_point');
  assert.equal(dflt(2), 'tool.prompt.slice.third_point');
  assert.equal(dflt(3), 'tool.prompt.slice.ready');
  // An unknown option never invents a step list; the fixed three-point list
  // applies (the host refuses unknown options, so this is defensive only).
  assert.equal(
    at({ key: 'draw.slice', slicePlane: 'bogus', points: 1, ready: false }, { count: 1 }),
    'tool.prompt.slice.second_point',
  );
  // The host's selection phase still wins while nothing is selected.
  assert.equal(
    at({ key: 'draw.slice', slicePlane: 'xy', points: 0, ready: false }, { count: 0 }),
    'tool.prompt.slice.select_solid',
  );
  // The fixed three-point steps are unchanged; the point options reuse the
  // existing prompts and Object/Surface name their own two pick keys.
  assert.deepEqual(TOOL_STEP_PROMPTS['draw.slice'], [
    'tool.prompt.slice.first_point',
    'tool.prompt.slice.second_point',
    'tool.prompt.slice.third_point',
  ]);
});

test('both catalogs carry the SLICE/INTERFERE copy without development wording', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'tool.draw.slice',
    'tool.prompt.slice.select_solid',
    'tool.prompt.slice.first_point',
    'tool.prompt.slice.second_point',
    'tool.prompt.slice.third_point',
    'tool.prompt.slice.ready',
    'tool.prompt.slice.pick_object',
    'tool.prompt.slice.pick_surface',
    'status.tool_parameter.interfere_create',
    'status.tool_parameter.interfere_create.hint',
  ];
  const devZh = /尚未实现|未实现|未建模|未接线|宿主|本构建|本宿主|本版本|待定|占位|\bpending\b|\bADR\b/i;
  const devEn = /not implemented|not modeled|not modelled|not wired|\bhost\b|this build|this host|placeholder|\bpending\b|\bADR\b/i;
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key}`);
    assert.ok(en[key].trim().length > 0, `en ${key}`);
    assert.doesNotMatch(zh[key], devZh, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], devEn, `en ${key}`);
  }
  // The two reason keys exist in both catalogs too.
  for (const key of ['draw.kind.slice.hint', 'draw.kind.interfere.hint']) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
  }
  // User-facing wording names the real steps and the default.
  // The active-tool chip resolves `draw.slice` to `tool.draw.slice`; before this
  // round that key was missing from both catalogs, so the chip showed the raw
  // key instead of a name.
  assert.equal(toolLabelKey('draw.slice'), 'tool.draw.slice');
  assert.match(en['tool.draw.slice'], /Slice/i);
  assert.match(zh['tool.draw.slice'], /剖切/);
  assert.match(en['tool.prompt.slice.select_solid'], /closed solid/i);
  assert.match(zh['tool.prompt.slice.select_solid'], /闭合实体/);
  assert.match(en['tool.prompt.slice.first_point'], /first point/i);
  assert.match(zh['tool.prompt.slice.first_point'], /第一个点/);
  assert.match(en['tool.prompt.slice.ready'], /Enter/);
  assert.match(en['tool.prompt.slice.pick_object'], /planar 2D object/i);
  assert.match(zh['tool.prompt.slice.pick_object'], /平面二维对象/);
  assert.match(en['tool.prompt.slice.pick_surface'], /planar face/i);
  assert.match(zh['tool.prompt.slice.pick_surface'], /平面面/);
  assert.match(en['draw.kind.slice.hint'], /Object or Surface/);
  assert.match(zh['draw.kind.slice.hint'], /Object 或 Surface/);
  assert.match(en['status.tool_parameter.interfere_create'], /interference solids/i);
  assert.match(zh['status.tool_parameter.interfere_create'], /干涉实体/);
  assert.match(en['status.tool_parameter.interfere_create.hint'], /default is off/i);
  assert.match(zh['status.tool_parameter.interfere_create.hint'], /默认为关/);
});

test('interfereCreate is a command-scoped flag with the host wire key', () => {
  assert.equal(INTERFERE_CREATE_PARAMETER, 'interfereCreate');
  assert.deepEqual({ ...TOOL_PARAMETER_SPECS.interfereCreate }, {
    kind: 'flag',
    statusKey: 'interfereCreate',
    labelKey: 'status.tool_parameter.interfere_create',
    hintKey: 'status.tool_parameter.interfere_create.hint',
  });
  assert.deepEqual(SESSION_TOOL_PARAMETERS.INTERFERE, {
    command: 'INTERFERE',
    keys: ['interfereCreate'],
  });
  // No active-tool row owns it: the flag has no `draw.*` tool key.
  for (const [toolKey, entry] of Object.entries(TOOL_PARAMETERS)) {
    assert.equal(entry.keys.includes('interfereCreate'), false, toolKey);
  }
});

test('a toggle dispatches one cad_set_tool_parameter with {parameter, flag}', async () => {
  const calls = [];
  const invoke = async (...args) => { calls.push(args); return { accepted: true }; };
  assert.deepEqual(
    await setToolParameterFlag(invoke, 'interfereCreate', true),
    { kind: 'accepted' },
  );
  assert.deepEqual(
    await setToolParameterFlag(invoke, 'interfereCreate', false),
    { kind: 'accepted' },
  );
  assert.deepEqual(calls, [
    ['cad_set_tool_parameter', { parameter: 'interfereCreate', flag: true }],
    ['cad_set_tool_parameter', { parameter: 'interfereCreate', flag: false }],
  ]);
  // The wrong value kind is refused before IPC; the host would refuse it too.
  for (const number of [1, 0, 'true', null]) {
    const result = await setToolParameterNumber(() => assert.fail('wrong kind reached IPC'), 'interfereCreate', number);
    assert.equal(result.kind, 'refused');
  }
  assert.equal(
    (await setToolParameterFlag(() => assert.fail('non-boolean reached IPC'), 'interfereCreate', 1)).kind,
    'refused',
  );
});

test('the interfereCreate view mirrors the flag and the command admission gate', () => {
  const off = interferenceCreateView(true, false);
  assert.deepEqual(off, {
    kind: 'flag',
    key: 'interfereCreate',
    value: false,
    next: true,
    labelKey: 'status.tool_parameter.interfere_create',
    hintKey: 'status.tool_parameter.interfere_create.hint',
    inactive: false,
    disabled: false,
  });
  const on = interferenceCreateView(true, true);
  assert.equal(on.value, true);
  assert.equal(on.next, false);
  // The owning command's admission disables the toggle, exactly like an
  // active-tool parameter row; the caller may hand in the predicate itself.
  assert.equal(interferenceCreateView(false, false).disabled, true);
  assert.equal(interferenceCreateView(false, true).disabled, true);
  assert.equal(interferenceCreateView(command => command === 'INTERFERE', true).disabled, false);
  assert.equal(interferenceCreateView(command => command === 'SLICE', true).disabled, true);
  // A malformed value is not evidence of "on".
  assert.equal(interferenceCreateView(true, 'yes').value, false);
  assert.equal(interferenceCreateView(true, null).value, false);
});

test('the host cad_status projection is authoritative and the accepted write is the fallback', () => {
  resetInterfereCreate();
  try {
    // No projection, no write: the host's documented default (off).
    assert.equal(interfereCreateEnabled(), false);
    assert.equal(interfereCreateEnabled(null), false);
    assert.equal(interfereCreateEnabled({}), false);
    assert.equal(interfereCreateEnabled({ toolParameters: {} }), false);

    // An accepted write is visible while the host publishes no block/key.
    recordInterfereCreateWrite(true);
    assert.equal(interfereCreateEnabled(), true);
    assert.equal(interfereCreateEnabled({}), true, 'an absent block keeps the accepted write');
    assert.equal(
      interfereCreateEnabled({ toolParameters: {} }),
      true,
      'an absent key keeps the accepted write',
    );

    // The published projection wins over the fallback in both directions, so a
    // refresh shows the real session value (including a NEW/CLOSE reset).
    assert.equal(interfereCreateEnabled({ toolParameters: { interfereCreate: false } }), false);
    assert.equal(interfereCreateEnabled({ toolParameters: { interfereCreate: true } }), true);
    recordInterfereCreateWrite(false);
    assert.equal(
      interfereCreateEnabled({ toolParameters: { interfereCreate: true } }),
      true,
      'the real session value beats a stale accepted write',
    );
    // A non-boolean projection is not evidence of "on": the fallback is used.
    assert.equal(interfereCreateEnabled({ toolParameters: { interfereCreate: 'yes' } }), false);
  } finally {
    resetInterfereCreate();
  }
});

test('toolParameters parses tolerantly when absent and strictly when present', () => {
  const baseStatus = {
    documentLabel: 'plan.dwg', entityCount: 1, loading: false, importProgress: null,
    error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
    snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: true, canPlot: true, canFit: true,
    backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
    cursorWorld: null,
    selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
  };
  // Absent = not published (older host / no session): tolerated as undefined.
  assert.equal(parseCadStatus({ ...baseStatus }).toolParameters, undefined);
  // A present block carries real booleans; missing keys (an older host's
  // smaller flag set) and unknown boolean keys are tolerated.
  assert.deepEqual(
    parseCadStatus({ ...baseStatus, toolParameters: { interfereCreate: true, alignScale: false } }).toolParameters,
    { interfereCreate: true, alignScale: false },
  );
  assert.deepEqual(parseCadStatus({ ...baseStatus, toolParameters: {} }).toolParameters, {});
  assert.deepEqual(
    parseCadStatus({ ...baseStatus, toolParameters: { futureFlag: true } }).toolParameters,
    { futureFlag: true },
  );
  // A malformed block is a contract violation, never coerced into a switch state.
  for (const block of [
    null, [], 'on', 1,
    { interfereCreate: 1 }, { interfereCreate: 'true' }, { interfereCreate: 0 },
    { interfereCreate: null }, { alignScale: 'false' }, { futureFlag: 'on' },
  ]) {
    assert.throws(
      () => parseCadStatus({ ...baseStatus, toolParameters: block }),
      /CAD_STATUS_INVALID/,
      JSON.stringify(block),
    );
  }
});

test('an accepted toggle records the fallback and the next host projection is the shown value', async () => {
  resetInterfereCreate();
  try {
    const calls = [];
    const accepted = await setToolParameterFlag(
      async (...args) => { calls.push(args); return { accepted: true }; },
      'interfereCreate',
      true,
    );
    assert.deepEqual(accepted, { kind: 'accepted' });
    assert.deepEqual(calls, [['cad_set_tool_parameter', { parameter: 'interfereCreate', flag: true }]]);
    // The shell records the accepted write for the unpublished-status fallback.
    recordInterfereCreateWrite(true);
    assert.equal(interfereCreateEnabled({}), true, 'the fallback shows the accepted write');
    // The host's published projection is authoritative once its status lands in
    // both directions: the written value first, then the real session value
    // after a reset (NEW/CLOSE) — never the stale accepted write.
    assert.equal(interfereCreateEnabled({ toolParameters: { interfereCreate: true } }), true);
    assert.equal(interfereCreateEnabled({ toolParameters: { interfereCreate: false } }), false);
  } finally {
    resetInterfereCreate();
  }
});

test('only an accepted write changes the shown switch, starting from off', () => {
  resetInterfereCreate();
  assert.equal(interfereCreateEnabled(), false);
  let notifications = 0;
  const unsubscribe = subscribeInterfereCreate(() => { notifications += 1; });
  try {
    recordInterfereCreateWrite(true);
    assert.equal(interfereCreateEnabled(), true);
    assert.equal(notifications, 1);
    // Writing the same value again is not a change and does not notify.
    recordInterfereCreateWrite(true);
    assert.equal(notifications, 1);
    // A non-boolean never changes the switch.
    recordInterfereCreateWrite('yes');
    recordInterfereCreateWrite(0);
    assert.equal(interfereCreateEnabled(), true);
    assert.equal(notifications, 1);
    recordInterfereCreateWrite(false);
    assert.equal(interfereCreateEnabled(), false);
    assert.equal(notifications, 2);
    unsubscribe();
    recordInterfereCreateWrite(true);
    assert.equal(notifications, 2, 'an unsubscribed listener is not called');
  } finally {
    unsubscribe();
    resetInterfereCreate();
  }
  assert.equal(interfereCreateEnabled(), false);
});

test('the status bar renders the switch and the shell records only accepted writes', async () => {
  const bar = await readModule('components/StatusBar.tsx');
  // The rendered view comes from the shared builder and the shell's real
  // admission gate for the owning command; the flag value is the session echo.
  assert.ok(bar.includes("interferenceCreateView(shell.canCommand('INTERFERE'), interfereOn)"));
  assert.ok(bar.includes('subscribeInterfereCreate'));
  assert.ok(bar.includes('interfereCreateEnabled'));
  assert.ok(bar.includes('() => interfereCreateEnabled(shell.status)'), 'the bar reads the host projection');
  assert.ok(bar.includes('useSyncExternalStore('));
  // It renders only with a drawing open and uses the shared `ParameterFlag`
  // row through the one toggle channel.
  assert.ok(bar.includes('shell.documentVisible'));
  assert.ok(bar.includes('key="interfereCreate"'));
  assert.ok(bar.includes('view={interfereCreate}'));
  assert.ok(bar.includes('onToggle={shell.toggleToolParameter}'));
  // The bar stays a projection: no local state and no direct IPC of its own.
  assert.equal(bar.includes('useState'), false);
  assert.equal(bar.includes('invoke('), false);

  const shell = await readModule('shell/shell-value.ts');
  // Only an accepted write is recorded; a refused/failed one returns first and
  // leaves the shown value untouched.
  assert.ok(shell.includes('setToolParameterFlag(invoke, key, next)'));
  assert.ok(shell.includes('if (key === INTERFERE_CREATE_PARAMETER) recordInterfereCreateWrite(next);'));
  assert.ok(shell.includes("if (result.kind !== 'accepted')"), 'a refused/failed toggle returns before recording');
  assert.ok(shell.includes("import {\n  INTERFERE_CREATE_PARAMETER,\n  recordInterfereCreateWrite,\n} from '../tools/interference-create.ts';"));
});
