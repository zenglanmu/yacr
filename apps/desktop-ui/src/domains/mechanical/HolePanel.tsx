// The mechanical simple vertical Hole tray panel.
//
// `HOLE <x> <y> <diameter> <depth|THROUGH>` is an already-typed host command:
// it cuts one vertical cylinder from the selected body's top bound along -Z.
// This panel only builds the line through `holeCommand` and dispatches it on
// the one `cad_command` funnel. A host refusal is shown verbatim; an unusable
// input is named locally before IPC. This slice is a simple vertical hole, not
// a Hole Wizard.
import React, { useState } from 'react';
import { useI18n } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { holeCommand } from './hole.ts';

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

export function HolePanel() {
  const { t } = useI18n();
  const [x, setX] = useState('0');
  const [y, setY] = useState('0');
  const [diameter, setDiameter] = useState('10');
  const [depth, setDepth] = useState('10');
  const [through, setThrough] = useState(false);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const command = holeCommand(x, y, diameter, depth, through);
  const blank = command === null;

  const run = async () => {
    setError('');
    if (command === null) {
      setError(t('hole.invalid'));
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
      <p className="concept-panel__hint">{t('hole.hint')}</p>

      <div className="drawing-fields__coords">
        {([
          ['x', x, setX],
          ['y', y, setY],
          ['diameter', diameter, setDiameter],
        ] as const).map(([key, value, setter]) => (
          <label key={key} className="drawing-fields__coord">
            <span>{t(`hole.${key}`)}</span>
            <input type="number" step="any" value={value} onChange={event => setter(event.currentTarget.value)} />
          </label>
        ))}
      </div>

      <label className="drawing-fields__field">
        <span>{t('hole.depth')}</span>
        <input
          type="number"
          step="any"
          value={depth}
          disabled={through}
          onChange={event => setDepth(event.currentTarget.value)}
        />
      </label>
      <label className="drawing-fields__field">
        <input type="checkbox" checked={through} onChange={event => setThrough(event.currentTarget.checked)} />
        <span>{t('hole.through')}</span>
      </label>

      {blank ? <p className="concept-panel__hint">{t('hole.invalid')}</p> : null}
      <button
        type="button"
        className="assembly-mates__apply-button"
        disabled={blank || busy}
        onClick={() => void run()}
      >
        {t('hole.apply')}
      </button>
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
    </div>
  );
}
