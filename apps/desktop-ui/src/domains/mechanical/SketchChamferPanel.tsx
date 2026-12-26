// The mechanical Sketch Chamfer tray panel.
//
// `SKETCHCHAMFER <distance> [<distance2>]` is an already-typed host command: it
// cuts the shared corner of two selected model-space lines. This panel only
// builds the line through `sketchChamferCommand` and dispatches it on the one
// `cad_command` funnel. A host refusal is shown verbatim; an unusable input is
// named locally before IPC. Both distances start empty so no value is
// fabricated; an empty second distance keeps the symmetric one-distance form.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { sketchChamferCommand } from './sketch-chamfer.ts';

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

export function SketchChamferPanel() {
  const { t } = useI18n();
  const shell = useShell();
  const hasDocument = (shell.status?.documentLabel ?? null) !== null;
  const [distance, setDistance] = useState('');
  const [distance2, setDistance2] = useState('');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const command = sketchChamferCommand(distance, distance2);
  const invalid = command === null;
  const locked = !hasDocument || busy;

  const run = async () => {
    setError('');
    if (!hasDocument) {
      setError(t('sketchchamfer.no_document'));
      return;
    }
    if (command === null) {
      setError(t('sketchchamfer.invalid'));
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
      <p className="concept-panel__hint">{t('sketchchamfer.hint')}</p>
      {!hasDocument ? (
        <p className="concept-panel__hint" role="status">{t('sketchchamfer.no_document')}</p>
      ) : null}
      <label className="drawing-fields__field">
        <span>{t('sketchchamfer.distance')}</span>
        <input
          type="number"
          step="any"
          value={distance}
          disabled={!hasDocument}
          onChange={event => setDistance(event.currentTarget.value)}
        />
      </label>
      <label className="drawing-fields__field">
        <span>{t('sketchchamfer.distance2')}</span>
        <input
          type="number"
          step="any"
          value={distance2}
          disabled={!hasDocument}
          onChange={event => setDistance2(event.currentTarget.value)}
        />
      </label>
      {hasDocument && invalid ? (
        <p className="concept-panel__hint">{t('sketchchamfer.invalid')}</p>
      ) : null}
      <button
        type="button"
        className="assembly-mates__apply-button"
        disabled={locked || invalid}
        onClick={() => void run()}
      >
        {t('sketchchamfer.apply')}
      </button>
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
    </div>
  );
}
