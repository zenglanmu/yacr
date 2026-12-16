// Tool/driver contract tests against an in-memory fake CAD host.
//
// These tests pin the drive order the real host requires: wait for each queued
// step to become visible, never batch a point/parameter/text with CONFIRM, and
// read created entity ids from cad_outliner. The fake host mimics the wire
// shapes and the capture state machine; it is not a kernel/geometry test.

import test from 'node:test';
import assert from 'node:assert/strict';

import { createAgentRegistry } from '../../../plugins/ai-agent/src/registry.ts';
import { createAgentToolState } from '../../../plugins/ai-agent/src/registry.ts';

function clone(value) {
  return JSON.parse(JSON.stringify(value));
}

function createFakeHost(domain) {
  let revision = 0;
  let entitySeq = 0;
  let rows = [];
  let selection = [];
  let tool = null;
  let logSeq = 1;
  let logs = [];
  let error = null;
  let view = { mode: '3d', projection: 'perspective', eye: [0, -10, 10], target: [0, 0, 0], up: [0, 0, 1] };
  let camera = {
    eye: [0, -10, 10],
    target: [0, 0, 0],
    up: [0, 0, 1],
    projection: { kind: 'perspective', verticalFovRadians: 0.7853981633974483 },
    mode: '3d',
  };
  const calls = [];

  function pushLog(kind, command = null, code = null) {
    logs.push({ sequence: logSeq++, kind, command, code });
  }

  function addEntity(label) {
    entitySeq += 1;
    const id = entitySeq;
    rows.push({
      kind: 'entity',
      id,
      label: `${label} #${id}`,
      parentGroup: null,
      depth: 0,
      hidden: false,
      hasChildren: false,
      selectable: true,
      selectIds: [id],
    });
    revision += 1;
    return id;
  }

  const arities = {
    'draw.rectang': 2,
    'draw.circle': 2,
    'draw.arc': 3,
    'draw.dimlinear': 3,
    'draw.move': 2,
    'draw.copy': 2,
    'draw.rotate': 2,
    'draw.scale': 3,
  };

  function startTool(command) {
    const map = {
      LINE: { key: 'draw.line', openEnded: true, ready: true },
      PLINE: { key: 'draw.polyline', openEnded: true, ready: true },
      RECTANG: { key: 'draw.rectang', openEnded: false, ready: false },
      CIRCLE: { key: 'draw.circle', openEnded: false, ready: false },
      ARC: { key: 'draw.arc', openEnded: false, ready: false },
      TEXT: { key: 'draw.text', openEnded: false, ready: false },
      DIMLINEAR: { key: 'draw.dimlinear', openEnded: false, ready: false },
      EXTRUDE: { key: 'draw.extrude', openEnded: false, ready: true },
      MOVE: { key: 'draw.move', openEnded: false, ready: false },
      COPY: { key: 'draw.copy', openEnded: false, ready: false },
      ROTATE: { key: 'draw.rotate', openEnded: false, ready: false },
      SCALE: { key: 'draw.scale', openEnded: false, ready: false },
    };
    const entry = map[command];
    if (!entry) return;
    tool = {
      key: entry.key,
      points: 0,
      ready: entry.ready,
      openEnded: entry.openEnded,
      awaiting_text: false,
      params: entry.key === 'draw.extrude' ? { extrudeDistance: 0 } : {},
    };
    if (command === 'EXTRUDE') {
      if (selection.length === 0) tool.ready = false;
    }
  }

  function finishTool() {
    if (tool === null) return;
    const key = tool.key;
    if (key === 'draw.rectang' || key === 'draw.polyline') addEntity('AcDbPolyline');
    else if (key === 'draw.line') addEntity('AcDbLine');
    else if (key === 'draw.circle') addEntity('AcDbCircle');
    else if (key === 'draw.arc') addEntity('AcDbArc');
    else if (key === 'draw.dimlinear') addEntity('AcDbDimension');
    else if (key === 'draw.extrude') {
      if (typeof tool.params.extrudeDistance !== 'number' || tool.params.extrudeDistance === 0) {
        pushLog('error', null, 'extrude.distance_invalid');
        throw new Error('extrude.distance_invalid: distance was not set');
      }
      addEntity('AcDb3dSolid');
    } else if (key === 'draw.copy') {
      for (let index = 0; index < selection.length; index += 1) addEntity('AcDbCopy');
    }
    tool = null;
  }

  async function invoke(name, args = {}) {
    calls.push([name, clone(args)]);
    switch (name) {
      case 'cad_status':
        return {
          documentLabel: 'fake',
          entityCount: rows.length,
          error,
          selection: {
            count: selection.length,
            empty: selection.length === 0,
            rows: [],
            mixedKeys: [],
            text: null,
            text_multiline: false,
          },
          tool: tool === null ? null : clone(tool),
          commandLog: clone(logs),
          popup: null,
          loading: false,
          applicationDomain: domain,
          view: clone(view),
          make2dProgress: null,
        };
      case 'cad_outliner':
        return {
          revision,
          rows: clone(rows),
          total: rows.length,
          truncated: false,
        };
      case 'cad_select_entities': {
        const ids = args.entityIds;
        if (!Array.isArray(ids) || ids.length === 0) throw new Error('selection.empty');
        for (const id of ids) {
          if (!rows.some(row => row.id === id)) throw new Error(`selection.unknown_entity: ${id}`);
        }
        selection = [...ids];
        if (tool !== null) tool = null;
        return { accepted: true };
      }
      case 'cad_tool_point': {
        if (tool === null) throw new Error('tool.no_active');
        tool.points += 1;
        if (tool.key === 'draw.text' && tool.points === 1) {
          tool.awaiting_text = true;
          tool.ready = false;
        } else {
          const arity = arities[tool.key];
          tool.ready = arity === undefined ? tool.points >= 2 : tool.points >= arity;
        }
        return { accepted: true };
      }
      case 'cad_set_tool_parameter': {
        if (tool === null) throw new Error('tool.no_active');
        tool.params[args.parameter] = args.number;
        return { accepted: true };
      }
      case 'cad_tool_option': {
        if (tool === null) throw new Error('tool.no_active');
        if (args.option === 'close') {
          if (tool.points < 2) throw new Error('tool.not_ready');
          addEntity('AcDbLine');
          tool = null;
        }
        return { accepted: true };
      }
      case 'cad_set_tool_text': {
        if (tool === null || !tool.awaiting_text) throw new Error('tool.awaiting_text');
        addEntity('AcDbText');
        tool = null;
        return { accepted: true };
      }
      case 'cad_command': {
        const command = String(args.command).trim().toUpperCase();
        pushLog('command', command);
        if (command === 'CONFIRM') {
          if (tool === null) throw new Error('tool.no_active');
          if (tool.awaiting_text) throw new Error('tool.awaiting_text');
          finishTool();
          return { accepted: true };
        }
        if (command === 'CANCEL') {
          tool = null;
          return { accepted: true };
        }
        if (command === 'ERASE') {
          if (selection.length === 0) throw new Error('erase.needs_selection');
          const remove = new Set(selection);
          rows = rows.filter(row => !remove.has(row.id));
          selection = [];
          revision += 1;
          return { accepted: true };
        }
        if (command === 'UNDO' || command === 'REDO') return { accepted: true };
        startTool(command);
        return { accepted: true };
      }
      case 'cad_api_call': {
        if (args.operation === 'editor.camera') return { ok: true, value: { camera: clone(camera) } };
        if (args.operation === 'editor.currentSelection') {
          return { ok: true, value: { objectIds: selection.map(String) } };
        }
        return { ok: false, error: 'unsupported-runtime: cad_api.test' };
      }
      case 'cad_set_view': {
        if (args.camera) {
          camera = clone(args.camera);
          view = {
            mode: camera.mode,
            projection: camera.projection.kind,
            eye: camera.eye,
            target: camera.target,
            up: camera.up,
          };
        } else if (args.preset) {
          const mode = args.preset === 'plan' ? '2d' : '3d';
          camera = mode === '2d'
            ? { ...camera, eye: [0, 0, 100], target: [0, 0, 0], up: [0, 1, 0], mode: '2d', projection: { kind: 'orthographic', scale: 1 } }
            : { ...camera, eye: [10, -10, 10], target: [0, 0, 0], up: [0, 0, 1], mode: '3d', projection: { kind: 'perspective', verticalFovRadians: 0.7853981633974483 } };
          view = { mode: camera.mode, projection: camera.projection.kind, eye: camera.eye, target: camera.target, up: camera.up };
        }
        return { accepted: true };
      }
      case 'cad_standard_view': {
        const mode = args.view === 'top' ? '2d' : '3d';
        view = {
          ...view,
          mode,
          eye: mode === '2d' ? [0, 0, 100] : [10, -10, 10],
          target: [0, 0, 0],
          up: mode === '2d' ? [0, 1, 0] : [0, 0, 1],
        };
        camera = {
          ...camera,
          eye: view.eye,
          target: view.target,
          up: view.up,
          mode,
          projection: mode === '2d'
            ? { kind: 'orthographic', scale: 1 }
            : { kind: 'perspective', verticalFovRadians: 0.7853981633974483 },
        };
        return { accepted: true };
      }
      case 'cad_capture':
        return { width: 4, height: 3, pngBase64: 'iVBORw0KGgo=' };
      case 'cad_layers':
        return { layers: [], active: '0', overridden: 0 };
      default:
        throw new Error(`unsupported fake command: ${name}`);
    }
  }

  return { invoke, calls, rows: () => clone(rows) };
}

function contextFor(registry, host) {
  let clock = 0;
  return {
    domain: registry.domain.id,
    invoke: host.invoke,
    state: registry.state,
    sleep: async () => {},
    now: () => { clock += 5; return clock; },
  };
}

test('draw_rectangle waits for both RECTANG points before CONFIRM and returns the created id', async () => {
  const host = createFakeHost('cad2d');
  const registry = createAgentRegistry('cad2d');
  const ctx = contextFor(registry, host);
  await registry.dispatch('load_tool_pack', { pack: 'draw' }, ctx);
  const result = await registry.dispatch('draw_rectangle', {
    origin: [1, 2], width: 10, height: 5,
  }, ctx);
  const payload = JSON.parse(result.text);
  assert.deepEqual(payload.createdIds, [1]);
  assert.equal(payload.entityCount, 1);
  const nameArgs = host.calls.map(([name, args]) => [name, args]);
  const commandNames = nameArgs.filter(([name]) => name === 'cad_command').map(([, args]) => args.command);
  assert.deepEqual(commandNames, ['RECTANG', 'CONFIRM']);
  const points = nameArgs.filter(([name]) => name === 'cad_tool_point').map(([, args]) => [args.x, args.y]);
  assert.deepEqual(points, [[1, 2], [11, 7]]);
  const confirmIndex = host.calls.findIndex(([name, args]) => name === 'cad_command' && args.command === 'CONFIRM');
  const lastPointIndex = host.calls.map(([name]) => name).lastIndexOf('cad_tool_point');
  assert.ok(confirmIndex > lastPointIndex, 'CONFIRM must be sent only after the points are observed');
});

test('create_box_mass draws a rectangle, selects its id, extrudes it and returns the new body id', async () => {
  const host = createFakeHost('concept');
  const registry = createAgentRegistry('concept');
  const ctx = contextFor(registry, host);
  await registry.dispatch('load_tool_pack', { pack: 'massing' }, ctx);
  const result = await registry.dispatch('create_box_mass', {
    origin: [0, 0], width: 12, depth: 8, height: 20,
  }, ctx);
  const payload = JSON.parse(result.text);
  assert.deepEqual(payload.profileIds, [1]);
  assert.deepEqual(payload.bodyIds, [2]);
  assert.equal(payload.entityCount, 2);
  assert.equal(host.rows()[1].label.includes('AcDb3dSolid'), true);
  const select = host.calls.find(([name]) => name === 'cad_select_entities');
  assert.deepEqual(select[1].entityIds, [1]);
  const commands = host.calls.filter(([name]) => name === 'cad_command').map(([, args]) => args.command);
  assert.deepEqual(commands, ['RECTANG', 'CONFIRM', 'EXTRUDE', 'CONFIRM']);
  const parameter = host.calls.find(([name]) => name === 'cad_set_tool_parameter');
  assert.deepEqual(parameter[1], { parameter: 'extrudeDistance', number: 20 });
  const parameterIndex = host.calls.findIndex(([name]) => name === 'cad_set_tool_parameter');
  const lastConfirm = host.calls.map(([name, args]) => name === 'cad_command' && args.command === 'CONFIRM').lastIndexOf(true);
  assert.ok(parameterIndex < lastConfirm, 'extrude distance must be observed before CONFIRM');
});

test('draw_text sends the terminal text after awaiting_text and never sends CONFIRM', async () => {
  const host = createFakeHost('cad2d');
  const registry = createAgentRegistry('cad2d');
  const ctx = contextFor(registry, host);
  await registry.dispatch('load_tool_pack', { pack: 'draw' }, ctx);
  const result = await registry.dispatch('draw_text', { position: [5, 6], text: 'Hello' }, ctx);
  const payload = JSON.parse(result.text);
  assert.deepEqual(payload.createdIds, [1]);
  const commands = host.calls.filter(([name]) => name === 'cad_command').map(([, args]) => args.command);
  assert.deepEqual(commands, ['TEXT']);
  assert.ok(host.calls.some(([name, args]) => name === 'cad_set_tool_text' && args.text === 'Hello'));
});

test('draw_line with closed=true closes the capture back to the first point', async () => {
  const host = createFakeHost('cad2d');
  const registry = createAgentRegistry('cad2d');
  const ctx = contextFor(registry, host);
  await registry.dispatch('load_tool_pack', { pack: 'draw' }, ctx);
  const result = await registry.dispatch('draw_line', {
    points: [[0, 0], [10, 0], [10, 10]], closed: true,
  }, ctx);
  const payload = JSON.parse(result.text);
  assert.equal(payload.entityCount, 1);
  assert.ok(host.calls.some(([name, args]) => name === 'cad_tool_option' && args.option === 'close'));
  const commands = host.calls.filter(([name]) => name === 'cad_command').map(([, args]) => args.command);
  assert.deepEqual(commands, ['LINE']);
});

test('universal capture_view returns an image and camera; set_camera round-trips', async () => {
  const host = createFakeHost('concept');
  const registry = createAgentRegistry('concept');
  const ctx = contextFor(registry, host);
  const capture = await registry.dispatch('capture_view', {}, ctx);
  assert.equal(capture.images.length, 1);
  assert.equal(capture.images[0].mimeType, 'image/png');
  assert.match(capture.text, /"width": 4/);

  const target = {
    eye: [1, 2, 3],
    target: [0, 0, 0],
    up: [0, 0, 1],
    projection: { kind: 'perspective', verticalFovRadians: 0.6 },
    mode: '3d',
  };
  await registry.dispatch('set_camera', target, ctx);
  const read = await registry.dispatch('get_camera', {}, ctx);
  assert.deepEqual(JSON.parse(read.text).camera, target);
});

test('unknown/invalid arguments are explicit errors, not silent coercion', async () => {
  const host = createFakeHost('cad2d');
  const registry = createAgentRegistry('cad2d');
  const ctx = contextFor(registry, host);
  await registry.dispatch('load_tool_pack', { pack: 'draw' }, ctx);
  await assert.rejects(
    registry.dispatch('draw_rectangle', { origin: [0, 0], width: 0, height: 5 }, ctx),
    /agent\.invalid_args: width and height must be non-zero/,
  );
  await assert.rejects(
    registry.dispatch('draw_circle', { center: [0, 0], radius: 0 }, ctx),
    /agent\.invalid_args: radius must be > 0/,
  );
  assert.deepEqual(createAgentToolState().loadedPacks.has('core'), true);
});
