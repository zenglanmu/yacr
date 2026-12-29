// The BIM worksets panel.
//
// The host owns the document's singleton worksets row (`tables/worksets.json`)
// and every validation refusal. This panel only reads the typed name and the
// assign checkbox, builds `WORKSETS <name> [ASSIGN]` through
// `./worksets-model.ts`, and dispatches it together with `SYNC` and
// `RELOADLATEST` on the shell's one command funnel. It never reads the current
// workset record: no status projection exists for the table, so the field
// starts empty instead of inventing stored data.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import {
  WORKSETS_RELOAD_COMMAND,
  WORKSETS_SYNC_COMMAND,
  worksetsCommand,
  worksetsInputError,
} from './worksets-model.ts';
import './worksets.css';

export function BimWorksetsBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [name, setName] = useState('');
  const [assign, setAssign] = useState(false);
  const command = worksetsCommand(name, assign);
  const error = worksetsInputError(name);

  return (
    <div className="bim-worksets">
      <p className="concept-panel__hint">{t('bim.worksets.hint')}</p>
      <div className="bim-worksets__fields">
        <label className="bim-worksets__field">
          <span>{t('bim.worksets.name')}</span>
          <input
            className="bim-schedule__input bim-worksets__name"
            type="text"
            value={name}
            aria-label={t('bim.worksets.name')}
            onChange={event => setName(event.currentTarget.value)}
          />
        </label>
        <label className="bim-worksets__field bim-worksets__assign">
          <input
            type="checkbox"
            checked={assign}
            aria-label={t('bim.worksets.assign')}
            onChange={event => setAssign(event.currentTarget.checked)}
          />
          <span>{t('bim.worksets.assign')}</span>
        </label>
        <button
          type="button"
          className="concept-panel__action bim-worksets__apply"
          disabled={command === null}
          onClick={() => {
            if (command !== null) shell.runCommand(command);
          }}
        >
          {t('bim.worksets.apply')}
        </button>
        <button
          type="button"
          className="concept-panel__action bim-worksets__sync"
          onClick={() => shell.runCommand(WORKSETS_SYNC_COMMAND)}
        >
          {t('bim.worksets.sync')}
        </button>
        <button
          type="button"
          className="concept-panel__action bim-worksets__reload"
          onClick={() => shell.runCommand(WORKSETS_RELOAD_COMMAND)}
        >
          {t('bim.worksets.reload')}
        </button>
      </div>
      {error === null ? null : (
        <p className="concept-panel__hint" role="alert">{t(error)}</p>
      )}
    </div>
  );
}
