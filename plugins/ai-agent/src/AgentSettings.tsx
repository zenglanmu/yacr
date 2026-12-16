// Model route settings form for the AI agent sidebar.
//
// The form is a staged editor: draft local state is only persisted on Save.
// "Load from local dsh" calls the native discovery command and offers every
// discovered route; choosing one fills the fields, which remain editable.

import React, { useMemo, useState } from 'react';
import { useAgentHost } from './host.tsx';
import {
  activeSettingsFromDsh,
  discoverDshConfig,
  parsePositiveIntegerText,
  routesFromDsh,
  validateAgentSettings,
} from './config.ts';
import type { AgentSettingsError } from './config.ts';
import type { AgentRouteOption, AgentModelSettings, DshConfig } from './types.ts';
import type { AgentInvoke } from './types.ts';

export interface AgentSettingsProps {
  readonly invoke: AgentInvoke;
  readonly settings: AgentModelSettings | null;
  readonly onSave: (settings: AgentModelSettings) => void;
  readonly onCancel: () => void;
}

interface Draft {
  readonly providerId: string;
  readonly displayName: string;
  readonly baseUrl: string;
  readonly model: string;
  readonly apiKey: string;
  readonly contextWindow: string;
  readonly maxTokens: string;
  readonly vision: boolean;
}

function draftFrom(settings: AgentModelSettings | null): Draft {
  return {
    providerId: settings?.providerId ?? '',
    displayName: settings?.displayName ?? '',
    baseUrl: settings?.baseUrl ?? '',
    model: settings?.model ?? '',
    apiKey: settings?.apiKey ?? '',
    contextWindow: String(settings?.contextWindow ?? ''),
    maxTokens: String(settings?.maxTokens ?? ''),
    vision: settings?.input.includes('image') ?? false,
  };
}

function routeValue(route: AgentRouteOption): string {
  return `${route.providerId}\u0000${route.modelId}`;
}

export function AgentSettings({ invoke, settings, onSave, onCancel }: AgentSettingsProps) {
  const { t } = useAgentHost();
  const [draft, setDraft] = useState<Draft>(() => draftFrom(settings));
  const [routes, setRoutes] = useState<readonly AgentRouteOption[]>([]);
  const [source, setSource] = useState('');
  const [routeKey, setRouteKey] = useState('');
  const [message, setMessage] = useState<string | null>(null);
  const [errorKeys, setErrorKeys] = useState<readonly AgentSettingsError[]>([]);
  const [loading, setLoading] = useState(false);
  const [loaded, setLoaded] = useState(false);

  const invalid = useMemo(() => new Set(errorKeys), [errorKeys]);

  const set = <K extends keyof Draft>(key: K, value: Draft[K]): void => {
    setDraft(current => ({ ...current, [key]: value }));
  };

  const loadFromDsh = async (): Promise<void> => {
    setLoading(true);
    setMessage(null);
    try {
      const config: DshConfig = await discoverDshConfig(invoke);
      const discovered = routesFromDsh(config);
      setRoutes(discovered);
      setSource(config.source);
      setLoaded(true);
      const active = activeSettingsFromDsh(config);
      if (active !== null) {
        setDraft(draftFrom(active));
        const route = discovered.find(entry =>
          entry.providerId === active.providerId && entry.modelId === active.model);
        setRouteKey(route ? routeValue(route) : '');
      }
      setMessage(t('agent.settings.loaded_dsh', {
        count: discovered.length,
        source: config.source,
      }));
    } catch (caught) {
      setLoaded(false);
      setRoutes([]);
      setRouteKey('');
      setMessage(t('agent.settings.dsh_error', {
        error: caught instanceof Error ? caught.message : String(caught),
      }));
    } finally {
      setLoading(false);
    }
  };

  const chooseRoute = (key: string): void => {
    setRouteKey(key);
    const route = routes.find(entry => routeValue(entry) === key);
    if (route) {
      setDraft(draftFrom(route.settings));
      setErrorKeys([]);
    }
  };

  const save = (): void => {
    const contextWindow = parsePositiveIntegerText(draft.contextWindow);
    const maxTokens = parsePositiveIntegerText(draft.maxTokens);
    const checked = validateAgentSettings({
      providerId: draft.providerId,
      displayName: draft.displayName,
      api: 'openai-completions',
      baseUrl: draft.baseUrl,
      model: draft.model,
      apiKey: draft.apiKey,
      contextWindow: contextWindow ?? 0,
      maxTokens: maxTokens ?? 0,
      input: draft.vision ? ['text', 'image'] : ['text'],
    });
    setErrorKeys(checked.errors);
    if (!checked.ok || checked.settings === null) {
      setMessage(t('agent.settings.invalid'));
      return;
    }
    onSave(checked.settings);
  };

  return (
    <div className="agent-settings" role="region" aria-label={t('agent.settings.title')}>
      <div className="agent-settings__head">
        <strong>{t('agent.settings.title')}</strong>
        <button type="button" className="agent-icon-button" aria-label={t('agent.settings.close')} onClick={onCancel}>
          ×
        </button>
      </div>
      <p className="agent-settings__intro">{t('agent.settings.intro')}</p>

      <div className="agent-settings__row">
        <button type="button" className="agent-button" onClick={() => { void loadFromDsh(); }} disabled={loading}>
          {loading ? t('agent.settings.loading_dsh') : t('agent.settings.load_dsh')}
        </button>
        {loaded ? <span className="agent-settings__source">{source}</span> : null}
      </div>
      {message !== null ? (
        <p className="agent-settings__message" role="status">{message}</p>
      ) : null}
      {routes.length > 0 ? (
        <label className="agent-settings__field">
          <span>{t('agent.settings.route')}</span>
          <select
            className="select"
            value={routeKey}
            aria-label={t('agent.settings.route')}
            onChange={event => chooseRoute(event.target.value)}
          >
            <option value="">{t('agent.settings.route.placeholder')}</option>
            {routes.map(route => (
              <option key={routeValue(route)} value={routeValue(route)}>
                {route.providerName} / {route.modelName}
              </option>
            ))}
          </select>
        </label>
      ) : loaded ? (
        <p className="agent-settings__message">{t('agent.settings.route.none')}</p>
      ) : null}

      <label className="agent-settings__field">
        <span>{t('agent.settings.provider')}</span>
        <input
          className="input"
          type="text"
          value={draft.providerId}
          aria-invalid={invalid.has('agent.settings.error.provider')}
          onChange={event => set('providerId', event.target.value)}
          autoComplete="off"
        />
      </label>
      {invalid.has('agent.settings.error.provider') ? (
        <p className="agent-settings__error" role="alert">{t('agent.settings.error.provider')}</p>
      ) : null}

      <label className="agent-settings__field">
        <span>{t('agent.settings.display_name')}</span>
        <input
          className="input"
          type="text"
          value={draft.displayName}
          onChange={event => set('displayName', event.target.value)}
          autoComplete="off"
        />
      </label>

      <label className="agent-settings__field">
        <span>{t('agent.settings.base_url')}</span>
        <input
          className="input"
          type="url"
          value={draft.baseUrl}
          aria-invalid={invalid.has('agent.settings.error.base_url')}
          onChange={event => set('baseUrl', event.target.value)}
          autoComplete="off"
          spellCheck={false}
        />
      </label>
      {invalid.has('agent.settings.error.base_url') ? (
        <p className="agent-settings__error" role="alert">{t('agent.settings.error.base_url')}</p>
      ) : null}

      <label className="agent-settings__field">
        <span>{t('agent.settings.model')}</span>
        <input
          className="input"
          type="text"
          value={draft.model}
          aria-invalid={invalid.has('agent.settings.error.model')}
          onChange={event => set('model', event.target.value)}
          autoComplete="off"
          spellCheck={false}
        />
      </label>
      {invalid.has('agent.settings.error.model') ? (
        <p className="agent-settings__error" role="alert">{t('agent.settings.error.model')}</p>
      ) : null}

      <label className="agent-settings__field">
        <span>{t('agent.settings.api_key')}</span>
        <input
          className="input"
          type="password"
          value={draft.apiKey}
          placeholder={t('agent.settings.api_key.placeholder')}
          onChange={event => set('apiKey', event.target.value)}
          autoComplete="off"
          spellCheck={false}
        />
      </label>

      <div className="agent-settings__grid">
        <label className="agent-settings__field">
          <span>{t('agent.settings.context_window')}</span>
          <input
            className="input"
            type="number"
            min={1}
            step={1}
            value={draft.contextWindow}
            aria-invalid={invalid.has('agent.settings.error.context')}
            onChange={event => set('contextWindow', event.target.value)}
          />
        </label>
        <label className="agent-settings__field">
          <span>{t('agent.settings.max_tokens')}</span>
          <input
            className="input"
            type="number"
            min={1}
            step={1}
            value={draft.maxTokens}
            aria-invalid={invalid.has('agent.settings.error.max_tokens')}
            onChange={event => set('maxTokens', event.target.value)}
          />
        </label>
      </div>
      {invalid.has('agent.settings.error.context') ? (
        <p className="agent-settings__error" role="alert">{t('agent.settings.error.context')}</p>
      ) : null}
      {invalid.has('agent.settings.error.max_tokens') ? (
        <p className="agent-settings__error" role="alert">{t('agent.settings.error.max_tokens')}</p>
      ) : null}
      {invalid.has('agent.settings.error.api') ? (
        <p className="agent-settings__error" role="alert">{t('agent.settings.error.api')}</p>
      ) : null}

      <label className="agent-settings__check">
        <input
          type="checkbox"
          checked={draft.vision}
          onChange={event => set('vision', event.target.checked)}
        />
        <span>{t('agent.settings.vision')}</span>
      </label>

      <div className="agent-settings__actions">
        <button type="button" className="agent-button agent-button--primary" onClick={save}>
          {t('agent.settings.save')}
        </button>
        <button type="button" className="agent-button" onClick={onCancel}>
          {t('agent.settings.cancel')}
        </button>
      </div>
    </div>
  );
}
