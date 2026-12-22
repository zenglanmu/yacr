// Contract tests for the AI agent plugin host (bundled UI plugin loader,
// sidebar contribution store, generic plugin config wire parsing and the
// plugin-domain ownership mirror).

import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

import {
  AI_AGENT_PLUGIN_GLOBAL,
  AI_AGENT_PLUGIN_ID,
  activeSidebarId,
  closeSidebar,
  loadBundledUiPlugin,
  parsePluginConfigRead,
  parsePluginConfigWrite,
  registerSidebarContribution,
  resetUiPluginsForTests,
  setSidebarOpen,
  sidebarContributions,
  toggleSidebar,
  validateSidebarContribution,
  validateUiPluginModule,
} from '../src/plugins/ui-plugins.ts';
import { DOMAIN_COMMANDS } from '../src/commands/command-domains.ts';
import { AGENT_DOMAIN_COMMANDS } from '../../../plugins/ai-agent/src/domains/command-ownership.ts';
import { readAppSource, readModule } from './helpers.ts';

function pluginModule(overrides = {}) {
  return {
    abiVersion: 1,
    id: AI_AGENT_PLUGIN_ID,
    name: 'AI Agent',
    version: '0.1.0',
    activate(host) {
      host.registerSidebar({
        id: AI_AGENT_PLUGIN_ID,
        labelKey: 'agent.title',
        icon: 'sparkles',
        component: () => null,
      });
    },
    ...overrides,
  };
}

test('sidebar contribution validation accepts a complete descriptor and rejects bad shapes', () => {
  const valid = validateSidebarContribution({
    id: 'ai-agent',
    labelKey: 'agent.title',
    icon: 'sparkles',
    component: () => null,
  });
  assert.equal(valid.id, 'ai-agent');
  assert.equal(valid.order, 100);
  for (const bad of [
    null,
    { id: 'Bad Id', labelKey: 'agent.title', icon: 'sparkles', component: () => null },
    { id: 'ai-agent', labelKey: '', icon: 'sparkles', component: () => null },
    { id: 'ai-agent', labelKey: 'agent.title', icon: '', component: () => null },
    { id: 'ai-agent', labelKey: 'agent.title', icon: 'sparkles', component: 'nope' },
    { id: 'ai-agent', labelKey: 'agent.title', icon: 'sparkles', component: () => null, order: 'first' },
  ]) {
    assert.throws(() => validateSidebarContribution(bad), /plugin\.contract_invalid/);
  }
});

test('ui plugin module validation enforces ABI, id and required hooks', () => {
  assert.equal(validateUiPluginModule(pluginModule(), AI_AGENT_PLUGIN_ID).id, AI_AGENT_PLUGIN_ID);
  assert.throws(
    () => validateUiPluginModule(pluginModule({ abiVersion: 2 }), AI_AGENT_PLUGIN_ID),
    /plugin\.abi_mismatch: 2/,
  );
  assert.throws(
    () => validateUiPluginModule(pluginModule({ id: 'other' }), AI_AGENT_PLUGIN_ID),
    /plugin\.contract_invalid: id/,
  );
  assert.throws(
    () => validateUiPluginModule(pluginModule({ activate: undefined }), AI_AGENT_PLUGIN_ID),
    /plugin\.contract_invalid: activate/,
  );
});

test('sidebar store registers once, refuses duplicates and toggles a single open panel', () => {
  resetUiPluginsForTests();
  assert.deepEqual(sidebarContributions(), []);
  const contribution = registerSidebarContribution({
    id: 'ai-agent',
    labelKey: 'agent.title',
    icon: 'sparkles',
    component: () => null,
  });
  assert.equal(contribution.id, 'ai-agent');
  assert.throws(
    () => registerSidebarContribution(contribution),
    /plugin\.duplicate_id: ai-agent/,
  );
  assert.equal(activeSidebarId(), null);
  toggleSidebar('ai-agent');
  assert.equal(activeSidebarId(), 'ai-agent');
  toggleSidebar('ai-agent');
  assert.equal(activeSidebarId(), null);
  setSidebarOpen('missing', true);
  assert.equal(activeSidebarId(), null, 'unknown contribution cannot open');
  setSidebarOpen('ai-agent', true);
  closeSidebar('ai-agent');
  assert.equal(activeSidebarId(), null);
  resetUiPluginsForTests();
});

test('bundled plugin loader injects style and module once and activates the sidebar', async () => {
  resetUiPluginsForTests();
  const globals = new Map();
  const styles = [];
  const scripts = [];
  let exposed = 0;
  const register = value => registerSidebarContribution(value);
  await loadBundledUiPlugin({
    baseUri: 'tauri://localhost/',
    exposeReact: () => { exposed += 1; },
    readGlobal: name => globals.get(name),
    injectStyle: url => styles.push(url),
    injectScript: async url => {
      scripts.push(url);
      globals.set(AI_AGENT_PLUGIN_GLOBAL, pluginModule());
    },
    registerSidebar: register,
  });
  assert.equal(exposed, 1);
  assert.deepEqual(styles, ['tauri://localhost/plugins/ai-agent.css']);
  assert.deepEqual(scripts, ['tauri://localhost/plugins/ai-agent.js']);
  assert.equal(sidebarContributions().length, 1);
  assert.equal(sidebarContributions()[0].labelKey, 'agent.title');

  // A second load sees the global and activates without re-injecting.
  resetUiPluginsForTests();
  await loadBundledUiPlugin({
    baseUri: 'tauri://localhost/',
    exposeReact: () => { exposed += 1; },
    readGlobal: name => globals.get(name),
    injectStyle: url => styles.push(url),
    injectScript: async url => scripts.push(url),
    registerSidebar: register,
  });
  assert.equal(styles.length, 1);
  assert.equal(scripts.length, 1);
  assert.equal(sidebarContributions().length, 1);
  resetUiPluginsForTests();
});

test('bundled plugin activation receives the routed invoke and shared SQL lane', async () => {
  resetUiPluginsForTests();
  const globals = new Map();
  const calls = [];
  let captured = null;
  const invokeStub = async (command, args) => { calls.push([command, args]); return {}; };
  const sqlStub = async () => ({ results: [] });
  const base = pluginModule();
  globals.set(AI_AGENT_PLUGIN_GLOBAL, {
    ...base,
    async activate(host) {
      captured = host;
      host.registerSidebar({
        id: AI_AGENT_PLUGIN_ID,
        labelKey: 'agent.title',
        icon: 'sparkles',
        component: () => null,
      });
    },
  });
  await loadBundledUiPlugin({
    readGlobal: name => globals.get(name),
    injectStyle: () => {},
    injectScript: async () => {},
    services: { invoke: invokeStub, sql: sqlStub },
  });
  assert.equal(captured.invoke, invokeStub);
  assert.equal(captured.sql, sqlStub);
  assert.equal(sidebarContributions().length, 1);
  resetUiPluginsForTests();
});

test('bundled plugin loader resolves injected URLs from the supplied document base in dev mode', async () => {
  resetUiPluginsForTests();
  const globals = new Map();
  const styles = [];
  const scripts = [];
  await loadBundledUiPlugin({
    // Vite dev page: baseURI is http://localhost:1420/, no explicit baseUri.
    document: { baseURI: 'http://localhost:1420/' } as unknown as Document,
    exposeReact: () => {},
    readGlobal: name => globals.get(name),
    injectStyle: url => styles.push(url),
    injectScript: async url => {
      scripts.push(url);
      globals.set(AI_AGENT_PLUGIN_GLOBAL, pluginModule());
    },
    registerSidebar: value => registerSidebarContribution(value),
  });
  assert.deepEqual(styles, ['http://localhost:1420/plugins/ai-agent.css']);
  assert.deepEqual(scripts, ['http://localhost:1420/plugins/ai-agent.js']);
  resetUiPluginsForTests();
});

test('bundled plugin loader prefers explicit baseUri and falls back only without a document', async () => {
  resetUiPluginsForTests();
  const globals = new Map();
  const styles = [];
  const scripts = [];
  const injectUrls = () => ({
    readGlobal: name => globals.get(name),
    injectStyle: url => styles.push(url),
    injectScript: async url => {
      scripts.push(url);
      globals.set(AI_AGENT_PLUGIN_GLOBAL, pluginModule());
    },
    registerSidebar: value => registerSidebarContribution(value),
  });
  // Explicit baseUri wins over the resolved document base.
  await loadBundledUiPlugin({
    baseUri: 'tauri://localhost/',
    document: { baseURI: 'http://localhost:1420/' } as unknown as Document,
    ...injectUrls(),
  });
  assert.deepEqual(styles, ['tauri://localhost/plugins/ai-agent.css']);
  assert.deepEqual(scripts, ['tauri://localhost/plugins/ai-agent.js']);
  resetUiPluginsForTests();

  // No document and no baseUri: keep the Tauri production fallback.
  globals.clear();
  styles.length = 0;
  scripts.length = 0;
  await loadBundledUiPlugin({
    document: null,
    ...injectUrls(),
  });
  assert.deepEqual(styles, ['tauri://localhost/plugins/ai-agent.css']);
  assert.deepEqual(scripts, ['tauri://localhost/plugins/ai-agent.js']);
  resetUiPluginsForTests();
});

test('bundled plugin loader rejects malformed globals and failed activation', async () => {
  await assert.rejects(
    loadBundledUiPlugin({
      readGlobal: () => pluginModule({ id: 'wrong-id' }),
      registerSidebar: registerSidebarContribution,
    }),
    /plugin\.contract_invalid: id/,
  );
  await assert.rejects(
    loadBundledUiPlugin({
      readGlobal: () => pluginModule({
        activate(host) {
          host.registerSidebar({ id: 'bad/id', labelKey: 'agent.title', icon: 'x', component: () => null });
        },
      }),
      registerSidebar: chained => registerSidebarContribution(chained),
    }),
    /plugin\.contract_invalid/,
  );
  resetUiPluginsForTests();
});

test('generic plugin config responses are validated, never coerced', () => {
  assert.deepEqual(parsePluginConfigRead({ id: 'ai-agent', content: null }), { content: null });
  assert.deepEqual(parsePluginConfigRead({ id: 'ai-agent', content: '{}' }), { content: '{}' });
  assert.throws(() => parsePluginConfigRead(null), /plugin\.config_invalid: read/);
  assert.throws(() => parsePluginConfigRead({ content: 42 }), /plugin\.config_invalid: read/);
  assert.deepEqual(parsePluginConfigWrite({ id: 'ai-agent', bytes: 12 }), { bytes: 12 });
  assert.throws(() => parsePluginConfigWrite({ id: 'ai-agent', bytes: -1 }), /plugin\.config_invalid: write/);
  assert.throws(() => parsePluginConfigWrite({}), /plugin\.config_invalid: write/);
});

test('plugin command ownership mirror equals the host domain table', () => {
  for (const domain of ['bim', 'concept', 'mechanical']) {
    assert.deepEqual(
      [...AGENT_DOMAIN_COMMANDS[domain]].sort(),
      [...DOMAIN_COMMANDS[domain]].sort(),
      `${domain} ownership drifted`,
    );
  }
});

test('the host app no longer embeds agent implementation source', async () => {
  const app = await readAppSource();
  assert.equal(app.includes('AgentSidebar'), false, 'host must load the agent plugin instead of importing it');
  assert.equal(app.includes("yacr.agent.settings"), false);
  assert.equal(app.includes("from './agent/"), false);
  const workspace = await readModule('components/Workspace.tsx');
  assert.ok(workspace.includes("from './PluginSidebar.tsx'"));
  const main = await readModule('main.tsx');
  assert.equal(main.includes('agent/agent.css'), false);
  const sidebar = await readModule('components/PluginSidebar.tsx');
  assert.ok(sidebar.includes('runSql'), 'host sidebar must share the SQL console lane');
  const hostSpec = await readModule('plugins/ui-plugins.ts');
  assert.ok(hostSpec.includes('readonly sql:'), 'plugin host API must expose SQL');
  const packageJson = JSON.parse(await readFile(new URL('../package.json', import.meta.url), 'utf8'));
  assert.ok(packageJson.scripts['build:plugins'].includes('build-vendor-plugin.sh'));
  assert.ok(packageJson.scripts['build:plugins'].includes('build-ai-agent-plugin.sh'));
  assert.ok(packageJson.scripts.test.includes('plugins/ai-agent/tsconfig.json'));
});
