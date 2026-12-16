// Contract tests for the AI agent's v2 plugin config: multiple providers,
// base-URL /v1 normalization, v1 migration, active route fallback, persisted
// sessions and config wire validation. No compiled-in provider/base URL/model
// is allowed; the config lives in `<config-dir>/plugins/ai-agent/config.json`.

import test from 'node:test';
import assert from 'node:assert/strict';
import { readdir, readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

import {
  AGENT_PLUGIN_CONFIG_VERSION,
  emptyAgentPluginConfig,
  normalizeAgentBaseUrl,
  parseAgentPluginConfig,
  parsePositiveIntegerText,
  removeAgentSession,
  resolveActiveAgentSettings,
  serializeAgentPluginConfig,
  setActiveAgentModel,
  upsertAgentSession,
  validateAgentProvider,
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

const PROVIDER_A = {
  providerId: 'provider-a',
  displayName: 'Provider A',
  api: 'openai-completions',
  baseUrl: 'https://a.example.test/v1',
  apiKey: 'key-a',
  models: [
    { id: 'model-a1', contextWindow: 128000, maxTokens: 8192, input: ['text', 'image'] },
    { id: 'model-a2', contextWindow: 64000, maxTokens: 4096, input: ['text'] },
  ],
};

const PROVIDER_B = {
  providerId: 'provider-b',
  displayName: 'Provider B',
  api: 'openai-completions',
  baseUrl: 'https://b.example.test/v2',
  apiKey: 'key-b',
  models: [
    { id: 'model-b1', contextWindow: 32000, maxTokens: 2048, input: ['text'] },
  ],
};

const SESSION = {
  id: 'session-1',
  title: 'Draw a plan',
  createdAt: 100,
  updatedAt: 200,
  domain: 'cad2d',
  items: [{
    id: 'user-1',
    role: 'user',
    text: 'Draw a plan',
    thinking: '',
    images: [],
    toolCalls: [],
    error: null,
  }],
  contextMessages: [{ role: 'user', content: 'Draw a plan', timestamp: 100 }],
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

test('base URLs are normalized to a versioned endpoint (usually /v1)', () => {
  assert.equal(normalizeAgentBaseUrl('https://example.test'), 'https://example.test/v1');
  assert.equal(normalizeAgentBaseUrl('https://example.test/'), 'https://example.test/v1');
  assert.equal(normalizeAgentBaseUrl('https://example.test/v1'), 'https://example.test/v1');
  assert.equal(normalizeAgentBaseUrl('https://example.test/v1/'), 'https://example.test/v1');
  assert.equal(normalizeAgentBaseUrl('https://example.test/proxy'), 'https://example.test/proxy/v1');
  assert.equal(normalizeAgentBaseUrl('https://example.test/v1/chat/completions'), 'https://example.test/v1');
  assert.equal(normalizeAgentBaseUrl('https://example.test/v2'), 'https://example.test/v2');
  assert.equal(normalizeAgentBaseUrl('ftp://example.test'), null);
  assert.equal(normalizeAgentBaseUrl('not a url'), null);
});

test('validateAgentSettings accepts a complete route and rejects bad fields by name', () => {
  const ok = validateAgentSettings(VALID);
  assert.equal(ok.ok, true);
  assert.equal(ok.settings.providerId, 'route-a');
  assert.deepEqual(ok.settings.input, ['text', 'image']);

  const normalized = validateAgentSettings({ ...VALID, baseUrl: 'https://example.test' });
  assert.equal(normalized.ok, true);
  assert.equal(normalized.settings.baseUrl, 'https://example.test/v1');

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

test('validateAgentProvider normalizes a multi-model provider and rejects missing/duplicate models', () => {
  const ok = validateAgentProvider({ ...PROVIDER_A, baseUrl: 'https://a.example.test' });
  assert.equal(ok.ok, true);
  assert.equal(ok.provider.baseUrl, 'https://a.example.test/v1');
  assert.deepEqual(ok.provider.models.map(model => model.id), ['model-a1', 'model-a2']);

  const empty = validateAgentProvider({ ...PROVIDER_A, models: [] });
  assert.equal(empty.ok, false);
  assert.ok(empty.errors.includes('agent.settings.error.models'));

  const duplicate = validateAgentProvider({
    ...PROVIDER_A,
    models: [PROVIDER_A.models[0], PROVIDER_A.models[0]],
  });
  assert.equal(duplicate.ok, false);
  assert.ok(duplicate.errors.includes('agent.settings.error.model'));

  const badModel = validateAgentProvider({
    ...PROVIDER_A,
    models: [{ id: 'm', contextWindow: 0, maxTokens: 0, input: ['text'] }],
  });
  assert.equal(badModel.ok, false);
  assert.ok(badModel.errors.includes('agent.settings.error.context'));
  assert.ok(badModel.errors.includes('agent.settings.error.max_tokens'));
});

test('integer form fields are strict positive integers', () => {
  assert.equal(parsePositiveIntegerText('128000'), 128000);
  assert.equal(parsePositiveIntegerText('0'), null);
  assert.equal(parsePositiveIntegerText('-4'), null);
  assert.equal(parsePositiveIntegerText('1.5'), null);
  assert.equal(parsePositiveIntegerText('abc'), null);
});

test('v2 plugin config round-trips providers, active route and sessions', () => {
  const config = {
    version: AGENT_PLUGIN_CONFIG_VERSION,
    providers: [PROVIDER_A, PROVIDER_B],
    activeProviderId: 'provider-b',
    activeModelId: 'model-b1',
    sessions: [SESSION],
    activeSessionId: 'session-1',
  };
  const content = serializeAgentPluginConfig(config);
  const parsedJson = JSON.parse(content);
  assert.equal(parsedJson.version, 2);
  assert.equal(parsedJson.providers.length, 2);
  assert.equal(parsedJson.providers[0].apiKey, PROVIDER_A.apiKey);
  assert.equal(parsedJson.sessions[0].id, 'session-1');

  const loaded = parseAgentPluginConfig(content);
  assert.equal(loaded.providers.length, 2);
  assert.equal(loaded.providers[0].models.length, 2);
  assert.equal(loaded.activeProviderId, 'provider-b');
  assert.equal(loaded.activeModelId, 'model-b1');
  assert.equal(loaded.sessions.length, 1);
  assert.equal(loaded.sessions[0].title, 'Draw a plan');
  assert.equal(loaded.sessions[0].contextMessages.length, 1);
  assert.equal(loaded.activeSessionId, 'session-1');

  const active = resolveActiveAgentSettings(loaded);
  assert.equal(active.providerId, 'provider-b');
  assert.equal(active.model, 'model-b1');
  assert.equal(active.baseUrl, 'https://b.example.test/v2');

  const fallback = resolveActiveAgentSettings({
    ...loaded,
    activeProviderId: 'missing',
    activeModelId: 'missing',
  });
  assert.equal(fallback.providerId, 'provider-a');
  assert.equal(fallback.model, 'model-a1');

  assert.equal(parseAgentPluginConfig(null), null);
  assert.equal(parseAgentPluginConfig(''), null);
  assert.equal(parseAgentPluginConfig('{bad json'), null);
  assert.equal(parseAgentPluginConfig(JSON.stringify({ version: 2, model: VALID })), null);
  assert.equal(
    parseAgentPluginConfig(JSON.stringify({
      version: AGENT_PLUGIN_CONFIG_VERSION,
      providers: [{ ...PROVIDER_A, baseUrl: 'nope' }],
      sessions: [],
    })),
    null,
  );
  assert.equal(
    parseAgentPluginConfig(JSON.stringify({
      version: AGENT_PLUGIN_CONFIG_VERSION,
      providers: [PROVIDER_A, PROVIDER_A],
      sessions: [],
    })),
    null,
    'duplicate provider ids are refused',
  );
});

test('legacy v1 single-route config migrates to a v2 provider', () => {
  const legacy = JSON.stringify({ version: 1, model: VALID });
  const migrated = parseAgentPluginConfig(legacy);
  assert.equal(migrated.version, 2);
  assert.equal(migrated.providers.length, 1);
  assert.equal(migrated.providers[0].providerId, VALID.providerId);
  assert.equal(migrated.providers[0].models[0].id, VALID.model);
  assert.equal(migrated.activeProviderId, VALID.providerId);
  assert.equal(migrated.activeModelId, VALID.model);
  assert.deepEqual(migrated.sessions, []);

  const active = resolveActiveAgentSettings(migrated);
  assert.equal(active.model, VALID.model);
  assert.equal(active.apiKey, VALID.apiKey);
});

test('session upsert/remove and active model selection update config consistently', () => {
  let config = emptyAgentPluginConfig();
  config = upsertAgentSession(config, SESSION);
  assert.equal(config.sessions.length, 1);
  assert.equal(config.activeSessionId, 'session-1');

  const providersConfig = { ...config, providers: [PROVIDER_A, PROVIDER_B] };
  const selected = setActiveAgentModel(providersConfig, 'provider-b', 'model-b1');
  assert.equal(selected.activeProviderId, 'provider-b');
  assert.equal(selected.activeModelId, 'model-b1');
  assert.equal(setActiveAgentModel(providersConfig, 'missing', 'model'), providersConfig);

  config = removeAgentSession(config, 'session-1');
  assert.deepEqual(config.sessions, []);
  assert.equal(config.activeSessionId, null);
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
