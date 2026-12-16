// Registry contract for the code-mode AI agent: only camera/screenshot tools,
// the dedicated SQL query tool, and the JS script runner are model-callable;
// all other CAD operations are documented as `cad` script API methods.

import test from 'node:test';
import assert from 'node:assert/strict';

import {
  AGENT_DOMAINS,
  agentDomainDefinition,
  createAgentRegistry,
  createAgentToolState,
  isAgentDomain,
} from '../../../plugins/ai-agent/src/registry.ts';
import { describeAgentScriptApi } from '../../../plugins/ai-agent/src/script-api.ts';
import { DRAWING_TOOLS } from '../../../plugins/ai-agent/src/domains/primitives.ts';

function contextFor(registry) {
  return {
    domain: registry.domain.id,
    invoke: async () => { throw new Error('unexpected invoke'); },
    state: registry.state,
  };
}

test('the model-callable surface is domain selection, camera/screenshot, SQL and JS scripts', () => {
  for (const domain of ['cad2d', 'concept']) {
    const registry = createAgentRegistry(domain);
    assert.deepEqual(
      registry.activeTools().map(tool => tool.name),
      ['select_domain', 'get_camera', 'set_camera', 'standard_view', 'capture_view', 'sql_query', 'run_js_script'],
    );
  }
  const registry = createAgentRegistry('cad2d');
  for (const old of ['draw_rectangle', 'draw_line', 'move_entities', 'list_layers', 'list_tool_packs', 'load_tool_pack', 'load_skill', 'inspect_scene']) {
    assert.equal(registry.activeTools().some(tool => tool.name === old), false, `${old} must not be a model tool`);
  }
});

test('an undecided conversation asks the user to choose a domain instead of reading host UI state', () => {
  let selected = null;
  const registry = createAgentRegistry(null, { commands: null, apiOperations: null }, {
    onSelectDomain: domain => { selected = domain; },
  });
  assert.equal(registry.domain, null);
  const prompt = registry.buildSystemPrompt();
  assert.match(prompt, /not selected yet/i);
  assert.match(prompt, /Do not read or rely on the current application UI configuration/i);
  assert.match(prompt, /ask the user/i);
  assert.match(prompt, /select_domain/);
  assert.match(prompt, /`cad2d`/);
  assert.match(prompt, /`concept`/);
  assert.equal(prompt.includes('cad.drawRectangle'), false, 'no script API before a domain is selected');
  assert.equal(prompt.includes('cad.createBoxMass'), false);

  const context = {
    domain: null,
    invoke: async () => { throw new Error('unexpected invoke'); },
    state: registry.state,
  };
  return registry.dispatch('select_domain', { domain: 'concept' }, context).then(result => {
    assert.equal(selected, 'concept');
    assert.match(result.text, /concept/);
    return assert.rejects(
      registry.dispatch('select_domain', { domain: 'bim' }, context),
      /agent\.invalid_args: domain must be/,
    );
  });
});

test('a selected conversation prompt says the domain came from the conversation and can switch', () => {
  const registry = createAgentRegistry('cad2d');
  const prompt = registry.buildSystemPrompt();
  assert.match(prompt, /determined from this conversation/i);
  assert.match(prompt, /not from the current application UI configuration/i);
  assert.match(prompt, /select_domain/);
});

test('the system prompt documents the cad script API per domain instead of per-operation tools', () => {
  const cad2d = createAgentRegistry('cad2d');
  const cadPrompt = cad2d.buildSystemPrompt();
  assert.match(cadPrompt, /2D CAD drafting/);
  assert.match(cadPrompt, /run_js_script/);
  assert.match(cadPrompt, /sql_query/);
  assert.match(cadPrompt, /cad\.drawRectangle/);
  assert.match(cadPrompt, /cad\.createLayer/);
  assert.match(cadPrompt, /cad\.inspectScene/);
  assert.match(cadPrompt, /exposed for cad2d \(only these methods are callable\)/);
  assert.match(cadPrompt, /cad\.listTools\(\{ all: true \}\)/);
  assert.match(cadPrompt, /`cad\.listTools\(\)` returns just the current domain/);
  assert.equal(cadPrompt.includes('cad.createBoxMass'), false);
  assert.equal(cadPrompt.includes('list_tool_packs'), false);

  const concept = createAgentRegistry('concept');
  const conceptPrompt = concept.buildSystemPrompt();
  assert.match(conceptPrompt, /concept/);
  assert.match(conceptPrompt, /cad\.createBoxMass/);
  assert.match(conceptPrompt, /cad\.booleanBodies/);
  assert.match(conceptPrompt, /cad\.drawRectangle/);
  assert.equal(conceptPrompt.includes('cad\.drawRectangle'.replace('\\.', '.')), true);
  assert.match(describeAgentScriptApi(agentDomainDefinition('concept')), /cad\.paintEntities/);
  assert.equal(describeAgentScriptApi(agentDomainDefinition('cad2d')).includes('cad.createBoxMass'), false);
});

test('the JS script API exposes read helper methods in both domains', () => {
  for (const domain of AGENT_DOMAINS) {
    const doc = describeAgentScriptApi(domain);
    for (const method of ['status', 'outliner', 'layers', 'selection', 'entityIds', 'command']) {
      assert.ok(doc.includes(`- cad.${method}(`), `${domain.id} missing cad.${method}`);
    }
  }
});

test('unknown tool names are explicit errors instead of falling back to a script or no-op', async () => {
  const registry = createAgentRegistry('cad2d');
  const context = contextFor(registry);
  await assert.rejects(
    registry.dispatch('draw_rectangle', { origin: [0, 0], width: 1, height: 1 }, context),
    /agent\.unknown_tool: draw_rectangle/,
  );
  await assert.rejects(
    registry.dispatch('load_tool_pack', { pack: 'draw' }, context),
    /agent\.unknown_tool: load_tool_pack/,
  );
});

test('every active tool has a unique name, description and JSON-schema parameters object', () => {
  for (const domain of AGENT_DOMAINS) {
    const registry = createAgentRegistry(domain.id, { commands: null, apiOperations: null });
    const seen = new Set();
    for (const tool of registry.activeTools()) {
      assert.equal(typeof tool.name, 'string');
      assert.equal(typeof tool.description, 'string');
      assert.ok(tool.description.length > 0, `${domain.id}/${tool.name} description`);
      assert.equal(tool.parameters.type, 'object', `${domain.id}/${tool.name} schema type`);
      assert.equal(typeof tool.handler, 'function');
      assert.equal(seen.has(tool.name), false, `duplicate tool name ${tool.name}`);
      seen.add(tool.name);
    }
  }
  assert.equal(isAgentDomain('cad2d'), true);
  assert.equal(isAgentDomain('concept'), true);
  assert.equal(isAgentDomain('bim'), false);
  assert.equal(agentDomainDefinition('cad2d').id, 'cad2d');
  assert.ok(DRAWING_TOOLS.some(tool => tool.name === 'draw_rectangle'));
});

test('fresh state reflects script mode and has no legacy pack/skill disclosure state', () => {
  const state = createAgentToolState();
  assert.deepEqual([...state.loadedPacks], ['script']);
  assert.deepEqual([...state.loadedSkills], []);
});
