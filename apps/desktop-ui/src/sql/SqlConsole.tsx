// The SQL console: a table browser, one editor, Run/Commit/Rollback, and the
// host's own result rows. It is chrome-local and non-modal, like QuickCalc.
//
// The console deliberately exposes the transaction shape: Run stages writes,
// Commit applies the whole staged diff as one drawing revision, Rollback
// discards it. Nothing here saves a file.
//
// Its placement, drag, two-axis resize and close/reopen memory belong to the
// shared `FloatingWindow` container; this file owns only the SQL card and the
// client calls. The console's numbers (lower-right default, 760px/70% opening
// size, resize limits) live in `layout/sql-console-window.ts`.

import React, { useCallback, useEffect, useRef, useState } from 'react';
import { useI18n } from '../context.ts';
import { Icon } from '../icons.tsx';
import { runSql } from './client.ts';
import type { SqlResponse, SqlScalar, SqlStatementResult } from './client.ts';
import { selectedStatement } from './selection.ts';
import {
  LIST_COLUMNS_SQL,
  LIST_TABLES_SQL,
  columnsFromResult,
  databaseFromResult,
  primaryKeyOf,
  tablePreviewSql,
  tablesFromResult,
  updateCellSql,
} from './catalog.ts';
import type { SqlColumn, SqlTableSummary } from './catalog.ts';
import { ResultGrid } from './ResultGrid.tsx';
import { SchemaBrowser } from './SchemaBrowser.tsx';
import type { ColumnState } from './SchemaBrowser.tsx';
import { FloatingWindow } from '../components/FloatingWindow.tsx';
import {
  SQL_CONSOLE_MAX_WIDTH,
  SQL_CONSOLE_MIN_HEIGHT,
  SQL_CONSOLE_MIN_WIDTH,
  SQL_CONSOLE_RESIZE_STEP,
  defaultSqlConsoleGeometry,
} from '../layout/sql-console-window.ts';

const DEFAULT_SQL =
  'SELECT id, type, layer, color FROM entities LIMIT 50;';

/** The console sits above the drawing chrome, below the modal popup layer. */
const SQL_CONSOLE_Z = 40;

/** The catalog table an opened result came from, when it is still edit-safe. */
interface TablePreview {
  readonly table: SqlTableSummary;
  readonly columns: readonly SqlColumn[];
}

interface ExecuteOptions {
  /** The table this SELECT opens; explicitly `null` for a read-only preview. */
  readonly view?: TablePreview | null;
  /** The statement a post-edit refresh re-runs. */
  readonly query?: string | null;
  /** Keep edit mode after the refresh (a cell update). */
  readonly keepEdit?: boolean;
  /** Focus the editor after the answer; `false` for an in-grid refresh. */
  readonly focusEditor?: boolean;
}

export interface SqlConsoleProps {
  readonly onClose: () => void;
}

function lastResult(response: SqlResponse): SqlStatementResult | undefined {
  return response.results[response.results.length - 1];
}

function errorText(failure: unknown): string {
  return failure instanceof Error ? failure.message : String(failure);
}

/** Fold one script's statuses into the console's "uncommitted" indicator. */
function stagedAfter(
  current: boolean,
  results: readonly SqlStatementResult[],
): boolean {
  let staged = current;
  for (const result of results) {
    if (result.status === 'staged' || result.status === 'begun') staged = true;
    else if (result.status === 'committed' || result.status === 'rolled_back') staged = false;
  }
  return staged;
}

export function SqlConsole({ onClose }: SqlConsoleProps) {
  const { t } = useI18n();
  const [text, setText] = useState(DEFAULT_SQL);
  const [results, setResults] = useState<readonly SqlStatementResult[]>([]);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const editor = useRef<HTMLTextAreaElement | null>(null);

  const [tables, setTables] = useState<readonly SqlTableSummary[]>([]);
  const [schemaBusy, setSchemaBusy] = useState(false);
  const [schemaError, setSchemaError] = useState('');
  const [database, setDatabase] = useState<string | null>(null);
  const [revision, setRevision] = useState<number | null>(null);
  const [expanded, setExpanded] = useState<string | null>(null);
  const [columnsByTable, setColumnsByTable] = useState<Record<string, ColumnState>>({});
  const columnRequests = useRef(new Map<string, Promise<readonly SqlColumn[] | null>>());
  const [selected, setSelected] = useState<string | null>(null);
  const [activeView, setActiveView] = useState<TablePreview | null>(null);
  const [activeQuery, setActiveQuery] = useState<string | null>(null);
  const [editMode, setEditMode] = useState(false);
  const [staged, setStaged] = useState(false);

  const loadSchema = useCallback(async (reset: boolean) => {
    setSchemaBusy(true);
    setSchemaError('');
    if (reset) {
      setColumnsByTable({});
      setExpanded(null);
    }
    try {
      const tablesAnswer = await runSql(LIST_TABLES_SQL);
      const tableResult = lastResult(tablesAnswer);
      setTables(tableResult === undefined ? [] : tablesFromResult(tableResult));
      try {
        const databaseAnswer = await runSql('SHOW DATABASES');
        const info = databaseFromResult(lastResult(databaseAnswer));
        setDatabase(info?.document ?? null);
        setRevision(info?.revision ?? null);
      } catch {
        // The table list is the panel's contract; a refused database banner
        // must not hide it. The missing line is the honest signal.
        setDatabase(null);
        setRevision(null);
      }
    } catch (failure) {
      setSchemaError(errorText(failure));
    } finally {
      setSchemaBusy(false);
    }
  }, []);

  useEffect(() => {
    void loadSchema(false);
  }, [loadSchema]);

  const execute = useCallback(async (statement: string, options?: ExecuteOptions) => {
    if (busy || statement.trim().length === 0) return;
    setBusy(true);
    setError('');
    try {
      const response = await runSql(statement);
      setResults(response.results);
      setStaged(current => stagedAfter(current, response.results));
      if (options !== undefined && options.view !== undefined) {
        setActiveView(options.view);
        setActiveQuery(options.query ?? null);
        setEditMode(options.keepEdit === true ? current => current : false);
      } else if (
        activeView !== null &&
        activeQuery !== null &&
        statement.trim() === activeQuery.trim()
      ) {
        // Pressing Run on the unchanged table preview keeps the edit target;
        // any edited statement below clears it rather than guessing a source.
      } else {
        setActiveView(null);
        setActiveQuery(null);
        setEditMode(false);
      }
    } catch (failure) {
      const message = errorText(failure);
      setError(message);
      if (message.includes('sql.tx.stale') || message.includes('sql.tx.none')) {
        setStaged(false);
      }
    } finally {
      setBusy(false);
      if (options?.focusEditor !== false) editor.current?.focus();
    }
  }, [activeQuery, activeView, busy]);

  const ensureColumns = useCallback(async (
    table: SqlTableSummary,
  ): Promise<readonly SqlColumn[] | null> => {
    const existing = columnsByTable[table.name];
    if (Array.isArray(existing)) return existing;
    const inFlight = columnRequests.current.get(table.name);
    if (inFlight !== undefined) return inFlight;
    const request = (async (): Promise<readonly SqlColumn[] | null> => {
      setColumnsByTable(previous => ({ ...previous, [table.name]: 'loading' }));
      try {
        const response = await runSql(LIST_COLUMNS_SQL, [table.name]);
        const answer = lastResult(response);
        const columns = answer === undefined ? [] : columnsFromResult(answer);
        setColumnsByTable(previous => ({ ...previous, [table.name]: columns }));
        setSchemaError('');
        return columns;
      } catch (failure) {
        setColumnsByTable(previous => {
          const next = { ...previous };
          delete next[table.name];
          return next;
        });
        setSchemaError(errorText(failure));
        return null;
      }
    })();
    columnRequests.current.set(table.name, request);
    try {
      return await request;
    } finally {
      columnRequests.current.delete(table.name);
    }
  }, [columnsByTable]);

  const toggleTable = useCallback((table: SqlTableSummary) => {
    if (expanded === table.name) {
      setExpanded(null);
      return;
    }
    setExpanded(table.name);
    if (columnsByTable[table.name] === undefined) void ensureColumns(table);
  }, [columnsByTable, ensureColumns, expanded]);

  const openTable = useCallback(async (table: SqlTableSummary) => {
    if (busy) return;
    setSelected(table.name);
    setExpanded(table.name);
    const columns = await ensureColumns(table);
    const query = tablePreviewSql(table.name);
    await execute(
      query,
      columns === null ? { view: null, query } : { view: { table, columns }, query },
    );
  }, [busy, ensureColumns, execute]);

  const updateCell = useCallback(async (
    column: SqlColumn,
    row: readonly SqlScalar[],
    value: SqlScalar,
  ): Promise<void> => {
    const view = activeView;
    const query = activeQuery;
    if (view === null || query === null) throw new Error(t('sql.editUnavailable'));
    const primaryKey = primaryKeyOf(view.columns);
    if (primaryKey === null) throw new Error(t('sql.editUnavailable'));
    const current = results[results.length - 1];
    const primaryKeyIndex = current === undefined
      ? -1
      : current.columns.findIndex(
        candidate => candidate.toLowerCase() === primaryKey.name.toLowerCase(),
      );
    const primaryKeyValue = primaryKeyIndex < 0 ? null : row[primaryKeyIndex];
    if (primaryKeyValue === null || primaryKeyValue === undefined) {
      throw new Error(t('sql.editRowMissing'));
    }
    const response = await runSql(
      updateCellSql(view.table.name, column.name, primaryKey.name),
      { value, key: primaryKeyValue },
    );
    const outcome = lastResult(response);
    if (outcome === undefined || outcome.rowsAffected !== 1) {
      throw new Error(t('sql.editNoRow'));
    }
    setStaged(currentStaged => stagedAfter(currentStaged, response.results));
    await execute(query, { view, query, keepEdit: true, focusEditor: false });
    setEditMode(true);
  }, [activeQuery, activeView, execute, results, t]);

  const last = results.length > 0 ? results[results.length - 1] : null;

  /** Run the editor selection when it has content, else the whole script. */
  function statementToRun(): string {
    const node = editor.current;
    return node === null ? text : selectedStatement(node.value, node.selectionStart, node.selectionEnd);
  }

  return (
    <FloatingWindow
      windowKey="sql"
      frameClassName="sql-console"
      container="viewport"
      dragHandle=".sql-console__header"
      axes="both"
      minWidth={SQL_CONSOLE_MIN_WIDTH}
      maxWidth={SQL_CONSOLE_MAX_WIDTH}
      minHeight={SQL_CONSOLE_MIN_HEIGHT}
      resizeStep={SQL_CONSOLE_RESIZE_STEP}
      initialZ={SQL_CONSOLE_Z}
      stackGroup="sql"
      raiseOnPress={false}
      defaultGeometry={defaultSqlConsoleGeometry}
      resizeLabel={t('sql.resize')}
      role="dialog"
      ariaLabel={t('sql.title')}
      testId="sql-console"
    >
      <header className="sql-console__header" title={t('sql.dragHint')}>
        <h2 className="sql-console__title">{t('sql.title')}</h2>
        <button type="button" className="sql-console__close" onClick={onClose} aria-label={t('sql.close')}>
          ×
        </button>
      </header>
      <div className="sql-console__body" aria-busy={busy}>
        <SchemaBrowser
          tables={tables}
          busy={schemaBusy}
          error={schemaError}
          database={database}
          revision={revision}
          expanded={expanded}
          columns={columnsByTable}
          selected={selected}
          onRefresh={() => void loadSchema(true)}
          onToggle={toggleTable}
          onOpen={table => void openTable(table)}
        />
        <div className="sql-console__main">
          <p className="sql-console__hint">{t('sql.hint')}</p>
          <textarea
            ref={editor}
            className="sql-console__editor"
            spellCheck={false}
            value={text}
            onChange={event => setText(event.target.value)}
            onKeyDown={event => {
              if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
                event.preventDefault();
                void execute(statementToRun());
              }
            }}
            aria-label={t('sql.editor')}
            placeholder={t('sql.placeholder')}
          />
          <div className="sql-console__actions">
            <button
              type="button"
              onClick={() => void execute(statementToRun())}
              disabled={busy || text.trim().length === 0}
              title={t('sql.runHint')}
              aria-busy={busy}
            >
              {busy ? (
                <>
                  <Icon name="spinner" size={14} className="spin" />
                  {t('sql.running')}
                </>
              ) : t('sql.run')}
            </button>
            <button type="button" onClick={() => void execute('COMMIT')} disabled={busy || !staged}>
              {t('sql.commit')}
            </button>
            <button type="button" onClick={() => void execute('ROLLBACK')} disabled={busy || !staged}>
              {t('sql.rollback')}
            </button>
          </div>
          {staged ? (
            <p className="sql-console__staged" role="status">{t('sql.stagedHint')}</p>
          ) : null}
          {error.length > 0 ? <p className="sql-console__error" role="alert">{error}</p> : null}
          {last ? (
            <ResultGrid
              result={last}
              editable={activeView}
              editMode={editMode}
              busy={busy || schemaBusy}
              onToggleEdit={() => setEditMode(value => !value)}
              onUpdateCell={updateCell}
            />
          ) : null}
          {results.length > 1 ? (
            <ol className="sql-console__log">
              {results.map((result, index) => (
                <li key={`${index}-${result.sql}`}>
                  <code>{result.sql}</code>
                  <span>{t(`sql.status.${result.status}`)}</span>
                  <span>{result.message}</span>
                </li>
              ))}
            </ol>
          ) : null}
        </div>
      </div>
    </FloatingWindow>
  );
}
