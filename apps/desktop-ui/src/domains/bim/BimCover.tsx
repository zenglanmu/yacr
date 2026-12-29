// The BIM concrete cover settings panel.
//
// The host owns the document's singleton cover row (`tables/rebar-cover.json`)
// and every validation refusal. This panel only reads the two typed inputs,
// builds `COVER <distance> [name]` through `./cover-model.ts`, and dispatches
// it on the shell's one command funnel. It never reads a current cover value:
// no status projection exists for the setting, so the fields start empty
// (distance defaults to a usable value) instead of inventing stored data.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { coverCommand, coverInputError } from './cover-model.ts';
import './cover.css';

export function BimCoverBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [distance, setDistance] = useState('30');
  const [name, setName] = useState('');
  const input = { distance, name };
  const command = coverCommand(input);
  const error = coverInputError(input);

  return (
    <div className="bim-cover">
      <p className="concept-panel__hint">{t('bim.cover.hint')}</p>
      <div className="bim-cover__fields">
        <label className="bim-cover__field">
          <span>{t('bim.cover.distance')}</span>
          <input
            className="bim-schedule__input bim-cover__distance"
            type="number"
            step="any"
            value={distance}
            aria-label={t('bim.cover.distance')}
            onChange={event => setDistance(event.currentTarget.value)}
          />
        </label>
        <label className="bim-cover__field">
          <span>{t('bim.cover.name')}</span>
          <input
            className="bim-schedule__input bim-cover__name"
            type="text"
            value={name}
            aria-label={t('bim.cover.name')}
            onChange={event => setName(event.currentTarget.value)}
          />
        </label>
        <button
          type="button"
          className="concept-panel__action"
          disabled={command === null}
          onClick={() => {
            if (command !== null) shell.runCommand(command);
          }}
        >
          {t('bim.cover.apply')}
        </button>
      </div>
      {error === null ? null : (
        <p className="concept-panel__hint" role="alert">{t(error)}</p>
      )}
    </div>
  );
}
