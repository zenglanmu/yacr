// The SQL result table plus its actions (copy, CSV export, cell editing).
//
// Editing is allowed only when the console opened a writable catalog table and
// the result still carries that table's primary key. A cell edit becomes one
// bound `UPDATE ... WHERE <pk> = ?`; the console refreshes the query afterwards
// and the write stays staged until COMMIT.

import React, { useEffect, useMemo, useRef, useState } from 'react';
import { writeClipboardText } from '../clipboard.ts';
import { useI18n } from '../context.ts';
import { Icon } from '../icons.tsx';
import type { Translator } from '../i18n.ts';
import { cellText } from './client.ts';
import type { SqlScalar, SqlStatementResult } from './client.ts';
import {
  columnIsEditable,
  parseCellInput,
  primaryKeyOf,
} from './catalog.ts';
import type { CellInputProblem, SqlColumn, SqlTableSummary } from './catalog.ts';
import {
  csvDownloadText,
  downloadTextFile,
  exportFileName,
  tsvText,
} from './result-text.ts';

const PREVIEW_ROWS = 500;

export interface EditableTable {
  readonly table: SqlTableSummary;
  readonly columns: readonly SqlColumn[];
}

export interface ResultGridProps {
  readonly result: SqlStatementResult;
  readonly editable: EditableTable | null;
  readonly editMode: boolean;
  readonly busy: boolean;
  readonly onToggleEdit: () => void;
  readonly onUpdateCell: (
    column: SqlColumn,
    row: readonly SqlScalar[],
    value: SqlScalar,
  ) => Promise<void>;
}

interface EditingCell {
  readonly row: number;
  readonly column: number;
  readonly draft: string;
}

function problemText(t: Translator, problem: CellInputProblem): string {
  switch (problem) {
    case 'sql.editInvalidInteger': return t('sql.editInvalidInteger');
    case 'sql.editInvalidReal': return t('sql.editInvalidReal');
    case 'sql.editInvalidBoolean': return t('sql.editInvalidBoolean');
  }
}

export function ResultGrid({
  result,
  editable,
  editMode,
  busy,
  onToggleEdit,
  onUpdateCell,
}: ResultGridProps) {
  const { t } = useI18n();
  const [editing, setEditing] = useState<EditingCell | null>(null);
  const editingRef = useRef<EditingCell | null>(null);
  const [saving, setSaving] = useState(false);
  const [cellError, setCellError] = useState('');
  const [notice, setNotice] = useState('');

  // A new host answer (including the post-edit refresh) ends any inline edit;
  // keeping an input mapped to an old row would edit the wrong entity.
  useEffect(() => {
    editingRef.current = null;
    setEditing(null);
    setCellError('');
    setNotice('');
  }, [result]);

  const editableColumns = useMemo(() => {
    const map = new Map<string, SqlColumn>();
    if (editable === null) return map;
    for (const column of editable.columns) {
      if (columnIsEditable(column)) map.set(column.name.toLowerCase(), column);
    }
    return map;
  }, [editable]);
  const primaryKey = editable === null ? null : primaryKeyOf(editable.columns);
  const primaryKeyIndex = primaryKey === null
    ? -1
    : result.columns.findIndex(column => column.toLowerCase() === primaryKey.name.toLowerCase());
  const canEdit = editable !== null && primaryKey !== null && primaryKeyIndex >= 0;

  const rows = result.rows.slice(0, PREVIEW_ROWS);

  async function copyResults(): Promise<void> {
    const copied = await writeClipboardText(tsvText(result.columns, result.rows));
    setNotice(copied ? t('sql.copied') : t('sql.copyFailed'));
    setCellError('');
  }

  function exportCsv(): void {
    const started = downloadTextFile(
      exportFileName(editable?.table.name ?? null),
      csvDownloadText(result.columns, result.rows),
      'text/csv;charset=utf-8',
    );
    setNotice(started ? t('sql.exportStarted') : t('sql.exportFailed'));
    setCellError('');
  }

  function beginEdit(row: number, column: number): void {
    const target = editableColumns.get(result.columns[column]?.toLowerCase() ?? '');
    const keyValue = primaryKeyIndex >= 0 ? result.rows[row]?.[primaryKeyIndex] : null;
    if (!editMode || busy || target === undefined || keyValue === null || keyValue === undefined) return;
    const value = result.rows[row]?.[column];
    const next: EditingCell = {
      row,
      column,
      draft: value === null || value === undefined ? '' : String(value),
    };
    editingRef.current = next;
    setEditing(next);
    setCellError('');
    setNotice('');
  }

  function stopEditing(): void {
    editingRef.current = null;
    setEditing(null);
  }

  function updateDraft(draft: string): void {
    const current = editingRef.current;
    if (current === null) return;
    const next = { ...current, draft };
    editingRef.current = next;
    setEditing(next);
  }

  async function commitEdit(): Promise<void> {
    const current = editingRef.current;
    if (current === null) return;
    stopEditing();
    const column = editableColumns.get(result.columns[current.column]?.toLowerCase() ?? '');
    if (column === undefined || editable === null || primaryKey === null) return;
    const original = result.rows[current.row]?.[current.column];
    if (original === null && current.draft.length === 0) return;
    const parsed = parseCellInput(column.type, current.draft);
    if (!parsed.ok) {
      setCellError(problemText(t, parsed.problem));
      return;
    }
    if (Object.is(original, parsed.value)) return;
    setSaving(true);
    setCellError('');
    try {
      await onUpdateCell(column, result.rows[current.row], parsed.value);
    } catch (failure) {
      setCellError(failure instanceof Error ? failure.message : String(failure));
    } finally {
      setSaving(false);
    }
  }

  if (result.columns.length === 0) {
    return (
      <p className="sql-console__summary">
        {t(`sql.status.${result.status}`)} · {result.message}
      </p>
    );
  }

  return (
    <div className="sql-console__result">
      <div className="sql-console__result-head">
        <p className="sql-console__summary">
          {t(`sql.status.${result.status}`)} · {t('sql.rowCount', { count: result.rowCount })}
        </p>
        <div className="sql-console__result-actions" role="group" aria-label={t('sql.resultActions')}>
          <button
            type="button"
            onClick={() => void copyResults()}
            disabled={busy || result.columns.length === 0}
            title={t('sql.copyHint')}
          >
            <Icon name="copy" size={13} />
            {t('sql.copy')}
          </button>
          <button
            type="button"
            onClick={exportCsv}
            disabled={busy || result.columns.length === 0}
            title={t('sql.exportCsvHint')}
          >
            <Icon name="export" size={13} />
            {t('sql.exportCsv')}
          </button>
          <button
            type="button"
            aria-pressed={editMode}
            onClick={onToggleEdit}
            disabled={busy || !canEdit}
            title={canEdit ? t('sql.editHint') : t('sql.editUnavailable')}
          >
            <Icon name={editMode ? 'check' : 'pencil'} size={13} />
            {editMode ? t('sql.editDone') : t('sql.edit')}
          </button>
        </div>
      </div>
      {notice.length > 0 ? <p className="sql-console__notice" role="status">{notice}</p> : null}
      {cellError.length > 0 ? <p className="sql-console__error" role="alert">{cellError}</p> : null}
      {editMode && canEdit ? <p className="sql-console__edit-hint">{t('sql.editModeHint')}</p> : null}
      <div className="sql-console__table-wrap">
        <table className="sql-console__table" data-editing={editMode && canEdit ? 'true' : undefined}>
          <thead>
            <tr>
              {result.columns.map(column => <th key={column} scope="col">{column}</th>)}
            </tr>
          </thead>
          <tbody>
            {rows.map((row, rowIndex) => (
              <tr key={rowIndex}>
                {row.map((cell, cellIndex) => {
                  const column = editableColumns.get(result.columns[cellIndex]?.toLowerCase() ?? '');
                  const keyValue = primaryKeyIndex >= 0 ? result.rows[rowIndex]?.[primaryKeyIndex] : null;
                  const editableCell =
                    editMode && canEdit && !busy && column !== undefined &&
                    keyValue !== null && keyValue !== undefined;
                  const active = editing !== null &&
                    editing.row === rowIndex && editing.column === cellIndex;
                  return (
                    <td
                      key={cellIndex}
                      data-null={cell === null ? 'true' : undefined}
                      data-editable={editableCell ? 'true' : undefined}
                      onDoubleClick={editableCell ? () => beginEdit(rowIndex, cellIndex) : undefined}
                      title={editableCell ? t('sql.editCellHint') : undefined}
                    >
                      {active ? (
                        <input
                          className="sql-console__cell-input"
                          value={editing.draft}
                          autoFocus
                          disabled={saving}
                          onChange={event => updateDraft(event.target.value)}
                          onFocus={event => event.currentTarget.select()}
                          onBlur={() => void commitEdit()}
                          onKeyDown={event => {
                            if (event.key === 'Enter') {
                              event.preventDefault();
                              void commitEdit();
                            } else if (event.key === 'Escape') {
                              event.preventDefault();
                              stopEditing();
                            }
                          }}
                          aria-label={t('sql.editCellHint')}
                        />
                      ) : cellText(cell)}
                    </td>
                  );
                })}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {result.rowCount > rows.length ? (
        <p className="sql-console__more">
          {t('sql.previewTruncated', { shown: rows.length, total: result.rowCount })}
        </p>
      ) : null}
    </div>
  );
}
