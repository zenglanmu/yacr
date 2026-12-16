// Contract tests for the code-mode tools: JS script runner (worker RPC,
// timeout/abort, bounded console) and the dedicated SQL query tool.

import test from 'node:test';
import assert from 'node:assert/strict';

import { runAgentScript } from '../../../plugins/ai-agent/src/script-runner.ts';
import { createAgentRegistry } from '../../../plugins/ai-agent/src/registry.ts';
import { createAgentScriptApi } from '../../../plugins/ai-agent/src/script-api.ts';
import { agentDomainDefinition } from '../../../plugins/ai-agent/src/registry.ts';
import { CAD2D_DOMAIN } from '../../../plugins/ai-agent/src/domains/cad2d.ts';
import { CONCEPT_DOMAIN } from '../../../plugins/ai-agent/src/domains/concept.ts';

class FakeWorker {
  constructor() {
    this.listeners = new Map();
    this.posted = [];
    this.terminated = false;
  }
  postMessage(message) { this.posted.push(message); }
  addEventListener(type, listener) {
    if (!this.listeners.has(type)) this.listeners.set(type, []);
    this.listeners.get(type).push(listener);
  }
  terminate() { this.terminated = true; }
  emit(type, event) {
    for (const listener of this.listeners.get(type) ?? []) listener(event);
  }
}

const tick = () => new Promise(resolve => { setTimeout(resolve, 0); });

test('runAgentScript bridges cad API calls through the worker and returns result + console', async () => {
  const worker = new FakeWorker();
  let source = '';
  const pending = runAgentScript({
    code: 'return await cad.add(20, 22);',
    api: { add: async (a, b) => a + b },
    workerFactory: text => { source = text; return worker; },
  });
  assert.ok(source.includes('async function __yacr_run(cad, console)'));
  assert.ok(source.includes('return await cad.add(20, 22);'));
  assert.equal(source.includes('new Function'), false);
  assert.equal(source.includes('eval('), false);
  worker.emit('message', { data: { type: 'call', id: 1, method: 'add', args: [20, 22] } });
  await tick();
  assert.deepEqual(worker.posted, [{ type: 'result', id: 1, ok: true, value: 42 }]);
  worker.emit('message', {
    data: { type: 'done', ok: true, value: { sum: 42 }, console: ['log: done'] },
  });
  const outcome = await pending;
  assert.deepEqual(outcome.result, { sum: 42 });
  assert.deepEqual(outcome.console, ['log: done']);
  assert.equal(worker.terminated, true);
});

test('script API errors become error results and unknown cad methods are explicit', async () => {
  const worker = new FakeWorker();
  const pending = runAgentScript({
    code: 'return 1;',
    api: {},
    workerFactory: () => worker,
  });
  worker.emit('message', { data: { type: 'call', id: 7, method: 'nope', args: [] } });
  await tick();
  assert.deepEqual(worker.posted[0], {
    type: 'result', id: 7, ok: false, error: 'agent.script_unknown_function: cad.nope',
  });
  const failing = new FakeWorker();
  const apiError = runAgentScript({
    code: 'return 1;',
    api: { bad: async () => { throw new Error('agent.invalid_args: bad'); } },
    workerFactory: () => failing,
  });
  failing.emit('message', { data: { type: 'call', id: 2, method: 'bad', args: [] } });
  await tick();
  assert.deepEqual(failing.posted[0], {
    type: 'result', id: 2, ok: false, error: 'agent.invalid_args: bad',
  });
  failing.emit('message', {
    data: { type: 'done', ok: false, error: 'agent.script_error: boom', console: ['log: x'] },
  });
  await assert.rejects(apiError, /agent\.script_error: boom[\s\S]*console:\nlog: x/);
  worker.emit('message', { data: { type: 'done', ok: true, value: null, console: [] } });
  await pending;
});

test('runAgentScript rejects timeout, abort and malformed empty code', async () => {
  const worker = new FakeWorker();
  const pending = runAgentScript({
    code: 'return 1;',
    api: {},
    timeoutMs: 5,
    workerFactory: () => worker,
  });
  await assert.rejects(pending, /agent\.script_timeout/);
  assert.equal(worker.terminated, true);

  const controller = new AbortController();
  const abortWorker = new FakeWorker();
  const aborted = runAgentScript({
    code: 'return 1;',
    api: {},
    signal: controller.signal,
    workerFactory: () => abortWorker,
  });
  controller.abort();
  await assert.rejects(aborted, /agent\.aborted/);
  assert.equal(abortWorker.terminated, true);

  await assert.rejects(
    runAgentScript({ code: '   ', api: {}, workerFactory: () => new FakeWorker() }),
    /agent\.invalid_args: code/,
  );
});

test('sql_query forwards SQL and bindings to the shared host SQL lane', async () => {
  const registry = createAgentRegistry('cad2d');
  const calls = [];
  const context = {
    domain: 'cad2d',
    invoke: async () => { throw new Error('unexpected invoke'); },
    state: registry.state,
    sql: async (sql, params) => {
      calls.push([sql, params]);
      return {
        results: [{
          sql,
          status: 'read',
          columns: ['name', 'writable'],
          rows: [['entities', false]],
          rowCount: 1,
          rowsAffected: 0,
          affectedIds: [],
          revision: 3,
          message: 'read 1 row',
        }],
      };
    },
  };
  const result = await registry.dispatch('sql_query', {
    sql: 'SELECT name, writable FROM sql_tables WHERE domain = ?',
    params: ['system'],
  }, context);
  assert.deepEqual(calls, [[
    'SELECT name, writable FROM sql_tables WHERE domain = ?',
    ['system'],
  ]]);
  const payload = JSON.parse(result.text);
  assert.equal(payload.ok, true);
  assert.deepEqual(payload.results[0].rows, [['entities', false]]);
  assert.equal(payload.truncated, false);

  await assert.rejects(
    registry.dispatch('sql_query', { sql: 'SELECT 1', params: [1], namedParams: { a: 1 } }, context),
    /agent\.invalid_args: pass either params or namedParams/,
  );
  await assert.rejects(
    registry.dispatch('sql_query', { sql: 'SELECT 1' }, { ...context, sql: undefined }),
    /agent\.sql_unavailable/,
  );
});

test('sql_query caps result rows before sending them to the model', async () => {
  const registry = createAgentRegistry('cad2d');
  const rows = Array.from({ length: 600 }, (_, index) => [index]);
  const context = {
    domain: 'cad2d',
    invoke: async () => { throw new Error('unexpected invoke'); },
    state: registry.state,
    sql: async sql => ({
      results: [{
        sql,
        status: 'read',
        columns: ['id'],
        rows,
        rowCount: 600,
        rowsAffected: 0,
        affectedIds: [],
        revision: null,
        message: 'read 600 rows',
      }],
    }),
  };
  const result = await registry.dispatch('sql_query', { sql: 'SELECT id FROM entities' }, context);
  const payload = JSON.parse(result.text);
  assert.equal(payload.truncated, true);
  assert.equal(payload.results[0].rows.length, 500);
});

test('each domain script API exposes only its own tools; listTools reveals all only on request', async () => {
  const context = { domain: 'cad2d', invoke: async () => { throw new Error('unexpected invoke'); }, state: { loadedPacks: new Set(), loadedSkills: new Set() } };
  const cad2d = createAgentScriptApi(context, CAD2D_DOMAIN, { commands: null, apiOperations: null });
  assert.equal(typeof cad2d.drawRectangle, 'function');
  assert.equal('createBoxMass' in cad2d, false, 'concept-only method is absent from cad2d');

  const local = await cad2d.listTools({});
  assert.equal(local.scope, 'domain');
  assert.equal(local.domain, 'cad2d');
  assert.ok(local.tools.some(tool => tool.name === 'cad.drawRectangle'));
  assert.equal(local.tools.some(tool => tool.name === 'cad.createBoxMass'), false);

  const all = await cad2d.listTools({ all: true });
  assert.equal(all.scope, 'all');
  assert.deepEqual(all.domains.map(domain => domain.domain), ['cad2d', 'concept']);
  const concept = all.domains.find(domain => domain.domain === 'concept');
  assert.ok(concept.tools.some(tool => tool.name === 'cad.createBoxMass'));
  assert.ok(concept.tools.some(tool => tool.name === 'cad.paintEntities'));

  const conceptApi = createAgentScriptApi({ ...context, domain: 'concept' }, CONCEPT_DOMAIN, { commands: null, apiOperations: null });
  assert.equal(typeof conceptApi.createBoxMass, 'function');
  const conceptLocal = await conceptApi.listTools();
  assert.equal(conceptLocal.scope, 'domain');
  assert.equal(conceptLocal.domain, 'concept');
  assert.ok(conceptLocal.tools.some(tool => tool.name === 'cad.createBoxMass'));

  await assert.rejects(cad2d.listTools({ all: 'yes' }), /agent\.invalid_args: all must be a boolean/);
});

test('cad.command enforces the domain ownership and host vocabulary rules', async () => {
  const logs = [{ sequence: 1, kind: 'command', command: 'READY', code: null }];
  const host = {
    invoke: async (name, args) => {
      if (name === 'cad_status') {
        return {
          documentLabel: 'fake', entityCount: 0, error: null,
          selection: { count: 0, empty: true, rows: [] }, tool: null,
          commandLog: logs,
          popup: null, loading: false, applicationDomain: 'cad2d', view: null, make2dProgress: null,
        };
      }
      if (name === 'cad_command') {
        logs.push({ sequence: logs.length + 1, kind: 'command', command: args.command, code: null });
        return { accepted: true };
      }
      throw new Error(`unexpected ${name}`);
    },
  };
  const registry = createAgentRegistry('cad2d', {
    commands: ['LINE', 'SCENE', 'SAVE'],
    apiOperations: null,
    aliases: new Map([['L', 'LINE']]),
  });
  const context = {
    domain: 'cad2d',
    invoke: host.invoke,
    state: registry.state,
    sleep: async () => {},
    now: (() => { let clock = 0; return () => { clock += 5; return clock; }; })(),
  };
  const api = createAgentScriptApi(context, agentDomainDefinition('cad2d'), {
    commands: ['LINE', 'SCENE', 'SAVE'],
    apiOperations: null,
    aliases: new Map([['L', 'LINE']]),
  });
  await assert.rejects(api.command('SCENE'), /agent\.command_unavailable: SCENE/);
  await assert.rejects(api.command({ command: 'WALL' }), /agent\.command_unavailable: WALL/);
  await assert.rejects(api.command('SHINYNEW'), /agent\.unknown_command: SHINYNEW/);
  const result = await api.command({ command: 'SAVE' });
  assert.equal(result.ok, true);
  assert.equal(result.command, 'SAVE');
});
