// The SQL console: one textarea, Run/Commit/Rollback, and the host's own
// result rows. It is chrome-local and non-modal, like QuickCalc.
//
// The console deliberately exposes the transaction shape: Run stages writes,
// Commit applies the whole staged diff as one drawing revision, Rollback
// discards it. Nothing here saves a file.
//
// Its placement, drag, two-axis resize and close/reopen memory belong to the
// shared `FloatingWindow` container; this file owns only the SQL card and the
// client calls. The console's numbers (lower-right default, 760px/70% opening
// size, resize limits) live in `layout/sql-console-window.ts`.

import React, { useCallback, useRef, useState } from 'react';
import { useI18n } from '../context.ts';
import { Icon } from '../icons.tsx';
import { cellText, runSql } from './client.ts';
import type { SqlStatementResult } from './client.ts';
import { selectedStatement } from './selection.ts';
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
const PREVIEW_ROWS = 500;

/** The console sits above the drawing chrome, below the modal popup layer. */
const SQL_CONSOLE_Z = 40;

export interface SqlConsoleProps {
  readonly onClose: () => void;
}

export function SqlConsole({ onClose }: SqlConsoleProps) {
  const { t } = useI18n();
  const [text, setText] = useState(DEFAULT_SQL);
  const [results, setResults] = useState<readonly SqlStatementResult[]>([]);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const editor = useRef<HTMLTextAreaElement | null>(null);

  const execute = useCallback(async (statement: string) => {
    if (busy || statement.trim().length === 0) return;
    setBusy(true);
    setError('');
    try {
      const response = await runSql(statement);
      setResults(response.results);
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : String(failure));
    } finally {
      setBusy(false);
      editor.current?.focus();
    }
  }, [busy]);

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
          <button type="button" onClick={() => void execute('COMMIT')} disabled={busy}>
            {t('sql.commit')}
          </button>
          <button type="button" onClick={() => void execute('ROLLBACK')} disabled={busy}>
            {t('sql.rollback')}
          </button>
        </div>
        {error.length > 0 ? <p className="sql-console__error" role="alert">{error}</p> : null}
        {last ? <ResultView result={last} /> : null}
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
    </FloatingWindow>
  );
}

function ResultView({ result }: { readonly result: SqlStatementResult }) {
  const { t } = useI18n();
  if (result.columns.length === 0) {
    return (
      <p className="sql-console__summary">
        {t(`sql.status.${result.status}`)} · {result.message}
      </p>
    );
  }
  const rows = result.rows.slice(0, PREVIEW_ROWS);
  return (
    <div className="sql-console__result">
      <p className="sql-console__summary">
        {t(`sql.status.${result.status}`)} · {t('sql.rowCount', { count: result.rowCount })}
      </p>
      <div className="sql-console__table-wrap">
        <table className="sql-console__table">
          <thead>
            <tr>
              {result.columns.map(column => <th key={column} scope="col">{column}</th>)}
            </tr>
          </thead>
          <tbody>
            {rows.map((row, rowIndex) => (
              <tr key={rowIndex}>
                {row.map((cell, cellIndex) => (
                  <td key={cellIndex} data-null={cell === null ? 'true' : undefined}>{cellText(cell)}</td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {result.rowCount > rows.length ? (
        <p className="sql-console__more">{t('sql.previewTruncated', { shown: rows.length, total: result.rowCount })}</p>
      ) : null}
    </div>
  );
}
