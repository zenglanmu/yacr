// The mechanical Extruded Cut tray panel.
//
// `EXTRUDECUT` is an already-typed, selection-based host command: it extrudes
// the selected closed planar profile into the selected exact solid and
// subtracts the cutter in one transaction. The panel offers the two host
// modes: through-all (bare `EXTRUDECUT`, the default), blind (a depth input;
// `EXTRUDECUT <depth>`) and symmetric (a total-width input;
// `EXTRUDECUT SYMMETRIC <total>`). It builds the line through
// `extrudeCutCommand` and dispatches it on the one `cad_command` funnel. An
// unusable depth is named locally before IPC; a host refusal is shown verbatim.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { extrudeCutCommand } from './extrude-cut.ts';
import type { ExtrudeCutMode } from './extrude-cut.ts';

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

export function ExtrudeCutPanel() {
  const { t } = useI18n();
  const shell = useShell();
  const hasDocument = (shell.status?.documentLabel ?? null) !== null;
  const [mode, setMode] = useState<ExtrudeCutMode>('through');
  const [depth, setDepth] = useState('');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const command = extrudeCutCommand(mode, depth);
  const invalid = command === null;
  const locked = !hasDocument || busy;

  const run = async () => {
    setError('');
    if (!hasDocument) {
      setError(t('extrudecut.no_document'));
      return;
    }
    if (command === null) {
      setError(t('extrudecut.invalid'));
      return;
    }
    setBusy(true);
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(refusalText(answer, command));
      }
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="drawing-fields">
      <p className="concept-panel__hint">{t('extrudecut.hint')}</p>
      {!hasDocument ? (
        <p className="concept-panel__hint" role="status">{t('extrudecut.no_document')}</p>
      ) : null}
      <fieldset className="drawing-fields__field" disabled={!hasDocument || busy}>
        <legend>{t('extrudecut.mode')}</legend>
        <div className="drawing-fields__coords">
          {(['through', 'blind', 'symmetric'] as const).map(value => (
            <label key={value} className="drawing-fields__coord">
              <input
                type="radio"
                name="extrudecut-mode"
                value={value}
                checked={mode === value}
                onChange={() => setMode(value)}
              />
              <span>{t(`extrudecut.mode.${value}`)}</span>
            </label>
          ))}
        </div>
        {mode !== 'through' ? (
          <label className="drawing-fields__field">
            <span>{t('extrudecut.depth')}</span>
            <input
              type="number"
              step="any"
              value={depth}
              onChange={event => setDepth(event.currentTarget.value)}
            />
          </label>
        ) : null}
      </fieldset>
      {hasDocument && invalid ? (
        <p className="concept-panel__hint">{t('extrudecut.invalid')}</p>
      ) : null}
      <button
        type="button"
        className="assembly-mates__apply-button"
        disabled={locked || invalid}
        onClick={() => void run()}
      >
        {t('extrudecut.apply')}
      </button>
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
    </div>
  );
}
