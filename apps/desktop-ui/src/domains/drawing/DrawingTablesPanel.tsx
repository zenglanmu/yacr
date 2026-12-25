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
//
// Tables are insertable only on a paper sheet; in model space the buttons are
// disabled and the panel names the missing step instead of firing a command the
// host refuses. It reads the same `cad_status.activeSpace` field the Symbols
// panel uses.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { activeSpaceOf } from '../../cad/cad-status.ts';
import {
  paperTableCommand,
  weldCutListExportCommand,
} from './tables.ts';
import type { PaperTableCommand } from './tables.ts';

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
  const [x, setX] = useState('35');
  const [y, setY] = useState('200');
  const [exportPath, setExportPath] = useState('');
  const [error, setError] = useState('');
  // All three table selectors share one coordinate pair, so one probe reports
  // whether the current inputs are usable at all.
  const invalid = paperTableCommand('SHEETLIST', x, y) === null;
  const exportInvalid =
    exportPath.trim() !== '' && weldCutListExportCommand(exportPath) === null;

  const dispatch = async (command: string) => {
    setError('');
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(refusalText(answer, command));
      }
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  };

  const run = async (command: string | null) => {
    if (command === null) {
      setError(t('drawing.tables.invalid'));
      return;
    }
    await dispatch(command);
  };

  const runExport = async () => {
    const command = weldCutListExportCommand(exportPath);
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
            disabled={!canInsert || command === null}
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
          onClick={() => void runExport()}
        >
          {t('drawing.tables.export')}
        </button>
      </div>
      <p className="concept-panel__hint">{t('drawing.tables.export_hint')}</p>
      {exportInvalid ? (
        <p className="concept-panel__hint">{t('drawing.tables.export_invalid')}</p>
      ) : null}
    </div>
  );
}
