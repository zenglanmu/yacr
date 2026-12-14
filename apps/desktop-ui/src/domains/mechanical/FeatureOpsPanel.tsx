// The mechanical Feature Ops tray panel.
//
// Two already-typed host commands share this panel: `FEATUREDELETE <order>`
// removes one applied feature-history entry and `FEATUREREORDER <order>
// <new_order>` moves one entry to a different position. This panel only builds
// the line through the pure builders in `feature-ops.ts` and dispatches it on
// the one `cad_command` funnel, showing the host's refusal verbatim. With no
// document open the buttons are disabled; an unusable order is named locally
// before IPC.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { featureDeleteCommand, featureReorderCommand } from './feature-ops.ts';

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

export function FeatureOpsPanel() {
  const { t } = useI18n();
  const shell = useShell();
  const hasDocument = (shell.status?.documentLabel ?? null) !== null;
  const [order, setOrder] = useState('0');
  const [newOrder, setNewOrder] = useState('1');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const remove = featureDeleteCommand(order);
  const move = featureReorderCommand(order, newOrder);
  const invalid = remove === null || move === null;
  const ready = hasDocument && !busy;

  const run = async (command: string | null) => {
    setError('');
    if (command === null || !hasDocument) {
      setError(t('feature.ops.invalid'));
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
      <p className="concept-panel__hint">{t('feature.ops.hint')}</p>

      <label className="assembly-mates__field">
        <span>{t('feature.ops.order')}</span>
        <input type="number" min="0" step="1" value={order} onChange={event => setOrder(event.currentTarget.value)} />
      </label>

      <label className="assembly-mates__field">
        <span>{t('feature.ops.new_order')}</span>
        <input type="number" min="0" step="1" value={newOrder} onChange={event => setNewOrder(event.currentTarget.value)} />
      </label>

      {invalid ? <p className="concept-panel__hint">{t('feature.ops.invalid')}</p> : null}

      <div className="assembly-mates__apply">
        <button
          type="button"
          className="assembly-mates__apply-button"
          disabled={!ready || remove === null}
          onClick={() => void run(remove)}
        >
          {t('feature.ops.delete')}
        </button>
        <button
          type="button"
          className="assembly-mates__apply-button"
          disabled={!ready || move === null}
          onClick={() => void run(move)}
        >
          {t('feature.ops.reorder')}
        </button>
      </div>

      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
    </div>
  );
}
