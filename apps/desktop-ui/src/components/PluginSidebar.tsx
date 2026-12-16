// The plugin sidebar slot: renders the active sidebar contribution with one
// host prop carrying the translator, domain, routed invoke, icon component and
// generic plugin config commands. The host knows no plugin-specific fields.

import React, { useMemo } from 'react';
import { useI18n, useShell } from '../context.ts';
import { invoke } from '../host/invoke.ts';
import { Icon } from '../icons.tsx';
import type { IconName } from '../icons.tsx';
import { DOMAIN_PROFILES } from '../domains/domains.ts';
import { useRenderedDomain } from '../domains/ui/use-domain.ts';
import { runSql } from '../sql/client.ts';
import {
  closeSidebar,
  parsePluginConfigRead,
  parsePluginConfigWrite,
  useActiveSidebarId,
  useSidebarContributions,
  type PluginHostIconProps,
  type PluginSidebarHost,
} from '../plugins/ui-plugins.ts';

const HostIcon = (props: PluginHostIconProps) => (
  <Icon name={props.name as IconName} size={props.size} className={props.className} title={props.title} />
);

export function PluginSidebar() {
  const { t } = useI18n();
  const shell = useShell();
  const contributions = useSidebarContributions();
  const activeId = useActiveSidebarId();
  const domain = useRenderedDomain(shell.status);
  const active = contributions.find(entry => entry.id === activeId) ?? null;

  const host = useMemo<PluginSidebarHost | null>(() => {
    if (active === null) return null;
    const id = active.id;
    const domainLabel = t(DOMAIN_PROFILES[domain].labelKey);
    return {
      invoke,
      t,
      domain,
      domainLabel,
      Icon: HostIcon,
      sql: (query, params) => runSql(query, params),
      closeSidebar: () => { closeSidebar(id); },
      config: {
        read: async () => parsePluginConfigRead(await invoke('cad_plugin_config_read', { id })),
        write: async (content: string) => parsePluginConfigWrite(
          await invoke('cad_plugin_config_write', { id, content }),
        ),
      },
    };
  }, [active, t, domain]);

  if (shell.viewerMode || active === null || host === null) return null;
  const Component = active.component;
  return <Component host={host} />;
}
