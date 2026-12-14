// The ConfigurationManager panel (SolidWorks' configuration list).
//
// The rows are the host's real `cad_param_list` answer: every named parameter
// configuration with its parent, its own override/suppression counts and whether
// it is the one currently applied. Clicking a row dispatches the same
// `-PARAMETERS CONFIG [<name>]` line the command line uses, so activation is the
// one parametric write path (no second solver).
//
// The panel also writes the configuration table itself: `CONFIGNEW` (with an
// optional parent chosen from the current rows), `CONFIGRENAME` and
// `CONFIGDELETE`. Every write is one `-PARAMETERS …` line through the same
// `cad_command` funnel and the rows are re-read from the host afterwards — never
// patched locally. The host owns the refusals (an active configuration and one
// with children cannot be deleted), and its reason is shown verbatim.
//
// Honest boundaries: the active configuration is runtime state (it is not
// persisted), and configuration-table edits are document data that the host
// marks non-undoable; both sentences are said in the panel instead of shipping a
// fake promise.
import React, { useEffect, useState } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import {
  PARAM_LIST_COMMAND,
  configActivationCommand,
  createConfigCommand,
  deleteConfigCommand,
  parseParamListAnswer,
  renameConfigCommand,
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
  const [draftName, setDraftName] = useState('');
  const [draftParent, setDraftParent] = useState('');
  const [renaming, setRenaming] = useState<string | null>(null);
  const [renameValue, setRenameValue] = useState('');
  // Deleting a configuration is saved document data and is not undoable, so the
  // row asks for a second, explicit press before the write is sent.
  const [deleting, setDeleting] = useState<string | null>(null);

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

  /**
   * Send one built line and re-read the host's table on admission.
   *
   * `null` means the panel could not build a line the typed grammar can carry
   * (empty name, embedded quote), which is reported before any IPC. A rejection
   * carries the host's verbatim reason (for example `param.config_active: …`).
   */
  const send = async (command: string | null): Promise<boolean> => {
    if (command === null) {
      setError(t('configurations.invalid_name'));
      return false;
    }
    setError('');
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(t('configurations.refused'));
      }
      await load();
      return true;
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
      return false;
    }
  };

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

  const create = async () => {
    const parent = draftParent === '' ? null : draftParent;
    if (await send(createConfigCommand(draftName, parent))) {
      setDraftName('');
      setDraftParent('');
    }
  };

  const beginRename = (name: string) => {
    setError('');
    setDeleting(null);
    setRenaming(name);
    setRenameValue(name);
  };

  const cancelRename = () => {
    setRenaming(null);
    setRenameValue('');
  };

  const commitRename = async (name: string) => {
    if (await send(renameConfigCommand(name, renameValue))) cancelRename();
  };

  const remove = async (name: string) => {
    if (await send(deleteConfigCommand(name))) {
      setDeleting(null);
      if (renaming === name) cancelRename();
    }
  };

  const row = (name: string | null, label: string, config: ParamConfigRow | null) => {
    const isActive = config === null ? active === null : active === config.name;
    if (config !== null && renaming === config.name) {
      return (
        <li key={config.name} className="configuration-manager__row is-editing">
          <input
            className="configuration-manager__rename"
            type="text"
            autoFocus
            aria-label={t('configurations.rename')}
            value={renameValue}
            onChange={event => setRenameValue(event.currentTarget.value)}
            onKeyDown={event => {
              if (event.key === 'Enter') {
                event.preventDefault();
                void commitRename(config.name);
              } else if (event.key === 'Escape') {
                event.preventDefault();
                cancelRename();
              }
            }}
          />
          <button
            type="button"
            className="assembly-mates__apply-button"
            onClick={() => void commitRename(config.name)}
          >
            {t('configurations.save')}
          </button>
          <button type="button" className="assembly-mates__apply-button" onClick={cancelRename}>
            {t('configurations.cancel')}
          </button>
        </li>
      );
    }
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
        {config !== null ? (
          deleting === config.name ? (
            <>
              <button
                type="button"
                className="configuration-manager__action"
                title={t('configurations.delete')}
                aria-label={t('configurations.delete')}
                onClick={() => void remove(config.name)}
              >
                <Icon name="check" size={12} />
              </button>
              <button
                type="button"
                className="configuration-manager__action"
                title={t('configurations.cancel')}
                aria-label={t('configurations.cancel')}
                onClick={() => setDeleting(null)}
              >
                <Icon name="close" size={12} />
              </button>
            </>
          ) : (
            <>
              <button
                type="button"
                className="configuration-manager__action"
                title={t('configurations.rename')}
                aria-label={t('configurations.rename')}
                onClick={() => beginRename(config.name)}
              >
                <Icon name="pencil" size={12} />
              </button>
              <button
                type="button"
                className="configuration-manager__action"
                title={t('configurations.delete')}
                aria-label={t('configurations.delete')}
                onClick={() => { setDeleting(config.name); setRenaming(null); }}
              >
                <Icon name="trash" size={12} />
              </button>
            </>
          )
        ) : null}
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
      <div className="assembly-mates__apply configuration-manager__create">
        <label className="assembly-mates__field configuration-manager__field">
          <input
            type="text"
            placeholder={t('configurations.new_placeholder')}
            aria-label={t('configurations.new_placeholder')}
            value={draftName}
            onChange={event => setDraftName(event.currentTarget.value)}
            onKeyDown={event => {
              if (event.key === 'Enter') {
                event.preventDefault();
                void create();
              }
            }}
          />
        </label>
        <label className="assembly-mates__field configuration-manager__field">
          <select
            aria-label={t('configurations.parent_placeholder')}
            value={draftParent}
            onChange={event => setDraftParent(event.currentTarget.value)}
          >
            <option value="">{t('configurations.parent_none')}</option>
            {configs.map(config => (
              <option key={`parent:${config.name}`} value={config.name}>{config.name}</option>
            ))}
          </select>
        </label>
        <button type="button" className="assembly-mates__apply-button" onClick={() => void create()}>
          {t('configurations.add')}
        </button>
      </div>
      <ul className="sw-tree">
        {row(null, t('configurations.base'), null)}
        {configs.map(config => row(config.name, config.name, config))}
      </ul>
      {configs.length === 0 ? (
        <p className="concept-panel__hint">{t('configurations.empty')}</p>
      ) : null}
      <p className="concept-panel__hint">{t('configurations.runtime_only')}</p>
      <p className="concept-panel__hint">{t('configurations.not_undoable')}</p>
    </div>
  );
}
