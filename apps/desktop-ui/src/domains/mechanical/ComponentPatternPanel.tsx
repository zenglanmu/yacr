// The mechanical Assembly Component Pattern tray panel.
//
// `COMPONENTPATTERN LINEAR <count> <dx> <dy> <dz>` and
// `COMPONENTPATTERN CIRCULAR <count> <angle_deg> <cx> <cy> <cz>` are
// already-typed host commands: both copy the selected model-space INSERT
// components and keep the sources. This panel builds the line for the chosen
// mode through `componentPatternCommand` / `componentPatternCircularCommand`
// and dispatches it on the one `cad_command` funnel. A host refusal is shown
// verbatim; an unusable input is named locally before IPC.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { selectionCount } from '../../cad/selection-wire.ts';
import { componentPatternCircularCommand, componentPatternCommand } from './component-pattern.ts';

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
  const [mode, setMode] = useState<'linear' | 'circular'>('linear');
  const [count, setCount] = useState('3');
  const [dx, setDx] = useState('10');
  const [dy, setDy] = useState('0');
  const [dz, setDz] = useState('0');
  const [angle, setAngle] = useState('360');
  const [centerX, setCenterX] = useState('0');
  const [centerY, setCenterY] = useState('0');
  const [centerZ, setCenterZ] = useState('0');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const command = mode === 'linear'
    ? componentPatternCommand(count, dx, dy, dz)
    : componentPatternCircularCommand(count, angle, centerX, centerY, centerZ);
  const invalid = !hasSelection || command === null;
  const hint = mode === 'linear' ? t('componentpattern.hint') : t('componentpattern.hint.circular');
  const invalidCopy = mode === 'linear'
    ? t('componentpattern.invalid')
    : t('componentpattern.invalid.circular');

  const run = async () => {
    setError('');
    if (command === null || !hasSelection) {
      setError(invalidCopy);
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
      <p className="concept-panel__hint">{hint}</p>

      <label className="assembly-mates__field">
        <span>{t('componentpattern.mode')}</span>
        <select
          value={mode}
          onChange={event => setMode(event.currentTarget.value === 'circular' ? 'circular' : 'linear')}
        >
          <option value="linear">{t('componentpattern.mode.linear')}</option>
          <option value="circular">{t('componentpattern.mode.circular')}</option>
        </select>
      </label>

      <label className="assembly-mates__field">
        <span>{t('componentpattern.count')}</span>
        <input type="number" step="1" value={count} onChange={event => setCount(event.currentTarget.value)} />
      </label>

      {mode === 'linear' ? (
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
      ) : (
        <>
          <label className="assembly-mates__field">
            <span>{t('componentpattern.angle')}</span>
            <input type="number" step="any" value={angle} onChange={event => setAngle(event.currentTarget.value)} />
          </label>
          <div className="drawing-fields__coords">
            {([
              ['center_x', centerX, setCenterX],
              ['center_y', centerY, setCenterY],
              ['center_z', centerZ, setCenterZ],
            ] as const).map(([key, value, setter]) => (
              <label key={key} className="drawing-fields__coord">
                <span>{t(`componentpattern.${key}`)}</span>
                <input type="number" step="any" value={value} onChange={event => setter(event.currentTarget.value)} />
              </label>
            ))}
          </div>
        </>
      )}

      {invalid ? <p className="concept-panel__hint">{invalidCopy}</p> : null}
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
