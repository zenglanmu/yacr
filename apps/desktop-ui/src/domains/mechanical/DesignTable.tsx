// The ConfigurationManager Design Table section.
//
// A read-only matrix of parameters (rows) by named configurations (columns)
// plus a small form that writes one configuration-specific override. The matrix
// is derived only from the `cad_param_list` answer the ConfigurationManager
// already read: each row's `configs` cell for a configuration is the effective
// value there, a missing cell is shown as a placeholder (never fabricated), and
// overridden/suppressed cells carry a visible marker and `data-status`.
//
// The form dispatches one `-PARAMETERS CONFIGSET/CONFIGUNSET/CONFIGSUPPRESS/
// CONFIGUNSUPPRESS …` line through the same `cad_command` funnel; the host owns
// every validation and refusal, and its reason is shown verbatim. A successful
// write clears the expression and asks the parent to re-read the host table (no
// local patching, no second read loop and no automatic configuration
// activation). The matrix also carries one small inline action on each
// overridden or suppressed cell (clear the override / unsuppress) that sends the
// same command for that cell's configuration and parameter without touching the
// form's selected configuration or parameter.
//
// Any non-suppressed cell that has a value can also be edited inline: a small
// Edit button opens one compact input seeded with the cell's effective number,
// and Apply sends the same `CONFIGSET` line for that cell's configuration and
// parameter through the one `cad_command` funnel. A suppressed cell is not
// editable until it is unsuppressed. Inline editing keeps its own `editing`
// state and never changes the form's selected configuration or parameter.
//
// The export row below the form builds one `DESIGNTABLEEXPORT <path>` line
// through the same funnel: the path is one whitespace-free token (validated by
// the pure helper), the host owns the write and every semantic refusal, and a
// successful export keeps the typed path so the same destination can be used
// again.
//
// The import row follows the export row with the same shape and builds one
// `DESIGNTABLEIMPORT <path>` line: the path is validated by its pure helper,
// the host owns the read and every semantic refusal, and a successful import
// keeps the typed path.
import React, { useState } from 'react';
import { useI18n } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import {
  configSetCommand,
  configSuppressCommand,
  configUnsuppressCommand,
  configUnsetCommand,
  paramKindKey,
} from '../../params/params.ts';
import type { ParamConfigRow, ParamRow } from '../../params/params.ts';
import {
  designTableColumns,
  designTableCell,
  designTableCellEditSeed,
  designTableCellEditable,
  designTableCellStatusKey,
  designTableExportCommand,
  designTableImportCommand,
  formatDesignTableBase,
  formatDesignTableCell,
} from './design-table.ts';
import './mechanical-design-table.css';

/** The host's own refusal sentence for a non-ack answer, never a re-worded one. */
function refusalText(answer: unknown, command: string): string {
  if (answer && typeof answer === 'object') {
    const record = answer as Record<string, unknown>;
    for (const key of ['error', 'reason', 'message']) {
      const value = record[key];
      if (typeof value === 'string' && value !== '') return value;
    }
  }
  return command;
}

/** Everything the design table shows comes from the parent's host read. */
export interface DesignTableProps {
  /** The host's named configurations, in host order. */
  readonly configurations: readonly ParamConfigRow[];
  /** The host's parameter rows, each with its per-configuration cells. */
  readonly rows: readonly ParamRow[];
  /** The active configuration's name, or `null` for the base table. */
  readonly active: string | null;
  /** True when no document is open: the form is disabled and nothing is sent. */
  readonly disabled: boolean;
  /** Ask the parent to re-read `cad_param_list` after an accepted write. */
  readonly onRefresh: () => void;
}

export function DesignTable(props: DesignTableProps) {
  const { configurations, rows, active, disabled, onRefresh } = props;
  const { t } = useI18n();
  const [selectedConfig, setSelectedConfig] = useState('');
  const [selectedParam, setSelectedParam] = useState('');
  const [expression, setExpression] = useState('');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const [editing, setEditing] = useState<{ config: string; param: string } | null>(null);
  const [editText, setEditText] = useState('');
  const [exportPath, setExportPath] = useState('');
  const [importPath, setImportPath] = useState('');

  const activeName = configurations.find(config => config.active)?.name ?? active;
  const defaultConfig = configurations.find(config => config.name === activeName)?.name
    ?? configurations[0]?.name
    ?? '';
  const configName = configurations.some(config => config.name === selectedConfig)
    ? selectedConfig
    : defaultConfig;
  const paramName = rows.some(row => row.name === selectedParam)
    ? selectedParam
    : (rows[0]?.name ?? '');
  const formDisabled = disabled || busy || configName === '' || paramName === '';

  const run = async (
    command: string | null,
    invalidKey = 'configurations.design_table.invalid',
  ): Promise<boolean> => {
    if (disabled) return false;
    if (command === null) {
      setError(t(invalidKey));
      return false;
    }
    setError('');
    setBusy(true);
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(refusalText(answer, t('configurations.design_table.refused')));
      }
      setExpression('');
      onRefresh();
      return true;
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
      return false;
    } finally {
      setBusy(false);
    }
  };

  const setOverride = async (): Promise<void> => {
    await run(configSetCommand(configName, paramName, expression));
  };

  const clearOverride = async (): Promise<void> => {
    await run(configUnsetCommand(configName, paramName));
  };

  const suppressOverride = async (): Promise<void> => {
    await run(configSuppressCommand(configName, paramName));
  };

  const unsuppressOverride = async (): Promise<void> => {
    await run(configUnsuppressCommand(configName, paramName));
  };

  const applyEdit = async (): Promise<void> => {
    if (editing === null) return;
    const command = configSetCommand(editing.config, editing.param, editText);
    const accepted = await run(command);
    if (accepted) setEditing(null);
  };

  const cancelEdit = (): void => {
    setEditing(null);
    setEditText('');
  };

  const exportTable = async (): Promise<void> => {
    const command = designTableExportCommand(exportPath);
    await run(command, 'configurations.design_table.export_invalid');
  };

  const importTable = async (): Promise<void> => {
    const command = designTableImportCommand(importPath);
    await run(command, 'configurations.design_table.import_invalid');
  };

  return (
    <section className="design-table" aria-label={t('configurations.design_table.heading')}>
      <h3 className="design-table__heading">{t('configurations.design_table.heading')}</h3>
      <p className="concept-panel__hint">{t('configurations.design_table.hint')}</p>
      {disabled ? (
        <p className="concept-panel__hint" role="status">{t('configurations.design_table.no_document')}</p>
      ) : rows.length === 0 ? (
        configurations.length === 0 ? (
          <p className="concept-panel__hint">{t('configurations.design_table.empty')}</p>
        ) : (
          <p className="concept-panel__hint">{t('configurations.design_table.empty_rows')}</p>
        )
      ) : (
        <>
          {configurations.length === 0 ? (
            <p className="concept-panel__hint">{t('configurations.design_table.empty')}</p>
          ) : null}
          <div className="design-table__scroll">
            <table
              className="design-table__matrix"
              aria-label={t('configurations.design_table.matrix')}
            >
              <thead>
                <tr>
                  {designTableColumns(configurations).map(column => {
                    if (column.kind === 'param') {
                      return (
                        <th key="column:param" scope="col">
                          {t('configurations.design_table.column.param')}
                        </th>
                      );
                    }
                    if (column.kind === 'base') {
                      return (
                        <th key="column:base" scope="col" className="design-table__base-head">
                          {t('configurations.design_table.base_column')}
                        </th>
                      );
                    }
                    const config = column.config;
                    return (
                      <th key={`config:${config.name}`} scope="col">
                        <span className="design-table__config-name">{config.name}</span>
                        {config.active || config.name === activeName ? (
                          <span className="design-table__active">
                            {t('configurations.design_table.active')}
                          </span>
                        ) : null}
                      </th>
                    );
                  })}
                </tr>
              </thead>
              <tbody>
                {rows.map(row => {
                  const kindKey = paramKindKey(row.kind);
                  return (
                    <tr key={`param:${row.seq}`}>
                      <th scope="row" className="design-table__param">
                        <span className="design-table__param-name">{row.name}</span>
                        <span className="design-table__meta">
                          {kindKey === null ? row.kind : t(kindKey)}
                          {row.unit === null ? '' : ` (${row.unit})`}
                        </span>
                      </th>
                      <td className="design-table__base-cell">
                        <span className="design-table__value">{formatDesignTableBase(row)}</span>
                      </td>
                      {configurations.map(config => {
                        const cell = designTableCell(row, config);
                        const statusKey = designTableCellStatusKey(cell);
                        const editable = designTableCellEditable(cell);
                        const editingThis = editing !== null
                          && editing.config === config.name
                          && editing.param === row.name;
                        const className = cell === null || statusKey === null
                          ? 'design-table__cell'
                          : `design-table__cell is-${cell.status}`;
                        return (
                          <td
                            key={`cell:${config.name}`}
                            className={className}
                            data-status={cell === null ? undefined : cell.status}
                            title={statusKey === null ? undefined : t(statusKey)}
                          >
                            <span className="design-table__value">
                              {formatDesignTableCell(cell, row)}
                            </span>
                            {statusKey === null ? null : (
                              <span className="design-table__status">{t(statusKey)}</span>
                            )}
                            {editable && !editingThis ? (
                              <button
                                type="button"
                                className="design-table__cell-edit"
                                disabled={disabled || busy}
                                aria-label={t('configurations.design_table.cell_edit_label', {
                                  param: row.name,
                                  config: config.name,
                                })}
                                onClick={() => {
                                  setEditing({ config: config.name, param: row.name });
                                  setEditText(designTableCellEditSeed(cell));
                                }}
                              >
                                {t('configurations.design_table.edit')}
                              </button>
                            ) : null}
                            {editingThis ? (
                              <span className="design-table__edit-actions">
                                <input
                                  type="text"
                                  className="design-table__edit-input"
                                  aria-label={t('configurations.design_table.cell_edit_label', {
                                    param: row.name,
                                    config: config.name,
                                  })}
                                  value={editText}
                                  disabled={disabled || busy}
                                  onChange={event => setEditText(event.currentTarget.value)}
                                  onKeyDown={event => {
                                    if (event.key === 'Enter') {
                                      event.preventDefault();
                                      void applyEdit();
                                    } else if (event.key === 'Escape') {
                                      event.preventDefault();
                                      event.stopPropagation();
                                      cancelEdit();
                                    }
                                  }}
                                />
                                <button
                                  type="button"
                                  className="design-table__edit-button"
                                  disabled={disabled || busy}
                                  onClick={() => void applyEdit()}
                                >
                                  {t('configurations.design_table.edit_apply')}
                                </button>
                                <button
                                  type="button"
                                  className="design-table__edit-button"
                                  disabled={disabled || busy}
                                  onClick={cancelEdit}
                                >
                                  {t('configurations.design_table.edit_cancel')}
                                </button>
                              </span>
                            ) : null}
                            {cell !== null && cell.status === 'overridden' ? (
                              <button
                                type="button"
                                className="design-table__cell-action"
                                disabled={disabled || busy}
                                aria-label={t('configurations.design_table.cell_clear_label', {
                                  param: row.name,
                                  config: config.name,
                                })}
                                onClick={() => void run(configUnsetCommand(config.name, row.name))}
                              >
                                {t('configurations.design_table.unset')}
                              </button>
                            ) : null}
                            {cell !== null && cell.status === 'suppressed' ? (
                              <button
                                type="button"
                                className="design-table__cell-action"
                                disabled={disabled || busy}
                                aria-label={t('configurations.design_table.cell_unsuppress_label', {
                                  param: row.name,
                                  config: config.name,
                                })}
                                onClick={() => void run(configUnsuppressCommand(config.name, row.name))}
                              >
                                {t('configurations.design_table.unsuppress')}
                              </button>
                            ) : null}
                          </td>
                        );
                      })}
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
        </>
      )}
      <fieldset className="design-table__form" disabled={formDisabled}>
        <label className="assembly-mates__field design-table__field">
          <span>{t('configurations.design_table.column.config')}</span>
          <select
            aria-label={t('configurations.design_table.column.config')}
            value={configName}
            onChange={event => setSelectedConfig(event.currentTarget.value)}
          >
            {configurations.map(config => (
              <option key={`form-config:${config.name}`} value={config.name}>
                {config.name}
              </option>
            ))}
          </select>
        </label>
        <label className="assembly-mates__field design-table__field">
          <span>{t('configurations.design_table.column.param')}</span>
          <select
            aria-label={t('configurations.design_table.column.param')}
            value={paramName}
            onChange={event => setSelectedParam(event.currentTarget.value)}
          >
            {rows.map(row => (
              <option key={`form-param:${row.seq}`} value={row.name}>
                {row.name}
              </option>
            ))}
          </select>
        </label>
        <label className="assembly-mates__field design-table__field">
          <span>{t('configurations.design_table.expr')}</span>
          <input
            type="text"
            aria-label={t('configurations.design_table.expr')}
            placeholder={t('configurations.design_table.expr_placeholder')}
            value={expression}
            onChange={event => setExpression(event.currentTarget.value)}
            onKeyDown={event => {
              if (event.key === 'Enter') {
                event.preventDefault();
                void setOverride();
              }
            }}
          />
        </label>
        <button
          type="button"
          className="assembly-mates__apply-button"
          disabled={formDisabled}
          onClick={() => void setOverride()}
        >
          {t('configurations.design_table.set')}
        </button>
        <button
          type="button"
          className="assembly-mates__apply-button"
          disabled={formDisabled}
          onClick={() => void clearOverride()}
        >
          {t('configurations.design_table.unset')}
        </button>
        <button
          type="button"
          className="assembly-mates__apply-button"
          disabled={formDisabled}
          onClick={() => void suppressOverride()}
        >
          {t('configurations.design_table.suppress')}
        </button>
        <button
          type="button"
          className="assembly-mates__apply-button"
          disabled={formDisabled}
          onClick={() => void unsuppressOverride()}
        >
          {t('configurations.design_table.unsuppress')}
        </button>
      </fieldset>
      <div className="design-table__export">
        <label className="assembly-mates__field design-table__field">
          <span>{t('configurations.design_table.export_label')}</span>
          <input
            type="text"
            className="design-table__export-input"
            aria-label={t('configurations.design_table.export_label')}
            placeholder={t('configurations.design_table.export_placeholder')}
            spellCheck={false}
            value={exportPath}
            disabled={disabled || busy}
            onChange={event => setExportPath(event.currentTarget.value)}
          />
        </label>
        <button
          type="button"
          className="assembly-mates__apply-button"
          disabled={disabled || busy}
          onClick={() => void exportTable()}
        >
          {t('configurations.design_table.export_button')}
        </button>
      </div>
      <div className="design-table__import">
        <label className="assembly-mates__field design-table__field">
          <span>{t('configurations.design_table.import_label')}</span>
          <input
            type="text"
            className="design-table__import-input"
            aria-label={t('configurations.design_table.import_label')}
            placeholder={t('configurations.design_table.import_placeholder')}
            spellCheck={false}
            value={importPath}
            disabled={disabled || busy}
            onChange={event => setImportPath(event.currentTarget.value)}
          />
        </label>
        <button
          type="button"
          className="assembly-mates__apply-button"
          disabled={disabled || busy}
          onClick={() => void importTable()}
        >
          {t('configurations.design_table.import_button')}
        </button>
      </div>
      {error === '' ? null : (
        <p className="concept-panel__hint" role="alert">{error}</p>
      )}
    </section>
  );
}
