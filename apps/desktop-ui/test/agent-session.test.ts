// Contract tests for conversation sessions: domain choice, persistence
// callbacks, restore and edit/resend truncation. Uses a deterministic turn
// runner so no network request is made.

import test from 'node:test';
import assert from 'node:assert/strict';

import { AGENT_MAX_STEPS, createAgentConversation } from '../../../plugins/ai-agent/src/session.ts';
import { parseAgentPluginConfig, serializeAgentPluginConfig, upsertAgentSession, emptyAgentPluginConfig } from '../../../plugins/ai-agent/src/config.ts';

const SETTINGS = {
  providerId: 'p1',
  displayName: 'Provider One',
  api: 'openai-completions',
  baseUrl: 'https://example.test/v1',
  model: 'm1',
  apiKey: 'secret',
  contextWindow: 32000,
  maxTokens: 1024,
  input: ['text'],
};

const capabilities = { commands: null, apiOperations: null };

function fakeTurn(reply) {
  return async function* turn() {
    yield { type: 'step_start', step: 0 };
    yield { type: 'text_delta', step: 0, delta: reply };
    yield { type: 'done', steps: 1, message: {} };
  };
}

test('a restored session preserves items/context and starts with no domain until chosen', () => {
  const stored = {
    id: 'session-restore',
    title: 'Old chat',
    createdAt: 10,
    updatedAt: 20,
    domain: null,
    items: [{ id: 'u1', role: 'user', text: 'hello', thinking: '', images: [], toolCalls: [], error: null }],
    contextMessages: [{ role: 'user', content: 'hello', timestamp: 10 }],
  };
  const conversation = createAgentConversation({
    id: stored.id,
    initial: stored,
    invoke: async () => { throw new Error('unexpected invoke'); },
    capabilities,
    settings: SETTINGS,
  });
  assert.equal(conversation.id, stored.id);
  assert.equal(conversation.getSnapshot().title, 'Old chat');
  assert.equal(conversation.getSnapshot().domain, null);
  assert.equal(conversation.getSnapshot().items.length, 1);
  assert.equal(conversation.exportSession().contextMessages.length, 1);

  const persisted = [];
  const live = createAgentConversation({
    id: 'new-session',
    invoke: async () => { throw new Error('unexpected invoke'); },
    capabilities,
    settings: SETTINGS,
    onPersist: record => persisted.push(record),
  });
  live.setDomain('cad2d');
  assert.equal(live.getSnapshot().domain, 'cad2d');
  assert.match(live.registry.buildSystemPrompt(), /2D CAD drafting/);
  assert.equal(persisted.at(-1).domain, 'cad2d');
  assert.equal(persisted.at(-1).items.length, 0);

  const config = upsertAgentSession(emptyAgentPluginConfig(), {
    ...stored,
    domain: 'cad2d',
  });
  const roundTrip = parseAgentPluginConfig(serializeAgentPluginConfig({
    ...config,
    providers: [{
      providerId: 'p1',
      displayName: 'Provider One',
      api: 'openai-completions',
      baseUrl: 'https://example.test/v1',
      apiKey: 'secret',
      models: [{ id: 'm1', contextWindow: 32000, maxTokens: 1024, input: ['text'] }],
    }],
    activeProviderId: 'p1',
    activeModelId: 'm1',
  }));
  assert.equal(roundTrip.sessions[0].domain, 'cad2d');
  assert.equal(roundTrip.sessions[0].contextMessages.length, 1);
});

test('send persists messages and editAndResend truncates context from the edited user message', async () => {
  const persisted = [];
  const conversation = createAgentConversation({
    id: 'session-edit',
    invoke: async () => { throw new Error('unexpected invoke'); },
    capabilities,
    settings: SETTINGS,
    onPersist: record => persisted.push(record),
    turnRunner: fakeTurn('reply'),
  });

  await conversation.send('first');
  await conversation.send('second');
  let snapshot = conversation.getSnapshot();
  assert.equal(snapshot.items.length, 4);
  const firstUserId = snapshot.items[0].id;
  assert.equal(snapshot.title, 'first');

  await conversation.editAndResend(firstUserId, 'edited');
  snapshot = conversation.getSnapshot();
  assert.equal(snapshot.items.length, 2);
  assert.equal(snapshot.items[0].role, 'user');
  assert.equal(snapshot.items[0].text, 'edited');
  assert.equal(snapshot.items[1].role, 'assistant');
  assert.equal(snapshot.title, 'edited');

  const users = conversation.exportSession().contextMessages
    .filter(message => message.role === 'user');
  assert.equal(users.length, 1, 'edited message replaces the old branch');
  assert.equal(users[0].content, 'edited');
  assert.ok(persisted.length >= 4);
});


test('a long-running complex build gets a high step ceiling instead of the old 24-step cutoff', async () => {
  assert.ok(AGENT_MAX_STEPS >= 128);
  let received = null;
  const conversation = createAgentConversation({
    id: 'session-long-build',
    invoke: async () => { throw new Error('unexpected invoke'); },
    capabilities,
    settings: SETTINGS,
    turnRunner: async function* turn(options) {
      received = options.maxSteps;
      yield { type: 'done', steps: 1, message: {} };
    },
  });
  await conversation.send('build a complex bridge');
  assert.equal(received, AGENT_MAX_STEPS);
});
