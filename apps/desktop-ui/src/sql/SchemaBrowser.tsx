// The SQL console's table browser.
//
// Presentational only: the console owns the catalog queries and the active
// table. One click expands a table's columns (`sql_columns`), a double click
// opens it as `SELECT * ... LIMIT 500` in the editor/result pane.

import React, { useState } from 'react';
import { useI18n } from '../context.ts';
import { Icon } from '../icons.tsx';
import type { Translator } from '../i18n.ts';
import type { SqlColumn, SqlTableSummary } from './catalog.ts';

/** `loading` marks a column fetch that has not answered yet. */
export type ColumnState = readonly SqlColumn[] | 'loading';

export interface SchemaBrowserProps {
  readonly tables: readonly SqlTableSummary[];
  readonly busy: boolean;
  readonly error: string;
  readonly database: string | null;
  readonly revision: number | null;
  readonly expanded: string | null;
  readonly columns: Readonly<Record<string, ColumnState>>;
  readonly selected: string | null;
  readonly onRefresh: () => void;
  readonly onToggle: (table: SqlTableSummary) => void;
  readonly onOpen: (table: SqlTableSummary) => void;
}

export function SchemaBrowser({
  tables,
  busy,
  error,
  database,
  revision,
  expanded,
  columns,
  selected,
  onRefresh,
  onToggle,
  onOpen,
}: SchemaBrowserProps) {
  const { t } = useI18n();
  const [filter, setFilter] = useState('');
  const wanted = filter.trim().toLowerCase();
  const visible = wanted.length === 0
    ? tables
    : tables.filter(table =>
      table.name.toLowerCase().includes(wanted) ||
      table.domain.toLowerCase().includes(wanted));
  return (
    <aside className="sql-console__schema" aria-label={t('sql.tables')}>
      <div className="sql-console__schema-head">
        <div className="sql-console__schema-heading">
          <span className="sql-console__schema-title">{t('sql.tables')}</span>
          {database !== null ? (
            <span className="sql-console__schema-db" title={t('sql.databaseHint')}>
              {t('sql.database', { name: database })}
              {revision !== null ? ` · ${t('sql.revision', { revision })}` : ''}
            </span>
          ) : null}
        </div>
        <button
          type="button"
          className="sql-console__schema-refresh"
          onClick={onRefresh}
          disabled={busy}
          title={t('sql.refreshTables')}
          aria-label={t('sql.refreshTables')}
        >
          <Icon name={busy ? 'spinner' : 'refresh'} size={14} className={busy ? 'spin' : undefined} />
        </button>
      </div>
      <input
        className="sql-console__schema-filter"
        type="search"
        value={filter}
        onChange={event => setFilter(event.target.value)}
        placeholder={t('sql.filterTables')}
        aria-label={t('sql.filterTables')}
        spellCheck={false}
      />
      {error.length > 0 ? <p className="sql-console__schema-error" role="alert">{error}</p> : null}
      {visible.length === 0 && !busy ? (
        <p className="sql-console__schema-empty">
          {tables.length === 0 ? t('sql.noTables') : t('sql.noMatchingTables')}
        </p>
      ) : null}
      <ul className="sql-console__tables" aria-label={t('sql.tables')}>
        {visible.map(table => {
          const open = expanded === table.name;
          const list = columns[table.name];
          return (
            <li key={table.name}>
              <button
                type="button"
                className="sql-console__table-row"
                aria-expanded={open}
                data-active={selected === table.name ? 'true' : undefined}
                onClick={() => onToggle(table)}
                onDoubleClick={() => onOpen(table)}
                title={t('sql.openTableHint', { table: table.name })}
                aria-label={t('sql.openTableHint', { table: table.name })}
              >
                <Icon name={open ? 'chevronDown' : 'chevronRight'} size={12} />
                <span className="sql-console__table-name">{table.name}</span>
                <span className="sql-console__table-domain">{table.domain}</span>
                {table.writable ? null : (
                  <span className="sql-console__tag" title={t('sql.readOnlyHint')}>
                    {t('sql.readOnly')}
                  </span>
                )}
              </button>
              {open ? (
                <ul className="sql-console__columns">
                  {list === 'loading' || list === undefined ? (
                    <li className="sql-console__columns-loading">{t('sql.loadingColumns')}</li>
                  ) : (
                    list.map(column => (
                      <li key={column.name} className="sql-console__column" title={columnTitle(t, column)}>
                        <span className="sql-console__column-name">{column.name}</span>
                        <span className="sql-console__column-type">{column.type}</span>
                        {column.primaryKey ? (
                          <span className="sql-console__column-flag">{t('sql.primaryKeyShort')}</span>
                        ) : null}
                        {column.update || column.generated ? null : (
                          <span className="sql-console__column-flag">{t('sql.readOnlyShort')}</span>
                        )}
                      </li>
                    ))
                  )}
                </ul>
              ) : null}
            </li>
          );
        })}
      </ul>
    </aside>
  );
}

function columnTitle(t: Translator, column: SqlColumn): string {
  const parts = [t('sql.columnTitle', { column: column.name, type: column.type })];
  if (column.primaryKey) parts.push(t('sql.primaryKey'));
  if (!column.update) parts.push(t('sql.readOnly'));
  if (column.generated) parts.push(t('sql.generated'));
  return parts.join(' · ');
}
