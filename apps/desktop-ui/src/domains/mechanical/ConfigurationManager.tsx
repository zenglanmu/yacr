// file-size-exempt: single React component/function exceeds the limit; splitting requires component decomposition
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
// `CONFIGDELETE`, plus `CONFIGDESC` for the configuration's free-form
// description (saved metadata, empty clears it). Every write is one
// `-PARAMETERS …` line through the same `cad_command` funnel and the rows are
// re-read from the host afterwards — never patched locally. The host owns the
// refusals (an active configuration and one with children cannot be deleted; a
// malformed description is `param.config_description`), and its reason is shown
// verbatim.
//
// Honest boundaries: the active configuration is runtime state (it is not
// persisted), and configuration-table edits are document data that the host
// marks non-undoable; both sentences are said in the panel instead of shipping a
// fake promise.
//
// Tree Order (Numeric / Literal / Manual (Drag and Drop) / History-Based) is
// display-only: the host rows are still the only data and activation, create,
// rename and delete keep addressing them by name. The chosen mode and the
// manual name list live in one chrome-local preference store, never in the
// document or over IPC. Design Table order is not offered because this build has
// no Excel design-table model; the Design Table section below the list is the
// host parameter × configuration matrix with the per-configuration override
// form, fed by this panel's one `cad_param_list` read.
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { Icon } from '../../icons.tsx';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import {
  PARAM_LIST_COMMAND,
  configActivationCommand,
  configDescriptionCommand,
  configParentCommand,
  createConfigCommand,
  deleteConfigCommand,
  parseParamListAnswer,
  renameConfigCommand,
} from '../../params/params.ts';
import type { ParamConfigRow, ParamRow } from '../../params/params.ts';
import { DesignTable } from './DesignTable.tsx';
import {
  CONFIGURATION_ORDER_LABEL_KEY,
  CONFIGURATION_ORDER_MODES,
  orderConfigurations,
  reorderManual,
} from './configuration-order.ts';
import type { ConfigurationOrderMode } from './configuration-order.ts';
import {
  configurationOrderSnapshot,
  setConfigurationManualOrder,
  setConfigurationOrderMode,
  subscribeConfigurationOrder,
} from './configuration-order-store.ts';
import './mechanical-configuration-order.css';
import './mechanical-configuration-parent.css';

export function ConfigurationManagerBody() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const commandCount = shell.status?.commandLog?.length ?? 0;
  const order = useSyncExternalStore(
    subscribeConfigurationOrder,
    configurationOrderSnapshot,
    configurationOrderSnapshot,
  );
  const [active, setActive] = useState<string | null>(null);
  const [configs, setConfigs] = useState<readonly ParamConfigRow[]>([]);
  const [rows, setRows] = useState<readonly ParamRow[]>([]);
  const [error, setError] = useState('');
  const [draftName, setDraftName] = useState('');
  const [draftParent, setDraftParent] = useState('');
  // One write at a time: the parent selector is disabled while a line is in
  // flight so a second change cannot race the read-back.
  const [busy, setBusy] = useState(false);
  const [renaming, setRenaming] = useState<string | null>(null);
  const [renameValue, setRenameValue] = useState('');
  // The description editor is one inline row like rename; the stored text is
  // host data, so the value is only loaded for editing and re-read after save.
  const [describing, setDescribing] = useState<string | null>(null);
  const [descriptionValue, setDescriptionValue] = useState('');
  // Deleting a configuration is saved document data and is not undoable, so the
  // row asks for a second, explicit press before the write is sent.
  const [deleting, setDeleting] = useState<string | null>(null);
  const [orderMenuOpen, setOrderMenuOpen] = useState(false);
  const [dragName, setDragName] = useState<string | null>(null);
  const [dropTarget, setDropTarget] = useState<string | null>(null);
  const orderMenuRef = useRef<HTMLDivElement | null>(null);
  const orderTriggerRef = useRef<HTMLButtonElement | null>(null);
  const displayed = orderConfigurations(configs, order.mode, order.manual);
  const displayedNames = displayed.map(config => config.name);
  const manualMode = order.mode === 'manual';

  const load = async () => {
    try {
      const parsed = parseParamListAnswer(await invoke(PARAM_LIST_COMMAND));
      setActive(parsed.active);
      setConfigs(parsed.configurations);
      setRows(parsed.rows);
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  };

  useEffect(() => {
    if (documentLabel === null) {
      setActive(null);
      setConfigs([]);
      setRows([]);
      return undefined;
    }
    let live = true;
    invoke(PARAM_LIST_COMMAND)
      .then(answer => {
        if (!live) return;
        const parsed = parseParamListAnswer(answer);
        setActive(parsed.active);
        setConfigs(parsed.configurations);
        setRows(parsed.rows);
      })
      .catch((reason: unknown) => {
        if (live) setError(reason instanceof Error ? reason.message : String(reason));
      });
    return () => { live = false; };
  }, [documentLabel, commandCount]);

  // The Tree Order menu is a small popup under its toolbar button: a press
  // outside the trigger/menu dismisses it, and opening moves focus to the
  // checked mode so the arrow keys work immediately.
  useEffect(() => {
    if (!orderMenuOpen) return undefined;
    const onPointerDown = (event: PointerEvent) => {
      const target = event.target instanceof Node ? event.target : null;
      if (target !== null && orderMenuRef.current?.contains(target)) return;
      if (target !== null && orderTriggerRef.current?.contains(target)) return;
      setOrderMenuOpen(false);
    };
    document.addEventListener('pointerdown', onPointerDown, true);
    return () => document.removeEventListener('pointerdown', onPointerDown, true);
  }, [orderMenuOpen]);

  useEffect(() => {
    if (!orderMenuOpen) return;
    const menu = orderMenuRef.current;
    if (menu === null) return;
    const items = Array.from(menu.querySelectorAll<HTMLButtonElement>('[role="menuitemradio"]'));
    if (items.length === 0) return;
    const checked = items.find(item => item.getAttribute('aria-checked') === 'true');
    (checked ?? items[0]).focus();
  }, [orderMenuOpen]);

  /** Whether the stored manual list names exactly the current configuration set once. */
  const manualMatchesConfigs = (manual: readonly string[]): boolean => {
    if (manual.length !== configs.length) return false;
    const configured = new Set(configs.map(config => config.name));
    const seen = new Set<string>();
    for (const name of manual) {
      if (!configured.has(name) || seen.has(name)) return false;
      seen.add(name);
    }
    return seen.size === configured.size;
  };

  /**
   * Pick one Tree Order mode. Entering manual mode with an empty or stale list
   * seeds it from the currently displayed order so the first render does not
   * jump; once seeded, only dragging or the move buttons change the manual
   * order. No host call is made — this is chrome-local presentation state.
   */
  const selectOrderMode = (mode: ConfigurationOrderMode) => {
    if (mode === 'manual' && !manualMatchesConfigs(order.manual)) {
      setConfigurationManualOrder(displayedNames);
    }
    setConfigurationOrderMode(mode);
    setOrderMenuOpen(false);
    orderTriggerRef.current?.focus();
  };

  const moveConfiguration = (name: string, delta: number) => {
    const from = displayedNames.indexOf(name);
    if (from < 0) return;
    const next = reorderManual(displayedNames, from, from + delta);
    if (next !== displayedNames) setConfigurationManualOrder(next);
  };

  const dropConfiguration = (dragged: string, target: string) => {
    const from = displayedNames.indexOf(dragged);
    const to = displayedNames.indexOf(target);
    if (from >= 0 && to >= 0) {
      const next = reorderManual(displayedNames, from, to);
      if (next !== displayedNames) setConfigurationManualOrder(next);
    }
    setDragName(null);
    setDropTarget(null);
  };

  /**
   * Send one built line and re-read the host's table on admission.
   *
   * `null` means the panel could not build a line the typed grammar can carry
   * (empty name, embedded quote, a description control character), which is
   * reported before any IPC under `invalidKey`. A rejection carries the host's
   * verbatim reason (for example `param.config_active: …` or
   * `param.config_description: …`).
   */
  const send = async (
    command: string | null,
    invalidKey = 'configurations.invalid_name',
  ): Promise<boolean> => {
    if (command === null) {
      setError(t(invalidKey));
      return false;
    }
    setError('');
    setBusy(true);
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
    } finally {
      setBusy(false);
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

  /**
   * Reparent one configuration through the same funnel. An empty selection
   * clears the link (`null` → bare `NONE`); the host rejects cycles and a
   * missing parent, and its reason is shown verbatim. Nothing is patched in
   * place: `send` re-reads the host table on admission.
   */
  const changeParent = async (name: string, parent: string | null) => {
    await send(configParentCommand(name, parent), 'configurations.parent_invalid');
  };

  /**
   * The parent choices for one row: every other configuration plus the row's
   * stored parent when the host lists a name this read does not carry, so the
   * select never silently shows a different value.
   */
  const parentOptions = (config: ParamConfigRow): readonly string[] => {
    const names = configs
      .map(other => other.name)
      .filter(name => name !== config.name);
    if (config.parent !== null && !names.includes(config.parent)) {
      return [...names, config.parent];
    }
    return names;
  };

  const beginRename = (name: string) => {
    setError('');
    setDeleting(null);
    setDescribing(null);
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

  const beginDescription = (name: string, description: string) => {
    setError('');
    setDeleting(null);
    setRenaming(null);
    setDescribing(name);
    setDescriptionValue(description);
  };

  const cancelDescription = () => {
    setDescribing(null);
    setDescriptionValue('');
  };

  const commitDescription = async (name: string) => {
    // An empty value clears the description; the host grammar owns that rule.
    if (await send(
      configDescriptionCommand(name, descriptionValue),
      'configurations.invalid_description',
    )) {
      cancelDescription();
    }
  };

  const remove = async (name: string) => {
    if (await send(deleteConfigCommand(name))) {
      setDeleting(null);
      if (renaming === name) cancelRename();
      if (describing === name) cancelDescription();
    }
  };

  const row = (
    name: string | null,
    label: string,
    config: ParamConfigRow | null,
    index: number | null,
  ) => {
    const isActive = config === null ? active === null : active === config.name;
    if (config !== null && describing === config.name) {
      return (
        <li key={config.name} className="configuration-manager__row is-editing">
          <input
            className="configuration-manager__rename"
            type="text"
            autoFocus
            aria-label={t('configurations.edit_description')}
            placeholder={t('configurations.description_placeholder')}
            value={descriptionValue}
            onChange={event => setDescriptionValue(event.currentTarget.value)}
            onKeyDown={event => {
              if (event.key === 'Enter') {
                event.preventDefault();
                void commitDescription(config.name);
              } else if (event.key === 'Escape') {
                event.preventDefault();
                cancelDescription();
              }
            }}
          />
          <button
            type="button"
            className="assembly-mates__apply-button"
            onClick={() => void commitDescription(config.name)}
          >
            {t('configurations.save')}
          </button>
          <button type="button" className="assembly-mates__apply-button" onClick={cancelDescription}>
            {t('configurations.cancel')}
          </button>
        </li>
      );
    }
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
    const draggable = manualMode && config !== null && index !== null;
    const isDropTarget = config !== null && draggable && dragName !== null
      && dragName !== config.name && dropTarget === config.name;
    const isDragged = config !== null && draggable && dragName === config.name;
    const className = [
      'configuration-manager__row',
      isActive ? 'is-active' : '',
      draggable ? 'is-manual' : '',
      isDragged ? 'is-dragging' : '',
      isDropTarget ? 'is-drop-target' : '',
    ].filter(Boolean).join(' ');
    return (
      <li
        key={config?.name ?? 'config:base'}
        className={className}
        draggable={draggable}
        onDragStart={event => {
          if (!draggable || config === null) return;
          event.dataTransfer.effectAllowed = 'move';
          event.dataTransfer.setData('text/plain', config.name);
          setDragName(config.name);
          setDropTarget(null);
        }}
        onDragOver={event => {
          if (!draggable || config === null) return;
          event.preventDefault();
          event.dataTransfer.dropEffect = 'move';
          if (dropTarget !== config.name) setDropTarget(config.name);
        }}
        onDrop={event => {
          if (!draggable || config === null) return;
          event.preventDefault();
          const dragged = dragName ?? event.dataTransfer.getData('text/plain');
          if (dragged !== '' && dragged !== config.name) dropConfiguration(dragged, config.name);
          else {
            setDragName(null);
            setDropTarget(null);
          }
        }}
        onDragEnd={() => {
          setDragName(null);
          setDropTarget(null);
        }}
      >
        {draggable ? (
          <span
            className="configuration-manager__drag"
            aria-hidden="true"
            title={t('configurations.order.drag_hint')}
          >
            <Icon name="draworder" size={12} />
          </span>
        ) : null}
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
          {config?.description ? (
            <span
              className="configuration-manager__description"
              title={config.description}
              aria-label={`${t('configurations.description')}: ${config.description}`}
            >
              {config.description}
            </span>
          ) : null}
        </button>
        {config !== null ? (
          <select
            className="configuration-manager__parent-select"
            aria-label={t('configurations.edit_parent', { name: config.name })}
            value={config.parent ?? ''}
            disabled={documentLabel === null || busy}
            onChange={event => {
              const next = event.currentTarget.value;
              void changeParent(config.name, next === '' ? null : next);
            }}
          >
            <option value="">{t('configurations.parent_none')}</option>
            {parentOptions(config).map(option => (
              <option key={`parent:${config.name}:${option}`} value={option}>{option}</option>
            ))}
          </select>
        ) : null}
        {manualMode && config !== null && index !== null ? (
          <>
            <button
              type="button"
              className="configuration-manager__action configuration-manager__move"
              title={t('configurations.order.move_up')}
              aria-label={t('configurations.order.move_up')}
              disabled={index === 0}
              onClick={() => moveConfiguration(config.name, -1)}
            >
              <Icon name="chevronUp" size={12} />
            </button>
            <button
              type="button"
              className="configuration-manager__action configuration-manager__move"
              title={t('configurations.order.move_down')}
              aria-label={t('configurations.order.move_down')}
              disabled={index === displayed.length - 1}
              onClick={() => moveConfiguration(config.name, 1)}
            >
              <Icon name="chevronDown" size={12} />
            </button>
          </>
        ) : null}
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
                title={t('configurations.edit_description')}
                aria-label={t('configurations.edit_description')}
                onClick={() => beginDescription(config.name, config.description)}
              >
                <Icon name="pencil" size={12} />
              </button>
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
                onClick={() => { setDeleting(config.name); setRenaming(null); setDescribing(null); }}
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
        <div className="configuration-manager__order">
          <button
            ref={orderTriggerRef}
            type="button"
            className="configuration-manager__order-trigger"
            title={t(CONFIGURATION_ORDER_LABEL_KEY)}
            aria-label={t(CONFIGURATION_ORDER_LABEL_KEY)}
            aria-haspopup="menu"
            aria-expanded={orderMenuOpen}
            onClick={() => setOrderMenuOpen(open => !open)}
            onKeyDown={event => {
              if (event.key === 'ArrowDown') {
                event.preventDefault();
                setOrderMenuOpen(true);
              } else if (event.key === 'Escape' && orderMenuOpen) {
                event.preventDefault();
                setOrderMenuOpen(false);
              }
            }}
          >
            <Icon name="list" size={12} />
          </button>
          {orderMenuOpen ? (
            <div
              ref={orderMenuRef}
              className="configuration-manager__order-menu"
              role="menu"
              aria-label={t(CONFIGURATION_ORDER_LABEL_KEY)}
              onKeyDown={event => {
                const menu = orderMenuRef.current;
                const items = menu === null
                  ? []
                  : Array.from(menu.querySelectorAll<HTMLButtonElement>('[role="menuitemradio"]'));
                if (event.key === 'Escape') {
                  event.preventDefault();
                  setOrderMenuOpen(false);
                  orderTriggerRef.current?.focus();
                  return;
                }
                if (items.length === 0) return;
                const current = items.indexOf(event.target as HTMLButtonElement);
                let next = -1;
                if (event.key === 'ArrowDown') next = current < 0 ? 0 : (current + 1) % items.length;
                else if (event.key === 'ArrowUp') {
                  next = current < 0 ? items.length - 1 : (current - 1 + items.length) % items.length;
                } else if (event.key === 'Home') next = 0;
                else if (event.key === 'End') next = items.length - 1;
                if (next < 0) return;
                event.preventDefault();
                items[next].focus();
              }}
            >
              {CONFIGURATION_ORDER_MODES.map(option => (
                <button
                  key={option.id}
                  type="button"
                  role="menuitemradio"
                  aria-checked={order.mode === option.id}
                  className={[
                    'configuration-manager__order-option',
                    order.mode === option.id ? 'is-checked' : '',
                  ].filter(Boolean).join(' ')}
                  onClick={() => selectOrderMode(option.id)}
                >
                  <span className="configuration-manager__order-check" aria-hidden="true">
                    {order.mode === option.id ? '✓' : ''}
                  </span>
                  <span>{t(option.labelKey)}</span>
                </button>
              ))}
            </div>
          ) : null}
        </div>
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
        {row(null, t('configurations.base'), null, null)}
        {displayed.map((config, index) => row(config.name, config.name, config, index))}
      </ul>
      {configs.length === 0 ? (
        <p className="concept-panel__hint">{t('configurations.empty')}</p>
      ) : null}
      <DesignTable
        configurations={configs}
        rows={rows}
        active={active}
        disabled={documentLabel === null}
        onRefresh={() => void load()}
      />
      <p className="concept-panel__hint">{t('configurations.runtime_only')}</p>
      <p className="concept-panel__hint">{t('configurations.not_undoable')}</p>
    </div>
  );
}
