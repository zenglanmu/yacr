// The AI agent sidebar: header, domain-aware chat body, and settings switch.
//
// One React tree, one conversation per supported application domain. The
// sidebar is opened from the title bar / navigation rail and stays out of the
// read-only Web viewer (Workspace does not mount it there).

import React, { useEffect, useRef, useState } from 'react';
import { useI18n, useShell } from '../context.ts';
import { invoke } from '../host/invoke.ts';
import { Icon } from '../icons.tsx';
import { DOMAIN_PROFILES } from '../domains/domains.ts';
import { useRenderedDomain } from '../domains/ui/use-domain.ts';
import {
  activeSettingsFromDsh,
  discoverDshConfig,
  loadStoredAgentSettings,
  persistAgentSettings,
} from './config.ts';
import { setAgentPanelOpen } from './panel.ts';
import { AgentChat } from './AgentChat.tsx';
import { AgentSettings } from './AgentSettings.tsx';
import {
  createAgentConversation,
  discoverAgentCapabilities,
  type AgentConversation,
  type AgentHostCapabilitiesInput,
} from './session.ts';
import { AGENT_DOMAINS, agentDomainDefinition, isAgentDomain } from './registry.ts';
import type { AgentDomainId, AgentModelSettings } from './types.ts';

const KNOWN_DOMAINS = new Set<string>(AGENT_DOMAINS.map(entry => entry.id));

export function AgentSidebar() {
  const { t } = useI18n();
  const shell = useShell();
  const domain = useRenderedDomain(shell.status);
  const [initialStored] = useState<AgentModelSettings | null>(() => loadStoredAgentSettings());
  const [settings, setSettings] = useState<AgentModelSettings | null>(initialStored);
  const [discovering, setDiscovering] = useState(initialStored === null);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const [capabilities, setCapabilities] = useState<AgentHostCapabilitiesInput | null>(null);
  const [conversation, setConversation] = useState<AgentConversation | null>(null);
  const conversations = useRef<Map<AgentDomainId, AgentConversation>>(new Map());

  // First-run discovery: use the local dsh active route when no saved route
  // exists. A failed discovery opens the settings form for manual entry.
  useEffect(() => {
    if (initialStored !== null) return;
    let cancelled = false;
    void (async () => {
      try {
        const dsh = await discoverDshConfig(invoke);
        const active = activeSettingsFromDsh(dsh);
        if (cancelled) return;
        if (active !== null) {
          setSettings(active);
          persistAgentSettings(active);
        } else {
          setSettingsOpen(true);
        }
      } catch {
        if (!cancelled) setSettingsOpen(true);
      } finally {
        if (!cancelled) setDiscovering(false);
      }
    })();
    return () => { cancelled = true; };
  }, [initialStored]);

  // Host vocabulary is read once to assemble domain registries (the generated
  // command pack uses it; static packs stay available if the read fails).
  useEffect(() => {
    let cancelled = false;
    void discoverAgentCapabilities(invoke).then(result => {
      if (!cancelled) setCapabilities(result);
    });
    return () => { cancelled = true; };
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
        capabilities,
        settings,
      });
      conversations.current.set(domain, current);
    } else {
      current.configure(settings);
    }
    setConversation(current);
  }, [domain, capabilities, settings]);

  const supported = KNOWN_DOMAINS.has(domain);
  const profile = DOMAIN_PROFILES[domain];
  const domainLabel = t(supported ? agentDomainDefinition(domain as AgentDomainId).labelKey : profile.labelKey);
  const modelLabel = settings === null ? t('agent.model.none') : `${settings.providerId}/${settings.model}`;

  const saveSettings = (next: AgentModelSettings): void => {
    setSettings(next);
    const saved = persistAgentSettings(next);
    setNotice(saved ? null : t('agent.settings.storage_unavailable'));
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
            onClick={() => setAgentPanelOpen(false)}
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
            onSave={saveSettings}
            onCancel={() => setSettingsOpen(false)}
          />
        ) : !supported ? (
          <div className="agent-sidebar__unsupported" role="note">
            <div className="agent-sidebar__unsupported-title">{domainLabel}</div>
            <p>{t('agent.chat.unsupported_domain', { domain: domainLabel })}</p>
          </div>
        ) : discovering && settings === null ? (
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
