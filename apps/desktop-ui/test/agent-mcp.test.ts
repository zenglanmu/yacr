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
import { PLUGIN_SRC, fakeLoopFactory, mcpServer, pluginFile, runningStatus, stoppedStatus } from "./initialize-negotiates.ts";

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
