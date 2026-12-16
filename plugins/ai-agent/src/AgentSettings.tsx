// Model route settings form for the AI agent sidebar.
//
// The form is a staged editor: draft local state is only persisted on Save into
// the plugin's own config file. Every field is entered manually.

import React, { useMemo, useState } from 'react';
import { useAgentHost } from './host.tsx';
import {
  parsePositiveIntegerText,
  validateAgentSettings,
} from './config.ts';
import type { AgentSettingsError } from './config.ts';
import type { AgentModelSettings } from './types.ts';

export interface AgentSettingsProps {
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

export function AgentSettings({ settings, onSave, onCancel }: AgentSettingsProps) {
  const { t } = useAgentHost();
  const [draft, setDraft] = useState<Draft>(() => draftFrom(settings));
  const [message, setMessage] = useState<string | null>(null);
  const [errorKeys, setErrorKeys] = useState<readonly AgentSettingsError[]>([]);

  const invalid = useMemo(() => new Set(errorKeys), [errorKeys]);

  const set = <K extends keyof Draft>(key: K, value: Draft[K]): void => {
    setDraft(current => ({ ...current, [key]: value }));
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

      {message !== null ? (
        <p className="agent-settings__message" role="status">{message}</p>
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
