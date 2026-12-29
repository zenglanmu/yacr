// The BIM phasing settings panel.
//
// The host owns the document's singleton phase row (`tables/phases.json`) and
// every validation refusal. This panel only reads the typed name, builds
// `PHASING <name>` through `./phasing-model.ts`, and dispatches it on the
// shell's one command funnel. It never reads the current phase: no status
// projection exists for the setting, so the field starts empty instead of
// inventing stored data.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import { phasingCommand, phasingInputError } from './phasing-model.ts';
import './phasing.css';

export function BimPhasingBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [name, setName] = useState('');
  const command = phasingCommand(name);
  const error = phasingInputError(name);

  return (
    <div className="bim-phasing">
      <p className="concept-panel__hint">{t('bim.phasing.hint')}</p>
      <div className="bim-phasing__fields">
        <label className="bim-phasing__field">
          <span>{t('bim.phasing.name')}</span>
          <input
            className="bim-schedule__input bim-phasing__name"
            type="text"
            value={name}
            aria-label={t('bim.phasing.name')}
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
          {t('bim.phasing.apply')}
        </button>
      </div>
      {error === null ? null : (
        <p className="concept-panel__hint" role="alert">{t(error)}</p>
      )}
    </div>
  );
}
