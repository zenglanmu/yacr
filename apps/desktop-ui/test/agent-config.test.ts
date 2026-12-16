// Contract tests for the AI agent's plugin config file and validation.
// No compiled-in provider/base URL/model is allowed; the route lives in
// `<config-dir>/plugins/ai-agent/config.json` and is entered manually.

import test from 'node:test';
import assert from 'node:assert/strict';
import { readdir, readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

import {
  AGENT_PLUGIN_CONFIG_VERSION,
  parseAgentPluginConfig,
  parsePositiveIntegerText,
  serializeAgentPluginConfig,
  validateAgentSettings,
} from '../../../plugins/ai-agent/src/config.ts';
import { SHELL_ONLY_COMMANDS } from '../src/host/invoke.ts';
import { readAppSource } from './helpers.ts';

const PLUGIN_SRC = new URL('../../../plugins/ai-agent/src/', import.meta.url);

async function readPluginSource() {
  const names = (await readdir(PLUGIN_SRC, { recursive: true }))
    .filter(name => /\.(ts|tsx)$/.test(name));
  const parts = await Promise.all(names.map(name => readFile(new URL(name, PLUGIN_SRC), 'utf8')));
  return parts.join('\n');
}

const VALID = {
  providerId: 'route-a',
  displayName: 'Route A',
  api: 'openai-completions',
  baseUrl: 'https://example.test/v1',
  model: 'model-a',
  apiKey: 'secret',
  contextWindow: 100000,
  maxTokens: 4096,
  input: ['text', 'image'],
};

test('model settings are never compiled in; host and plugin source carry no route literal', async () => {
  const source = `${await readAppSource()}\n${await readPluginSource()}`;
  for (const forbidden of ['llmproxy', 'snakeheartgo', 'deepseek-v4.1-flash', 'LLMPROXY_API_KEY', 'yacr.agent.settings']) {
    assert.equal(source.includes(forbidden), false, `source must not hardcode ${forbidden}`);
  }
  assert.equal(source.includes('cad_ai_agent_dsh_config'), false, 'local dsh discovery is removed');
  assert.equal(source.includes('agent.settings.load_dsh'), false, 'dsh button copy is removed');
  assert.ok(SHELL_ONLY_COMMANDS.includes('cad_plugin_config_read'));
  assert.ok(SHELL_ONLY_COMMANDS.includes('cad_plugin_config_write'));
});

test('validateAgentSettings accepts a complete route and rejects bad fields by name', () => {
  const ok = validateAgentSettings(VALID);
  assert.equal(ok.ok, true);
  assert.equal(ok.settings.providerId, 'route-a');
  assert.deepEqual(ok.settings.input, ['text', 'image']);

  const bad = validateAgentSettings({
    ...VALID,
    providerId: '',
    baseUrl: 'ftp://example.test',
    model: '',
    contextWindow: 0,
    maxTokens: -1,
  });
  assert.equal(bad.ok, false);
  assert.ok(bad.errors.includes('agent.settings.error.provider'));
  assert.ok(bad.errors.includes('agent.settings.error.base_url'));
  assert.ok(bad.errors.includes('agent.settings.error.model'));
  assert.ok(bad.errors.includes('agent.settings.error.context'));
  assert.ok(bad.errors.includes('agent.settings.error.max_tokens'));

  const unsupported = validateAgentSettings({ ...VALID, api: 'anthropic-messages' });
  assert.equal(unsupported.ok, false);
  assert.ok(unsupported.errors.includes('agent.settings.error.api'));
});

test('integer form fields are strict positive integers', () => {
  assert.equal(parsePositiveIntegerText('128000'), 128000);
  assert.equal(parsePositiveIntegerText('0'), null);
  assert.equal(parsePositiveIntegerText('-4'), null);
  assert.equal(parsePositiveIntegerText('1.5'), null);
  assert.equal(parsePositiveIntegerText('abc'), null);
});

test('plugin config file round-trips; missing, corrupt or wrong-version values are null', () => {
  const settings = validateAgentSettings(VALID).settings;
  const content = serializeAgentPluginConfig(settings);
  const parsed = JSON.parse(content);
  assert.equal(parsed.version, AGENT_PLUGIN_CONFIG_VERSION);
  assert.equal(parsed.model.providerId, VALID.providerId);
  assert.equal(parsed.model.apiKey, VALID.apiKey);
  const loaded = parseAgentPluginConfig(content);
  assert.equal(loaded.baseUrl, VALID.baseUrl);
  assert.equal(loaded.model, VALID.model);
  assert.equal(loaded.apiKey, VALID.apiKey);
  assert.equal(parseAgentPluginConfig(null), null);
  assert.equal(parseAgentPluginConfig(''), null);
  assert.equal(parseAgentPluginConfig('{bad json'), null);
  assert.equal(parseAgentPluginConfig(JSON.stringify({ version: 2, model: VALID })), null);
  assert.equal(
    parseAgentPluginConfig(JSON.stringify({ version: AGENT_PLUGIN_CONFIG_VERSION, model: { ...VALID, baseUrl: 'nope' } })),
    null,
  );
});

test('Tauri CSP allows configured HTTPS/HTTP model endpoints while retaining existing pins', async () => {
  const files = [
    '../../../apps/app-linux/tauri.conf.json',
    '../../../apps/app-windows/tauri.conf.json',
    '../../../apps/app-macos/tauri.conf.json',
    '../../../apps/app-android/src-tauri/tauri.conf.json',
    '../../../apps/app-ios/src-tauri/tauri.conf.json',
  ];
  for (const file of files) {
    const text = await readFile(new URL(file, import.meta.url), 'utf8');
    const conf = JSON.parse(text);
    const csp = conf.app.security.csp;
    assert.ok(csp.includes("connect-src 'self' ipc: http://ipc.localhost"), file);
    assert.ok(csp.includes('https: http:'), `${file} must allow configured http(s) endpoints`);
    assert.ok(csp.includes("worker-src 'self' blob:"), `${file} must allow the script worker`);
  }
});
