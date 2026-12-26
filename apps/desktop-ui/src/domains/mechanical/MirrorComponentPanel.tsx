// The mechanical Assembly Mirror Components tray panel.
//
// `MIRRORCOMPONENT <X|Y|Z> [<offset>]` is an already-typed host command: it
// mirrors the selected top-level model-space INSERT components across the world
// plane `axis = offset` and keeps the originals as copies. This panel builds the
// line through `mirrorComponentCommand` and dispatches it on the one
// `cad_command` funnel. A host refusal is shown verbatim; an unusable input is
// named locally before IPC.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { mirrorComponentCommand } from './mirror-component.ts';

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

export function MirrorComponentPanel() {
  const { t } = useI18n();
  const shell = useShell();
  const hasDocument = (shell.status?.documentLabel ?? null) !== null;
  const [axis, setAxis] = useState<'X' | 'Y' | 'Z'>('X');
  const [offset, setOffset] = useState('');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const command = mirrorComponentCommand(axis, offset);
  const invalid = command === null;
  const locked = !hasDocument || busy;

  const run = async () => {
    setError('');
    if (!hasDocument) {
      setError(t('mirrorcomponent.no_document'));
      return;
    }
    if (command === null) {
      setError(t('mirrorcomponent.invalid'));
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
      <p className="concept-panel__hint">{t('mirrorcomponent.hint')}</p>
      {!hasDocument ? (
        <p className="concept-panel__hint" role="status">{t('mirrorcomponent.no_document')}</p>
      ) : null}
      <fieldset className="drawing-fields__field" disabled={!hasDocument || busy}>
        <legend>{t('mirrorcomponent.axis')}</legend>
        <div className="drawing-fields__coords">
          {(['X', 'Y', 'Z'] as const).map(value => (
            <label key={value} className="drawing-fields__coord">
              <input
                type="radio"
                name="mirrorcomponent-axis"
                value={value}
                checked={axis === value}
                onChange={() => setAxis(value)}
              />
              <span>{t(`mirrorcomponent.axis.${value.toLowerCase()}`)}</span>
            </label>
          ))}
        </div>
        <label className="drawing-fields__field">
          <span>{t('mirrorcomponent.offset')}</span>
          <input
            type="number"
            step="any"
            value={offset}
            onChange={event => setOffset(event.currentTarget.value)}
          />
        </label>
      </fieldset>
      {hasDocument && invalid ? (
        <p className="concept-panel__hint">{t('mirrorcomponent.invalid')}</p>
      ) : null}
      <button
        type="button"
        className="assembly-mates__apply-button"
        disabled={locked || invalid}
        onClick={() => void run()}
      >
        {t('mirrorcomponent.apply')}
      </button>
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
    </div>
  );
}
