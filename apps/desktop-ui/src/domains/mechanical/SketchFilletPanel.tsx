// The mechanical Sketch Fillet tray panel.
//
// `SKETCHFILLET <radius>` is an already-typed host command: it rounds the shared
// corner of two selected model-space lines. This panel only builds the line
// through `sketchFilletCommand` and dispatches it on the one `cad_command`
// funnel. A host refusal is shown verbatim; an unusable input is named locally
// before IPC. The radius starts empty so no value is fabricated.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { sketchFilletCommand } from './sketch-fillet.ts';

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

export function SketchFilletPanel() {
  const { t } = useI18n();
  const shell = useShell();
  const hasDocument = (shell.status?.documentLabel ?? null) !== null;
  const [radius, setRadius] = useState('');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const command = sketchFilletCommand(radius);
  const invalid = command === null;
  const locked = !hasDocument || busy;

  const run = async () => {
    setError('');
    if (!hasDocument) {
      setError(t('sketchfillet.no_document'));
      return;
    }
    if (command === null) {
      setError(t('sketchfillet.invalid'));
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
      <p className="concept-panel__hint">{t('sketchfillet.hint')}</p>
      {!hasDocument ? (
        <p className="concept-panel__hint" role="status">{t('sketchfillet.no_document')}</p>
      ) : null}
      <label className="drawing-fields__field">
        <span>{t('sketchfillet.radius')}</span>
        <input
          type="number"
          step="any"
          value={radius}
          disabled={!hasDocument}
          onChange={event => setRadius(event.currentTarget.value)}
        />
      </label>
      {hasDocument && invalid ? (
        <p className="concept-panel__hint">{t('sketchfillet.invalid')}</p>
      ) : null}
      <button
        type="button"
        className="assembly-mates__apply-button"
        disabled={locked || invalid}
        onClick={() => void run()}
      >
        {t('sketchfillet.apply')}
      </button>
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
    </div>
  );
}
