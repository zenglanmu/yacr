// Offline pi-ai adapter test: a scripted faux provider drives a two-step turn
// (tool call -> tool result -> final text) through runPiAgentTurn. No network.

import test from 'node:test';
import assert from 'node:assert/strict';

import { createModels } from '@earendil-works/pi-ai/models';
import {
  fauxAssistantMessage,
  fauxProvider,
  fauxText,
  fauxToolCall,
} from '@earendil-works/pi-ai/providers/faux';
import { createPiClient, runPiAgentTurn } from '../../../plugins/ai-agent/src/pi-client.ts';

const SETTINGS = {
  providerId: 'test-route',
  displayName: 'Test Route',
  api: 'openai-completions',
  baseUrl: 'https://example.test/v1',
  model: 'test-model',
  apiKey: 'test-key',
  contextWindow: 64000,
  maxTokens: 2048,
  input: ['text', 'image'],
};

test('createPiClient builds the model from runtime settings, not constants', () => {
  const client = createPiClient(SETTINGS);
  assert.equal(client.model.id, 'test-model');
  assert.equal(client.model.provider, 'test-route');
  assert.equal(client.model.baseUrl, 'https://example.test/v1');
  assert.equal(client.model.contextWindow, 64000);
  assert.equal(client.model.maxTokens, 2048);
  assert.deepEqual(client.model.input, ['text', 'image']);
});

test('runPiAgentTurn drives a tool call, feeds toolResult back and finishes with text', async () => {
  const faux = fauxProvider({
    provider: 'faux',
    models: [{ id: 'faux-model', input: ['text', 'image'] }],
  });
  const models = createModels();
  models.setProvider(faux.provider);
  const model = faux.getModel('faux-model');
  assert.ok(model, 'faux model exists');
  faux.setResponses([
    fauxAssistantMessage([fauxToolCall('echo', { text: 'hello' })], { stopReason: 'toolUse' }),
    fauxAssistantMessage(fauxText('final answer')),
  ]);

  const tool = {
    name: 'echo',
    description: 'Echo text',
    parameters: {
      type: 'object',
      properties: { text: { type: 'string' } },
      required: ['text'],
      additionalProperties: false,
    },
  };
  const context = { messages: [{ role: 'user', content: 'please echo', timestamp: 1 }] };
  const events = [];
  const executed = [];
  for await (const event of runPiAgentTurn({
    settings: SETTINGS,
    context,
    client: { models, model },
    beforeStep: () => {
      context.systemPrompt = 'test system prompt';
      context.tools = [tool];
    },
    executeTool: async (call, args) => {
      executed.push([call.name, args]);
      return {
        text: 'echoed: hello',
        images: [{ data: 'aW1n', mimeType: 'image/png' }],
      };
    },
  })) {
    events.push(event);
  }
  assert.deepEqual(executed, [['echo', { text: 'hello' }]]);
  assert.ok(events.some(event => event.type === 'tool_start' && event.call.name === 'echo'));
  assert.ok(events.some(event => event.type === 'tool_result' && event.isError === false));
  assert.ok(events.some(event => event.type === 'text_delta' && event.delta.includes('final answer')));
  assert.ok(events.some(event => event.type === 'done'));

  assert.equal(context.messages.length, 4, 'user + assistant toolCall + toolResult + assistant final');
  assert.equal(context.messages[1].role, 'assistant');
  assert.equal(context.messages[2].role, 'toolResult');
  assert.equal(context.messages[2].isError, false);
  assert.deepEqual(context.messages[2].content[1], {
    type: 'image',
    data: 'aW1n',
    mimeType: 'image/png',
  });
  assert.equal(context.messages[3].role, 'assistant');
});

test('invalid tool arguments become an error toolResult instead of throwing the turn', async () => {
  const faux = fauxProvider({
    provider: 'faux',
    models: [{ id: 'faux-model', input: ['text'] }],
  });
  const models = createModels();
  models.setProvider(faux.provider);
  const model = faux.getModel('faux-model');
  faux.setResponses([
    fauxAssistantMessage([fauxToolCall('echo', {})], { stopReason: 'toolUse' }),
    fauxAssistantMessage(fauxText('recovered')),
  ]);
  const tool = {
    name: 'echo',
    description: 'Echo text',
    parameters: {
      type: 'object',
      properties: { text: { type: 'string' } },
      required: ['text'],
      additionalProperties: false,
    },
  };
  const context = { messages: [] };
  let called = false;
  const events = [];
  for await (const event of runPiAgentTurn({
    settings: SETTINGS,
    context,
    client: { models, model },
    beforeStep: () => { context.tools = [tool]; },
    executeTool: async () => {
      called = true;
      return { text: 'should not run' };
    },
  })) {
    events.push(event);
  }
  assert.equal(called, false, 'invalid args must not reach the handler');
  const result = events.find(event => event.type === 'tool_result');
  assert.ok(result);
  assert.equal(result.isError, true);
  assert.match(result.result.text, /Validation failed|missing|Invalid tool arguments|type|string/i);
  assert.ok(events.some(event => event.type === 'done'));
});
