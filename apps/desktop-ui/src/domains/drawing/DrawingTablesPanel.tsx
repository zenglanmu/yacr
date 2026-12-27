// The drawing Drawing Tables tray panel.
//
// Three already-typed commands place static paper tables: `WELDCUTLIST <x>
// <y>`, `SHEETLIST <x> <y>` and `MATLIST <x> <y>`. This panel is only a writer:
// it builds the line through the pure builder in `tables.ts` and dispatches it
// on the one `cad_command` funnel, showing the host's refusal verbatim.
//
// The same panel owns the cut-list CSV export (`WELDCUTLISTEXPORT <path.csv>`):
// one typed destination plus an Export button. The path is validated locally
// (non-empty, no control characters, `.csv`), while the weldment rows, the
// file write and every semantic refusal stay the host's.
// The material-list, sheet-list and revision-table CSV exports
// (`MATLISTEXPORT <path.csv>`, `SHEETLISTEXPORT <path.csv>` and
// `REVISIONTABLEEXPORT <path.csv>`) reuse the same destination input and funnel.
//
// The panel also owns the document's revision rows: add/delete rows through the
// typed `REVISION` lines (with an optional date and approver) and write the
// static paper revision table (`REVISIONTABLE <x> <y>`). The rows come from
// `cad_status.revisions` (document-wide); the table reuses this panel's paper
// X/Y pair.
//
// Tables are insertable only on a paper sheet; in model space the buttons are
// disabled and the panel names the missing step instead of firing a command the
// host refuses. It reads the same `cad_status.activeSpace` field the Symbols
// panel uses.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { activeSpaceOf } from '../../cad/cad-status.ts';
import type { CadRevisionStatus } from '../../cad/cad-status.ts';
import {
  matListExportCommand,
  paperTableCommand,
  revisionTableExportCommand,
  sheetListExportCommand,
  weldCutListExportCommand,
} from './tables.ts';
import type { PaperTableCommand } from './tables.ts';
import {
  revisionAddCommand,
  revisionAddError,
  revisionClearCommand,
  revisionDeleteCommand,
  revisionTableCommand,
} from './revisions.ts';

/** The host's own sentence for a non-ack answer, never a re-worded refusal. */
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

const TABLE_BUTTONS: readonly { readonly command: PaperTableCommand; readonly labelKey: string }[] = [
  { command: 'WELDCUTLIST', labelKey: 'drawing.tables.weldcutlist' },
  { command: 'SHEETLIST', labelKey: 'drawing.tables.sheetlist' },
  { command: 'MATLIST', labelKey: 'drawing.tables.matlist' },
];

export function DrawingTablesPanel() {
  const { t } = useI18n();
  const shell = useShell();
  const canInsert = activeSpaceOf(shell.status).kind === 'paper';
  const revisions: readonly CadRevisionStatus[] = shell.status?.revisions ?? [];
  const [x, setX] = useState('35');
  const [y, setY] = useState('200');
  const [exportPath, setExportPath] = useState('');
  const [revisionDescription, setRevisionDescription] = useState('');
  const [revisionDate, setRevisionDate] = useState('');
  const [revisionApproved, setRevisionApproved] = useState('');
  const [confirmClearRevisions, setConfirmClearRevisions] = useState(false);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  // All three table selectors share one coordinate pair, so one probe reports
  // whether the current inputs are usable at all.
  const invalid = paperTableCommand('SHEETLIST', x, y) === null;
  const revisionTable = revisionTableCommand(x, y);
  const revisionAdd = revisionAddCommand(revisionDescription, revisionDate, revisionApproved);
  const revisionAddInvalid = revisionAddError(revisionDescription, revisionDate, revisionApproved);
  const exportInvalid =
    exportPath.trim() !== '' && weldCutListExportCommand(exportPath) === null;

  const dispatch = async (command: string): Promise<boolean> => {
    if (busy) return false;
    setError('');
    setBusy(true);
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(refusalText(answer, command));
      }
      return true;
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
      return false;
    } finally {
      setBusy(false);
    }
  };

  const run = async (command: string | null): Promise<boolean> => {
    if (command === null) {
      setError(t('drawing.tables.invalid'));
      return false;
    }
    return dispatch(command);
  };

  const runRevision = async (command: string | null, invalidKey: string): Promise<boolean> => {
    if (command === null) {
      setError(t(invalidKey));
      return false;
    }
    return dispatch(command);
  };

  const addRevision = async () => {
    if (
      await runRevision(
        revisionAdd,
        revisionAddInvalid ?? 'drawing.revisions.invalid_description',
      )
    ) {
      setRevisionDescription('');
      setRevisionDate('');
      setRevisionApproved('');
    }
  };

  const runExport = async () => {
    const command = weldCutListExportCommand(exportPath);
    if (command === null) {
      setError(t('drawing.tables.export_invalid'));
      return;
    }
    await dispatch(command);
  };

  const runListExport = async (command: string | null) => {
    if (command === null) {
      setError(t('drawing.tables.export_invalid'));
      return;
    }
    await dispatch(command);
  };

  return (
    <div className="drawing-fields">
      <p className="concept-panel__hint">{t('drawing.tables.hint')}</p>
      {canInsert ? null : <p className="concept-panel__hint">{t('drawing.tables.no_sheet')}</p>}
      {invalid ? <p className="concept-panel__hint">{t('drawing.tables.invalid')}</p> : null}
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}

      <div className="drawing-fields__coords">
        {([
          ['X', x, setX],
          ['Y', y, setY],
        ] as const).map(([key, value, setter]) => (
          <label key={key} className="drawing-fields__coord">
            <span>{key}</span>
            <input type="number" step="any" value={value} onChange={event => setter(event.currentTarget.value)} />
          </label>
        ))}
      </div>

      {TABLE_BUTTONS.map(entry => {
        const command = paperTableCommand(entry.command, x, y);
        return (
          <button
            key={entry.command}
            type="button"
            className="assembly-mates__apply-button"
            disabled={busy || !canInsert || command === null}
            onClick={() => void run(command)}
          >
            {t(entry.labelKey)}
          </button>
        );
      })}

      <div className="drawing-fields__coords">
        <label className="drawing-fields__coord">
          <span>{t('drawing.tables.export_path')}</span>
          <input
            type="text"
            value={exportPath}
            placeholder={t('drawing.tables.export_placeholder')}
            aria-label={t('drawing.tables.export_path')}
            onChange={event => setExportPath(event.currentTarget.value)}
            onKeyDown={event => {
              if (event.key !== 'Enter') return;
              event.preventDefault();
              void runExport();
            }}
          />
        </label>
        <button
          type="button"
          className="assembly-mates__apply-button"
          disabled={busy}
          onClick={() => void runExport()}
        >
          {t('drawing.tables.export')}
        </button>
      </div>
      <div className="drawing-fields__coords">
        <button
          type="button"
          className="assembly-mates__apply-button"
          disabled={busy}
          onClick={() => void runListExport(matListExportCommand(exportPath))}
        >
          {t('draw.kind.matlistexport')}
        </button>
        <button
          type="button"
          className="assembly-mates__apply-button"
          disabled={busy}
          onClick={() => void runListExport(sheetListExportCommand(exportPath))}
        >
          {t('draw.kind.sheetlistexport')}
        </button>
        <button
          type="button"
          className="assembly-mates__apply-button"
          disabled={busy}
          onClick={() => void runListExport(revisionTableExportCommand(exportPath))}
        >
          {t('draw.kind.revisiontableexport')}
        </button>
      </div>
      <p className="concept-panel__hint">{t('drawing.tables.export_hint')}</p>
      {exportInvalid ? (
        <p className="concept-panel__hint">{t('drawing.tables.export_invalid')}</p>
      ) : null}

      <section className="drawing-revisions">
        <h3 className="drawing-revisions__title">{t('drawing.revisions.title')}</h3>
        <p className="concept-panel__hint">{t('drawing.revisions.hint')}</p>
        {revisions.length === 0 ? (
          <p className="concept-panel__hint">{t('drawing.revisions.empty')}</p>
        ) : (
          <ul className="sw-tree">
            {revisions.map(row => {
              const command = revisionDeleteCommand(row.label);
              return (
                <li key={row.label} className="sw-tree__row">
                  <span className="sw-tree__label">{row.label}</span>
                  <span className="sw-tree__name">{row.description}</span>
                  {(row.date ?? '') !== '' ? (
                    <span className="sw-tree__meta">{row.date}</span>
                  ) : null}
                  {(row.approved ?? '') !== '' ? (
                    <span className="sw-tree__meta">{row.approved}</span>
                  ) : null}
                  <button
                    type="button"
                    className="assembly-mates__delete"
                    disabled={busy || command === null}
                    onClick={() => void runRevision(command, 'drawing.revisions.invalid_label')}
                  >
                    {t('drawing.revisions.delete')}
                  </button>
                </li>
              );
            })}
          </ul>
        )}
        <div className="drawing-bom-panel__row">
          <input
            type="text"
            value={revisionDescription}
            aria-label={t('drawing.revisions.description')}
            placeholder={t('drawing.revisions.description')}
            onChange={event => setRevisionDescription(event.currentTarget.value)}
            onKeyDown={event => {
              if (event.key !== 'Enter') return;
              event.preventDefault();
              void addRevision();
            }}
          />
          <button
            type="button"
            className="assembly-mates__apply-button"
            disabled={busy}
            onClick={() => void addRevision()}
          >
            {t('drawing.revisions.add')}
          </button>
        </div>
        <div className="drawing-bom-panel__row">
          <input
            type="text"
            value={revisionDate}
            aria-label={t('drawing.revisions.date')}
            placeholder={t('drawing.revisions.date_placeholder')}
            onChange={event => setRevisionDate(event.currentTarget.value)}
            onKeyDown={event => {
              if (event.key !== 'Enter') return;
              event.preventDefault();
              void addRevision();
            }}
          />
          <input
            type="text"
            value={revisionApproved}
            aria-label={t('drawing.revisions.approved')}
            placeholder={t('drawing.revisions.approved_placeholder')}
            onChange={event => setRevisionApproved(event.currentTarget.value)}
            onKeyDown={event => {
              if (event.key !== 'Enter') return;
              event.preventDefault();
              void addRevision();
            }}
          />
        </div>
        {revisions.length > 0 ? (
          <div className="drawing-bom-panel__row">
            {confirmClearRevisions ? (
              <>
                <span className="concept-panel__hint">{t('drawing.revisions.clear_confirm')}</span>
                <button
                  type="button"
                  className="assembly-mates__delete"
                  aria-label={t('drawing.revisions.clear')}
                  disabled={busy}
                  onClick={async () => {
                    if (await dispatch(revisionClearCommand())) setConfirmClearRevisions(false);
                  }}
                >
                  ✓
                </button>
                <button
                  type="button"
                  className="assembly-mates__apply-button"
                  aria-label={t('drawing.revisions.clear_confirm')}
                  disabled={busy}
                  onClick={() => setConfirmClearRevisions(false)}
                >
                  ×
                </button>
              </>
            ) : (
              <button
                type="button"
                className="assembly-mates__delete"
                disabled={busy}
                onClick={() => setConfirmClearRevisions(true)}
              >
                {t('drawing.revisions.clear')}
              </button>
            )}
          </div>
        ) : null}
        <div className="drawing-bom-panel__row">
          <button
            type="button"
            className="assembly-mates__apply-button"
            disabled={busy || !canInsert || revisionTable === null}
            onClick={() => void runRevision(revisionTable, 'drawing.revisions.invalid_table')}
          >
            {t('drawing.revisions.table')}
          </button>
        </div>
        {revisionTable === null ? (
          <p className="concept-panel__hint">{t('drawing.revisions.invalid_table')}</p>
        ) : null}
        {canInsert ? null : (
          <p className="concept-panel__hint">{t('drawing.revisions.no_sheet')}</p>
        )}
      </section>
    </div>
  );
}
