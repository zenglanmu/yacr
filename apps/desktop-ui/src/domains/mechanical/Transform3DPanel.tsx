// The mechanical 3D Transform tray panel.
//
// Two already-typed host commands share this panel: `MIRROR3D <X|Y|Z>` reflects
// the selection across a world plane (keeping the original) and
// `ROTATE3D <X|Y|Z> <degrees>` turns it about a world axis. Both act on the
// current selection, so the buttons are disabled when the status reports no
// selected object. An unusable angle is named locally before IPC; a host refusal
// is shown verbatim.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { selectionCount } from '../../cad/selection-wire.ts';
import { mirror3dCommand, rotate3dCommand } from './transform3d.ts';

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

const AXES = ['X', 'Y', 'Z'] as const;

export function Transform3DPanel() {
  const { t } = useI18n();
  const shell = useShell();
  const selected = selectionCount(shell.status?.selection);
  const hasSelection = selected > 0;
  const [axis, setAxis] = useState<string>('X');
  const [angle, setAngle] = useState('90');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);

  const mirror = mirror3dCommand(axis);
  const rotate = rotate3dCommand(axis, angle);
  const invalid = !hasSelection || rotate === null;
  const ready = hasSelection && !busy;

  const run = async (command: string | null) => {
    setError('');
    if (command === null || !hasSelection) {
      setError(t('transform3d.invalid'));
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
      <p className="concept-panel__hint">{t('transform3d.hint')}</p>

      <label className="assembly-mates__field">
        <span>{t('transform3d.axis')}</span>
        <select value={axis} aria-label={t('transform3d.axis')} onChange={event => setAxis(event.currentTarget.value)}>
          {AXES.map(value => <option key={value} value={value}>{value}</option>)}
        </select>
      </label>

      <label className="assembly-mates__field">
        <span>{t('transform3d.angle')}</span>
        <input type="number" step="any" value={angle} onChange={event => setAngle(event.currentTarget.value)} />
      </label>

      {invalid ? <p className="concept-panel__hint">{t('transform3d.invalid')}</p> : null}

      <div className="assembly-mates__apply">
        <button
          type="button"
          className="assembly-mates__apply-button"
          disabled={!ready || mirror === null}
          onClick={() => void run(mirror)}
        >
          {t('transform3d.mirror')}
        </button>
        <button
          type="button"
          className="assembly-mates__apply-button"
          disabled={!ready || rotate === null}
          onClick={() => void run(rotate)}
        >
          {t('transform3d.rotate')}
        </button>
      </div>

      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
    </div>
  );
}
