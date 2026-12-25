// The mechanical Assembly Linear Component Pattern tray panel.
//
// `COMPONENTPATTERN LINEAR <count> <dx> <dy> <dz>` is an already-typed host
// command: it copies the selected model-space INSERT components and keeps the
// sources. This panel builds the line through `componentPatternCommand` and
// dispatches it on the one `cad_command` funnel. A host refusal is shown
// verbatim; an unusable input is named locally before IPC.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { selectionCount } from '../../cad/selection-wire.ts';
import { componentPatternCommand } from './component-pattern.ts';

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

export function ComponentPatternPanel() {
  const { t } = useI18n();
  const shell = useShell();
  const selected = selectionCount(shell.status?.selection);
  const hasSelection = selected > 0;
  const [count, setCount] = useState('3');
  const [dx, setDx] = useState('10');
  const [dy, setDy] = useState('0');
  const [dz, setDz] = useState('0');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const command = componentPatternCommand(count, dx, dy, dz);
  const invalid = !hasSelection || command === null;

  const run = async () => {
    setError('');
    if (command === null || !hasSelection) {
      setError(t('componentpattern.invalid'));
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
    <div className="assembly-mates">
      <p className="concept-panel__hint">{t('componentpattern.hint')}</p>

      <label className="assembly-mates__field">
        <span>{t('componentpattern.count')}</span>
        <input type="number" step="1" value={count} onChange={event => setCount(event.currentTarget.value)} />
      </label>

      <div className="drawing-fields__coords">
        {([
          ['dx', dx, setDx],
          ['dy', dy, setDy],
          ['dz', dz, setDz],
        ] as const).map(([key, value, setter]) => (
          <label key={key} className="drawing-fields__coord">
            <span>{t(`componentpattern.${key}`)}</span>
            <input type="number" step="any" value={value} onChange={event => setter(event.currentTarget.value)} />
          </label>
        ))}
      </div>

      {invalid ? <p className="concept-panel__hint">{t('componentpattern.invalid')}</p> : null}
      <button
        type="button"
        className="assembly-mates__apply-button"
        disabled={invalid || busy}
        onClick={() => void run()}
      >
        {t('componentpattern.apply')}
      </button>
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
    </div>
  );
}
