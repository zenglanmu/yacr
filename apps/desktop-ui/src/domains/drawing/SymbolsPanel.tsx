// The drawing Symbols tray panel.
//
// Five already-implemented typed commands place static paper annotations:
// `BALLOON <item> <x> <y>`, `DATUMFEATURE <letter> <x> <y>`,
// `GEOMTOL <x> <y> <text>`, `SURFACEFINISH <x> <y> <text>` and
// `HOLECALLOUT <x> <y> <text>`. This panel is only a writer: it builds the
// line through the pure builders in `symbols.ts` and dispatches it on the one
// `cad_command` funnel, showing the host's refusal verbatim.
//
// Symbols are insertable only on a paper sheet; in model space the insert
// buttons are disabled and the panel names the missing step instead of firing a
// command the host refuses. The annotations are not associative, there is no
// symbol library or hole chart, SURFACEFINISH just adds an 8 mm underline and
// HOLECALLOUT just adds one short fixed leader; the hint says so once.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { activeSpaceOf } from '../../cad/cad-status.ts';
import {
  balloonCommand,
  datumFeatureCommand,
  geomTolCommand,
  holeCalloutCommand,
  surfaceFinishCommand,
} from './symbols.ts';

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

export function SymbolsPanelBody() {
  const { t } = useI18n();
  const shell = useShell();
  const canInsert = activeSpaceOf(shell.status).kind === 'paper';
  const [x, setX] = useState('35');
  const [y, setY] = useState('200');
  const [item, setItem] = useState('1');
  const [letter, setLetter] = useState('A');
  const [text, setText] = useState('0.05');
  const [finishText, setFinishText] = useState('Ra 3.2');
  const [holeText, setHoleText] = useState('M6 x 1 - 6H');
  const [error, setError] = useState('');

  const run = async (command: string | null) => {
    setError('');
    if (command === null) {
      setError(t('drawing.symbols.invalid'));
      return;
    }
    try {
      const answer = await invoke('cad_command', { command });
      if (!answer || (answer as { accepted?: unknown }).accepted !== true) {
        throw new Error(refusalText(answer, command));
      }
    } catch (reason: unknown) {
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  };

  return (
    <div className="drawing-fields">
      <p className="concept-panel__hint">{t('drawing.symbols.hint')}</p>
      {canInsert ? null : <p className="concept-panel__hint">{t('drawing.symbols.no_sheet')}</p>}
      {error !== '' ? <p className="concept-panel__hint" role="alert">{error}</p> : null}

      <div className="drawing-fields__coords">
        {([
          ['X', x, setX],
          ['Y', y, setY],
        ] as const).map(([key, value, setter]) => (
          <label key={key} className="drawing-fields__coord">
            <span>{key}</span>
            <input type="number" step="any" value={value} onChange={event => setter(event.currentTarget.value)} />
          </label>
        ))}
      </div>

      <label className="drawing-fields__field">
        <span>{t('drawing.symbols.item')}</span>
        <input
          type="number"
          min="1"
          step="1"
          value={item}
          onChange={event => setItem(event.currentTarget.value)}
        />
      </label>
      <button
        type="button"
        className="assembly-mates__apply-button"
        disabled={!canInsert}
        onClick={() => void run(balloonCommand(item, x, y))}
      >
        {t('drawing.symbols.balloon')}
      </button>

      <label className="drawing-fields__field">
        <span>{t('drawing.symbols.letter')}</span>
        <input
          type="text"
          maxLength={2}
          value={letter}
          onChange={event => setLetter(event.currentTarget.value)}
        />
      </label>
      <button
        type="button"
        className="assembly-mates__apply-button"
        disabled={!canInsert}
        onClick={() => void run(datumFeatureCommand(letter, x, y))}
      >
        {t('drawing.symbols.datum')}
      </button>

      <label className="drawing-fields__field">
        <span>{t('drawing.symbols.text')}</span>
        <input
          type="text"
          maxLength={128}
          value={text}
          onChange={event => setText(event.currentTarget.value)}
        />
      </label>
      <button
        type="button"
        className="assembly-mates__apply-button"
        disabled={!canInsert}
        onClick={() => void run(geomTolCommand(x, y, text))}
      >
        {t('drawing.symbols.geomtol')}
      </button>

      <label className="drawing-fields__field">
        <span>{t('drawing.symbols.surface_text')}</span>
        <input
          type="text"
          maxLength={64}
          value={finishText}
          onChange={event => setFinishText(event.currentTarget.value)}
        />
      </label>
      <button
        type="button"
        className="assembly-mates__apply-button"
        disabled={!canInsert}
        onClick={() => void run(surfaceFinishCommand(x, y, finishText))}
      >
        {t('drawing.symbols.surface')}
      </button>

      <label className="drawing-fields__field">
        <span>{t('drawing.symbols.hole_text')}</span>
        <input
          type="text"
          maxLength={128}
          value={holeText}
          onChange={event => setHoleText(event.currentTarget.value)}
        />
      </label>
      <button
        type="button"
        className="assembly-mates__apply-button"
        disabled={!canInsert}
        onClick={() => void run(holeCalloutCommand(x, y, holeText))}
      >
        {t('drawing.symbols.hole')}
      </button>
    </div>
  );
}
