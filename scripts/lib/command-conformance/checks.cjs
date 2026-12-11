'use strict';

/*
 * One runnable check per requirement `kind`.
 *
 * Every check starts from a fresh document (`NEW`) so requirements cannot leak
 * state into one another, and every check returns the same shape:
 * `{ status: 'pass' | 'fail', expected, observed, evidence }`. A harness failure
 * (no browser, a broken page) is thrown and becomes `blocked` in the runner, not
 * a silent pass.
 */

const path = require('node:path');
const {
  invokeSession, readLayers, layerAssertions, readSettingsOrNull, settingsAssertions,
  statusPath, sameJson, startCommandSession,
} = require('./invoke.cjs');
const {
  callShellCommand,
  captureCanvas,
  clickFraction,
  confirmWithEnter,
  freshDocument,
  findNearCursorCoordinate,
  focusCanvas,
  moveFraction,
  partitionBox,
  readPromptText,
  readStatus,
  readStatusbarCoords,
  readVisibleAlerts,
  resetRouterState,
  selectAllRows,
  sessionAlive,
  submitRawLine,
  typeCommandName,
  waitForTool,
  canvasRect,
  parsePointLabel,
  parseNumber,
  sleep,
} = require('./session.cjs');
const { analyzePreviewDiff, MIN_CHANGED_PIXELS } = require('./pixels.cjs');

const DEFAULT_CLICK_FRACTIONS = Object.freeze([
  Object.freeze([0.32, 0.34]),
  Object.freeze([0.58, 0.46]),
  Object.freeze([0.44, 0.62]),
  Object.freeze([0.70, 0.58]),
]);

function fractions(list) {
  if (!Array.isArray(list)) return [];
  return list.map((entry, index) => {
    if (Array.isArray(entry) && entry.length === 2 && entry.every(Number.isFinite)) return entry;
    return DEFAULT_CLICK_FRACTIONS[index] ?? DEFAULT_CLICK_FRACTIONS[DEFAULT_CLICK_FRACTIONS.length - 1];
  });
}

function evidencePath(ctx, name) {
  if (!ctx.evidenceDir) return null;
  return path.join(ctx.evidenceDir, `${ctx.commandId}-${name}.png`);
}

function pass(expected, observed, evidence = null) {
  return { status: 'pass', expected, observed, evidence };
}

function fail(expected, observed, evidence = null) {
  return { status: 'fail', expected, observed, evidence };
}

function commandEntryFailure(command, entry) {
  return fail(
    { commandOffered: true },
    {
      command,
      mode: 'command-line-entry',
      submitted: false,
      completionRows: entry.rows,
      note: 'the command line has no exact completion row for this name; Enter would submit a different command',
    },
  );
}

async function startTool(page, ctx, check) {
  await freshDocument(page, ctx.timeout);
  const before = await readStatus(page);
  if (check.submitViaSession === true) {
    const started = await startCommandSession(page, check.command);
    if (!started.ok) return fail({ commandAccepted: true }, { command: check.command, error: started.error });
  } else {
    const entry = await typeCommandName(page, ctx.timeout, check.command);
    if (!entry.submitted) return commandEntryFailure(check.command, entry);
  }
  const tool = await waitForTool(page, ctx.timeout, check.expectToolKey
    ? { key: check.expectToolKey }
    : { prefix: check.expectToolPrefix ?? 'draw.' });
  const observed = {
    command: check.command,
    toolKey: tool?.key ?? null,
    points: tool?.points ?? null,
    entityCountBefore: before?.entityCount ?? null,
  };
  const expected = { toolKey: check.expectToolKey ?? check.expectToolPrefix ?? 'any draw.*' };
  return tool === null ? fail(expected, observed) : pass(expected, observed);
}

async function promptText(page, ctx, check) {
  await freshDocument(page, ctx.timeout);
  const box = await partitionBox(page);
  if (box === null) throw new Error('the CAD partition has no measurable box');
  const entry = await typeCommandName(page, ctx.timeout, check.command);
  if (!entry.submitted) return commandEntryFailure(check.command, entry);
  await waitForTool(page, ctx.timeout, { prefix: check.expectToolPrefix ?? 'draw.' });
  for (const [fx, fy] of fractions(check.clicks)) await clickFraction(page, box, fx, fy);
  await sleep(250);
  const text = await readPromptText(page);
  const patterns = Array.isArray(check.patterns) ? check.patterns : [];
  const matched = patterns.filter(pattern => new RegExp(pattern, 'i').test(text));
  const mode = check.match === 'any' ? 'any' : 'all';
  const ok = mode === 'any' ? matched.length > 0 : matched.length === patterns.length;
  const observed = {
    command: check.command,
    clicks: fractions(check.clicks),
    promptText: text.slice(0, 1200),
    matchedPatterns: matched,
  };
  return ok
    ? pass({ patterns, match: mode }, observed)
    : fail({ patterns, match: mode }, observed);
}

async function methodsAdvertised(page, ctx, check) {
  await freshDocument(page, ctx.timeout);
  const entry = await typeCommandName(page, ctx.timeout, check.command);
  if (!entry.submitted) return commandEntryFailure(check.command, entry);
  await waitForTool(page, ctx.timeout, { prefix: check.expectToolPrefix ?? 'draw.' });
  await sleep(250);
  const text = await readPromptText(page);
  const tokens = Array.isArray(check.tokens) ? check.tokens : [];
  const found = tokens.filter(token => new RegExp(`(^|[^A-Za-z0-9])${token.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}([^A-Za-z0-9]|$)`, 'i').test(text));
  const observed = { command: check.command, promptText: text.slice(0, 1200), foundTokens: found };
  return found.length === tokens.length
    ? pass({ tokens }, observed)
    : fail({ tokens }, observed);
}

async function methodStarts(page, ctx, check) {
  await freshDocument(page, ctx.timeout);
  const entry = await typeCommandName(page, ctx.timeout, check.command);
  if (!entry.submitted) return commandEntryFailure(check.command, entry);
  const base = await waitForTool(page, ctx.timeout, { prefix: check.baseToolPrefix ?? 'draw.' });
  await submitRawLine(page, ctx.timeout, check.option);
  await sleep(400);
  const after = await readStatus(page);
  const key = after?.tool?.key ?? null;
  const expected = check.expectToolPattern
    ? { toolPattern: check.expectToolPattern }
    : { toolKey: check.expectToolKey };
  const matches = check.expectToolPattern
    ? new RegExp(check.expectToolPattern, 'i').test(key ?? '')
    : key === check.expectToolKey;
  const observed = {
    command: check.command,
    option: check.option,
    baseToolKey: base?.key ?? null,
    toolKeyAfterOption: key,
    pointsAfterOption: after?.tool?.points ?? null,
  };
  return matches ? pass(expected, observed) : fail(expected, observed);
}

async function nearCursorCoordinate(page, ctx, check) {
  await freshDocument(page, ctx.timeout);
  const box = await partitionBox(page);
  if (box === null) throw new Error('the CAD partition has no measurable box');
  const entry = await typeCommandName(page, ctx.timeout, check.command);
  if (!entry.submitted) return commandEntryFailure(check.command, entry);
  await waitForTool(page, ctx.timeout, { prefix: check.expectToolPrefix ?? 'draw.' });
  const points = fractions(check.clicks);
  for (const [fx, fy] of points) await clickFraction(page, box, fx, fy);
  const probes = [
    { fx: 0.34, fy: 0.40 },
    { fx: 0.64, fy: 0.56 },
  ];
  const maxDistance = Number.isFinite(check.maxDistance) ? check.maxDistance : 170;
  // Hand the keyboard back to the drawing surface: the command line suspends the
  // pointer lane while it owns focus (a typing field must not leave a pressed
  // pointer behind), and dynamic input is a pointer affordance. This is the same
  // hand-back the Enter/confirm path performs.
  await focusCanvas(page);
  const found = [];
  const statusbar = [];
  for (const probe of probes) {
    await moveFraction(page, box, probe.fx, probe.fy);
    const point = {
      x: box.x + box.width * probe.fx,
      y: box.y + box.height * probe.fy,
    };
    found.push(await findNearCursorCoordinate(page, point, maxDistance));
    statusbar.push(await readStatusbarCoords(page));
  }
  const ok = found.every(list => list.length > 0)
    && found[0][0].text !== found[1][0].text;
  const observed = {
    command: check.command,
    probes,
    nearCursorLabels: found,
    statusbarCoords: statusbar,
    maxDistance,
  };
  const expected = { nearCursorLabelAtEachProbe: true, labelChanges: true };
  return ok ? pass(expected, observed) : fail(expected, observed);
}

async function statusbarCoordinate(page, ctx, check) {
  await freshDocument(page, ctx.timeout);
  const box = await partitionBox(page);
  if (box === null) throw new Error('the CAD partition has no measurable box');
  // A real user may hover first; the separate near-cursor check measures that.
  // This check pins the existing status-bar readout once the surface has had a
  // pointer-down, so a hover-only limitation is not mistaken for "no readout".
  if (check.clickFirst !== false) await clickFraction(page, box, 0.30, 0.34);
  const probes = [
    { fx: 0.32, fy: 0.36 },
    { fx: 0.66, fy: 0.58 },
  ];
  const observed = { probes, cursorWorld: [], text: [] };
  for (const probe of probes) {
    await moveFraction(page, box, probe.fx, probe.fy);
    await sleep(250);
    const status = await readStatus(page);
    observed.cursorWorld.push(status?.cursorWorld ?? null);
    observed.text.push(await readStatusbarCoords(page));
  }
  const finite = observed.cursorWorld.every(point => Array.isArray(point) && point.length === 3 && point.every(Number.isFinite));
  const changed = observed.text[0] !== observed.text[1];
  const placed = observed.text.every(text => typeof text === 'string' && !text.includes('\u2014'));
  const expected = { cursorWorldFinite: true, statusbarTextChanges: true, statusbarTextNotPlaceholder: true };
  const ok = finite && changed && placed;
  return ok ? pass(expected, observed) : fail(expected, observed);
}

async function typedCoordinate(page, ctx, check) {
  await freshDocument(page, ctx.timeout);
  const before = await readStatus(page);
  const beforeCount = before?.entityCount ?? 0;
  const entry = await typeCommandName(page, ctx.timeout, check.command);
  if (!entry.submitted) return commandEntryFailure(check.command, entry);
  await waitForTool(page, ctx.timeout, { prefix: check.expectToolPrefix ?? 'draw.' });
  const observed = {
    command: check.command,
    inputs: check.inputs,
    points: [],
    expectedPoints: check.expectedPoints ?? null,
    entityCountBefore: beforeCount,
    entityCountAfter: null,
    confirm: null,
    selectionRows: null,
    alerts: [],
  };
  const expectedPoints = Array.isArray(check.expectedPoints) ? check.expectedPoints : [];
  for (let index = 0; index < check.inputs.length; index += 1) {
    await submitRawLine(page, ctx.timeout, check.inputs[index]);
    await sleep(500);
    const status = await readStatus(page);
    const points = status?.tool?.points ?? null;
    observed.points.push(points);
    if (expectedPoints[index] !== undefined && points !== expectedPoints[index]) {
      observed.alerts = await readVisibleAlerts(page);
      observed.toolAfterInput = status?.tool?.key ?? null;
      return fail(
        { points: expectedPoints[index], input: check.inputs[index] },
        observed,
      );
    }
  }
  observed.confirm = await confirmWithEnter(page, Math.min(ctx.timeout, 6000));
  const after = await readStatus(page);
  observed.entityCountAfter = after?.entityCount ?? null;
  observed.alerts = await readVisibleAlerts(page);
  const entityGrew = typeof after?.entityCount === 'number' && after.entityCount > beforeCount;
  let entityOk = entityGrew;
  if (check.expectedEntity && entityGrew) {
    const selection = await selectAllRows(page, ctx.timeout);
    observed.selectionRows = selection?.rows ?? null;
    const start = selection?.rows?.find(row => row.key === 'start')?.value ?? null;
    const end = selection?.rows?.find(row => row.key === 'end')?.value ?? null;
    const startPoint = parsePointLabel(start);
    const endPoint = parsePointLabel(end);
    const tolerance = Number.isFinite(check.expectedEntity.tolerance) ? check.expectedEntity.tolerance : 1e-6;
    entityOk = selection?.count === 1
      && startPoint !== null && endPoint !== null
      && arraysClose(startPoint, check.expectedEntity.start, tolerance)
      && arraysClose(endPoint, check.expectedEntity.end, tolerance);
    observed.start = startPoint;
    observed.end = endPoint;
  }
  const expected = {
    points: expectedPoints,
    entityCountGreaterThan: beforeCount,
    entity: check.expectedEntity ?? null,
  };
  return entityOk ? pass(expected, observed) : fail(expected, observed);
}

async function typedValue(page, ctx, check) {
  await freshDocument(page, ctx.timeout);
  const before = await readStatus(page);
  const beforeCount = before?.entityCount ?? 0;
  const box = await partitionBox(page);
  if (box === null) throw new Error('the CAD partition has no measurable box');
  const entry = await typeCommandName(page, ctx.timeout, check.command);
  if (!entry.submitted) return commandEntryFailure(check.command, entry);
  await waitForTool(page, ctx.timeout, { prefix: check.expectToolPrefix ?? 'draw.' });
  for (const [fx, fy] of fractions(check.clicks)) await clickFraction(page, box, fx, fy);
  const beforeValue = await readStatus(page);
  await submitRawLine(page, ctx.timeout, check.value);
  await sleep(700);
  const after = await readStatus(page);
  const observed = {
    command: check.command,
    clicks: fractions(check.clicks),
    pointsBeforeValue: beforeValue?.tool?.points ?? null,
    value: check.value,
    toolAfterValue: after?.tool?.key ?? null,
    entityCountBefore: beforeCount,
    entityCountAfter: after?.entityCount ?? null,
    selectionRows: null,
    alerts: [],
  };
  observed.alerts = await readVisibleAlerts(page);
  let match = false;
  if (after?.tool == null && typeof after?.entityCount === 'number' && after.entityCount > beforeCount) {
    const selection = await selectAllRows(page, ctx.timeout);
    observed.selectionRows = selection?.rows ?? null;
    const row = selection?.rows?.find(item => item.key === check.rowKey);
    const value = parseNumber(row?.value);
    match = selection?.count === 1 && value !== null && Math.abs(value - check.expectedRowValue) <= (check.rowTolerance ?? 1e-4);
    observed.rowValue = value;
  }
  const expected = {
    saveValue: check.value,
    toolEnds: true,
    row: { key: check.rowKey, value: check.expectedRowValue },
  };
  return match ? pass(expected, observed) : fail(expected, observed);
}

async function optionEffect(page, ctx, check) {
  await freshDocument(page, ctx.timeout);
  const before = await readStatus(page);
  const beforeCount = before?.entityCount ?? 0;
  const box = await partitionBox(page);
  if (box === null) throw new Error('the CAD partition has no measurable box');
  const entry = await typeCommandName(page, ctx.timeout, check.command);
  if (!entry.submitted) return commandEntryFailure(check.command, entry);
  await waitForTool(page, ctx.timeout, { prefix: check.expectToolPrefix ?? 'draw.' });
  for (const [fx, fy] of fractions(check.clicks)) await clickFraction(page, box, fx, fy);
  const beforeOption = await readStatus(page);
  await submitRawLine(page, ctx.timeout, check.input);
  await sleep(650);
  const after = await readStatus(page);
  const observed = {
    command: check.command,
    clicks: fractions(check.clicks),
    input: check.input,
    pointsBeforeOption: beforeOption?.tool?.points ?? null,
    toolAfterOption: after?.tool?.key ?? null,
    pointsAfterOption: after?.tool?.points ?? null,
    entityCountBefore: beforeCount,
    entityCountAfter: after?.entityCount ?? null,
    alerts: [],
  };
  observed.alerts = await readVisibleAlerts(page);
  const delta = (after?.entityCount ?? beforeCount) - beforeCount;
  const checks = [];
  if (check.expectTool === 'none') checks.push(after?.tool == null);
  if (check.expectTool === 'active') checks.push(after?.tool != null);
  if (check.expectPoints !== undefined) checks.push(after?.tool?.points === check.expectPoints);
  if (check.minEntityDelta !== undefined) checks.push(delta >= check.minEntityDelta);
  if (check.maxEntityDelta !== undefined) checks.push(delta <= check.maxEntityDelta);
  const expected = {
    input: check.input,
    tool: check.expectTool ?? null,
    points: check.expectPoints ?? null,
    minEntityDelta: check.minEntityDelta ?? null,
    maxEntityDelta: check.maxEntityDelta ?? null,
  };
  return checks.every(Boolean) ? pass(expected, observed) : fail(expected, observed);
}

/**
 * Declarative multi-step workflow through the production chrome.
 *
 * The setup steps, the command and the picks all run through `#cad-command` and
 * real Playwright pointer events. The only non-pointer call is the session's own
 * `cad_set_tool_parameter` / `cad_set_tool_text` wire command, which is the
 * production typed-parameter/text channel (never a direct session mutation).
 */
async function workflow(page, ctx, check) {
  await freshDocument(page, ctx.timeout);
  const box = await partitionBox(page);
  const observed = {
    command: check.command ?? null,
    commandLine: check.commandLine ?? null,
    setup: [],
    parameters: {},
    entityCountBefore: null,
    entityCountAfter: null,
    entityDelta: null,
    toolAfter: null,
    selectionCount: null,
    alerts: [],
  };
  if (box === null) throw new Error('the CAD partition has no measurable box');
  for (const step of check.setup ?? []) {
    if (step.selectEntities !== undefined) {
      const result = await invokeSession(page, 'cad_select_entities', { entityIds: step.selectEntities });
      if (!result.ok) return fail({ selectionAccepted: true }, { ...observed, error: result.error });
      await sleep(250);
    }
    if (step.session !== undefined) {
      const result = await invokeSession(page, step.session.command, step.session.args ?? {});
      if (!result.ok || result.value?.accepted === false) {
        return fail({ setupSession: true }, { ...observed, error: result.error ?? null });
      }
      await sleep(400);
    }
    if (step.commandLine !== undefined) {
      await submitRawLine(page, ctx.timeout, step.commandLine);
      await sleep(600);
    } else if (step.sessionCommand !== undefined) {
      const result = await invokeSession(page, 'cad_command', { command: step.sessionCommand });
      if (!result.ok || result.value?.accepted !== true) {
        return fail({ setupSessionCommand: true }, { ...observed, error: result.error ?? null });
      }
      await sleep(600);
    } else if (step.command !== undefined) {
      const entry = await typeCommandName(page, ctx.timeout, step.command);
      if (!entry.submitted) return commandEntryFailure(step.command, entry);
      if (step.expectToolKey) await waitForTool(page, ctx.timeout, { key: step.expectToolKey });
      await sleep(250);
    }
    for (const [fx, fy] of fractions(step.clicks)) await clickFraction(page, box, fx, fy);
    if (Array.isArray(step.toolPoints)) {
      for (const point of step.toolPoints) {
        if (!Array.isArray(point) || point.length < 2) {
          return fail({ toolPoint: true }, { ...observed, error: 'toolPoints entries must be [x, y, z?]' });
        }
        const result = await invokeSession(page, 'cad_tool_point', {
          x: Number(point[0]), y: Number(point[1]), z: point.length > 2 ? Number(point[2]) : 0,
        });
        if (!result.ok || result.value?.accepted !== true) {
          return fail({ toolPoint: true }, { ...observed, error: result.error ?? 'tool point refused' });
        }
        await sleep(120);
      }
    }
    if (step.value !== undefined) await submitRawLine(page, ctx.timeout, String(step.value));
    if (step.text !== undefined) {
      const result = await invokeSession(page, 'cad_set_tool_text', { text: String(step.text) });
      if (!result.ok) return fail({ textAccepted: true }, { ...observed, error: result.error });
      await sleep(300);
    }
    if (step.enter === true) await confirmWithEnter(page, Math.min(ctx.timeout, 6000));
    if (step.selectAll === true) await selectAllRows(page, ctx.timeout);
    observed.setup.push(await readStatus(page));
  }
  if (check.selectAll === true) await selectAllRows(page, ctx.timeout);
  for (const [key, value] of Object.entries(check.parameters ?? {})) {
    const args = { parameter: key };
    if (typeof value === 'boolean') args.flag = value;
    else args.number = Number(value);
    const result = await invokeSession(page, 'cad_set_tool_parameter', args);
    observed.parameters[key] = result;
    if (!result.ok || result.value?.accepted !== true) {
      return fail({ parameterAccepted: key }, observed);
    }
    await sleep(150);
  }
  const needsCanvas = check.expectCanvasChanged === true || check.expectCanvasUnchanged === true;
  const canvasRectBox = needsCanvas ? await canvasRect(page) : null;
  let canvasBefore = null;
  if (needsCanvas) {
    if (canvasRectBox === null) throw new Error('the CAD canvas has no measurable box');
    await moveFraction(page, box, 0.95, 0.05);
    await sleep(250);
    canvasBefore = await captureCanvas(page, canvasRectBox);
  }
  const before = await readStatus(page);
  const beforeCount = before?.entityCount ?? 0;
  const rowKey = check.expectEntityRowChanged ?? null;
  const rowBefore = rowKey === null
    ? null
    : (before?.selection?.rows ?? []).find(row => row.key === rowKey)?.value ?? null;
  const statusPaths = Array.isArray(check.expectStatusChanged) ? check.expectStatusChanged : [];
  const selectionRowKey = check.expectSelectionRowChanged ?? null;
  const selectionRowBefore = selectionRowKey === null
    ? null
    : (before?.selection?.rows ?? []).find(row => row.key === selectionRowKey)?.value ?? null;
  if (check.sessionCommand !== undefined) {
    const result = await invokeSession(page, 'cad_command', { command: check.sessionCommand });
    if (!result.ok || result.value?.accepted !== true) {
      if (check.expectErrorPattern === undefined) {
        return fail({ commandAccepted: true }, { ...observed, error: result.error ?? null });
      }
      observed.error = result.error ?? null;
    }
    await sleep(700);
  } else if (check.commandLine !== undefined) {
    await submitRawLine(page, ctx.timeout, check.commandLine);
    await sleep(600);
  } else if (check.submitViaSession === true) {
    const result = await invokeSession(page, 'cad_command', { command: check.command });
    if (!result.ok || result.value?.accepted !== true) {
      return fail({ commandAccepted: true }, { ...observed, error: result.error ?? null });
    }
    if (check.expectToolKey) await waitForTool(page, ctx.timeout, { key: check.expectToolKey });
    await sleep(300);
  } else {
    const entry = await typeCommandName(page, ctx.timeout, check.command);
    if (!entry.submitted) return commandEntryFailure(check.command, entry);
    if (check.expectToolKey) await waitForTool(page, ctx.timeout, { key: check.expectToolKey });
    await sleep(300);
  }
  for (const [fx, fy] of fractions(check.clicks)) await clickFraction(page, box, fx, fy);
  if (check.distance !== undefined) await submitRawLine(page, ctx.timeout, String(check.distance));
  if (check.text !== undefined) {
    const result = await invokeSession(page, 'cad_set_tool_text', { text: String(check.text) });
    if (!result.ok) return fail({ textAccepted: true }, { ...observed, error: result.error });
    await sleep(300);
  }
  if (check.confirm !== false) await confirmWithEnter(page, Math.min(ctx.timeout, 6000));
  await sleep(400);
  let after = await readStatus(page);
  if (Array.isArray(check.postSelectEntities)) {
    const result = await invokeSession(page, 'cad_select_entities', { entityIds: check.postSelectEntities });
    if (!result.ok) {
      return fail({ postSelectEntities: true }, { ...observed, error: result.error ?? null });
    }
    await sleep(300);
    after = await readStatus(page);
  }
  const delta = (after?.entityCount ?? 0) - beforeCount;
  observed.entityCountBefore = beforeCount;
  observed.entityCountAfter = after?.entityCount ?? null;
  observed.entityDelta = delta;
  observed.toolAfter = after?.tool?.key ?? null;
  observed.selectionCount = after?.selection?.count ?? null;
  let rowAfter = null;
  if (rowKey !== null) {
    const selection = await selectAllRows(page, ctx.timeout);
    rowAfter = (selection?.rows ?? []).find(row => row.key === rowKey)?.value ?? null;
  }
  observed.rowBefore = rowBefore;
  observed.rowAfter = rowAfter;
  const selectionRowAfter = selectionRowKey === null
    ? null
    : (after?.selection?.rows ?? []).find(row => row.key === selectionRowKey)?.value ?? null;
  observed.selectionRowBefore = selectionRowBefore;
  observed.selectionRowAfter = selectionRowAfter;
  observed.statusBefore = {};
  observed.statusAfter = {};
  for (const path of statusPaths) {
    observed.statusBefore[path] = statusPath(before, path);
    observed.statusAfter[path] = statusPath(after, path);
  }
  observed.groupCount = Array.isArray(after?.groups) ? after.groups.length : null;
  let canvasAnalysis = null;
  if (needsCanvas) {
    if (check.reselectForCanvas === true) await selectAllRows(page, ctx.timeout);
    await moveFraction(page, box, 0.95, 0.05);
    await sleep(300);
    const canvasAfter = await captureCanvas(page, canvasRectBox);
    canvasAnalysis = await analyzePreviewDiff(
      page,
      canvasBefore.bytesRaw,
      canvasAfter.bytesRaw,
      canvasRectBox,
      { x: canvasRectBox.width * 0.95, y: canvasRectBox.height * 0.05 },
      { x: canvasRectBox.width * 0.05, y: canvasRectBox.height * 0.95 },
    );
    observed.canvas = canvasAnalysis;
  }
  observed.alerts = await readVisibleAlerts(page);
  const settingsAfter = check.expectSettings === undefined
    ? null
    : await readSettingsOrNull(page, observed);
  const wantsLayers = check.expectLayers !== undefined || check.expectLayerCount !== undefined;
  let layersAfter = null;
  if (wantsLayers) {
    const read = await readLayers(page);
    if (read.ok) {
      layersAfter = read.layers;
      observed.layers = read.layers;
      observed.activeLayer = read.active;
    } else {
      observed.layersError = read.error;
    }
  }
  const checks = [];
  if (check.expectedEntityDelta !== undefined) checks.push(delta === check.expectedEntityDelta);
  if (check.minEntityDelta !== undefined) checks.push(delta >= check.minEntityDelta);
  if (check.maxEntityDelta !== undefined) checks.push(delta <= check.maxEntityDelta);
  if (check.expectTool === 'none') checks.push(after?.tool == null);
  if (check.expectSelection !== undefined) checks.push(after?.selection?.count === check.expectSelection);
  if (rowKey !== null) {
    checks.push(rowBefore !== null && rowAfter !== null && rowAfter !== rowBefore);
  }
  if (check.expectGroupCount !== undefined) {
    checks.push(observed.groupCount === check.expectGroupCount);
  }
  for (const path of statusPaths) {
    checks.push(!sameJson(observed.statusBefore[path], observed.statusAfter[path]));
  }
  for (const [path, value] of Object.entries(check.expectStatus ?? {})) {
    checks.push(sameJson(statusPath(after, path), value));
  }
  for (const [path, length] of Object.entries(check.expectStatusLength ?? {})) {
    const actual = statusPath(after, path);
    checks.push(Array.isArray(actual) && actual.length === length);
  }
  if (selectionRowKey !== null) {
    checks.push(selectionRowBefore !== null && selectionRowAfter !== null
      && selectionRowBefore !== selectionRowAfter);
  }
  if (check.expectSelectionRow !== undefined) {
    const row = (after?.selection?.rows ?? [])
      .find(item => item.key === check.expectSelectionRow.key) ?? null;
    checks.push(row !== null
      && String(row.value) === String(check.expectSelectionRow.value));
  }
  if (check.expectAlertPattern !== undefined) {
    checks.push(observed.alerts.some(text => new RegExp(check.expectAlertPattern, 'i').test(text)));
  }
  if (check.expectErrorPattern !== undefined) {
    checks.push(typeof observed.error === 'string'
      && new RegExp(check.expectErrorPattern, 'i').test(observed.error));
  }
  checks.push(...layerAssertions(check, layersAfter));
  checks.push(...settingsAssertions(check, settingsAfter));
  if (check.expectCanvasChanged === true) {
    checks.push(canvasAnalysis !== null && canvasAnalysis.ok === true
      && canvasAnalysis.changedPixels >= (check.minChangedPixels ?? 20));
  }
  if (check.expectCanvasUnchanged === true) {
    checks.push(canvasAnalysis !== null && canvasAnalysis.ok === true
      && canvasAnalysis.changedPixels < (check.maxChangedPixels ?? 20));
  }
  const expected = {
    command: check.command ?? check.commandLine,
    entityDelta: check.expectedEntityDelta ?? null,
    toolEnds: check.expectTool === 'none' ? true : null,
  };
  return checks.length > 0 && checks.every(Boolean) ? pass(expected, observed) : fail(expected, observed);
}

/**
 * A payload-only command must refuse by name on the chrome line.
 *
 * Some command-layer implementations take a structured `CommandPayload` that
 * the command line does not carry (the 3D primitives are the current case). The
 * chrome path is still testable: typing the bare name must return the stable
 * `*.requires_points` refusal and must not create a partial entity.
 */
async function payloadRequired(page, ctx, check) {
  await freshDocument(page, ctx.timeout);
  const before = await readStatus(page);
  const entry = await typeCommandName(page, ctx.timeout, check.command);
  if (!entry.submitted) return commandEntryFailure(check.command, entry);
  await sleep(700);
  const after = await readStatus(page);
  const alerts = await readVisibleAlerts(page);
  const error = String(after?.error ?? '');
  const haystack = [error, ...alerts].join('\n');
  const found = new RegExp(check.pattern, 'i').test(haystack);
  const observed = {
    command: check.command,
    pattern: check.pattern,
    error,
    alerts,
    entityCountBefore: before?.entityCount ?? null,
    entityCountAfter: after?.entityCount ?? null,
    toolAfter: after?.tool?.key ?? null,
    matched: found,
  };
  const expected = {
    namedRefusal: check.pattern,
    entityCountUnchanged: true,
  };
  const ok = found
    && after?.entityCount === before?.entityCount
    && after?.tool == null;
  return ok ? pass(expected, observed) : fail(expected, observed);
}

async function previewColor(page, ctx, check) {
  await freshDocument(page, ctx.timeout);
  const box = await partitionBox(page);
  const rect = await canvasRect(page);
  if (box === null || rect === null) throw new Error('the CAD canvas has no measurable box');
  const entry = await typeCommandName(page, ctx.timeout, check.command);
  if (!entry.submitted) return commandEntryFailure(check.command, entry);
  await waitForTool(page, ctx.timeout, { prefix: check.expectToolPrefix ?? 'draw.' });
  const [first, second] = fractions(check.clicks).length >= 2
    ? fractions(check.clicks)
    : [[0.34, 0.36], [0.64, 0.56]];
  await clickFraction(page, box, first[0], first[1]);
  const afterClick = await readStatus(page);
  if ((afterClick?.tool?.points ?? 0) < 1) {
    return fail(
      { firstPickAccepted: true },
      { command: check.command, pointsAfterFirstClick: afterClick?.tool?.points ?? null, tool: afterClick?.tool?.key ?? null },
    );
  }
  await sleep(250);
  const beforeShot = await captureCanvas(page, rect, evidencePath(ctx, 'preview-before'));
  await moveFraction(page, box, second[0], second[1]);
  await sleep(450);
  const afterShot = await captureCanvas(page, rect, evidencePath(ctx, 'preview-after'));
  const local = point => ({
    x: box.x + box.width * point[0] - rect.x,
    y: box.y + box.height * point[1] - rect.y,
  });
  const analysis = await analyzePreviewDiff(page, beforeShot.bytesRaw, afterShot.bytesRaw, rect, local(first), local(second));
  const visible = analysis.ok === true && analysis.changedPixels >= (check.minChangedPixels ?? MIN_CHANGED_PIXELS);
  const red = analysis.ok === true && analysis.redShare >= (check.minRedShare ?? 0.55);
  const observed = {
    command: check.command,
    firstPick: first,
    secondPick: second,
    analysis,
  };
  if (beforeShot.file) observed.screenshots = { before: beforeShot.file, after: afterShot.file };
  const expected = check.requireRed
    ? { previewVisible: true, previewRedShareAtLeast: check.minRedShare ?? 0.55 }
    : { previewVisible: true };
  const ok = check.requireRed ? visible && red : visible;
  return ok ? pass(expected, observed, observed.screenshots) : fail(expected, observed, observed.screenshots);
}

async function selectionCommand(page, ctx, check) {
  await freshDocument(page, ctx.timeout);
  const box = await partitionBox(page);
  if (box === null) throw new Error('the CAD partition has no measurable box');
  await typeCommandName(page, ctx.timeout, 'LINE');
  await waitForTool(page, ctx.timeout, { key: 'draw.line' });
  await clickFraction(page, box, 0.30, 0.34);
  await clickFraction(page, box, 0.55, 0.44);
  await confirmWithEnter(page, Math.min(ctx.timeout, 6000));
  const before = await readStatus(page);
  const beforeSelection = await selectAllRows(page, ctx.timeout);
  const beforeCount = before?.entityCount ?? 0;
  const beforeRows = beforeSelection?.rows ?? [];
  const beforeStart = beforeRows.find(row => row.key === 'start')?.value ?? null;
  const beforeLength = beforeRows.find(row => row.key === 'length')?.value ?? null;
  const observed = {
    command: check.command,
    entityCountBefore: beforeCount,
    selectionBefore: beforeSelection,
    toolBefore: null,
    entityCountAfter: null,
    selectionAfter: null,
    alerts: [],
  };
  if (beforeSelection?.count !== 1) {
    return fail({ preselectedLine: 1 }, observed);
  }
  await typeCommandName(page, ctx.timeout, check.command);
  await sleep(500);
  const transformTools = {
    moved: 'draw.move',
    copied: 'draw.copy',
    rotated: 'draw.rotate',
    scaled: 'draw.scale',
    mirrored: 'draw.mirror',
    offset: 'draw.offset',
  };
  const transform = Object.prototype.hasOwnProperty.call(transformTools, check.expect);
  if (transform) {
    const tool = await waitForTool(page, ctx.timeout, { key: transformTools[check.expect] });
    observed.toolBefore = tool?.key ?? null;
    // OFFSET's distance is the typed tool value, not a command-line line; the
    // capture then takes one side/distance point. The other transforms take a
    // base point and then a point/angle.
    if (check.distance !== undefined) {
      const distance = await invokeSession(page, 'cad_tool_value', { number: Number(check.distance) });
      observed.distance = distance;
      if (!distance.ok || distance.value?.accepted !== true) {
        return fail({ distanceAccepted: Number(check.distance) }, observed);
      }
      await sleep(300);
    }
    for (const [fx, fy] of fractions(check.clicks)) await clickFraction(page, box, fx, fy);
    await confirmWithEnter(page, Math.min(ctx.timeout, 6000));
  } else {
    await sleep(300);
  }
  const after = await readStatus(page);
  observed.entityCountAfter = after?.entityCount ?? null;
  observed.alerts = await readVisibleAlerts(page);
  if (transform) {
    const afterSelection = await selectAllRows(page, ctx.timeout);
    observed.selectionAfter = afterSelection;
    const afterRows = afterSelection?.rows ?? [];
    const afterStart = afterRows.find(row => row.key === 'start')?.value ?? null;
    const afterLength = afterRows.find(row => row.key === 'length')?.value ?? null;
    observed.beforeStart = beforeStart;
    observed.afterStart = afterStart;
    observed.beforeLength = beforeLength;
    observed.afterLength = afterLength;
    const unchanged = after?.entityCount === beforeCount;
    const grewByOne = after?.entityCount === beforeCount + 1;
    let ok = false;
    if (check.expect === 'moved' || check.expect === 'rotated') {
      ok = afterSelection?.count === 1
        && afterStart !== null && beforeStart !== null && afterStart !== beforeStart
        && unchanged;
    } else if (check.expect === 'scaled') {
      ok = afterSelection?.count === 1
        && afterLength !== null && beforeLength !== null && afterLength !== beforeLength
        && unchanged;
    } else if (check.expect === 'copied' || check.expect === 'mirrored' || check.expect === 'offset') {
      ok = grewByOne && after?.tool == null;
    }
    const expected = { transform: check.expect, entityCountBefore: beforeCount, entityCountAfter: after?.entityCount ?? null };
    return ok ? pass(expected, observed) : fail(expected, observed);
  }
  const ok = typeof after?.entityCount === 'number'
    && after.entityCount < beforeCount
    && after?.selection?.count === 0;
  return ok
    ? pass({ erased: true, selectionEmpty: true }, observed)
    : fail({ erased: true, selectionEmpty: true }, observed);
}

async function createMode(page, ctx, check) {  await freshDocument(page, ctx.timeout);
  const before = await readStatus(page);
  const beforeCount = before?.entityCount ?? 0;
  const box = await partitionBox(page);
  if (box === null) throw new Error('the CAD partition has no measurable box');
  if (check.submitViaSession === true) {
    const started = await startCommandSession(page, check.command);
    if (!started.ok) return fail({ commandAccepted: true }, { command: check.command, error: started.error });
  } else {
    const entry = await typeCommandName(page, ctx.timeout, check.command);
    if (!entry.submitted) return commandEntryFailure(check.command, entry);
  }
  const tool = await waitForTool(page, ctx.timeout, check.expectToolKey
    ? { key: check.expectToolKey }
    : { prefix: check.expectToolPrefix ?? 'draw.' });
  const clicks = fractions(check.clicks);
  for (const [fx, fy] of clicks) await clickFraction(page, box, fx, fy);
  const pending = await readStatus(page);
  const confirmed = await confirmWithEnter(page, Math.min(ctx.timeout, 6000));
  const after = await readStatus(page);
  const observed = {
    command: check.command,
    toolKey: tool?.key ?? null,
    pointsBeforeConfirm: pending?.tool?.points ?? null,
    clicks,
    confirmEndedTool: confirmed,
    entityCountBefore: beforeCount,
    entityCountAfter: after?.entityCount ?? null,
    toolAfterConfirm: after?.tool?.key ?? null,
    alerts: [],
  };
  observed.alerts = await readVisibleAlerts(page);
  const ok = typeof after?.entityCount === 'number'
    && after.entityCount > beforeCount
    && after?.tool == null;
  const expected = { entityCountGreaterThan: beforeCount, toolEnds: true };
  return ok ? pass(expected, observed) : fail(expected, observed);
}

function arraysClose(a, b, tolerance) {
  if (!Array.isArray(a) || !Array.isArray(b) || a.length !== b.length) return false;
  return a.every((value, index) => Math.abs(value - b[index]) <= tolerance);
}

/**
 * Fast catalog check: is the official name routed by the shared shell gate?
 *
 * This deliberately bypasses the completion list (the deep specs own the chrome
 * path). A name the gate does not admit is a real failure for every command the
 * coverage document calls implemented/partial; a session-side named refusal is a
 * routed path and is recorded as such.
 */
async function routerSmoke(page, ctx, check) {
  const reset = await resetRouterState(page);
  const result = await callShellCommand(page, check.command);
  let answer = null;
  if (result.ok && typeof result.answer === 'string') {
    try {
      answer = JSON.parse(result.answer);
    } catch (error) {
      answer = null;
    }
  }
  const accepted = answer?.accepted === true;
  const error = result.ok ? null : result.error;
  const unadmitted = typeof error === 'string'
    && error.startsWith('unsupported-runtime: cad_command')
    && /unsupported CAD command:/i.test(error);
  const expected = check.expected ?? 'admitted';
  const observed = {
    command: check.command,
    expected,
    projectStatus: check.projectStatus ?? null,
    resetFreshAccepted: reset.fresh.ok === true,
    accepted,
    answer: result.ok ? result.answer : null,
    error,
  };
  if (typeof error === 'string' && /RuntimeError: unreachable|no live CAD session/i.test(error)) {
    observed.mode = 'session-crash';
    observed.sessionAlive = await sessionAlive(page);
    return fail({ routed: true, sessionSurvives: true }, observed);
  }
  if (expected === 'same-name') {
    observed.mode = accepted ? 'accepted-different-meaning' : unadmitted ? 'not-offered' : 'named-refusal';
    return pass({ routed: 'accepted or same-name not-offered' }, observed);
  }
  if (accepted) {
    observed.mode = 'accepted';
    return pass({ routed: true }, observed);
  }
  if (unadmitted) {
    observed.mode = 'not-in-vocabulary';
    return fail({ routed: true, notInVocabulary: false }, observed);
  }
  observed.mode = 'named-refusal';
  return pass({ routed: true, namedRefusalAllowed: true }, observed);
}

/**
 * Chrome-local catalog check: the typed word opens/uses a chrome surface.
 *
 * These names never reach `cad_command`; the real production path is the
 * command line's local-selector predicate. The check records the typed entry and
 * the absence of an "unsupported" sentence; the surface's own behaviour is
 * outside this smoke profile.
 */
async function chromeSmoke(page, ctx, check) {
  await freshDocument(page, ctx.timeout);
  const before = await readStatus(page);
  const entry = await typeCommandName(page, ctx.timeout, check.command);
  if (!entry.submitted) return commandEntryFailure(check.command, entry);
  await sleep(650);
  const after = await readStatus(page);
  const alerts = await readVisibleAlerts(page);
  const dialogs = await page.locator('[role="dialog"]').count().catch(() => 0);
  const unsupported = alerts.some(text => /not supported|unsupported-runtime: cad_command|command\.unsupported/i.test(text));
  const observed = {
    command: check.command,
    projectStatus: check.projectStatus ?? null,
    offered: entry.offered,
    completionRows: entry.rows,
    toolBefore: before?.tool?.key ?? null,
    toolAfter: after?.tool?.key ?? null,
    entityCountBefore: before?.entityCount ?? null,
    entityCountAfter: after?.entityCount ?? null,
    dialogs,
    alerts,
  };
  // Clean up the surface this selector may have opened before the next check.
  await page.keyboard.press('Escape').catch(() => {});
  await page.waitForTimeout(80);
  await page.keyboard.press('Escape').catch(() => {});
  observed.dialogsAfterEscape = await page.locator('[role="dialog"]').count().catch(() => 0);
  return unsupported
    ? fail({ offered: true, noUnsupportedSentence: true }, observed)
    : pass({ offered: true, noUnsupportedSentence: true }, observed);
}

async function runCheck(page, ctx, check) {
  switch (check.kind) {
    case 'start-tool': return startTool(page, ctx, check);
    case 'prompt-text': return promptText(page, ctx, check);
    case 'methods-advertised': return methodsAdvertised(page, ctx, check);
    case 'method-starts': return methodStarts(page, ctx, check);
    case 'near-cursor-coordinate': return nearCursorCoordinate(page, ctx, check);
    case 'statusbar-coordinate': return statusbarCoordinate(page, ctx, check);
    case 'typed-coordinate': return typedCoordinate(page, ctx, check);
    case 'typed-value': return typedValue(page, ctx, check);
    case 'option-effect': return optionEffect(page, ctx, check);
    case 'preview-color': return previewColor(page, ctx, check);
    case 'create-mode': return createMode(page, ctx, check);
    case 'selection-command': return selectionCommand(page, ctx, check);
    case 'workflow': return workflow(page, ctx, check);
    case 'payload-required': return payloadRequired(page, ctx, check);
    case 'router-smoke': return routerSmoke(page, ctx, check);
    case 'chrome-smoke': return chromeSmoke(page, ctx, check);
    default: throw new Error(`unknown check kind ${check.kind}`);
  }
}

module.exports = { runCheck };
