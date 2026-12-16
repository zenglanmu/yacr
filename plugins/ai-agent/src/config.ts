// Model settings: plugin config file shape, validation and serialization.
//
// There is deliberately no compiled-in provider, base URL, model id or API key.
// The chosen route is stored in this plugin's config file
// (`<config-dir>/plugins/ai-agent/config.json`), read/written by the host's
// `cad_plugin_config_*` commands. The API key never reaches a log or a UI label;
// it is a password input.

import type { AgentApi, AgentModelSettings } from './types.ts';

/** Version of the plugin's model config file. */
export const AGENT_PLUGIN_CONFIG_VERSION = 1;

/** The only wire protocol this build drives through pi-ai. */
export const SUPPORTED_AGENT_API: AgentApi = 'openai-completions';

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

/** Serialize one route into the plugin config file JSON. */
export function serializeAgentPluginConfig(settings: AgentModelSettings): string {
  return JSON.stringify({
    version: AGENT_PLUGIN_CONFIG_VERSION,
    model: settings,
  }, null, 2);
}

/**
 * Parse the plugin config file. Absent, malformed or wrong-version content is
 * `null` (the settings form asks for explicit entry), never a guessed route.
 */
export function parseAgentPluginConfig(content: string | null): AgentModelSettings | null {
  if (content === null || content.trim() === '') return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(content);
  } catch {
    return null;
  }
  if (!isRecord(parsed) || parsed['version'] !== AGENT_PLUGIN_CONFIG_VERSION) return null;
  const checked = validateAgentSettings(parsed['model']);
  return checked.ok ? checked.settings : null;
}
