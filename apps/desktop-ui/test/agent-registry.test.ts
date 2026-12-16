// Progressive-disclosure registry contract for the AI agent.
//
// The system prompt carries domain guidance and pack/skill indexes only; tool
// schemas are assembled from packs and become active only after load_tool_pack.
// The generated commands pack comes from the host vocabulary filtered by the
// shared domain-ownership table.

import test from 'node:test';
import assert from 'node:assert/strict';

import {
  AGENT_DOMAINS,
  agentDomainDefinition,
  createAgentRegistry,
  createAgentToolState,
  isAgentDomain,
} from '../../../plugins/ai-agent/src/registry.ts';
import { CORE_PACK, UNIVERSAL_TOOL_NAMES } from '../../../plugins/ai-agent/src/universal-tools.ts';
import { DRAWING_TOOLS } from '../../../plugins/ai-agent/src/domains/primitives.ts';

function contextFor(registry) {
  return {
    domain: registry.domain.id,
    invoke: async () => { throw new Error('unexpected invoke'); },
    state: registry.state,
  };
}

test('the universal camera/capture tools and their names are stable across domains', () => {
  assert.deepEqual(UNIVERSAL_TOOL_NAMES, [
    'get_camera', 'set_camera', 'standard_view', 'capture_view', 'inspect_scene',
  ]);
  for (const domain of ['cad2d', 'concept']) {
    const registry = createAgentRegistry(domain);
    const names = registry.activeTools().map(tool => tool.name);
    for (const name of UNIVERSAL_TOOL_NAMES) assert.ok(names.includes(name), `${domain} missing ${name}`);
  }
  assert.equal(CORE_PACK.id, 'core');
});

test('only the core pack and disclosure meta-tools are active initially', () => {
  const registry = createAgentRegistry('cad2d');
  const names = registry.activeTools().map(tool => tool.name);
  assert.deepEqual(names.slice(0, 3), ['list_tool_packs', 'load_tool_pack', 'load_skill']);
  for (const name of UNIVERSAL_TOOL_NAMES) assert.ok(names.includes(name));
  assert.equal(names.includes('draw_line'), false, 'domain tools require disclosure');
  assert.equal(names.includes('move_entities'), false);
  assert.equal(registry.state.loadedPacks.has('core'), true);
  assert.deepEqual([...registry.state.loadedSkills], []);
});

test('the prompt lists pack/skill indexes but not tool schemas or domain tool names', () => {
  const registry = createAgentRegistry('cad2d');
  const prompt = registry.buildSystemPrompt();
  assert.match(prompt, /2D CAD drafting/);
  assert.match(prompt, /### Available tool packs/);
  assert.match(prompt, /- draw /);
  assert.match(prompt, /### Available skills/);
  assert.match(prompt, /cad2d-drawing/);
  assert.equal(prompt.includes('"parameters"'), false);
  assert.equal(prompt.includes('draw_line'), false);
  assert.equal(prompt.includes('Create geometry from'), false);
});

test('load_tool_pack activates its schemas in the next active tool list and prompt guidance', async () => {
  const registry = createAgentRegistry('cad2d');
  const context = contextFor(registry);
  const listed = await registry.dispatch('list_tool_packs', {}, context);
  assert.match(listed.text, /"id": "draw"/);
  assert.match(listed.text, /list_entities/);

  const loaded = await registry.dispatch('load_tool_pack', { pack: 'draw' }, context);
  assert.match(loaded.text, /"loaded": "draw"/);
  assert.match(loaded.text, /draw_rectangle/);
  const names = registry.activeTools().map(tool => tool.name);
  assert.ok(names.includes('draw_line'));
  assert.ok(names.includes('draw_rectangle'));
  assert.ok(registry.state.loadedPacks.has('draw'));
  const prompt = registry.buildSystemPrompt();
  assert.match(prompt, /- draw \[loaded\]/);
  assert.match(prompt, /Drawing tools create geometry/);

  // Loading again is idempotent.
  const again = await registry.dispatch('load_tool_pack', { pack: 'draw' }, context);
  assert.match(again.text, /"alreadyLoaded": true/);
});

test('load_skill returns the playbook and records it; unknown packs/skills are explicit errors', async () => {
  const registry = createAgentRegistry('concept');
  const context = contextFor(registry);
  const skill = await registry.dispatch('load_skill', { name: 'concept-massing-from-views' }, context);
  assert.match(skill.text, /Concept massing from reference views/);
  assert.match(skill.text, /create_box_mass/);
  assert.ok(registry.state.loadedSkills.has('concept-massing-from-views'));
  assert.match(registry.buildSystemPrompt(), /concept-massing-from-views \[loaded\]/);

  await assert.rejects(
    registry.dispatch('load_tool_pack', { pack: 'nope' }, context),
    /agent\.unknown_pack: nope/,
  );
  await assert.rejects(
    registry.dispatch('load_skill', { name: 'nope' }, context),
    /agent\.unknown_skill: nope/,
  );
  await assert.rejects(
    registry.dispatch('draw_line', {}, context),
    /agent\.tool_inactive: draw_line/,
  );
});

test('concept exposes massing and presentation packs but they stay hidden until loaded', async () => {
  const registry = createAgentRegistry('concept');
  const packs = registry.packs.map(pack => pack.id);
  assert.deepEqual(packs.slice(0, 6), ['core', 'sketch', 'massing', 'presentation', 'edit', 'layers']);
  const names = registry.activeTools().map(tool => tool.name);
  assert.equal(names.includes('create_box_mass'), false);
  const context = contextFor(registry);
  await registry.dispatch('load_tool_pack', { pack: 'massing' }, context);
  const loaded = registry.activeTools().map(tool => tool.name);
  assert.ok(loaded.includes('create_box_mass'));
  assert.ok(loaded.includes('extrude_profile'));
  assert.ok(loaded.includes('boolean_bodies'));
  assert.ok(loaded.includes('create_pyramid'));
});

test('the generated command pack is assembled from the host vocabulary and domain ownership', () => {
  const vocabulary = ['LINE', 'SCENE', 'WALL', 'SAVE', 'SHINYNEW'];
  const cad2d = createAgentRegistry('cad2d', { commands: vocabulary, apiOperations: null });
  const cad2dPack = cad2d.packs.find(pack => pack.id === 'commands');
  assert.ok(cad2dPack, 'commands pack is generated when vocabulary is present');
  const cad2dTool = cad2dPack.tools.find(tool => tool.name === 'run_command');
  const cad2dEnum = cad2dTool.parameters.properties.command.enum;
  assert.ok(cad2dEnum.includes('LINE'));
  assert.ok(cad2dEnum.includes('SAVE'));
  assert.ok(cad2dEnum.includes('SHINYNEW'), 'new host command appears automatically');
  assert.equal(cad2dEnum.includes('SCENE'), false, 'concept-owned command stays out of cad2d');
  assert.equal(cad2dEnum.includes('WALL'), false, 'BIM-owned command stays out');

  const concept = createAgentRegistry('concept', { commands: vocabulary, apiOperations: null });
  const conceptPack = concept.packs.find(pack => pack.id === 'commands');
  const conceptEnum = conceptPack.tools.find(tool => tool.name === 'run_command')
    .parameters.properties.command.enum;
  assert.ok(conceptEnum.includes('SCENE'));
  assert.ok(conceptEnum.includes('SHINYNEW'));
  assert.equal(conceptEnum.includes('WALL'), false);

  const noVocabulary = createAgentRegistry('cad2d', { commands: [], apiOperations: null });
  assert.equal(noVocabulary.packs.some(pack => pack.id === 'commands'), false);
});

test('every registered tool across packs has a unique name and a JSON-schema parameters object', () => {
  for (const domain of AGENT_DOMAINS) {
    const registry = createAgentRegistry(domain.id, { commands: null, apiOperations: null });
    const seen = new Set();
    for (const pack of registry.packs) {
      for (const tool of pack.tools) {
        assert.equal(typeof tool.name, 'string', `${domain.id} tool name`);
        assert.equal(tool.name.length > 0, true);
        assert.equal(typeof tool.description, 'string');
        assert.equal(tool.parameters.type, 'object', `${domain.id}/${tool.name} schema type`);
        assert.equal(typeof tool.handler, 'function');
        assert.equal(seen.has(tool.name), false, `duplicate tool name ${tool.name} in ${domain.id}`);
        seen.add(tool.name);
      }
    }
  }
  assert.equal(isAgentDomain('cad2d'), true);
  assert.equal(isAgentDomain('concept'), true);
  assert.equal(isAgentDomain('bim'), false);
  assert.equal(agentDomainDefinition('cad2d').id, 'cad2d');
  assert.ok(DRAWING_TOOLS.some(tool => tool.name === 'draw_rectangle'));
});

test('new tool state starts with core and supports fresh disclosure state per conversation', () => {
  const state = createAgentToolState();
  assert.deepEqual([...state.loadedPacks], ['core']);
  assert.deepEqual([...state.loadedSkills], []);
});
