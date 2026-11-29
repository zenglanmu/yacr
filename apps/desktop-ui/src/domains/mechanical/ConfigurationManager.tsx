// The ConfigurationManager panel (SolidWorks' configuration list).
//
// The rows are the host's real `cad_param_list` answer: every named parameter
// configuration with its parent, its own override/suppression counts and whether
// it is the one currently applied. Clicking a row dispatches the same
// `-PARAMETERS CONFIG [<name>]` line the command line uses, so activation is the
// one parametric write path (no second solver).
//
// Honest boundaries: this build has no create/rename/delete form and the active
// configuration is runtime state (it is not persisted), so both sentences are
// said in the panel instead of shipping buttons that would do nothing.
import React, { useEffect, useState } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import {
  PARAM_LIST_COMMAND,
  configActivationCommand,
  parseParamListAnswer,
} from '../../params/params.ts';
import type { ParamConfigRow } from '../../params/params.ts';

export function ConfigurationManagerBody() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const commandCount = shell.status?.commandLog?.length ?? 0;
  const [active, setActive] = useState<string | null>(null);
  const [configs, setConfigs] = useState<readonly ParamConfigRow[]>([]);
  const [error, setError] = useState('');

  const load = async () => {
    try {
      const parsed = parseParamListAnswer(await invoke(PARAM_LIST_COMMAND));
      setActive(parsed.active);
      setConfigs(parsed.configurations);
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  };

  useEffect(() => {
    if (documentLabel === null) {
      setActive(null);
      setConfigs([]);
      return undefined;
    }
    let live = true;
    invoke(PARAM_LIST_COMMAND)
      .then(answer => {
        if (!live) return;
        const parsed = parseParamListAnswer(answer);
        setActive(parsed.active);
        setConfigs(parsed.configurations);
      })
      .catch((reason: unknown) => {
        if (live) setError(reason instanceof Error ? reason.message : String(reason));
      });
    return () => { live = false; };
  }, [documentLabel, commandCount]);

  const activate = async (name: string | null) => {
    setError('');
    try {
      const answer = await invoke('cad_command', { command: configActivationCommand(name) });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(t('configurations.refused'));
      }
      await load();
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  };

  const row = (name: string | null, label: string, config: ParamConfigRow | null) => {
    const isActive = config === null ? active === null : active === config.name;
    return (
      <li key={config?.name ?? 'config:base'} className={`configuration-manager__row${isActive ? ' is-active' : ''}`}>
        <button
          type="button"
          className="configuration-manager__select"
          aria-pressed={isActive}
          onClick={() => void activate(name)}
        >
          <Icon name={isActive ? 'check' : 'open'} size={13} />
          <span className="configuration-manager__name">{label}</span>
          {config?.parent ? (
            <span className="configuration-manager__parent">
              {t('configurations.parent', { name: config.parent })}
            </span>
          ) : null}
          {config ? (
            <span className="configuration-manager__meta">
              {t('configurations.counts', { overrides: config.overrides, suppressed: config.suppressed })}
            </span>
          ) : null}
        </button>
      </li>
    );
  };

  return (
    <div className="configuration-manager">
      <div className="sw-tree__toolbar">
        <span className="sw-tree__count">{t('configurations.count', { count: configs.length })}</span>
        <button
          type="button"
          className="sw-tree__refresh"
          title={t('configurations.refresh')}
          aria-label={t('configurations.refresh')}
          onClick={() => void load()}
        >
          <Icon name="refresh" size={12} />
        </button>
      </div>
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
      <ul className="sw-tree">
        {row(null, t('configurations.base'), null)}
        {configs.map(config => row(config.name, config.name, config))}
      </ul>
      {configs.length === 0 ? (
        <p className="concept-panel__hint">{t('configurations.empty')}</p>
      ) : null}
      <p className="concept-panel__hint">{t('configurations.runtime_only')}</p>
      <p className="concept-panel__hint">{t('configurations.pending_edit')}</p>
    </div>
  );
}
