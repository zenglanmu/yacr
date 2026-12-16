// Contract tests for exposing the AI Agent's CAD tools over MCP (JSON-RPC)
// and for the plugin-side long-poll bridge loop.

import test from 'node:test';
import assert from 'node:assert/strict';

import { createMcpServer } from '../../../plugins/ai-agent/src/mcp-server.ts';
import { startMcpLoop } from '../../../plugins/ai-agent/src/mcp-loop.ts';
import {
  buildMcpSetupGuide,
  parseMcpSetupStatus,
} from '../../../plugins/ai-agent/src/mcp-setup.ts';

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

test('setup guide status parsing is strict and snippets target the announced endpoint', () => {
  assert.deepEqual(
    parseMcpSetupStatus({
      supported: true,
      url: 'http://127.0.0.1:47653/mcp',
      token: 'abc123',
      discoveryPath: '/home/user/.config/yacr/mcp.json',
      diagnostics: ['mcp.port_fallback: 1'],
    }),
    {
      supported: true,
      url: 'http://127.0.0.1:47653/mcp',
      token: 'abc123',
      discoveryPath: '/home/user/.config/yacr/mcp.json',
      diagnostics: ['mcp.port_fallback: 1'],
    },
  );
  assert.equal(parseMcpSetupStatus({
    supported: true,
    url: 'http://127.0.0.1:47653/mcp',
  }), null, 'a supported endpoint without token is malformed');
  assert.equal(parseMcpSetupStatus({ supported: false, diagnostics: ['unsupported-runtime: mcp'] })?.supported, false);
  assert.equal(parseMcpSetupStatus({ url: 'http://127.0.0.1:47653/mcp' }), null);
  assert.equal(parseMcpSetupStatus(null), null);

  const guide = buildMcpSetupGuide({
    supported: true,
    url: 'http://127.0.0.1:47654/mcp',
    token: 'abc123',
    discoveryPath: '/tmp/dir with space/mcp.json',
    diagnostics: [],
  });
  assert.match(guide.exportCommand, /YACR_MCP_TOKEN/);
  assert.match(guide.exportCommand, /\/tmp\/dir with space\/mcp\.json/);
  assert.match(guide.codexConfig, /http:\/\/127\.0\.0\.1:47654\/mcp/);
  assert.match(guide.codexConfig, /bearer_token_env_var = "YACR_MCP_TOKEN"/);
  const opencode = JSON.parse(guide.opencodeConfig);
  assert.equal(opencode.mcp.servers.yacr.url, 'http://127.0.0.1:47654/mcp');
  assert.equal(opencode.mcp.servers.yacr.oauth, false);
  assert.equal(opencode.mcp.servers.yacr.headers.Authorization, 'Bearer {env:YACR_MCP_TOKEN}');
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
