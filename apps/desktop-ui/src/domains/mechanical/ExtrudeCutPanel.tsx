// The mechanical Extruded Cut tray panel.
//
// `EXTRUDECUT` is an already-typed, selection-based host command: it extrudes
// the selected closed planar profile through the selected exact solid
// (through-all) and subtracts the cutter in one transaction. It takes no
// payload and has no depth parameter, so this panel only explains the
// operation and dispatches the bare line on the one `cad_command` funnel. A
// host refusal is shown verbatim.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { extrudeCutCommand } from './extrude-cut.ts';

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
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const command = extrudeCutCommand();
  const locked = !hasDocument || busy;

  const run = async () => {
    setError('');
    if (!hasDocument) {
      setError(t('extrudecut.no_document'));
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
      <button
        type="button"
        className="assembly-mates__apply-button"
        disabled={locked}
        onClick={() => void run()}
      >
        {t('extrudecut.apply')}
      </button>
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
    </div>
  );
}
