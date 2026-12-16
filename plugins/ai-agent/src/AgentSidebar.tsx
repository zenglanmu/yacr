// The AI agent sidebar: header, domain-aware chat body, and settings switch.
//
// One React tree, one conversation per supported application domain. The host
// renders this component as a plugin contribution: it passes one `host` prop
// (translator, routed invoke, current domain, shared icon component) and owns
// the open/closed panel state. Model configuration lives in the plugin config
// file, read/written through `host.config`.
//
// The sidebar is opened from the title bar / navigation rail and stays out of
// the read-only Web viewer (the host does not load this plugin there).

import React, { useEffect, useRef, useState } from 'react';
import { AgentHostProvider, useAgentHost, type AgentPluginHost } from './host.tsx';
import { AgentChat } from './AgentChat.tsx';
import { AgentSettings } from './AgentSettings.tsx';
import {
  parseAgentPluginConfig,
  serializeAgentPluginConfig,
} from './config.ts';
import {
  createAgentConversation,
  discoverAgentCapabilities,
  type AgentConversation,
  type AgentHostCapabilitiesInput,
} from './session.ts';
import { AGENT_DOMAINS, agentDomainDefinition, isAgentDomain } from './registry.ts';
import type { AgentDomainId, AgentModelSettings } from './types.ts';

const KNOWN_DOMAINS = new Set<string>(AGENT_DOMAINS.map(entry => entry.id));

export function AgentSidebar({ host }: { readonly host: AgentPluginHost }) {
  return (
    <AgentHostProvider value={host}>
      <AgentSidebarBody />
    </AgentHostProvider>
  );
}

function AgentSidebarBody() {
  const { t, invoke, sql, domain, domainLabel: hostDomainLabel, Icon, closeSidebar, config } = useAgentHost();
  const [settings, setSettings] = useState<AgentModelSettings | null>(null);
  const [loadingConfig, setLoadingConfig] = useState(true);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const [capabilities, setCapabilities] = useState<AgentHostCapabilitiesInput | null>(null);
  const [conversation, setConversation] = useState<AgentConversation | null>(null);
  const conversations = useRef<Map<AgentDomainId, AgentConversation>>(new Map());

  // Load this plugin's own config file. Missing/invalid config opens the
  // settings form for explicit entry; nothing is auto-discovered or bundled.
  useEffect(() => {
    let cancelled = false;
    void (async () => {
      try {
        const answer = await config.read();
        const saved = parseAgentPluginConfig(answer.content);
        if (cancelled) return;
        setSettings(saved);
        if (saved === null) setSettingsOpen(true);
      } catch {
        if (!cancelled) setSettingsOpen(true);
      } finally {
        if (!cancelled) setLoadingConfig(false);
      }
    })();
    return () => { cancelled = true; };
    // The config commands are bound to this plugin id for the panel lifetime.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // Host vocabulary is read once to assemble domain registries (the generated
  // command pack uses it; static packs stay available if the read fails).
  useEffect(() => {
    let cancelled = false;
    void discoverAgentCapabilities(invoke).then(result => {
      if (!cancelled) setCapabilities(result);
    });
    return () => { cancelled = true; };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // Keep one conversation per domain; changing settings reconfigures all
  // existing conversations without discarding their message history.
  useEffect(() => {
    if (capabilities === null || !isAgentDomain(domain)) {
      setConversation(null);
      return;
    }
    let current = conversations.current.get(domain);
    if (current === undefined) {
      current = createAgentConversation({
        domain,
        invoke,
        sql,
        capabilities,
        settings,
      });
      conversations.current.set(domain, current);
    } else {
      current.configure(settings);
    }
    setConversation(current);
  }, [domain, capabilities, settings, invoke, sql]);

  const supported = KNOWN_DOMAINS.has(domain);
  const domainLabel = supported
    ? t(agentDomainDefinition(domain as AgentDomainId).labelKey)
    : hostDomainLabel;
  const modelLabel = settings === null ? t('agent.model.none') : `${settings.providerId}/${settings.model}`;

  const saveSettings = async (next: AgentModelSettings): Promise<void> => {
    const content = serializeAgentPluginConfig(next);
    try {
      await config.write(content);
      setSettings(next);
      setNotice(null);
    } catch {
      setSettings(next);
      setNotice(t('agent.settings.storage_unavailable'));
    }
    setSettingsOpen(false);
  };

  return (
    <aside className="agent-sidebar" aria-label={t('agent.title')}>
      <header className="agent-sidebar__head">
        <div className="agent-sidebar__brand">
          <Icon name="sparkles" size={16} />
          <span className="agent-sidebar__title">{t('agent.title')}</span>
        </div>
        <span className="agent-sidebar__badge" title={t('agent.status.domain')}>{domainLabel}</span>
        <span className="agent-sidebar__model" title={modelLabel}>{modelLabel}</span>
        <div className="agent-sidebar__actions">
          <button
            type="button"
            className={['agent-icon-button', settingsOpen ? 'is-on' : ''].filter(Boolean).join(' ')}
            aria-label={t('agent.settings')}
            title={t('agent.settings')}
            aria-pressed={settingsOpen}
            onClick={() => setSettingsOpen(open => !open)}
          >
            <Icon name="settings" size={15} />
          </button>
          <button
            type="button"
            className="agent-icon-button"
            aria-label={t('agent.new_chat')}
            title={t('agent.new_chat')}
            disabled={conversation === null || settingsOpen}
            onClick={() => conversation?.reset()}
          >
            <Icon name="plus" size={15} />
          </button>
          <button
            type="button"
            className="agent-icon-button"
            aria-label={t('agent.close')}
            title={t('agent.close')}
            onClick={closeSidebar}
          >
            <Icon name="close" size={15} />
          </button>
        </div>
      </header>

      {notice !== null ? <p className="agent-sidebar__notice" role="status">{notice}</p> : null}

      <div className="agent-sidebar__body">
        {settingsOpen ? (
          <AgentSettings
            invoke={invoke}
            settings={settings}
            onSave={next => { void saveSettings(next); }}
            onCancel={() => setSettingsOpen(false)}
          />
        ) : !supported ? (
          <div className="agent-sidebar__unsupported" role="note">
            <div className="agent-sidebar__unsupported-title">{domainLabel}</div>
            <p>{t('agent.chat.unsupported_domain', { domain: domainLabel })}</p>
          </div>
        ) : loadingConfig && settings === null ? (
          <div className="agent-sidebar__loading" role="status">{t('agent.status.loading')}</div>
        ) : capabilities === null || conversation === null ? (
          <div className="agent-sidebar__loading" role="status">{t('agent.chat.starting')}</div>
        ) : (
          <AgentChat
            conversation={conversation}
            settings={settings}
            onOpenSettings={() => setSettingsOpen(true)}
          />
        )}
      </div>
    </aside>
  );
}
