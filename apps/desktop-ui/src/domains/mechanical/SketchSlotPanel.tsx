// The mechanical Sketch Slot tray panel.
//
// `SLOT <x1> <y1> <x2> <y2> <width>` is an already-typed host command: it writes
// two lines and two semicircular arcs from the two centreline endpoints. This
// panel only builds the line through `slotCommand` and dispatches it on the one
// `cad_command` funnel. A host refusal is shown verbatim; an unusable input is
// named locally before IPC.
import React, { useState } from 'react';
import { useI18n } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { slotCommand } from './slot.ts';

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

export function SketchSlotPanel() {
  const { t } = useI18n();
  const [x1, setX1] = useState('0');
  const [y1, setY1] = useState('0');
  const [x2, setX2] = useState('50');
  const [y2, setY2] = useState('0');
  const [width, setWidth] = useState('10');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const command = slotCommand(x1, y1, x2, y2, width);
  const blank = command === null;

  const run = async () => {
    setError('');
    if (command === null) {
      setError(t('slot.invalid'));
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
      <p className="concept-panel__hint">{t('slot.hint')}</p>

      <div className="drawing-fields__coords">
        {([
          ['x1', x1, setX1],
          ['y1', y1, setY1],
          ['x2', x2, setX2],
          ['y2', y2, setY2],
        ] as const).map(([key, value, setter]) => (
          <label key={key} className="drawing-fields__coord">
            <span>{t(`slot.${key}`)}</span>
            <input type="number" step="any" value={value} onChange={event => setter(event.currentTarget.value)} />
          </label>
        ))}
      </div>

      <label className="drawing-fields__field">
        <span>{t('slot.width')}</span>
        <input type="number" step="any" value={width} onChange={event => setWidth(event.currentTarget.value)} />
      </label>

      {blank ? <p className="concept-panel__hint">{t('slot.invalid')}</p> : null}
      <button
        type="button"
        className="assembly-mates__apply-button"
        disabled={blank || busy}
        onClick={() => void run()}
      >
        {t('slot.apply')}
      </button>
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
    </div>
  );
}
