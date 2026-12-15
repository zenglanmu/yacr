// Model settings: storage, validation, and the mapping from dsh's active route.
//
// There is deliberately no compiled-in provider, base URL, model id or API key.
// A fresh install discovers the local dsh configuration through the native shell
// command and saves the chosen route here; a carrier without that command (or a
// machine without dsh) leaves the form empty for explicit manual entry.
//
// Storage is localStorage only, guarded like the theme/locale caches: a locked
// WebView storage is a no-op, never a crash. The API key never reaches a log or
// a UI label; it is a password input and the redacted route list.

import type { Invoke } from '../host/invoke.ts';
import type {
  AgentApi,
  AgentModelSettings,
  AgentRouteOption,
  DshConfig,
  DshModel,
  DshProvider,
} from './types.ts';

/** localStorage key for the chosen route. */
export const AGENT_SETTINGS_KEY = 'yacr.agent.settings';

/** The shell-only command that reads local dsh's active model configuration. */
export const AGENT_DSH_CONFIG_COMMAND = 'cad_ai_agent_dsh_config';

/** Fallback limits used only when a discovered entry omits them. */
export const DEFAULT_CONTEXT_WINDOW = 128000;
export const DEFAULT_MAX_TOKENS = 16384;

/** The only wire protocol this build drives through pi-ai. */
export const SUPPORTED_AGENT_API: AgentApi = 'openai-completions';

/** Any storage-like object (localStorage or a test double). */
export interface AgentKeyValueStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === 'object' && !Array.isArray(value);
}

function nonEmptyString(value: unknown): string | null {
  if (typeof value !== 'string') return null;
  const trimmed = value.trim();
  return trimmed === '' ? null : trimmed;
}

function positiveInteger(value: unknown, fallback: number): number {
  return typeof value === 'number' && Number.isFinite(value) && value > 0
    ? Math.floor(value)
    : fallback;
}

function modalities(value: unknown): readonly ('text' | 'image')[] {
  if (!Array.isArray(value)) return ['text'];
  const list: ('text' | 'image')[] = ['text'];
  if (value.includes('image')) list.push('image');
  return list;
}

/** Whether `value` is an absolute http(s) URL. */
export function isHttpUrl(value: unknown): boolean {
  if (typeof value !== 'string' || value.trim() === '') return false;
  try {
    const url = new URL(value.trim());
    return url.protocol === 'http:' || url.protocol === 'https:';
  } catch {
    return false;
  }
}

/** Read a non-negative numeric field from a form string. */
export function parsePositiveIntegerText(value: unknown): number | null {
  const text = String(value ?? '').trim();
  if (!/^\d+$/.test(text)) return null;
  const number = Number(text);
  return Number.isSafeInteger(number) && number > 0 ? number : null;
}

/** Validation codes; the UI maps them to catalog sentences. */
export type AgentSettingsError =
  | 'agent.settings.error.provider'
  | 'agent.settings.error.base_url'
  | 'agent.settings.error.model'
  | 'agent.settings.error.api'
  | 'agent.settings.error.context'
  | 'agent.settings.error.max_tokens';

export interface AgentSettingsValidation {
  readonly ok: boolean;
  readonly errors: readonly AgentSettingsError[];
  readonly settings: AgentModelSettings | null;
}

/** Normalize and validate an untrusted settings-ish object. */
export function validateAgentSettings(value: unknown): AgentSettingsValidation {
  const errors: AgentSettingsError[] = [];
  const record = isRecord(value) ? value : {};
  const providerId = nonEmptyString(record['providerId']);
  if (providerId === null) errors.push('agent.settings.error.provider');
  const baseUrl = nonEmptyString(record['baseUrl']);
  if (baseUrl === null || !isHttpUrl(baseUrl)) errors.push('agent.settings.error.base_url');
  const model = nonEmptyString(record['model']);
  if (model === null) errors.push('agent.settings.error.model');
  const api = nonEmptyString(record['api']) ?? SUPPORTED_AGENT_API;
  if (api !== SUPPORTED_AGENT_API) errors.push('agent.settings.error.api');
  const contextWindow = positiveInteger(record['contextWindow'], 0);
  if (contextWindow <= 0) errors.push('agent.settings.error.context');
  const maxTokens = positiveInteger(record['maxTokens'], 0);
  if (maxTokens <= 0) errors.push('agent.settings.error.max_tokens');
  if (errors.length > 0 || providerId === null || baseUrl === null || model === null) {
    return { ok: false, errors, settings: null };
  }
  const headers = isRecord(record['headers'])
    ? Object.fromEntries(
      Object.entries(record['headers'])
        .filter((entry): entry is [string, string] => typeof entry[1] === 'string' && entry[1] !== ''),
    )
    : undefined;
  return {
    ok: true,
    errors: [],
    settings: {
      providerId,
      displayName: nonEmptyString(record['displayName']) ?? providerId,
      api: SUPPORTED_AGENT_API,
      baseUrl,
      model,
      apiKey: typeof record['apiKey'] === 'string' ? record['apiKey'] : '',
      contextWindow,
      maxTokens,
      input: modalities(record['input']),
      ...(headers && Object.keys(headers).length > 0 ? { headers } : {}),
    },
  };
}

/** The WebView's localStorage, or `null` when blocked/absent. */
function defaultStorage(): AgentKeyValueStorage | null {
  if (typeof window === 'undefined') return null;
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

/** Load the saved route; absent/unreadable/invalid is `null`, never a guess. */
export function loadStoredAgentSettings(
  storage: AgentKeyValueStorage | null = defaultStorage(),
): AgentModelSettings | null {
  if (storage === null) return null;
  try {
    const raw = storage.getItem(AGENT_SETTINGS_KEY);
    if (raw === null) return null;
    const parsed: unknown = JSON.parse(raw);
    const checked = validateAgentSettings(parsed);
    return checked.ok ? checked.settings : null;
  } catch {
    return null;
  }
}

/** Persist one route to the WebView's localStorage. */
export function persistAgentSettings(settings: AgentModelSettings): boolean {
  return saveStoredAgentSettings(defaultStorage(), settings);
}

/** Persist one route. A failed write is reported, never silently claimed. */
export function saveStoredAgentSettings(
  storage: AgentKeyValueStorage | null,
  settings: AgentModelSettings,
): boolean {
  if (storage === null) return false;
  try {
    storage.setItem(AGENT_SETTINGS_KEY, JSON.stringify(settings));
    return true;
  } catch {
    return false;
  }
}

function parseModel(value: unknown): DshModel | null {
  if (!isRecord(value)) return null;
  const id = nonEmptyString(value['id']);
  if (id === null) return null;
  const contextWindow = positiveInteger(value['contextWindow'], 0);
  const maxTokens = positiveInteger(value['maxTokens'], 0);
  return {
    id,
    ...(nonEmptyString(value['name']) === null ? {} : { name: nonEmptyString(value['name'])! }),
    ...(contextWindow > 0 ? { contextWindow } : {}),
    ...(maxTokens > 0 ? { maxTokens } : {}),
    ...(Array.isArray(value['input']) ? { input: modalities(value['input']) } : {}),
  };
}

function parseProvider(value: unknown): DshProvider | null {
  if (!isRecord(value)) return null;
  const id = nonEmptyString(value['id']);
  if (id === null) return null;
  const models = Array.isArray(value['models'])
    ? value['models'].map(parseModel).filter((model): model is DshModel => model !== null)
    : [];
  const headers = isRecord(value['headers'])
    ? Object.fromEntries(
      Object.entries(value['headers']).filter(
        (entry): entry is [string, string] => typeof entry[1] === 'string' && entry[1] !== '',
      ),
    )
    : undefined;
  return {
    id,
    ...(nonEmptyString(value['displayName']) === null ? {} : { displayName: nonEmptyString(value['displayName'])! }),
    ...(nonEmptyString(value['api']) === null ? {} : { api: nonEmptyString(value['api'])! }),
    ...(nonEmptyString(value['baseURL']) === null ? {} : { baseURL: nonEmptyString(value['baseURL'])! }),
    ...(nonEmptyString(value['apiKeyEnv']) === null ? {} : { apiKeyEnv: nonEmptyString(value['apiKeyEnv'])! }),
    ...(typeof value['apiKey'] === 'string' && value['apiKey'] !== '' ? { apiKey: value['apiKey'] } : {}),
    ...(headers && Object.keys(headers).length > 0 ? { headers } : {}),
    models,
  };
}

/** Validate the native discovery answer; a malformed answer is a hard error. */
export function parseDshConfig(value: unknown): DshConfig {
  if (!isRecord(value)) throw new Error('agent.dsh.invalid: expected an object');
  const source = nonEmptyString(value['source']) ?? 'dsh';
  const providers = Array.isArray(value['providers'])
    ? value['providers'].map(parseProvider).filter((provider): provider is DshProvider => provider !== null)
    : [];
  const rawDefault = isRecord(value['defaultModel']) ? value['defaultModel'] : null;
  const provider = rawDefault === null ? null : nonEmptyString(rawDefault['provider']);
  const model = rawDefault === null ? null : nonEmptyString(rawDefault['model']);
  return {
    source,
    defaultModel: provider !== null && model !== null ? { provider, model } : null,
    providers,
  };
}

/** One route's settings from a discovered provider/model pair. */
export function settingsFromDshRoute(
  provider: DshProvider,
  model: DshModel,
): AgentModelSettings {
  return {
    providerId: provider.id,
    displayName: provider.displayName ?? provider.id,
    api: SUPPORTED_AGENT_API,
    baseUrl: provider.baseURL ?? '',
    model: model.id,
    apiKey: provider.apiKey ?? '',
    contextWindow: model.contextWindow ?? DEFAULT_CONTEXT_WINDOW,
    maxTokens: model.maxTokens ?? DEFAULT_MAX_TOKENS,
    input: model.input ?? ['text'],
    ...(provider.headers ? { headers: provider.headers } : {}),
  };
}

/** Every route found in dsh, default first, with its provider's API key. */
export function routesFromDsh(dsh: DshConfig): readonly AgentRouteOption[] {
  const ordered = [...dsh.providers];
  if (dsh.defaultModel !== null) {
    const index = ordered.findIndex(provider => provider.id === dsh.defaultModel!.provider);
    if (index > 0) ordered.unshift(...ordered.splice(index, 1));
  }
  const routes: AgentRouteOption[] = [];
  for (const provider of ordered) {
    const models = [...provider.models];
    if (dsh.defaultModel !== null && dsh.defaultModel.provider === provider.id) {
      const index = models.findIndex(model => model.id === dsh.defaultModel!.model);
      if (index > 0) models.unshift(...models.splice(index, 1));
    }
    for (const model of models) {
      routes.push({
        providerId: provider.id,
        providerName: provider.displayName ?? provider.id,
        modelId: model.id,
        modelName: model.name ?? model.id,
        settings: settingsFromDshRoute(provider, model),
      });
    }
  }
  return routes;
}

/** The route dsh says is active, or the first discoverable route, or `null`. */
export function activeSettingsFromDsh(dsh: DshConfig): AgentModelSettings | null {
  const routes = routesFromDsh(dsh);
  return routes[0]?.settings ?? null;
}

/** Ask the native shell for local dsh's active route. */
export async function discoverDshConfig(invoke: Invoke): Promise<DshConfig> {
  const raw = await invoke(AGENT_DSH_CONFIG_COMMAND);
  return parseDshConfig(raw);
}

/** Redact an API key for any diagnostic text. */
export function redactApiKey(settings: AgentModelSettings): AgentModelSettings {
  return settings.apiKey === '' ? settings : { ...settings, apiKey: '***' };
}
