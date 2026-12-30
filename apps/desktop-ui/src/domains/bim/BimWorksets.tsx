// The BIM worksets panel.
//
// The host owns workset storage, the active workset, selection resolution and
// every refusal. This panel only reads the typed name and the assign checkbox,
// builds `WORKSETS <name> [ASSIGN]`, `SYNC` or `RELOADLATEST` through
// `./worksets-model.ts`, and dispatches the chosen line on the shell's one
// command funnel. It never reads or invents workset state; sync and reload
// stay clickable and the host rejects them when no workset is configured.
import React, { useState } from 'react';
import { useI18n, useShell } from '../../context.ts';
import {
  worksetsCommand,
  worksetsNameError,
  worksetsReloadCommand,
  worksetsSyncCommand,
} from './worksets-model.ts';
import './worksets.css';

export function BimWorksetsBody() {
  const { t } = useI18n();
  const shell = useShell();
  const [name, setName] = useState('');
  const [assign, setAssign] = useState(false);
  const command = worksetsCommand({ name, assign });
  const error = worksetsNameError(name, assign);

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
        <label className="bim-worksets__assign">
          <input
            type="checkbox"
            checked={assign}
            aria-label={t('bim.worksets.assign')}
            onChange={event => setAssign(event.currentTarget.checked)}
          />
          <span>{t('bim.worksets.assign')}</span>
        </label>
      </div>
      <div className="bim-worksets__actions">
        <button
          type="button"
          className="concept-panel__action"
          disabled={command === null}
          onClick={() => {
            if (command !== null) shell.runCommand(command);
          }}
        >
          {t('bim.worksets.apply')}
        </button>
        <button
          type="button"
          className="concept-panel__action"
          onClick={() => shell.runCommand(worksetsSyncCommand())}
        >
          {t('bim.worksets.sync')}
        </button>
        <button
          type="button"
          className="concept-panel__action"
          onClick={() => shell.runCommand(worksetsReloadCommand())}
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
