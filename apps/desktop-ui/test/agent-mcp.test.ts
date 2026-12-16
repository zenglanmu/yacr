// Contract tests for exposing the AI Agent's CAD tools over MCP (JSON-RPC)
// and for the plugin-side long-poll bridge loop.

import test from 'node:test';
import assert from 'node:assert/strict';

import { readFile } from 'node:fs/promises';

import { createMcpServer } from '../../../plugins/ai-agent/src/mcp-server.ts';
import { startMcpLoop } from '../../../plugins/ai-agent/src/mcp-loop.ts';
import { createMcpRuntime } from '../../../plugins/ai-agent/src/mcp-runtime.ts';
import {
  buildMcpAgentPrompt,
  buildMcpSetupGuide,
  describeMcpError,
  isLoopbackBind,
  parseMcpSetupStatus,
  parseMcpStatus,
} from '../../../plugins/ai-agent/src/mcp-setup.ts';
import { readCatalog } from './helpers.ts';

const PLUGIN_SRC = new URL('../../../plugins/ai-agent/src/', import.meta.url);
const pluginFile = name => readFile(new URL(name, PLUGIN_SRC), 'utf8');

function mcpServer(context = {}) {
  const calls = [];
  const sqlCalls = [];
  const invoke = async (command, args) => {
    calls.push([command, args]);
    if (command === 'cad_commands') return ['LINE', 'RECTANG'];
    if (command === 'cad_command_aliases') return [];
    if (command === 'cad_api_status') return { operations: [] };
    throw new Error(`unexpected ${command}`);
  };
  const sql = async (query, params) => {
    sqlCalls.push([query, params]);
    return {
      results: [{
        sql: query,
        status: 'read',
        columns: ['name'],
        rows: [['wall']],
        rowCount: 1,
        rowsAffected: 0,
        affectedIds: [],
        revision: null,
        message: 'ok',
      }],
    };
  };
  const server = createMcpServer({
    invoke,
    sql,
    capabilities: { commands: ['LINE'], apiOperations: null },
    ...context,
  });
  return { server, calls, sqlCalls };
}

test('initialize negotiates a legacy protocol version and advertises tools', async () => {
  const { server } = mcpServer();
  const response = await server.handle({
    jsonrpc: '2.0',
    id: 1,
    method: 'initialize',
    params: { protocolVersion: '2025-06-18', capabilities: {}, clientInfo: { name: 'test', version: '1' } },
  });
  assert.equal(response.jsonrpc, '2.0');
  assert.equal(response.id, 1);
  assert.equal(response.result.protocolVersion, '2025-06-18');
  assert.equal(response.result.capabilities.tools.listChanged, false);
  assert.match(response.result.serverInfo.name, /agent/i);
  assert.match(response.result.instructions, /select_domain/);
  assert.match(response.result.instructions, /run_js_script/);

  const unknownVersion = await server.handle({
    jsonrpc: '2.0',
    id: 2,
    method: 'initialize',
    params: { protocolVersion: '2099-01-01' },
  });
  assert.equal(unknownVersion.result.protocolVersion, '2025-06-18');
});

test('notifications get no response and malformed requests are JSON-RPC errors', async () => {
  const { server } = mcpServer();
  assert.equal(await server.handle({ jsonrpc: '2.0', method: 'notifications/initialized' }), null);
  const badVersion = await server.handle({ jsonrpc: '1.0', id: 3, method: 'ping' });
  assert.equal(badVersion.error.code, -32600);
  const badParams = await server.handle({ jsonrpc: '2.0', id: 4, method: 'tools/call', params: {} });
  assert.equal(badParams.error.code, -32602);
  const unknownMethod = await server.handle({ jsonrpc: '2.0', id: 5, method: 'does/not/exist' });
  assert.equal(unknownMethod.error.code, -32601);
  const opposite = await server.handle({ jsonrpc: '2.0', id: 6, method: 'ping' });
  assert.deepEqual(opposite.result, {});
});

test('tools/list exposes the same seven tools as the built-in registry', async () => {
  const { server } = mcpServer();
  const response = await server.handle({ jsonrpc: '2.0', id: 7, method: 'tools/list' });
  assert.deepEqual(
    response.result.tools.map(tool => tool.name),
    ['select_domain', 'get_camera', 'set_camera', 'standard_view', 'capture_view', 'sql_query', 'run_js_script'],
  );
  for (const tool of response.result.tools) {
    assert.equal(tool.inputSchema.type, 'object');
    assert.equal(typeof tool.description, 'string');
  }
});

test('tools/call shares domain selection and SQL execution with the sidebar tools', async () => {
  const { server, sqlCalls } = mcpServer();
  const noDomain = await server.handle({
    jsonrpc: '2.0',
    id: 8,
    method: 'tools/call',
    params: { name: 'run_js_script', arguments: { code: 'return 1;' } },
  });
  assert.equal(noDomain.result.isError, true);
  assert.match(noDomain.result.content[0].text, /agent\.domain_required/);

  const selected = await server.handle({
    jsonrpc: '2.0',
    id: 9,
    method: 'tools/call',
    params: { name: 'select_domain', arguments: { domain: 'concept' } },
  });
  assert.equal(selected.result.isError, false);
  assert.match(selected.result.content[0].text, /concept/);
  assert.equal(server.currentDomain(), 'concept');

  const sql = await server.handle({
    jsonrpc: '2.0',
    id: 10,
    method: 'tools/call',
    params: { name: 'sql_query', arguments: { sql: 'SELECT name FROM sql_tables' } },
  });
  assert.equal(sql.result.isError, false);
  assert.match(sql.result.content[0].text, /"rows"/);
  assert.match(sql.result.content[0].text, /wall/);
  assert.deepEqual(sqlCalls, [['SELECT name FROM sql_tables', undefined]]);

  const unknown = await server.handle({
    jsonrpc: '2.0',
    id: 11,
    method: 'tools/call',
    params: { name: 'draw_rectangle', arguments: { origin: [0, 0], width: 1, height: 1 } },
  });
  assert.equal(unknown.error.code, -32602);
  assert.match(unknown.error.message, /mcp\.unknown_tool: draw_rectangle/);
});

test('the plugin MCP loop polls only when the host reports support and responds to tools/list', async () => {
  const calls = [];
  let responded = null;
  const responseSeen = new Promise(resolve => { responded = resolve; });
  let pollCount = 0;
  const host = {
    invoke: async (command, args) => {
      calls.push([command, args]);
      if (command === 'cad_mcp_status') return { supported: true, url: 'http://127.0.0.1:47653/mcp' };
      if (command === 'cad_mcp_poll') {
        pollCount += 1;
        if (pollCount === 1) {
          return { id: 42, request: JSON.stringify({ jsonrpc: '2.0', id: 7, method: 'tools/list' }) };
        }
        return new Promise(() => {});
      }
      if (command === 'cad_mcp_respond') {
        responded(args);
        return undefined;
      }
      throw new Error(`unexpected ${command}`);
    },
    sql: async () => { throw new Error('unexpected sql'); },
  };
  calls.length = 0;
  const loop = startMcpLoop({
    invoke: async (command, args) => {
      if (command === 'cad_commands') return [];
      if (command === 'cad_command_aliases') return [];
      if (command === 'cad_api_status') return { operations: [] };
      return host.invoke(command, args);
    },
    sql: host.sql,
  });
  const answer = await responseSeen;
  assert.equal(answer.id, 42);
  const parsed = JSON.parse(answer.response);
  assert.equal(parsed.id, 7);
  assert.equal(parsed.result.tools.length, 7);
  assert.ok(calls.some(([command]) => command === 'cad_mcp_poll'));
  loop.stop();
});

test('MCP status parsing covers the start/stop contract and degrades gracefully for old hosts', () => {
  assert.deepEqual(
    parseMcpStatus({
      supported: true,
      running: true,
      url: 'http://127.0.0.1:47653/mcp',
      bindAddr: '127.0.0.1',
      port: 47653,
      diagnostics: ['mcp.port_fallback: 1'],
    }),
    {
      supported: true,
      running: true,
      url: 'http://127.0.0.1:47653/mcp',
      bindAddr: '127.0.0.1',
      port: 47653,
      diagnostics: ['mcp.port_fallback: 1'],
    },
  );
  assert.deepEqual(
    parseMcpStatus({
      supported: true,
      running: false,
      url: null,
      bindAddr: null,
      port: null,
      diagnostics: [],
    }),
    {
      supported: true,
      running: false,
      url: null,
      bindAddr: null,
      port: null,
      diagnostics: [],
    },
  );
  // Old hosts auto-started the listener and returned `{supported, url}`.
  assert.deepEqual(
    parseMcpSetupStatus({ supported: true, url: 'http://127.0.0.1:47653/mcp' }),
    {
      supported: true,
      running: true,
      url: 'http://127.0.0.1:47653/mcp',
      bindAddr: null,
      port: null,
      diagnostics: [],
    },
  );
  assert.deepEqual(
    parseMcpStatus({ supported: true }),
    {
      supported: true,
      running: false,
      url: null,
      bindAddr: null,
      port: null,
      diagnostics: [],
    },
  );
  assert.deepEqual(
    parseMcpStatus({ supported: false, diagnostics: ['unsupported-runtime: mcp'] }),
    {
      supported: false,
      running: false,
      url: null,
      bindAddr: null,
      port: null,
      diagnostics: ['unsupported-runtime: mcp'],
    },
  );
  assert.equal(parseMcpStatus({
    supported: true,
    running: true,
    url: null,
    bindAddr: '127.0.0.1',
    port: 47653,
    diagnostics: [],
  }), null, 'running without an endpoint URL is malformed');
  assert.equal(parseMcpStatus({ url: 'http://127.0.0.1:47653/mcp' }), null);
  assert.equal(parseMcpStatus(null), null);

  const guide = buildMcpSetupGuide({
    supported: true,
    running: true,
    url: 'http://127.0.0.1:47654/mcp',
    bindAddr: '127.0.0.1',
    port: 47654,
    diagnostics: [],
  });
  assert.match(guide.codexConfig, /http:\/\/127\.0\.0\.1:47654\/mcp/);
  assert.equal(guide.codexConfig.includes('token'), false);
  assert.equal(guide.codexConfig.includes('Authorization'), false);
  const opencode = JSON.parse(guide.opencodeConfig);
  assert.equal(opencode.mcp.servers.yacr.url, 'http://127.0.0.1:47654/mcp');
  assert.equal(opencode.mcp.servers.yacr.oauth, false);
  assert.equal('headers' in opencode.mcp.servers.yacr, false);
});

test('loopback bind detection covers localhost, 127/8, bracketed IPv6 and rejects wildcard/LAN', () => {
  for (const bind of ['127.0.0.1', '127.0.0.2', '127.255.255.255', 'localhost', 'LOCALHOST',
    '::1', '[::1]', '0:0:0:0:0:0:0:1', '::ffff:127.0.0.1', ' localhost ']) {
    assert.equal(isLoopbackBind(bind), true, bind);
  }
  for (const bind of ['0.0.0.0', '::', '[::]', '192.168.1.5', '10.0.0.1', '127.0.0.256',
    '127.0.0.1.example', '', '127.1']) {
    assert.equal(isLoopbackBind(bind), false, bind);
  }
});

test('the copied MCP prompt is one paragraph that configures yacr and warns for non-loopback binds', () => {
  const local = {
    supported: true,
    running: true,
    url: 'http://127.0.0.1:47653/mcp',
    bindAddr: '127.0.0.1',
    port: 47653,
    diagnostics: [],
  };
  const localPrompt = buildMcpAgentPrompt(local);
  assert.equal(typeof localPrompt, 'string');
  assert.equal(localPrompt.includes('\n'), false, 'setup prompt is one paragraph');
  assert.match(localPrompt, /http:\/\/127\.0\.0\.1:47653\/mcp/);
  assert.match(localPrompt, /Streamable HTTP/);
  assert.match(localPrompt, /POST to \/mcp/);
  assert.match(localPrompt, /`yacr`/);
  assert.match(localPrompt, /tools\/list/);
  assert.match(localPrompt, /no token or authentication/i);
  assert.match(localPrompt, /same machine/i);
  assert.match(localPrompt, /absolute file paths/i);
  assert.equal(/\/home\/|\/~\/|[A-Z]:\\/.test(localPrompt), false, 'prompt leaks no local absolute path');

  const exposed = {
    ...local,
    url: 'http://0.0.0.0:47653/mcp',
    bindAddr: '0.0.0.0',
  };
  const exposedPrompt = buildMcpAgentPrompt(exposed);
  assert.match(exposedPrompt, /0\.0\.0\.0/);
  assert.match(exposedPrompt, /non-loopback/i);
  assert.match(exposedPrompt, /trusted network/i);
  assert.match(exposedPrompt, /no token or authentication/i);
  assert.equal(exposedPrompt.includes('same machine as Yacr'), false);
});

test('MCP error codes map to stable catalog keys while keeping raw detail', () => {
  const t = key => key;
  assert.equal(describeMcpError('mcp.bind_failed: address in use', t), 'agent.mcp.error.bind_failed (address in use)');
  assert.equal(describeMcpError('mcp.already_running', t), 'agent.mcp.error.already_running');
  assert.equal(describeMcpError('mcp.invalid_bind: bad', t), 'agent.mcp.error.invalid_bind (bad)');
  assert.equal(describeMcpError('unsupported-runtime: mcp', t), 'agent.mcp.status.unsupported_body');
  assert.equal(describeMcpError('something else', t), 'something else');
});

test('the plugin MCP loop does not poll when the host reports unsupported', async () => {
  const calls = [];
  const loop = startMcpLoop({
    invoke: async command => {
      calls.push(command);
      if (command === 'cad_mcp_status') return { supported: false, diagnostics: ['unsupported-runtime: mcp'] };
      throw new Error(`unexpected ${command}`);
    },
  });
  await loop.done;
  assert.deepEqual(calls, ['cad_mcp_status']);
});


test('the plugin MCP loop exits cleanly when the host reports mcp.stopped', async () => {
  const calls = [];
  const errors = [];
  const loop = startMcpLoop({
    invoke: async (command, args) => {
      calls.push([command, args]);
      if (command === 'cad_mcp_status') {
        return {
          supported: true,
          running: true,
          url: 'http://127.0.0.1:47653/mcp',
          bindAddr: '127.0.0.1',
          port: 47653,
          diagnostics: [],
        };
      }
      if (command === 'cad_mcp_poll') throw new Error('mcp.stopped');
      throw new Error(`unexpected ${command}`);
    },
  }, { onError: message => errors.push(message) });
  await loop.done;
  assert.deepEqual(calls.map(([command]) => command), ['cad_mcp_status', 'cad_mcp_poll']);
  assert.deepEqual(errors, []);
});

test('the plugin MCP loop does not poll a supported but stopped service', async () => {
  const calls = [];
  const loop = startMcpLoop({
    invoke: async command => {
      calls.push(command);
      if (command === 'cad_mcp_status') {
        return {
          supported: true,
          running: false,
          url: null,
          bindAddr: null,
          port: null,
          diagnostics: [],
        };
      }
      throw new Error(`unexpected ${command}`);
    },
  });
  await loop.done;
  assert.deepEqual(calls, ['cad_mcp_status']);
});

function fakeLoopFactory() {
  const loops = [];
  const startLoop = (host, options) => {
    const entry = { host, options, stopped: 0, done: null };
    let resolveDone;
    entry.done = new Promise(resolve => { resolveDone = resolve; });
    entry.stop = () => {
      entry.stopped += 1;
      resolveDone();
    };
    loops.push(entry);
    return entry;
  };
  return { loops, startLoop };
}

function stoppedStatus() {
  return {
    supported: true,
    running: false,
    url: null,
    bindAddr: null,
    port: null,
    diagnostics: [],
  };
}

function runningStatus(bindAddr = '127.0.0.1', port = 47653) {
  return {
    supported: true,
    running: true,
    url: `http://${bindAddr}:${port}/mcp`,
    bindAddr,
    port,
    diagnostics: [],
  };
}

test('MCP runtime starts polling only after start succeeds and stops it on stop', async () => {
  const calls = [];
  let status = stoppedStatus();
  const { loops, startLoop } = fakeLoopFactory();
  const runtime = createMcpRuntime({
    invoke: async (command, args) => {
      calls.push([command, args]);
      if (command === 'cad_mcp_status') return status;
      if (command === 'cad_mcp_start') {
        assert.deepEqual(args, { bindAddr: '127.0.0.1', port: 47653 });
        status = runningStatus();
        return status;
      }
      if (command === 'cad_mcp_stop') {
        status = stoppedStatus();
        return status;
      }
      throw new Error(`unexpected ${command}`);
    },
    startLoop,
  });

  await runtime.refresh();
  assert.equal(runtime.getSnapshot().status.running, false);
  assert.equal(loops.length, 0, 'refresh of a stopped service must not start polling');

  const started = await runtime.start('127.0.0.1', 47653);
  assert.equal(started.running, true);
  assert.equal(loops.length, 1);
  assert.equal(loops[0].options.skipStatusCheck, true);
  assert.equal(runtime.getSnapshot().status.running, true);
  assert.equal(runtime.getSnapshot().error, null);
  assert.deepEqual(calls.map(([command]) => command), ['cad_mcp_status', 'cad_mcp_start']);

  const stopped = await runtime.stop();
  assert.equal(stopped.running, false);
  assert.equal(loops[0].stopped, 1);
  assert.equal(runtime.getSnapshot().status.running, false);
  assert.equal(runtime.getSnapshot().busy, null);
  assert.equal(calls.at(-1)[0], 'cad_mcp_stop');
});

test('MCP runtime attaches to an already-running service without auto-starting it', async () => {
  const calls = [];
  const { loops, startLoop } = fakeLoopFactory();
  const runtime = createMcpRuntime({
    invoke: async command => {
      calls.push(command);
      if (command === 'cad_mcp_status') return runningStatus();
      throw new Error(`unexpected ${command}`);
    },
    startLoop,
  });
  await runtime.refresh();
  assert.deepEqual(calls, ['cad_mcp_status']);
  assert.equal(loops.length, 1);
  assert.equal(runtime.getSnapshot().status.running, true);
  runtime.dispose();
  assert.equal(loops[0].stopped, 1);
});

test('MCP runtime keeps status on failure, never fakes success, and handles unsupported carriers', async () => {
  const { loops, startLoop } = fakeLoopFactory();
  const runtime = createMcpRuntime({
    invoke: async command => {
      if (command === 'cad_mcp_status') return stoppedStatus();
      if (command === 'cad_mcp_start') throw new Error('mcp.bind_failed: address in use');
      throw new Error(`unexpected ${command}`);
    },
    startLoop,
  });
  await runtime.refresh();
  const result = await runtime.start('127.0.0.1', 47653);
  assert.equal(result, null);
  assert.equal(runtime.getSnapshot().status.running, false);
  assert.equal(runtime.getSnapshot().error, 'mcp.bind_failed: address in use');
  assert.equal(runtime.getSnapshot().busy, null);
  assert.equal(loops.length, 0);

  const unsupported = createMcpRuntime({
    invoke: async () => ({ supported: false, diagnostics: ['unsupported-runtime: mcp'] }),
    startLoop,
  });
  await unsupported.refresh();
  assert.equal(unsupported.getSnapshot().status.supported, false);
  assert.equal(unsupported.getSnapshot().status.running, false);
  assert.equal(loops.length, 0);
});

test('model settings and MCP service are separate UI panels with pinned scroll layouts', async () => {
  const settings = await pluginFile('AgentSettings.tsx');
  assert.equal(settings.includes('cad_mcp'), false, 'model settings must not own MCP status/start/stop');
  assert.equal(settings.includes('buildMcp'), false);
  assert.ok(settings.includes('agent-settings__body'));
  assert.ok(settings.includes('agent-settings__actions'));

  const guide = await pluginFile('AgentSetupGuide.tsx');
  assert.equal(guide.includes('cad_mcp'), false, 'setup guide no longer embeds MCP setup');
  assert.equal(guide.includes('buildMcp'), false);

  const sidebar = await pluginFile('AgentSidebar.tsx');
  assert.ok(sidebar.includes("from './AgentMcpPanel.tsx'"));
  assert.ok(sidebar.includes("panel === 'mcp'"));
  assert.ok(sidebar.includes('AgentMcpPanel'));
  assert.ok(sidebar.includes("t('agent.mcp.title')"));

  const panel = await pluginFile('AgentMcpPanel.tsx');
  for (const needle of [
    'buildMcpAgentPrompt',
    'copyTextToClipboard',
    'isLoopbackBind',
    'window.confirm',
    'agent.mcp.warning.non_loopback.body',
    'agent.mcp.warning.non_loopback.confirm',
    'agent.mcp.copy_prompt',
    'runtime.start',
    'runtime.stop',
    'runtime.refresh',
  ]) {
    assert.ok(panel.includes(needle), `MCP panel missing ${needle}`);
  }

  const runtime = await pluginFile('mcp-runtime.ts');
  assert.ok(runtime.includes("'cad_mcp_start'"));
  assert.ok(runtime.includes("'cad_mcp_stop'"));
  assert.ok(runtime.includes("'cad_mcp_status'"));
  assert.ok(runtime.includes('skipStatusCheck: true'));

  const index = await pluginFile('index.ts');
  assert.ok(index.includes('configureMcpRuntime'));
  assert.ok(index.includes('disposeMcpRuntime'));
  assert.ok(index.includes('runtime.refresh'));
  assert.equal(index.includes('startMcpLoop'), false, 'activation no longer unconditionally starts polling');

  const css = await pluginFile('agent.css');
  assert.match(css, /\.agent-settings__body\s*\{[^}]*overflow-y:\s*auto/s);
  assert.match(css, /\.agent-settings__actions\s*\{[^}]*flex:\s*0 0 auto/s);
  assert.match(css, /\.agent-mcp__body\s*\{[^}]*overflow-y:\s*auto/s);
  assert.match(css, /\.agent-mcp__foot\s*\{[^}]*flex:\s*0 0 auto/s);
  assert.match(css, /\.agent-mcp__warning\s*\{[^}]*border-left-width:\s*4px/s);
});

test('new agent.mcp catalog keys exist in both languages with matching placeholders', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  const keys = [
    'agent.mcp.title', 'agent.mcp.close', 'agent.mcp.refresh',
    'agent.mcp.intro', 'agent.mcp.status.loading', 'agent.mcp.status.running',
    'agent.mcp.status.stopped', 'agent.mcp.status.unsupported_title',
    'agent.mcp.status.unsupported_body', 'agent.mcp.bind', 'agent.mcp.port',
    'agent.mcp.start', 'agent.mcp.starting', 'agent.mcp.stop', 'agent.mcp.stopping',
    'agent.mcp.error.bind_required', 'agent.mcp.error.port', 'agent.mcp.error.invalid_bind',
    'agent.mcp.error.already_running', 'agent.mcp.error.bind_failed', 'agent.mcp.error.status',
    'agent.mcp.warning.non_loopback.title', 'agent.mcp.warning.non_loopback.body',
    'agent.mcp.warning.non_loopback.confirm', 'agent.mcp.hint.local', 'agent.mcp.hint.remote',
    'agent.mcp.connect_title', 'agent.mcp.connect_hint', 'agent.mcp.copy_prompt',
    'agent.mcp.copied', 'agent.mcp.copied_short', 'agent.mcp.copy_failed',
  ];
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
  }
  assert.equal(en['agent.mcp.warning.non_loopback.body'].includes('{bind}'), true);
  assert.equal(zh['agent.mcp.warning.non_loopback.body'].includes('{bind}'), true);
  assert.equal(en['agent.mcp.warning.non_loopback.confirm'].includes('{bind}'), true);
  assert.equal(zh['agent.mcp.warning.non_loopback.confirm'].includes('{bind}'), true);
});
