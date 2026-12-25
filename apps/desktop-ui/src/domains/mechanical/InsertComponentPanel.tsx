// The mechanical Assembly "Insert Component" tray panel.
//
// The panel lists the document's named block definitions (`cad_status.blocks`)
// and dispatches the already-typed
// `INSERTCOMPONENT <name> <x> <y> [Z <z>] [ROTATE <deg>] [SCALE <factor>]`
// line on the one `cad_command` funnel. An unnamed block cannot be addressed
// by that line and is therefore not listed. A host refusal is shown verbatim;
// an unusable draft is refused locally before IPC. The panel keeps no copy of
// the model and never fabricates a component row after a successful insert.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { blocksOf } from '../../cad/cad-status-shape.ts';
import {
  insertComponentBlocks,
  insertComponentCommand,
  insertComponentValidationKey,
} from './insert-component.ts';
import './mechanical-insert-component.css';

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

export function InsertComponentPanel() {
  const { t } = useI18n();
  const shell = useShell();
  const hasDocument = (shell.status?.documentLabel ?? null) !== null;
  const choices = insertComponentBlocks(blocksOf(shell.status));
  const [chosen, setChosen] = useState<string | null>(null);
  const [x, setX] = useState('0');
  const [y, setY] = useState('0');
  const [z, setZ] = useState('0');
  const [rotation, setRotation] = useState('0');
  const [scale, setScale] = useState('1');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const selected = chosen !== null && choices.some(choice => choice.name === chosen)
    ? chosen
    : null;
  const command = selected === null
    ? null
    : insertComponentCommand(selected, x, y, z, rotation, scale);
  const listReady = hasDocument && choices.length > 0;
  const problem = listReady
    ? insertComponentValidationKey(selected, x, y, z, rotation, scale)
    : null;
  const ready = listReady && selected !== null && command !== null && !busy;

  const run = async () => {
    setError('');
    if (selected === null) {
      setError(t('assembly.insert.invalid.select'));
      return;
    }
    if (command === null) {
      setError(t(problem ?? 'assembly.insert.invalid.coords'));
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
    <div className="drawing-fields mechanical-insert-component">
      <p className="concept-panel__hint">{t('assembly.insert.hint')}</p>

      {!hasDocument ? (
        <p className="concept-panel__hint" role="status">{t('assembly.insert.no_document')}</p>
      ) : choices.length === 0 ? (
        <p className="concept-panel__hint" role="status">{t('assembly.insert.no_blocks')}</p>
      ) : (
        <ul
          className="mechanical-insert-component__list"
          aria-label={t('assembly.insert.blocks')}
        >
          {choices.map(choice => (
            <li key={choice.name}>
              <button
                type="button"
                className="mechanical-insert-component__row"
                aria-pressed={selected === choice.name}
                onClick={() => setChosen(choice.name)}
              >
                <span className="mechanical-insert-component__name">{choice.name}</span>
                <span className="mechanical-insert-component__meta">
                  {t('assembly.insert.members', { count: choice.memberCount })}
                </span>
                {choice.basePoint !== null ? (
                  <span className="mechanical-insert-component__meta">
                    {t('assembly.insert.base_point', {
                      x: choice.basePoint[0],
                      y: choice.basePoint[1],
                      z: choice.basePoint[2],
                    })}
                  </span>
                ) : null}
              </button>
            </li>
          ))}
        </ul>
      )}

      <div className="drawing-fields__coords">
        <label className="drawing-fields__coord">
          <span>{t('assembly.insert.x')}</span>
          <input
            type="number"
            step="any"
            value={x}
            disabled={!listReady}
            onChange={event => setX(event.currentTarget.value)}
          />
        </label>
        <label className="drawing-fields__coord">
          <span>{t('assembly.insert.y')}</span>
          <input
            type="number"
            step="any"
            value={y}
            disabled={!listReady}
            onChange={event => setY(event.currentTarget.value)}
          />
        </label>
        <label className="drawing-fields__coord">
          <span>{t('assembly.insert.z')}</span>
          <input
            type="number"
            step="any"
            value={z}
            disabled={!listReady}
            onChange={event => setZ(event.currentTarget.value)}
          />
        </label>
        <label className="drawing-fields__coord">
          <span>{t('assembly.insert.rotation')}</span>
          <input
            type="number"
            step="any"
            value={rotation}
            disabled={!listReady}
            onChange={event => setRotation(event.currentTarget.value)}
          />
        </label>
        <label className="drawing-fields__coord">
          <span>{t('assembly.insert.scale')}</span>
          <input
            type="number"
            step="any"
            value={scale}
            disabled={!listReady}
            onChange={event => setScale(event.currentTarget.value)}
          />
        </label>
      </div>

      {problem !== null ? <p className="concept-panel__hint">{t(problem)}</p> : null}
      <button
        type="button"
        className="assembly-mates__apply-button"
        disabled={!ready}
        onClick={() => void run()}
      >
        {t('assembly.insert.apply')}
      </button>
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}
    </div>
  );
}
