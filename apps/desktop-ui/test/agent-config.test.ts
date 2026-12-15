// Contract tests for the AI agent's model settings and dsh discovery mapping.
// No compiled-in provider/base URL/model is allowed; the route always comes from
// settings or the host's read-only dsh discovery command.

import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

import {
  activeSettingsFromDsh,
  AGENT_DSH_CONFIG_COMMAND,
  AGENT_SETTINGS_KEY,
  loadStoredAgentSettings,
  parseDshConfig,
  parsePositiveIntegerText,
  persistAgentSettings,
  routesFromDsh,
  saveStoredAgentSettings,
  settingsFromDshRoute,
  validateAgentSettings,
} from '../src/agent/config.ts';
import { SHELL_ONLY_COMMANDS } from '../src/host/invoke.ts';
import { readAppSource } from './helpers.ts';

function memoryStorage() {
  const map = new Map();
  return {
    getItem: key => map.has(key) ? map.get(key) : null,
    setItem: (key, value) => { map.set(key, String(value)); },
    removeItem: key => { map.delete(key); },
  };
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

const DSH_ANSWER = {
  source: '/home/me/.dsh/patches/models.yml',
  defaultModel: { provider: 'route-b', model: 'model-b' },
  providers: [
    {
      id: 'route-a',
      displayName: 'Route A',
      api: 'openai-completions',
      baseURL: 'https://a.example/v1',
      apiKeyEnv: 'A_KEY',
      apiKey: 'key-a',
      models: [{ id: 'model-a', name: 'Model A', contextWindow: 64000, maxTokens: 2048, input: ['text'] }],
    },
    {
      id: 'route-b',
      displayName: 'Route B',
      api: 'openai-completions',
      baseURL: 'https://b.example/v1',
      apiKeyEnv: 'B_KEY',
      apiKey: 'key-b',
      headers: { 'x-test': '1' },
      models: [
        { id: 'model-b', name: 'Model B', contextWindow: 200000, maxTokens: 8192, input: ['text', 'image'] },
        { id: 'model-c' },
      ],
    },
  ],
};

test('model settings are never compiled in; the agent source carries no route literal', async () => {
  const source = await readAppSource();
  for (const forbidden of ['llmproxy', 'snakeheartgo', 'deepseek-v4.1-flash', 'LLMPROXY_API_KEY']) {
    assert.equal(source.includes(forbidden), false, `src must not hardcode ${forbidden}`);
  }
  assert.equal(AGENT_DSH_CONFIG_COMMAND, 'cad_ai_agent_dsh_config');
  assert.ok(SHELL_ONLY_COMMANDS.includes(AGENT_DSH_CONFIG_COMMAND));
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

test('settings round-trip through storage; corrupt or missing values are null', () => {
  const storage = memoryStorage();
  assert.equal(loadStoredAgentSettings(storage), null);
  assert.equal(saveStoredAgentSettings(storage, validateAgentSettings(VALID).settings), true);
  const loaded = loadStoredAgentSettings(storage);
  assert.equal(loaded.baseUrl, VALID.baseUrl);
  assert.equal(loaded.model, VALID.model);
  assert.equal(loaded.apiKey, VALID.apiKey);
  storage.setItem(AGENT_SETTINGS_KEY, '{bad json');
  assert.equal(loadStoredAgentSettings(storage), null);
  storage.setItem(AGENT_SETTINGS_KEY, JSON.stringify({ ...VALID, baseUrl: 'nope' }));
  assert.equal(loadStoredAgentSettings(storage), null);
  assert.equal(loadStoredAgentSettings(null), null);
  assert.equal(saveStoredAgentSettings(null, loaded), false);
  const previousWindow = globalThis.window;
  globalThis.window = { localStorage: storage };
  try {
    assert.equal(persistAgentSettings(loaded), true);
  } finally {
    if (previousWindow === undefined) delete globalThis.window;
    else globalThis.window = previousWindow;
  }
});

test('dsh discovery maps providers, models, headers and the active route first', () => {
  const parsed = parseDshConfig(DSH_ANSWER);
  assert.equal(parsed.source, '/home/me/.dsh/patches/models.yml');
  assert.deepEqual(parsed.defaultModel, { provider: 'route-b', model: 'model-b' });
  const routes = routesFromDsh(parsed);
  assert.equal(routes.length, 3);
  assert.equal(routes[0].providerId, 'route-b');
  assert.equal(routes[0].modelId, 'model-b');
  assert.equal(routes[0].settings.contextWindow, 200000);
  assert.equal(routes[0].settings.maxTokens, 8192);
  assert.deepEqual(routes[0].settings.headers, { 'x-test': '1' });
  assert.deepEqual(routes[0].settings.input, ['text', 'image']);
  assert.equal(routes[0].settings.apiKey, 'key-b');
  const active = activeSettingsFromDsh(parsed);
  assert.equal(active.providerId, 'route-b');
  assert.equal(active.model, 'model-b');

  const fallbackRoute = settingsFromDshRoute(
    { id: 'p', baseURL: 'https://p.example/v1', models: [] },
    { id: 'm' },
  );
  assert.equal(fallbackRoute.api, 'openai-completions');
  assert.equal(fallbackRoute.contextWindow, 128000);
  assert.equal(fallbackRoute.maxTokens, 16384);
  assert.deepEqual(fallbackRoute.input, ['text']);
});

test('malformed dsh discovery answers are refused rather than guessed', () => {
  assert.throws(() => parseDshConfig(null), /agent\.dsh\.invalid/);
  const parsed = parseDshConfig({ source: 'x', defaultModel: null, providers: [{}, { id: 'ok', models: [{}] }] });
  assert.equal(parsed.providers.length, 1);
  assert.equal(parsed.providers[0].id, 'ok');
  assert.equal(parsed.providers[0].models.length, 0);
  assert.equal(activeSettingsFromDsh(parsed), null);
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
  }
});
