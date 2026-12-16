// One AI conversation for one application domain.
//
// The session owns the pi-ai context, the progressive-disclosure state inside
// its registry, the abort controller, and a small immutable UI snapshot for
// React (`useSyncExternalStore`). React never touches pi-ai directly.

import type { Context, Message, Tool } from '@earendil-works/pi-ai';
import type { AgentInvoke } from './types.ts';
import { createAgentRegistry } from './registry.ts';
import type { AgentRegistry } from './registry.ts';
import { runPiAgentTurn, imageBlock } from './pi-client.ts';
import type { AgentImage, AgentModelSettings, AgentSqlRunner, AgentToolContext } from './types.ts';
import type { AgentDomainId } from './types.ts';

/** One tool call shown in the chat transcript. */
export interface UiToolCall {
  readonly id: string;
  readonly name: string;
  readonly args: unknown;
  readonly status: 'running' | 'ok' | 'error';
  readonly text: string | null;
  readonly images: readonly AgentImage[];
}

/** One chat transcript row. */
export interface UiChatItem {
  readonly id: string;
  readonly role: 'user' | 'assistant';
  readonly text: string;
  readonly thinking: string;
  readonly images: readonly AgentImage[];
  readonly toolCalls: readonly UiToolCall[];
  readonly error: string | null;
}

/** Immutable snapshot read by React. */
export interface AgentConversationSnapshot {
  readonly domain: AgentDomainId;
  readonly items: readonly UiChatItem[];
  readonly running: boolean;
  readonly loadedPacks: readonly string[];
  readonly loadedSkills: readonly string[];
  readonly modelLabel: string | null;
}

/** Host capability discovery used to assemble the domain's registry. */
export interface AgentHostCapabilitiesInput {
  readonly commands: readonly string[] | null;
  readonly apiOperations: readonly string[] | null;
  readonly aliases?: ReadonlyMap<string, string>;
}

async function readStringArray(invoke: AgentInvoke, command: string): Promise<readonly string[] | null> {
  try {
    const raw = await invoke<unknown>(command);
    if (!Array.isArray(raw)) return null;
    return raw.filter((item): item is string => typeof item === 'string');
  } catch {
    return null;
  }
}

async function readCommandAliases(invoke: AgentInvoke): Promise<ReadonlyMap<string, string>> {
  try {
    const raw = await invoke<unknown>('cad_command_aliases');
    if (!Array.isArray(raw)) return new Map();
    const aliases = new Map<string, string>();
    for (const item of raw) {
      if (item === null || typeof item !== 'object' || Array.isArray(item)) continue;
      const entry = item as Record<string, unknown>;
      if (typeof entry['alias'] !== 'string' || typeof entry['command'] !== 'string') continue;
      const alias = entry['alias'].trim().toUpperCase();
      const command = entry['command'].trim().toUpperCase();
      if (alias !== '' && command !== '' && !aliases.has(alias)) aliases.set(alias, command);
    }
    return aliases;
  } catch {
    return new Map();
  }
}

async function readApiOperations(invoke: AgentInvoke): Promise<readonly string[] | null> {
  try {
    const raw = await invoke<Record<string, unknown>>('cad_api_status');
    if (!raw || !Array.isArray(raw['operations'])) return null;
    const names: string[] = [];
    for (const item of raw['operations'] as unknown[]) {
      if (item === null || typeof item !== 'object' || Array.isArray(item)) continue;
      const entry = item as Record<string, unknown>;
      if (entry['status'] === 'supported'
        && typeof entry['namespace'] === 'string' && typeof entry['operation'] === 'string') {
        names.push(`${entry['namespace']}.${entry['operation']}`);
      }
    }
    return names;
  } catch {
    return null;
  }
}

/** Read the host's command/API capabilities once for registry assembly. */
export async function discoverAgentCapabilities(invoke: AgentInvoke): Promise<AgentHostCapabilitiesInput> {
  const [commands, apiOperations, aliases] = await Promise.all([
    readStringArray(invoke, 'cad_commands'),
    readApiOperations(invoke),
    readCommandAliases(invoke),
  ]);
  return { commands, apiOperations, aliases };
}

function modelLabel(settings: AgentModelSettings | null): string | null {
  return settings === null ? null : `${settings.providerId}/${settings.model}`;
}

/** One domain conversation. */
export interface AgentConversation {
  readonly domain: AgentDomainId;
  readonly registry: AgentRegistry;
  readonly state: {
    readonly items: readonly UiChatItem[];
    readonly running: boolean;
    readonly loadedPacks: readonly string[];
    readonly loadedSkills: readonly string[];
    readonly modelLabel: string | null;
  };
  subscribe(listener: () => void): () => void;
  getSnapshot(): AgentConversationSnapshot;
  configure(settings: AgentModelSettings | null): void;
  send(text: string, images?: readonly AgentImage[]): Promise<void>;
  stop(): void;
  reset(): void;
}

let itemCounter = 0;
function nextId(prefix: string): string {
  itemCounter += 1;
  return `${prefix}-${itemCounter}`;
}

function freezeItems(items: readonly UiChatItem[]): readonly UiChatItem[] {
  return Object.freeze(items.map(item => Object.freeze({
    ...item,
    images: Object.freeze([...item.images]),
    toolCalls: Object.freeze(item.toolCalls.map(call => Object.freeze({
      ...call,
      images: Object.freeze([...call.images]),
    }))),
  })));
}

function replaceItem(
  items: readonly UiChatItem[],
  index: number,
  update: (item: UiChatItem) => UiChatItem,
): readonly UiChatItem[] {
  if (index < 0 || index >= items.length) return items;
  const next = [...items];
  next[index] = update(items[index]);
  return next;
}

/** Create one conversation for `domain`. */
export function createAgentConversation(options: {
  readonly domain: AgentDomainId;
  readonly invoke: AgentInvoke;
  readonly capabilities?: AgentHostCapabilitiesInput;
  readonly settings?: AgentModelSettings | null;
  readonly sql?: AgentSqlRunner;
}): AgentConversation {
  const { domain, invoke, sql } = options;
  const capabilities = options.capabilities ?? { commands: null, apiOperations: null };
  const registry = createAgentRegistry(domain, capabilities);
  const context: Context = { messages: [] };
  let settings: AgentModelSettings | null = options.settings ?? null;
  let items: readonly UiChatItem[] = Object.freeze([]);
  let running = false;
  let abortController: AbortController | null = null;
  const listeners = new Set<() => void>();
  let snapshot: AgentConversationSnapshot = buildSnapshot();

  function buildSnapshot(): AgentConversationSnapshot {
    return Object.freeze({
      domain,
      items,
      running,
      loadedPacks: Object.freeze([...registry.state.loadedPacks]),
      loadedSkills: Object.freeze([...registry.state.loadedSkills]),
      modelLabel: modelLabel(settings),
    });
  }

  function emit(): void {
    snapshot = buildSnapshot();
    for (const listener of [...listeners]) listener();
  }

  function pushItem(item: UiChatItem): number {
    items = freezeItems([...items, item]);
    return items.length - 1;
  }

  function updateItem(index: number, update: (item: UiChatItem) => UiChatItem): void {
    items = freezeItems(replaceItem(items, index, update));
  }

  function piTools(): Tool[] {
    return registry.activeTools().map(tool => ({
      name: tool.name,
      description: tool.description,
      parameters: tool.parameters as Record<string, unknown>,
    }));
  }

  async function send(text: string, images: readonly AgentImage[] = []): Promise<void> {
    if (running) return;
    if (settings === null) {
      const index = pushItem({
        id: nextId('assistant'), role: 'assistant', text: '', thinking: '',
        images: [], toolCalls: [], error: 'agent.error.no_model',
      });
      updateItem(index, item => item);
      emit();
      return;
    }
    const trimmed = text.trim();
    if (trimmed === '' && images.length === 0) return;
    const currentSettings = settings;
    running = true;
    abortController = new AbortController();
    const signal = abortController.signal;
    const userImages = images.map(image => ({ ...image }));
    items = freezeItems([...items, {
      id: nextId('user'),
      role: 'user',
      text: trimmed,
      thinking: '',
      images: userImages,
      toolCalls: [],
      error: null,
    }]);
    const userContent = userImages.length === 0
      ? trimmed
      : [
        { type: 'text' as const, text: trimmed === '' ? 'Attached image(s).' : trimmed },
        ...userImages.map(imageBlock),
      ];
    context.messages.push({
      role: 'user',
      content: userContent,
      timestamp: Date.now(),
    });
    emit();

    let assistantIndex = -1;
    const ensureAssistant = (): number => {
      if (assistantIndex >= 0 && assistantIndex < items.length) return assistantIndex;
      assistantIndex = pushItem({
        id: nextId('assistant'),
        role: 'assistant',
        text: '',
        thinking: '',
        images: [],
        toolCalls: [],
        error: null,
      });
      return assistantIndex;
    };

    const toolContext: AgentToolContext = {
      domain,
      invoke,
      sql,
      state: registry.state,
      signal,
    };

    try {
      const events = runPiAgentTurn({
        settings: currentSettings,
        context,
        signal,
        maxSteps: 24,
        beforeStep: () => {
          context.systemPrompt = registry.buildSystemPrompt();
          context.tools = piTools();
        },
        executeTool: async (call, args) =>
          registry.dispatch(call.name, args, toolContext),
      });
      for await (const event of events) {
        if (event.type === 'step_start') {
          assistantIndex = pushItem({
            id: nextId('assistant'),
            role: 'assistant',
            text: '',
            thinking: '',
            images: [],
            toolCalls: [],
            error: null,
          });
          emit();
          continue;
        }
        if (event.type === 'text_delta') {
          const index = ensureAssistant();
          updateItem(index, item => ({ ...item, text: item.text + event.delta }));
          emit();
          continue;
        }
        if (event.type === 'thinking_delta') {
          const index = ensureAssistant();
          updateItem(index, item => ({ ...item, thinking: item.thinking + event.delta }));
          emit();
          continue;
        }
        if (event.type === 'tool_start') {
          const index = ensureAssistant();
          updateItem(index, item => ({
            ...item,
            toolCalls: [...item.toolCalls, {
              id: event.call.id,
              name: event.call.name,
              args: event.args,
              status: 'running',
              text: null,
              images: [],
            }],
          }));
          emit();
          continue;
        }
        if (event.type === 'tool_result') {
          const index = ensureAssistant();
          updateItem(index, item => ({
            ...item,
            toolCalls: item.toolCalls.map(call => call.id === event.call.id
              ? {
                ...call,
                status: event.isError ? 'error' : 'ok',
                text: event.result.text,
                images: event.result.images ?? [],
              }
              : call),
          }));
          emit();
          continue;
        }
        if (event.type === 'error') {
          const index = ensureAssistant();
          updateItem(index, item => ({
            ...item,
            error: event.aborted ? 'agent.aborted' : event.message,
          }));
          emit();
          continue;
        }
        if (event.type === 'done') {
          emit();
        }
      }
    } catch (error) {
      const index = ensureAssistant();
      updateItem(index, item => ({
        ...item,
        error: error instanceof Error ? error.message : String(error),
      }));
    } finally {
      running = false;
      abortController = null;
      emit();
    }
  }

  return {
    domain,
    registry,
    get state() {
      return snapshot;
    },
    subscribe(listener: () => void): () => void {
      listeners.add(listener);
      return () => { listeners.delete(listener); };
    },
    getSnapshot(): AgentConversationSnapshot {
      return snapshot;
    },
    configure(next: AgentModelSettings | null): void {
      settings = next;
      emit();
    },
    send,
    stop(): void {
      abortController?.abort();
    },
    reset(): void {
      abortController?.abort();
      abortController = null;
      running = false;
      context.messages = [] as Message[];
      registry.state.loadedPacks.clear();
      registry.state.loadedPacks.add('script');
      registry.state.loadedSkills.clear();
      items = Object.freeze([]);
      emit();
    },
  };
}
